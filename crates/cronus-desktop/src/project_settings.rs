//! The settings of a project: a page like the settings of the application, but set in the place
//! for content beside the side panel of the project, with a panel of its own for its sections.

use std::path::{Path, PathBuf};

use gpui::{
    App, AppContext as _, Context, Div, ElementId, Entity, FocusHandle, FontWeight,
    InteractiveElement as _, IntoElement, ParentElement as _, Render, Role, Stateful,
    StatefulInteractiveElement as _, Styled as _, Subscription, Window, div, px,
};
use gpui_kit::component::input::{Input, InputEvent, InputState};

use crate::commands::PROJECT_SEARCH_SETTINGS;
use crate::icons::icon;
use crate::interface;
use crate::kit;
use crate::language::{Text, fitting, shown, text};
use crate::scroll::Scrolling;
use crate::settings_page::{card, note};
use crate::side_panel::{self, SidePanel, glyph};
use crate::tab_strip::TabStrip;
use crate::theme;
use crate::workspace_view;
use crate::workspaces::Workspace;

pub(crate) struct ProjectSettings {
    /// Knows which workspace is shown and whether its settings are open.
    tabs: Entity<TabStrip>,
    side: SidePanel,
    back: FocusHandle,
    search: FocusHandle,
    /// The stop of the keyboard for the one section there is.
    section: FocusHandle,
    /// The buttons that give the project a picture and take it back.
    choose: FocusHandle,
    remove: FocusHandle,
    /// The button that takes the name given to the tab back.
    reset: FocusHandle,
    /// The field of the name on the tab, made when the page is first drawn.
    field: Option<Entity<InputState>>,
    /// The folder and the name the field was last given, to tell a change of project or of name
    /// from what is being typed.
    given: Option<(PathBuf, String)>,
    _typed: Option<Subscription>,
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
        // The picture is shown here as it is given and taken back.
        cx.observe(&tabs, |_, _, cx| cx.notify()).detach();
        Self {
            tabs,
            side: SidePanel::nested("project-settings-panel"),
            back: cx.focus_handle().tab_index(4).tab_stop(true),
            search: cx.focus_handle().tab_index(4).tab_stop(true),
            section: cx.focus_handle().tab_index(5).tab_stop(true),
            choose: cx.focus_handle().tab_index(6).tab_stop(true),
            remove: cx.focus_handle().tab_index(6).tab_stop(true),
            reset: cx.focus_handle().tab_index(6).tab_stop(true),
            field: None,
            given: None,
            _typed: None,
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

    /// Makes the field of the name when it is needed, and writes into it the name of the shown
    /// project when the project or its name is not the one it was last given.
    fn sync_field(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let field = match &self.field {
            Some(field) => field.clone(),
            None => {
                let field = cx.new(|cx| InputState::new(window, cx));
                self._typed = Some(cx.subscribe_in(&field, window, |view, _, event, _, cx| {
                    eprintln!("DBG event {}", match event { InputEvent::Change => "change", InputEvent::PressEnter{..} => "enter", InputEvent::Focus => "focus", InputEvent::Blur => "blur" });
                    // What was typed is taken when the person is done with the field.
                    if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                        view.give_name(cx);
                    }
                }));
                self.field = Some(field.clone());
                field
            }
        };
        let now = self.project(cx);
        if now != self.given {
            let name = now
                .as_ref()
                .map(|(_, name)| name.clone())
                .unwrap_or_default();
            field.update(cx, |field, cx| field.set_value(name, window, cx));
            self.given = now;
        }
    }

    /// Gives the shown project the name that stands in the field, if it is another than the one it
    /// has. The field is written anew afterwards, for the name that stands may not be the typed one.
    fn give_name(&mut self, cx: &mut Context<Self>) {
        let (Some(field), Some((folder, name))) = (&self.field, self.given.clone()) else {
            return;
        };
        let typed = field.read(cx).value();
        if typed.trim() != name {
            self.tabs
                .update(cx, |tabs, cx| tabs.set_title(&folder, &typed, cx));
        }
        self.given = None;
        cx.notify();
    }

    /// The card of the name of a project on its tab: the field, and the button that takes the
    /// given name back while there is one.
    fn name_card(&self, folder: &Path, cx: &Context<Self>) -> Option<impl IntoElement + use<>> {
        let field = self.field.as_ref()?;
        let is_given = self.tabs.read(cx).workspaces().title(folder).is_some();
        let folder = folder.to_path_buf();
        let reset = is_given.then(|| {
            page_button("project-name-reset", Text::ResetName, &self.reset, cx).on_click(
                cx.listener(move |view, _, _, cx| {
                    let folder = folder.clone();
                    view.tabs
                        .update(cx, |tabs, cx| tabs.set_title(&folder, "", cx));
                    view.given = None;
                    cx.notify();
                }),
            )
        });

        Some(
            card(Text::ProjectName, cx)
                // A text under the heading is measured at its full length unless it stands in a row
                // that may shrink it, as the note of the picture does.
                .child(
                    div()
                        .flex()
                        .child(note(Text::ProjectNameNote, cx).flex_1().min_w_0()),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(theme::SPACE_WIDE))
                        .child(
                            div()
                                .debug_selector(|| "project-name-field".into())
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .child(
                                    Input::new(field).aria_label(text(cx, Text::ProjectNameField)),
                                ),
                        )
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
        let given = self
            .tabs
            .read(cx)
            .picture_of(self.tabs.read(cx).workspaces().shown(), cx);
        let size = theme::PROJECT_PICTURE * 2.0;
        let name = gpui::SharedString::from(name.to_owned());
        let preview = match &given {
            Some(file) => {
                let (name, radius) = (name.clone(), theme::control_radius(cx));
                kit::given_picture(file.clone(), size, radius, move || {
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
        let remove = given.is_some().then(|| {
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

    /// The page of the section: the picture of the project; the home workspace has none.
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
            )
            .children(self.project(cx).map_or_else(
                || {
                    // The home workspace is a project of the system: it has nothing to set yet.
                    vec![
                        shown(text(cx, Text::NotBuilt))
                            .text_size(px(theme::text_large(cx)))
                            .text_color(theme::palette(cx).text_secondary)
                            .into_any_element(),
                    ]
                },
                |(folder, name)| {
                    vec![
                        self.name_card(&folder, cx)
                            .map(IntoElement::into_any_element)
                            .unwrap_or_else(|| div().into_any_element()),
                        self.picture_card(folder, &name, cx)
                            .map(IntoElement::into_any_element)
                            .unwrap_or_else(|| div().into_any_element()),
                    ]
                },
            ));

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
        self.sync_field(window, cx);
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
            // Its page may be wider than what is left, and then it scrolls: the row gives way.
            .min_w_0()
    }
}
