//! The developer tools: a panel with the layout, the style and the source line of an element picked
//! in the running window. Only in builds with the `devtools` feature.

use gpui::App;
use gpui_devtools::Config;

/// Installs the tools; after the component library, whose inspector they take the place of.
pub(crate) fn init(cx: &mut App) {
    // Opening them is a command, whose keys are bound with those of the others.
    gpui_devtools::init_with(Config::default().key_binding(None), cx);
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use crate::shell::Shell;
    use crate::{commands, kit, shortcuts};

    #[gpui::test]
    fn the_keys_open_and_close_the_tools(cx: &mut TestAppContext) {
        cx.update(|cx| {
            kit::init(cx);
            super::init(cx);
            commands::start(cx);
            shortcuts::bind(cx);
        });
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));
        let picking = |window: &mut gpui::VisualTestContext| {
            window.update(|window, cx| window.is_inspector_picking(cx))
        };
        // The tools open in the active window.
        window.update(|window, _| window.activate_window());
        assert!(!picking(window));

        window.simulate_keystrokes("ctrl-alt-i");
        assert!(picking(window));

        window.simulate_keystrokes("ctrl-alt-i");
        assert!(!picking(window));
    }
}
