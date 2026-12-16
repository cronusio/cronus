//! The symbols of the interface, from the icon fonts of Windows.

use gpui::{App, Div, ParentElement as _, Styled as _, div, px};

/// Icon font of Windows 11 and, for a system without it, the one of Windows 10.
const ICON_FONTS: [&str; 2] = ["Segoe Fluent Icons", "Segoe MDL2 Assets"];

/// The font the symbols of the interface are taken from.
fn icon_font(cx: &App) -> &'static str {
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

/// A symbol of the icon font in a box of its own size. The font draws its symbols in the middle of
/// that box; a taller line, as text has, leaves them above the middle of what holds them.
pub(crate) fn icon(symbol: &'static str, size: f32, cx: &App) -> Div {
    div()
        .flex_none()
        .font_family(icon_font(cx))
        .text_size(px(size))
        .line_height(px(size))
        .child(symbol)
}

#[cfg(test)]
mod tests {
    use gpui::{
        Context, InteractiveElement as _, IntoElement, ParentElement as _, Render, Styled as _,
        TestAppContext, Window, div, px,
    };

    use super::icon;

    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().flex().flex_col().items_start().child(
                div()
                    .debug_selector(|| "probe".into())
                    .child(icon("\u{e72b}", 12.0, cx)),
            )
        }
    }

    #[gpui::test]
    fn a_symbol_stands_in_a_box_as_high_as_its_size(cx: &mut TestAppContext) {
        let (_, window) = cx.add_window_view(|_, _| Probe);

        assert_eq!(window.debug_bounds("probe").unwrap().size.height, px(12.0));
    }
}
