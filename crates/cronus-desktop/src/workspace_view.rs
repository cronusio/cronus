//! What the window shows for the workspace whose tab is chosen. Every workspace has a side panel,
//! which opens with what the workspace is, and beside it the place of the feature that is open.

use gpui::{
    AnyElement, Context, Entity, FocusHandle, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window, div, px, relative,
};

use crate::commands::PROJECT_SEARCH;
use crate::features::Feature;
use crate::interface::{self, TabsPlace};
use crate::kit;
use crate::language::{Text, fitting, shown, text};
use crate::scroll::Scrolling;
use crate::side_panel::{self, SidePanel};
use crate::tab_strip::TabStrip;
use crate::theme;
use crate::workspace_footer;
use crate::workspaces::Workspace;

pub(crate) struct WorkspaceView {
    /// Knows the open workspaces and the one that is shown.
    tabs: Entity<TabStrip>,
    side: SidePanel,
    search: FocusHandle,
    /// The feature that is open, and the stops of the keyboard for the entries that lead to them.
    open: Feature,
    entries: Vec<FocusHandle>,
    /// The scrolling of the entries.
    list: Scrolling,
    /// The stops of the keyboard for the buttons in the foot.
    foot: Vec<FocusHandle>,
}

impl WorkspaceView {
    pub(crate) fn new(tabs: Entity<TabStrip>, cx: &mut Context<Self>) -> Self {
        cx.observe(&tabs, |_, _, cx| cx.notify()).detach();
        Self {
            tabs,
            side: SidePanel::new("project-panel"),
            search: cx.focus_handle().tab_index(1).tab_stop(true),
            open: Feature::default(),
            entries: Feature::ALL
                .map(|_| cx.focus_handle().tab_index(2).tab_stop(true))
                .into(),
            list: Scrolling::default(),
            foot: (0..workspace_footer::STOPS)
                .map(|_| cx.focus_handle().tab_index(3).tab_stop(true))
                .collect(),
        }
    }

    /// One feature in the side panel, marked while it is open.
    fn entry(
        &self,
        feature: Feature,
        focus: &FocusHandle,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let palette = theme::palette(cx);
        let name = text(cx, feature.name());
        let is_open = feature == self.open;

        let entry = side_panel::entry(feature.found_by(), cx)
            .debug_selector(move || feature.found_by().into())
            .track_focus(focus)
            .role(Role::Tab)
            .aria_label(name)
            .aria_selected(is_open)
            .text_color(if is_open {
                palette.text_primary
            } else {
                palette.text_secondary
            })
            .on_click(cx.listener(move |view, _, _, cx| {
                view.open = feature;
                cx.notify();
            }))
            .child(side_panel::glyph(feature.glyph(), cx))
            .child(fitting(name));
        if is_open {
            entry
                .bg(palette.selected)
                .focus_visible(move |style| style.bg(palette.selected_focus))
        } else {
            entry
                .hover(move |style| style.bg(palette.hover))
                .focus_visible(move |style| style.bg(palette.hover))
        }
    }

    /// The place of the open feature, which has nothing to show yet.
    fn content(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement + use<> {
        let side = if window.viewport_size().width < px(theme::NARROW_WINDOW) {
            theme::PAGE_PADDING_NARROW
        } else {
            theme::PAGE_PADDING
        };
        let heading = text(cx, self.open.name());
        let open = self.open;

        div()
            .debug_selector(|| "project-content".into())
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(px(theme::SPACE_WIDE))
            .px(px(side))
            .py(px(theme::PAGE_TOP))
            .child(
                div()
                    .id("feature-heading")
                    .debug_selector(move || format!("heading-{}", open.found_by()))
                    .role(Role::Heading)
                    .aria_label(heading)
                    .text_size(px(theme::text_heading(cx)))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(shown(heading)),
            )
            .child(
                shown(text(cx, Text::NotBuilt))
                    .text_size(px(theme::text_large(cx)))
                    .text_color(theme::palette(cx).text_secondary),
            )
    }

    /// What the workspace is: its picture, its name and a line about it, over a line.
    fn identity(
        picture: AnyElement,
        name: SharedString,
        note: SharedString,
        is_path: bool,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let palette = theme::palette(cx);
        let note = fitting(note)
            .text_size(px(theme::text_code(cx)))
            .text_color(palette.text_faint);
        // A path is read letter by letter.
        let note = if is_path {
            note.font_family(interface::code_font(cx))
        } else {
            note
        };

        div()
            .id("project-identity")
            .debug_selector(|| "project-identity".into())
            .role(Role::Heading)
            .aria_label(name.clone())
            .flex()
            .flex_none()
            .items_center()
            .gap(px(theme::SPACE_WIDE))
            .p(px(theme::SPACE_WIDE))
            .border_b(px(theme::LINE_THICKNESS))
            .border_color(palette.line)
            .child(picture)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    // The two lines are as high as the picture.
                    .line_height(relative(1.25))
                    .child(fitting(name).font_weight(FontWeight::SEMIBOLD))
                    .child(note),
            )
    }
}

impl Render for WorkspaceView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let workspaces = self.tabs.read(cx).workspaces();
        let run_state = workspaces.run_state(workspaces.shown());
        // The home workspace is a project of the system: it has what a project has, and in time
        // less of it.
        let (picture, name, note, is_path) = match workspaces.shown() {
            Workspace::Home => (
                kit::home_picture(theme::PROJECT_PICTURE, cx).into_any_element(),
                SharedString::from(text(cx, Text::HomeWorkspace)),
                SharedString::from(text(cx, Text::SystemProject)),
                false,
            ),
            Workspace::Project(at) => {
                let name = SharedString::from(workspaces.name(at));
                let folder = workspaces
                    .projects()
                    .get(at)
                    .map(|folder| folder.display().to_string())
                    .unwrap_or_default();
                (
                    kit::project_picture(&name, theme::PROJECT_PICTURE, cx).into_any_element(),
                    name,
                    SharedString::from(folder),
                    true,
                )
            }
        };

        // The tabs at a side take their column from the window.
        let mut room = f32::from(window.viewport_size().width);
        if matches!(
            interface::tabs_place(cx),
            TabsPlace::Left | TabsPlace::Right
        ) {
            room -= kit::TABS_COLUMN;
        }
        // The search stands still above the features, which scroll when they do not fit.
        let mut features = div()
            .id("project-features")
            .role(Role::TabList)
            .flex()
            .flex_col()
            .px(px(theme::SPACE_WIDE))
            .pb(px(theme::SPACE_WIDE))
            .gap(px(theme::LIST_GAP));
        for (feature, focus) in Feature::ALL.into_iter().zip(&self.entries) {
            features = features.child(self.entry(feature, focus, cx));
        }
        let search = side_panel::search_button(
            "project-search",
            Text::Search,
            Text::SearchProject,
            PROJECT_SEARCH.name,
            &self.search,
            window,
            cx,
        );
        let panel = div()
            .child(Self::identity(picture, name, note, is_path, cx))
            .child(
                div()
                    .flex_none()
                    .p(px(theme::SPACE_WIDE))
                    .pb(px(theme::SPACE))
                    .child(search),
            )
            // Clear of the edge that is dragged.
            .child(
                self.list
                    .area("project-panel-bar", features, theme::RESIZE_GRIP, cx),
            )
            .child(workspace_footer::foot(
                run_state, &self.tabs, &self.foot, cx,
            ));
        let content = self.content(window, cx);
        div()
            .debug_selector(|| "workspace".into())
            .size_full()
            .text_color(theme::palette(cx).text_primary)
            .child(self.side.beside(room, panel, content, cx))
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use gpui::{
        Bounds, Entity, Modifiers, MouseButton, Pixels, TestAppContext, VisualTestContext, point,
        px, size,
    };

    use crate::commands::{self, Run, SETTINGS_OPEN};
    use crate::interface::{self, TabsPlace};
    use crate::shell::Shell;
    use crate::shortcuts;
    use crate::style;
    use crate::theme;

    fn window(cx: &mut TestAppContext) -> &mut VisualTestContext {
        shell(cx).1
    }

    fn shell(cx: &mut TestAppContext) -> (Entity<Shell>, &mut VisualTestContext) {
        cx.update(|cx| {
            crate::kit::init(cx);
            commands::start(cx);
            shortcuts::bind(cx);
        });
        let (shell, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));
        window.simulate_resize(size(px(1280.0), px(800.0)));
        (shell, window)
    }

    fn add(window: &mut VisualTestContext, folders: &[&str]) {
        window.simulate_keystrokes("ctrl-o");
        let folders = folders.iter().map(PathBuf::from).collect();
        window.simulate_path_prompt_response(|_| Some(folders));
        window.run_until_parked();
    }

    fn bounds(window: &mut VisualTestContext, part: &'static str) -> Bounds<Pixels> {
        window.debug_bounds(part).unwrap()
    }

    fn click(window: &mut VisualTestContext, part: &'static str) {
        let at = bounds(window, part).center();
        window.simulate_click(at, Modifiers::default());
    }

    fn shown(window: &mut VisualTestContext, part: &'static str) -> bool {
        window.debug_bounds(part).is_some()
    }

    #[gpui::test]
    fn every_workspace_has_the_panel_and_it_names_the_shown_one(cx: &mut TestAppContext) {
        let window = window(cx);
        // The home workspace is a project of the system.
        assert!(shown(window, "project-panel") && shown(window, "project-content"));
        assert!(shown(window, "text:Home") && shown(window, "text:System project"));

        add(window, &["c:/work/cronus", "c:/work/site"]);
        assert!(shown(window, "text:site") && shown(window, "text:c:/work/site"));
        assert!(!shown(window, "text:c:/work/cronus"));

        let tab = bounds(window, "tab-cronus").center();
        window.simulate_click(tab, Modifiers::default());
        assert!(shown(window, "text:cronus") && shown(window, "text:c:/work/cronus"));
        assert!(!shown(window, "text:site"));

        let home = bounds(window, "tab-pinned").center();
        window.simulate_click(home, Modifiers::default());
        assert!(shown(window, "text:Home") && shown(window, "text:System project"));
        assert!(!shown(window, "text:cronus") && !shown(window, "text:c:/work/cronus"));
    }

    #[gpui::test]
    fn the_panel_and_the_content_fill_the_workspace_at_every_place(cx: &mut TestAppContext) {
        let window = window(cx);
        let long = format!("c:/work/{}", "long-name-".repeat(20));
        add(window, &[&long]);

        for place in TabsPlace::ALL {
            window.update(|_, cx| interface::place_tabs(cx, place));
            for (width, height) in [(640.0, 400.0), (1280.0, 800.0)] {
                window.simulate_resize(size(px(width), px(height)));
                window.run_until_parked();

                let workspace = bounds(window, "workspace");
                let panel = bounds(window, "project-panel");
                let content = bounds(window, "project-content");
                let head = bounds(window, "project-identity");
                assert_eq!(panel.origin, workspace.origin, "{place:?} {width}");
                assert_eq!(content.left(), panel.right(), "{place:?} {width}");
                assert_eq!(
                    content.bottom_right(),
                    workspace.bottom_right(),
                    "{place:?} {width}"
                );
                assert!(content.size.width >= px(200.0), "{place:?} {width}");
                // The name and the path are cut and do not push the panel wider.
                assert!(head.right() <= panel.right(), "{place:?} {width}");
                assert_eq!(head.size.height, px(57.0), "{place:?} {width}");
            }
        }
    }

    /// Puts the pointer at `at` and lets the window draw what it shows there.
    fn point_at(window: &mut VisualTestContext, at: gpui::Point<Pixels>) {
        window.simulate_mouse_move(at, None, Modifiers::default());
        window.update(|window, _| window.refresh());
        window.run_until_parked();
    }

    #[gpui::test]
    fn the_search_of_a_project_opens_by_its_button_and_its_keys(cx: &mut TestAppContext) {
        let window = window(cx);
        add(window, &["c:/work/cronus"]);

        // Under the identity and over the content, as wide as the panel less its padding.
        let (head, panel) = (
            bounds(window, "project-identity"),
            bounds(window, "project-panel"),
        );
        let button = bounds(window, "project-search");
        assert_eq!(button.top(), head.bottom() + px(theme::SPACE_WIDE));
        assert_eq!(button.left(), panel.left() + px(theme::SPACE_WIDE));
        assert_eq!(button.size.height, px(theme::SIDE_ENTRY_HEIGHT));

        let center = button.center();
        window.simulate_click(center, Modifiers::default());
        assert!(shown(window, "project-palette"));
        window.simulate_keystrokes("escape");
        assert!(!shown(window, "project-palette"));

        window.simulate_keystrokes("ctrl-shift-j");
        assert!(shown(window, "project-palette"));
        // A project holds nothing to find yet, and the palette says so.
        window.simulate_input("zzz");
        assert!(shown(window, "text:Nothing found"));
        window.simulate_keystrokes("ctrl-shift-j");
        assert!(!shown(window, "project-palette"));
    }

    #[gpui::test]
    fn the_search_of_a_project_leaves_the_settings_and_works_at_home(cx: &mut TestAppContext) {
        let window = window(cx);
        window.dispatch_action(Run::new(SETTINGS_OPEN.name));
        assert!(shown(window, "settings-page"));

        window.simulate_keystrokes("ctrl-shift-j");

        assert!(shown(window, "project-palette") && !shown(window, "settings-page"));
        assert!(shown(window, "project-search"));
    }

    #[gpui::test]
    fn the_keys_of_the_project_search_show_on_caps_under_the_pointer(cx: &mut TestAppContext) {
        let window = window(cx);
        let button = bounds(window, "project-search");

        point_at(window, point(px(900.0), px(500.0)));
        assert!(!shown(window, "kbd:Ctrl") && !shown(window, "kbd:J"));

        point_at(window, button.center());
        let (ctrl, shift, key) = (
            bounds(window, "kbd:Ctrl"),
            bounds(window, "kbd:Shift"),
            bounds(window, "kbd:J"),
        );
        assert!(ctrl.right() < shift.left() && shift.right() < key.left());
        assert!(key.right() < button.right());
    }

    #[gpui::test]
    fn the_panel_leads_to_four_features_and_shows_the_one_chosen(cx: &mut TestAppContext) {
        let window = window(cx);
        let search = bounds(window, "project-search");

        // They stand one under another below the search, in their order.
        let tops = ["Dashboard", "Chat", "Kanban", "Schedule"]
            .map(|name| bounds(window, name_of(name)).top());
        assert!(search.bottom() < tops[0]);
        assert!(tops.windows(2).all(|pair| pair[0] < pair[1]));
        // The first is open, and its place says it has nothing yet.
        assert!(shown(window, "heading-feature-Dashboard"));
        assert!(shown(window, "text:This section is not built yet."));

        click(window, "feature-Kanban");
        assert!(shown(window, "heading-feature-Kanban"));
        assert!(!shown(window, "heading-feature-Dashboard"));
        // Another workspace keeps the choice, as it is the panel's.
        let home = bounds(window, "tab-pinned").center();
        window.simulate_click(home, Modifiers::default());
        assert!(shown(window, "heading-feature-Kanban"));
    }

    fn name_of(name: &str) -> &'static str {
        match name {
            "Dashboard" => "feature-Dashboard",
            "Chat" => "feature-Chat",
            "Kanban" => "feature-Kanban",
            _ => "feature-Schedule",
        }
    }

    /// Presses Tab `times`, then Enter, which a control takes when it is let go.
    fn tab_and_enter(window: &mut VisualTestContext, times: usize) {
        window.simulate_keystrokes(&"tab ".repeat(times));
        window.simulate_keystrokes("enter");
        window.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
        });
    }

    #[gpui::test]
    fn the_keyboard_reaches_the_search_and_then_the_features(cx: &mut TestAppContext) {
        // The three stops of the title strip and the tabs come first, then the search and the
        // features from the top.
        let window = window(cx);
        tab_and_enter(window, 4);
        assert!(shown(window, "project-palette"));

        let window = self::window(cx);
        tab_and_enter(window, 6);
        assert!(shown(window, "heading-feature-Chat"));
        assert!(!shown(window, "project-palette"));
    }

    #[gpui::test]
    fn the_features_scroll_while_the_search_stays(cx: &mut TestAppContext) {
        let window = window(cx);
        window.simulate_resize(size(px(640.0), px(330.0)));
        let top_of = |window: &mut VisualTestContext, part: &'static str| {
            window.debug_bounds(part).unwrap().top()
        };
        let (search, first) = (
            top_of(window, "project-search"),
            top_of(window, "feature-Dashboard"),
        );
        let panel = bounds(window, "project-panel");
        assert!(bounds(window, "feature-Schedule").bottom() > panel.bottom());

        let track = bounds(window, "project-panel-bar");
        let low = point(track.center().x, track.bottom() - px(2.0));
        window.simulate_click(low, Modifiers::default());

        assert!(top_of(window, "feature-Dashboard") < first);
        assert_eq!(top_of(window, "project-search"), search);
        assert!(
            bounds(window, "feature-Schedule").bottom() <= bounds(window, "project-foot").top()
        );
        assert_eq!(bounds(window, "project-foot").bottom(), panel.bottom());
    }

    #[gpui::test]
    fn the_foot_is_pinned_to_the_bottom_of_the_panel_at_every_place(cx: &mut TestAppContext) {
        let window = window(cx);
        add(window, &["c:/work/cronus"]);
        let (pad, line) = (px(theme::SPACE_WIDE), px(theme::LINE_THICKNESS));

        for place in TabsPlace::ALL {
            window.update(|_, cx| interface::place_tabs(cx, place));
            for (width, height) in [(640.0, 400.0), (1280.0, 800.0)] {
                window.simulate_resize(size(px(width), px(height)));
                window.run_until_parked();
                let case = format!("{place:?} {width}");

                let panel = bounds(window, "project-panel");
                let foot = bounds(window, "project-foot");
                assert_eq!(foot.bottom(), panel.bottom(), "{case}");
                assert_eq!(foot.left(), panel.left(), "{case}");
                // Nothing of the features reaches into the foot.
                let features = bounds(window, "feature-Schedule");
                assert!(features.bottom() <= foot.top() || height < 500.0, "{case}");

                // Each button holds the same space above and below it, and the ends hold the same.
                let (settings, help) = (
                    bounds(window, "project-settings"),
                    bounds(window, "project-help"),
                );
                let player = bounds(window, "project-run");
                assert_eq!(settings.left() - foot.left(), pad, "{case}");
                assert_eq!(foot.right() - player.right(), pad, "{case}");
                for part in [settings, help, player] {
                    assert_eq!(part.top() - (foot.top() + line), pad, "{case}");
                    assert_eq!(foot.bottom() - part.bottom(), pad, "{case}");
                }
                assert!(settings.right() <= help.left() && help.right() < player.left());
            }
        }
    }

    #[gpui::test]
    fn the_player_says_what_each_workspace_was_asked_to_do(cx: &mut TestAppContext) {
        use crate::workspaces::RunState;

        let (shell, window) = shell(cx);
        let state = |window: &mut VisualTestContext| {
            shell.read_with(window, |shell, cx| shell.run_state(cx))
        };
        add(window, &["c:/work/cronus"]);
        assert_eq!(state(window), RunState::Stopped);

        click(window, "run-play");
        assert_eq!(state(window), RunState::Running);
        click(window, "run-pause");
        assert_eq!(state(window), RunState::Paused);

        // Another workspace has its own state, and the first keeps what it was asked.
        let home = bounds(window, "tab-pinned").center();
        window.simulate_click(home, Modifiers::default());
        assert_eq!(state(window), RunState::Stopped);
        click(window, "run-play");
        let tab = bounds(window, "tab-cronus").center();
        window.simulate_click(tab, Modifiers::default());
        assert_eq!(state(window), RunState::Paused);
        click(window, "run-stop");
        assert_eq!(state(window), RunState::Stopped);
    }

    #[gpui::test]
    fn a_tab_shows_that_its_project_runs_or_is_paused_before_its_three_dots(
        cx: &mut TestAppContext,
    ) {
        let window = window(cx);
        add(window, &["c:/work/cronus", "c:/work/site"]);
        let tab = bounds(window, "tab-site");
        assert!(!shown(window, "tab-sign-1") && !shown(window, "tab-sign-pinned"));

        click(window, "run-play");
        let sign = bounds(window, "tab-sign-1");
        let dots = bounds(window, "tab-menu-1");
        assert!(sign.right() <= dots.left() && sign.left() > tab.left());
        assert_eq!(sign.center().y, dots.center().y);
        // The sign takes no room from the tab, and belongs to this project alone.
        assert_eq!(bounds(window, "tab-site"), tab);
        assert!(!shown(window, "tab-sign-0") && !shown(window, "tab-sign-pinned"));

        click(window, "run-pause");
        assert!(shown(window, "tab-sign-1"));
        click(window, "run-stop");
        assert!(!shown(window, "tab-sign-1"));

        // The home workspace has its own tab, with no three dots, and its sign.
        let home = bounds(window, "tab-pinned").center();
        window.simulate_click(home, Modifiers::default());
        click(window, "run-play");
        let sign = bounds(window, "tab-sign-pinned");
        let home = bounds(window, "tab-pinned");
        assert!(sign.right() <= home.right() && sign.left() > home.left());
        assert!(!shown(window, "tab-sign-1"));
    }

    #[gpui::test]
    fn the_keyboard_reaches_the_buttons_of_the_foot_after_the_features(cx: &mut TestAppContext) {
        use crate::workspaces::RunState;

        let (shell, window) = shell(cx);
        // Three stops, the search, four features, then settings, help, run, pause and stop.
        tab_and_enter(window, 12);
        assert_eq!(
            shell.read_with(window, |shell, cx| shell.run_state(cx)),
            RunState::Paused
        );
    }

    #[gpui::test]
    fn the_dragged_width_is_that_of_every_side_panel(cx: &mut TestAppContext) {
        let window = window(cx);
        add(window, &["c:/work/cronus"]);
        assert_eq!(
            bounds(window, "project-panel").size.width,
            px(style::PANEL_WIDTH)
        );

        let from = bounds(window, "project-panel-edge").center();
        let to = point(px(340.0), from.y);
        window.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
        window.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
        window.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
        window.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());

        assert_eq!(bounds(window, "project-panel").size.width, px(340.0));
        window.dispatch_action(Run::new(SETTINGS_OPEN.name));
        assert_eq!(bounds(window, "settings-panel").size.width, px(340.0));
    }
}
