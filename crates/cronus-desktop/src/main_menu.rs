//! The main menu: the button with three dots in the title strip and the lists it opens.
//!
//! Most entries are placeholders for features that do not exist yet: choosing one closes the menu
//! and does nothing.

use gpui::{
    Action, App, Context, FocusHandle, InteractiveElement as _, IntoElement, KeyDownEvent,
    MouseButton, ParentElement as _, Render, Role, StatefulInteractiveElement as _, Styled as _,
    Window, anchored, deferred, div, point, px,
};

use crate::actions::{OpenSettings, Quit, ToggleFullScreen};
use crate::icons::icon;
use crate::language::{Text, shown, text};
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

/// Height a separator takes: its line and the space above and below it.
const SEPARATOR_HEIGHT: f32 = theme::LINE_THICKNESS + 2.0 * theme::PANEL_PADDING;

/// The next entry of a list that can be chosen, going `down` or up and around the ends.
fn step(entries: &[Entry], from: Option<usize>, down: bool) -> Option<usize> {
    let items: Vec<usize> = entries
        .iter()
        .enumerate()
        .filter(|(_, entry)| matches!(entry, Entry::Item(..)))
        .map(|(index, _)| index)
        .collect();
    let at = from.and_then(|from| items.iter().position(|&index| index == from));
    items.get(around(at, items.len(), down)).copied()
}

/// The position after or before `at` in a list of `count`, going around the ends.
fn around(at: Option<usize>, count: usize, down: bool) -> usize {
    let last = count.saturating_sub(1);
    match (at, down) {
        (Some(at), true) if at < last => at + 1,
        (Some(_), true) | (None, true) => 0,
        (Some(at), false) if at > 0 => at - 1,
        (Some(_), false) | (None, false) => last,
    }
}

pub(crate) struct MainMenu {
    open: bool,
    /// The section that is highlighted; its list is shown beside the menu.
    section: Option<usize>,
    /// The highlighted entry of that list; while there is one, the arrows move in the list.
    entry: Option<usize>,
    button: FocusHandle,
    list: FocusHandle,
}

impl MainMenu {
    pub(crate) fn new(cx: &mut Context<Self>) -> Self {
        Self {
            open: false,
            section: None,
            entry: None,
            button: cx.focus_handle().tab_index(0).tab_stop(true),
            list: cx.focus_handle(),
        }
    }

    fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open = true;
        self.section = None;
        self.entry = None;
        window.focus(&self.list, cx);
        cx.notify();
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open = false;
        window.focus(&self.button, cx);
        cx.notify();
    }

    /// Closes the menu when something else takes over, without taking the focus back.
    pub(crate) fn dismiss(&mut self, cx: &mut Context<Self>) {
        if self.open {
            self.open = false;
            cx.notify();
        }
    }

    fn highlight(&mut self, section: usize, entry: Option<usize>, cx: &mut Context<Self>) {
        if self.section != Some(section) || self.entry != entry {
            self.section = Some(section);
            self.entry = entry;
            cx.notify();
        }
    }

    fn choose(&mut self, command: Command, window: &mut Window, cx: &mut Context<Self>) {
        self.close(window, cx);
        let action: Option<Box<dyn Action>> = match command {
            Command::OpenSettings => Some(Box::new(OpenSettings)),
            Command::Exit => Some(Box::new(Quit)),
            Command::FullScreen => Some(Box::new(ToggleFullScreen)),
            Command::Placeholder => None,
        };
        if let Some(action) = action {
            window.dispatch_action(action, cx);
        }
    }

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let entries = self
            .section
            .and_then(|section| SECTIONS.get(section))
            .map(|section| section.entries);
        match (event.keystroke.key.as_str(), entries, self.entry) {
            ("escape", _, _) => self.close(window, cx),
            (key @ ("up" | "down"), Some(entries), Some(entry)) => {
                self.entry = step(entries, Some(entry), key == "down");
                cx.notify();
            }
            (key @ ("up" | "down"), _, _) => {
                self.section = Some(around(self.section, SECTIONS.len(), key == "down"));
                cx.notify();
            }
            ("left", _, Some(_)) => {
                self.entry = None;
                cx.notify();
            }
            ("right" | "enter" | "space", Some(entries), None) => {
                self.entry = step(entries, None, true);
                cx.notify();
            }
            ("enter" | "space", Some(entries), Some(entry)) => {
                if let Some(Entry::Item(_, command, _)) = entries.get(entry) {
                    self.choose(*command, window, cx);
                }
            }
            // While the menu is open the other keys stay in it.
            _ => {}
        }
        cx.stop_propagation();
    }

    /// The floating box both the menu and its lists are drawn in.
    fn panel(name: &'static str, left: f32, top: f32, width: f32, cx: &App) -> gpui::Div {
        let palette = theme::palette(cx);
        div()
            .debug_selector(move || name.into())
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(width))
            .flex()
            .flex_col()
            .p(px(theme::PANEL_PADDING))
            .rounded(px(theme::panel_radius(cx)))
            .border(px(theme::LINE_THICKNESS))
            .border_color(palette.line)
            .bg(palette.surface)
            .text_size(px(theme::text_small(cx)))
            .text_color(palette.text_primary)
    }

    fn row(highlighted: bool, cx: &App) -> gpui::Div {
        let row = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .whitespace_nowrap()
            .h(px(theme::MENU_ENTRY_HEIGHT))
            .px(px(theme::STATUS_BAR_PADDING))
            .rounded(px(theme::inner_radius(cx)));
        if highlighted {
            row.bg(theme::palette(cx).hover)
        } else {
            row
        }
    }

    fn sections(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        Self::panel(
            "menu-panel",
            theme::LOGO_SLOT_WIDTH,
            theme::title_strip_height(cx),
            theme::MENU_WIDTH,
            cx,
        )
        .id("menu-panel")
        .role(Role::Menu)
        .aria_label(text(cx, Text::MainMenu))
        .children(SECTIONS.iter().enumerate().map(|(index, section)| {
            let group = section.title;
            let title = text(cx, group);
            Self::row(self.section == Some(index), cx)
                .id(("menu-section", index))
                .debug_selector(move || format!("section-{group:?}"))
                .role(Role::MenuItem)
                .aria_label(title)
                .on_mouse_move(cx.listener(move |menu, _, _, cx| menu.highlight(index, None, cx)))
                .on_click(cx.listener(move |menu, _, _, cx| menu.highlight(index, None, cx)))
                .child(shown(title))
                .child(
                    icon("\u{e76c}", theme::text_small(cx), cx)
                        .text_color(theme::palette(cx).text_secondary),
                )
        }))
    }

    fn entries(
        &self,
        index: usize,
        section: &Section,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        // Beside the menu, level with the section it belongs to.
        let top = theme::title_strip_height(cx) + index as f32 * theme::MENU_ENTRY_HEIGHT;
        let left = theme::LOGO_SLOT_WIDTH + theme::MENU_WIDTH;

        Self::panel("submenu-panel", left, top, theme::SUBMENU_WIDTH, cx)
            .id("submenu-panel")
            .role(Role::Menu)
            .aria_label(text(cx, section.title))
            .children(section.entries.iter().enumerate().map(|(at, entry)| {
                match *entry {
                    Entry::Separator => div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .h(px(SEPARATOR_HEIGHT))
                        .child(
                            div()
                                .w_full()
                                .h(px(theme::LINE_THICKNESS))
                                .bg(theme::palette(cx).line),
                        )
                        .into_any_element(),
                    Entry::Item(name, command, keys) => Self::row(self.entry == Some(at), cx)
                        .id(("menu-entry", at))
                        .debug_selector(move || format!("entry-{name:?}"))
                        .role(Role::MenuItem)
                        .aria_label(text(cx, name))
                        .on_mouse_move(cx.listener(move |menu, _, _, cx| {
                            menu.highlight(index, Some(at), cx);
                        }))
                        .on_click(cx.listener(move |menu, _, window, cx| {
                            menu.choose(command, window, cx);
                        }))
                        .child(shown(text(cx, name)))
                        .children(keys.map(|keys| {
                            shown(keys.shown)
                                .pl(px(theme::STATUS_BAR_PADDING))
                                .text_color(theme::palette(cx).text_faint)
                        }))
                        .into_any_element(),
                }
            }))
    }

    /// Everything the open menu draws above the window. The layer under the lists covers the whole
    /// window, so that a press anywhere else closes the menu and does nothing more.
    fn layer(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let size = window.viewport_size();
        let beside = self
            .section
            .and_then(|index| Some((index, SECTIONS.get(index)?)))
            .map(|(index, section)| self.entries(index, section, cx));

        deferred(
            anchored().position(point(px(0.0), px(0.0))).child(
                div()
                    .track_focus(&self.list)
                    .on_key_down(cx.listener(Self::key_down))
                    .occlude()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|menu, _, window, cx| menu.close(window, cx)),
                    )
                    .w(size.width)
                    .h(size.height)
                    .child(self.sections(cx))
                    .children(beside),
            ),
        )
        .with_priority(1)
    }
}

impl Render for MainMenu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        let hover = palette.hover;
        let layer = self.open.then(|| self.layer(window, cx));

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
                    .aria_expanded(self.open)
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(theme::STRIP_BUTTON_WIDTH))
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
mod tests {
    use gpui::{KeyUpEvent, Keystroke, Modifiers, TestAppContext, VisualTestContext, px, size};

    use super::{Entry, SECTIONS, step};
    use crate::shell::Shell;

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

    fn shown(window: &mut VisualTestContext, part: &'static str) -> bool {
        window.debug_bounds(part).is_some()
    }

    #[gpui::test]
    fn the_button_opens_the_menu_and_settings_opens_the_page(cx: &mut TestAppContext) {
        let window = window(cx);
        assert!(!shown(window, "menu-panel"));

        click(window, "menu-button");
        for part in [
            "section-File",
            "section-Edit",
            "section-View",
            "section-Window",
            "section-Help",
        ] {
            assert!(shown(window, part), "{part}");
        }
        click(window, "section-File");
        click(window, "entry-Settings");

        assert!(!shown(window, "menu-panel"));
        assert!(shown(window, "settings-page"));
    }

    #[gpui::test]
    fn a_placeholder_closes_the_menu_and_does_nothing(cx: &mut TestAppContext) {
        let window = window(cx);
        click(window, "menu-button");
        click(window, "section-Edit");
        click(window, "entry-Copy");

        assert!(!shown(window, "menu-panel"));
        assert!(!shown(window, "settings-page"));
    }

    #[gpui::test]
    fn escape_a_press_outside_and_a_second_press_close_it(cx: &mut TestAppContext) {
        let window = window(cx);

        click(window, "menu-button");
        window.simulate_keystrokes("escape");
        assert!(!shown(window, "menu-panel"));

        click(window, "menu-button");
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
        // A focused button is pressed when the key comes back up.
        window.simulate_keystrokes("enter");
        window.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse("enter").unwrap(),
        });
        assert!(shown(window, "menu-panel"));
        window.simulate_keystrokes("down right enter");

        assert!(!shown(window, "menu-panel"));
        assert!(shown(window, "settings-page"));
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
    fn the_lists_fit_in_the_smallest_window(cx: &mut TestAppContext) {
        let window = window(cx);
        click(window, "menu-button");
        for section in ["section-View", "section-Help"] {
            click(window, section);
            let list = window.debug_bounds("submenu-panel").unwrap();

            assert!(list.right() <= px(640.0));
            assert!(list.bottom() <= px(400.0), "{section}: {list:?}");
        }
    }

    #[test]
    fn the_arrows_skip_separators_and_go_around() {
        let file = SECTIONS[0].entries;
        assert!(matches!(file[1], Entry::Separator));

        assert_eq!(step(file, None, true), Some(0));
        assert_eq!(step(file, Some(0), true), Some(2));
        assert_eq!(step(file, Some(2), true), Some(0));
        assert_eq!(step(file, None, false), Some(2));
    }
}
