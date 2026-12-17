//! The one place where the colours, the text sizes and the sizes of the interface are defined.
//!
//! The colours of every theme are listed in `palettes`. Sizes are in
//! logical pixels, so they grow with the display scaling. Those a person may set are read from the
//! interface file; the others are constants.

use gpui::{App, Rgba, rgb};

pub(crate) use crate::palettes::{Palette, of};
use crate::{appearance, interface};

/// Width of each of the minimize, maximize and close buttons.
pub(crate) const WINDOW_BUTTON_WIDTH: f32 = 46.0;
/// Size of the symbol on a window button, as Windows draws its own.
pub(crate) const WINDOW_BUTTON_GLYPH: f32 = 10.0;
/// Space between the parts of a panel, a card, a row and a page.
pub(crate) const SPACE_WIDE: f32 = 12.0;
/// Space between the parts of a small box, and between such boxes in a row.
pub(crate) const SPACE: f32 = 6.0;
/// Width of the bar that says how far a list is scrolled.
pub(crate) const SCROLLBAR_WIDTH: f32 = 6.0;
/// Its thumb is never shorter than this.
pub(crate) const SCROLLBAR_SHORTEST_THUMB: f32 = 24.0;
/// Width of the strip along the edge of a side panel that is dragged.
pub(crate) const RESIZE_GRIP: f32 = 6.0;
/// Space between the entries of a side panel.
pub(crate) const LIST_GAP: f32 = 2.0;
/// Height of an entry of a side panel.
pub(crate) const SIDE_ENTRY_HEIGHT: f32 = 32.0;
/// Size of the symbol beside such an entry.
pub(crate) const SIDE_GLYPH: f32 = 14.0;
/// Space between a page and the side edges of its place.
pub(crate) const PAGE_PADDING: f32 = 52.0;
/// The same in a window too narrow to spend that much.
pub(crate) const PAGE_PADDING_NARROW: f32 = 24.0;
/// A window narrower than this counts as narrow.
pub(crate) const NARROW_WINDOW: f32 = 900.0;
/// Space above the heading of a page.
pub(crate) const PAGE_TOP: f32 = 40.0;
/// Space between the edge of a card and what it holds.
pub(crate) const CARD_PADDING: f32 = 22.0;
/// Height of the small picture of a window on the choice of a colour scheme.
pub(crate) const PREVIEW_HEIGHT: f32 = 64.0;
/// Thickness of a bar in that picture that stands for a line of text.
pub(crate) const PREVIEW_BAR: f32 = 4.0;
/// Width of a field that opens a list, and of the list.
pub(crate) const SELECT_WIDTH: f32 = 220.0;
/// Width and height of the logo.
pub(crate) const LOGO_SIZE: f32 = 18.0;
/// Size of the symbol on such a button.
pub(crate) const STRIP_GLYPH: f32 = 12.0;
/// Height of an entry of a menu.
pub(crate) const MENU_ENTRY_HEIGHT: f32 = 28.0;
/// Width of the main menu.
pub(crate) const MENU_WIDTH: f32 = 200.0;
/// Width of a list that opens beside the main menu.
pub(crate) const SUBMENU_WIDTH: f32 = 220.0;
/// Width of the panel the version opens.
pub(crate) const VERSION_PANEL_WIDTH: f32 = 260.0;
/// Width of the command palette.
pub(crate) const PALETTE_WIDTH: f32 = 600.0;
/// How far under the title strip it stands, as a part of the height between the strips.
pub(crate) const PALETTE_DROP: f32 = 0.125;
/// Height of its field.
pub(crate) const PALETTE_FIELD_HEIGHT: f32 = 40.0;
/// Height of one of its rows.
pub(crate) const PALETTE_ROW_HEIGHT: f32 = 32.0;
/// The most rows in sight at once.
pub(crate) const PALETTE_ROWS: f32 = 10.0;
/// Space between the edge of a floating panel and its entries.
pub(crate) const PANEL_PADDING: f32 = 4.0;
/// Thickness of a line.
pub(crate) const LINE_THICKNESS: f32 = 1.0;

/// Height of a capital letter or a digit as a part of the text size.
const CAP_HEIGHT: f32 = 0.71;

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

/// Size of code and paths.
pub(crate) fn text_code(cx: &App) -> f32 {
    interface::current(cx).code.size
}

/// The colours in use.
pub(crate) fn palette(cx: &App) -> Palette {
    of(appearance::theme(cx), appearance::variant(cx))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn sizes_have_the_values_of_the_design(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            assert_eq!(title_strip_height(cx), 32.0);
            assert_eq!(status_bar_height(cx), 26.0);
            assert_eq!(text_small(cx), 12.0);
            assert_eq!(text_status(cx), 11.0);
            assert_eq!(text_large(cx), 14.0);
            assert_eq!(text_body(cx), 13.0);
            assert_eq!(text_group(cx), 12.0);
            assert_eq!(text_card_heading(cx), 15.0);
            assert_eq!(text_heading(cx), 24.0);
            assert_eq!(text_code(cx), 12.0);
        });
        assert_eq!(WINDOW_BUTTON_WIDTH, 46.0);
        assert_eq!(SPACE_WIDE, 12.0);
        assert_eq!(even_padding(26.0, 11.0), 9.0);
        assert_eq!(even_padding(MENU_ENTRY_HEIGHT, 12.0), 10.0);
        assert_eq!(MENU_ENTRY_HEIGHT, 28.0);
        assert_eq!(LINE_THICKNESS, 1.0);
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
