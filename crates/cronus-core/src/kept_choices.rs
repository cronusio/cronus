//! What a person chose for the whole of Cronus, as it stands in the file of the settings. The file
//! holds more than this; whoever writes it leaves the rest as it is.

use std::path::PathBuf;

use serde_json::{Map, Value};

use crate::kept_file;
use crate::{ColorScheme, LanguageChoice, Theme};

const LANGUAGE: &str = "language";
const COLOR_SCHEME: &str = "appearance";
const THEME: &str = "theme";

/// Where the file lives, or nothing when the system names no place for application data.
pub fn default_path() -> Option<PathBuf> {
    kept_file::place("settings.json")
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Choices {
    pub language: LanguageChoice,
    pub color_scheme: ColorScheme,
    pub theme: Theme,
}

impl Choices {
    /// The choices of the file. One that it does not name or that is not known is the default.
    pub fn of(stored: &Map<String, Value>) -> Self {
        Self {
            language: kept(stored, LANGUAGE, LanguageChoice::from_code),
            color_scheme: kept(stored, COLOR_SCHEME, ColorScheme::from_code),
            theme: kept(stored, THEME, Theme::from_code),
        }
    }

    pub fn put_into(self, stored: &mut Map<String, Value>) {
        stored.insert(LANGUAGE.into(), self.language.code().into());
        stored.insert(COLOR_SCHEME.into(), self.color_scheme.code().into());
        stored.insert(THEME.into(), self.theme.code().into());
    }
}

/// One choice of the file, or its default when the file names none or one that is not known.
fn kept<T: Default>(
    stored: &Map<String, Value>,
    key: &str,
    from_code: impl Fn(&str) -> Option<T>,
) -> T {
    let Some(value) = stored.get(key) else {
        return T::default();
    };
    value.as_str().and_then(from_code).unwrap_or_else(|| {
        tracing::warn!(key, "a kept choice is not known; using the default");
        T::default()
    })
}

#[cfg(test)]
mod tests {
    use serde_json::{Map, json};

    use super::Choices;
    use crate::{ColorScheme, LanguageChoice, Theme};

    #[test]
    fn the_choices_come_back_and_what_else_is_there_stays() {
        let choices = Choices {
            language: LanguageChoice::Russian,
            color_scheme: ColorScheme::Light,
            theme: Theme::Gruvbox,
        };
        let mut stored = Map::new();
        stored.insert("accent".into(), json!("teal"));

        choices.put_into(&mut stored);

        assert_eq!(Choices::of(&stored), choices);
        assert_eq!(stored.get("accent"), Some(&json!("teal")));
    }

    #[test]
    fn what_is_missing_or_not_known_is_the_default() {
        let mut stored = Map::new();
        assert_eq!(Choices::of(&stored), Choices::default());
        stored.insert("theme".into(), json!("plaid"));
        stored.insert("language".into(), json!(7));
        assert_eq!(Choices::of(&stored), Choices::default());
    }
}
