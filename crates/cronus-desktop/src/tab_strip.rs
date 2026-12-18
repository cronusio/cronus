//! The strip of tabs at a side of the content area, one tab for each workspace: the home one first,
//! then the open projects, and after them the button that adds another. The tabs are those of the
//! component library.

use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

use gpui::{
    App, Bounds, ClipboardItem, Context, InteractiveElement as _, IntoElement, ParentElement as _,
    Pixels, Render, ScrollHandle, SharedString, Styled as _, WeakEntity, Window, div, point,
    prelude::FluentBuilder as _, px,
};

use gpui_kit::component::IconName;

use crate::commands::{PROJECT_ADD, Run};
use crate::icons::icon;
use crate::interface::{self, TabsPlace};
use crate::kit::{self, Adds, Pinned, Pressed, Sign, TabAction, Tabs};
use crate::language::{Text, text, title};
use crate::scroll::Scrolling;
use crate::theme;
use crate::workspaces::{RunState, Workspace, Workspaces};

pub(crate) struct TabStrip {
    workspaces: Workspaces,
    /// The scrolling of the tabs in the bar, above or below.
    scrolling: ScrollHandle,
    /// The scrolling of the tabs at a side.
    column: Scrolling,
    /// Whether the tabs did not all fit when they were drawn last.
    listed: Rc<Cell<bool>>,
    /// The size of the window, the place of the tabs and whether their list was there when they
    /// were drawn last.
    drawn: Cell<((f32, f32), TabsPlace, bool)>,
    /// How often the open menus were closed from outside. Each time the tabs are made anew.
    closed: usize,
}

impl TabStrip {
    pub(crate) fn new(_: &mut Context<Self>) -> Self {
        Self {
            workspaces: Workspaces::default(),
            scrolling: ScrollHandle::new(),
            column: Scrolling::default(),
            listed: Rc::default(),
            drawn: Cell::default(),
            closed: 0,
        }
    }

    /// The open workspaces and the one that is shown.
    pub(crate) fn workspaces(&self) -> &Workspaces {
        &self.workspaces
    }

    /// The button that runs and pauses a workspace: a stopped or paused one runs, a running one
    /// pauses.
    pub(crate) fn run_or_pause(&mut self, workspace: Workspace, cx: &mut Context<Self>) {
        let state = self.workspaces.run_state(workspace).after_run_or_pause();
        self.change(cx, |workspaces| workspaces.set_run_state(workspace, state));
    }

    /// The button that stops a workspace for good.
    pub(crate) fn stop(&mut self, workspace: Workspace, cx: &mut Context<Self>) {
        let state = self.workspaces.run_state(workspace).after_stop();
        self.change(cx, |workspaces| workspaces.set_run_state(workspace, state));
    }

    /// Shows a workspace with its settings open in its place for content, or closes them.
    pub(crate) fn set_settings_open(
        &mut self,
        workspace: Workspace,
        open: bool,
        cx: &mut Context<Self>,
    ) {
        self.change(cx, |workspaces| {
            if open {
                workspaces.show(workspace);
            }
            workspaces.set_settings_open(workspace, open);
        });
    }

    /// Opens the projects of these folders and shows the last of them.
    pub(crate) fn open(&mut self, folders: Vec<PathBuf>, cx: &mut Context<Self>) {
        self.change(cx, |workspaces| {
            for folder in folders {
                workspaces.open(folder);
            }
        });
    }

    /// Closes an open menu of the strip. Says whether there was one.
    pub(crate) fn close_menu(&mut self, cx: &mut Context<Self>) -> bool {
        let is_open = kit::is_menu_open(cx);
        if is_open {
            self.closed += 1;
            cx.notify();
        }
        is_open
    }

    fn change(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut Workspaces)) {
        change(&mut self.workspaces);
        self.reveal();
        cx.notify();
    }

    /// Scrolls the tab of the shown project into sight.
    fn reveal(&self) {
        if let Workspace::Project(at) = self.workspaces.shown() {
            self.scrolling.scroll_to_item(at);
            self.column.handle.scroll_to_item(at);
        }
    }

    /// What the menu of a tab offers; `None` is the home workspace, which has no folder and is not
    /// closed.
    fn actions(&self, at: Option<usize>, strip: &WeakEntity<Self>, cx: &App) -> Vec<TabAction> {
        let workspace = at.map_or(Workspace::Home, Workspace::Project);
        let state = self.workspaces.run_state(workspace);
        let item = |label, icon, chosen| TabAction::Item {
            label: text(cx, label).into(),
            icon,
            chosen,
        };
        let on_strip = |act: fn(&mut TabStrip, Workspace, &mut Context<TabStrip>)| -> Pressed {
            let strip = strip.clone();
            Rc::new(move |_, cx| {
                if let Some(strip) = strip.upgrade() {
                    strip.update(cx, |strip, cx| act(strip, workspace, cx));
                }
            })
        };
        let settings = item(
            Text::ProjectSettings,
            None,
            Some(on_strip(|strip, workspace, cx| {
                strip.set_settings_open(workspace, true, cx);
            })),
        );
        // What the first button of the player does is named by the symbol and the words before it.
        let (run_icon, run_name) = match state {
            RunState::Running => (IconName::Pause, Text::PauseProject),
            RunState::Paused => (IconName::Play, Text::ResumeProject),
            RunState::Stopped => (IconName::Play, Text::RunProject),
        };
        let run = item(run_name, Some(run_icon), Some(on_strip(Self::run_or_pause)));
        let stop = item(
            Text::StopProject,
            Some(IconName::Square),
            state.can_stop().then(|| on_strip(Self::stop)),
        );

        let Some(at) = at else {
            return vec![settings, TabAction::Separator, run, stop];
        };
        let Some(folder) = self.workspaces.projects().get(at) else {
            return Vec::new();
        };
        let (shown, copied) = (folder.clone(), folder.display().to_string());
        let close = {
            let strip = strip.clone();
            Some(Rc::new(move |_: &mut _, cx: &mut App| {
                if let Some(strip) = strip.upgrade() {
                    strip.update(cx, |strip, cx| {
                        strip.change(cx, |workspaces| workspaces.close(at));
                    });
                }
            }) as Pressed)
        };

        vec![
            settings,
            TabAction::Separator,
            item(
                Text::ShowInFolder,
                None,
                Some(Rc::new(move |_, cx| cx.reveal_path(&shown))),
            ),
            item(
                Text::CopyPath,
                None,
                Some(Rc::new(move |_, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(copied.clone()));
                })),
            ),
            TabAction::Separator,
            run,
            stop,
            TabAction::Separator,
            item(Text::CloseProject, None, close),
        ]
    }
}

/// What the tab of a workspace shows of what it was asked to do: nothing while it is stopped.
fn sign_of(state: RunState, cx: &App) -> Option<Sign> {
    let (symbol, name) = match state {
        RunState::Running => ("\u{e768}", Text::ProjectRunning),
        RunState::Paused => ("\u{e769}", Text::ProjectPaused),
        RunState::Stopped => return None,
    };
    Some(Sign {
        symbol,
        name: text(cx, name).into(),
    })
}

/// The window between the title strip and the status bar.
fn content_area(window: &Window, cx: &App) -> Bounds<Pixels> {
    let whole = window.viewport_size();
    let top = px(theme::title_strip_height(cx));
    let bottom = whole.height - px(theme::status_bar_height(cx));
    Bounds::from_corners(point(px(0.0), top), point(whole.width, bottom))
}

impl Render for TabStrip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let size = window.viewport_size();
        let place = interface::tabs_place(cx);
        let drawn = (
            (f32::from(size.width), f32::from(size.height)),
            place,
            self.listed.get(),
        );
        // Another size or place, or the button of the list, may have taken the shown tab out of
        // sight.
        if self.drawn.replace(drawn) != drawn {
            self.reveal();
        }
        let names: Vec<SharedString> = (0..self.workspaces.projects().len())
            .map(|at| self.workspaces.name(at).into())
            .collect();
        let signs = (0..names.len())
            .map(|at| sign_of(self.workspaces.run_state(Workspace::Project(at)), cx))
            .collect();
        let (taking, asked) = (cx.weak_entity(), cx.weak_entity());

        let tabs = Tabs {
            id: self.closed,
            pinned: Pinned {
                name: text(cx, Text::HomeWorkspace).into(),
                // In the room of a picture of a project, which a sign takes the place of.
                picture: div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(theme::SIDE_GLYPH))
                    .child(icon("\u{e80f}", theme::SIDE_GLYPH, cx))
                    .into_any_element(),
                sign: sign_of(self.workspaces.run_state(Workspace::Home), cx),
            },
            names,
            signs,
            shown: match self.workspaces.shown() {
                Workspace::Home => None,
                Workspace::Project(at) => Some(at),
            },
            taken: Rc::new(move |at, _, cx| {
                let workspace = at.map_or(Workspace::Home, Workspace::Project);
                if let Some(strip) = taking.upgrade() {
                    strip.update(cx, |strip, cx| {
                        strip.change(cx, |workspaces| workspaces.show(workspace));
                    });
                }
            }),
            menu_of: text(cx, Text::ProjectActions),
            actions: Rc::new(move |at, cx| {
                asked
                    .upgrade()
                    .map(|strip| strip.read(cx).actions(at, &asked, cx))
                    .unwrap_or_default()
            }),
            list: text(cx, Text::AllProjects),
            listed: Rc::clone(&self.listed),
            area: content_area(window, cx),
            adds: Adds {
                name: title(cx, PROJECT_ADD.title).into(),
                keys_of: Some(Box::new(Run::new(PROJECT_ADD.name))),
                pressed: Rc::new(|window, cx| {
                    window.dispatch_action(Box::new(Run::new(PROJECT_ADD.name)), cx);
                }),
            },
        };

        let across = matches!(place, TabsPlace::Top | TabsPlace::Bottom);
        div()
            .debug_selector(|| "tab-strip".into())
            .flex_none()
            .map(|strip| {
                if across {
                    strip.w_full().min_w(px(0.0))
                } else {
                    strip.h_full().min_h(px(0.0))
                }
            })
            .child(tabs.element(place, &self.scrolling, &self.column, cx))
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::Duration;

    use gpui::{
        Bounds, KeyUpEvent, Keystroke, Modifiers, Pixels, ScrollDelta, ScrollEvent, TestAppContext,
        VisualTestContext, point, px, size,
    };

    use super::TabStrip;
    use crate::commands::{self, PALETTE_OPEN, Run, SETTINGS_OPEN};
    use crate::interface::{self, TabsPlace};
    use crate::shell::Shell;
    use crate::theme;
    use crate::workspaces::Workspace;
    use crate::{kit, shortcuts};

    fn window(cx: &mut TestAppContext) -> &mut VisualTestContext {
        cx.update(|cx| {
            crate::kit::init(cx);
            commands::start(cx);
            shortcuts::bind(cx);
        });
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));
        window.simulate_resize(size(px(1280.0), px(800.0)));
        window
    }

    fn click(window: &mut VisualTestContext, part: &'static str) {
        let bounds = window.debug_bounds(part).unwrap();
        window.simulate_click(bounds.center(), Modifiers::default());
    }

    fn shown(window: &mut VisualTestContext, part: &'static str) -> bool {
        window.debug_bounds(part).is_some()
    }

    /// Adds the projects of these folders by the button.
    fn add(window: &mut VisualTestContext, folders: &[&str]) {
        click(window, "tab-add");
        let folders = folders.iter().map(PathBuf::from).collect();
        window.simulate_path_prompt_response(|options| {
            assert!(options.directories && options.multiple && !options.files);
            Some(folders)
        });
        window.run_until_parked();
    }

    /// A key that is pressed and let go: Enter on a tab is taken when it is let go.
    fn press(window: &mut VisualTestContext, key: &'static str) {
        window.simulate_keystrokes(key);
        if let Ok(keystroke) = Keystroke::parse(key) {
            window.simulate_event(KeyUpEvent { keystroke });
        }
    }

    const MANY: [&str; 14] = [
        "c:/a/project-01",
        "c:/a/project-02",
        "c:/a/project-03",
        "c:/a/project-04",
        "c:/a/project-05",
        "c:/a/project-06",
        "c:/a/project-07",
        "c:/a/project-08",
        "c:/a/project-09",
        "c:/a/project-10",
        "c:/a/project-11",
        "c:/a/project-12",
        "c:/a/project-13",
        "c:/a/project-14",
    ];

    /// Whether the tab is whole between the home tab and the button that adds.
    fn in_sight(window: &mut VisualTestContext, tab: &'static str) -> bool {
        let home = window.debug_bounds("tab-pinned").unwrap();
        let button = window.debug_bounds("tab-add").unwrap();
        let tab = window.debug_bounds(tab).unwrap();
        let slack: Pixels = px(0.5);
        tab.left() >= home.right() - slack && tab.right() <= button.left() + slack
    }

    #[gpui::test]
    fn the_strip_stands_under_the_title_strip_with_the_home_tab(cx: &mut TestAppContext) {
        let window = window(cx);

        let strip = window.debug_bounds("tab-strip").unwrap();
        assert_eq!(strip.origin, point(px(0.0), px(32.0)));
        assert_eq!(strip.size.width, px(1280.0));
        let home = window.debug_bounds("tab-pinned").unwrap();
        // The home tab starts a little in from the left edge, and at the top of the strip.
        assert_eq!(
            home.origin,
            strip.origin + point(px(theme::TABS_INSET), px(0.0))
        );
        assert!(!shown(window, "tab-menu-0"));
    }

    #[gpui::test]
    fn folders_become_tabs_before_the_button(cx: &mut TestAppContext) {
        let window = window(cx);

        add(window, &["c:/work/cronus", "c:/work/a"]);

        let [home, first, second, button] = ["tab-pinned", "tab-cronus", "tab-a", "tab-add"]
            .map(|part| window.debug_bounds(part).unwrap());
        assert!(home.right() <= first.left() && first.right() <= second.left());
        // It follows the last tab and does not stand at the end of the window.
        assert!(second.right() <= button.left());
        assert!(button.right() < second.right() + px(80.0));
    }

    #[gpui::test]
    fn leaving_the_dialog_adds_nothing(cx: &mut TestAppContext) {
        let window = window(cx);

        window.simulate_keystrokes("ctrl-o");
        window.simulate_path_prompt_response(|_| None);
        window.run_until_parked();

        assert!(!shown(window, "tab-menu-0"));
    }

    #[gpui::test]
    fn a_project_added_from_the_settings_is_shown(cx: &mut TestAppContext) {
        let window = window(cx);
        window.dispatch_action(Run::new(SETTINGS_OPEN.name));
        assert!(!shown(window, "tab-strip"));

        window.simulate_keystrokes("ctrl-o");
        window.simulate_path_prompt_response(|_| Some(vec![PathBuf::from("c:/work/cronus")]));
        window.run_until_parked();

        assert!(!shown(window, "settings-page"));
        assert!(shown(window, "tab-cronus"));
    }

    #[gpui::test]
    fn the_menu_of_a_tab_copies_its_path_and_closes_it(cx: &mut TestAppContext) {
        let window = window(cx);
        add(window, &["c:/a/one", "c:/a/two", "c:/a/three"]);

        // The entries the keys take, in order: the settings, the folder, its path, the buttons of
        // the player and the closing.
        click(window, "tab-menu-1");
        window.simulate_keystrokes("down down down enter");
        let copied = window.read_from_clipboard().and_then(|item| item.text());
        assert_eq!(copied.as_deref(), Some("c:/a/two"));

        click(window, "tab-menu-0");
        window.simulate_keystrokes("down down down down down enter");
        assert!(!shown(window, "tab-one"));
        assert!(shown(window, "tab-two") && shown(window, "tab-three"));

        click(window, "tab-menu-0");
        window.simulate_keystrokes("down down down down down enter");
        assert!(!shown(window, "tab-two"));
        assert!(shown(window, "tab-three") && shown(window, "tab-pinned"));
    }

    #[gpui::test]
    fn the_palette_closes_the_menu_of_a_tab(cx: &mut TestAppContext) {
        let window = window(cx);
        add(window, &["c:/a/one"]);

        click(window, "tab-menu-0");
        assert!(window.update(|_, cx| kit::is_menu_open(cx)));
        window.dispatch_action(Run::new(PALETTE_OPEN.name));
        window.run_until_parked();

        assert!(!window.update(|_, cx| kit::is_menu_open(cx)));
        assert!(shown(window, "command-palette"));
    }

    #[gpui::test]
    fn the_keys_reach_every_tab_and_the_home_one(cx: &mut TestAppContext) {
        cx.update(kit::init);
        let (strip, window) = cx.add_window_view(|_, cx| TabStrip::new(cx));
        let folders = ["c:/a/one", "c:/a/two"].map(PathBuf::from).to_vec();
        strip.update(window, |strip, cx| strip.open(folders, cx));
        let shown = |window: &mut VisualTestContext| {
            strip.read_with(window, |strip, _| strip.workspaces.shown())
        };

        click(window, "tab-two");
        // Around the end to the home tab, and back over it.
        for (keys, workspace) in [
            ("right enter", Workspace::Home),
            ("right enter", Workspace::Project(0)),
            ("left enter", Workspace::Home),
            ("left enter", Workspace::Project(1)),
        ] {
            for key in keys.split(' ') {
                press(window, key);
            }
            assert_eq!(shown(window), workspace);
        }

        // Opening the menu of another tab does not show it.
        click(window, "tab-menu-0");
        assert_eq!(shown(window), Workspace::Project(1));
    }

    #[gpui::test]
    fn tabs_that_do_not_fit_scroll_between_the_home_tab_and_the_button(cx: &mut TestAppContext) {
        let window = window(cx);

        add(window, &MANY);

        // The last one is shown, so it is in sight and the first one is not.
        assert!(in_sight(window, "tab-project-14") && !in_sight(window, "tab-project-01"));
        let strip = window.debug_bounds("tab-strip").unwrap();
        let home = window.debug_bounds("tab-pinned").unwrap();
        let button = window.debug_bounds("tab-add").unwrap();
        assert_eq!(home.left(), strip.left() + px(theme::TABS_INSET));
        assert!(button.right() <= strip.right());

        window.simulate_event(ScrollEvent {
            position: strip.center(),
            delta: ScrollDelta::Lines(point(0.0, 500.0)),
            ..Default::default()
        });
        assert!(in_sight(window, "tab-project-01") && !in_sight(window, "tab-project-14"));

        // A smaller window brings the shown tab back into sight.
        window.simulate_resize(size(px(640.0), px(400.0)));
        assert!(in_sight(window, "tab-project-14"));
    }

    fn place(window: &mut VisualTestContext, place: TabsPlace) {
        window.update(|_, cx| interface::place_tabs(cx, place));
        window.run_until_parked();
    }

    fn bounds(window: &mut VisualTestContext, part: &'static str) -> Bounds<Pixels> {
        window.debug_bounds(part).unwrap()
    }

    #[gpui::test]
    fn the_strip_keeps_a_little_room_at_its_left_edge(cx: &mut TestAppContext) {
        let window = window(cx);
        add(window, &["c:/work/cronus"]);

        for side in TabsPlace::ALL {
            place(window, side);

            let strip = bounds(window, "tab-strip");
            let home = bounds(window, "tab-pinned");
            // The line of a column on the right stands before its tabs.
            let line = if matches!(side, TabsPlace::Right) {
                px(theme::LINE_THICKNESS)
            } else {
                px(0.0)
            };
            assert_eq!(
                home.left() - strip.left(),
                line + px(theme::TABS_INSET),
                "{side:?}"
            );
        }
    }

    #[gpui::test]
    fn the_tabs_stand_at_every_side_of_the_content_area(cx: &mut TestAppContext) {
        let window = window(cx);
        add(window, &["c:/work/cronus", "c:/work/a"]);
        // The line above the status bar is the last of it.
        let mut content = bounds(window, "content");
        content.size.height -= px(theme::LINE_THICKNESS);

        for side in TabsPlace::ALL {
            place(window, side);

            let strip = bounds(window, "tab-strip");
            let rest = bounds(window, "workspace");
            let [home, first, second, button] =
                ["tab-pinned", "tab-cronus", "tab-a", "tab-add"].map(|part| bounds(window, part));
            match side {
                TabsPlace::Top => assert_eq!(strip.bottom(), rest.top(), "{side:?}"),
                TabsPlace::Bottom => assert_eq!(rest.bottom(), strip.top(), "{side:?}"),
                TabsPlace::Left => assert_eq!(strip.right(), rest.left(), "{side:?}"),
                TabsPlace::Right => assert_eq!(rest.right(), strip.left(), "{side:?}"),
            }
            // The two take the whole content area between them.
            let whole = strip.union(&rest);
            assert_eq!(whole, content, "{side:?}");

            if matches!(side, TabsPlace::Top | TabsPlace::Bottom) {
                assert!(home.right() <= first.left() && first.right() <= second.left());
                assert!(second.right() <= button.left(), "{side:?}");
            } else {
                assert!(home.bottom() <= first.top() && first.bottom() <= second.top());
                assert_eq!(
                    (home.left(), home.size.width),
                    (first.left(), first.size.width)
                );
                // The button stands right under the last tab, not at the end of the column.
                assert!(second.bottom() <= button.top(), "{side:?}");
                assert!(button.top() < second.bottom() + px(16.0), "{side:?}");
            }
        }
    }

    #[gpui::test]
    fn at_a_side_the_keys_the_menu_and_the_list_work(cx: &mut TestAppContext) {
        cx.update(kit::init);
        cx.update(|cx| interface::place_tabs(cx, TabsPlace::Left));
        let (strip, window) = cx.add_window_view(|_, cx| TabStrip::new(cx));
        let folders = ["c:/a/one", "c:/a/two"].map(PathBuf::from).to_vec();
        strip.update(window, |strip, cx| strip.open(folders, cx));
        let shown = |window: &mut VisualTestContext| {
            strip.read_with(window, |strip, _| strip.workspaces.shown())
        };

        click(window, "tab-two");
        for (keys, workspace) in [
            ("up enter", Workspace::Project(0)),
            ("up enter", Workspace::Home),
            ("up enter", Workspace::Project(1)),
            ("down enter", Workspace::Home),
        ] {
            for key in keys.split(' ') {
                press(window, key);
            }
            assert_eq!(shown(window), workspace);
        }

        click(window, "tab-menu-0");
        window.simulate_keystrokes("down down down enter");
        let copied = window.read_from_clipboard().and_then(|item| item.text());
        assert_eq!(copied.as_deref(), Some("c:/a/one"));

        // The list is there once the tabs no longer fit.
        window.simulate_resize(size(px(640.0), px(100.0)));
        window.run_until_parked();
        click(window, "tab-list");
        window.simulate_keystrokes("down down enter");
        assert_eq!(shown(window), Workspace::Project(1));
    }

    fn resize(window: &mut VisualTestContext, width: f32, height: f32) {
        window.simulate_resize(size(px(width), px(height)));
        window.run_until_parked();
    }

    #[gpui::test]
    fn the_list_of_the_tabs_is_there_only_when_they_do_not_fit(cx: &mut TestAppContext) {
        let window = window(cx);
        add(window, &["c:/a/one", "c:/a/two"]);
        assert!(!shown(window, "tab-list"));

        // The narrowest window the tabs fit, to the pixel.
        let fits = f32::from(bounds(window, "tab-add").right()) + 4.0;
        resize(window, fits, 800.0);
        assert!(!shown(window, "tab-list"));
        resize(window, fits - 10.0, 800.0);
        assert!(shown(window, "tab-list"));
        // The room the button took does not keep it there.
        resize(window, fits, 800.0);
        assert!(!shown(window, "tab-list"));

        resize(window, 1280.0, 800.0);
        add(window, &MANY);
        // The button leaves the shown tab in sight.
        assert!(bounds(window, "tab-project-14").right() <= bounds(window, "tab-list").left());

        place(window, TabsPlace::Left);
        assert!(!shown(window, "tab-list"));
        resize(window, 1280.0, 400.0);
        assert!(shown(window, "tab-list"));
    }

    #[gpui::test]
    fn the_button_of_a_tab_is_as_far_from_its_top_as_from_its_end(cx: &mut TestAppContext) {
        let window = window(cx);
        add(window, &["c:/a/x"]);

        for side in TabsPlace::ALL {
            place(window, side);
            let (tab, dots) = (bounds(window, "tab-x"), bounds(window, "tab-menu-0"));
            let from = [
                dots.top() - tab.top(),
                tab.bottom() - dots.bottom(),
                tab.right() - dots.right(),
            ];
            assert_eq!(from, [px(6.0); 3], "{side:?}");
        }
    }

    #[gpui::test]
    fn at_a_side_the_button_that_adds_is_one_more_line(cx: &mut TestAppContext) {
        let window = window(cx);
        place(window, TabsPlace::Left);
        add(window, &["c:/a/x"]);

        let (tab, button) = (bounds(window, "tab-x"), bounds(window, "tab-add"));
        assert_eq!(button.left(), tab.left());
        assert_eq!(button.size, tab.size);
        assert_eq!(button.top(), tab.bottom());
        // And it says what it does.
        assert!(bounds(window, "tab-add-name").size.width > px(0.0));
    }

    #[gpui::test]
    fn a_tab_is_no_narrower_than_the_least_and_no_wider_than_the_most(cx: &mut TestAppContext) {
        let window = window(cx);
        add(
            window,
            &[
                "c:/a/x",
                "c:/a/a-project-with-a-rather-long-name-of-its-own",
            ],
        );

        let width = |window: &mut VisualTestContext, tab| bounds(window, tab).size.width;
        assert_eq!(width(window, "tab-x"), px(120.0));
        let long = "tab-a-project-with-a-rather-long-name-of-its-own";
        assert_eq!(width(window, long), px(200.0));
    }

    #[gpui::test]
    fn tabs_that_do_not_fit_a_side_scroll_above_the_button(cx: &mut TestAppContext) {
        let window = window(cx);
        place(window, TabsPlace::Right);
        window.simulate_resize(size(px(640.0), px(400.0)));
        add(window, &MANY);

        let in_sight = |window: &mut VisualTestContext, tab| {
            let home = bounds(window, "tab-pinned");
            let button = bounds(window, "tab-add");
            let tab = bounds(window, tab);
            let slack = px(0.5);
            tab.top() >= home.bottom() - slack && tab.bottom() <= button.top() + slack
        };
        assert!(in_sight(window, "tab-project-14") && !in_sight(window, "tab-project-01"));
        assert!(bounds(window, "tab-add").bottom() <= bounds(window, "content").bottom());
        assert!(shown(window, "tab-column-bar"));

        let column = bounds(window, "tab-scroll");
        window.simulate_event(ScrollEvent {
            position: column.center(),
            delta: ScrollDelta::Lines(point(0.0, 500.0)),
            ..Default::default()
        });
        assert!(in_sight(window, "tab-project-01") && !in_sight(window, "tab-project-14"));
    }

    #[gpui::test]
    fn the_menus_stay_inside_the_content_area(cx: &mut TestAppContext) {
        let window = window(cx);
        window.simulate_resize(size(px(640.0), px(400.0)));
        add(window, &MANY);
        let content = bounds(window, "content");

        for side in TabsPlace::ALL {
            place(window, side);
            let scale = window.update(|window, _| window.scale_factor());
            let (top, bottom) = (content.top().scale(scale), content.bottom().scale(scale));
            for opener in ["tab-menu-13", "tab-list"] {
                let before = window.update(|window, _| window.painted_quads());
                click(window, opener);
                assert!(window.update(|_, cx| kit::is_menu_open(cx)), "{side:?}");
                let after = window.update(|window, _| window.painted_quads());

                let mut opened = 0;
                for quad in &after {
                    if before.iter().any(|drawn| drawn.bounds == quad.bounds) {
                        continue;
                    }
                    let seen = quad.bounds.intersect(&quad.content_mask.bounds);
                    assert!(
                        seen.top() >= top && seen.bottom() <= bottom,
                        "{side:?} {opener}: {seen:?} leaves {top:?} to {bottom:?}"
                    );
                    opened += 1;
                }
                assert!(opened > 0, "{side:?} {opener}");

                window.simulate_keystrokes("escape");
                assert!(!window.update(|_, cx| kit::is_menu_open(cx)), "{side:?}");
            }
        }
    }

    /// Whether the pointer at rest on the part brings up a tip beside it.
    fn tipped(window: &mut VisualTestContext, part: &'static str) -> bool {
        let settle = |window: &mut VisualTestContext| {
            window.executor().advance_clock(Duration::from_secs(1));
            window.update(|window, _| window.refresh());
            window.run_until_parked();
        };
        let (away, on) = (
            point(px(640.0), px(500.0)),
            window.debug_bounds(part).unwrap().center(),
        );
        window.simulate_mouse_move(away, None, Modifiers::default());
        settle(window);
        let before = window.update(|window, _| window.painted_quads());

        window.simulate_mouse_move(on, None, Modifiers::default());
        settle(window);
        let after = window.update(|window, _| window.painted_quads());
        let brought = after
            .iter()
            .any(|quad| !before.iter().any(|drawn| drawn.bounds == quad.bounds));

        window.simulate_mouse_move(away, None, Modifiers::default());
        settle(window);
        brought
    }

    #[gpui::test]
    fn a_button_with_no_words_shows_a_tip_at_rest(cx: &mut TestAppContext) {
        let window = window(cx);
        add(window, &MANY);

        for part in [
            "menu-button",
            "Back",
            "Forward",
            "tab-add",
            "tab-menu-13",
            "tab-list",
        ] {
            assert!(tipped(window, part), "{part}");
        }
        // The tab has words: no tip over it.
        assert!(!tipped(window, "tab-pinned"));
    }
}
