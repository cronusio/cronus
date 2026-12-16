//! The one place where the colours, the text size and the sizes of the interface are defined.
//!
//! There is one appearance for now, the dark variant of the neutral scheme. Sizes are in
//! logical pixels, so they grow with the display scaling. No font family for text is set, which
//! leaves it in the interface font of the operating system.

use gpui::{Rgba, rgb, rgba};

/// Height of the title strip the window draws for itself.
pub(crate) const TITLE_STRIP_HEIGHT: f32 = 32.0;
/// Width of each of the minimize, maximize and close buttons.
pub(crate) const WINDOW_BUTTON_WIDTH: f32 = 46.0;
/// Size of the symbol on a window button, as Windows draws its own.
pub(crate) const WINDOW_BUTTON_GLYPH: f32 = 10.0;
/// Height of the status bar.
pub(crate) const STATUS_BAR_HEIGHT: f32 = 26.0;
/// Space between the side edges of the status bar and what it shows.
pub(crate) const STATUS_BAR_PADDING: f32 = 12.0;
/// Size of the small text, used by the status bar and the menus.
pub(crate) const TEXT_SMALL: f32 = 12.0;
/// Size of the heading of a page.
pub(crate) const TEXT_HEADING: f32 = 20.0;
/// Space between a page and the edges of the content area.
pub(crate) const PAGE_PADDING: f32 = 24.0;
/// Width of the place of the logo at the left end of the title strip.
pub(crate) const LOGO_SLOT_WIDTH: f32 = 36.0;
/// Width and height of the logo.
pub(crate) const LOGO_SIZE: f32 = 18.0;
/// Width of a button at the left of the title strip.
pub(crate) const STRIP_BUTTON_WIDTH: f32 = 32.0;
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
/// Space between the edge of a floating panel and its entries.
pub(crate) const PANEL_PADDING: f32 = 4.0;
/// Rounding of the corners of a floating panel and of what is inside it.
pub(crate) const PANEL_RADIUS: f32 = 6.0;
/// Thickness of a line.
pub(crate) const LINE_THICKNESS: f32 = 1.0;

/// The dark square of the logo. The mark keeps its colours in every scheme.
pub(crate) fn logo_ground() -> Rgba {
    rgb(0x18181b)
}

/// The letter of the logo.
pub(crate) fn logo_letter() -> Rgba {
    rgb(0xe5e5e5)
}

/// The colours of one variant of a scheme, each named by its use.
#[derive(Clone, Copy)]
pub(crate) struct Palette {
    /// The title strip, the content area and the status bar.
    pub(crate) ground: Rgba,
    /// A menu or a panel that floats above the window.
    pub(crate) surface: Rgba,
    /// The edge of a floating panel and a separator inside it.
    pub(crate) line: Rgba,
    /// Under the control the pointer is on.
    pub(crate) hover: Rgba,
    /// Under the close button while the pointer is on it.
    pub(crate) danger: Rgba,
    /// What the person reads or chooses.
    pub(crate) text_primary: Rgba,
    /// Text that informs and does not ask for attention.
    pub(crate) text_secondary: Rgba,
}

/// The dark variant of the neutral scheme.
fn dark() -> Palette {
    Palette {
        ground: rgb(0x0a0a0a),
        surface: rgb(0x141414),
        line: rgba(0xffffff12),
        hover: rgba(0xffffff14),
        danger: rgb(0xc42b1c),
        text_primary: rgb(0xededed),
        text_secondary: rgb(0xa1a1a1),
    }
}

/// The colours in use.
pub(crate) fn palette() -> Palette {
    dark()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn channels(colour: Rgba) -> [u8; 3] {
        [colour.r, colour.g, colour.b].map(|value| (value * 255.0).round() as u8)
    }

    fn luminance(colour: Rgba) -> f32 {
        let [r, g, b] = [colour.r, colour.g, colour.b].map(|value| {
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    /// Contrast ratio of two opaque colours, as WCAG 2.2 computes it.
    fn contrast(first: Rgba, second: Rgba) -> f32 {
        let (a, b) = (luminance(first), luminance(second));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn colours_have_the_values_of_the_design() {
        let palette = palette();

        assert_eq!(channels(palette.ground), [0x0a, 0x0a, 0x0a]);
        assert_eq!(channels(palette.surface), [0x14, 0x14, 0x14]);
        assert_eq!(channels(palette.line), [0xff, 0xff, 0xff]);
        assert!((palette.line.a - 0.07).abs() < 0.005);
        assert_eq!(channels(palette.hover), [0xff, 0xff, 0xff]);
        assert!((palette.hover.a - 0.08).abs() < 0.005);
        assert_eq!(channels(palette.danger), [0xc4, 0x2b, 0x1c]);
        assert_eq!(channels(palette.text_primary), [0xed, 0xed, 0xed]);
        assert_eq!(channels(palette.text_secondary), [0xa1, 0xa1, 0xa1]);
    }

    #[test]
    fn sizes_have_the_values_of_the_design() {
        assert_eq!(TITLE_STRIP_HEIGHT, 32.0);
        assert_eq!(WINDOW_BUTTON_WIDTH, 46.0);
        assert_eq!(STATUS_BAR_HEIGHT, 26.0);
        assert_eq!(STATUS_BAR_PADDING, 12.0);
        assert_eq!(TEXT_SMALL, 12.0);
        assert_eq!(MENU_ENTRY_HEIGHT, 28.0);
        assert_eq!(LINE_THICKNESS, 1.0);
    }

    #[test]
    fn text_is_readable_where_it_is_drawn() {
        assert!((contrast(rgb(0x000000), rgb(0xffffff)) - 21.0).abs() < 0.01);

        let palette = palette();
        for text in [palette.text_primary, palette.text_secondary] {
            for area in [palette.ground, palette.surface] {
                assert!(contrast(text, area) >= 4.5);
            }
        }
        assert!(contrast(palette.text_primary, palette.danger) >= 4.5);
    }
}
