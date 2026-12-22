//! The commands of Cronus, and how one is run from the menu, by its keys or by its name.

#[cfg(feature = "devtools")]
use cronus_commands::{Change, Reach, Takes, Title};
use cronus_commands::{Command, Declaration, Registry};
pub(crate) use cronus_core::{
    APP_EXIT, HELP_CHECK_UPDATES, HELP_DOCUMENTATION, HELP_REPORT_PROBLEM, HELP_WHATS_NEW,
    PALETTE_OPEN, PROJECT_ADD, PROJECT_CREATE, PROJECT_SEARCH, PROJECT_SEARCH_SETTINGS,
    SETTINGS_OPEN, SETTINGS_SEARCH, WINDOW_TOGGLE_FULL_SCREEN, WORKSPACE_BACK, WORKSPACE_FORWARD,
};
use cronus_core::{
    COLOR_SCHEME_CHOOSE, ColorScheme, LANGUAGE_CHOOSE, LanguageChoice, THEME_CHOOSE, Theme,
};
use gpui::{Action, App, Context, Global, SharedString, Window};

use crate::appearance;
use crate::language;
use crate::palette::Scope;
use crate::settings;
use crate::shell::Shell;

/// What a command does in the main window.
#[derive(Clone, Copy)]
pub(crate) enum Handler {
    Act(fn(&mut Shell, &mut Window, &mut Context<Shell>)),
    /// It puts one of its values in force, and the palette offers them to who names none.
    Choose {
        /// The code of the value in force.
        now: fn(&App) -> &'static str,
        /// Puts the value of a code in force; the code is one of those declared.
        choose: fn(&str, &mut App),
    },
}

/// Asks for the command with this name. GPUI fixes its list of actions when the program is built, so
/// one action stands for every command, those that arrive later included.
#[derive(Clone, Debug, PartialEq, Action)]
#[action(namespace = cronus, no_json)]
pub(crate) struct Run {
    name: SharedString,
    /// The code of the value the command is told.
    value: Option<SharedString>,
}

impl Run {
    pub(crate) fn new(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            value: None,
        }
    }

    /// Asks for a command that takes a value.
    pub(crate) fn with(name: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            value: Some(value.into()),
        }
    }
}

/// The commands that can be asked for now.
#[derive(Default)]
struct Commands(Registry<Handler>);

impl Global for Commands {}

#[cfg(feature = "devtools")]
const DEVTOOLS_TOGGLE_INSPECTOR: Declaration = Declaration {
    name: "devtools.toggle-inspector",
    title: Title {
        english: "Toggle Inspector",
        russian: "Инспектор интерфейса",
    },
    words: &["devtools"],
    takes: Takes::Nothing,
    change: Change::View,
    reach: Reach::Device,
    keys: Some("ctrl-alt-i"),
};

#[cfg(feature = "devtools")]
pub(crate) const DEVTOOLS_COMMENT: Declaration = Declaration {
    name: "devtools.comment",
    title: Title {
        english: "Comment on the Interface",
        russian: "Комментировать интерфейс",
    },
    words: &["devtools", "feedback", "замечание", "правка"],
    takes: Takes::Nothing,
    change: Change::View,
    reach: Reach::Device,
    keys: Some("ctrl-alt-c"),
};

/// The pages of the project that the commands of help open in the browser of the person.
mod pages {
    pub(super) const DOCUMENTATION: &str = "https://cronusio.github.io/cronus/";
    pub(super) const CHANGES: &str = "https://github.com/cronusio/cronus/blob/master/CHANGELOG.md";
    pub(super) const PROBLEMS: &str = "https://github.com/cronusio/cronus/issues/new/choose";
}

/// The commands Cronus brings, each with what it does.
fn own() -> Vec<(Declaration<'static>, Handler)> {
    use Handler::{Act, Choose};

    vec![
        (SETTINGS_OPEN, Act(Shell::open_settings)),
        (SETTINGS_SEARCH, Act(Shell::search_settings)),
        (PROJECT_SEARCH, Act(Shell::search_project)),
        (PROJECT_SEARCH_SETTINGS, Act(Shell::search_project_settings)),
        (PROJECT_ADD, Act(Shell::add_project)),
        (PROJECT_CREATE, Act(Shell::create_project)),
        (WORKSPACE_BACK, Act(Shell::go_back)),
        (WORKSPACE_FORWARD, Act(Shell::go_forward)),
        (
            THEME_CHOOSE,
            Choose {
                now: |cx| appearance::theme(cx).code(),
                choose: |code, cx| {
                    if let Some(theme) = Theme::from_code(code) {
                        settings::choose_theme(cx, theme);
                    }
                },
            },
        ),
        (
            COLOR_SCHEME_CHOOSE,
            Choose {
                now: |cx| appearance::color_scheme(cx).code(),
                choose: |code, cx| {
                    if let Some(scheme) = ColorScheme::from_code(code) {
                        settings::choose_color_scheme(cx, scheme);
                    }
                },
            },
        ),
        (
            LANGUAGE_CHOOSE,
            Choose {
                now: |cx| language::choice(cx).code(),
                choose: |code, cx| {
                    if let Some(choice) = LanguageChoice::from_code(code) {
                        settings::choose_language(cx, choice);
                    }
                },
            },
        ),
        (
            HELP_DOCUMENTATION,
            Act(|_, _, cx| cx.open_url(pages::DOCUMENTATION)),
        ),
        (HELP_WHATS_NEW, Act(|_, _, cx| cx.open_url(pages::CHANGES))),
        (
            HELP_REPORT_PROBLEM,
            Act(|_, _, cx| cx.open_url(pages::PROBLEMS)),
        ),
        (HELP_CHECK_UPDATES, Act(Shell::check_for_updates)),
        (APP_EXIT, Act(|_, _, cx| cx.quit())),
        (PALETTE_OPEN, Act(Shell::open_palette)),
        (
            WINDOW_TOGGLE_FULL_SCREEN,
            Act(|_, window, _| window.toggle_fullscreen()),
        ),
        #[cfg(feature = "devtools")]
        (DEVTOOLS_COMMENT, Act(Shell::comment)),
        #[cfg(feature = "devtools")]
        (
            DEVTOOLS_TOGGLE_INSPECTOR,
            Act(|_, window, cx| {
                window.dispatch_action(Box::new(gpui_devtools::ToggleInspector), cx);
            }),
        ),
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

/// The command of this name, when it is one that offers values, with the code of the one in force.
pub(crate) fn choice_of<'a>(
    name: &str,
    cx: &'a App,
) -> Option<(&'a Command<Handler>, &'static str)> {
    let command = list(cx)?.get(name)?;
    match command.handler() {
        Handler::Choose { now, .. } => Some((command, now(cx))),
        Handler::Act(_) => None,
    }
}

/// What the palette that this command opens looks in.
fn opens(name: &SharedString, cx: &App) -> Option<Scope> {
    match name.as_ref() {
        name if name == PALETTE_OPEN.name => Some(Scope::Commands),
        name if name == SETTINGS_SEARCH.name => Some(Scope::Settings),
        name if name == PROJECT_SEARCH.name => Some(Scope::Project),
        name if name == PROJECT_SEARCH_SETTINGS.name => Some(Scope::ProjectSettings),
        _ => choice_of(name, cx).map(|_| Scope::Values(name.clone())),
    }
}

/// Does what the command asked for does. An open palette goes first, so that the command finds the
/// window as it was; asking for the palette that is open once more does no more than that.
pub(crate) fn run(shell: &mut Shell, asked: &Run, window: &mut Window, cx: &mut Context<Shell>) {
    // The window is commented as it is, with whatever is open in it.
    #[cfg(feature = "devtools")]
    if asked.name == DEVTOOLS_COMMENT.name {
        return shell.comment(window, cx);
    }
    let closed = shell.close_palette(window, cx);
    if asked.value.is_none() && closed.is_some() && closed == opens(&asked.name, cx) {
        return;
    }
    // A dialog goes as well, but neither for itself nor for what only changes the window.
    if asked.name != PROJECT_CREATE.name && asked.name != WINDOW_TOGGLE_FULL_SCREEN.name {
        shell.close_dialog(window, cx);
    }
    let Some(command) = list(cx).and_then(|commands| commands.get(&asked.name)) else {
        tracing::warn!(name = %asked.name, "there is no such command");
        return;
    };
    // Copied out, since the handler is given all of the application.
    match (*command.handler(), &asked.value) {
        (Handler::Act(act), _) => act(shell, window, cx),
        (Handler::Choose { .. }, None) => shell.choose_value(asked.name.clone(), window, cx),
        (Handler::Choose { choose, .. }, Some(value)) => {
            if command.value(value).is_some() {
                choose(value, cx);
            } else {
                tracing::warn!(name = %asked.name, %value, "the command has no such value");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use cronus_commands::{Change, Reach, Registry};
    use cronus_core::OFFERS;
    use gpui::TestAppContext;

    use super::{
        APP_EXIT, Handler, Run, SETTINGS_OPEN, THEME_CHOOSE, Theme, WINDOW_TOGGLE_FULL_SCREEN,
        appearance, list, own, start,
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
            ("project.create", Change::Kept, "Ctrl+Shift+N"),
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

    #[test]
    fn every_command_is_here_but_those_of_the_command_line() {
        let here: Vec<_> = own().iter().map(|(declared, _)| declared.name).collect();
        let elsewhere: Vec<_> = OFFERS
            .iter()
            .map(|offered| offered.name)
            .filter(|name| !here.contains(name))
            .collect();

        assert_eq!(elsewhere, ["project.list", "project.close"]);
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
    fn an_unknown_value_changes_nothing_and_is_logged(cx: &mut TestAppContext) {
        cx.update(start);
        cx.update(crate::kit::init);
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));

        let log = Log::record(|| window.dispatch_action(Run::with(THEME_CHOOSE.name, "plaid")));

        assert_eq!(log.matches("WARN").count(), 1, "{log}");
        assert!(log.contains("plaid"));
        window.update(|_, cx| assert_eq!(appearance::theme(cx), Theme::Cronus));
        assert!(window.debug_bounds("values-palette").is_none());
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
