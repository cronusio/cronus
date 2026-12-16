//! How the person chose the application to look: the colour scheme, dark or light, and the theme,
//! the family of colours it is drawn from.

use gpui::{App, BorrowAppContext as _, Global, WindowAppearance};

use crate::language::Text;

/// Whether the interface is dark or light.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ColorScheme {
    /// Dark or light as the operating system is.
    #[default]
    System,
    Dark,
    Light,
}

impl ColorScheme {
    pub(crate) const ALL: [Self; 3] = [Self::System, Self::Dark, Self::Light];

    /// How the choice is written in the settings file.
    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    pub(crate) fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|choice| choice.code() == code)
    }

    /// What the choice is called on the settings page.
    pub(crate) fn name(self) -> Text {
        match self {
            Self::System => Text::SystemScheme,
            Self::Dark => Text::DarkScheme,
            Self::Light => Text::LightScheme,
        }
    }

    /// The variant this choice gives while the operating system is in the variant `system`.
    fn resolve(self, system: Variant) -> Variant {
        match self {
            Self::System => system,
            Self::Dark => Variant::Dark,
            Self::Light => Variant::Light,
        }
    }
}

/// A family of colours with a dark and a light variant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Theme {
    /// The neutral one of the product.
    #[default]
    Cronus,
    Nord,
    Catppuccin,
    Gruvbox,
}

impl Theme {
    pub(crate) const ALL: [Self; 4] = [Self::Cronus, Self::Nord, Self::Catppuccin, Self::Gruvbox];

    /// How the choice is written in the settings file.
    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::Cronus => "cronus",
            Self::Nord => "nord",
            Self::Catppuccin => "catppuccin",
            Self::Gruvbox => "gruvbox",
        }
    }

    pub(crate) fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|theme| theme.code() == code)
    }

    /// The name of the theme, the same in every language.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Cronus => "Cronus",
            Self::Nord => "Nord",
            Self::Catppuccin => "Catppuccin",
            Self::Gruvbox => "Gruvbox",
        }
    }
}

/// One of the two sets of colours of a theme.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Variant {
    #[default]
    Dark,
    Light,
}

impl From<WindowAppearance> for Variant {
    fn from(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::Dark,
            WindowAppearance::Light | WindowAppearance::VibrantLight => Self::Light,
        }
    }
}

/// The appearance of the running application.
#[derive(Default)]
struct AppearanceSetting {
    scheme: ColorScheme,
    theme: Theme,
    /// The variant the operating system is in, as far as a window has told.
    system: Variant,
}

impl Global for AppearanceSetting {}

/// Calls `changed` whenever the choice of colours, or the variant of the system, changes.
pub(crate) fn observe(cx: &mut App, changed: fn(&mut App)) {
    cx.observe_global::<AppearanceSetting>(changed).detach();
}

/// The colour scheme in force.
pub(crate) fn color_scheme(cx: &App) -> ColorScheme {
    cx.try_global::<AppearanceSetting>()
        .map_or_else(ColorScheme::default, |setting| setting.scheme)
}

/// The theme in force.
pub(crate) fn theme(cx: &App) -> Theme {
    cx.try_global::<AppearanceSetting>()
        .map_or_else(Theme::default, |setting| setting.theme)
}

/// The variant the windows are drawn in. Dark until something says otherwise.
pub(crate) fn variant(cx: &App) -> Variant {
    cx.try_global::<AppearanceSetting>()
        .map_or_else(Variant::default, |setting| {
            setting.scheme.resolve(setting.system)
        })
}

pub(crate) fn choose_color_scheme(cx: &mut App, scheme: ColorScheme) {
    change(cx, |setting| setting.scheme = scheme);
}

pub(crate) fn choose_theme(cx: &mut App, theme: Theme) {
    change(cx, |setting| setting.theme = theme);
}

/// Takes note of the variant of the operating system, at the start and when it changes.
pub(crate) fn follow_system(cx: &mut App, system: WindowAppearance) {
    change(cx, |setting| setting.system = system.into());
}

/// Changes the appearance and draws every window again in it.
fn change(cx: &mut App, change: impl FnOnce(&mut AppearanceSetting)) {
    cx.default_global::<AppearanceSetting>();
    cx.update_global::<AppearanceSetting, _>(|setting, _| change(setting));
    cx.refresh_windows();
}

#[cfg(test)]
mod tests {
    use gpui::{TestAppContext, WindowAppearance};

    use super::{ColorScheme, Theme, Variant, choose_color_scheme, follow_system, variant};

    #[test]
    fn each_choice_gives_its_variant_under_either_system() {
        for system in [Variant::Dark, Variant::Light] {
            assert_eq!(ColorScheme::System.resolve(system), system);
            assert_eq!(ColorScheme::Dark.resolve(system), Variant::Dark);
            assert_eq!(ColorScheme::Light.resolve(system), Variant::Light);
        }
    }

    #[test]
    fn every_choice_is_read_back_from_its_code() {
        for scheme in ColorScheme::ALL {
            assert_eq!(ColorScheme::from_code(scheme.code()), Some(scheme));
        }
        for theme in Theme::ALL {
            assert_eq!(Theme::from_code(theme.code()), Some(theme));
        }
        assert_eq!(ColorScheme::from_code("sepia"), None);
        assert_eq!(Theme::from_code("solarized"), None);
    }

    #[gpui::test]
    fn the_system_choice_follows_a_change_of_the_system(cx: &mut TestAppContext) {
        cx.update(|cx| {
            assert_eq!(variant(cx), Variant::Dark);

            follow_system(cx, WindowAppearance::Light);
            assert_eq!(variant(cx), Variant::Light);
            follow_system(cx, WindowAppearance::VibrantDark);
            assert_eq!(variant(cx), Variant::Dark);

            choose_color_scheme(cx, ColorScheme::Light);
            follow_system(cx, WindowAppearance::Dark);
            assert_eq!(variant(cx), Variant::Light);
        });
    }
}
