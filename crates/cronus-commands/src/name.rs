//! The names of commands.

use std::fmt;

/// A checked name: what the command acts on and what it does, joined by a full stop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandName {
    group: String,
    verb: String,
}

impl CommandName {
    /// The name in `text`, unless it is malformed.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let (group, verb) = text.split_once('.')?;
        (is_half(group) && is_half(verb)).then(|| Self {
            group: group.to_owned(),
            verb: verb.to_owned(),
        })
    }

    /// What the command acts on.
    pub fn group(&self) -> &str {
        &self.group
    }

    /// What the command does with it.
    pub fn verb(&self) -> &str {
        &self.verb
    }

    /// Whether this is the name in `text`.
    pub(crate) fn is(&self, text: &str) -> bool {
        text.split_once('.') == Some((&self.group, &self.verb))
    }
}

impl fmt::Display for CommandName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.group, self.verb)
    }
}

pub(crate) fn is_half(text: &str) -> bool {
    text.starts_with(|first: char| first.is_ascii_lowercase())
        && !text.ends_with('-')
        && text
            .bytes()
            .all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'-'))
}

#[cfg(test)]
mod tests {
    use super::CommandName;

    #[test]
    fn a_name_has_two_halves() {
        for (text, group, verb) in [
            ("settings.open", "settings", "open"),
            ("app.exit", "app", "exit"),
            ("window.toggle-full-screen", "window", "toggle-full-screen"),
            ("pane2.split", "pane2", "split"),
        ] {
            let name = CommandName::parse(text).unwrap();

            assert_eq!((name.group(), name.verb()), (group, verb));
            assert_eq!(name.to_string(), text);
            assert!(name.is(text));
        }
    }

    #[test]
    fn a_malformed_name_is_refused() {
        for text in [
            "",
            ".",
            "settings",
            "settings.",
            ".open",
            "Settings.open",
            "settings.open.now",
            "settings.open-",
            "settings.-open",
            "1st.open",
            "settings. open",
            "настройки.открыть",
        ] {
            assert_eq!(CommandName::parse(text), None, "{text:?}");
        }
    }
}
