//! The main menu: the button with three dots in the title strip and the lists it opens.
//!
//! Most entries are placeholders for features that do not exist yet: choosing one closes the menu
//! and does nothing.

use std::rc::Rc;

use gpui::{
    App, Context, FocusHandle, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    Role, StatefulInteractiveElement as _, Styled as _, Window, anchored, deferred, div, point,
    prelude::FluentBuilder as _, px,
};

use crate::commands::{
    self, APP_EXIT, HELP_CHECK_UPDATES, HELP_DOCUMENTATION, HELP_REPORT_PROBLEM, HELP_WHATS_NEW,
    PALETTE_OPEN, PROJECT_ADD, PROJECT_CREATE, Run, SETTINGS_OPEN, WINDOW_TOGGLE_FULL_SCREEN,
};
use crate::icons::icon;
use crate::kit::{Group, Menu, Row, tip};
use crate::language::{Text, text, title};
use crate::part::Part as _;
use crate::sheet::{self, StyledBy as _};
use crate::theme;

#[derive(Clone, Copy)]
enum Entry {
    /// The command with this name, which brings its title and its keys.
    Command(&'static str),
    /// A feature that is not built yet, with the keys it will have.
    Placeholder(Text, Option<&'static str>),
    Separator,
}

struct Section {
    title: Text,
    entries: &'static [Entry],
}

const fn placeholder(label: Text) -> Entry {
    Entry::Placeholder(label, None)
}

const fn keyed(label: Text, keys: &'static str) -> Entry {
    Entry::Placeholder(label, Some(keys))
}

const SECTIONS: &[Section] = &[
    Section {
        title: Text::File,
        entries: &[
            Entry::Command(PROJECT_ADD.name),
            Entry::Command(PROJECT_CREATE.name),
            Entry::Separator,
            Entry::Command(SETTINGS_OPEN.name),
            Entry::Separator,
            Entry::Command(APP_EXIT.name),
        ],
    },
    Section {
        title: Text::Edit,
        entries: &[
            keyed(Text::Undo, "Ctrl+Z"),
            keyed(Text::Redo, "Ctrl+Y"),
            Entry::Separator,
            keyed(Text::Cut, "Ctrl+X"),
            keyed(Text::Copy, "Ctrl+C"),
            keyed(Text::Paste, "Ctrl+V"),
            keyed(Text::SelectAll, "Ctrl+A"),
        ],
    },
    Section {
        title: Text::View,
        entries: &[
            Entry::Command(PALETTE_OPEN.name),
            Entry::Separator,
            keyed(Text::Reload, "Ctrl+R"),
            Entry::Separator,
            keyed(Text::ResetSize, "Ctrl+0"),
            keyed(Text::ZoomIn, "Ctrl+="),
            keyed(Text::ZoomOut, "Ctrl+-"),
            Entry::Separator,
            keyed(Text::ToggleLeftSidebar, "Ctrl+B"),
            keyed(Text::ToggleRightSidebar, "Ctrl+L"),
            placeholder(Text::ShowStatusBar),
            Entry::Command(WINDOW_TOGGLE_FULL_SCREEN.name),
        ],
    },
    Section {
        title: Text::Window,
        entries: &[placeholder(Text::Minimize), placeholder(Text::Maximize)],
    },
    Section {
        title: Text::Help,
        entries: &[
            Entry::Command(HELP_DOCUMENTATION.name),
            Entry::Command(HELP_WHATS_NEW.name),
            Entry::Command(HELP_REPORT_PROBLEM.name),
            placeholder(Text::GettingStarted),
            Entry::Separator,
            placeholder(Text::About),
            Entry::Command(HELP_CHECK_UPDATES.name),
        ],
    },
];

/// The button with three dots and, while it is open, the menu under it.
pub(crate) struct MainMenu {
    menu: Option<Menu>,
    button: FocusHandle,
}

impl MainMenu {
    pub(crate) fn new(cx: &mut Context<Self>) -> Self {
        Self {
            menu: None,
            button: cx.focus_handle().tab_index(0).tab_stop(true),
        }
    }

    fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let groups = SECTIONS
            .iter()
            .map(|section| Group {
                title: text(cx, section.title),
                rows: section
                    .entries
                    .iter()
                    .filter_map(|entry| self.row(*entry, cx))
                    .collect(),
            })
            .collect();
        self.menu = Some(Menu::open(
            text(cx, Text::MainMenu),
            groups,
            &self.button,
            window,
            cx,
            Self::dismiss,
        ));
        cx.notify();
    }

    /// The row of an entry, or none for a command that is not in the list.
    fn row(&self, entry: Entry, cx: &App) -> Option<Row> {
        let name = match entry {
            Entry::Separator => return Some(Row::Separator),
            Entry::Placeholder(label, keys) => {
                return Some(Row::Item {
                    name: format!("{label:?}").into(),
                    label: text(cx, label).into(),
                    keys: keys.map(Into::into),
                    chosen: Rc::new(|_, _| {}),
                });
            }
            Entry::Command(name) => name,
        };
        let Some(command) = commands::list(cx).and_then(|commands| commands.get(name)) else {
            tracing::warn!(name, "the menu names a command that is not in the list");
            return None;
        };
        let button = self.button.clone();

        Some(Row::Item {
            name: name.into(),
            label: title(cx, command.title()).to_owned().into(),
            keys: command.keys().map(|keys| keys.to_string().into()),
            // The focus goes to the button first, so that the command reaches the window from there.
            chosen: Rc::new(move |window, cx| {
                window.focus(&button, cx);
                window.dispatch_action(Box::new(Run::new(name)), cx);
            }),
        })
    }

    /// Leaves the open menu, as Escape does.
    pub(crate) fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.menu.is_some() {
            window.focus(&self.button, cx);
            self.dismiss(cx);
        }
    }

    /// Lets the menu go. Where the focus stands is left as it is.
    pub(crate) fn dismiss(&mut self, cx: &mut Context<Self>) {
        if self.menu.take().is_some() {
            cx.notify();
        }
    }

    /// Everything the open menu draws above the window. The layer under the lists covers the whole
    /// window, so that a press anywhere else closes the menu and does nothing more.
    fn layer(menu: &Menu, window: &mut Window, cx: &App) -> impl IntoElement + use<> {
        let size = window.viewport_size();

        deferred(
            anchored().position(point(px(0.0), px(0.0))).child(
                div()
                    .occlude()
                    .on_any_mouse_down(menu.leave())
                    // While the menu is open the keys it does not take stay in it.
                    .on_key_down(|_, _, cx| cx.stop_propagation())
                    .w(size.width)
                    .h(size.height)
                    .child(
                        div()
                            .part(|| "menu-panel".into())
                            .absolute()
                            .left(px(theme::title_strip_height(cx)))
                            .top(px(theme::title_strip_height(cx)))
                            .child(menu.element()),
                    ),
            ),
        )
        .with_priority(1)
    }
}

impl Render for MainMenu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        let part = sheet::title_strip(cx).button;
        let hover = palette.hover;
        let layer = self.menu.as_ref().map(|menu| Self::layer(menu, window, cx));

        div()
            .flex_none()
            .h_full()
            .child(
                div()
                    .id("menu-button")
                    .part(|| "menu-button".into())
                    .track_focus(&self.button)
                    .role(Role::Button)
                    .aria_label(text(cx, Text::MainMenu))
                    .tooltip(tip(text(cx, Text::MainMenu), None))
                    .aria_expanded(self.menu.is_some())
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(theme::title_strip_height(cx)))
                    .h_full()
                    .styled_by(&part)
                    .text_color(palette.text_primary)
                    // Shaded as under the pointer while its list is open.
                    .when(self.menu.is_some(), |button| button.bg(hover))
                    .hover(move |style| style.bg(hover))
                    .focus_visible(move |style| style.bg(hover))
                    .on_click(cx.listener(|menu, _, window, cx| menu.open(window, cx)))
                    .child(icon(
                        "\u{e712}",
                        part.text_size.unwrap_or(theme::STRIP_GLYPH),
                        cx,
                    )),
            )
            .children(layer)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use gpui::{
        KeyUpEvent, Keystroke, Modifiers, TestAppContext, VisualTestContext, point, px, size,
    };

    use super::{Entry, SECTIONS};
    use crate::commands;
    use crate::language::{self, LanguageChoice};
    use crate::shading::{is_filled, point_at};
    use crate::shell::Shell;
    use crate::{sheet, theme};

    fn window(cx: &mut TestAppContext) -> &mut VisualTestContext {
        cx.update(|cx| {
            crate::kit::init(cx);
            commands::start(cx);
        });
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));
        window.simulate_resize(size(px(640.0), px(400.0)));
        window
    }

    fn click(window: &mut VisualTestContext, part: &'static str) {
        let bounds = window.debug_bounds(part).unwrap();
        window.simulate_click(bounds.center(), Modifiers::default());
    }

    /// The rows of the first list have no name to find them by, so one is pressed by its place.
    pub(crate) fn press_group(window: &mut VisualTestContext, group: usize) {
        let list = window.debug_bounds("menu-panel").unwrap();
        let parts = window.update(|_, cx| sheet::menu(cx));
        let row = parts.row.height.unwrap_or_default();
        let down = (group as f32 + 0.5) * row
            + group as f32 * parts.frame.gap.unwrap_or_default()
            + parts.frame.padding.top.unwrap_or_default();
        window.simulate_click(
            point(list.left() + px(40.0), list.top() + px(down)),
            Modifiers::default(),
        );
    }

    fn shown(window: &mut VisualTestContext, part: &'static str) -> bool {
        window.debug_bounds(part).is_some()
    }

    fn press_enter(window: &mut VisualTestContext) {
        window.simulate_keystrokes("enter");
        // A focused button is pressed when the key comes back up.
        window.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse("enter").unwrap(),
        });
    }

    const FILE: usize = 0;
    const EDIT: usize = 1;
    const VIEW: usize = 2;

    #[gpui::test]
    fn the_button_opens_the_menu_and_settings_opens_the_page(cx: &mut TestAppContext) {
        let window = window(cx);
        assert!(!shown(window, "menu-panel"));

        click(window, "menu-button");
        assert!(shown(window, "menu-panel"));
        press_group(window, FILE);
        click(window, "entry-settings.open");

        assert!(!shown(window, "menu-panel"));
        assert!(shown(window, "settings-page"));
    }

    #[gpui::test]
    fn the_button_stays_shaded_while_the_menu_is_open(cx: &mut TestAppContext) {
        let window = window(cx);
        let hover = window.update(|_, cx| theme::palette(cx).hover);
        let away = point(px(300.0), px(200.0));

        point_at(window, away);
        assert!(!is_filled(window, "menu-button", hover));

        click(window, "menu-button");
        point_at(window, away);
        assert!(shown(window, "menu-panel"));
        assert!(is_filled(window, "menu-button", hover));

        window.simulate_keystrokes("escape");
        point_at(window, away);
        assert!(!shown(window, "menu-panel"));
        assert!(!is_filled(window, "menu-button", hover));
    }

    #[gpui::test]
    fn an_entry_shows_the_title_and_the_keys_of_its_command(cx: &mut TestAppContext) {
        let window = window(cx);
        click(window, "menu-button");
        press_group(window, FILE);
        for text in [
            "text:Open Project...",
            "text:Create Project...",
            "text:Ctrl+Shift+N",
            "text:Settings",
            "text:Ctrl+,",
            "text:Exit",
            "text:Ctrl+Q",
        ] {
            assert!(shown(window, text), "{text}");
        }

        window.simulate_keystrokes("escape");
        window.update(|_, cx| language::choose(cx, LanguageChoice::Russian));
        click(window, "menu-button");
        press_group(window, FILE);
        for text in ["text:Настройки", "text:Выход"] {
            assert!(shown(window, text), "{text}");
        }
    }

    #[gpui::test]
    fn every_command_of_the_menu_is_in_the_list(cx: &mut TestAppContext) {
        cx.update(|cx| {
            commands::start(cx);
            let list = commands::list(cx).unwrap();
            for entry in SECTIONS.iter().flat_map(|section| section.entries) {
                if let Entry::Command(name) = entry {
                    assert!(list.get(name).is_some(), "{name}");
                }
            }
        });
    }

    #[gpui::test]
    fn a_placeholder_closes_the_menu_and_does_nothing(cx: &mut TestAppContext) {
        let window = window(cx);
        click(window, "menu-button");
        press_group(window, EDIT);
        click(window, "entry-Copy");

        assert!(!shown(window, "menu-panel"));
        assert!(!shown(window, "settings-page"));
    }

    #[gpui::test]
    fn an_entry_reaches_the_window(cx: &mut TestAppContext) {
        let window = window(cx);
        click(window, "menu-button");
        press_group(window, VIEW);
        click(window, "entry-window.toggle-full-screen");

        window.update(|window, _| assert!(window.is_fullscreen()));
    }

    #[gpui::test]
    fn escape_a_press_outside_and_a_second_press_close_it(cx: &mut TestAppContext) {
        let window = window(cx);

        click(window, "menu-button");
        window.simulate_keystrokes("escape");
        assert!(!shown(window, "menu-panel"));
        // The focus is back on the button, so that Enter opens the menu again.
        press_enter(window);
        assert!(shown(window, "menu-panel"));

        click(window, "content");
        assert!(!shown(window, "menu-panel"));

        click(window, "menu-button");
        press_group(window, FILE);
        click(window, "content");
        assert!(!shown(window, "menu-panel"));

        click(window, "menu-button");
        click(window, "menu-button");
        assert!(!shown(window, "menu-panel"));
        assert!(!shown(window, "settings-page"));
    }

    #[gpui::test]
    fn the_keyboard_reaches_and_chooses_an_entry(cx: &mut TestAppContext) {
        let window = window(cx);

        window.simulate_keystrokes("tab");
        press_enter(window);
        assert!(shown(window, "menu-panel"));
        // Tab stays in the menu. Down goes around the list of the group and past its line.
        window.simulate_keystrokes("tab down right down down down down down down");
        press_enter(window);

        assert!(!shown(window, "menu-panel"));
        assert!(shown(window, "settings-page"));
    }

    #[gpui::test]
    fn left_goes_back_to_the_first_list(cx: &mut TestAppContext) {
        let window = window(cx);
        click(window, "menu-button");

        // Into the list of View, back out, up to File and into its list to its third row.
        window.simulate_keystrokes("down down down right left up up right down down");
        press_enter(window);

        assert!(shown(window, "settings-page"));
    }

    #[gpui::test]
    fn a_press_on_a_list_beside_its_rows_keeps_it_open(cx: &mut TestAppContext) {
        let window = window(cx);
        click(window, "menu-button");
        let list = window.debug_bounds("menu-panel").unwrap();

        window.simulate_click(
            point(list.left() + px(1.0), list.top() + px(10.0)),
            Modifiers::default(),
        );

        assert!(shown(window, "menu-panel"));
    }

    #[gpui::test]
    fn back_and_forward_do_nothing_while_no_tab_was_visited(cx: &mut TestAppContext) {
        let window = window(cx);

        click(window, "Back");
        click(window, "Forward");

        assert!(!shown(window, "menu-panel"));
        assert!(!shown(window, "settings-page"));
    }

    #[gpui::test]
    fn the_lists_stay_between_the_strips_of_the_smallest_window(cx: &mut TestAppContext) {
        let window = window(cx);
        let status_bar = window.debug_bounds("status-bar").unwrap();
        click(window, "menu-button");

        for (group, section) in SECTIONS.iter().enumerate() {
            press_group(window, group);
            for entry in section.entries {
                let name = match entry {
                    Entry::Command(name) => (*name).to_owned(),
                    Entry::Placeholder(label, _) => format!("{label:?}"),
                    Entry::Separator => continue,
                };
                let named: &'static str = Box::leak(format!("entry-{name}").into_boxed_str());
                let row = window.debug_bounds(named).unwrap();

                assert!(row.right() <= px(640.0), "{named}: {row:?}");
                assert!(row.bottom() <= status_bar.top(), "{named}: {row:?}");
            }
        }
    }
}
