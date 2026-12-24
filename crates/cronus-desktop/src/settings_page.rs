//! The settings of the whole application: they fill the content area, with the sections in a panel
//! at the side and the page of the open section beside it.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, AppContext as _, Context, Div, ElementId, Entity, FocusHandle, FontWeight,
    InteractiveElement as _, IntoElement, ParentElement as _, Render, Rgba, Role, Stateful,
    StatefulInteractiveElement as _, Styled as _, Toggled, Window, actions, div, point, px,
    relative,
};

use crate::appearance::{self, ColorScheme, Theme, Variant};
use crate::ask_folder::ask;
use crate::buttons::button;
use crate::commands::SETTINGS_SEARCH;
use crate::icons::icon;
use crate::interface::{self, Side, TabsPlace};
use crate::kit::{Choice, Select, reset_sign, switch};
use crate::language::{self, LanguageChoice, Text, fitting, shown, text, title};
use crate::part::Part as _;
use crate::projects_folder;
use crate::scroll::Scrolling;
use crate::setting_reset;
use crate::settings::{
    choose_color_scheme, choose_language, choose_looking, choose_panel_side,
    choose_projects_folder, choose_tabs_place, choose_theme,
};
use crate::settings_index::{Card, Target};
use crate::settings_sections::{GROUPS, Section, sections};
use crate::sheet::{self, StyledBy as _};
use crate::side_panel::{self, SidePanel, glyph};
use crate::theme::{self, Palette};
use crate::updates;
use crate::version_panel::GoBack;

actions!(
    cronus,
    [
        /// The way out of the settings. No command: nothing but the page itself asks for it.
        CloseSettings
    ]
);

/// How many blocks of a page stand before its cards: the heading, what it is about and a line.
const BEFORE_CARDS: usize = 3;

/// What tests find the button of the search by, and what holds the keys on it to the button.
const SEARCH: &str = "settings-search";

pub(crate) struct SettingsPage {
    pub(crate) focus: FocusHandle,
    back: FocusHandle,
    search: FocusHandle,
    /// The stops of the side panel, one for each section.
    entries: Vec<(Section, FocusHandle)>,
    language: Entity<Select<LanguageChoice>>,
    /// The button that chooses the folder of the projects.
    folder: FocusHandle,
    /// Right before the switch of the updates, which has a stop of its own.
    updates: FocusHandle,
    /// The button that brings the version from before back.
    go_back: FocusHandle,
    tabs: Entity<Select<TabsPlace>>,
    panel: Entity<Select<Side>>,
    schemes: [FocusHandle; ColorScheme::ALL.len()],
    themes: [FocusHandle; Theme::ALL.len()],
    /// The signs that give a changed setting back its first value, in the order of the cards.
    resets: [FocusHandle; Card::ALL.len()],
    side: SidePanel,
    open: Section,
    /// The scrolling of the sections and of the page beside them.
    section_list: Scrolling,
    page_list: Scrolling,
    /// The section the list was last scrolled to for the keyboard.
    followed: Cell<Option<Section>>,
    /// The card the page is to scroll to once it is laid out.
    scroll_to: Rc<Cell<Option<Card>>>,
}

impl SettingsPage {
    pub(crate) fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle(),
            back: cx.focus_handle().tab_index(1).tab_stop(true),
            search: cx.focus_handle().tab_index(1).tab_stop(true),
            entries: sections()
                .map(|section| (section, cx.focus_handle().tab_index(2).tab_stop(true)))
                .collect(),
            language: cx.new(|cx| Select::new(3, cx)),
            folder: cx.focus_handle().tab_index(3).tab_stop(true),
            updates: cx.focus_handle().tab_index(3).tab_stop(false),
            go_back: cx.focus_handle().tab_index(3).tab_stop(true),
            tabs: cx.new(|cx| Select::new(3, cx)),
            panel: cx.new(|cx| Select::new(3, cx)),
            schemes: ColorScheme::ALL.map(|_| cx.focus_handle().tab_index(3).tab_stop(true)),
            themes: Theme::ALL.map(|_| cx.focus_handle().tab_index(3).tab_stop(true)),
            resets: Card::ALL.map(|_| cx.focus_handle().tab_index(3).tab_stop(true)),
            side: SidePanel::new("settings-panel"),
            open: Section::default(),
            section_list: Scrolling::default(),
            page_list: Scrolling::default(),
            followed: Cell::new(None),
            scroll_to: Rc::new(Cell::new(None)),
        }
    }

    /// Opens the page of the target and, for a card, scrolls to it.
    pub(crate) fn go_to(&mut self, target: Target, cx: &mut Context<Self>) {
        self.show(target.section(), cx);
        self.scroll_to.set(match target {
            Target::Card(card) => Some(card),
            Target::Section(_) => None,
        });
    }

    /// Leaves the list that is open on the page, if there is one.
    pub(crate) fn close_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.language
            .update(cx, |language, cx| language.close(window, cx));
        self.tabs.update(cx, |tabs, cx| tabs.close(window, cx));
        self.panel.update(cx, |panel, cx| panel.close(window, cx));
    }

    fn show(&mut self, section: Section, cx: &mut Context<Self>) {
        if self.open != section {
            self.page_list.to_top();
        }
        self.open = section;
        cx.notify();
    }

    /// The button that leaves the settings, above the sections.
    fn back(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let palette = theme::palette(cx);
        let hover = palette.hover;
        let name = text(cx, Text::BackToApp);

        side_panel::entry("settings-back", cx)
            .part(|| "settings-back".into())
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
                    .w(px(side_panel::glyph_size(cx)))
                    .child(icon("\u{e72b}", theme::STRIP_GLYPH, cx)),
            )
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

        let entry = side_panel::entry(("section", section as usize), cx)
            .part(move || format!("settings-section-{section:?}"))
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
    fn sections(&self, window: &Window, cx: &Context<Self>) -> Div {
        let palette = theme::palette(cx);
        let parts = sheet::panel(cx);
        let mut entries = self.entries.iter();

        let mut list = div()
            .id("settings-sections")
            .role(Role::TabList)
            .flex()
            .flex_col()
            .styled_by(&parts.list);
        // The rows of the list so far, headings and sections, and whether one has the keyboard.
        let mut rows = 0;
        let mut focused = None;

        for (heading, sections) in GROUPS {
            if let Some(heading) = heading {
                rows += 1;
                list = list.child(
                    shown(text(cx, heading))
                        .flex_none()
                        .styled_by(&parts.group)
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
            .part(|| "settings-panel-head".into())
            .flex()
            .flex_col()
            .flex_none()
            .styled_by(&parts.head)
            .child(self.back(cx))
            .child(side_panel::search_button(
                SEARCH,
                Text::SearchSettings,
                Text::SearchSettings,
                SETTINGS_SEARCH.name,
                &self.search,
                window,
                cx,
            ));
        div()
            .child(head)
            // Clear of the edge that is dragged.
            .child(self.section_list.area(
                "settings-panel-bar",
                list,
                side_panel::grip_width(cx),
                cx,
            ))
    }

    /// The sign beside the name of the setting of a card, while it is not what it was at first.
    fn reset(&self, card: Card, cx: &Context<Self>) -> Option<Stateful<Div>> {
        let first = setting_reset::first_value(card, cx)?;
        let name = format!("{} {first}", text(cx, Text::ResetTo));
        let (_, focus) = Card::ALL
            .iter()
            .zip(&self.resets)
            .find(|(one, _)| **one == card)?;
        let id = match card {
            Card::Language => "reset-language",
            Card::ProjectsFolder => "reset-folder",
            Card::Updates => "reset-updates",
            Card::ColorScheme => "reset-scheme",
            Card::Themes => "reset-theme",
            Card::TabsPlace => "reset-tabs",
            Card::PanelSide => "reset-panel",
        };

        Some(reset_sign(id, name.into(), focus, cx).on_click(cx.listener(
            move |page, _, window, cx| {
                setting_reset::reset(card, cx);
                page.focus_setting(card, window, cx);
                cx.notify();
            },
        )))
    }

    /// Gives the keyboard to what the setting of a card is chosen with: the sign that had it goes
    /// away when it is pressed. Of the pictures the first stands for the first value.
    fn focus_setting(&self, card: Card, window: &mut Window, cx: &mut App) {
        if card == Card::Updates {
            self.updates.focus(window, cx);
            window.focus_next(cx);
            return;
        }
        match card {
            Card::Language => self.language.read(cx).field().clone(),
            Card::ProjectsFolder => self.folder.clone(),
            Card::Updates => self.updates.clone(),
            Card::ColorScheme => self.schemes[0].clone(),
            Card::Themes => self.themes[0].clone(),
            Card::TabsPlace => self.tabs.read(cx).field().clone(),
            Card::PanelSide => self.panel.read(cx).field().clone(),
        }
        .focus(window, cx);
    }

    /// One colour scheme to choose: a small picture of the window in it, and its name.
    fn scheme_choice(
        choice: ColorScheme,
        focus: &FocusHandle,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let theme = appearance::theme(cx);
        let name = title(cx, choice.title());
        let is_chosen = choice == appearance::color_scheme(cx);
        // The system scheme is shown half in each variant.
        let (left, right) = match choice {
            ColorScheme::System => (Variant::Dark, Variant::Light),
            ColorScheme::Dark => (Variant::Dark, Variant::Dark),
            ColorScheme::Light => (Variant::Light, Variant::Light),
        };

        option_tile(("scheme", choice as usize), focus, is_chosen, cx)
            .part(move || format!("scheme-{choice:?}"))
            .aria_label(name)
            .on_click(move |_, _, cx| choose_color_scheme(cx, choice))
            .child(preview(theme::of(theme, left), theme::of(theme, right), cx))
            .child(shown(name))
    }

    /// The card of the appearance page that holds the colour scheme.
    fn scheme_card(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        card_with(Text::ColorScheme, self.reset(Card::ColorScheme, cx), cx)
            .part(|| "settings-card".into())
            .child(note(Text::SchemeFollows, cx))
            .child(
                div()
                    .id("color-schemes")
                    .role(Role::RadioGroup)
                    .aria_label(text(cx, Text::ColorScheme))
                    .flex()
                    .styled_by(&sheet::card(cx).choices)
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
            .part(move || format!("theme-{choice:?}"))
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

        card_with(Text::Themes, self.reset(Card::Themes, cx), cx)
            .part(|| "themes-card".into())
            .child(note(Text::ThemesAbout, cx))
            .child(
                div()
                    .id("themes")
                    .role(Role::RadioGroup)
                    .aria_label(text(cx, Text::Themes))
                    .grid()
                    .grid_cols(columns)
                    .styled_by(&sheet::card(cx).choices)
                    .children(
                        Theme::ALL
                            .into_iter()
                            .zip(&self.themes)
                            .map(|(choice, focus)| Self::theme_choice(choice, focus, cx)),
                    ),
            )
    }

    /// The card of the general page that holds the language.
    fn language_card(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        card(Text::Language, cx)
            .part(|| "settings-card".into())
            .child(
                // The field goes under its label when the window is too narrow for both.
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .styled_by(&sheet::card(cx).row)
                    .child(
                        div()
                            .child(named(
                                shown(text(cx, Text::InterfaceLanguage))
                                    .text_size(px(theme::text_large(cx)))
                                    .font_weight(FontWeight::MEDIUM),
                                self.reset(Card::Language, cx),
                                cx,
                            ))
                            .child(note(Text::SystemFollows, cx)),
                    )
                    .child(self.language.clone()),
            )
    }

    /// The card of the folder the projects are kept in: where it is, and the button that chooses
    /// another.
    fn folder_card(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        card_with(
            Text::ProjectsFolder,
            self.reset(Card::ProjectsFolder, cx),
            cx,
        )
        .part(|| "settings-folder-card".into())
        .child(note(Text::ProjectsFolderNote, cx))
        .child(
            div()
                .flex()
                .items_center()
                .styled_by(&sheet::card(cx).row)
                .child(
                    fitting(projects_folder::current(cx).display().to_string())
                        .part(|| "settings-folder".into())
                        .flex_1(),
                )
                .child(
                    button(
                        "settings-folder-choose",
                        text(cx, Text::ChooseFolder),
                        &self.folder,
                        cx,
                    )
                    .on_click(cx.listener(|_, _, window, cx| {
                        Self::choose_folder(window, cx);
                    })),
                ),
        )
    }

    fn choose_folder(window: &mut Window, cx: &mut Context<Self>) {
        let start = projects_folder::start(cx);
        let asked = ask(Text::ChooseFolderPrompt, start, false, window, cx);
        cx.spawn(async move |page, cx| {
            let Some(folder) = asked.await.pop() else {
                return;
            };
            // The choice stands even if the page was left in the meantime.
            cx.update(|cx| choose_projects_folder(cx, folder));
            _ = page.update(cx, |_, cx| cx.notify());
        })
        .detach();
    }

    /// The card of the updates: whether Cronus may look for new versions by itself.
    fn updates_card(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        card(Text::Updates, cx)
            .part(|| "settings-updates-card".into())
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .styled_by(&sheet::card(cx).row)
                    .child(
                        // The words give way, the switch keeps its place beside them.
                        div()
                            .min_w_0()
                            .child(named(
                                shown(text(cx, Text::LookForVersions))
                                    .text_size(px(theme::text_large(cx)))
                                    .font_weight(FontWeight::MEDIUM),
                                self.reset(Card::Updates, cx),
                                cx,
                            ))
                            .child(note(Text::LookForVersionsNote, cx)),
                    )
                    .child(
                        div()
                            .part(|| "settings-updates-switch".into())
                            .track_focus(&self.updates)
                            .flex_none()
                            .child(switch(
                                "look-for-versions",
                                text(cx, Text::LookForVersions),
                                updates::allowed(cx),
                                3,
                                cx,
                                |allowed, window, cx| {
                                    choose_looking(cx, allowed);
                                    window.refresh();
                                },
                            )),
                    ),
            )
            .children(self.previous_version(cx))
    }

    /// The version from before the last update and the button that brings it back, when there is one.
    fn previous_version(&self, cx: &Context<Self>) -> Option<impl IntoElement + use<>> {
        let before = updates::before(cx)?.to_string();
        Some(
            div()
                .part(|| "settings-previous-version".into())
                .flex()
                .items_center()
                .justify_between()
                .styled_by(&sheet::card(cx).row)
                .child(
                    div()
                        .min_w_0()
                        .child(
                            shown(text(cx, Text::PreviousVersion))
                                .text_size(px(theme::text_large(cx)))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(
                            div()
                                .text_size(px(theme::text_small(cx)))
                                .text_color(theme::palette(cx).text_secondary)
                                .child(before),
                        ),
                )
                .child(
                    button("go-back", text(cx, Text::GoBack), &self.go_back, cx)
                        .on_click(|_, window, cx| window.dispatch_action(Box::new(GoBack), cx)),
                ),
        )
    }

    fn tabs_card(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        card(Text::ProjectTabs, cx)
            .part(|| "settings-tabs-card".into())
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .styled_by(&sheet::card(cx).row)
                    .child(
                        div()
                            .child(named(
                                shown(text(cx, Text::TabsPlace))
                                    .text_size(px(theme::text_large(cx)))
                                    .font_weight(FontWeight::MEDIUM),
                                self.reset(Card::TabsPlace, cx),
                                cx,
                            ))
                            .child(note(Text::TabsAbout, cx)),
                    )
                    .child(self.tabs.clone()),
            )
    }

    fn panel_card(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        card(Text::ProjectPanel, cx)
            .part(|| "settings-panel-card".into())
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .styled_by(&sheet::card(cx).row)
                    .child(
                        div()
                            .child(named(
                                shown(text(cx, Text::PanelSide))
                                    .text_size(px(theme::text_large(cx)))
                                    .font_weight(FontWeight::MEDIUM),
                                self.reset(Card::PanelSide, cx),
                                cx,
                            ))
                            .child(note(Text::PanelAbout, cx)),
                    )
                    .child(self.panel.clone()),
            )
    }

    /// The page of the open section: its name, what it is about and what it holds.
    fn page(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement + use<> {
        let palette = theme::palette(cx);
        let page = sheet::page(window.viewport_size().width, cx);
        let gap = page.column.gap.unwrap_or_default();
        let heading = text(cx, self.open.name());
        let about = text(
            cx,
            match self.open {
                Section::General => Text::GeneralAbout,
                Section::Appearance => Text::AppearanceAbout,
                _ => Text::NotBuilt,
            },
        );

        let scrolled = (Rc::clone(&self.scroll_to), self.page_list.handle.clone());
        let column = div()
            .debug_selector(|| "settings-column".into())
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .max_w(px(interface::current(cx).page.max_width))
            .styled_by(&page.column)
            .on_children_prepainted(move |blocks, window, cx| {
                let (wanted, list) = &scrolled;
                let Some(card) = wanted.get() else {
                    return;
                };
                let Some(block) = blocks.get(BEFORE_CARDS + card.position()) else {
                    return;
                };
                wanted.set(None);
                // Where the block is in the list, however far the list is scrolled now.
                let at = block.top() - list.bounds().top() - list.offset().y;
                let to = (at - px(gap)).clamp(px(0.0), list.max_offset().y);
                list.set_offset(point(px(0.0), -to));
                // The page is drawn again where it was taken to.
                let view = window.current_view();
                cx.defer(move |cx| cx.notify(view));
            })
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
            .child(div().flex_none().styled_by(&page.rule).bg(palette.line));

        let content = div()
            .id("settings-content")
            .debug_selector(|| "settings-content".into())
            .flex()
            .flex_col()
            .items_center()
            .text_size(px(theme::text_body(cx)))
            .child(match self.open {
                Section::General => column
                    .child(self.language_card(cx))
                    .child(self.folder_card(cx))
                    .child(self.updates_card(cx)),
                Section::Appearance => column
                    .child(self.scheme_card(cx))
                    .child(self.themes_card(window, cx))
                    .child(self.tabs_card(cx))
                    .child(self.panel_card(cx)),
                _ => column,
            });
        self.page_list
            .area("settings-content-bar", content, theme::LIST_GAP, cx)
    }
}

/// A block of a page under its heading.
pub(crate) fn card(heading: Text, cx: &App) -> Div {
    card_with(heading, None, cx)
}

/// The name of a setting and, when it was changed, the sign that takes the change back.
fn named(name: Div, reset: Option<Stateful<Div>>, cx: &App) -> Div {
    div()
        .flex()
        .items_center()
        .styled_by(&sheet::card(cx).name)
        // A name longer than its card goes on in the next line.
        .child(name.min_w_0())
        .children(reset)
}

/// A card whose heading is the name of its one setting.
fn card_with(heading: Text, reset: Option<Stateful<Div>>, cx: &App) -> Div {
    let palette = theme::palette(cx);

    div()
        .flex()
        .flex_col()
        .styled_by(&sheet::card(cx).frame)
        .rounded(px(theme::block_radius(cx)))
        .bg(palette.card)
        .border(px(theme::LINE_THICKNESS))
        .border_color(palette.line)
        .child(named(
            shown(text(cx, heading))
                .text_size(px(theme::text_card_heading(cx)))
                .font_weight(FontWeight::SEMIBOLD),
            reset,
            cx,
        ))
}

/// A line under a heading or a label that says more about it.
pub(crate) fn note(words: Text, cx: &App) -> Div {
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
        .styled_by(&sheet::card(cx).choice)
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

/// Rounding of the small picture of a window: it lies inside the edge and the padding of its tile.
fn preview_radius(cx: &App) -> f32 {
    let padding = sheet::card(cx).choice.padding.left.unwrap_or_default();
    theme::radius_inside(
        theme::control_radius(cx),
        theme::LINE_THICKNESS + padding,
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
        .styled_by(&sheet::card(cx).preview)
        .rounded(px(radius))
        .border(px(theme::LINE_THICKNESS))
        .border_color(theme::palette(cx).line)
        .child(preview_panel(left, cx).rounded_l(px(corner)))
        .child(preview_page(right, cx).rounded_r(px(corner)))
}

/// A bar of a preview, standing for a line of text.
fn preview_bar(colour: Rgba, width: f32, cx: &App) -> Div {
    let part = sheet::card(cx).preview_bar;
    let half = part.height.unwrap_or_default() / 2.0;
    div()
        .flex_none()
        .styled_by(&part)
        .w(relative(width))
        .rounded(px(theme::detail_radius(cx).min(half)))
        .bg(colour)
}

/// The left half of the picture of a window: its side panel.
fn preview_panel(palette: Palette, cx: &App) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .styled_by(&sheet::card(cx).preview_half)
        .bg(palette.ground)
        .child(preview_bar(palette.text_faint, 0.5, cx))
        .child(preview_bar(palette.selected, 0.9, cx))
        .child(preview_bar(palette.text_faint, 0.7, cx))
        .child(preview_bar(palette.text_faint, 0.6, cx))
}

/// The right half of that picture: a page with its heading and a card.
fn preview_page(palette: Palette, cx: &App) -> Div {
    let parts = sheet::card(cx);
    // The card lies inside the padding of its half.
    let inset = parts.preview_half.padding.left.unwrap_or_default();

    div()
        .flex()
        .flex_col()
        .flex_1()
        .styled_by(&sheet::card(cx).preview_half)
        .bg(palette.ground)
        .child(preview_bar(palette.text_primary, 0.6, cx))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .styled_by(&parts.preview_card)
                .rounded(px(theme::radius_inside(preview_radius(cx), inset, cx)))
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
        title(cx, self.title())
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

impl Choice for Side {
    const NAME: &'static str = "panel";
    const ALL: &'static [Self] = &Side::ALL;

    fn label(cx: &App) -> &'static str {
        text(cx, Text::PanelSide)
    }

    fn caption(self, cx: &App) -> &'static str {
        text(
            cx,
            match self {
                Self::Left => Text::PanelLeft,
                Self::Right => Text::PanelRight,
            },
        )
    }

    fn current(cx: &App) -> Self {
        interface::panel_side(cx)
    }

    fn choose(self, cx: &mut App) {
        choose_panel_side(cx, self);
    }
}

impl Render for SettingsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .part(|| "settings-page".into())
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .text_color(theme::palette(cx).text_primary)
            .child(self.side.beside(
                window.viewport_size().width.into(),
                self.sections(window, cx),
                self.page(window, cx),
                cx,
            ))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use cronus_delivery::installation::Origin;
    use gpui::{
        Bounds, KeyUpEvent, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent,
        TestAppContext, VisualTestContext, point, px, size,
    };
    use semver::Version;

    use crate::appearance::{self, ColorScheme, Theme, Variant};
    use crate::commands::{self, Run, SETTINGS_OPEN};
    use crate::interface::{self, Side, TabsPlace};
    use crate::main_menu::tests::press_group;
    use crate::settings_sections::{Section, sections};
    use crate::sheet;
    use crate::shell::Shell;
    use crate::style;
    use crate::theme;
    use crate::updates::tests::Answer;
    use crate::updates::{self, Settled, Trouble};

    fn settings(cx: &mut TestAppContext) -> &mut VisualTestContext {
        cx.update(|cx| {
            crate::kit::init(cx);
            commands::start(cx);
            crate::shortcuts::bind(cx);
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
            assert_eq!(panel.size.width, px(style::PANEL_WIDTH));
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
    fn the_switch_of_the_updates_is_turned_by_pointer_and_by_keys(cx: &mut TestAppContext) {
        let window = settings(cx);
        let allowed =
            |window: &mut VisualTestContext| window.update(|_, cx| crate::updates::allowed(cx));
        assert!(!allowed(window));

        // The way back, the search, every section, the language, the folder and then the switch.
        let tabs = 2 + sections().count() + 3;
        press_enter(window, &format!("{}enter", "tab ".repeat(tabs)));
        assert!(allowed(window));

        // The sign gives it back, and the keyboard goes on from the switch.
        click(window, "reset-updates");
        assert!(!allowed(window));
        press_enter(window, "enter");
        assert!(allowed(window));

        click(window, "settings-updates-switch");
        assert!(!allowed(window));
        click(window, "settings-updates-switch");
        assert!(allowed(window));

        // The keyboard goes on from where the pointer was, and back to it.
        press_enter(window, "tab shift-tab enter");
        assert!(!allowed(window));
    }

    #[gpui::test]
    fn the_switch_of_the_updates_stays_in_its_card_in_the_narrowest_window(
        cx: &mut TestAppContext,
    ) {
        let window = settings(cx);
        for language in ["language-Russian", "language-English"] {
            window.simulate_resize(size(px(1280.0), px(1000.0)));
            choose(window, language);
            window.simulate_resize(size(px(640.0), px(400.0)));
            let card = window.debug_bounds("settings-updates-card").unwrap();
            let switch = window.debug_bounds("settings-updates-switch").unwrap();
            assert!(switch.left() > card.left() && switch.right() < card.right());
            assert!(switch.top() > card.top() && switch.bottom() < card.bottom());
            assert!(switch.size.width >= px(20.0), "{switch:?}");
        }
    }

    /// The settings of a copy there is a way back from, and what it asks to go back.
    fn with_a_way_back(cx: &mut TestAppContext) -> (Arc<Answer>, &mut VisualTestContext) {
        let answer = Arc::new(Answer::none());
        let source = Arc::clone(&answer);
        cx.update(|cx| {
            updates::start(cx, source);
            let settled = Settled {
                failed: None,
                before: Some(Version::new(0, 1, 0)),
            };
            updates::learn(cx, Origin::Installer, settled);
        });
        (answer, settings(cx))
    }

    #[gpui::test]
    fn without_a_version_from_before_there_is_no_way_back(cx: &mut TestAppContext) {
        let window = settings(cx);
        assert!(shown(window, "settings-updates-card"));
        assert!(!shown(window, "settings-previous-version") && !shown(window, "go-back"));
    }

    #[gpui::test]
    fn the_version_from_before_comes_back_by_pointer_and_by_keys(cx: &mut TestAppContext) {
        for by_keys in [false, true] {
            let (answer, window) = with_a_way_back(cx);
            assert!(answer.handed.lock().unwrap().is_empty());
            if by_keys {
                // Next to the switch.
                let tabs = 2 + sections().count() + 4;
                press_enter(window, &format!("{}enter", "tab ".repeat(tabs)));
            } else {
                click(window, "go-back");
            }

            // What goes on is told where the version stands.
            assert!(shown(window, "status:The installer is starting..."));
            assert_eq!(*answer.handed.lock().unwrap(), [Version::new(0, 1, 0)]);
            assert!(answer.fetched.lock().unwrap().is_empty());
        }
    }

    #[gpui::test]
    fn a_way_back_that_did_not_begin_changes_nothing(cx: &mut TestAppContext) {
        let (answer, window) = with_a_way_back(cx);
        *answer.handing.lock().unwrap() = Some(Trouble::NotInstalled("declined".into()));
        click(window, "go-back");
        assert!(shown(
            window,
            "status:The installer did not start. Nothing was changed"
        ));

        window.simulate_keystrokes("escape");
        click(window, "go-back");
        assert_eq!(answer.handed.lock().unwrap().len(), 2);
    }

    #[gpui::test]
    fn the_way_back_stays_in_its_card_in_the_narrowest_window(cx: &mut TestAppContext) {
        let (_, window) = with_a_way_back(cx);
        for language in ["language-Russian", "language-English"] {
            window.simulate_resize(size(px(1280.0), px(1000.0)));
            choose(window, language);
            window.simulate_resize(size(px(640.0), px(400.0)));
            let card = window.debug_bounds("settings-updates-card").unwrap();
            let switch = window.debug_bounds("settings-updates-switch").unwrap();
            let button = window.debug_bounds("go-back").unwrap();
            assert!(button.left() > card.left() && button.bottom() < card.bottom());
            assert!(button.top() > switch.bottom() && button.right() == switch.right());
        }
    }

    #[gpui::test]
    fn an_arrow_opens_the_language_list(cx: &mut TestAppContext) {
        let window = settings(cx);
        // The way back, the search, every section and then the field of the language.
        let tabs = 2 + sections().count() + 1;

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
        // The stops in order from the page: the way back, the search, then the sections from the
        // top.
        press_enter(window, "tab tab tab enter");

        assert!(shown(window, "text:This section is not built yet."));
    }

    #[gpui::test]
    fn the_keyboard_reaches_the_search_and_opens_it(cx: &mut TestAppContext) {
        let window = settings(cx);

        press_enter(window, "tab tab enter");

        assert!(shown(window, "settings-palette"));
        window.simulate_keystrokes("escape");
        assert!(!shown(window, "settings-palette"));
        assert!(shown(window, "settings-page"));
    }

    /// Puts the pointer at `at` and lets the window draw what it shows there.
    fn point_at(window: &mut VisualTestContext, at: gpui::Point<gpui::Pixels>) {
        window.simulate_mouse_move(at, None, Modifiers::default());
        window.update(|window, _| window.refresh());
        window.run_until_parked();
    }

    #[gpui::test]
    fn the_keys_of_the_search_show_on_caps_only_under_the_pointer(cx: &mut TestAppContext) {
        let window = settings(cx);
        let button = window.debug_bounds("settings-search").unwrap();
        let away = point(px(900.0), px(500.0));

        point_at(window, away);
        assert!(!shown(window, "kbd:Ctrl") && !shown(window, "kbd:F"));
        let place = window.debug_bounds("keycaps").unwrap();

        point_at(window, button.center());
        let (ctrl, key) = (
            window.debug_bounds("kbd:Ctrl").unwrap(),
            window.debug_bounds("kbd:F").unwrap(),
        );
        // One cap for each key, side by side, at the end of the button and inside it.
        assert!(ctrl.right() < key.left());
        assert_eq!(key.left() - ctrl.right(), px(theme::KEYCAP_GAP));
        let pad = window.update(|_, cx| sheet::panel(cx).entry.padding.right);
        // Inside the padding of an entry and the line around the button.
        assert_eq!(
            key.right(),
            button.right() - px(pad.unwrap() + theme::LINE_THICKNESS)
        );
        assert!(ctrl.top() > button.top() && ctrl.bottom() < button.bottom());
        // They stood in their place before they were seen.
        assert_eq!(window.debug_bounds("keycaps").unwrap(), place);

        point_at(window, away);
        assert!(!shown(window, "kbd:Ctrl") && !shown(window, "kbd:F"));
    }

    #[gpui::test]
    fn the_keys_of_the_search_stay_out_of_sight_under_the_keyboard(cx: &mut TestAppContext) {
        let window = settings(cx);

        window.simulate_keystrokes("tab tab");

        assert!(!shown(window, "kbd:Ctrl"));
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

        // The way back, the search, then every section down to the last.
        window.simulate_keystrokes(&"tab ".repeat(2 + sections().count()));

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
        assert_eq!(width(window), px(style::PANEL_MAX_WIDTH));
        drag(window, 20.0);
        assert_eq!(width(window), px(style::PANEL_MIN_WIDTH));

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
        assert_eq!(width(window), px(style::PANEL_WIDTH));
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
        assert!(!shown(window, "file-card"));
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
        // Tall enough for every card of the page, however roomy the style table makes them.
        window.simulate_resize(size(px(1280.0), px(2000.0)));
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
    fn choosing_a_side_moves_the_panels_of_a_project_and_not_this_one(cx: &mut TestAppContext) {
        let window = appearance_page(cx);
        let before = window.debug_bounds("settings-panel").unwrap();

        for (part, side) in [("panel-Right", Side::Right), ("panel-Left", Side::Left)] {
            click(window, "panel-field");
            click(window, part);
            window.update(|_, cx| assert_eq!(interface::panel_side(cx), side));
            assert_eq!(window.debug_bounds("settings-panel").unwrap(), before);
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
        // The stops from the page: the way back, the search, every section, the field of the
        // language.
        let tabs = 2 + sections().count() + 1;
        press_enter(window, &format!("{}enter", "tab ".repeat(tabs)));
        assert!(shown(window, OPEN_LIST));

        // From System the second step down is Russian.
        press_enter(window, "down down enter");

        assert!(!shown(window, OPEN_LIST));
        assert!(shown(window, "text:Назад в приложение"));
    }
}
