//! The title strip the window draws for itself in place of the system's.
//!
//! Windows is told which parts are the minimize, maximize and close buttons and which part drags
//! the window, so they behave as the system's own do, snapping included.

use gpui::{
    App, Entity, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    Role, StatefulInteractiveElement as _, Styled as _, Window, WindowControlArea, div, px,
};

use crate::language::{Text, text};
use crate::main_menu::MainMenu;
use crate::theme;

/// Icon font of Windows 11 and, for a system without it, the one of Windows 10.
const ICON_FONTS: [&str; 2] = ["Segoe Fluent Icons", "Segoe MDL2 Assets"];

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

    fn element(self, icon_font: &'static str, cx: &App) -> impl IntoElement {
        let palette = theme::palette();
        let under_pointer = match self {
            Self::Close => palette.danger,
            _ => palette.hover,
        };

        div()
            .id(self.name())
            .debug_selector(move || self.name().into())
            .role(Role::Button)
            .aria_label(text(cx, self.label()))
            .window_control_area(self.area())
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .w(px(theme::WINDOW_BUTTON_WIDTH))
            .h_full()
            .font_family(icon_font)
            .text_size(px(theme::WINDOW_BUTTON_GLYPH))
            .text_color(palette.text_primary)
            .hover(move |style| style.bg(under_pointer))
            .child(self.glyph())
    }
}

/// The font the symbols of the interface are taken from.
pub(crate) fn icon_font(cx: &App) -> &'static str {
    let [newer, older] = ICON_FONTS;
    if cx
        .text_system()
        .all_font_names()
        .iter()
        .any(|name| name == newer)
    {
        newer
    } else {
        older
    }
}

/// The mark of the product: a light letter on a dark rounded square. It drags the window like the
/// empty part of the strip.
fn logo() -> impl IntoElement {
    div()
        .debug_selector(|| "logo".into())
        .window_control_area(WindowControlArea::Drag)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .w(px(theme::LOGO_SLOT_WIDTH))
        .h_full()
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(theme::LOGO_SIZE))
                .rounded(px(theme::PANEL_RADIUS))
                .bg(theme::logo_ground())
                .text_size(px(theme::TEXT_SMALL))
                .font_weight(FontWeight::BOLD)
                .text_color(theme::logo_letter())
                .child("C"),
        )
}

/// Back or forward while there is nowhere to go: shown dimmed, with nothing behind it.
fn history_button(
    name: &'static str,
    label: Text,
    glyph: &'static str,
    icon_font: &'static str,
    cx: &App,
) -> impl IntoElement {
    let mut colour = theme::palette().text_secondary;
    colour.a = 0.4;

    div()
        .id(name)
        .debug_selector(move || name.into())
        .role(Role::Button)
        .aria_label(text(cx, label))
        .aria_description(text(cx, Text::NowhereToGo))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .w(px(theme::STRIP_BUTTON_WIDTH))
        .h_full()
        .font_family(icon_font)
        .text_size(px(theme::STRIP_GLYPH))
        .text_color(colour)
        .child(glyph)
}

/// The strip along the top edge of the window.
#[derive(IntoElement)]
pub(crate) struct TitleStrip {
    menu: Entity<MainMenu>,
}

impl TitleStrip {
    pub(crate) fn new(menu: Entity<MainMenu>) -> Self {
        Self { menu }
    }
}

impl RenderOnce for TitleStrip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let icon_font = icon_font(cx);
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
            .h(px(theme::TITLE_STRIP_HEIGHT))
            .child(logo())
            .child(self.menu)
            .child(history_button(
                "Back",
                Text::Back,
                "\u{e72b}",
                icon_font,
                cx,
            ))
            .child(history_button(
                "Forward",
                Text::Forward,
                "\u{e72a}",
                icon_font,
                cx,
            ))
            .child(
                div()
                    .debug_selector(|| "title-drag".into())
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(WindowButton::Minimize.element(icon_font, cx))
            .child(middle.element(icon_font, cx))
            .child(WindowButton::Close.element(icon_font, cx))
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Bounds, TestAppContext, point, px, size};

    use crate::shell::Shell;

    #[gpui::test]
    fn the_strip_holds_its_parts_in_order_and_the_rest_drags(cx: &mut TestAppContext) {
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));
        window.simulate_resize(size(px(640.0), px(400.0)));

        let at = |left: f32, width: f32| {
            Some(Bounds::new(
                point(px(left), px(0.0)),
                size(px(width), px(32.0)),
            ))
        };

        assert_eq!(window.debug_bounds("title-strip"), at(0.0, 640.0));
        assert_eq!(window.debug_bounds("logo"), at(0.0, 36.0));
        assert_eq!(window.debug_bounds("menu-button"), at(36.0, 32.0));
        assert_eq!(window.debug_bounds("Back"), at(68.0, 32.0));
        assert_eq!(window.debug_bounds("Forward"), at(100.0, 32.0));
        assert_eq!(window.debug_bounds("title-drag"), at(132.0, 370.0));
        assert_eq!(window.debug_bounds("Minimize"), at(502.0, 46.0));
        assert_eq!(window.debug_bounds("Maximize"), at(548.0, 46.0));
        assert_eq!(window.debug_bounds("Close"), at(594.0, 46.0));
    }
}
