//! The commands of Cronus, and how one is run from the menu, by its keys or by its name.

use cronus_commands::{Change, Declaration, Reach, Registry, Title};
use gpui::{Action, App, Context, Global, SharedString, Window};

use crate::shell::Shell;

/// What a command does in the main window.
pub(crate) type Handler = fn(&mut Shell, &mut Window, &mut Context<Shell>);

/// Asks for the command with this name. GPUI fixes its list of actions when the program is built, so
/// one action stands for every command, those that arrive later included.
#[derive(Clone, Debug, PartialEq, Action)]
#[action(namespace = cronus, no_json)]
pub(crate) struct Run {
    name: SharedString,
}

impl Run {
    pub(crate) fn new(name: impl Into<SharedString>) -> Self {
        Self { name: name.into() }
    }
}

/// The commands that can be asked for now.
#[derive(Default)]
struct Commands(Registry<Handler>);

impl Global for Commands {}

pub(crate) const SETTINGS_OPEN: Declaration = Declaration {
    name: "settings.open",
    title: Title {
        english: "Settings",
        russian: "Настройки",
    },
    change: Change::View,
    reach: Reach::Device,
    keys: Some("ctrl-,"),
};

pub(crate) const APP_EXIT: Declaration = Declaration {
    name: "app.exit",
    title: Title {
        english: "Exit",
        russian: "Выход",
    },
    change: Change::Final,
    reach: Reach::Device,
    keys: Some("ctrl-q"),
};

pub(crate) const WINDOW_TOGGLE_FULL_SCREEN: Declaration = Declaration {
    name: "window.toggle-full-screen",
    title: Title {
        english: "Toggle Full Screen",
        russian: "Во весь экран",
    },
    change: Change::View,
    reach: Reach::Device,
    keys: Some("f11"),
};

#[cfg(feature = "devtools")]
const DEVTOOLS_TOGGLE_INSPECTOR: Declaration = Declaration {
    name: "devtools.toggle-inspector",
    title: Title {
        english: "Toggle Inspector",
        russian: "Инспектор интерфейса",
    },
    change: Change::View,
    reach: Reach::Device,
    keys: Some("ctrl-alt-i"),
};

/// The commands Cronus brings, each with what it does.
fn own() -> Vec<(Declaration<'static>, Handler)> {
    vec![
        (SETTINGS_OPEN, Shell::open_settings),
        (APP_EXIT, |_, _, cx| cx.quit()),
        (WINDOW_TOGGLE_FULL_SCREEN, |_, window, _| {
            window.toggle_fullscreen();
        }),
        #[cfg(feature = "devtools")]
        (DEVTOOLS_TOGGLE_INSPECTOR, |_, window, cx| {
            window.dispatch_action(Box::new(gpui_devtools::ToggleInspector), cx);
        }),
    ]
}

/// Starts the list with the commands of Cronus.
pub(crate) fn start(cx: &mut App) {
    let mut commands = Commands::default();
    match commands.0.register("cronus", own()) {
        Ok(dropped) => {
            for keys in dropped {
                tracing::warn!(%keys, "a command joined without its keys");
            }
        }
        Err(refusal) => tracing::warn!(%refusal, "the commands of Cronus were refused"),
    }
    cx.set_global(commands);
}

/// The list, once it was started.
pub(crate) fn list(cx: &App) -> Option<&Registry<Handler>> {
    cx.try_global::<Commands>().map(|commands| &commands.0)
}

/// Does what the command asked for does.
pub(crate) fn run(shell: &mut Shell, asked: &Run, window: &mut Window, cx: &mut Context<Shell>) {
    let command = list(cx).and_then(|commands| commands.get(&asked.name));
    // Copied out, since the handler is given all of the application.
    match command.map(|command| *command.handler()) {
        Some(handler) => handler(shell, window, cx),
        None => tracing::warn!(name = %asked.name, "there is no such command"),
    }
}

#[cfg(test)]
mod tests {
    use cronus_commands::{Change, Reach, Registry};
    use gpui::TestAppContext;

    use super::{
        APP_EXIT, Handler, Run, SETTINGS_OPEN, WINDOW_TOGGLE_FULL_SCREEN, list, own, start,
    };
    use crate::shell::Shell;
    use crate::tests::Log;

    #[test]
    fn the_commands_of_cronus_join_with_their_keys() {
        let mut registry = Registry::<Handler>::default();

        assert_eq!(registry.register("cronus", own()), Ok(Vec::new()));

        for (name, change, keys) in [
            ("settings.open", Change::View, "Ctrl+,"),
            ("app.exit", Change::Final, "Ctrl+Q"),
            ("window.toggle-full-screen", Change::View, "F11"),
        ] {
            let command = registry.get(name).unwrap();
            assert_eq!(command.change(), change, "{name}");
            assert_eq!(command.reach(), Reach::Device, "{name}");
            assert_eq!(command.keys().unwrap().to_string(), keys, "{name}");
        }
    }

    #[gpui::test]
    fn a_command_is_run_by_its_name(cx: &mut TestAppContext) {
        cx.update(start);
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));

        window.dispatch_action(Run::new(SETTINGS_OPEN.name));
        assert!(window.debug_bounds("settings-page").is_some());

        window.dispatch_action(Run::new(WINDOW_TOGGLE_FULL_SCREEN.name));
        window.update(|window, _| assert!(window.is_fullscreen()));
    }

    #[gpui::test]
    fn an_unknown_name_changes_nothing_and_is_logged(cx: &mut TestAppContext) {
        cx.update(start);
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));

        let log = Log::record(|| window.dispatch_action(Run::new("settings.burn")));

        assert_eq!(log.matches("WARN").count(), 1, "{log}");
        assert!(log.contains("settings.burn"));
        assert!(window.debug_bounds("settings-page").is_none());
    }

    #[gpui::test]
    fn the_list_is_there_once_started(cx: &mut TestAppContext) {
        cx.update(|cx| {
            assert!(list(cx).is_none());
            start(cx);
            assert!(list(cx).unwrap().get(APP_EXIT.name).is_some());
        });
    }
}
