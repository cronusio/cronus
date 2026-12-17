//! The keys of the commands, bound to what they ask for.

use gpui::{App, KeyBinding};

use crate::commands::{self, Run};

/// Binds the keys, and binds them again when the keyboard layout changes, so that a combination
/// stays on the same physical key in every layout.
pub(crate) fn bind(cx: &mut App) {
    add(cx);
    cx.on_keyboard_layout_change(rebind).detach();
}

/// Binds our keys anew. GPUI can only clear all bindings at once, so those of others, such as the
/// component library's, are put back as they were.
fn rebind(cx: &mut App) {
    let keymap = cx.key_bindings();
    let others: Vec<KeyBinding> = keymap
        .borrow()
        .bindings()
        .filter(|binding| !binding.action().as_any().is::<Run>())
        .cloned()
        .collect();
    cx.clear_key_bindings();
    cx.bind_keys(others);
    add(cx);
}

fn add(cx: &mut App) {
    let commands = commands::list(cx).into_iter().flat_map(|list| list.iter());
    let bindings = commands.filter_map(|command| {
        let keys = command.keys()?.binding();
        let run = Box::new(Run::new(command.name().to_string()));
        // Keys are named as on the United States keyboard and follow their place on others.
        KeyBinding::load(&keys, run, None, true, None, cx)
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
    fn each_combination_reaches_its_command(cx: &mut TestAppContext) {
        cx.update(|cx| {
            commands::start(cx);
            bind(cx);
            for (keys, name) in [
                ("ctrl-,", "settings.open"),
                ("ctrl-q", "app.exit"),
                ("f11", "window.toggle-full-screen"),
            ] {
                let typed = Keystroke::parse(keys).unwrap();
                let reached = cx
                    .all_bindings_for_input(&[typed])
                    .iter()
                    .any(|binding| binding.action().partial_eq(&Run::new(name)));
                assert!(reached, "{keys}");
            }
        });
    }

    #[gpui::test]
    fn a_layout_change_keeps_the_keys_of_others_and_doubles_none(cx: &mut TestAppContext) {
        cx.update(|cx| {
            crate::kit::init(cx);
            commands::start(cx);
            bind(cx);
            let listed = |cx: &App| -> Vec<String> {
                let keymap = cx.key_bindings();
                let keymap = keymap.borrow();
                let described = keymap.bindings().map(|binding| format!("{binding:?}"));
                described.collect()
            };
            let before = listed(cx);
            // The library binds its own when it is set up.
            assert!(before.len() > 3);

            rebind(cx);
            rebind(cx);

            assert_eq!(listed(cx), before);
        });
    }
}
