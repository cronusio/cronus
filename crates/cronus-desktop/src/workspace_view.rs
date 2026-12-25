//! What the window shows for the workspace whose tab is chosen. Every workspace has a side panel,
//! which opens with what the workspace is, and beside it the place of the feature that is open.

use gpui::{
    AnyElement, App, AppContext as _, ClickEvent, Context, Div, Entity, FocusHandle, FontWeight,
    InteractiveElement as _, IntoElement, ParentElement as _, Render, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, div, point, prelude::FluentBuilder as _,
    px, relative,
};

use crate::chat::Chat;
use crate::commands::PROJECT_SEARCH;
use crate::features::{self, Feature};
use crate::interface::{self, Side, TabsPlace};
use crate::kit::{self, DragGhost};
use crate::language::{Text, fitting, shown, text};
use crate::part::Part as _;
use crate::project_settings::ProjectSettings;
use crate::scroll::Scrolling;
use crate::settings::order_features;
use crate::sheet;
use crate::sheet::StyledBy as _;
use crate::side_panel::{self, SidePanel};
use crate::tab_strip::TabStrip;
use crate::theme;
use crate::view_header::view_header;
use crate::workspace_footer;
use crate::workspaces::Workspace;

/// What is carried while an entry of the side panel is moved.
struct DraggedFeature(Feature);

pub(crate) struct WorkspaceView {
    /// Knows the open workspaces and the one that is shown.
    tabs: Entity<TabStrip>,
    side: SidePanel,
    search: FocusHandle,
    /// The feature that is open, and the stops of the keyboard for the entries that lead to them.
    open: Feature,
    entries: [(Feature, FocusHandle); Feature::ALL.len()],
    /// The scrolling of the entries.
    list: Scrolling,
    /// The settings of the project, which take the place of the feature while they are open.
    settings: Entity<ProjectSettings>,
    chat: Entity<Chat>,
    /// The stops of the keyboard for the buttons in the foot.
    foot: Vec<FocusHandle>,
}

impl WorkspaceView {
    pub(crate) fn new(tabs: Entity<TabStrip>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe(&tabs, |_, _, cx| cx.notify()).detach();
        Self {
            settings: cx.new(|cx| ProjectSettings::new(tabs.clone(), cx)),
            chat: cx.new(|cx| Chat::new(tabs.clone(), window, cx)),
            tabs,
            side: SidePanel::project("project-panel"),
            search: cx.focus_handle().tab_index(1).tab_stop(true),
            open: Feature::default(),
            entries: Feature::ALL
                .map(|feature| (feature, cx.focus_handle().tab_index(2).tab_stop(true))),
            list: Scrolling::default(),
            foot: (0..workspace_footer::STOPS)
                .map(|_| cx.focus_handle().tab_index(3).tab_stop(true))
                .collect(),
        }
    }

    /// One feature in the side panel, marked while it is open. It stands at the place `at`, in a
    /// panel `width` wide. One that is not pinned is carried by the pointer to another place, and
    /// takes another that is let go over it.
    fn entry(
        &self,
        feature: Feature,
        at: usize,
        width: f32,
        focus: &FocusHandle,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let palette = theme::palette(cx);
        let name = text(cx, feature.name());
        let is_open = feature == self.open;

        let entry = side_panel::entry(feature.found_by(), cx)
            .part(move || feature.found_by().into())
            .track_focus(focus)
            .role(Role::Tab)
            .aria_label(name)
            .aria_selected(is_open)
            .text_color(if is_open {
                palette.text_primary
            } else {
                palette.text_secondary
            })
            .on_click(cx.listener(move |view, event: &ClickEvent, window, cx| {
                view.open = feature;
                // The keyboard stays with who goes through the entries by it.
                if feature == Feature::Chat && !event.is_keyboard() {
                    window.focus(&view.chat.read(cx).focus(cx), cx);
                }
                cx.notify();
            }))
            .child(side_panel::glyph(feature.glyph(), cx))
            .child(fitting(name))
            .when(!feature.is_pinned(), |entry| {
                entry
                    .relative()
                    .on_drag(DraggedFeature(feature), move |_, _, _, cx| {
                        // Beside the panel, so that the entries and the line stay in sight.
                        let list = sheet::panel(cx).list;
                        let aside = match interface::panel_side(cx) {
                            Side::Left => {
                                width - list.padding.right.unwrap_or_default() + theme::SPACE
                            }
                            Side::Right => {
                                -(list.padding.left.unwrap_or_default()
                                    + theme::SPACE
                                    + DragGhost::WIDTH)
                            }
                        };
                        cx.new(|_| DragGhost::new(name.into(), point(px(aside), px(0.0))))
                    })
                    .children([false, true].map(|after| drop_zone(feature, at, after, cx)))
            });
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

    /// The place of the open feature, under its head. Only the chat has anything to show yet.
    fn content(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement + use<> {
        let page = sheet::page(window.viewport_size().width, cx);
        let open = self.open;
        let header = view_header("feature-heading", open.name(), None, &page.header, cx)
            .part(move || format!("heading-{}", open.found_by()));
        let body = div().flex().flex_col().flex_1().min_h_0();
        let body = if open == Feature::Chat {
            body.child(self.chat.clone())
        } else {
            body.styled_by(&page.column).child(
                shown(text(cx, Text::NotBuilt))
                    .text_size(px(theme::text_large(cx)))
                    .text_color(theme::palette(cx).text_secondary),
            )
        };

        div()
            .part(|| "project-content".into())
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .child(header)
            .child(body)
    }

    /// What the workspace is: its picture, its name and a line about it, over a line.
    fn identity(
        picture: AnyElement,
        name: SharedString,
        note: SharedString,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let palette = theme::palette(cx);
        let panel = sheet::panel(cx);
        let note = fitting(note)
            .styled_by(&panel.note)
            .text_color(palette.text_faint);

        div()
            .id("project-identity")
            .part(|| "project-identity".into())
            .role(Role::Heading)
            .aria_label(name.clone())
            .flex()
            .flex_none()
            .items_center()
            .styled_by(&panel.identity)
            .h(px(side_panel::head_height(cx)))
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
                    .line_height(relative(side_panel::HEAD_LINE))
                    .child(fitting(name).font_weight(FontWeight::SEMIBOLD))
                    .child(note),
            )
    }
}

/// One half of an entry, that takes a carried entry let go over it: before this one, or after it
/// with `after`. While letting go would change the order, a line of the accent colour lies in the
/// middle of the gap to the neighbour, which the zone reaches over, so that the line does not jump
/// between the two zones that meet there.
fn drop_zone(feature: Feature, at: usize, after: bool, cx: &App) -> Div {
    let slot = if after { at + 1 } else { at };
    let gap = sheet::panel(cx).list.gap.unwrap_or_default();
    let over = px(-(gap + kit::DROP_LINE) / 2.0);
    let zone = div().absolute().left_0().right_0();
    let zone = if after {
        zone.top(relative(0.5)).bottom(over)
    } else {
        zone.top(over).bottom(relative(0.5))
    };
    zone.border_color(theme::palette(cx).accent)
        .debug_selector(move || {
            let end = if after { "end" } else { "start" };
            format!("drop-{}-{end}", feature.found_by())
        })
        .on_drop(move |dragged: &DraggedFeature, _, cx| {
            let order = features::order(cx);
            let moved = order.moved(dragged.0, slot);
            if moved != order {
                order_features(cx, moved);
            }
        })
        .drag_over::<DraggedFeature>(move |line, dragged, _, cx| {
            let order = features::order(cx);
            if order.moved(dragged.0, slot) == order {
                line
            } else {
                kit::line_along(line, true, after)
            }
        })
}

/// How wide the place of a workspace is: the window, less the column of the tabs when they stand
/// at a side.
fn room(window: &Window, cx: &App) -> f32 {
    let mut room = f32::from(window.viewport_size().width);
    let place = interface::tabs_place(cx);
    if matches!(place, TabsPlace::Left | TabsPlace::Right) {
        let strip = sheet::tabs(place, cx).strip;
        room -= [strip.width, strip.margin.left, strip.margin.right]
            .into_iter()
            .flatten()
            .sum::<f32>();
    }
    room
}

/// What is left of the place of a workspace beside its side panel.
pub(crate) fn room_beside_panel(window: &Window, cx: &App) -> f32 {
    let room = room(window, cx);
    room - SidePanel::width(room, cx)
}

impl Render for WorkspaceView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let workspaces = self.tabs.read(cx).workspaces();
        let shown = workspaces.shown();
        let run_state = workspaces.run_state(shown);
        // The home workspace is a project of the system: it has what a project has, and in time
        // less of it.
        let parts = sheet::panel(cx);
        let picture_size = parts.picture.width.unwrap_or(theme::PROJECT_PICTURE);
        let (picture, name, note) = match workspaces.shown() {
            Workspace::Home => (
                kit::home_picture(picture_size, cx).into_any_element(),
                SharedString::from(text(cx, Text::HomeWorkspace)),
                SharedString::from(text(cx, Text::SystemProject)),
            ),
            Workspace::Project(at) => {
                let name = SharedString::from(workspaces.name(at));
                let folder = workspaces
                    .projects()
                    .get(at)
                    .map(|folder| folder.display().to_string())
                    .unwrap_or_default();
                let picture = match self.tabs.read(cx).picture_of(workspaces.shown(), cx) {
                    Some(picture) => kit::given_picture(
                        picture.source,
                        picture_size,
                        theme::control_radius(cx),
                        {
                            let (name, radius) = (name.clone(), theme::control_radius(cx));
                            move || {
                                kit::project_picture_rounded(&name, picture_size, radius)
                                    .into_any_element()
                            }
                        },
                    )
                    .part(|| "project-picture".into())
                    .into_any_element(),
                    None => kit::project_picture(&name, picture_size, cx).into_any_element(),
                };
                (picture, name, SharedString::from(folder))
            }
        };

        let room = room(window, cx);
        // The search stands still above the features, which scroll when they do not fit.
        let mut features = div()
            .id("project-features")
            .role(Role::TabList)
            .flex()
            .flex_col()
            .styled_by(&parts.list);
        let width = SidePanel::width(room, cx);
        for (at, feature) in features::order(cx).features().into_iter().enumerate() {
            // The stop of the keyboard goes with the entry.
            let entry = self.entries.iter().find(|(of, _)| *of == feature);
            features = features
                .children(entry.map(|(_, focus)| self.entry(feature, at, width, focus, cx)));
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
            .child(Self::identity(picture, name, note, cx))
            .child(div().flex_none().styled_by(&parts.head).child(search))
            // Clear of the edge that is dragged.
            .child(self.list.area(
                "project-panel-bar",
                features,
                side_panel::grip_width(cx),
                cx,
            ))
            .child(workspace_footer::foot(
                shown, run_state, &self.tabs, &self.foot, window, cx,
            ));
        let content = if workspaces.settings_open(shown) {
            self.settings.clone().into_any_element()
        } else {
            self.content(window, cx).into_any_element()
        };
        div()
            .part(|| "workspace".into())
            .size_full()
            .text_color(theme::palette(cx).text_primary)
            .child(self.side.beside(room, panel, content, cx))
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use gpui::{
        Bounds, Entity, Hsla, Modifiers, MouseButton, Pixels, Point, ScaledPixels, TestAppContext,
        VisualTestContext, point, px, size,
    };

    use crate::commands::{self, Run, SETTINGS_OPEN};
    use crate::features::{self, Feature, FeatureOrder};
    use crate::interface::{self, Side, TabsPlace};
    use crate::shading::is_filled;
    use crate::sheet;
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

    /// What the style table says of the panel.
    fn look(window: &mut VisualTestContext) -> sheet::Panel {
        window.update(|_, cx| sheet::panel(cx))
    }

    /// A number the table has to set.
    fn units(value: Option<f32>) -> Pixels {
        px(value.unwrap())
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
    fn the_line_under_a_name_is_of_one_small_size_for_the_system_and_for_a_folder(
        cx: &mut TestAppContext,
    ) {
        let window = window(cx);
        let system = bounds(window, "text:System project");
        let name = bounds(window, "text:Home");

        add(window, &["c:/work/cronus"]);
        let path = bounds(window, "text:c:/work/cronus");
        let project = bounds(window, "text:cronus");

        // The same line height for both, and under the name's, which is larger.
        assert_eq!(path.size.height, system.size.height);
        assert!(path.size.height < name.size.height);
        assert_eq!(name.size.height, project.size.height);
        // A font has a line of a little over its size.
        let note = look(window).note.text_size.unwrap();
        assert!(path.size.height <= px(note * 1.6));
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
                // The picture with its space around and the line under it.
                let look = look(window);
                let padding = look.identity.padding;
                let tall = units(look.picture.height)
                    + units(padding.top)
                    + units(padding.bottom)
                    + px(theme::LINE_THICKNESS);
                assert_eq!(head.size.height, tall, "{place:?} {width}");
            }
        }
    }

    #[gpui::test]
    fn every_view_has_a_head_as_high_as_that_of_the_panel_and_level_with_it(
        cx: &mut TestAppContext,
    ) {
        let window = window(cx);
        add(window, &["c:/work/cronus"]);
        let level = |window: &mut VisualTestContext, head: &'static str, case: &str| {
            let identity = bounds(window, "project-identity");
            let head = bounds(window, head);
            assert_eq!(head.top(), identity.top(), "{case}");
            assert_eq!(head.size.height, identity.size.height, "{case}");
        };

        for (width, height) in [(640.0, 400.0), (1280.0, 800.0)] {
            window.simulate_resize(size(px(width), px(height)));
            window.run_until_parked();
            for feature in Feature::ALL {
                let case = format!("{} {width}", feature.found_by());
                click(window, feature.found_by());
                let head = format!("heading-{}", feature.found_by()).leak();
                level(window, head, &case);
                // It lies over the whole place for content.
                let content = bounds(window, "project-content");
                assert_eq!(
                    bounds(window, head).size.width,
                    content.size.width,
                    "{case}"
                );
            }
        }
        // What the chat shows stays under its head and inside its place.
        click(window, "feature-Chat");
        let (head, content) = (
            bounds(window, "heading-feature-Chat"),
            bounds(window, "project-content"),
        );
        assert!(bounds(window, "chat").top() >= head.bottom());
        assert!(bounds(window, "chat").bottom() <= content.bottom());

        click(window, "project-settings");
        level(window, "project-settings-heading", "project settings");
        window.dispatch_action(Run::new(SETTINGS_OPEN.name));
        let identity_height = window.update(|_, cx| crate::side_panel::head_height(cx));
        let head = bounds(window, "settings-heading");
        assert_eq!(head.size.height, px(identity_height));
    }

    #[gpui::test]
    fn the_two_heads_grow_together_with_a_large_text(cx: &mut TestAppContext) {
        let folder = std::env::temp_dir().join(format!("cronus-head-{}", std::process::id()));
        let file = folder.join("interface.ron");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(&file, "(text: (size: 24))").unwrap();
        cx.update(|cx| interface::start(cx, Some(file)));
        let window = window(cx);
        let plain = units(look(window).picture.height);

        let (identity, head) = (
            bounds(window, "project-identity"),
            bounds(window, "heading-feature-Dashboard"),
        );

        // The words are higher than the picture now, and both heads follow them.
        let padding = look(window).identity.padding;
        let around = units(padding.top) + units(padding.bottom) + px(theme::LINE_THICKNESS);
        assert!(identity.size.height > plain + around);
        assert_eq!(head.size.height, identity.size.height);
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[gpui::test]
    fn the_panel_stands_at_the_side_that_was_chosen_and_the_panel_of_its_settings_at_the_left(
        cx: &mut TestAppContext,
    ) {
        let window = window(cx);
        add(window, &["c:/work/cronus"]);

        window.update(|_, cx| interface::place_panel(cx, Side::Right));
        window.run_until_parked();
        let workspace = bounds(window, "workspace");
        let panel = bounds(window, "project-panel");
        let content = bounds(window, "project-content");
        assert_eq!(panel.right(), workspace.right());
        assert_eq!(content.left(), workspace.left());
        assert_eq!(content.right(), panel.left());

        // The panel of the settings stands at the left whatever the side of the panel of the
        // project, and the page takes what is between them.
        click(window, "project-settings");
        let panel = bounds(window, "project-panel");
        let mine = bounds(window, "project-settings-panel");
        let page = bounds(window, "project-settings-page");
        assert_eq!(panel.right(), workspace.right());
        assert_eq!(mine.left(), workspace.left());
        assert_eq!(page.left(), mine.right());
        assert_eq!(page.right(), panel.left());

        window.update(|_, cx| interface::place_panel(cx, Side::Left));
        window.run_until_parked();
        let panel = bounds(window, "project-panel");
        let mine = bounds(window, "project-settings-panel");
        let page = bounds(window, "project-settings-page");
        assert_eq!(panel.left(), workspace.left());
        assert_eq!(mine.left(), panel.right());
        assert_eq!(page.left(), mine.right());
        assert_eq!(page.right(), workspace.right());
    }

    /// Puts the pointer at `at` and lets the window draw what it shows there.
    fn point_at(window: &mut VisualTestContext, at: gpui::Point<Pixels>) {
        window.simulate_mouse_move(at, None, Modifiers::default());
        window.update(|window, _| window.refresh());
        window.run_until_parked();
    }

    #[gpui::test]
    fn the_gear_of_a_project_is_shaded_while_its_settings_are_open_and_closes_them(
        cx: &mut TestAppContext,
    ) {
        let window = window(cx);
        add(window, &["c:/work/cronus"]);
        let hover = window.update(|_, cx| theme::palette(cx).hover);
        let away = gpui::point(px(640.0), px(400.0));

        point_at(window, away);
        assert!(!is_filled(window, "project-settings", hover));

        click(window, "project-settings");
        point_at(window, away);
        assert!(shown(window, "project-settings-page"));
        assert!(is_filled(window, "project-settings", hover));

        // Pressing it again takes them away, and with them the shade.
        click(window, "project-settings");
        point_at(window, away);
        assert!(!shown(window, "project-settings-page"));
        assert!(!is_filled(window, "project-settings", hover));

        // The help button next to it is never shaded this way.
        assert!(!is_filled(window, "project-help", hover));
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
        let look = look(window);
        assert_eq!(button.top(), head.bottom() + units(look.head.padding.top));
        assert_eq!(button.left(), panel.left() + units(look.head.padding.left));
        assert_eq!(button.size.height, units(look.entry.height));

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
        // The four stops of the title strip, the gear among them, and the tabs come first, then
        // the search and the features from the top.
        let window = window(cx);
        tab_and_enter(window, 6);
        assert!(shown(window, "project-palette"));

        let window = self::window(cx);
        tab_and_enter(window, 8);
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

    /// Carries the pointer, with the button down, to a point.
    fn carry(window: &mut VisualTestContext, to: Point<Pixels>) {
        window.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
        window.update(|window, _| window.refresh());
        window.run_until_parked();
    }

    /// Takes the middle of an entry and carries it a little, as far as it takes to be carried.
    fn grab(window: &mut VisualTestContext, part: &'static str) {
        let from = bounds(window, part).center();
        window.simulate_mouse_move(from, None, Modifiers::default());
        window.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
        carry(window, from + point(px(3.0), px(6.0)));
    }

    fn let_go(window: &mut VisualTestContext, at: Point<Pixels>) {
        window.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
        window.update(|window, _| window.refresh());
        window.run_until_parked();
    }

    /// A point of an entry a little under its top, or a little over its bottom.
    fn near(window: &mut VisualTestContext, part: &'static str, end: bool) -> Point<Pixels> {
        let entry = bounds(window, part);
        let y = if end {
            entry.bottom() - px(6.0)
        } else {
            entry.top() + px(6.0)
        };
        point(entry.center().x, y)
    }

    /// The parts of the window that are drawn in the accent colour: the line where a carried entry
    /// will stand.
    fn lines(window: &mut VisualTestContext) -> Vec<Bounds<ScaledPixels>> {
        window.update(|window, cx| {
            let accent = Hsla::from(theme::palette(cx).accent);
            let mut lines = window
                .painted_quads()
                .into_iter()
                .filter(|quad| quad.background.as_solid() == Some(accent))
                .map(|quad| quad.content_mask.bounds.intersect(&quad.bounds))
                .collect::<Vec<_>>();
            lines.dedup();
            lines
        })
    }

    /// The entries of the panel from the top.
    fn entries(window: &mut VisualTestContext) -> Vec<&'static str> {
        let mut entries = ["Dashboard", "Chat", "Kanban", "Schedule"]
            .map(|name| (bounds(window, name_of(name)).top(), name));
        entries.sort_by(|one, other| one.0.as_f32().total_cmp(&other.0.as_f32()));
        entries.map(|(_, name)| name).to_vec()
    }

    const CHANGED: [&str; 4] = ["Dashboard", "Chat", "Schedule", "Kanban"];

    #[gpui::test]
    fn an_entry_is_carried_to_the_place_the_line_shows(cx: &mut TestAppContext) {
        let window = window(cx);
        let scale = window.update(|window, _| window.scale_factor());
        assert!(lines(window).is_empty());

        grab(window, "feature-Kanban");
        let last = bounds(window, "feature-Schedule");
        // Before the next one it would stay where it is.
        let over = near(window, "feature-Schedule", false);
        carry(window, over);
        assert!(lines(window).is_empty());
        let over = near(window, "feature-Schedule", true);
        carry(window, over);
        let under = Bounds::new(last.bottom_left(), size(last.size.width, px(2.0)));
        assert_eq!(lines(window), [under.scale(scale)]);
        let_go(window, over);

        assert_eq!(entries(window), CHANGED);
        assert!(lines(window).is_empty());
        // Carrying an entry does not open it, and a press still does.
        assert!(shown(window, "heading-feature-Dashboard"));
        click(window, "feature-Kanban");
        assert!(shown(window, "heading-feature-Kanban"));

        // Back again, over the start of the one above it.
        grab(window, "feature-Kanban");
        let above = bounds(window, "feature-Schedule");
        let over = near(window, "feature-Schedule", false);
        carry(window, over);
        let top = above.origin - point(px(0.0), px(2.0));
        let line = Bounds::new(top, size(above.size.width, px(2.0)));
        assert_eq!(lines(window), [line.scale(scale)]);
        let_go(window, over);
        assert_eq!(entries(window), ["Dashboard", "Chat", "Kanban", "Schedule"]);
        assert!(shown(window, "heading-feature-Kanban"));
    }

    #[gpui::test]
    fn the_pinned_entries_are_not_carried_and_take_none(cx: &mut TestAppContext) {
        let window = window(cx);
        let start = entries(window);

        for pinned in ["feature-Dashboard", "feature-Chat"] {
            grab(window, pinned);
            assert!(!window.update(|_, cx| cx.has_active_drag()), "{pinned}");
            let over = near(window, "feature-Schedule", true);
            carry(window, over);
            assert!(lines(window).is_empty(), "{pinned}");
            let_go(window, over);
            assert_eq!(entries(window), start, "{pinned}");
        }
        for (part, end) in [
            ("feature-Dashboard", false),
            ("feature-Chat", false),
            ("project-content", false),
            ("project-search", false),
        ] {
            grab(window, "feature-Schedule");
            assert!(window.update(|_, cx| cx.has_active_drag()));
            let over = near(window, part, end);
            carry(window, over);
            assert!(lines(window).is_empty(), "{part}");
            let_go(window, over);
            assert_eq!(entries(window), start, "{part}");
        }
    }

    #[gpui::test]
    fn the_copy_of_a_carried_entry_stands_beside_the_panel_at_either_side(cx: &mut TestAppContext) {
        let window = window(cx);
        let scale = window.update(|window, _| window.scale_factor());

        for side in Side::ALL {
            window.update(|_, cx| interface::place_panel(cx, side));
            window.run_until_parked();
            grab(window, "feature-Kanban");
            let entry = bounds(window, "feature-Kanban");
            let copy = window.update(|window, cx| {
                let popup = Hsla::from(theme::palette(cx).popup);
                let quads = window.painted_quads();
                quads
                    .into_iter()
                    .map(|quad| (quad.bounds, quad.background.as_solid()))
                    .find(|(bounds, colour)| {
                        *colour == Some(popup) && bounds.size.width == px(160.0).scale(scale)
                    })
            });
            let copy = copy.expect("a copy follows the pointer").0;
            let panel = bounds(window, "project-panel").scale(scale);
            match side {
                Side::Left => assert!(copy.left() >= panel.right()),
                Side::Right => assert!(copy.right() <= panel.left()),
            }
            // It goes along with the pointer from where the entry was.
            let moved = copy.top().as_f32() - entry.scale(scale).top().as_f32();
            assert!((0.0..=6.0 * scale).contains(&moved), "{side:?} {moved}");
            let end = entry.center();
            let_go(window, end);
        }
    }

    #[gpui::test]
    fn the_order_of_the_entries_holds_for_every_workspace_and_after_a_restart(
        cx: &mut TestAppContext,
    ) {
        let folder = std::env::temp_dir().join(format!("cronus-features-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        let file = folder.join("settings.json");
        cx.update(|cx| crate::settings::start(cx, Some(file.clone())));
        let window = window(cx);

        grab(window, "feature-Schedule");
        let over = near(window, "feature-Kanban", false);
        carry(window, over);
        let_go(window, over);
        assert_eq!(entries(window), CHANGED);
        add(window, &["c:/work/cronus"]);
        assert_eq!(entries(window), CHANGED);

        window.update(|_, cx| {
            features::set_order(cx, FeatureOrder::default());
            crate::settings::start(cx, Some(file.clone()));
        });
        window.run_until_parked();
        assert_eq!(entries(window), CHANGED);
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[gpui::test]
    fn the_keyboard_follows_the_order_of_the_entries(cx: &mut TestAppContext) {
        let window = window(cx);
        let changed = FeatureOrder::default().moved(Feature::Kanban, 4);
        window.update(|_, cx| features::set_order(cx, changed));
        window.run_until_parked();

        // The search is the sixth stop.
        tab_and_enter(window, 9);
        assert!(shown(window, "heading-feature-Schedule"));
        window.simulate_keystrokes("tab enter");
        window.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
        });
        assert!(shown(window, "heading-feature-Kanban"));
    }

    #[gpui::test]
    fn the_foot_is_pinned_to_the_bottom_of_the_panel_at_every_place(cx: &mut TestAppContext) {
        let window = window(cx);
        add(window, &["c:/work/cronus"]);
        let pad = look(window).foot.padding;
        let line = px(theme::LINE_THICKNESS);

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
                assert_eq!(settings.left() - foot.left(), units(pad.left), "{case}");
                assert_eq!(foot.right() - player.right(), units(pad.right), "{case}");
                for part in [settings, help, player] {
                    assert_eq!(part.top() - (foot.top() + line), units(pad.top), "{case}");
                    assert_eq!(foot.bottom() - part.bottom(), units(pad.bottom), "{case}");
                }
                assert!(settings.right() <= help.left() && help.right() < player.left());
            }
        }
    }

    #[gpui::test]
    fn one_button_runs_and_pauses_and_another_stops_for_good(cx: &mut TestAppContext) {
        use crate::workspaces::RunState;

        let (shell, window) = shell(cx);
        let state = |window: &mut VisualTestContext| {
            shell.read_with(window, |shell, cx| shell.run_state(cx))
        };
        add(window, &["c:/work/cronus"]);
        assert_eq!(state(window), RunState::Stopped);

        // With nothing to stop, the button that stops does nothing.
        click(window, "run-stop");
        assert_eq!(state(window), RunState::Stopped);

        click(window, "run-toggle");
        assert_eq!(state(window), RunState::Running);
        click(window, "run-toggle");
        assert_eq!(state(window), RunState::Paused);
        click(window, "run-toggle");
        assert_eq!(state(window), RunState::Running);
        // Stopping a paused one ends it too, and the next press runs it anew.
        click(window, "run-toggle");
        click(window, "run-stop");
        assert_eq!(state(window), RunState::Stopped);
        click(window, "run-toggle");
        assert_eq!(state(window), RunState::Running);
        click(window, "run-stop");
        assert_eq!(state(window), RunState::Stopped);

        // Another workspace has its own state, and the first keeps what it was asked.
        click(window, "run-toggle");
        click(window, "run-toggle");
        let home = bounds(window, "tab-pinned").center();
        window.simulate_click(home, Modifiers::default());
        assert_eq!(state(window), RunState::Stopped);
        click(window, "run-toggle");
        let tab = bounds(window, "tab-cronus").center();
        window.simulate_click(tab, Modifiers::default());
        assert_eq!(state(window), RunState::Paused);
        click(window, "run-stop");
        assert_eq!(state(window), RunState::Stopped);
    }

    #[gpui::test]
    fn a_tab_shows_what_goes_on_in_its_project_in_place_of_its_picture(cx: &mut TestAppContext) {
        let window = window(cx);
        add(window, &["c:/work/cronus", "c:/work/site"]);
        let tab = bounds(window, "tab-site");
        let name = bounds(window, "tab-name-1");
        assert!(!shown(window, "tab-sign-1") && !shown(window, "tab-sign-pinned"));

        click(window, "run-toggle");
        let sign = bounds(window, "tab-sign-1");
        assert!(sign.right() <= bounds(window, "tab-name-1").left());
        assert!(sign.left() > tab.left() && sign.right() <= tab.right());
        // It stands where the picture stood: the name does not move and the tab does not change.
        assert_eq!(bounds(window, "tab-name-1"), name);
        assert_eq!(bounds(window, "tab-site"), tab);
        assert!(!shown(window, "tab-sign-0") && !shown(window, "tab-sign-pinned"));

        // Paused, it is still there; stopped, the picture is back.
        click(window, "run-toggle");
        assert!(shown(window, "tab-sign-1"));
        click(window, "run-stop");
        assert!(!shown(window, "tab-sign-1"));
        assert_eq!(bounds(window, "tab-name-1"), name);

        // The home tab does the same with its house, and its three dots stay where they were.
        let home = bounds(window, "tab-pinned").center();
        window.simulate_click(home, Modifiers::default());
        let (tab, name, dots) = (
            bounds(window, "tab-pinned"),
            bounds(window, "tab-name-pinned"),
            bounds(window, "tab-menu-pinned"),
        );
        click(window, "run-toggle");
        let sign = bounds(window, "tab-sign-pinned");
        assert!(sign.right() <= bounds(window, "tab-name-pinned").left());
        assert!(sign.left() > tab.left() && sign.right() <= tab.right());
        assert_eq!(bounds(window, "tab-name-pinned"), name);
        assert_eq!(bounds(window, "tab-pinned"), tab);
        assert_eq!(bounds(window, "tab-menu-pinned"), dots);
        assert!(!shown(window, "tab-sign-1"));
        click(window, "run-stop");
        assert!(!shown(window, "tab-sign-pinned"));
        assert_eq!(bounds(window, "tab-name-pinned"), name);
    }

    #[gpui::test]
    fn the_menu_of_a_tab_runs_pauses_and_stops_its_project_by_entries_with_symbols(
        cx: &mut TestAppContext,
    ) {
        use crate::workspaces::RunState;

        let (shell, window) = shell(cx);
        let state = |window: &mut VisualTestContext| {
            shell.read_with(window, |shell, cx| shell.run_state(cx))
        };
        add(window, &["c:/work/cronus", "c:/work/site"]);
        // The menu is of the tab of the project that is not shown.
        let first = bounds(window, "tab-cronus").center();
        window.simulate_click(first, Modifiers::default());

        // The entries the keys take: the settings, the folder, its path, run and the closing.
        click(window, "tab-menu-1");
        window.simulate_keystrokes("down down down down enter");
        // Taking an entry closes the menu, and the state is that of the project of the tab.
        assert!(!window.update(|_, cx| crate::kit::is_menu_open(cx)));
        assert_eq!(state(window), RunState::Stopped);
        assert!(shown(window, "tab-sign-1") && !shown(window, "tab-sign-0"));

        // Running, it offers to pause and to stop, which it did not before.
        click(window, "tab-menu-1");
        window.simulate_keystrokes("down down down down down enter");
        assert!(!shown(window, "tab-sign-1"));

        // The home tab has its menu too, with the settings and the same two entries.
        let home = bounds(window, "tab-pinned").center();
        window.simulate_click(home, Modifiers::default());
        click(window, "tab-menu-pinned");
        window.simulate_keystrokes("down down enter");
        assert_eq!(state(window), RunState::Running);
        assert!(shown(window, "tab-sign-pinned"));
    }

    #[gpui::test]
    fn the_keyboard_reaches_the_buttons_of_the_foot_after_the_features(cx: &mut TestAppContext) {
        use crate::workspaces::RunState;

        let (shell, window) = shell(cx);
        let state = |window: &mut VisualTestContext| {
            shell.read_with(window, |shell, cx| shell.run_state(cx))
        };
        // Five stops, the search, four features, then settings, help, run and stop; the last
        // is passed over while there is nothing to stop.
        tab_and_enter(window, 13);
        assert_eq!(state(window), RunState::Running);
        tab_and_enter(window, 1);
        assert_eq!(state(window), RunState::Stopped);
    }

    #[gpui::test]
    fn the_settings_of_a_project_open_beside_its_panel_and_have_a_panel_of_their_own(
        cx: &mut TestAppContext,
    ) {
        let window = window(cx);
        add(window, &["c:/work/cronus"]);
        assert!(!shown(window, "project-settings-panel"));

        click(window, "project-settings");
        let panel = bounds(window, "project-panel");
        let mine = bounds(window, "project-settings-panel");
        let page = bounds(window, "project-settings-page");
        // The panel of the project stays; the settings fill the place for content, with a panel of
        // their own of the same width, and take the place of the feature.
        assert!(shown(window, "feature-Dashboard") && !shown(window, "project-content"));
        assert_eq!(mine.left(), panel.right());
        assert_eq!(mine.size.width, panel.size.width);
        assert_eq!(page.left(), mine.right());
        let workspace = bounds(window, "workspace");
        assert_eq!(page.right(), workspace.right());
        assert_eq!(mine.bottom(), workspace.bottom());
        assert_eq!(mine.top(), panel.top());

        // They are those of the project that was shown, and stay while another is.
        let home = bounds(window, "tab-pinned").center();
        window.simulate_click(home, Modifiers::default());
        assert!(!shown(window, "project-settings-panel") && shown(window, "project-content"));
        let tab = bounds(window, "tab-cronus").center();
        window.simulate_click(tab, Modifiers::default());
        assert!(shown(window, "project-settings-panel"));

        // Back, and Escape, leave them.
        click(window, "project-settings-back");
        assert!(!shown(window, "project-settings-panel") && shown(window, "project-content"));
        click(window, "project-settings");
        window.simulate_keystrokes("escape");
        assert!(!shown(window, "project-settings-panel") && shown(window, "project-content"));
    }

    #[gpui::test]
    fn the_settings_of_a_project_have_a_search_of_their_own(cx: &mut TestAppContext) {
        let window = window(cx);
        add(window, &["c:/work/cronus"]);
        click(window, "project-settings");

        // Under the way back and over the sections, as wide as the panel less its padding.
        let (back, panel) = (
            bounds(window, "project-settings-back"),
            bounds(window, "project-settings-panel"),
        );
        let search = bounds(window, "project-settings-search");
        assert!(search.top() >= back.bottom());
        let look = look(window);
        assert_eq!(search.left(), panel.left() + units(look.head.padding.left));
        assert_eq!(search.size.height, units(look.entry.height));
        assert!(bounds(window, "project-settings-section").top() >= search.bottom());
        // The search of the project is there as well, for what the project holds.
        assert!(shown(window, "project-search"));

        click(window, "project-settings-search");
        assert!(shown(window, "project-settings-palette") && !shown(window, "project-palette"));
        assert!(shown(window, "found-section.general"));
        window.simulate_input("zzz");
        assert!(shown(window, "text:Nothing found"));

        // Escape closes the palette and nothing else.
        window.simulate_keystrokes("escape");
        assert!(!shown(window, "project-settings-palette"));
        assert!(shown(window, "project-settings-page"));

        // Choosing the section leaves the settings open.
        click(window, "project-settings-search");
        window.simulate_keystrokes("enter");
        assert!(!shown(window, "project-settings-palette"));
        assert!(shown(window, "project-settings-page"));
    }

    #[gpui::test]
    fn the_search_of_the_settings_of_a_project_opens_them_from_the_palette_of_commands(
        cx: &mut TestAppContext,
    ) {
        let window = window(cx);
        add(window, &["c:/work/cronus"]);
        assert!(!shown(window, "project-settings-panel"));

        window.simulate_keystrokes("ctrl-shift-p");
        window.simulate_input("project settings");
        assert!(shown(window, "found-project.search-settings"));
        window.simulate_keystrokes("enter");

        assert!(shown(window, "project-settings-palette"));
        assert!(shown(window, "project-settings-panel"));
    }

    #[gpui::test]
    fn the_settings_of_the_project_open_from_the_menu_of_its_tab_and_from_home(
        cx: &mut TestAppContext,
    ) {
        let window = window(cx);
        add(window, &["c:/work/cronus", "c:/work/site"]);

        // The menu of the tab that is not shown shows it, with its settings.
        let first = bounds(window, "tab-cronus").center();
        window.simulate_click(first, Modifiers::default());
        click(window, "tab-menu-1");
        window.simulate_keystrokes("down enter");
        assert!(shown(window, "project-settings-panel") && shown(window, "text:site"));

        // The home workspace has them as well.
        let home = bounds(window, "tab-pinned").center();
        window.simulate_click(home, Modifiers::default());
        assert!(!shown(window, "project-settings-panel"));
        click(window, "project-settings");
        assert!(shown(window, "project-settings-panel") && shown(window, "text:Home"));
    }

    #[gpui::test]
    fn the_panel_inside_the_settings_of_a_project_has_a_width_of_its_own(cx: &mut TestAppContext) {
        let window = window(cx);
        add(window, &["c:/work/cronus"]);
        click(window, "project-settings");

        let widths = |window: &mut VisualTestContext| {
            (
                bounds(window, "project-panel").size.width,
                bounds(window, "project-settings-panel").size.width,
            )
        };
        let (outer, inner) = widths(window);
        assert_eq!(outer, inner);

        // The pointer takes the edge at the middle of its strip, and the width follows it step by
        // step without the panel beside it moving, which would move the edge under the pointer.
        let grip = look(window).grip.width.unwrap() / 2.0;
        let from = bounds(window, "project-settings-panel-edge").center();
        window.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
        // The first move starts the drag.
        window.simulate_mouse_move(
            point(from.x + px(10.0), from.y),
            MouseButton::Left,
            Modifiers::default(),
        );
        for by in [30.0, 60.0, 60.0, 100.0] {
            let to = point(from.x + px(by), from.y);
            window.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
            assert_eq!(widths(window), (outer, inner + px(by - grip)), "{by}");
        }
        window.simulate_mouse_up(
            point(from.x + px(100.0), from.y),
            MouseButton::Left,
            Modifiers::default(),
        );
        let (_, wide) = widths(window);

        // The edge of the panel of the project moves that panel alone.
        let from = bounds(window, "project-panel-edge").center();
        let to = point(from.x + px(20.0), from.y);
        window.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
        window.simulate_mouse_move(
            point(from.x + px(10.0), from.y),
            MouseButton::Left,
            Modifiers::default(),
        );
        window.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
        window.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
        assert_eq!(widths(window), (outer + px(20.0 - grip), wide));

        // A double click on the edge takes the panel back to the width of the others.
        let edge = bounds(window, "project-settings-panel-edge").center();
        for click_count in [1, 2] {
            window.simulate_event(gpui::MouseDownEvent {
                position: edge,
                modifiers: Modifiers::default(),
                button: MouseButton::Left,
                click_count,
                first_mouse: false,
            });
            window.simulate_event(gpui::MouseUpEvent {
                position: edge,
                modifiers: Modifiers::default(),
                button: MouseButton::Left,
                click_count,
            });
        }
        let (outer_now, inner_now) = widths(window);
        assert_eq!(outer_now, inner_now);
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
