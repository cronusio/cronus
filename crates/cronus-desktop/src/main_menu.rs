//! The main menu: the button with three dots in the title strip and the lists it opens.
//!
//! Most entries are placeholders for features that do not exist yet: choosing one closes the menu
//! and does nothing.

use std::rc::Rc;

use gpui::{
    Action, App, Context, FocusHandle, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, Role, StatefulInteractiveElement as _, Styled as _, Window, anchored, deferred, div,
    point, px,
};

use crate::actions::{OpenSettings, Quit, ToggleFullScreen};
use crate::icons::icon;
use crate::kit::{Group, Menu, Row};
use crate::language::{Text, text};
use crate::shortcuts::{self, Shortcut};
use crate::theme;

#[derive(Clone, Copy)]
enum Command {
    OpenSettings,
    Exit,
    FullScreen,
    /// A feature that is not built yet.
    Placeholder,
}

#[derive(Clone, Copy)]
enum Entry {
    Item(Text, Command, Option<Shortcut>),
    Separator,
}

struct Section {
    title: Text,
    entries: &'static [Entry],
}

const fn placeholder(label: Text) -> Entry {
    Entry::Item(label, Command::Placeholder, None)
}

/// A placeholder whose feature will be reached by keys as well.
const fn keyed(label: Text, keys: Shortcut) -> Entry {
    Entry::Item(label, Command::Placeholder, Some(keys))
}

const SECTIONS: &[Section] = &[
    Section {
        title: Text::File,
        entries: &[
            Entry::Item(
                Text::Settings,
                Command::OpenSettings,
                Some(shortcuts::SETTINGS),
            ),
            Entry::Separator,
            Entry::Item(Text::Exit, Command::Exit, Some(shortcuts::QUIT)),
        ],
    },
    Section {
        title: Text::Edit,
        entries: &[
            keyed(Text::Undo, shortcuts::UNDO),
            keyed(Text::Redo, shortcuts::REDO),
            Entry::Separator,
            keyed(Text::Cut, shortcuts::CUT),
            keyed(Text::Copy, shortcuts::COPY),
            keyed(Text::Paste, shortcuts::PASTE),
            keyed(Text::SelectAll, shortcuts::SELECT_ALL),
        ],
    },
    Section {
        title: Text::View,
        entries: &[
            keyed(Text::Reload, shortcuts::RELOAD),
            Entry::Separator,
            keyed(Text::ResetSize, shortcuts::RESET_SIZE),
            keyed(Text::ZoomIn, shortcuts::ZOOM_IN),
            keyed(Text::ZoomOut, shortcuts::ZOOM_OUT),
            Entry::Separator,
            keyed(Text::ToggleLeftSidebar, shortcuts::LEFT_SIDEBAR),
            keyed(Text::ToggleRightSidebar, shortcuts::RIGHT_SIDEBAR),
            placeholder(Text::ShowStatusBar),
            Entry::Item(
                Text::ToggleFullScreen,
                Command::FullScreen,
                Some(shortcuts::FULL_SCREEN),
            ),
        ],
    },
    Section {
        title: Text::Window,
        entries: &[placeholder(Text::Minimize), placeholder(Text::Maximize)],
    },
    Section {
        title: Text::Help,
        entries: &[
            placeholder(Text::ReportProblem),
            placeholder(Text::GettingStarted),
            Entry::Separator,
            placeholder(Text::About),
            placeholder(Text::CheckForUpdates),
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
                    .map(|entry| self.row(*entry, cx))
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

    fn row(&self, entry: Entry, cx: &App) -> Row {
        let Entry::Item(name, command, keys) = entry else {
            return Row::Separator;
        };
        let button = self.button.clone();

        Row::Item {
            name: format!("{name:?}"),
            label: text(cx, name),
            keys: keys.map(|keys| keys.shown),
            chosen: Rc::new(move |window, cx| run(command, &button, window, cx)),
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
                            .debug_selector(|| "menu-panel".into())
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

/// Does what an entry stands for. The focus goes to the button first, so that the action reaches
/// the window from there.
fn run(command: Command, button: &FocusHandle, window: &mut Window, cx: &mut App) {
    let action: Box<dyn Action> = match command {
        Command::OpenSettings => Box::new(OpenSettings),
        Command::Exit => Box::new(Quit),
        Command::FullScreen => Box::new(ToggleFullScreen),
        Command::Placeholder => return,
    };
    window.focus(button, cx);
    window.dispatch_action(action, cx);
}

impl Render for MainMenu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        let hover = palette.hover;
        let layer = self.menu.as_ref().map(|menu| Self::layer(menu, window, cx));

        div()
            .flex_none()
            .h_full()
            .child(
                div()
                    .id("menu-button")
                    .debug_selector(|| "menu-button".into())
                    .track_focus(&self.button)
                    .role(Role::Button)
                    .aria_label(text(cx, Text::MainMenu))
                    .aria_expanded(self.menu.is_some())
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(theme::title_strip_height(cx)))
                    .h_full()
                    .text_color(palette.text_primary)
                    .hover(move |style| style.bg(hover))
                    .focus_visible(move |style| style.bg(hover))
                    .on_click(cx.listener(|menu, _, window, cx| menu.open(window, cx)))
                    .child(icon("\u{e712}", theme::STRIP_GLYPH, cx)),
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
    use crate::shell::Shell;
    use crate::theme;

    fn window(cx: &mut TestAppContext) -> &mut VisualTestContext {
        cx.update(crate::kit::init);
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
        let down = (group as f32 + 0.5) * theme::MENU_ENTRY_HEIGHT + group as f32 * 2.0 + 3.0;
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
        click(window, "entry-Settings");

        assert!(!shown(window, "menu-panel"));
        assert!(shown(window, "settings-page"));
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
        click(window, "entry-ToggleFullScreen");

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
        window.simulate_keystrokes("tab down right down down");
        press_enter(window);

        assert!(!shown(window, "menu-panel"));
        assert!(shown(window, "settings-page"));
    }

    #[gpui::test]
    fn left_goes_back_to_the_first_list(cx: &mut TestAppContext) {
        let window = window(cx);
        click(window, "menu-button");

        // Into the list of View, back out, up to File and into its list.
        window.simulate_keystrokes("down down down right left up up right");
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
    fn back_and_forward_do_nothing(cx: &mut TestAppContext) {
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
                let Entry::Item(name, ..) = entry else {
                    continue;
                };
                let named: &'static str = Box::leak(format!("entry-{name:?}").into_boxed_str());
                let row = window.debug_bounds(named).unwrap();

                assert!(row.right() <= px(640.0), "{named}: {row:?}");
                assert!(row.bottom() <= status_bar.top(), "{named}: {row:?}");
            }
        }
    }
}
