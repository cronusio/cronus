//! The program's log: where it goes and what a panic writes into it.

use std::panic::PanicHookInfo;

/// Starts the log on the standard error stream and reports panics into it.
pub(crate) fn init() {
    let subscriber = tracing_subscriber::fmt().with_writer(std::io::stderr);
    if let Err(error) = subscriber.try_init() {
        eprintln!("the log could not be started: {error}");
    }
    std::panic::set_hook(Box::new(log_panic));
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
    use super::panic_report;

    #[test]
    fn a_panic_is_reported_in_one_line_with_its_message_and_place() {
        let report = panic_report("graphics failed\nno device", "src/main.rs:3:5");

        assert_eq!(
            report,
            "panic at src/main.rs:3:5: graphics failed no device"
        );
        assert_eq!(report.lines().count(), 1);
    }
}
