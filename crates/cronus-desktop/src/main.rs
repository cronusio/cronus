// A release build opens no console window beside the application.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod appearance;
mod ask_folder;
mod buttons;
mod chat;
mod commands;
#[cfg(feature = "devtools")]
mod comments;
#[cfg(feature = "devtools")]
mod devtools;
mod features;
mod fonts;
mod found_pictures;
mod icons;
mod interface;
mod kit;
mod language;
mod logging;
mod main_menu;
mod new_project;
mod palette;
mod palettes;
mod part;
mod player;
#[cfg(windows)]
mod presentation;
mod project_dialog;
mod project_pictures;
mod project_settings;
mod project_settings_index;
mod projects_folder;
mod scroll;
mod setting_reset;
mod settings;
mod settings_index;
mod settings_page;
mod settings_sections;
#[cfg(test)]
mod shading;
mod sheet;
mod sheet_names;
mod shell;
mod shortcuts;
mod side_panel;
mod status_bar;
mod style;
mod tab_strip;
mod theme;
mod title_strip;
mod updates;
mod version_panel;
mod view_header;
mod window_place;
mod workspace_footer;
mod workspace_view;
mod workspaces;

use std::cell::Cell;
use std::process::ExitCode;
use std::rc::Rc;

use gpui::App;

fn main() -> ExitCode {
    #[cfg(windows)]
    presentation::draw_into_the_window();
    logging::init();

    let failed = Rc::new(Cell::new(false));
    let report = Rc::clone(&failed);
    // Closing the last window ends the application, so closing needs no code here.
    gpui_platform::application()
        .with_assets(kit::icons())
        .run(move |cx: &mut App| {
            let opening = shell::open_main_window(cx);
            cx.spawn(async move |cx| {
                let result = opening.await.map(drop);
                cx.update(|cx| handle_open_result(result, &report, cx));
            })
            .detach();
        });

    if failed.get() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// Ends the application, remembering the failure, when the window could not be opened.
fn handle_open_result(result: gpui::Result<()>, failed: &Cell<bool>, cx: &mut App) {
    if let Err(error) = result {
        tracing::error!(
            error = %format_args!("{error:#}"),
            "the main window could not be opened"
        );
        failed.set(true);
        cx.quit();
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::io::{self, Write};
    use std::sync::{Arc, Mutex};

    use gpui::TestAppContext;

    use super::handle_open_result;

    /// What is logged while a test runs something.
    #[derive(Clone, Default)]
    pub(crate) struct Log(Arc<Mutex<Vec<u8>>>);

    impl Write for Log {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl Log {
        pub(crate) fn record(run: impl FnOnce()) -> String {
            let log = Self::default();
            let writer = log.clone();
            let subscriber = tracing_subscriber::fmt()
                .with_writer(move || writer.clone())
                .with_ansi(false)
                .finish();
            tracing::subscriber::with_default(subscriber, run);
            let bytes = log.0.lock().unwrap().clone();
            String::from_utf8(bytes).unwrap()
        }
    }

    #[gpui::test]
    fn a_failed_opening_is_logged_once_and_remembered(cx: &mut TestAppContext) {
        let failed = Cell::new(false);

        let log = Log::record(|| {
            let result = Err(io::Error::other("no display").into());
            cx.update(|cx| handle_open_result(result, &failed, cx));
        });

        assert!(failed.get());
        assert_eq!(log.matches("ERROR").count(), 1);
        assert!(log.contains("no display"));
    }

    #[gpui::test]
    fn an_opened_window_is_no_failure(cx: &mut TestAppContext) {
        let failed = Cell::new(false);

        let log = Log::record(|| cx.update(|cx| handle_open_result(Ok(()), &failed, cx)));

        assert!(!failed.get());
        assert!(log.is_empty());
    }
}
