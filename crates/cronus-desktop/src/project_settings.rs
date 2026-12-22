//! The settings of a project: a page like the settings of the application, but set in the place
//! for content beside the side panel of the project, with a panel of its own for its sections.

use std::path::{Path, PathBuf};

use gpui::{
    App, Context, Div, ElementId, Entity, FocusHandle, FontWeight, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, Role, Stateful, StatefulInteractiveElement as _,
    Styled as _, Window, div, px,
};

use crate::commands::PROJECT_SEARCH_SETTINGS;
use crate::icons::icon;
use crate::interface;
use crate::kit::{self, Field};
use crate::language::{Text, fitting, shown, text};
use crate::scroll::Scrolling;
use crate::settings_page::{card, note};
use crate::side_panel::{self, SidePanel, glyph};
use crate::tab_strip::TabStrip;
use crate::theme;
use crate::workspace_view;
use crate::workspaces::Workspace;

/// The places of what the page holds in the order of the Tab key, after the panel. The field needs
/// one of its own: a group of stops comes after the single stops of the same number.
const NAME_STOP: isize = 6;
const RESET_STOP: isize = 7;
const PICTURE_STOP: isize = 8;

pub(crate) struct ProjectSettings {
    /// Knows which workspace is shown and whether its settings are open.
    tabs: Entity<TabStrip>,
    side: SidePanel,
    back: FocusHandle,
    search: FocusHandle,
    /// The stop of the keyboard for the one section there is.
    section: FocusHandle,
    /// The field of the name on the tab, made when the page is first drawn.
    name: Option<Field>,
    /// The project whose name stands in the field, and that name. Without it the field is written
    /// anew when the page is drawn.
    named: Option<(PathBuf, String)>,
    /// The button that takes the given name back.
    reset: FocusHandle,
    /// The buttons that give the project a picture and take it back.
    choose: FocusHandle,
    remove: FocusHandle,
    list: Scrolling,
    page_list: Scrolling,
}

/// A button of the page: the shade of a control and a line, a stop of the keyboard.
fn page_button(id: &'static str, label: Text, focus: &FocusHandle, cx: &App) -> Stateful<Div> {
    let palette = theme::palette(cx);
    let hover = palette.hover;
    let name = text(cx, label);

    div()
        .id(ElementId::from(id))
        .debug_selector(move || id.into())
        .track_focus(focus)
        .role(Role::Button)
        .aria_label(name)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(px(theme::MENU_ENTRY_HEIGHT))
        .px(px(theme::SPACE_WIDE))
        .rounded(px(theme::control_radius(cx)))
        .bg(palette.control)
        .border(px(theme::LINE_THICKNESS))
        .border_color(palette.line)
        .hover(move |style| style.bg(hover))
        .focus_visible(move |style| style.border_color(palette.text_secondary))
        .child(shown(name))
}

impl ProjectSettings {
    pub(crate) fn new(tabs: Entity<TabStrip>, cx: &mut Context<Self>) -> Self {
        // The name and the picture are shown here as they are given and taken back.
        cx.observe(&tabs, |view, _, cx| {
            // The page was closed, or another project came into view, with a name still in the
            // field that was typed for this one.
            let workspaces = view.tabs.read(cx).workspaces();
            let is_open = workspaces.settings_open(workspaces.shown());
            let shown = view.project(cx).map(|(folder, _)| folder);
            if !is_open || view.named.as_ref().map(|(folder, _)| folder) != shown.as_ref() {
                view.take_name(cx);
            }
            cx.notify();
        })
        .detach();
        Self {
            tabs,
            side: SidePanel::nested("project-settings-panel"),
            back: cx.focus_handle().tab_index(4).tab_stop(true),
            search: cx.focus_handle().tab_index(4).tab_stop(true),
            section: cx.focus_handle().tab_index(5).tab_stop(true),
            name: None,
            named: None,
            reset: cx.focus_handle().tab_index(RESET_STOP).tab_stop(true),
            choose: cx.focus_handle().tab_index(PICTURE_STOP).tab_stop(true),
            remove: cx.focus_handle().tab_index(PICTURE_STOP).tab_stop(true),
            list: Scrolling::default(),
            page_list: Scrolling::default(),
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

    /// The folder and the name of the shown project, if the shown workspace is one.
    fn project(&self, cx: &Context<Self>) -> Option<(PathBuf, String)> {
        let workspaces = self.tabs.read(cx).workspaces();
        let Workspace::Project(at) = workspaces.shown() else {
            return None;
        };
        Some((workspaces.projects().get(at)?.clone(), workspaces.name(at)))
    }

    /// Makes the field of the name when it is needed, and writes the name of the shown project into
    /// it when that is not the one that stands there. What is being typed is left alone.
    fn write_name(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = self.project(cx);
        let field = self
            .name
            .get_or_insert_with(|| Field::new(window, cx, Self::take_name));
        if now != self.named {
            let name = now.clone().map(|(_, name)| name).unwrap_or_default();
            field.set_text(name.into(), window, cx);
            self.named = now;
        }
    }

    /// Gives the project whose name stands in the field the words that were typed there, if there
    /// are any. The field is written anew after it: blank words leave the name of the folder.
    fn take_name(&mut self, cx: &mut Context<Self>) {
        let (Some(field), Some((folder, name))) = (&self.name, &self.named) else {
            return;
        };
        let typed = field.text(cx);
        if *typed == *name {
            return;
        }
        let folder = folder.clone();
        self.named = None;
        self.tabs
            .update(cx, |tabs, cx| tabs.set_title(&folder, &typed, cx));
        cx.notify();
    }

    /// The card of the name of a project on its tab: the field, and the button that takes a given
    /// name back while there is one.
    fn name_card(&self, folder: &Path, cx: &Context<Self>) -> Option<impl IntoElement + use<>> {
        let field = self.name.as_ref()?.element(
            "project-name-field",
            text(cx, Text::ProjectNameField).into(),
            NAME_STOP,
            cx,
        );
        let is_given = self.tabs.read(cx).workspaces().title(folder).is_some();
        let reset = is_given.then(|| {
            let folder = folder.to_path_buf();
            page_button("project-name-reset", Text::ResetName, &self.reset, cx).on_click(
                cx.listener(move |view, _, _, cx| {
                    view.tabs
                        .update(cx, |tabs, cx| tabs.set_title(&folder, "", cx));
                }),
            )
        });

        Some(
            card(Text::ProjectName, cx)
                .child(note(Text::ProjectNameNote, cx))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(theme::SPACE_WIDE))
                        .child(field)
                        .children(reset),
                ),
        )
    }

    /// The card of the picture of a project: how it looks now, and the buttons that change it.
    /// Without a place to keep the copies there is nothing to offer.
    fn picture_card(
        &self,
        folder: PathBuf,
        name: &str,
        cx: &Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        TabStrip::pictures_folder(cx)?;
        let tabs = self.tabs.read(cx);
        let picture = tabs.picture_of(tabs.workspaces().shown(), cx);
        let is_given = picture
            .as_ref()
            .is_some_and(|picture| picture.found.is_none());
        let found = picture.as_ref().and_then(|picture| picture.found.clone());
        let size = theme::PROJECT_PICTURE * 2.0;
        let name = gpui::SharedString::from(name.to_owned());
        let preview = match picture {
            Some(picture) => {
                let (name, radius) = (name.clone(), theme::control_radius(cx));
                kit::given_picture(picture.source, size, radius, move || {
                    gpui::IntoElement::into_any_element(kit::project_picture_rounded(
                        &name, size, radius,
                    ))
                })
                .into_any_element()
            }
            None => kit::project_picture(&name, size, cx).into_any_element(),
        };

        let choose = page_button(
            "project-picture-choose",
            Text::ChoosePicture,
            &self.choose,
            cx,
        )
        .on_click({
            let folder = folder.clone();
            cx.listener(move |view, _, window, cx| {
                let folder = folder.clone();
                view.tabs
                    .update(cx, |tabs, cx| tabs.choose_picture(folder, window, cx));
            })
        });
        let remove = is_given.then(|| {
            page_button(
                "project-picture-remove",
                Text::RemovePicture,
                &self.remove,
                cx,
            )
            .on_click(cx.listener(move |view, _, _, cx| {
                let folder = folder.clone();
                view.tabs
                    .update(cx, |tabs, cx| tabs.set_picture(folder, None, cx));
            }))
        });

        Some(
            card(Text::ProjectPicture, cx).child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(theme::CARD_PADDING))
                    .child(
                        div()
                            .debug_selector(|| "project-settings-picture".into())
                            .flex_none()
                            .child(preview),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(theme::SPACE_WIDE))
                            .child(note(Text::ProjectPictureNote, cx))
                            .children(found.map(|file| {
                                fitting(format!(
                                    "{} {}",
                                    text(cx, Text::PictureFromFolder),
                                    file.display()
                                ))
                                .debug_selector(|| "project-picture-found".into())
                                .text_size(px(theme::text_small(cx)))
                                .text_color(theme::palette(cx).text_secondary)
                            }))
                            .child(
                                div()
                                    .flex()
                                    .gap(px(theme::SPACE_WIDE))
                                    .child(choose)
                                    .children(remove),
                            ),
                    ),
            ),
        )
    }

    /// The page of the section: the name and the picture of the project; the home workspace has
    /// neither.
    fn page(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement + use<> {
        let side = if window.viewport_size().width < px(theme::NARROW_WINDOW) {
            theme::PAGE_PADDING_NARROW
        } else {
            theme::PAGE_PADDING
        };
        let heading = text(cx, Text::General);

        let column = div()
            .debug_selector(|| "project-settings-column".into())
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .max_w(px(interface::current(cx).page.max_width))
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
            );
        let column = match self.project(cx) {
            Some((folder, name)) => column
                .children(self.name_card(&folder, cx))
                .children(self.picture_card(folder, &name, cx)),
            // The home workspace is a project of the system: it has nothing to set yet.
            None => column.child(
                shown(text(cx, Text::NotBuilt))
                    .text_size(px(theme::text_large(cx)))
                    .text_color(theme::palette(cx).text_secondary),
            ),
        };

        // A page that outgrows its place scrolls, as the pages of the settings of the application.
        let content = div()
            .id("project-settings-content")
            .flex()
            .flex_col()
            .items_center()
            .text_size(px(theme::text_body(cx)))
            .child(column);
        self.page_list
            .area("project-settings-content-bar", content, theme::LIST_GAP, cx)
            .debug_selector(|| "project-settings-page".into())
    }
}

impl Render for ProjectSettings {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.write_name(window, cx);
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
            // Without it the row is as wide as its page would like to be.
            .min_w_0()
    }
}
