//! The colours of every theme in both variants, each colour named by its use.
//!
//! `Cronus` is the neutral theme of the product. The others take their colours from their
//! published palettes; where a colour of a palette is too faint to be read, the nearest one of the
//! same palette that can be read stands in its place.

use gpui::{Rgba, rgb, rgba};

use crate::appearance::{Theme, Variant};

/// The colours of one variant of a theme.
#[derive(Clone, Copy)]
pub(crate) struct Palette {
    /// The title strip, the content area and the status bar.
    pub(crate) ground: Rgba,
    /// A menu or a panel that floats above the window.
    pub(crate) surface: Rgba,
    /// A block of a page that holds related rows.
    pub(crate) card: Rgba,
    /// Under the entry of a side panel that is open.
    pub(crate) selected: Rgba,
    /// The edge of a floating panel and a separator inside it.
    pub(crate) line: Rgba,
    /// Under the control the pointer is on.
    pub(crate) hover: Rgba,
    /// Around what is chosen among several.
    pub(crate) accent: Rgba,
    /// Under the close button while the pointer is on it.
    pub(crate) danger: Rgba,
    /// What is drawn on that.
    pub(crate) on_danger: Rgba,
    /// What the person reads or chooses.
    pub(crate) text_primary: Rgba,
    /// Text that informs and does not ask for attention.
    pub(crate) text_secondary: Rgba,
    /// The name of a group and other small signposts.
    pub(crate) text_faint: Rgba,
}

/// The colours a theme does not decide: the close button is the system's in every one.
const DANGER: u32 = 0xc42b1c;
const ON_DANGER: u32 = 0xffffff;

/// The colours a theme decides, as hexadecimal numbers; `line` and `hover` carry their opacity.
struct Colours {
    ground: u32,
    surface: u32,
    card: u32,
    selected: u32,
    line: u32,
    hover: u32,
    accent: u32,
    text_primary: u32,
    text_secondary: u32,
    text_faint: u32,
}

impl Colours {
    fn palette(self) -> Palette {
        Palette {
            ground: rgb(self.ground),
            surface: rgb(self.surface),
            card: rgb(self.card),
            selected: rgb(self.selected),
            line: rgba(self.line),
            hover: rgba(self.hover),
            accent: rgb(self.accent),
            danger: rgb(DANGER),
            on_danger: rgb(ON_DANGER),
            text_primary: rgb(self.text_primary),
            text_secondary: rgb(self.text_secondary),
            text_faint: rgb(self.text_faint),
        }
    }
}

const CRONUS_DARK: Colours = Colours {
    ground: 0x0a0a0a,
    surface: 0x141414,
    card: 0x111111,
    selected: 0x1c1c1c,
    line: 0xffffff12,
    hover: 0xffffff14,
    accent: 0xededed,
    text_primary: 0xededed,
    text_secondary: 0xa1a1a1,
    text_faint: 0x808080,
};

const CRONUS_LIGHT: Colours = Colours {
    ground: 0xffffff,
    surface: 0xf5f5f5,
    card: 0xfafafa,
    selected: 0xececec,
    line: 0x00000017,
    hover: 0x0000000f,
    accent: 0x171717,
    text_primary: 0x171717,
    text_secondary: 0x5c5c5c,
    text_faint: 0x6e6e6e,
};

// Nord: Polar Night for the dark ground, Snow Storm for the light one, Frost for the accent.
const NORD_DARK: Colours = Colours {
    ground: 0x2e3440,
    surface: 0x3b4252,
    card: 0x3b4252,
    selected: 0x434c5e,
    line: 0x4c566aff,
    hover: 0xd8dee914,
    accent: 0x88c0d0,
    text_primary: 0xeceff4,
    text_secondary: 0xd8dee9,
    text_faint: 0xd8dee9,
};

const NORD_LIGHT: Colours = Colours {
    ground: 0xeceff4,
    surface: 0xe5e9f0,
    card: 0xe5e9f0,
    selected: 0xd8dee9,
    line: 0xd8dee9ff,
    hover: 0x4c566a14,
    accent: 0x5e81ac,
    text_primary: 0x2e3440,
    text_secondary: 0x434c5e,
    text_faint: 0x4c566a,
};

// Catppuccin: Mocha and Latte, with mauve for the accent.
const CATPPUCCIN_DARK: Colours = Colours {
    ground: 0x1e1e2e,
    surface: 0x313244,
    card: 0x181825,
    selected: 0x313244,
    line: 0x45475aff,
    hover: 0xcdd6f414,
    accent: 0xcba6f7,
    text_primary: 0xcdd6f4,
    text_secondary: 0xbac2de,
    text_faint: 0xa6adc8,
};

const CATPPUCCIN_LIGHT: Colours = Colours {
    ground: 0xeff1f5,
    surface: 0xe6e9ef,
    card: 0xe6e9ef,
    selected: 0xccd0da,
    line: 0xccd0daff,
    hover: 0x4c4f690f,
    accent: 0x8839ef,
    text_primary: 0x4c4f69,
    text_secondary: 0x5c5f77,
    text_faint: 0x5c5f77,
};

// Gruvbox: its dark and light forms, with orange for the accent.
const GRUVBOX_DARK: Colours = Colours {
    ground: 0x282828,
    surface: 0x3c3836,
    card: 0x32302f,
    selected: 0x3c3836,
    line: 0x504945ff,
    hover: 0xebdbb214,
    accent: 0xfe8019,
    text_primary: 0xebdbb2,
    text_secondary: 0xd5c4a1,
    text_faint: 0xbdae93,
};

const GRUVBOX_LIGHT: Colours = Colours {
    ground: 0xfbf1c7,
    surface: 0xf2e5bc,
    card: 0xf2e5bc,
    selected: 0xebdbb2,
    line: 0xd5c4a1ff,
    hover: 0x3c383614,
    accent: 0xaf3a03,
    text_primary: 0x3c3836,
    text_secondary: 0x504945,
    text_faint: 0x665c54,
};

/// The colours of one variant of a theme.
pub(crate) fn of(theme: Theme, variant: Variant) -> Palette {
    let colours = match (theme, variant) {
        (Theme::Cronus, Variant::Dark) => CRONUS_DARK,
        (Theme::Cronus, Variant::Light) => CRONUS_LIGHT,
        (Theme::Nord, Variant::Dark) => NORD_DARK,
        (Theme::Nord, Variant::Light) => NORD_LIGHT,
        (Theme::Catppuccin, Variant::Dark) => CATPPUCCIN_DARK,
        (Theme::Catppuccin, Variant::Light) => CATPPUCCIN_LIGHT,
        (Theme::Gruvbox, Variant::Dark) => GRUVBOX_DARK,
        (Theme::Gruvbox, Variant::Light) => GRUVBOX_LIGHT,
    };
    colours.palette()
}

#[cfg(test)]
mod tests {
    use gpui::rgb;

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
    fn the_neutral_theme_has_the_values_of_the_design() {
        let dark = of(Theme::Cronus, Variant::Dark);

        assert_eq!(channels(dark.ground), [0x0a, 0x0a, 0x0a]);
        assert_eq!(channels(dark.surface), [0x14, 0x14, 0x14]);
        assert_eq!(channels(dark.card), [0x11, 0x11, 0x11]);
        assert_eq!(channels(dark.selected), [0x1c, 0x1c, 0x1c]);
        assert_eq!(channels(dark.line), [0xff, 0xff, 0xff]);
        assert!((dark.line.a - 0.07).abs() < 0.005);
        assert_eq!(channels(dark.hover), [0xff, 0xff, 0xff]);
        assert!((dark.hover.a - 0.08).abs() < 0.005);
        assert_eq!(channels(dark.accent), [0xed, 0xed, 0xed]);
        assert_eq!(channels(dark.danger), [0xc4, 0x2b, 0x1c]);
        assert_eq!(channels(dark.text_primary), [0xed, 0xed, 0xed]);
        assert_eq!(channels(dark.text_secondary), [0xa1, 0xa1, 0xa1]);
        assert_eq!(channels(dark.text_faint), [0x80, 0x80, 0x80]);

        let light = of(Theme::Cronus, Variant::Light);

        assert_eq!(channels(light.ground), [0xff, 0xff, 0xff]);
        assert_eq!(channels(light.surface), [0xf5, 0xf5, 0xf5]);
        assert_eq!(channels(light.card), [0xfa, 0xfa, 0xfa]);
        assert_eq!(channels(light.selected), [0xec, 0xec, 0xec]);
        assert!((light.line.a - 0.09).abs() < 0.005);
        assert!((light.hover.a - 0.06).abs() < 0.005);
        assert_eq!(channels(light.text_primary), [0x17, 0x17, 0x17]);
        assert_eq!(channels(light.text_secondary), [0x5c, 0x5c, 0x5c]);
        assert_eq!(channels(light.text_faint), [0x6e, 0x6e, 0x6e]);
    }

    #[test]
    fn text_is_readable_in_every_theme() {
        assert!((contrast(rgb(0x000000), rgb(0xffffff)) - 21.0).abs() < 0.01);

        for theme in Theme::ALL {
            for variant in [Variant::Dark, Variant::Light] {
                let palette = of(theme, variant);
                let texts = [
                    palette.text_primary,
                    palette.text_secondary,
                    palette.text_faint,
                ];
                for text in texts {
                    for area in [palette.ground, palette.surface, palette.card] {
                        let ratio = contrast(text, area);
                        assert!(ratio >= 4.5, "{theme:?} {variant:?}: {ratio}");
                    }
                }
                let chosen = contrast(palette.text_primary, palette.selected);
                assert!(chosen >= 4.5, "{theme:?} {variant:?}: {chosen}");
                assert!(contrast(palette.on_danger, palette.danger) >= 4.5);
            }
        }
    }

    #[test]
    fn every_theme_has_a_ground_of_its_own_in_each_variant() {
        for variant in [Variant::Dark, Variant::Light] {
            let grounds: std::collections::BTreeSet<_> = Theme::ALL
                .map(|theme| channels(of(theme, variant).ground))
                .into_iter()
                .collect();
            assert_eq!(grounds.len(), Theme::ALL.len(), "{variant:?}");
        }
    }
}
