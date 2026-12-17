//! The colours of every theme in both variants, each colour named by its use.
//!
//! `Cronus` is the neutral theme of the product. The others take their colours from their
//! published palettes; where a colour of a palette is too faint to be read, the nearest one of the
//! same palette that can be read stands in its place, or the colour itself, taken towards that of the
//! text as far as reading needs.

use gpui::{Rgba, rgb};

use crate::appearance::{Theme, Variant};

/// The colours of one variant of a theme.
///
/// Three opaque areas lie one over another, each a step farther from the ground towards the colour
/// of the text: lighter in a dark variant, darker in a light one. The shades of controls are that
/// text colour, thinned, so they step the same way over whichever area they lie on.
#[derive(Clone, Copy)]
pub(crate) struct Palette {
    /// The title strip, the content area and the status bar.
    pub(crate) ground: Rgba,
    /// A block of a page that holds related rows.
    pub(crate) card: Rgba,
    /// A menu or a panel that floats above the window.
    pub(crate) popup: Rgba,
    /// A field, a button or a tile at rest.
    pub(crate) control: Rgba,
    /// Under the control the pointer is on.
    pub(crate) hover: Rgba,
    /// Under what is chosen or open among several.
    pub(crate) selected: Rgba,
    /// Under that while it has the keyboard.
    pub(crate) selected_focus: Rgba,
    /// The edge of an area or a control, and a separator.
    pub(crate) line: Rgba,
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

// How much of the text colour each shade holds.
const CONTROL: f32 = 0.04;
const HOVER: f32 = 0.08;
const SELECTED: f32 = 0.12;
const SELECTED_FOCUS: f32 = 0.16;
const LINE: f32 = 0.09;

/// The colours a theme decides, as hexadecimal numbers.
struct Colours {
    ground: u32,
    card: u32,
    popup: u32,
    accent: u32,
    text_primary: u32,
    text_secondary: u32,
    text_faint: u32,
}

impl Colours {
    fn palette(self) -> Palette {
        let ink = |a| Rgba {
            a,
            ..rgb(self.text_primary)
        };
        Palette {
            ground: rgb(self.ground),
            card: rgb(self.card),
            popup: rgb(self.popup),
            control: ink(CONTROL),
            hover: ink(HOVER),
            selected: ink(SELECTED),
            selected_focus: ink(SELECTED_FOCUS),
            line: ink(LINE),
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
    card: 0x111111,
    popup: 0x181818,
    accent: 0xededed,
    text_primary: 0xededed,
    text_secondary: 0xa1a1a1,
    text_faint: 0x8a8a8a,
};

const CRONUS_LIGHT: Colours = Colours {
    ground: 0xffffff,
    card: 0xfafafa,
    popup: 0xf5f5f5,
    accent: 0x171717,
    text_primary: 0x171717,
    text_secondary: 0x5c5c5c,
    text_faint: 0x666666,
};

// Nord: Polar Night for the dark ground, Snow Storm for the light one, Frost for the accent.
const NORD_DARK: Colours = Colours {
    ground: 0x2e3440,
    card: 0x3b4252,
    popup: 0x434c5e,
    accent: 0x88c0d0,
    text_primary: 0xeceff4,
    text_secondary: 0xd8dee9,
    text_faint: 0xd8dee9,
};

const NORD_LIGHT: Colours = Colours {
    ground: 0xeceff4,
    card: 0xe5e9f0,
    popup: 0xd8dee9,
    accent: 0x5e81ac,
    text_primary: 0x2e3440,
    text_secondary: 0x434c5e,
    text_faint: 0x4c566a,
};

// Catppuccin: Mocha and Latte, with mauve for the accent.
const CATPPUCCIN_DARK: Colours = Colours {
    ground: 0x181825,
    card: 0x1e1e2e,
    popup: 0x313244,
    accent: 0xcba6f7,
    text_primary: 0xcdd6f4,
    text_secondary: 0xbac2de,
    text_faint: 0xa6adc8,
};

const CATPPUCCIN_LIGHT: Colours = Colours {
    ground: 0xeff1f5,
    card: 0xe6e9ef,
    popup: 0xdce0e8,
    accent: 0x8839ef,
    text_primary: 0x4c4f69,
    // Subtext 1, taken towards the text: Latte has nothing between the two, and on a chosen row of
    // a popup it alone is too faint.
    text_secondary: 0x575a73,
    text_faint: 0x5c5f77,
};

// Gruvbox: its dark and light forms, with orange for the accent.
const GRUVBOX_DARK: Colours = Colours {
    ground: 0x282828,
    card: 0x32302f,
    popup: 0x3c3836,
    accent: 0xfe8019,
    text_primary: 0xebdbb2,
    text_secondary: 0xd5c4a1,
    text_faint: 0xbdae93,
};

const GRUVBOX_LIGHT: Colours = Colours {
    ground: 0xfbf1c7,
    card: 0xf2e5bc,
    popup: 0xebdbb2,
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

    /// The colour that is seen where a shade lies over an opaque area.
    fn over(area: Rgba, shade: Rgba) -> Rgba {
        let mix = |below: f32, above: f32| below + (above - below) * shade.a;
        Rgba {
            r: mix(area.r, shade.r),
            g: mix(area.g, shade.g),
            b: mix(area.b, shade.b),
            a: 1.0,
        }
    }

    fn every_palette() -> impl Iterator<Item = (Theme, Variant, Palette)> {
        Theme::ALL.into_iter().flat_map(|theme| {
            [Variant::Dark, Variant::Light].map(|variant| (theme, variant, of(theme, variant)))
        })
    }

    #[test]
    fn the_neutral_theme_has_the_values_of_the_design() {
        let dark = of(Theme::Cronus, Variant::Dark);

        assert_eq!(channels(dark.ground), [0x0a, 0x0a, 0x0a]);
        assert_eq!(channels(dark.card), [0x11, 0x11, 0x11]);
        assert_eq!(channels(dark.popup), [0x18, 0x18, 0x18]);
        assert_eq!(channels(dark.accent), [0xed, 0xed, 0xed]);
        assert_eq!(channels(dark.danger), [0xc4, 0x2b, 0x1c]);
        assert_eq!(channels(dark.text_primary), [0xed, 0xed, 0xed]);
        assert_eq!(channels(dark.text_secondary), [0xa1, 0xa1, 0xa1]);
        assert_eq!(channels(dark.text_faint), [0x8a, 0x8a, 0x8a]);

        let light = of(Theme::Cronus, Variant::Light);

        assert_eq!(channels(light.ground), [0xff, 0xff, 0xff]);
        assert_eq!(channels(light.card), [0xfa, 0xfa, 0xfa]);
        assert_eq!(channels(light.popup), [0xf5, 0xf5, 0xf5]);
        assert_eq!(channels(light.text_primary), [0x17, 0x17, 0x17]);
        assert_eq!(channels(light.text_secondary), [0x5c, 0x5c, 0x5c]);
        assert_eq!(channels(light.text_faint), [0x66, 0x66, 0x66]);
    }

    #[test]
    fn every_step_goes_from_the_ground_towards_the_text() {
        for (theme, variant, palette) in every_palette() {
            let shades = [
                palette.control,
                palette.hover,
                palette.selected,
                palette.selected_focus,
            ];
            assert_eq!(shades.map(|shade| shade.a), [0.04, 0.08, 0.12, 0.16]);
            for shade in shades {
                assert_eq!(channels(shade), channels(palette.text_primary));
            }

            let areas = [palette.ground, palette.card, palette.popup];
            let mut ladders = vec![areas.map(luminance).to_vec()];
            for area in areas {
                let mut steps = vec![luminance(area)];
                steps.extend(shades.map(|shade| luminance(over(area, shade))));
                ladders.push(steps);
            }
            for steps in ladders {
                let rises = steps.is_sorted_by(|below, above| below < above);
                let falls = steps.is_sorted_by(|below, above| below > above);
                let right = match variant {
                    Variant::Dark => rises,
                    Variant::Light => falls,
                };
                assert!(right, "{theme:?} {variant:?}: {steps:?}");
            }
        }
    }

    #[test]
    fn text_is_readable_in_every_theme() {
        assert!((contrast(rgb(0x000000), rgb(0xffffff)) - 21.0).abs() < 0.01);

        for (theme, variant, palette) in every_palette() {
            let check = |text, under| {
                let ratio = contrast(text, under);
                assert!(ratio >= 4.5, "{theme:?} {variant:?}: {ratio}");
            };
            let Palette {
                text_primary,
                text_secondary,
                text_faint,
                ..
            } = palette;

            for area in [palette.ground, palette.card, palette.popup] {
                for text in [text_primary, text_secondary, text_faint] {
                    check(text, area);
                }
                for shade in [palette.hover, palette.selected, palette.selected_focus] {
                    check(text_primary, over(area, shade));
                }
            }
            for area in [palette.ground, palette.card, palette.popup] {
                check(text_secondary, over(area, palette.hover));
            }
            for area in [palette.ground, palette.card] {
                check(text_faint, over(area, palette.control));
            }
            check(palette.on_danger, palette.danger);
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
