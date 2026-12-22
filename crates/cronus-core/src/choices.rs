//! What a person chooses for the whole of Cronus: its language, its colour scheme and its theme.

use cronus_commands::{Shown, Title, Value};

/// The same words in every language.
const fn same(name: &'static str) -> Title<'static> {
    Title {
        english: name,
        russian: name,
    }
}

/// The language of Cronus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LanguageChoice {
    /// The language of the operating system, or English when Cronus does not speak it.
    #[default]
    System,
    English,
    Russian,
}

impl LanguageChoice {
    pub const ALL: [Self; 3] = [Self::System, Self::English, Self::Russian];

    /// How the choice is written in the settings file.
    pub const fn code(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::English => "en",
            Self::Russian => "ru",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|choice| choice.code() == code)
    }

    /// Each language is named in itself, so that a person finds their own whatever is in use.
    pub const fn title(self) -> Title<'static> {
        match self {
            Self::System => Title {
                english: "System",
                russian: "Системный",
            },
            Self::English => same("English"),
            Self::Russian => same("Русский"),
        }
    }

    pub(crate) const fn value(self) -> Value<'static> {
        Value {
            code: self.code(),
            title: self.title(),
        }
    }

    /// The language this choice gives on a system whose locale has the name `system`.
    pub fn resolve(self, system: Option<&str>) -> Shown {
        match self {
            Self::English => Shown::English,
            Self::Russian => Shown::Russian,
            Self::System => {
                let code = system.and_then(|name| name.split(['-', '_']).next());
                if code.is_some_and(|code| code.eq_ignore_ascii_case("ru")) {
                    Shown::Russian
                } else {
                    Shown::English
                }
            }
        }
    }
}

/// Whether the interface is dark or light.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorScheme {
    /// Dark or light as the operating system is.
    #[default]
    System,
    Dark,
    Light,
}

impl ColorScheme {
    pub const ALL: [Self; 3] = [Self::System, Self::Dark, Self::Light];

    /// How the choice is written in the settings file.
    pub const fn code(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|choice| choice.code() == code)
    }

    pub const fn title(self) -> Title<'static> {
        match self {
            Self::System => Title {
                english: "System",
                russian: "Системная",
            },
            Self::Dark => Title {
                english: "Dark",
                russian: "Тёмная",
            },
            Self::Light => Title {
                english: "Light",
                russian: "Светлая",
            },
        }
    }

    pub(crate) const fn value(self) -> Value<'static> {
        Value {
            code: self.code(),
            title: self.title(),
        }
    }
}

/// A family of colours with a dark and a light variant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    /// The neutral one of the product.
    #[default]
    Cronus,
    Nord,
    Catppuccin,
    Gruvbox,
}

impl Theme {
    pub const ALL: [Self; 4] = [Self::Cronus, Self::Nord, Self::Catppuccin, Self::Gruvbox];

    /// How the choice is written in the settings file.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Cronus => "cronus",
            Self::Nord => "nord",
            Self::Catppuccin => "catppuccin",
            Self::Gruvbox => "gruvbox",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|theme| theme.code() == code)
    }

    /// The name of the theme, the same in every language.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Cronus => "Cronus",
            Self::Nord => "Nord",
            Self::Catppuccin => "Catppuccin",
            Self::Gruvbox => "Gruvbox",
        }
    }

    pub(crate) const fn value(self) -> Value<'static> {
        Value {
            code: self.code(),
            title: same(self.name()),
        }
    }
}

#[cfg(test)]
mod tests {
    use cronus_commands::Shown;

    use super::{ColorScheme, LanguageChoice, Theme};

    #[test]
    fn every_choice_is_found_by_its_code() {
        for choice in LanguageChoice::ALL {
            assert_eq!(LanguageChoice::from_code(choice.code()), Some(choice));
        }
        for scheme in ColorScheme::ALL {
            assert_eq!(ColorScheme::from_code(scheme.code()), Some(scheme));
        }
        for theme in Theme::ALL {
            assert_eq!(Theme::from_code(theme.code()), Some(theme));
        }
        assert_eq!(Theme::from_code("Nord"), None);
    }

    #[test]
    fn the_system_decides_only_when_it_is_asked() {
        for (choice, system, language) in [
            (LanguageChoice::System, Some("ru-RU"), Shown::Russian),
            (LanguageChoice::System, Some("RU_ru"), Shown::Russian),
            (LanguageChoice::System, Some("de-DE"), Shown::English),
            (LanguageChoice::System, Some("run"), Shown::English),
            (LanguageChoice::System, None, Shown::English),
            (LanguageChoice::English, Some("ru-RU"), Shown::English),
            (LanguageChoice::Russian, Some("en-US"), Shown::Russian),
        ] {
            assert_eq!(choice.resolve(system), language, "{choice:?} {system:?}");
        }
    }
}
