//! The commands of Cronus, and how one is run from the menu, by its keys or by its name.

use cronus_commands::{Change, Declaration, Reach, Registry, Title};
use gpui::{Action, App, Context, Global, SharedString, Window};

use crate::palette::Scope;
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
    words: &["preferences", "options", "параметры", "опции"],
    change: Change::View,
    reach: Reach::Device,
    keys: Some("ctrl-,"),
};

pub(crate) const SETTINGS_SEARCH: Declaration = Declaration {
    name: "settings.search",
    title: Title {
        english: "Search Settings",
        russian: "Поиск настроек",
    },
    words: &["find", "preferences", "найти", "параметры"],
    change: Change::View,
    reach: Reach::Device,
    // Until the keys can depend on what the window shows, it answers wherever the window is.
    keys: Some("ctrl-f"),
};

pub(crate) const PROJECT_SEARCH: Declaration = Declaration {
    name: "project.search",
    title: Title {
        english: "Search Project",
        russian: "Поиск по проекту",
    },
    words: &["find", "найти", "проект"],
    change: Change::View,
    reach: Reach::Device,
    keys: Some("ctrl-shift-j"),
};

pub(crate) const PROJECT_SEARCH_SETTINGS: Declaration = Declaration {
    name: "project.search-settings",
    title: Title {
        english: "Search Project Settings",
        russian: "Поиск настроек проекта",
    },
    words: &["find", "preferences", "найти", "параметры", "проект"],
    change: Change::View,
    reach: Reach::Device,
    keys: None,
};

pub(crate) const PROJECT_ADD: Declaration = Declaration {
    name: "project.add",
    title: Title {
        english: "Add Project...",
        russian: "Добавить проект...",
    },
    words: &["open", "folder", "new", "открыть", "папка", "новый"],
    change: Change::Kept,
    reach: Reach::Device,
    keys: Some("ctrl-o"),
};

pub(crate) const WORKSPACE_BACK: Declaration = Declaration {
    name: "workspace.back",
    title: Title {
        english: "Back",
        russian: "Назад",
    },
    words: &["previous", "history", "tab", "предыдущая", "вкладка", "таб"],
    change: Change::View,
    reach: Reach::Device,
    keys: Some("alt-left"),
};

pub(crate) const WORKSPACE_FORWARD: Declaration = Declaration {
    name: "workspace.forward",
    title: Title {
        english: "Forward",
        russian: "Вперёд",
    },
    words: &["next", "history", "tab", "следующая", "вкладка", "таб"],
    change: Change::View,
    reach: Reach::Device,
    keys: Some("alt-right"),
};

pub(crate) const APP_EXIT: Declaration = Declaration {
    name: "app.exit",
    title: Title {
        english: "Exit",
        russian: "Выход",
    },
    words: &["quit", "close", "закрыть", "завершить"],
    change: Change::Final,
    reach: Reach::Device,
    keys: Some("ctrl-q"),
};

pub(crate) const PALETTE_OPEN: Declaration = Declaration {
    name: "palette.open",
    title: Title {
        english: "Command Palette",
        russian: "Палитра команд",
    },
    words: &[],
    change: Change::View,
    reach: Reach::Device,
    keys: Some("ctrl-shift-p"),
};

pub(crate) const WINDOW_TOGGLE_FULL_SCREEN: Declaration = Declaration {
    name: "window.toggle-full-screen",
    title: Title {
        english: "Toggle Full Screen",
        russian: "Во весь экран",
    },
    words: &[
        "fullscreen",
        "maximize",
        "полный экран",
        "полноэкранный",
        "развернуть",
    ],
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
    words: &["devtools"],
    change: Change::View,
    reach: Reach::Device,
    keys: Some("ctrl-alt-i"),
};

/// The commands Cronus brings, each with what it does.
fn own() -> Vec<(Declaration<'static>, Handler)> {
    vec![
        (SETTINGS_OPEN, Shell::open_settings),
        (SETTINGS_SEARCH, Shell::search_settings),
        (PROJECT_SEARCH, Shell::search_project),
        (PROJECT_SEARCH_SETTINGS, Shell::search_project_settings),
        (PROJECT_ADD, Shell::add_project),
        (WORKSPACE_BACK, Shell::go_back),
        (WORKSPACE_FORWARD, Shell::go_forward),
        (APP_EXIT, |_, _, cx| cx.quit()),
        (PALETTE_OPEN, Shell::open_palette),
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

/// Adds commands that all do the same to the list, as a plugin would.
#[cfg(test)]
pub(crate) fn join<'a>(cx: &mut App, set: impl Iterator<Item = Declaration<'a>>, handler: Handler) {
    let commands = cx.global_mut::<Commands>();
    let joined = commands.0.register("test", set.map(|one| (one, handler)));
    assert_eq!(joined, Ok(Vec::new()));
}

/// The list, once it was started.
pub(crate) fn list(cx: &App) -> Option<&Registry<Handler>> {
    cx.try_global::<Commands>().map(|commands| &commands.0)
}

/// What the palette that this command opens looks in.
fn opens(name: &str) -> Option<Scope> {
    match name {
        name if name == PALETTE_OPEN.name => Some(Scope::Commands),
        name if name == SETTINGS_SEARCH.name => Some(Scope::Settings),
        name if name == PROJECT_SEARCH.name => Some(Scope::Project),
        name if name == PROJECT_SEARCH_SETTINGS.name => Some(Scope::ProjectSettings),
        _ => None,
    }
}

/// Does what the command asked for does. An open palette goes first, so that the command finds the
/// window as it was; asking for the palette that is open once more does no more than that.
pub(crate) fn run(shell: &mut Shell, asked: &Run, window: &mut Window, cx: &mut Context<Shell>) {
    let closed = shell.close_palette(window, cx);
    if closed.is_some() && closed == opens(&asked.name) {
        return;
    }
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
            ("settings.search", Change::View, "Ctrl+F"),
            ("project.search", Change::View, "Ctrl+Shift+J"),
            ("project.add", Change::Kept, "Ctrl+O"),
            ("workspace.back", Change::View, "Alt+Left"),
            ("workspace.forward", Change::View, "Alt+Right"),
            ("app.exit", Change::Final, "Ctrl+Q"),
            ("palette.open", Change::View, "Ctrl+Shift+P"),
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
        cx.update(crate::kit::init);
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));

        window.dispatch_action(Run::new(SETTINGS_OPEN.name));
        assert!(window.debug_bounds("settings-page").is_some());

        window.dispatch_action(Run::new(WINDOW_TOGGLE_FULL_SCREEN.name));
        window.update(|window, _| assert!(window.is_fullscreen()));
    }

    #[gpui::test]
    fn an_unknown_name_changes_nothing_and_is_logged(cx: &mut TestAppContext) {
        cx.update(start);
        cx.update(crate::kit::init);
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
