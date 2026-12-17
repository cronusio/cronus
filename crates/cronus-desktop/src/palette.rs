//! The command palette: a field that finds the commands of the list by words, and runs one.

use gpui::{
    App, Context, DismissEvent, EventEmitter, FocusHandle, InteractiveElement as _, IntoElement,
    KeyDownEvent, ParentElement as _, Render, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, anchored, deferred, div, point, px,
};

use crate::commands::{self, PALETTE_OPEN, Run};
use crate::kit::{Cancel, Finder, FinderRow, FinderTexts};
use crate::language::{Text, text, title, titles};
use crate::theme;

/// The open palette. It is made anew at every opening and asks to be let go by `DismissEvent`.
pub(crate) struct CommandPalette {
    finder: Finder,
    /// What had the focus when the palette opened.
    before: Option<FocusHandle>,
}

impl EventEmitter<DismissEvent> for CommandPalette {}

impl CommandPalette {
    /// Opens with an empty field, which takes the focus.
    pub(crate) fn open(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let before = window.focused(cx);
        let finder = Finder::new(window, cx);
        window.focus(&finder.focus(cx), cx);
        Self { finder, before }
    }

    /// What the focus goes back to.
    pub(crate) fn before(&self) -> Option<&FocusHandle> {
        self.before.as_ref()
    }

    /// The commands that the text of the field finds, without the one that opens the palette.
    fn rows(&self, cx: &App) -> Vec<FinderRow> {
        let Some(commands) = commands::list(cx) else {
            return Vec::new();
        };
        commands
            .find(&self.finder.text(cx), titles(cx))
            .into_iter()
            .map(|found| (found.command, found.by))
            .filter(|(command, _)| command.name().to_string() != PALETTE_OPEN.name)
            .map(|(command, by)| {
                let name = SharedString::from(command.name().to_string());
                FinderRow {
                    label: title(cx, command.title()).to_owned().into(),
                    note: by.map(Into::into),
                    keys: command.keys().map(|keys| keys.to_string().into()),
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
        let left = ((f32::from(size.width) - theme::PALETTE_WIDTH) / 2.0).round();
        // As many rows as fit, up to the most.
        let around = theme::PALETTE_FIELD_HEIGHT + 3.0 * theme::LINE_THICKNESS;
        let most = theme::PALETTE_ROWS * theme::PALETTE_ROW_HEIGHT + 2.0 * theme::PANEL_PADDING;
        let height = most.min(floor - top - around - theme::SPACE_WIDE);

        let palette = theme::palette(cx);
        let name = text(cx, Text::CommandPalette);
        let rows = self.rows(cx);
        let texts = FinderTexts {
            name: name.into(),
            hint: text(cx, Text::TypeCommand).into(),
            nothing: text(cx, Text::NothingFound).into(),
        };

        let panel = div()
            .id("command-palette")
            .debug_selector(|| "command-palette".into())
            .role(Role::Dialog)
            .aria_label(name)
            .occlude()
            .on_any_mouse_down(|_, _, cx| cx.stop_propagation())
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(theme::PALETTE_WIDTH))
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

#[cfg(test)]
mod tests {
    use cronus_commands::{Change, Declaration, Reach, Title};
    use gpui::{
        KeyUpEvent, Keystroke, Modifiers, TestAppContext, VisualTestContext, point, px, size,
    };

    use crate::commands::{self, PALETTE_OPEN, Run, SETTINGS_OPEN};
    use crate::language::{self, LanguageChoice};
    use crate::shell::Shell;
    use crate::{shortcuts, theme};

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
        open(window);

        for part in [
            "found-settings.open",
            "found-app.exit",
            "found-window.toggle-full-screen",
            "text:Settings",
            "text:Ctrl+,",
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

            assert_eq!(panel.top(), px(top));
            assert_eq!(panel.size.width, px(theme::PALETTE_WIDTH));
            assert_eq!(panel.left(), px((width - theme::PALETTE_WIDTH) / 2.0));
            assert_eq!(field.size.height, px(theme::PALETTE_FIELD_HEIGHT + 1.0));
            let rows = ["found-settings.open", "found-project.add"]
                .map(|row| window.debug_bounds(row).unwrap());
            assert_eq!(rows[1].top() - rows[0].top(), px(theme::PALETTE_ROW_HEIGHT));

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
                change: Change::View,
                reach: Reach::Device,
                keys: None,
            });
            commands::join(cx, set, |_, window, _| window.toggle_fullscreen());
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
        assert_eq!(panel.size.height, px(2.0 + 40.0 + 1.0 + 8.0 + 320.0));
    }
}
