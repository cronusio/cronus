//! The one place where the colours, the text sizes and the sizes of the interface are read from.
//!
//! The colours of every theme are listed in `palettes`, the sizes and spaces of the layout in the
//! style table (`style`). Sizes are in logical pixels, so they grow with the display scaling. Those
//! a person may set are read from the interface file over what the table says.

use gpui::{App, Bounds, Pixels, Rgba, Window, point, px, rgb};

pub(crate) use crate::palettes::{Palette, of};
use crate::{appearance, found_pictures, interface};

// The sizes and spaces of the layout are in the style table; see `style`.
pub(crate) use crate::style::*;

/// Height of a capital letter or a digit as a part of the text size.
const CAP_HEIGHT: f32 = 0.71;

/// The window between the title strip and the status bar.
pub(crate) fn content_area(window: &Window, cx: &App) -> Bounds<Pixels> {
    let whole = window.viewport_size();
    let top = px(title_strip_height(cx));
    let bottom = whole.height - px(status_bar_height(cx));
    Bounds::from_corners(point(px(0.0), top), point(whole.width, bottom))
}

/// Space at the sides of an element `height` high that holds a line of text of the size `text`: as
/// much as is left above and below its capitals, so that the text stands as far from every edge.
pub(crate) fn even_padding(height: f32, text: f32) -> f32 {
    ((height - text * CAP_HEIGHT) / 2.0).round()
}

/// The dark square of the logo. The mark keeps its colours in every theme.
pub(crate) fn logo_ground() -> Rgba {
    rgb(0x18181b)
}

/// The letter of the logo.
pub(crate) fn logo_letter() -> Rgba {
    rgb(0xe5e5e5)
}

/// Whether a mark without a colour of its own, as light as `lightness`, stands out from the ground.
/// Black on the lightest of the dark grounds is just too close to it.
pub(crate) fn is_seen_on_ground(lightness: f32, cx: &App) -> bool {
    const LEAST_CONTRAST: f32 = 1.7;

    let ground = palette(cx).ground;
    let ground = found_pictures::luminance(ground.r, ground.g, ground.b);
    (lightness.max(ground) + 0.05) / (lightness.min(ground) + 0.05) >= LEAST_CONTRAST
}

/// Height of the title strip the window draws for itself.
pub(crate) fn title_strip_height(cx: &App) -> f32 {
    interface::current(cx).bars.title_height
}

/// Height of the status bar.
pub(crate) fn status_bar_height(cx: &App) -> f32 {
    interface::current(cx).bars.status_height
}

// The roundings make three levels, the first one set in the interface file. An element takes the
// level of its role, and what stands inside it takes a lower one, so a rounding never repeats
// from a container to what it holds.

/// Rounding of a block: a card of a page, or a floating panel that holds controls.
pub(crate) fn block_radius(cx: &App) -> f32 {
    interface::current(cx).corner_radius
}

/// Rounding of a control: a button, a field, an entry, a tile that is chosen, and a list of rows.
pub(crate) fn control_radius(cx: &App) -> f32 {
    interface::current(cx).corner_radius * 0.6
}

/// Rounding of a detail, which lies inside a control: a row of a list, a picture, a mark.
pub(crate) fn detail_radius(cx: &App) -> f32 {
    interface::current(cx).corner_radius * 0.3
}

/// Rounding of an element that lies `gap` inside the edge of a container rounded by `outer`. Near
/// the edge it is what is left of the container's, so that the two curves share a centre; farther
/// in it stays at the level under the container's.
pub(crate) fn radius_inside(outer: f32, gap: f32, cx: &App) -> f32 {
    let detail = detail_radius(cx);
    let under = [control_radius(cx), detail, detail / 2.0]
        .into_iter()
        .find(|level| *level < outer)
        .unwrap_or(0.0);
    (outer - gap).max(under)
}

/// Size of ordinary text: menus of sections, the command palette and what is typed.
pub(crate) fn text_body(cx: &App) -> f32 {
    interface::current(cx).text.size
}

/// Size of the text of menus, fields, buttons, panels and notes.
pub(crate) fn text_small(cx: &App) -> f32 {
    text_body(cx) - 1.0
}

/// Size of the text of the status bar.
pub(crate) fn text_status(cx: &App) -> f32 {
    text_body(cx) - 2.0
}

/// Size of the text on a cap of a key.
pub(crate) fn text_keycap(cx: &App) -> f32 {
    text_body(cx) - 3.0
}

/// Size of the name of a group in a side panel.
pub(crate) fn text_group(cx: &App) -> f32 {
    text_body(cx) - 1.0
}

/// Size of a label of a card and of what a page says it is about.
pub(crate) fn text_large(cx: &App) -> f32 {
    text_body(cx) + 1.0
}

/// Size of the heading of a card.
pub(crate) fn text_card_heading(cx: &App) -> f32 {
    text_body(cx) + 2.0
}

/// Size of the heading of a page.
pub(crate) fn text_heading(cx: &App) -> f32 {
    text_body(cx) + 11.0
}

/// The colours in use.
pub(crate) fn palette(cx: &App) -> Palette {
    of(appearance::theme(cx), appearance::variant(cx))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style;

    #[gpui::test]
    fn sizes_follow_the_style_table(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            assert_eq!(title_strip_height(cx), style::TITLE_HEIGHT);
            assert_eq!(status_bar_height(cx), style::STATUS_HEIGHT);
            assert_eq!(text_body(cx), style::TEXT_SIZE);

            // The other sizes of text keep their steps from the body, whatever the body is.
            let body = text_body(cx);
            assert_eq!(text_small(cx), body - 1.0);
            assert_eq!(text_status(cx), body - 2.0);
            assert_eq!(text_keycap(cx), body - 3.0);
            assert_eq!(text_group(cx), body - 1.0);
            assert_eq!(text_large(cx), body + 1.0);
            assert_eq!(text_card_heading(cx), body + 2.0);
            assert_eq!(text_heading(cx), body + 11.0);
        });
        assert_eq!(even_padding(26.0, 11.0), 9.0);
        assert_eq!(even_padding(28.0, 12.0), 10.0);
    }

    #[gpui::test]
    fn a_rounding_falls_with_every_level(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            let levels = [block_radius(cx), control_radius(cx), detail_radius(cx)];
            assert_eq!(levels, [10.0, 6.0, 3.0]);

            // Near the edge the two curves share a centre.
            assert_eq!(radius_inside(10.0, 1.0, cx), 9.0);
            assert_eq!(radius_inside(6.0, 3.0, cx), 3.0);
            // Farther in it is the next level.
            assert_eq!(radius_inside(10.0, CARD_PADDING, cx), 6.0);
            assert_eq!(radius_inside(6.0, 7.0, cx), 3.0);
            // Whatever the distance, the element is rounded less than what holds it.
            for outer in levels {
                for gap in 1..40 {
                    let inner = radius_inside(outer, gap as f32, cx);
                    assert!(inner > 0.0 && inner < outer, "{outer} {gap}: {inner}");
                }
            }
            assert_eq!(radius_inside(0.0, 4.0, cx), 0.0);
        });
    }
}
