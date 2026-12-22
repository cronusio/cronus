//! How the person chose the application to look: the colour scheme, dark or light, and the theme,
//! the family of colours it is drawn from.

use gpui::{App, BorrowAppContext as _, Global, WindowAppearance};

pub(crate) use cronus_core::{ColorScheme, Theme};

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

/// The variant a colour scheme gives while the operating system is in the variant `system`.
fn resolve(scheme: ColorScheme, system: Variant) -> Variant {
    match scheme {
        ColorScheme::System => system,
        ColorScheme::Dark => Variant::Dark,
        ColorScheme::Light => Variant::Light,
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
            resolve(setting.scheme, setting.system)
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

    use super::{ColorScheme, Variant, choose_color_scheme, follow_system, resolve, variant};

    #[test]
    fn each_choice_gives_its_variant_under_either_system() {
        for system in [Variant::Dark, Variant::Light] {
            assert_eq!(resolve(ColorScheme::System, system), system);
            assert_eq!(resolve(ColorScheme::Dark, system), Variant::Dark);
            assert_eq!(resolve(ColorScheme::Light, system), Variant::Light);
        }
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
