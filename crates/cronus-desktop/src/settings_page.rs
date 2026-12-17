//! The settings of the whole application: they fill the content area, with the sections in a panel
//! at the side and the page of the open section beside it.

use std::cell::Cell;

use gpui::{
    App, AppContext as _, Context, Div, DragMoveEvent, ElementId, Empty, Entity, FocusHandle,
    FontWeight, InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, Render,
    Rgba, Role, Stateful, StatefulInteractiveElement as _, Styled as _, Toggled, Window, actions,
    div, px, relative,
};

use crate::appearance::{self, ColorScheme, Theme, Variant};
use crate::icons::icon;
use crate::interface::{self, Side, TabsPlace};
use crate::kit::{Choice, Select};
use crate::language::{self, LanguageChoice, Text, fitting, shown, text};
use crate::scroll::Scrolling;
use crate::settings::{
    choose_color_scheme, choose_language, choose_tabs_place, choose_theme, keep_panel_width,
};
use crate::settings_sections::{GROUPS, Section, sections};
use crate::theme::{self, Palette};

actions!(
    cronus,
    [
        /// The way out of the settings. No command: nothing but the page itself asks for it.
        CloseSettings
    ]
);

/// What is dragged while the edge of the side panel is moved.
struct PanelEdge;

pub(crate) struct SettingsPage {
    pub(crate) focus: FocusHandle,
    back: FocusHandle,
    /// The stops of the side panel, one for each section.
    entries: Vec<(Section, FocusHandle)>,
    language: Entity<Select<LanguageChoice>>,
    tabs: Entity<Select<TabsPlace>>,
    schemes: [FocusHandle; ColorScheme::ALL.len()],
    themes: [FocusHandle; Theme::ALL.len()],
    /// The buttons of the interface file.
    file: [FocusHandle; 2],
    /// Whether the edge of the side panel is being dragged.
    resizing: bool,
    open: Section,
    /// The scrolling of the sections and of the page beside them.
    section_list: Scrolling,
    page_list: Scrolling,
    /// The section the list was last scrolled to for the keyboard.
    followed: Cell<Option<Section>>,
}

impl SettingsPage {
    pub(crate) fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle(),
            back: cx.focus_handle().tab_index(1).tab_stop(true),
            entries: sections()
                .map(|section| (section, cx.focus_handle().tab_index(2).tab_stop(true)))
                .collect(),
            language: cx.new(|cx| Select::new(3, cx)),
            tabs: cx.new(|cx| Select::new(3, cx)),
            schemes: ColorScheme::ALL.map(|_| cx.focus_handle().tab_index(3).tab_stop(true)),
            themes: Theme::ALL.map(|_| cx.focus_handle().tab_index(3).tab_stop(true)),
            file: [(); 2].map(|()| cx.focus_handle().tab_index(3).tab_stop(true)),
            resizing: false,
            open: Section::default(),
            section_list: Scrolling::default(),
            page_list: Scrolling::default(),
            followed: Cell::new(None),
        }
    }

    /// Leaves the list that is open on the page, if there is one.
    pub(crate) fn close_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.language
            .update(cx, |language, cx| language.close(window, cx));
        self.tabs.update(cx, |tabs, cx| tabs.close(window, cx));
    }

    fn show(&mut self, section: Section, cx: &mut Context<Self>) {
        if self.open != section {
            self.page_list.to_top();
        }
        self.open = section;
        cx.notify();
    }

    /// Takes the side panel to where its edge is dragged.
    fn drag_edge(
        &mut self,
        event: &DragMoveEvent<PanelEdge>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let pointer = event.event.position.x;
        let width = match interface::current(cx).side_panel.position {
            Side::Left => pointer - event.bounds.left(),
            Side::Right => event.bounds.right() - pointer,
        };
        self.resizing = true;
        interface::drag_panel(cx, width.into());
    }

    /// Keeps the dragged width once the button is let go.
    fn release_edge(&mut self, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.resizing) {
            keep_panel_width(cx);
        }
    }

    /// The edge of the side panel: dragging it sets the width, a double click takes the width back
    /// to that of the interface file.
    fn edge(side: Side, cx: &Context<Self>) -> impl IntoElement + use<> {
        let hover = theme::palette(cx).hover;
        let edge = div()
            .id("settings-panel-edge")
            .debug_selector(|| "settings-panel-edge".into())
            .absolute()
            .top_0()
            .h_full()
            .w(px(theme::RESIZE_GRIP))
            .occlude()
            .cursor_col_resize()
            .hover(move |style| style.bg(hover))
            .on_drag(PanelEdge, |_, _, _, cx| cx.new(|_| Empty))
            .on_click(|event, _, cx| {
                if event.click_count() == 2 {
                    interface::set_dragged(cx, None);
                    keep_panel_width(cx);
                }
            });
        match side {
            Side::Left => edge.right_0(),
            Side::Right => edge.left_0(),
        }
    }

    /// The button that leaves the settings, above the sections.
    fn back(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let palette = theme::palette(cx);
        let hover = palette.hover;
        let name = text(cx, Text::BackToApp);

        side_entry("settings-back", cx)
            .debug_selector(|| "settings-back".into())
            .track_focus(&self.back)
            .role(Role::Button)
            .aria_label(name)
            .text_color(palette.text_secondary)
            .hover(move |style| style.bg(hover))
            .focus_visible(move |style| style.bg(hover))
            .on_click(|_, window, cx| {
                window.dispatch_action(Box::new(CloseSettings), cx);
            })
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

    /// The field the search will be typed in; until it works it takes nothing.
    fn search(cx: &Context<Self>) -> impl IntoElement + use<> {
        let palette = theme::palette(cx);
        let name = text(cx, Text::SearchSettings);

        div()
            .id("settings-search")
            .debug_selector(|| "settings-search".into())
            .role(Role::SearchInput)
            .aria_label(name)
            .aria_description(text(cx, Text::SearchUnavailable))
            .flex()
            .flex_none()
            .items_center()
            .gap(px(theme::SPACE_WIDE))
            .h(px(theme::SIDE_ENTRY_HEIGHT))
            .px(px(theme::SPACE_WIDE))
            .rounded(px(theme::control_radius(cx)))
            .bg(palette.control)
            .border(px(theme::LINE_THICKNESS))
            .border_color(palette.line)
            .text_color(palette.text_faint)
            .child(glyph("\u{e721}", cx))
            .child(shown(name))
    }

    /// One section in the side panel, marked while its page is open.
    fn entry(
        &self,
        section: Section,
        focus: &FocusHandle,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let palette = theme::palette(cx);
        let name = text(cx, section.name());
        let is_open = section == self.open;

        let entry = side_entry(("section", section as usize), cx)
            .debug_selector(move || format!("settings-section-{section:?}"))
            .track_focus(focus)
            .role(Role::Tab)
            .aria_label(name)
            .aria_selected(is_open)
            .text_color(if is_open {
                palette.text_primary
            } else {
                palette.text_secondary
            })
            .on_click(cx.listener(move |page, _, _, cx| page.show(section, cx)))
            .child(glyph(section.glyph(), cx))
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

    /// The side panel: the way back, the search and the sections under their groups.
    fn side_panel(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement + use<> {
        let palette = theme::palette(cx);
        let settings = &interface::current(cx).side_panel;
        let side = settings.position;
        let width = interface::panel_width(
            settings,
            interface::dragged(cx),
            window.viewport_size().width.into(),
        );
        let mut entries = self.entries.iter();

        let mut list = div()
            .id("settings-sections")
            .role(Role::TabList)
            .flex()
            .flex_col()
            .px(px(theme::SPACE_WIDE))
            .pb(px(theme::SPACE_WIDE))
            .gap(px(theme::LIST_GAP));
        // The rows of the list so far, headings and sections, and whether one has the keyboard.
        let mut rows = 0;
        let mut focused = None;

        for (heading, sections) in GROUPS {
            if let Some(heading) = heading {
                rows += 1;
                list = list.child(
                    shown(text(cx, heading))
                        .flex_none()
                        .pt(px(theme::SPACE))
                        .px(px(theme::SPACE_WIDE))
                        .text_size(px(theme::text_group(cx)))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(palette.text_faint),
                );
            }
            for (section, focus) in entries.by_ref().take(sections.len()) {
                if focus.is_focused(window) {
                    focused = Some(*section);
                    // Once for each move, so that the wheel can still take the list elsewhere.
                    if self.followed.get() != focused {
                        self.section_list.handle.scroll_to_item(rows);
                    }
                }
                rows += 1;
                list = list.child(self.entry(*section, focus, cx));
            }
        }
        self.followed.set(focused);

        // The way back and the search stand still above the sections.
        let head = div()
            .debug_selector(|| "settings-panel-head".into())
            .flex()
            .flex_col()
            .flex_none()
            .p(px(theme::SPACE_WIDE))
            .pb(px(theme::SPACE))
            .gap(px(theme::LIST_GAP))
            .child(self.back(cx))
            .child(Self::search(cx));
        let panel = div()
            .debug_selector(|| "settings-panel".into())
            .flex()
            .flex_col()
            .size_full()
            .border_color(palette.line)
            .text_size(px(theme::text_body(cx)))
            .child(head)
            // Clear of the edge that is dragged.
            .child(
                self.section_list
                    .area("settings-panel-bar", list, theme::RESIZE_GRIP, cx),
            );
        // The line stands on the edge that faces the page.
        let panel = match side {
            Side::Left => panel.border_r(px(theme::LINE_THICKNESS)),
            Side::Right => panel.border_l(px(theme::LINE_THICKNESS)),
        };

        div()
            .relative()
            .flex_none()
            .w(px(width))
            .h_full()
            .child(panel)
            .child(Self::edge(side, cx))
    }

    /// One colour scheme to choose: a small picture of the window in it, and its name.
    fn scheme_choice(
        choice: ColorScheme,
        focus: &FocusHandle,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let theme = appearance::theme(cx);
        let name = text(cx, choice.name());
        let is_chosen = choice == appearance::color_scheme(cx);
        // The system scheme is shown half in each variant.
        let (left, right) = match choice {
            ColorScheme::System => (Variant::Dark, Variant::Light),
            ColorScheme::Dark => (Variant::Dark, Variant::Dark),
            ColorScheme::Light => (Variant::Light, Variant::Light),
        };

        option_tile(("scheme", choice as usize), focus, is_chosen, cx)
            .debug_selector(move || format!("scheme-{choice:?}"))
            .aria_label(name)
            .on_click(move |_, _, cx| choose_color_scheme(cx, choice))
            .child(preview(theme::of(theme, left), theme::of(theme, right), cx))
            .child(shown(name))
    }

    /// The card of the appearance page that holds the colour scheme.
    fn scheme_card(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        card(Text::ColorScheme, cx)
            .debug_selector(|| "settings-card".into())
            .child(note(Text::SchemeFollows, cx))
            .child(
                div()
                    .id("color-schemes")
                    .role(Role::RadioGroup)
                    .aria_label(text(cx, Text::ColorScheme))
                    .flex()
                    .gap(px(theme::SPACE_WIDE))
                    .children(
                        ColorScheme::ALL
                            .into_iter()
                            .zip(&self.schemes)
                            .map(|(choice, focus)| Self::scheme_choice(choice, focus, cx)),
                    ),
            )
    }

    /// One theme to choose: a small picture of the window in it, in the variant in use, and its
    /// name.
    fn theme_choice(
        choice: Theme,
        focus: &FocusHandle,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let name = choice.name();
        let is_chosen = choice == appearance::theme(cx);
        let colours = theme::of(choice, appearance::variant(cx));

        option_tile(("theme", choice as usize), focus, is_chosen, cx)
            .debug_selector(move || format!("theme-{choice:?}"))
            .aria_label(name)
            .on_click(move |_, _, cx| choose_theme(cx, choice))
            .child(preview(colours, colours, cx))
            .child(shown(name))
    }

    /// The card of the appearance page that holds the themes.
    fn themes_card(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement + use<> {
        // Four in a row where there is room for them, otherwise two.
        let columns = if window.viewport_size().width < px(theme::NARROW_WINDOW) {
            2
        } else {
            4
        };

        card(Text::Themes, cx)
            .debug_selector(|| "themes-card".into())
            .child(note(Text::ThemesAbout, cx))
            .child(
                div()
                    .id("themes")
                    .role(Role::RadioGroup)
                    .aria_label(text(cx, Text::Themes))
                    .grid()
                    .grid_cols(columns)
                    .gap(px(theme::SPACE_WIDE))
                    .children(
                        Theme::ALL
                            .into_iter()
                            .zip(&self.themes)
                            .map(|(choice, focus)| Self::theme_choice(choice, focus, cx)),
                    ),
            )
    }

    /// The card of the appearance page that leads to the interface file and says what is wrong
    /// with it.
    fn file_card(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let palette = theme::palette(cx);
        let [open, reveal] = &self.file;
        let mut card = card(Text::InterfaceFile, cx)
            .debug_selector(|| "file-card".into())
            .child(note(Text::InterfaceFileAbout, cx));

        if let Some(path) = interface::path(cx) {
            let shown_path = path.display().to_string();
            let edited = path.to_path_buf();
            let revealed = path.to_path_buf();
            card = card
                .child(
                    div()
                        .font_family(interface::code_font(cx))
                        .text_size(px(theme::text_code(cx)))
                        .text_color(palette.text_faint)
                        .child(shown_path),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(theme::SPACE_WIDE))
                        .child(
                            button("open-in-notepad", Text::OpenInNotepad, open, cx).on_click(
                                move |_, _, _| {
                                    // Named outright: Windows has no program for this kind of file.
                                    let opened = std::process::Command::new("notepad.exe")
                                        .arg(&edited)
                                        .spawn();
                                    if let Err(error) = opened {
                                        tracing::warn!(%error, "the editor could not be started");
                                    }
                                },
                            ),
                        )
                        .child(
                            button("show-in-folder", Text::ShowInFolder, reveal, cx)
                                .on_click(move |_, _, cx| cx.reveal_path(&revealed)),
                        ),
                );
        }

        let problems = interface::problems(cx);
        if !problems.is_empty() {
            card = card.child(
                div()
                    .debug_selector(|| "interface-problems".into())
                    .flex()
                    .flex_col()
                    .gap(px(theme::PANEL_PADDING))
                    .p(px(theme::SPACE_WIDE))
                    .rounded(px(theme::control_radius(cx)))
                    .border(px(theme::LINE_THICKNESS))
                    .border_color(palette.danger)
                    .text_size(px(theme::text_small(cx)))
                    .child(shown(text(cx, Text::FileProblems)))
                    .children(problems.iter().map(|problem| {
                        // What is wrong names keys and places in the file.
                        div()
                            .font_family(interface::code_font(cx))
                            .text_size(px(theme::text_code(cx)))
                            .child(problem.clone())
                    })),
            );
        }
        card
    }

    /// The card of the general page that holds the language.
    fn language_card(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        card(Text::Language, cx)
            .debug_selector(|| "settings-card".into())
            .child(
                // The field goes under its label when the window is too narrow for both.
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(theme::SPACE_WIDE))
                    .child(
                        div()
                            .child(
                                shown(text(cx, Text::InterfaceLanguage))
                                    .text_size(px(theme::text_large(cx)))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(note(Text::SystemFollows, cx)),
                    )
                    .child(self.language.clone()),
            )
    }

    fn tabs_card(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        card(Text::ProjectTabs, cx)
            .debug_selector(|| "settings-tabs-card".into())
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(theme::SPACE_WIDE))
                    .child(
                        div()
                            .child(
                                shown(text(cx, Text::TabsPlace))
                                    .text_size(px(theme::text_large(cx)))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(note(Text::TabsAbout, cx)),
                    )
                    .child(self.tabs.clone()),
            )
    }

    /// The page of the open section: its name, what it is about and what it holds.
    fn page(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement + use<> {
        let palette = theme::palette(cx);
        let side = if window.viewport_size().width < px(theme::NARROW_WINDOW) {
            theme::PAGE_PADDING_NARROW
        } else {
            theme::PAGE_PADDING
        };
        let heading = text(cx, self.open.name());
        let about = text(
            cx,
            match self.open {
                Section::General => Text::GeneralAbout,
                Section::Appearance => Text::AppearanceAbout,
                _ => Text::NotBuilt,
            },
        );

        let column = div()
            .debug_selector(|| "settings-column".into())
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
                    .id("settings-heading")
                    .role(Role::Heading)
                    .aria_label(heading)
                    .text_size(px(theme::text_heading(cx)))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(shown(heading)),
            )
            .child(
                shown(about)
                    .text_size(px(theme::text_large(cx)))
                    .text_color(palette.text_secondary),
            )
            .child(
                div()
                    .flex_none()
                    .h(px(theme::LINE_THICKNESS))
                    .my(px(theme::SPACE_WIDE))
                    .bg(palette.line),
            );

        let content = div()
            .id("settings-content")
            .debug_selector(|| "settings-content".into())
            .flex()
            .flex_col()
            .items_center()
            .text_size(px(theme::text_body(cx)))
            .child(match self.open {
                Section::General => column.child(self.language_card(cx)),
                Section::Appearance => column
                    .child(self.scheme_card(cx))
                    .child(self.themes_card(window, cx))
                    .child(self.tabs_card(cx))
                    .child(self.file_card(cx)),
                _ => column,
            });
        self.page_list
            .area("settings-content-bar", content, theme::LIST_GAP, cx)
    }
}

/// A block of a page under its heading.
fn card(heading: Text, cx: &App) -> Div {
    let palette = theme::palette(cx);

    div()
        .flex()
        .flex_col()
        .gap(px(theme::SPACE_WIDE))
        .p(px(theme::CARD_PADDING))
        .rounded(px(theme::block_radius(cx)))
        .bg(palette.card)
        .border(px(theme::LINE_THICKNESS))
        .border_color(palette.line)
        .child(
            shown(text(cx, heading))
                .text_size(px(theme::text_card_heading(cx)))
                .font_weight(FontWeight::SEMIBOLD),
        )
}

/// A line under a heading or a label that says more about it.
fn note(words: Text, cx: &App) -> Div {
    shown(text(cx, words))
        .text_size(px(theme::text_small(cx)))
        .text_color(theme::palette(cx).text_secondary)
}

/// One of several things to choose among by their looks, marked while it is the chosen one.
fn option_tile(
    id: impl Into<ElementId>,
    focus: &FocusHandle,
    is_chosen: bool,
    cx: &App,
) -> Stateful<Div> {
    let palette = theme::palette(cx);

    let tile = div()
        .id(id)
        .track_focus(focus)
        .role(Role::RadioButton)
        .aria_toggled(if is_chosen {
            Toggled::True
        } else {
            Toggled::False
        })
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap(px(theme::SPACE))
        .p(px(theme::SPACE))
        .rounded(px(theme::control_radius(cx)))
        .border(px(theme::LINE_THICKNESS))
        .border_color(if is_chosen {
            palette.accent
        } else {
            palette.line
        })
        .text_color(if is_chosen {
            palette.text_primary
        } else {
            palette.text_secondary
        });
    if is_chosen {
        tile.bg(palette.selected)
            .focus_visible(move |style| style.bg(palette.selected_focus))
    } else {
        tile.bg(palette.control)
            .hover(move |style| style.bg(palette.hover))
            .focus_visible(move |style| style.bg(palette.hover))
    }
}

/// A button of a card.
fn button(id: &'static str, name: Text, focus: &FocusHandle, cx: &App) -> Stateful<Div> {
    let palette = theme::palette(cx);
    let hover = palette.hover;
    let name = text(cx, name);

    div()
        .id(id)
        .debug_selector(move || id.into())
        .track_focus(focus)
        .role(Role::Button)
        .aria_label(name)
        .flex()
        .flex_none()
        .items_center()
        .h(px(theme::MENU_ENTRY_HEIGHT))
        .px(px(theme::even_padding(
            theme::MENU_ENTRY_HEIGHT,
            theme::text_small(cx),
        )))
        .rounded(px(theme::control_radius(cx)))
        .bg(palette.control)
        .border(px(theme::LINE_THICKNESS))
        .border_color(palette.line)
        .hover(move |style| style.bg(hover))
        .focus_visible(move |style| style.border_color(palette.text_secondary))
        .child(shown(name))
}

/// Rounding of the small picture of a window: it lies inside the edge and the padding of its tile.
fn preview_radius(cx: &App) -> f32 {
    theme::radius_inside(
        theme::control_radius(cx),
        theme::LINE_THICKNESS + theme::SPACE,
        cx,
    )
}

/// The small picture of a window, its side panel in the first colours and its page in the second.
fn preview(left: Palette, right: Palette, cx: &App) -> Div {
    let radius = preview_radius(cx);
    // A half is rounded inside the line of the frame.
    let corner = theme::radius_inside(radius, theme::LINE_THICKNESS, cx);

    div()
        .flex()
        .w_full()
        .h(px(theme::PREVIEW_HEIGHT))
        .rounded(px(radius))
        .border(px(theme::LINE_THICKNESS))
        .border_color(theme::palette(cx).line)
        .child(preview_panel(left, cx).rounded_l(px(corner)))
        .child(preview_page(right, cx).rounded_r(px(corner)))
}

/// A bar of a preview, standing for a line of text.
fn preview_bar(colour: Rgba, width: f32, cx: &App) -> Div {
    div()
        .flex_none()
        .w(relative(width))
        .h(px(theme::PREVIEW_BAR))
        .rounded(px(theme::detail_radius(cx).min(theme::PREVIEW_BAR / 2.0)))
        .bg(colour)
}

/// The left half of the picture of a window: its side panel.
fn preview_panel(palette: Palette, cx: &App) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .gap(px(theme::SPACE))
        .p(px(theme::SPACE))
        .bg(palette.ground)
        .child(preview_bar(palette.text_faint, 0.5, cx))
        .child(preview_bar(palette.selected, 0.9, cx))
        .child(preview_bar(palette.text_faint, 0.7, cx))
        .child(preview_bar(palette.text_faint, 0.6, cx))
}

/// The right half of that picture: a page with its heading and a card.
fn preview_page(palette: Palette, cx: &App) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .gap(px(theme::SPACE))
        .p(px(theme::SPACE))
        .bg(palette.ground)
        .child(preview_bar(palette.text_primary, 0.6, cx))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .gap(px(theme::PANEL_PADDING))
                .p(px(theme::PANEL_PADDING))
                .rounded(px(theme::radius_inside(
                    preview_radius(cx),
                    theme::SPACE,
                    cx,
                )))
                .bg(palette.card)
                .border(px(theme::LINE_THICKNESS))
                .border_color(palette.line)
                .child(preview_bar(palette.text_secondary, 0.8, cx))
                .child(preview_bar(palette.text_faint, 0.5, cx))
                // The colour that tells a theme apart.
                .child(preview_bar(palette.accent, 0.4, cx)),
        )
}

impl Choice for LanguageChoice {
    const NAME: &'static str = "language";
    const ALL: &'static [Self] = &LanguageChoice::ALL;

    fn label(cx: &App) -> &'static str {
        text(cx, Text::InterfaceLanguage)
    }

    fn caption(self, cx: &App) -> &'static str {
        text(cx, self.name())
    }

    fn current(cx: &App) -> Self {
        language::choice(cx)
    }

    fn choose(self, cx: &mut App) {
        choose_language(cx, self);
    }
}

impl Choice for TabsPlace {
    const NAME: &'static str = "tabs";
    const ALL: &'static [Self] = &TabsPlace::ALL;

    fn label(cx: &App) -> &'static str {
        text(cx, Text::TabsPlace)
    }

    fn caption(self, cx: &App) -> &'static str {
        text(
            cx,
            match self {
                Self::Top => Text::TabsTop,
                Self::Bottom => Text::TabsBottom,
                Self::Left => Text::TabsLeft,
                Self::Right => Text::TabsRight,
            },
        )
    }

    fn current(cx: &App) -> Self {
        interface::tabs_place(cx)
    }

    fn choose(self, cx: &mut App) {
        choose_tabs_place(cx, self);
    }
}

/// The shape of an entry of the side panel, the way back included.
fn side_entry(id: impl Into<ElementId>, cx: &App) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(theme::SPACE_WIDE))
        .h(px(theme::SIDE_ENTRY_HEIGHT))
        .px(px(theme::SPACE_WIDE))
        .rounded(px(theme::control_radius(cx)))
}

/// A symbol of the Windows icon fonts in front of a name.
fn glyph(symbol: &'static str, cx: &App) -> Div {
    icon(symbol, theme::SIDE_GLYPH, cx)
}

impl Render for SettingsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .debug_selector(|| "settings-page".into())
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .text_color(theme::palette(cx).text_primary)
            .on_drag_move(cx.listener(Self::drag_edge))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|page, _, _, cx| page.release_edge(cx)),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|page, _, _, cx| page.release_edge(cx)),
            )
            .child({
                let row = div().flex().flex_1().min_h_0();
                let panel = self.side_panel(window, cx);
                let page = self.page(window, cx);
                match interface::current(cx).side_panel.position {
                    Side::Left => row.child(panel).child(page),
                    Side::Right => row.child(page).child(panel),
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        Bounds, KeyUpEvent, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent,
        TestAppContext, VisualTestContext, point, px, size,
    };

    use crate::appearance::{self, ColorScheme, Theme, Variant};
    use crate::commands::{self, Run, SETTINGS_OPEN};
    use crate::interface::{self, TabsPlace};
    use crate::main_menu::tests::press_group;
    use crate::settings_sections::{Section, sections};
    use crate::shell::Shell;

    fn settings(cx: &mut TestAppContext) -> &mut VisualTestContext {
        cx.update(|cx| {
            crate::kit::init(cx);
            commands::start(cx);
        });
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));
        // Tall enough to show every section of the side panel.
        window.simulate_resize(size(px(1280.0), px(1000.0)));
        window.dispatch_action(Run::new(SETTINGS_OPEN.name));
        window
    }

    fn click(window: &mut VisualTestContext, part: &'static str) {
        let bounds = window.debug_bounds(part).unwrap();
        window.simulate_click(bounds.center(), Modifiers::default());
    }

    fn shown(window: &mut VisualTestContext, part: &'static str) -> bool {
        window.debug_bounds(part).is_some()
    }

    /// Opens the list of languages and chooses one of them.
    fn choose(window: &mut VisualTestContext, language: &'static str) {
        click(window, "language-field");
        click(window, language);
    }

    /// A row of the list of languages, shown only while the list is open.
    const OPEN_LIST: &str = "language-English";

    fn press_enter(window: &mut VisualTestContext, keys: &str) {
        window.simulate_keystrokes(keys);
        window.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse("enter").unwrap(),
        });
    }

    #[gpui::test]
    fn the_settings_lie_between_the_strips_at_every_size(cx: &mut TestAppContext) {
        let window = settings(cx);

        for (width, height) in [(640.0, 400.0), (1280.0, 800.0)] {
            window.simulate_resize(size(px(width), px(height)));

            assert_eq!(
                window.debug_bounds("settings-page"),
                Some(Bounds::new(
                    // Between the two lines that set the strips off.
                    point(px(0.0), px(33.0)),
                    size(px(width), px(height - 32.0 - 26.0 - 2.0))
                ))
            );
            assert!(shown(window, "status-bar"));
            assert!(shown(window, "menu-button"));
            assert!(shown(window, "Close"));

            let panel = window.debug_bounds("settings-panel").unwrap();
            let content = window.debug_bounds("settings-content").unwrap();
            let card = window.debug_bounds("settings-card").unwrap();
            assert_eq!(panel.size.width, px(264.0));
            assert_eq!(content.left(), panel.right());
            assert_eq!(content.right(), px(width));
            assert!(card.left() >= content.left() && card.right() <= content.right());
        }
    }

    #[gpui::test]
    fn the_language_list_opens_inside_the_narrowest_window(cx: &mut TestAppContext) {
        let window = settings(cx);
        choose(window, "language-Russian");
        window.simulate_resize(size(px(640.0), px(400.0)));

        let card = window.debug_bounds("settings-card").unwrap();
        let field = window.debug_bounds("language-field").unwrap();
        assert!(field.left() >= card.left() && field.right() <= card.right());

        click(window, "language-field");
        // Every row is in the window and neither strip is covered.
        for part in ["language-System", "language-English", "language-Russian"] {
            let row = window.debug_bounds(part).unwrap();
            assert!(row.left() >= px(0.0) && row.right() <= px(640.0), "{part}");
            assert!(row.top() > px(32.0), "{part}: {row:?}");
            assert!(row.bottom() < px(400.0 - 26.0), "{part}: {row:?}");
            // There is no room under the field, so the list stands over it.
            assert!(row.bottom() < field.top(), "{part}: {row:?}");
        }
    }

    #[gpui::test]
    fn the_language_list_opens_under_its_field_where_there_is_room(cx: &mut TestAppContext) {
        let window = settings(cx);
        window.simulate_resize(size(px(1280.0), px(800.0)));
        let field = window.debug_bounds("language-field").unwrap();

        click(window, "language-field");

        let first = window.debug_bounds("language-System").unwrap();
        assert!(first.top() > field.bottom(), "{first:?} {field:?}");
    }

    #[gpui::test]
    fn an_arrow_opens_the_language_list(cx: &mut TestAppContext) {
        let window = settings(cx);
        let tabs = 1 + sections().count() + 1;

        window.simulate_keystrokes(&format!("{}down", "tab ".repeat(tabs)));

        assert!(shown(window, OPEN_LIST));
        window.simulate_keystrokes("escape");
        assert!(!shown(window, OPEN_LIST));
        assert!(
            shown(window, "settings-page"),
            "Escape only closed the list"
        );
    }

    #[gpui::test]
    fn the_language_list_closes_without_a_choice(cx: &mut TestAppContext) {
        let window = settings(cx);
        assert!(!shown(window, OPEN_LIST));

        // A press on the field again, a press elsewhere and Escape each close it.
        click(window, "language-field");
        click(window, "language-field");
        assert!(!shown(window, OPEN_LIST));

        click(window, "language-field");
        click(window, "settings-back");
        assert!(!shown(window, OPEN_LIST));
        assert!(
            shown(window, "settings-page"),
            "the press only closed the list"
        );

        click(window, "language-field");
        window.simulate_keystrokes("escape");
        assert!(!shown(window, OPEN_LIST));
        assert!(
            shown(window, "settings-page"),
            "Escape only closed the list"
        );

        window.simulate_keystrokes("escape");
        assert!(!shown(window, "settings-page"));
    }

    #[gpui::test]
    fn it_leaves_by_its_button_and_by_escape(cx: &mut TestAppContext) {
        let window = settings(cx);

        click(window, "settings-back");
        assert!(!shown(window, "settings-page"));
        assert!(shown(window, "status-bar"));

        window.dispatch_action(Run::new(SETTINGS_OPEN.name));
        window.simulate_keystrokes("escape");
        assert!(!shown(window, "settings-page"));
    }

    #[gpui::test]
    fn each_section_opens_its_page_and_general_opens_first(cx: &mut TestAppContext) {
        let window = settings(cx);
        window.simulate_resize(size(px(1280.0), px(1200.0)));
        assert!(shown(window, "settings-card"));
        assert!(shown(window, "text:Settings of the whole application."));

        click(window, "settings-section-Appearance");
        assert!(shown(window, "scheme-System"));
        assert!(shown(window, "theme-Gruvbox"));
        assert!(!shown(window, "language-field"));
        assert!(shown(window, "text:How the application looks."));

        click(window, "settings-section-Voice");
        assert!(!shown(window, "settings-card"));
        assert!(shown(window, "text:This section is not built yet."));

        click(window, "settings-section-General");
        assert!(shown(window, "settings-card"));

        click(window, "settings-section-Terminal");
        click(window, "settings-back");
        window.dispatch_action(Run::new(SETTINGS_OPEN.name));
        assert!(shown(window, "settings-card"));
    }

    #[gpui::test]
    fn the_keyboard_opens_a_section(cx: &mut TestAppContext) {
        let window = settings(cx);
        // The stops in order from the page: the way back, then the sections from the top.
        press_enter(window, "tab tab enter");

        assert!(shown(window, "text:This section is not built yet."));
    }

    #[gpui::test]
    fn the_way_back_stays_while_the_sections_scroll(cx: &mut TestAppContext) {
        let window = settings(cx);
        window.simulate_resize(size(px(1280.0), px(400.0)));
        let top_of = |window: &mut VisualTestContext, part: &'static str| {
            window.debug_bounds(part).unwrap().top()
        };
        let head = top_of(window, "settings-panel-head");
        let back = top_of(window, "settings-back");
        let first = top_of(window, "settings-section-General");

        // A press low in the track of the bar takes the list towards its end.
        let track = window.debug_bounds("settings-panel-bar").unwrap();
        let low = point(track.center().x, track.bottom() - px(2.0));
        window.simulate_click(low, Modifiers::default());

        assert!(top_of(window, "settings-section-General") < first);
        assert_eq!(top_of(window, "settings-panel-head"), head);
        assert_eq!(top_of(window, "settings-back"), back);
        let panel = window.debug_bounds("settings-panel").unwrap();
        let last = window
            .debug_bounds("settings-section-Notifications")
            .unwrap();
        assert!(last.bottom() <= panel.bottom(), "the end is reached");

        // And dragging it back up returns to the beginning.
        window.simulate_mouse_down(low, MouseButton::Left, Modifiers::default());
        let above = point(track.center().x, track.top() - px(50.0));
        window.simulate_mouse_move(above, MouseButton::Left, Modifiers::default());
        window.simulate_mouse_up(above, MouseButton::Left, Modifiers::default());
        assert_eq!(top_of(window, "settings-section-General"), first);
    }

    #[gpui::test]
    fn the_list_follows_the_keyboard(cx: &mut TestAppContext) {
        let window = settings(cx);
        window.simulate_resize(size(px(1280.0), px(400.0)));

        // The way back, then every section down to the last.
        window.simulate_keystrokes(&"tab ".repeat(1 + sections().count()));

        let panel = window.debug_bounds("settings-panel").unwrap();
        let last = window
            .debug_bounds("settings-section-Notifications")
            .unwrap();
        assert!(last.top() >= panel.top() && last.bottom() <= panel.bottom());
    }

    #[gpui::test]
    fn the_edge_of_the_side_panel_is_dragged_within_its_limits(cx: &mut TestAppContext) {
        let window = settings(cx);
        let width = |window: &mut VisualTestContext| {
            window.debug_bounds("settings-panel").unwrap().size.width
        };
        let drag = |window: &mut VisualTestContext, to: f32| {
            let from = window.debug_bounds("settings-panel-edge").unwrap().center();
            window.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
            for x in [from.x + px(10.0), px(to)] {
                window.simulate_mouse_move(
                    point(x, from.y),
                    MouseButton::Left,
                    Modifiers::default(),
                );
            }
            window.simulate_mouse_up(
                point(px(to), from.y),
                MouseButton::Left,
                Modifiers::default(),
            );
        };

        drag(window, 340.0);
        assert_eq!(width(window), px(340.0));
        drag(window, 900.0);
        assert_eq!(width(window), px(420.0));
        drag(window, 20.0);
        assert_eq!(width(window), px(220.0));

        let edge = window.debug_bounds("settings-panel-edge").unwrap().center();
        for click_count in [1, 2] {
            window.simulate_event(MouseDownEvent {
                position: edge,
                button: MouseButton::Left,
                click_count,
                ..Default::default()
            });
            window.simulate_event(MouseUpEvent {
                position: edge,
                button: MouseButton::Left,
                click_count,
                ..Default::default()
            });
        }
        assert_eq!(width(window), px(264.0));
    }

    #[gpui::test]
    fn the_interface_file_shapes_the_page(cx: &mut TestAppContext) {
        let folder = std::env::temp_dir().join(format!("cronus-page-shape-{}", std::process::id()));
        let file = folder.join("interface.ron");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(
            &file,
            "(corner_radius: 99, side_panel: (position: Right, width: 300))",
        )
        .unwrap();
        cx.update(|cx| interface::start(cx, Some(file)));

        let window = appearance_page(cx);

        let panel = window.debug_bounds("settings-panel").unwrap();
        let content = window.debug_bounds("settings-content").unwrap();
        assert_eq!(panel.size.width, px(300.0));
        assert_eq!(panel.left(), content.right());
        assert_eq!(panel.right(), px(1280.0));
        assert!(shown(window, "file-card"));
        assert!(shown(window, "interface-problems"));
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[gpui::test]
    fn choosing_a_language_changes_the_texts_at_once(cx: &mut TestAppContext) {
        let window = settings(cx);
        assert!(shown(window, "text:Back to app"));

        choose(window, "language-Russian");
        for text in [
            "text:Назад в приложение",
            "text:Основные",
            "text:Язык интерфейса",
            "text:Русский",
        ] {
            assert!(shown(window, text), "{text}");
        }
        assert!(!shown(window, "text:Back to app"));

        click(window, "settings-back");
        click(window, "menu-button");
        press_group(window, 0);
        for text in ["text:Настройки", "text:Выход"] {
            assert!(shown(window, text), "{text}");
        }
        window.simulate_keystrokes("escape");

        window.dispatch_action(Run::new(SETTINGS_OPEN.name));
        choose(window, "language-English");
        assert!(shown(window, "text:Back to app"));
        assert!(!shown(window, "text:Назад в приложение"));
    }

    fn appearance_page(cx: &mut TestAppContext) -> &mut VisualTestContext {
        let window = settings(cx);
        click(window, "settings-section-Appearance");
        window
    }

    #[gpui::test]
    fn choosing_a_colour_scheme_changes_the_variant_at_once(cx: &mut TestAppContext) {
        let window = appearance_page(cx);

        for (part, variant) in [
            ("scheme-Dark", Variant::Dark),
            ("scheme-Light", Variant::Light),
        ] {
            click(window, part);
            window.update(|_, cx| assert_eq!(appearance::variant(cx), variant, "{part}"));
        }
        click(window, "scheme-System");
        window.update(|_, cx| assert_eq!(appearance::color_scheme(cx), ColorScheme::System));
    }

    #[gpui::test]
    fn choosing_a_place_moves_the_tabs_at_once(cx: &mut TestAppContext) {
        let window = appearance_page(cx);

        for place in [TabsPlace::Left, TabsPlace::Bottom] {
            click(window, "tabs-field");
            click(
                window,
                if place == TabsPlace::Left {
                    "tabs-Left"
                } else {
                    "tabs-Bottom"
                },
            );
            window.update(|_, cx| assert_eq!(interface::tabs_place(cx), place));
        }
    }

    #[gpui::test]
    fn choosing_a_theme_changes_the_colours_at_once(cx: &mut TestAppContext) {
        let window = appearance_page(cx);

        for (part, theme) in [
            ("theme-Nord", Theme::Nord),
            ("theme-Catppuccin", Theme::Catppuccin),
            ("theme-Gruvbox", Theme::Gruvbox),
            ("theme-Cronus", Theme::Cronus),
        ] {
            click(window, part);
            window.update(|_, cx| assert_eq!(appearance::theme(cx), theme, "{part}"));
        }
    }

    #[gpui::test]
    fn the_appearance_page_fits_the_narrowest_window(cx: &mut TestAppContext) {
        let window = appearance_page(cx);
        window.simulate_resize(size(px(640.0), px(400.0)));

        for (card, parts) in [
            (
                "settings-card",
                &["scheme-System", "scheme-Dark", "scheme-Light"][..],
            ),
            (
                "themes-card",
                &[
                    "theme-Cronus",
                    "theme-Nord",
                    "theme-Catppuccin",
                    "theme-Gruvbox",
                ][..],
            ),
        ] {
            let card = window.debug_bounds(card).unwrap();
            for &part in parts {
                let choice = window.debug_bounds(part).unwrap();
                assert!(choice.left() >= card.left(), "{part}");
                assert!(choice.right() <= card.right(), "{part}");
            }
        }
    }

    #[gpui::test]
    fn the_keyboard_chooses_a_scheme_and_a_theme(cx: &mut TestAppContext) {
        let window = appearance_page(cx);
        // The click left the focus on the section; the page's controls follow the sections.
        let after = sections()
            .skip_while(|&section| section != Section::Appearance)
            .count();
        // The rest of the sections, then System and Dark.
        press_enter(window, &format!("{}enter", "tab ".repeat(after + 1)));
        window.update(|_, cx| assert_eq!(appearance::color_scheme(cx), ColorScheme::Dark));

        // Light, then Cronus and Nord.
        press_enter(window, "tab tab tab enter");
        window.update(|_, cx| assert_eq!(appearance::theme(cx), Theme::Nord));
    }

    #[gpui::test]
    fn the_keyboard_chooses_a_language(cx: &mut TestAppContext) {
        let window = settings(cx);
        // The stops from the page: the way back, every section, the field of the language.
        let tabs = 1 + sections().count() + 1;
        press_enter(window, &format!("{}enter", "tab ".repeat(tabs)));
        assert!(shown(window, OPEN_LIST));

        // From System the second step down is Russian.
        press_enter(window, "down down enter");

        assert!(!shown(window, OPEN_LIST));
        assert!(shown(window, "text:Назад в приложение"));
    }
}
