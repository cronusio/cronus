//! The palette: a field that finds by words what a scope holds, and goes to one of them. The scope
//! is the commands, which it runs, the values of one of them, the settings, which it opens, the
//! settings of the shown project or what the shown project holds.

use cronus_commands::{Declaration, Registry, Takes};
use gpui::{
    App, Context, DismissEvent, EventEmitter, FocusHandle, InteractiveElement as _, IntoElement,
    KeyDownEvent, ParentElement as _, Render, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, anchored, deferred, div, point, px,
};

use crate::commands::{self, PALETTE_OPEN, Run};
use crate::kit::{Cancel, Finder, FinderRow, FinderTexts};
use crate::language::{Text, in_use, text, title};
use crate::part::Part as _;
use crate::project_settings_index::{self, GoToProjectSection, ProjectSection};
use crate::settings_index::{self, GoTo, Target};
use crate::sheet::{self, StyledBy as _};
use crate::theme;

/// What the palette looks in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Scope {
    Commands,
    Settings,
    /// The sections of the settings of the shown project.
    ProjectSettings,
    /// What the shown project holds. It holds nothing to find yet.
    Project,
    /// The values of the command of this name, one of which it is told.
    Values(SharedString),
}

impl Scope {
    /// What assistive technology reads of the palette, and what it says in an empty field.
    fn texts(&self, cx: &App) -> (SharedString, SharedString) {
        let (name, hint) = match self {
            Self::Commands => (Text::CommandPalette, Text::TypeCommand),
            Self::Settings => (Text::SearchSettings, Text::TypeSetting),
            Self::ProjectSettings => (Text::SearchProjectSettings, Text::TypeSetting),
            Self::Project => (Text::SearchProject, Text::TypeProject),
            Self::Values(name) => {
                let command = commands::choice_of(name, cx).map(|(command, _)| command.title());
                let name: SharedString = command
                    .map_or("", |command| title(cx, command))
                    .to_owned()
                    .into();
                // The empty field says what is chosen here.
                return (name.clone(), name);
            }
        };
        (text(cx, name).into(), text(cx, hint).into())
    }

    /// What tests find the palette by.
    fn found_by(&self) -> &'static str {
        match self {
            Self::Commands => "command-palette",
            Self::Settings => "settings-palette",
            Self::ProjectSettings => "project-settings-palette",
            Self::Project => "project-palette",
            Self::Values(_) => "values-palette",
        }
    }
}

/// The open palette. It is made anew at every opening and asks to be let go by `DismissEvent`.
pub(crate) struct CommandPalette {
    scope: Scope,
    finder: Finder,
    /// What the settings hold, when that is what the palette looks in.
    settings: Registry<Target>,
    /// What the settings of the shown project hold, when that is what the palette looks in.
    project_settings: Registry<ProjectSection>,
    /// The values of a command, when they are what the palette looks in.
    values: Registry<Run>,
    /// What had the focus when the palette opened.
    before: Option<FocusHandle>,
}

impl EventEmitter<DismissEvent> for CommandPalette {}

impl CommandPalette {
    /// Opens with an empty field, which takes the focus.
    pub(crate) fn open(scope: Scope, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let before = window.focused(cx);
        // A list of values opens at the one in force, so that taking it at once changes nothing.
        let start = match &scope {
            Scope::Values(name) => commands::choice_of(name, cx)
                .and_then(|(command, now)| command.values().position(|value| value.code == now)),
            _ => None,
        };
        let finder = Finder::new(window, cx).starting_at(start);
        window.focus(&finder.focus(cx), cx);
        let settings = match scope {
            Scope::Settings => settings_index::index(),
            _ => Registry::default(),
        };
        let values = match &scope {
            Scope::Values(name) => values_of(name, cx),
            _ => Registry::default(),
        };
        let project_settings = match scope {
            Scope::ProjectSettings => project_settings_index::index(),
            _ => Registry::default(),
        };
        Self {
            scope,
            finder,
            settings,
            project_settings,
            values,
            before,
        }
    }

    pub(crate) fn scope(&self) -> &Scope {
        &self.scope
    }

    /// What the focus goes back to.
    pub(crate) fn before(&self) -> Option<&FocusHandle> {
        self.before.as_ref()
    }

    /// What the text of the field finds in the scope.
    fn rows(&self, cx: &App) -> Vec<FinderRow> {
        match &self.scope {
            Scope::Commands => self.commands(cx),
            Scope::Settings => self.settings(cx),
            Scope::ProjectSettings => self.project_settings(cx),
            // The features of a project are not there yet.
            Scope::Project => Vec::new(),
            Scope::Values(command) => self.values(command, cx),
        }
    }

    /// The values of the command that the text finds, the one in force marked.
    fn values(&self, command: &str, cx: &App) -> Vec<FinderRow> {
        let now = commands::choice_of(command, cx).map(|(_, now)| now);
        self.values
            .find(&self.finder.text(cx), in_use(cx))
            .into_iter()
            .map(|found| {
                let code = found.command.name().verb();
                FinderRow {
                    name: code.to_owned().into(),
                    label: title(cx, found.command.title()).to_owned().into(),
                    note: None,
                    keys: None,
                    in_force: (now == Some(code)).then(|| text(cx, Text::InForce).into()),
                    action: Box::new(found.command.handler().clone()),
                }
            })
            .collect()
    }

    /// The pages and cards of the settings that the text finds. A card says whose page it is on.
    fn settings(&self, cx: &App) -> Vec<FinderRow> {
        self.settings
            .find(&self.finder.text(cx), in_use(cx))
            .into_iter()
            .map(|found| {
                let target = *found.command.handler();
                FinderRow {
                    name: target.name().into(),
                    label: title(cx, found.command.title()).to_owned().into(),
                    note: match target {
                        Target::Card(card) => Some(text(cx, card.section().name()).into()),
                        Target::Section(_) => None,
                    },
                    keys: None,
                    in_force: None,
                    action: Box::new(GoTo::new(target)),
                }
            })
            .collect()
    }

    /// The sections of the settings of the project that the text finds.
    fn project_settings(&self, cx: &App) -> Vec<FinderRow> {
        self.project_settings
            .find(&self.finder.text(cx), in_use(cx))
            .into_iter()
            .map(|found| {
                let section = *found.command.handler();
                FinderRow {
                    name: section.id().into(),
                    label: title(cx, found.command.title()).to_owned().into(),
                    note: None,
                    keys: None,
                    in_force: None,
                    action: Box::new(GoToProjectSection::new(section)),
                }
            })
            .collect()
    }

    /// The commands that the text finds, without the one that opens the palette.
    fn commands(&self, cx: &App) -> Vec<FinderRow> {
        let Some(commands) = commands::list(cx) else {
            return Vec::new();
        };
        commands
            .find(&self.finder.text(cx), in_use(cx))
            .into_iter()
            .map(|found| (found.command, found.by))
            .filter(|(command, _)| command.name().to_string() != PALETTE_OPEN.name)
            .map(|(command, by)| {
                let name = SharedString::from(command.name().to_string());
                FinderRow {
                    label: title(cx, command.title()).to_owned().into(),
                    note: by.map(Into::into),
                    keys: command.keys().map(|keys| keys.to_string().into()),
                    in_force: None,
                    action: Box::new(Run::new(name.clone())),
                    name,
                }
            })
            .collect()
    }
}

impl Render for CommandPalette {
    /// The panel and, under it, a layer over the whole window that closes it on a press elsewhere.
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let size = window.viewport_size();
        let ceiling = theme::title_strip_height(cx);
        let floor = f32::from(size.height) - theme::status_bar_height(cx);
        let top = ceiling + ((floor - ceiling) * theme::PALETTE_DROP).round();
        let parts = sheet::command_palette(cx);
        let width = parts.frame.width.unwrap_or_default();
        let left = ((f32::from(size.width) - width) / 2.0).round();
        // As many rows as fit, up to the most.
        let field = parts.field.height.unwrap_or_default();
        let row = parts.row.height.unwrap_or_default();
        let around = field + 3.0 * theme::LINE_THICKNESS;
        let most = theme::PALETTE_ROWS * row + 2.0 * theme::PANEL_PADDING;
        let height = most.min(floor - top - around - theme::SPACE_WIDE);

        let palette = theme::palette(cx);
        let (name, hint) = self.scope.texts(cx);
        let rows = self.rows(cx);
        let texts = FinderTexts {
            name: name.clone(),
            hint,
            nothing: text(cx, Text::NothingFound).into(),
        };

        let panel = div()
            .id(self.scope.found_by())
            .part({
                let found_by = self.scope.found_by();
                move || found_by.into()
            })
            .role(Role::Dialog)
            .aria_label(name)
            .occlude()
            .on_any_mouse_down(|_, _, cx| cx.stop_propagation())
            .absolute()
            .left(px(left))
            .top(px(top))
            .styled_by(&parts.frame)
            .rounded(px(theme::block_radius(cx)))
            .border(px(theme::LINE_THICKNESS))
            .border_color(palette.line)
            .bg(palette.popup)
            .child(self.finder.element(rows, texts, height, window, cx));

        deferred(
            anchored().position(point(px(0.0), px(0.0))).child(
                div()
                    // Before the list sees it, which would do nothing with it.
                    .capture_action(cx.listener(|_, _: &Cancel, _, cx| {
                        cx.stop_propagation();
                        cx.emit(DismissEvent);
                    }))
                    // Tab has nowhere to go but out of the palette.
                    .on_key_down(|event: &KeyDownEvent, _, cx| {
                        if event.keystroke.key == "tab" {
                            cx.stop_propagation();
                        }
                    })
                    .occlude()
                    .on_any_mouse_down(cx.listener(|_, _, _, cx| {
                        cx.stop_propagation();
                        cx.emit(DismissEvent);
                    }))
                    .w(size.width)
                    .h(size.height)
                    .child(panel),
            ),
        )
        .with_priority(1)
    }
}

/// The values of a command, as a list to find them in by their titles. What stands behind each is
/// asking for the command with it.
fn values_of(name: &SharedString, cx: &App) -> Registry<Run> {
    let mut registry = Registry::default();
    let Some((command, _)) = commands::choice_of(name, cx) else {
        return registry;
    };
    let names: Vec<_> = command
        .values()
        .map(|value| (format!("value.{}", value.code), value))
        .collect();
    let set = names.iter().map(|(own, value)| {
        let declaration = Declaration {
            name: own,
            title: value.title,
            words: &[],
            takes: Takes::Nothing,
            change: command.change(),
            reach: command.reach(),
            keys: None,
        };
        (declaration, Run::with(name.clone(), value.code.to_owned()))
    });
    if let Err(refusal) = registry.register(command.owner(), set) {
        tracing::warn!(%refusal, "the values of a command cannot be offered");
    }
    registry
}

#[cfg(test)]
mod tests {
    use cronus_commands::{Change, Declaration, Reach, Takes, Title};
    use gpui::{
        KeyUpEvent, Keystroke, Modifiers, TestAppContext, VisualTestContext, point, px, size,
    };

    use cronus_core::{COLOR_SCHEME_CHOOSE, LANGUAGE_CHOOSE, THEME_CHOOSE};

    use crate::appearance::{self, ColorScheme, Theme};
    use crate::commands::{self, PALETTE_OPEN, Run, SETTINGS_OPEN};
    use crate::language::{self, LanguageChoice};
    use crate::shell::Shell;
    use crate::shortcuts;

    fn window(cx: &mut TestAppContext) -> &mut VisualTestContext {
        cx.update(|cx| {
            crate::kit::init(cx);
            commands::start(cx);
            shortcuts::bind(cx);
        });
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));
        window.simulate_resize(size(px(640.0), px(400.0)));
        window
    }

    fn shown(window: &mut VisualTestContext, part: &'static str) -> bool {
        window.debug_bounds(part).is_some()
    }

    fn open(window: &mut VisualTestContext) {
        window.simulate_keystrokes("ctrl-shift-p");
        assert!(shown(window, "command-palette"));
    }

    fn click(window: &mut VisualTestContext, part: &'static str) {
        let bounds = window.debug_bounds(part).unwrap();
        window.simulate_click(bounds.center(), Modifiers::default());
    }

    #[gpui::test]
    fn it_lists_the_commands_without_itself(cx: &mut TestAppContext) {
        let window = window(cx);
        // High enough for as many rows as are ever in sight.
        window.simulate_resize(size(px(1280.0), px(1000.0)));
        open(window);

        for part in [
            "found-settings.open",
            "found-project.create",
            "text:Settings",
            "text:Ctrl+,",
        ] {
            assert!(shown(window, part), "{part}");
        }
        window.simulate_keystrokes("up");
        for part in [
            "found-theme.choose",
            "found-app.exit",
            "found-window.toggle-full-screen",
        ] {
            assert!(shown(window, part), "{part}");
        }
        assert!(!shown(window, "found-palette.open"));
        assert!(!shown(window, "text:Nothing found"));
    }

    #[gpui::test]
    fn a_command_is_found_and_run_by_enter(cx: &mut TestAppContext) {
        let window = window(cx);
        open(window);

        window.simulate_input("sett");
        assert!(shown(window, "found-settings.open"));
        assert!(!shown(window, "found-app.exit"));
        window.simulate_keystrokes("enter");

        assert!(!shown(window, "command-palette"));
        assert!(shown(window, "settings-page"));
        // The keyboard is in the settings.
        window.simulate_keystrokes("escape");
        assert!(!shown(window, "settings-page"));
    }

    #[gpui::test]
    fn what_it_was_found_by_stands_beside_the_title(cx: &mut TestAppContext) {
        let window = window(cx);
        window.update(|_, cx| language::choose(cx, LanguageChoice::Russian));
        open(window);

        window.simulate_input("screen");
        assert!(shown(window, "text:Во весь экран"));
        assert!(shown(window, "text:Toggle Full Screen"));
    }

    #[gpui::test]
    fn a_press_on_a_row_runs_it(cx: &mut TestAppContext) {
        let window = window(cx);
        open(window);
        // Among all the commands its row may lie under the edge of the list.
        window.simulate_input("screen");

        click(window, "found-window.toggle-full-screen");

        assert!(!shown(window, "command-palette"));
        window.update(|window, _| assert!(window.is_fullscreen()));
    }

    #[gpui::test]
    fn the_arrows_go_around_the_ends(cx: &mut TestAppContext) {
        let window = window(cx);
        open(window);
        window.simulate_keystrokes("up enter");
        // The last one, unless the development build adds its own after it.
        #[cfg(not(feature = "devtools"))]
        window.update(|window, _| assert!(window.is_fullscreen()));

        open(window);
        window.simulate_keystrokes("up down enter");
        assert!(shown(window, "settings-page"));
    }

    #[gpui::test]
    fn another_text_chooses_the_first_row_again(cx: &mut TestAppContext) {
        let window = window(cx);
        open(window);

        window.simulate_keystrokes("down down");
        window.simulate_input("e");
        window.simulate_keystrokes("backspace enter");

        assert!(shown(window, "settings-page"));
    }

    #[gpui::test]
    fn each_way_of_closing_leaves_the_window_as_it_was(cx: &mut TestAppContext) {
        let window = window(cx);

        open(window);
        // Escape does not stop at emptying the field.
        window.simulate_input("sett");
        window.simulate_keystrokes("escape");
        assert!(!shown(window, "command-palette"));

        open(window);
        window.simulate_keystrokes("ctrl-shift-p");
        assert!(!shown(window, "command-palette"));

        open(window);
        window.simulate_click(point(px(10.0), px(200.0)), Modifiers::default());
        assert!(!shown(window, "command-palette"));

        // A press inside is none of them, and Tab does not leave.
        open(window);
        click(window, "finder-field");
        window.simulate_keystrokes("tab");
        window.simulate_input("sett");
        assert!(shown(window, "command-palette"));
        assert!(!shown(window, "found-app.exit"));
        assert!(!shown(window, "settings-page"));
    }

    #[gpui::test]
    fn it_takes_the_place_of_an_open_menu_and_gives_the_focus_back(cx: &mut TestAppContext) {
        let window = window(cx);
        click(window, "menu-button");
        open(window);
        assert!(!shown(window, "menu-panel"));

        window.simulate_keystrokes("escape");
        // The button of the menu has the focus, as after leaving the menu.
        window.simulate_keystrokes("enter");
        window.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse("enter").unwrap(),
        });
        assert!(shown(window, "menu-panel"));
    }

    #[gpui::test]
    fn it_closes_the_version_panel_and_the_list_of_a_field(cx: &mut TestAppContext) {
        let window = window(cx);
        click(window, "version-item");
        assert!(shown(window, "version-panel"));
        open(window);
        assert!(!shown(window, "version-panel"));
        window.simulate_keystrokes("escape");

        window.dispatch_action(Run::new(SETTINGS_OPEN.name));
        click(window, "text:General");
        click(window, "language-field");
        assert!(shown(window, "language-Russian"));
        open(window);
        assert!(!shown(window, "language-Russian"));
        window.simulate_keystrokes("escape");
        assert!(shown(window, "settings-page"));
    }

    /// Finds the command of the theme and asks for it.
    fn ask_for_a_theme(window: &mut VisualTestContext) {
        open(window);
        window.simulate_input("choose theme");
        window.simulate_keystrokes("enter");
        window.run_until_parked();
        assert!(!shown(window, "command-palette"));
        assert!(shown(window, "values-palette"));
    }

    fn theme_of(window: &mut VisualTestContext) -> Theme {
        window.update(|_, cx| appearance::theme(cx))
    }

    #[gpui::test]
    fn a_command_that_takes_a_value_offers_them_all(cx: &mut TestAppContext) {
        let window = window(cx);
        ask_for_a_theme(window);
        for theme in Theme::ALL {
            let row: &'static str = match theme {
                Theme::Cronus => "found-cronus",
                Theme::Nord => "found-nord",
                Theme::Catppuccin => "found-catppuccin",
                Theme::Gruvbox => "found-gruvbox",
            };
            assert!(shown(window, row), "{row}");
        }

        window.simulate_input("nor");
        assert!(!shown(window, "found-cronus"));
        window.simulate_keystrokes("enter");

        assert!(!shown(window, "values-palette"));
        assert_eq!(theme_of(window), Theme::Nord);
    }

    #[gpui::test]
    fn the_value_in_force_is_marked_and_chosen_first(cx: &mut TestAppContext) {
        let window = window(cx);
        window.dispatch_action(Run::with(THEME_CHOOSE.name, "catppuccin"));
        assert_eq!(theme_of(window), Theme::Catppuccin);

        ask_for_a_theme(window);
        let row = window.debug_bounds("found-catppuccin").unwrap();
        let mark = window.debug_bounds("found-in-force").unwrap();
        assert!(row.contains(&mark.center()), "{row:?} {mark:?}");

        // Taking it at once changes nothing.
        window.simulate_keystrokes("enter");
        assert_eq!(theme_of(window), Theme::Catppuccin);

        // The next one stands right after it.
        ask_for_a_theme(window);
        window.simulate_keystrokes("down enter");
        assert_eq!(theme_of(window), Theme::Gruvbox);
    }

    #[gpui::test]
    fn asking_once_more_for_the_values_that_are_open_closes_them(cx: &mut TestAppContext) {
        let window = window(cx);
        window.dispatch_action(Run::new(THEME_CHOOSE.name));
        assert!(shown(window, "values-palette"));
        window.dispatch_action(Run::new(THEME_CHOOSE.name));
        assert!(!shown(window, "values-palette"));
    }

    #[gpui::test]
    fn leaving_the_values_changes_nothing(cx: &mut TestAppContext) {
        let window = window(cx);
        ask_for_a_theme(window);
        window.simulate_keystrokes("down escape");
        assert!(!shown(window, "values-palette"));
        assert_eq!(theme_of(window), Theme::Cronus);
    }

    #[gpui::test]
    fn a_command_is_found_by_its_values(cx: &mut TestAppContext) {
        let window = window(cx);
        open(window);
        window.simulate_input("gruv");
        assert!(shown(window, "found-theme.choose"));
        // What it was found by stands beside its title.
        assert!(shown(window, "text:Gruvbox"));
    }

    #[gpui::test]
    fn the_language_is_chosen_from_the_palette(cx: &mut TestAppContext) {
        let window = window(cx);
        window.dispatch_action(Run::new(LANGUAGE_CHOOSE.name));
        window.simulate_input("рус");
        window.simulate_keystrokes("enter");
        window.update(|_, cx| assert_eq!(language::choice(cx), LanguageChoice::Russian));

        // The values of another command take the place of these.
        window.dispatch_action(Run::new(COLOR_SCHEME_CHOOSE.name));
        assert!(shown(window, "text:Тёмная"));
        window.simulate_input("тем");
        window.simulate_keystrokes("enter");
        window.update(|_, cx| assert_eq!(appearance::color_scheme(cx), ColorScheme::Dark));
    }

    #[gpui::test]
    fn the_shortcuts_of_the_window_work_and_close_it(cx: &mut TestAppContext) {
        let window = window(cx);
        open(window);

        window.simulate_keystrokes("ctrl-,");

        assert!(shown(window, "settings-page"));
        assert!(!shown(window, "command-palette"));
    }

    #[gpui::test]
    fn nothing_found_is_said_and_enter_does_nothing(cx: &mut TestAppContext) {
        let window = window(cx);
        open(window);

        window.simulate_input("zzz");
        assert!(shown(window, "text:Nothing found"));
        window.simulate_keystrokes("enter");
        assert!(shown(window, "command-palette"));
        assert!(shown(window, "text:Nothing found"));

        window.simulate_keystrokes("backspace backspace backspace");
        assert!(shown(window, "found-settings.open"));
        // The first row is chosen again.
        window.simulate_keystrokes("enter");
        assert!(shown(window, "settings-page"));
    }

    #[gpui::test]
    fn it_has_its_place_and_sizes_between_the_strips(cx: &mut TestAppContext) {
        let window = window(cx);
        for (width, height, top) in [(640.0, 400.0, 75.0), (1280.0, 800.0, 125.0)] {
            window.simulate_resize(size(px(width), px(height)));
            open(window);
            let panel = window.debug_bounds("command-palette").unwrap();
            let field = window.debug_bounds("finder-field").unwrap();
            let parts = window.update(|_, cx| crate::sheet::command_palette(cx));
            let wide = parts.frame.width.unwrap();

            assert_eq!(panel.top(), px(top));
            assert_eq!(panel.size.width, px(wide));
            assert_eq!(panel.left(), px(((width - wide) / 2.0).round()));
            assert_eq!(field.size.height, px(parts.field.height.unwrap() + 1.0));
            let rows = ["found-settings.open", "found-settings.search"]
                .map(|row| window.debug_bounds(row).unwrap());
            assert_eq!(rows[1].top() - rows[0].top(), px(parts.row.height.unwrap()));

            // The top stays while the list shrinks.
            window.simulate_input("zzz");
            assert_eq!(
                window.debug_bounds("command-palette").unwrap().top(),
                px(top)
            );
            window.simulate_keystrokes("escape");
        }
    }

    /// Twenty more commands.
    fn join_many(window: &mut VisualTestContext) {
        window.update(|window, cx| {
            let texts: Vec<_> = (1..=20)
                .map(|at| (format!("many.run-{at}"), format!("Many {at}")))
                .collect();
            let set = texts.iter().map(|(name, title)| Declaration {
                name,
                title: Title {
                    english: title,
                    russian: title,
                },
                words: &[],
                takes: Takes::Nothing,
                change: Change::View,
                reach: Reach::Device,
                keys: None,
            });
            commands::join(
                cx,
                set,
                commands::Handler::Act(|_, window, _| window.toggle_fullscreen()),
            );
            window.refresh();
        });
        window.run_until_parked();
    }

    #[gpui::test]
    fn a_long_list_stays_above_the_status_bar_and_follows_the_choice(cx: &mut TestAppContext) {
        let window = window(cx);
        open(window);
        // What joins while the palette is open is found at once.
        join_many(window);

        let panel = window.debug_bounds("command-palette").unwrap();
        let bar = window.debug_bounds("status-bar").unwrap();
        assert!(panel.bottom() < bar.top(), "{panel:?}");
        assert!(!shown(window, "found-many.run-20"));

        window.simulate_keystrokes("up");
        let last = window.debug_bounds("found-many.run-20").unwrap();
        assert!(last.bottom() <= panel.bottom(), "{last:?}");
        window.simulate_keystrokes("enter");
        window.update(|window, _| assert!(window.is_fullscreen()));

        // In a window with the room ten rows are in sight.
        window.simulate_resize(size(px(1280.0), px(800.0)));
        window.dispatch_action(Run::new(PALETTE_OPEN.name));
        let panel = window.debug_bounds("command-palette").unwrap();
        let parts = window.update(|_, cx| crate::sheet::command_palette(cx));
        let (field, row) = (parts.field.height.unwrap(), parts.row.height.unwrap());
        // The edge of the panel, the field with its line, the room of the list and its rows.
        assert_eq!(panel.size.height, px(2.0 + field + 1.0 + 8.0 + 10.0 * row));
    }

    /// Opens the search of the settings by its keys.
    fn search(window: &mut VisualTestContext) {
        window.simulate_keystrokes("ctrl-f");
        assert!(shown(window, "settings-palette"));
    }

    #[gpui::test]
    fn the_keys_open_the_settings_and_the_search_in_them(cx: &mut TestAppContext) {
        let window = window(cx);
        window.simulate_resize(size(px(1280.0), px(800.0)));

        search(window);

        assert!(shown(window, "settings-page"));
        assert!(!shown(window, "command-palette"));
        // Every page and every card is there before a word is typed.
        for part in [
            "found-section.onboarding",
            "found-section.general",
            "found-card.language",
            "found-card.updates",
        ] {
            assert!(shown(window, part), "{part}");
        }
        // The last page stands below the rows in sight, a step up from the first.
        window.simulate_keystrokes("up");
        assert!(shown(window, "found-section.notifications"));

        // The keys that opened it close it, and the settings stay.
        window.simulate_keystrokes("ctrl-f");
        assert!(!shown(window, "settings-palette"));
        assert!(shown(window, "settings-page"));
    }

    #[gpui::test]
    fn a_card_is_found_and_the_page_scrolls_to_it(cx: &mut TestAppContext) {
        let window = window(cx);
        // Tall enough to reach the section by a press, then as short as a window gets.
        window.simulate_resize(size(px(640.0), px(1000.0)));
        window.dispatch_action(Run::new(SETTINGS_OPEN.name));
        click(window, "settings-section-Appearance");
        window.simulate_resize(size(px(640.0), px(400.0)));
        let content = window.debug_bounds("settings-content").unwrap();
        let card = window.debug_bounds("settings-tabs-card").unwrap();
        assert!(card.bottom() > content.bottom(), "{card:?} {content:?}");

        search(window);
        window.simulate_input("tabs");
        assert!(shown(window, "found-card.project-tabs"));
        assert!(!shown(window, "found-section.general"));
        window.simulate_keystrokes("enter");
        window.run_until_parked();

        assert!(!shown(window, "settings-palette"));
        let card = window.debug_bounds("settings-tabs-card").unwrap();
        assert!(
            card.top() >= content.top() && card.bottom() <= content.bottom(),
            "{card:?} {content:?}"
        );
    }

    #[gpui::test]
    fn a_page_is_found_and_opened_from_another_one(cx: &mut TestAppContext) {
        let window = window(cx);
        window.dispatch_action(Run::new(SETTINGS_OPEN.name));
        assert!(shown(window, "settings-card"));

        search(window);
        window.simulate_input("appear");
        click(window, "found-section.appearance");

        assert!(!shown(window, "settings-palette"));
        assert!(shown(window, "settings-tabs-card"));
        assert!(!shown(window, "text:Interface language"));
    }

    #[gpui::test]
    fn the_search_works_from_the_main_view_and_in_either_language(cx: &mut TestAppContext) {
        let window = window(cx);
        window.update(|_, cx| language::choose(cx, LanguageChoice::Russian));
        assert!(!shown(window, "settings-page"));

        search(window);
        assert!(shown(window, "settings-page"));
        window.simulate_input("вкладки");
        assert!(shown(window, "found-card.project-tabs"));
        assert!(shown(window, "text:Вкладки проектов"));
        // The words of the other language find it as well.
        window.simulate_keystrokes(
            "backspace backspace backspace backspace backspace backspace backspace",
        );
        window.simulate_input("tabs");
        assert!(shown(window, "found-card.project-tabs"));
        window.simulate_keystrokes("enter");

        assert!(shown(window, "settings-tabs-card"));
    }

    #[gpui::test]
    fn nothing_found_in_the_settings_is_said(cx: &mut TestAppContext) {
        let window = window(cx);
        search(window);

        window.simulate_input("zzz");

        assert!(shown(window, "text:Nothing found"));
        window.simulate_keystrokes("enter");
        assert!(shown(window, "settings-palette"));
    }

    #[gpui::test]
    fn each_search_takes_the_place_of_the_other(cx: &mut TestAppContext) {
        let window = window(cx);
        search(window);

        window.simulate_keystrokes("ctrl-shift-p");
        assert!(shown(window, "command-palette"));
        assert!(!shown(window, "settings-palette"));
        // The search is a command too, and the palette gives way to it.
        window.simulate_input("search");
        window.simulate_keystrokes("enter");
        assert!(shown(window, "settings-palette"));
        assert!(!shown(window, "command-palette"));

        window.simulate_keystrokes("escape");
        assert!(!shown(window, "settings-palette"));
        assert!(shown(window, "settings-page"));
    }

    #[gpui::test]
    fn the_search_of_the_project_and_the_other_palettes_swap(cx: &mut TestAppContext) {
        let window = window(cx);

        window.simulate_keystrokes("ctrl-shift-j");
        assert!(shown(window, "project-palette"));
        window.simulate_keystrokes("ctrl-shift-p");
        assert!(shown(window, "command-palette") && !shown(window, "project-palette"));
        window.simulate_input("search project");
        window.simulate_keystrokes("enter");
        assert!(shown(window, "project-palette") && !shown(window, "command-palette"));

        window.simulate_keystrokes("ctrl-f");
        assert!(shown(window, "settings-palette") && !shown(window, "project-palette"));
    }

    #[gpui::test]
    fn the_button_of_the_settings_opens_it_and_gets_the_focus_back(cx: &mut TestAppContext) {
        let window = window(cx);
        window.dispatch_action(Run::new(SETTINGS_OPEN.name));

        click(window, "settings-search");
        assert!(shown(window, "settings-palette"));
        window.simulate_keystrokes("escape");
        assert!(!shown(window, "settings-palette"));

        // The keyboard is on the button again.
        window.simulate_keystrokes("enter");
        window.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse("enter").unwrap(),
        });
        assert!(shown(window, "settings-palette"));
    }
}
