//! The settings of a project: a page like the settings of the application, but set in the place
//! for content beside the side panel of the project, with a panel of its own for its sections.

use gpui::{
    Context, Entity, FocusHandle, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Role, StatefulInteractiveElement as _, Styled as _, Window, div,
    px,
};

use crate::commands::PROJECT_SEARCH_SETTINGS;
use crate::icons::icon;
use crate::language::{Text, fitting, shown, text};
use crate::scroll::Scrolling;
use crate::side_panel::{self, SidePanel, glyph};
use crate::tab_strip::TabStrip;
use crate::theme;
use crate::workspace_view;

pub(crate) struct ProjectSettings {
    /// Knows which workspace is shown and whether its settings are open.
    tabs: Entity<TabStrip>,
    side: SidePanel,
    back: FocusHandle,
    search: FocusHandle,
    /// The stop of the keyboard for the one section there is.
    section: FocusHandle,
    list: Scrolling,
}

impl ProjectSettings {
    pub(crate) fn new(tabs: Entity<TabStrip>, cx: &mut Context<Self>) -> Self {
        Self {
            tabs,
            side: SidePanel::nested("project-settings-panel"),
            back: cx.focus_handle().tab_index(4).tab_stop(true),
            search: cx.focus_handle().tab_index(4).tab_stop(true),
            section: cx.focus_handle().tab_index(5).tab_stop(true),
            list: Scrolling::default(),
        }
    }

    /// The way back to the features of the project, above the sections.
    fn back(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let palette = theme::palette(cx);
        let hover = palette.hover;
        let name = text(cx, Text::BackToProject);

        side_panel::entry("project-settings-back", cx)
            .debug_selector(|| "project-settings-back".into())
            .track_focus(&self.back)
            .role(Role::Button)
            .aria_label(name)
            .text_color(palette.text_secondary)
            .hover(move |style| style.bg(hover))
            .focus_visible(move |style| style.bg(hover))
            .on_click(cx.listener(|view, _, _, cx| view.leave(cx)))
            // The arrow of the title strip, in the column of the marks of the sections.
            .child(
                div()
                    .flex()
                    .flex_none()
                    .justify_center()
                    .w(px(theme::SIDE_GLYPH))
                    .child(icon("\u{e72b}", theme::STRIP_GLYPH, cx)),
            )
            .child(shown(name))
    }

    /// Closes the settings of the shown workspace.
    pub(crate) fn leave(&self, cx: &mut Context<Self>) {
        self.tabs.update(cx, |tabs, cx| {
            let shown = tabs.workspaces().shown();
            tabs.set_settings_open(shown, false, cx);
        });
    }

    /// The one section, marked as open for it is the only one.
    fn section(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let palette = theme::palette(cx);
        let name = text(cx, Text::General);

        side_panel::entry("project-settings-section", cx)
            .debug_selector(|| "project-settings-section".into())
            .track_focus(&self.section)
            .role(Role::Tab)
            .aria_label(name)
            .aria_selected(true)
            .text_color(palette.text_primary)
            .bg(palette.selected)
            .focus_visible(move |style| style.bg(palette.selected_focus))
            .child(glyph("\u{e9e9}", cx))
            .child(fitting(name))
    }

    /// The page of the section: nothing is set in a project yet.
    fn page(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement + use<> {
        let side = if window.viewport_size().width < px(theme::NARROW_WINDOW) {
            theme::PAGE_PADDING_NARROW
        } else {
            theme::PAGE_PADDING
        };
        let heading = text(cx, Text::General);

        div()
            .debug_selector(|| "project-settings-page".into())
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(px(theme::SPACE_WIDE))
            .px(px(side))
            .py(px(theme::PAGE_TOP))
            .child(
                div()
                    .id("project-settings-heading")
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
}

impl Render for ProjectSettings {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // What is left of the window beside the side panel of the project.
        let room = workspace_view::room_beside_panel(window, cx);
        // The way back and the search stand still above the sections.
        let head = div()
            .flex()
            .flex_col()
            .flex_none()
            .p(px(theme::SPACE_WIDE))
            .pb(px(theme::SPACE))
            .gap(px(theme::LIST_GAP))
            .child(self.back(cx))
            .child(side_panel::search_button(
                "project-settings-search",
                Text::SearchSettings,
                Text::SearchProjectSettings,
                PROJECT_SEARCH_SETTINGS.name,
                &self.search,
                window,
                cx,
            ));
        let panel = div().child(head).child(
            self.list.area(
                "project-settings-bar",
                div()
                    .id("project-settings-sections")
                    .role(Role::TabList)
                    .flex()
                    .flex_col()
                    .px(px(theme::SPACE_WIDE))
                    .pb(px(theme::SPACE_WIDE))
                    .child(self.section(cx)),
                theme::RESIZE_GRIP,
                cx,
            ),
        );
        self.side
            .beside(room, panel, self.page(window, cx), cx)
            .size_full()
    }
}
