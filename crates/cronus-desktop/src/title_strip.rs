//! The title strip the window draws for itself in place of the system's.
//!
//! Windows is told which parts are the minimize, maximize and close buttons and which part drags
//! the window, so they behave as the system's own do, snapping included.

use gpui::{
    App, Entity, FocusHandle, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, StatefulInteractiveElement as _, Styled as _, Window, WindowControlArea, div,
    prelude::FluentBuilder as _, px,
};

use crate::commands::{Run, SETTINGS_OPEN};
use crate::icons::icon;
use crate::kit::tip;
use crate::language::{Text, text, title};
use crate::main_menu::MainMenu;
use crate::settings_page::CloseSettings;
use crate::theme;

#[derive(Clone, Copy)]
enum WindowButton {
    Minimize,
    Maximize,
    Restore,
    Close,
}

impl WindowButton {
    /// The name of the element, the same in every language; tests find the button by it.
    fn name(self) -> &'static str {
        match self {
            Self::Minimize => "Minimize",
            Self::Maximize => "Maximize",
            Self::Restore => "Restore",
            Self::Close => "Close",
        }
    }

    /// What assistive technology reads.
    fn label(self) -> Text {
        match self {
            Self::Minimize => Text::Minimize,
            Self::Maximize => Text::Maximize,
            Self::Restore => Text::Restore,
            Self::Close => Text::Close,
        }
    }

    /// The symbol of the button in the Windows icon fonts.
    fn glyph(self) -> &'static str {
        match self {
            Self::Minimize => "\u{e921}",
            Self::Maximize => "\u{e922}",
            Self::Restore => "\u{e923}",
            Self::Close => "\u{e8bb}",
        }
    }

    fn area(self) -> WindowControlArea {
        match self {
            Self::Minimize => WindowControlArea::Min,
            Self::Maximize | Self::Restore => WindowControlArea::Max,
            Self::Close => WindowControlArea::Close,
        }
    }

    fn element(self, cx: &App) -> impl IntoElement {
        let palette = theme::palette(cx);
        let (under_pointer, glyph_over) = match self {
            Self::Close => (palette.danger, palette.on_danger),
            _ => (palette.hover, palette.text_primary),
        };

        div()
            .id(self.name())
            .debug_selector(move || self.name().into())
            .role(Role::Button)
            .aria_label(text(cx, self.label()))
            .tooltip(tip(text(cx, self.label()), None))
            .window_control_area(self.area())
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .w(px(theme::WINDOW_BUTTON_WIDTH))
            .h_full()
            .text_color(palette.text_primary)
            .hover(move |style| style.bg(under_pointer).text_color(glyph_over))
            .child(icon(self.glyph(), theme::WINDOW_BUTTON_GLYPH, cx))
    }
}

/// The mark of the product: a light letter on a dark rounded square, as far from the edges of the
/// window as from the bottom of the strip. It drags the window like the empty part of the strip.
fn logo(cx: &App) -> impl IntoElement {
    div()
        .debug_selector(|| "logo".into())
        .window_control_area(WindowControlArea::Drag)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .w(px(theme::title_strip_height(cx)))
        .h_full()
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(theme::LOGO_SIZE))
                .rounded(px(theme::control_radius(cx)))
                .bg(theme::logo_ground())
                .text_size(px(theme::text_small(cx)))
                .font_weight(FontWeight::BOLD)
                .text_color(theme::logo_letter())
                .child("C"),
        )
}

/// Back or forward, which do not know the visited tabs yet: shown dimmed, with nothing behind it.
fn history_button(
    name: &'static str,
    label: Text,
    glyph: &'static str,
    cx: &App,
) -> impl IntoElement {
    let mut colour = theme::palette(cx).text_secondary;
    colour.a = 0.4;

    div()
        .id(name)
        .debug_selector(move || name.into())
        .role(Role::Button)
        .aria_label(text(cx, label))
        .aria_description(text(cx, Text::HistoryNotBuilt))
        .tooltip(tip(text(cx, label), None))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .w(px(theme::title_strip_height(cx)))
        .h_full()
        .text_color(colour)
        .child(icon(glyph, theme::STRIP_GLYPH, cx))
}

/// The button of the settings, a gear: pressing it asks for the command that opens them, as the
/// entry of the main menu does, and with them open it is shaded as under the pointer and pressing
/// it takes them away.
fn settings_button(focus: &FocusHandle, open: bool, cx: &App) -> impl IntoElement {
    let palette = theme::palette(cx);
    let hover = palette.hover;
    let name = title(cx, SETTINGS_OPEN.title);

    div()
        .id("settings-button")
        .debug_selector(|| "settings-button".into())
        .track_focus(focus)
        .role(Role::Button)
        .aria_label(name)
        .tooltip(tip(name, None))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .w(px(theme::title_strip_height(cx)))
        .h_full()
        .text_color(palette.text_primary)
        .aria_expanded(open)
        .when(open, |button| button.bg(hover))
        .hover(move |style| style.bg(hover))
        .focus_visible(move |style| style.bg(hover))
        .on_click(move |_, window, cx| {
            if open {
                window.dispatch_action(Box::new(CloseSettings), cx);
            } else {
                window.dispatch_action(Box::new(Run::new(SETTINGS_OPEN.name)), cx);
            }
        })
        .child(icon("\u{e713}", theme::STRIP_GLYPH, cx))
}

/// The strip along the top edge of the window, the same in every state of it.
#[derive(IntoElement)]
pub(crate) struct TitleStrip {
    menu: Entity<MainMenu>,
    settings: FocusHandle,
    settings_open: bool,
}

impl TitleStrip {
    /// `settings` is the focus of the button of the settings, which the window keeps, and
    /// `settings_open` whether the settings of the application are open.
    pub(crate) fn new(menu: Entity<MainMenu>, settings: FocusHandle, settings_open: bool) -> Self {
        Self {
            menu,
            settings,
            settings_open,
        }
    }
}

impl RenderOnce for TitleStrip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let middle = if window.is_maximized() {
            WindowButton::Restore
        } else {
            WindowButton::Maximize
        };

        div()
            .debug_selector(|| "title-strip".into())
            .flex()
            .flex_none()
            .w_full()
            .h(px(theme::title_strip_height(cx)))
            .child(logo(cx))
            .child(self.menu)
            .child(history_button("Back", Text::Back, "\u{e72b}", cx))
            .child(history_button("Forward", Text::Forward, "\u{e72a}", cx))
            .child(
                div()
                    .debug_selector(|| "title-drag".into())
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(settings_button(&self.settings, self.settings_open, cx))
            .child(WindowButton::Minimize.element(cx))
            .child(middle.element(cx))
            .child(WindowButton::Close.element(cx))
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        Bounds, KeyUpEvent, Keystroke, Modifiers, TestAppContext, VisualTestContext, point, px,
        size,
    };

    use crate::commands;
    use crate::shading::{is_filled, point_at};
    use crate::shell::Shell;
    use crate::theme;

    fn window(cx: &mut TestAppContext) -> &mut VisualTestContext {
        cx.update(|cx| {
            crate::kit::init(cx);
            commands::start(cx);
        });
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));
        window.simulate_resize(size(px(640.0), px(400.0)));
        window
    }

    fn shown(window: &mut VisualTestContext, part: &'static str) -> bool {
        window.debug_bounds(part).is_some()
    }

    #[gpui::test]
    fn the_strip_holds_its_parts_in_order_and_the_rest_drags(cx: &mut TestAppContext) {
        let window = window(cx);

        let at = |left: f32, width: f32| {
            Some(Bounds::new(
                point(px(left), px(0.0)),
                size(px(width), px(32.0)),
            ))
        };

        assert_eq!(window.debug_bounds("title-strip"), at(0.0, 640.0));
        // The places at the left are square, as high as the strip.
        assert_eq!(window.debug_bounds("logo"), at(0.0, 32.0));
        assert_eq!(window.debug_bounds("menu-button"), at(32.0, 32.0));
        assert_eq!(window.debug_bounds("Back"), at(64.0, 32.0));
        assert_eq!(window.debug_bounds("Forward"), at(96.0, 32.0));
        assert_eq!(window.debug_bounds("title-drag"), at(128.0, 342.0));
        // The gear stands before the three buttons of the window and is as square as the places
        // at the left.
        assert_eq!(window.debug_bounds("settings-button"), at(470.0, 32.0));
        assert_eq!(window.debug_bounds("Minimize"), at(502.0, 46.0));
        assert_eq!(window.debug_bounds("Maximize"), at(548.0, 46.0));
        assert_eq!(window.debug_bounds("Close"), at(594.0, 46.0));
    }

    #[gpui::test]
    fn the_gear_opens_the_settings_and_pressing_it_again_closes_them(cx: &mut TestAppContext) {
        let window = window(cx);
        assert!(!shown(window, "settings-page"));

        let gear = window.debug_bounds("settings-button").unwrap().center();
        window.simulate_click(gear, Modifiers::default());
        assert!(shown(window, "settings-page"));
        // The strip stays in sight over the settings, the gear with it.
        assert!(shown(window, "settings-button"));

        window.simulate_click(gear, Modifiers::default());
        assert!(!shown(window, "settings-page"));
        assert!(shown(window, "settings-button"));

        // And it opens them once more.
        window.simulate_click(gear, Modifiers::default());
        assert!(shown(window, "settings-page"));
    }

    #[gpui::test]
    fn the_gear_stays_shaded_while_the_settings_are_open(cx: &mut TestAppContext) {
        let window = window(cx);
        let hover = window.update(|_, cx| theme::palette(cx).hover);
        let away = point(px(300.0), px(200.0));

        point_at(window, away);
        assert!(!is_filled(window, "settings-button", hover));

        let gear = window.debug_bounds("settings-button").unwrap().center();
        window.simulate_click(gear, Modifiers::default());
        point_at(window, away);
        assert!(shown(window, "settings-page"));
        assert!(is_filled(window, "settings-button", hover));

        // Leaving the settings by any way takes the shade away.
        window.simulate_keystrokes("escape");
        point_at(window, away);
        assert!(!shown(window, "settings-page"));
        assert!(!is_filled(window, "settings-button", hover));
    }

    #[gpui::test]
    fn the_gear_is_reached_by_the_tab_key_after_the_menu_and_opens_the_settings(
        cx: &mut TestAppContext,
    ) {
        let window = window(cx);

        // The first stop is the button of the menu, the second the gear.
        window.simulate_keystrokes("tab tab");
        window.simulate_keystrokes("enter");
        // A focused button is pressed when the key comes back up.
        window.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse("enter").unwrap(),
        });

        assert!(shown(window, "settings-page"));
        assert!(!shown(window, "menu-panel"));
    }
}
