//! The program's log: where it goes, what it leaves out and what a panic writes into it.

use std::fmt::{Debug, Write as _};
use std::panic::PanicHookInfo;

use tracing::field::{Field, Visit};
use tracing::level_filters::LevelFilter;
use tracing::{Event, Level, Metadata, Subscriber};
use tracing_subscriber::Layer as _;
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::layer::{Context, Filter, SubscriberExt as _};
use tracing_subscriber::util::SubscriberInitExt as _;

/// Starts the log on the standard error stream and reports panics into it.
pub(crate) fn init() {
    if let Err(error) = subscriber(std::io::stderr).try_init() {
        eprintln!("the log could not be started: {error}");
    }
    std::panic::set_hook(Box::new(log_panic));
}

/// The log of the program: what happened, from information up, written to `writer`, without the
/// warnings of [`Quiet`].
fn subscriber<W>(writer: W) -> impl Subscriber + Send + Sync + 'static
where
    W: for<'a> MakeWriter<'a> + Send + Sync + 'static,
{
    let lines = tracing_subscriber::fmt::layer()
        .with_writer(writer)
        .with_filter(Quiet);
    tracing_subscriber::registry().with(lines)
}

/// A line of a library that says nothing about Cronus: where it comes from and the words by
/// which it is known. Every part of `words` stands in the message.
struct Noise {
    target: &'static str,
    words: &'static [&'static str],
}

/// What the log leaves out. Each of these is the library's own report of something that is the
/// state of the machine or its own way of looking, so it is out of reach of the program and is
/// told at every start.
const NOISE: &[Noise] = &[
    // A debug build asks for the debug layer of DirectX, the Windows feature `Graphics Tools`, and
    // goes on without it.
    Noise {
        target: "gpui_renderer_d3d11::directx_devices",
        words: &["Failed to get DXGI debug interface"],
    },
    // The same missing layer, as the error that asking for it returns: code 0x887A002D, a component
    // of the SDK that is missing. The library logs it with no target of its own.
    Noise {
        target: "",
        words: &["(0x887A002D)"],
    },
    // The component library asks for a family that cannot exist, to tell what the text system
    // gives for a missing one.
    Noise {
        target: "gpui::text_system",
        words: &["failed to load font", "gpui-kit-font-that-is-not-installed"],
    },
    // The developer tools draw their text in a family called monospace, which Windows does not
    // have; they fall back to another. They are only in a development build.
    Noise {
        target: "gpui::text_system",
        words: &["failed to load font", "family: \"monospace\""],
    },
    // The font of the system, for programs that carry none. Cronus writes in its own, so the line
    // names a font that is seen nowhere.
    Noise {
        target: "gpui_platform_windows::direct_write",
        words: &["Use ", " as UI font."],
    },
];

/// Whether a message of `target` is one of the [`NOISE`].
fn is_noise(target: &str, message: &str) -> bool {
    NOISE.iter().any(|noise| {
        noise.target == target && noise.words.iter().all(|word| message.contains(word))
    })
}

/// What an event says and, if it came through the `log` crate, from where.
#[derive(Default)]
struct Said {
    message: String,
    target: Option<String>,
}

impl Visit for Said {
    fn record_str(&mut self, field: &Field, value: &str) {
        match field.name() {
            "log.target" => self.target = Some(value.to_owned()),
            "message" => self.message.push_str(value),
            _ => {}
        }
    }

    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        if field.name() == "message" {
            // A message in memory cannot fail to be written.
            let _ = write!(self.message, "{value:?}");
        }
    }
}

/// Lets through what is information or worse, except the [`NOISE`].
struct Quiet;

impl<S: Subscriber> Filter<S> for Quiet {
    fn enabled(&self, meta: &Metadata<'_>, _: &Context<'_, S>) -> bool {
        *meta.level() <= Level::INFO
    }

    fn event_enabled(&self, event: &Event<'_>, _: &Context<'_, S>) -> bool {
        let mut said = Said::default();
        event.record(&mut said);
        // The libraries log through the `log` crate, which puts its own name as the target.
        let target = said
            .target
            .as_deref()
            .unwrap_or_else(|| event.metadata().target());
        !is_noise(target, &said.message)
    }

    fn max_level_hint(&self) -> Option<LevelFilter> {
        Some(LevelFilter::INFO)
    }
}

/// Describes a panic in one line.
pub(crate) fn panic_report(message: &str, place: &str) -> String {
    let message = message.lines().collect::<Vec<_>>().join(" ");
    format!("panic at {place}: {message}")
}

fn log_panic(info: &PanicHookInfo<'_>) {
    let message = info.payload_as_str().unwrap_or("no message");
    let place = info
        .location()
        .map(ToString::to_string)
        .unwrap_or_else(|| "an unknown place".to_owned());
    tracing::error!(report = %panic_report(message, &place), "the program panicked");
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::sync::{Arc, Mutex};

    use super::{is_noise, panic_report, subscriber};

    #[test]
    fn a_panic_is_reported_in_one_line_with_its_message_and_place() {
        let report = panic_report("graphics failed\nno device", "src/main.rs:3:5");

        assert_eq!(
            report,
            "panic at src/main.rs:3:5: graphics failed no device"
        );
        assert_eq!(report.lines().count(), 1);
    }

    /// The warnings as the libraries write them.
    const DIRECTX: (&str, &str) = (
        "gpui_renderer_d3d11::directx_devices",
        "Failed to get DXGI debug interface. DirectX debugging features will be disabled.",
    );
    const PROBE: (&str, &str) = (
        "gpui::text_system",
        "failed to load font Font { family: \"gpui-kit-font-that-is-not-installed\", features: \
         FontFeatures, fallbacks: None, weight: FontWeight(400.0), style: Normal }: Failed to \
         select font",
    );
    const TOOLS: (&str, &str) = (
        "gpui::text_system",
        "failed to load font Font { family: \"monospace\", features: FontFeatures, fallbacks: \
         None, weight: FontWeight(400.0), style: Normal }: Failed to select font",
    );

    const LAYER: (&str, &str) = (
        "",
        "The application requested an operation that depends on an SDK component that is missing \
         or mismatched. (0x887A002D)",
    );

    const SYSTEM_FONT: (&str, &str) = (
        "gpui_platform_windows::direct_write",
        "Use Segoe UI as UI font.",
    );

    #[test]
    fn the_lines_that_tell_nothing_about_cronus_are_known() {
        for (target, message) in [DIRECTX, PROBE, TOOLS, LAYER, SYSTEM_FONT] {
            assert!(is_noise(target, message), "{message}");
        }
    }

    #[test]
    fn a_font_of_ours_that_fails_is_not_left_out() {
        let ours = "failed to load font Font { family: \"Geist\", weight: FontWeight(400.0) }";

        assert!(!is_noise("gpui::text_system", ours));
        // The words of a known warning from another place are not it.
        assert!(!is_noise("cronus_desktop", PROBE.1));
        assert!(!is_noise(
            "gpui_renderer_d3d11::directx_devices",
            "Failed to create the device"
        ));
        // Another error of the system, with no target, is not the missing layer.
        assert!(!is_noise("", "The device was removed. (0x887A0005)"));
    }

    #[derive(Clone, Default)]
    struct Captured(Arc<Mutex<Vec<u8>>>);

    impl io::Write for Captured {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// What the log writes while `run` logs.
    fn written(run: impl FnOnce()) -> String {
        let captured = Captured::default();
        let writer = captured.clone();
        let log = subscriber(move || writer.clone());
        tracing::subscriber::with_default(log, run);
        let bytes = captured.0.lock().unwrap().clone();
        String::from_utf8(bytes).unwrap()
    }

    #[test]
    fn the_log_leaves_out_the_known_warnings_and_keeps_the_rest() {
        let log = written(|| {
            // As the `log` crate hands them over: the real target is in a field.
            for (from, message) in [DIRECTX, PROBE, TOOLS, LAYER] {
                tracing::warn!(log.target = from, "{message}");
            }
            tracing::info!(log.target = SYSTEM_FONT.0, "{}", SYSTEM_FONT.1);
            // And as the program logs its own.
            tracing::warn!(target: "gpui::text_system", "{}", TOOLS.1);
            tracing::warn!("a warning of ours");
            tracing::info!("a piece of information");
            tracing::debug!("a detail");
        });

        assert!(!log.contains("DXGI"), "{log}");
        assert!(!log.contains("0x887A002D"), "{log}");
        assert!(!log.contains("monospace"), "{log}");
        assert!(!log.contains("not-installed"), "{log}");
        assert!(!log.contains("Segoe UI"), "{log}");
        assert!(log.contains("a warning of ours"), "{log}");
        assert!(log.contains("a piece of information"), "{log}");
        assert!(!log.contains("a detail"), "{log}");
    }

    #[test]
    fn another_warning_of_the_same_library_is_kept() {
        let log = written(|| {
            let from = "gpui::text_system";
            tracing::warn!(
                log.target = from,
                "failed to load font Font {{ family: \"Geist\" }}"
            );
        });

        assert!(log.contains("Geist"), "{log}");
    }
}
