//! The settings page of the application, shown in place of the content area.

use gpui::{
    Context, FocusHandle, InteractiveElement as _, IntoElement, ParentElement as _, Render, Role,
    StatefulInteractiveElement as _, Styled as _, Toggled, Window, div, px,
};

use crate::actions::CloseSettings;
use crate::language::{self, LanguageChoice, Text, shown, text};
use crate::settings::choose_language;
use crate::theme;
use crate::title_strip::icon_font;

pub(crate) struct SettingsPage {
    pub(crate) focus: FocusHandle,
    close: FocusHandle,
    languages: [FocusHandle; LanguageChoice::ALL.len()],
}

impl SettingsPage {
    pub(crate) fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle(),
            close: cx.focus_handle().tab_index(1).tab_stop(true),
            languages: LanguageChoice::ALL.map(|_| cx.focus_handle().tab_index(2).tab_stop(true)),
        }
    }
}

impl SettingsPage {
    /// The choice of a language: one button for each, the one in force marked.
    fn languages(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let palette = theme::palette();
        let hover = palette.hover;
        let chosen = language::choice(cx);

        div()
            .id("languages")
            .role(Role::RadioGroup)
            .aria_label(text(cx, Text::Language))
            .flex()
            .flex_col()
            .items_start()
            .gap(px(theme::PANEL_PADDING))
            .text_size(px(theme::TEXT_SMALL))
            .child(shown(text(cx, Text::Language)).text_color(palette.text_secondary))
            .child(
                div().flex().gap(px(theme::PANEL_PADDING)).children(
                    LanguageChoice::ALL
                        .into_iter()
                        .zip(&self.languages)
                        .enumerate()
                        .map(|(index, (choice, focus))| {
                            let name = text(cx, choice.name());
                            let is_chosen = choice == chosen;
                            let button = div()
                                .id(("language", index))
                                .debug_selector(move || format!("language-{choice:?}"))
                                .track_focus(focus)
                                .role(Role::RadioButton)
                                .aria_label(name)
                                .aria_toggled(if is_chosen {
                                    Toggled::True
                                } else {
                                    Toggled::False
                                })
                                .flex()
                                .items_center()
                                .h(px(theme::MENU_ENTRY_HEIGHT))
                                .px(px(theme::STATUS_BAR_PADDING))
                                .rounded(px(theme::PANEL_RADIUS))
                                .border(px(theme::LINE_THICKNESS))
                                .border_color(palette.line)
                                .text_color(if is_chosen {
                                    palette.text_primary
                                } else {
                                    palette.text_secondary
                                })
                                .hover(move |style| style.bg(hover))
                                .focus_visible(move |style| {
                                    style.border_color(palette.text_secondary)
                                })
                                .on_click(move |_, _, cx| choose_language(cx, choice))
                                .child(shown(name));
                            if is_chosen { button.bg(hover) } else { button }
                        }),
                ),
            )
    }
}

impl Render for SettingsPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette();
        let hover = palette.hover;

        let heading = text(cx, Text::Settings);
        let close = div()
            .id("settings-close")
            .debug_selector(|| "settings-close".into())
            .track_focus(&self.close)
            .role(Role::Button)
            .aria_label(text(cx, Text::CloseSettings))
            .flex()
            .items_center()
            .justify_center()
            .size(px(theme::STRIP_BUTTON_WIDTH))
            .rounded(px(theme::PANEL_RADIUS))
            .font_family(icon_font(cx))
            .text_size(px(theme::WINDOW_BUTTON_GLYPH))
            .text_color(palette.text_secondary)
            .hover(move |style| style.bg(hover))
            .focus_visible(move |style| style.bg(hover))
            .on_click(|_, window, cx| {
                window.dispatch_action(Box::new(CloseSettings), cx);
            })
            .child("\u{e8bb}");

        div()
            .debug_selector(|| "settings-page".into())
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .gap(px(theme::PAGE_PADDING))
            .p(px(theme::PAGE_PADDING))
            .child(
                div()
                    .flex()
                    .items_start()
                    .justify_between()
                    .child(
                        div()
                            .id("settings-heading")
                            .role(Role::Heading)
                            .aria_label(heading)
                            .text_size(px(theme::TEXT_HEADING))
                            .text_color(palette.text_primary)
                            .child(shown(heading)),
                    )
                    .child(close),
            )
            .child(self.languages(cx))
    }
}

#[cfg(test)]
mod tests {
    use gpui::{KeyUpEvent, Keystroke, Modifiers, TestAppContext, VisualTestContext, px, size};

    use crate::actions::OpenSettings;
    use crate::shell::Shell;

    #[gpui::test]
    fn it_opens_and_closes_by_its_button_and_by_escape(cx: &mut TestAppContext) {
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));
        window.simulate_resize(size(px(640.0), px(400.0)));

        window.dispatch_action(OpenSettings);
        assert_eq!(
            window.debug_bounds("settings-page"),
            window.debug_bounds("content")
        );
        let close = window.debug_bounds("settings-close").unwrap();
        window.simulate_click(close.center(), Modifiers::default());
        assert!(window.debug_bounds("settings-page").is_none());

        window.dispatch_action(OpenSettings);
        window.simulate_keystrokes("escape");
        assert!(window.debug_bounds("settings-page").is_none());
    }

    fn settings(cx: &mut TestAppContext) -> &mut VisualTestContext {
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));
        window.simulate_resize(size(px(640.0), px(400.0)));
        window.dispatch_action(OpenSettings);
        window
    }

    fn click(window: &mut VisualTestContext, part: &'static str) {
        let bounds = window.debug_bounds(part).unwrap();
        window.simulate_click(bounds.center(), Modifiers::default());
    }

    #[gpui::test]
    fn choosing_a_language_changes_the_texts_at_once(cx: &mut TestAppContext) {
        let window = settings(cx);
        assert!(window.debug_bounds("text:Settings").is_some());

        click(window, "language-Russian");
        for text in ["text:Настройки", "text:Язык", "text:Системный"] {
            assert!(window.debug_bounds(text).is_some(), "{text}");
        }
        assert!(window.debug_bounds("text:Settings").is_none());

        click(window, "menu-button");
        click(window, "section-File");
        for text in ["text:Файл", "text:Правка", "text:Выход"] {
            assert!(window.debug_bounds(text).is_some(), "{text}");
        }
        window.simulate_keystrokes("escape");

        click(window, "language-English");
        assert!(window.debug_bounds("text:Settings").is_some());
        assert!(window.debug_bounds("text:Настройки").is_none());
    }

    #[gpui::test]
    fn the_keyboard_chooses_a_language(cx: &mut TestAppContext) {
        let window = settings(cx);
        // The stops in order from the page: the close button, System, English, Russian.
        window.simulate_keystrokes("tab tab tab tab enter");
        window.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse("enter").unwrap(),
        });

        assert!(window.debug_bounds("text:Настройки").is_some());
    }
}
