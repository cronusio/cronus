//! The keys that reach what the application can do, and how the menu writes them.

use gpui::{Action, App, KeyBinding};

use crate::actions::{OpenSettings, Quit, ToggleFullScreen};

/// One combination of keys: as it is bound, and as it is written for the person.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shortcut {
    keys: &'static str,
    pub(crate) shown: &'static str,
}

const fn shortcut(keys: &'static str, shown: &'static str) -> Shortcut {
    Shortcut { keys, shown }
}

pub(crate) const SETTINGS: Shortcut = shortcut("ctrl-,", "Ctrl+,");
pub(crate) const QUIT: Shortcut = shortcut("ctrl-q", "Ctrl+Q");
pub(crate) const FULL_SCREEN: Shortcut = shortcut("f11", "F11");
#[cfg(feature = "devtools")]
pub(crate) const DEVTOOLS: Shortcut = shortcut("ctrl-alt-i", "Ctrl+Alt+I");

// Those of features that are not built yet: the menu writes them and nothing is bound to them.
pub(crate) const UNDO: Shortcut = shortcut("ctrl-z", "Ctrl+Z");
pub(crate) const REDO: Shortcut = shortcut("ctrl-y", "Ctrl+Y");
pub(crate) const CUT: Shortcut = shortcut("ctrl-x", "Ctrl+X");
pub(crate) const COPY: Shortcut = shortcut("ctrl-c", "Ctrl+C");
pub(crate) const PASTE: Shortcut = shortcut("ctrl-v", "Ctrl+V");
pub(crate) const SELECT_ALL: Shortcut = shortcut("ctrl-a", "Ctrl+A");
pub(crate) const RELOAD: Shortcut = shortcut("ctrl-r", "Ctrl+R");
pub(crate) const RESET_SIZE: Shortcut = shortcut("ctrl-0", "Ctrl+0");
pub(crate) const ZOOM_IN: Shortcut = shortcut("ctrl-=", "Ctrl+=");
pub(crate) const ZOOM_OUT: Shortcut = shortcut("ctrl--", "Ctrl+-");
pub(crate) const LEFT_SIDEBAR: Shortcut = shortcut("ctrl-b", "Ctrl+B");
pub(crate) const RIGHT_SIDEBAR: Shortcut = shortcut("ctrl-l", "Ctrl+L");

/// Binds the keys, and binds them again when the keyboard layout changes, so that a combination
/// stays on the same physical key in every layout.
pub(crate) fn bind(cx: &mut App) {
    add(cx);
    cx.on_keyboard_layout_change(|cx| {
        cx.clear_key_bindings();
        add(cx);
    })
    .detach();
}

fn add(cx: &mut App) {
    let actions: Vec<(Shortcut, Box<dyn Action>)> = vec![
        (SETTINGS, Box::new(OpenSettings)),
        (QUIT, Box::new(Quit)),
        (FULL_SCREEN, Box::new(ToggleFullScreen)),
        #[cfg(feature = "devtools")]
        (DEVTOOLS, Box::new(gpui_devtools::ToggleInspector)),
    ];
    let bindings = actions.into_iter().filter_map(|(shortcut, action)| {
        // Keys are named as on the United States keyboard and follow their place on others.
        KeyBinding::load(shortcut.keys, action, None, true, None, cx)
            .inspect_err(|error| tracing::warn!(%error, "a shortcut could not be bound"))
            .ok()
    });
    let bindings: Vec<_> = bindings.collect();
    cx.bind_keys(bindings);
}

#[cfg(test)]
mod tests {
    use gpui::{Keystroke, TestAppContext};

    use super::*;

    #[gpui::test]
    fn each_bound_combination_reaches_its_action(cx: &mut TestAppContext) {
        cx.update(|cx| {
            bind(cx);
            let expected: [(Shortcut, Box<dyn Action>); 3] = [
                (SETTINGS, Box::new(OpenSettings)),
                (QUIT, Box::new(Quit)),
                (FULL_SCREEN, Box::new(ToggleFullScreen)),
            ];
            for (shortcut, action) in expected {
                let typed = Keystroke::parse(shortcut.keys).unwrap();
                let reached = cx
                    .all_bindings_for_input(&[typed])
                    .iter()
                    .any(|binding| binding.action().partial_eq(action.as_ref()));
                assert!(reached, "{}", shortcut.shown);
            }
        });
    }
}
