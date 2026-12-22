//! The keys that reach a command.

use std::fmt;

/// What the keys of the United States keyboard type without Shift, letters and digits aside. A key is
/// named by it whatever the layout in use types.
const PUNCTUATION: &str = "`-=[]\\;',./";

/// The keys that move, named as GPUI names them. In a text they move the caret, alone and with Ctrl
/// or Shift, so only Alt makes a combination of them.
const ARROWS: [&str; 4] = ["left", "right", "up", "down"];

/// One combination of keys. Two spellings of the same one are equal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Keys {
    ctrl: bool,
    alt: bool,
    shift: bool,
    key: String,
}

/// Why a combination cannot reach a command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unusable {
    /// It names no combination.
    Unreadable,
    /// The person needs it to type.
    Typing,
}

impl Keys {
    /// Reads `ctrl-shift-p`: the modifiers, once each and in any order, then the key.
    pub(crate) fn parse(text: &str) -> Result<Self, Unusable> {
        let mut keys = Self {
            ctrl: false,
            alt: false,
            shift: false,
            key: String::new(),
        };
        let mut rest = text;
        while let Some((held, after)) = [
            (&mut keys.ctrl, "ctrl-"),
            (&mut keys.alt, "alt-"),
            (&mut keys.shift, "shift-"),
        ]
        .into_iter()
        .find_map(|(held, name)| Some((held, rest.strip_prefix(name)?)))
        {
            if std::mem::replace(held, true) {
                return Err(Unusable::Unreadable);
            }
            rest = after;
        }

        let (function, arrow) = (is_function_key(rest), ARROWS.contains(&rest));
        if !function && !arrow && !is_typed_key(rest) {
            return Err(Unusable::Unreadable);
        }
        if (arrow && !keys.alt) || (!function && !keys.ctrl && !keys.alt) {
            return Err(Unusable::Typing);
        }
        rest.clone_into(&mut keys.key);
        Ok(keys)
    }

    /// The combination in the form it was read from, the modifiers in one order.
    pub fn binding(&self) -> String {
        self.joined(["ctrl", "alt", "shift"], "-", &self.key)
    }

    fn joined(&self, names: [&str; 3], between: &str, key: &str) -> String {
        let held = [self.ctrl, self.alt, self.shift];
        let mut text = String::new();
        for (name, _) in names.iter().zip(held).filter(|(_, held)| *held) {
            text.push_str(name);
            text.push_str(between);
        }
        text + key
    }
}

/// As the person reads it, `Ctrl+Shift+P`.
impl fmt::Display for Keys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let key = if ARROWS.contains(&self.key.as_str()) {
            self.key[..1].to_ascii_uppercase() + &self.key[1..]
        } else {
            self.key.to_ascii_uppercase()
        };
        f.write_str(&self.joined(["Ctrl", "Alt", "Shift"], "+", &key))
    }
}

/// F1 to F24.
fn is_function_key(key: &str) -> bool {
    key.strip_prefix('f')
        .filter(|number| !number.starts_with(['0', '+']))
        .and_then(|number| number.parse::<u8>().ok())
        .is_some_and(|number| (1..=24).contains(&number))
}

fn is_typed_key(key: &str) -> bool {
    let mut characters = key.chars();
    characters.next().is_some_and(|character| {
        character.is_ascii_lowercase()
            || character.is_ascii_digit()
            || PUNCTUATION.contains(character)
    }) && characters.next().is_none()
}

#[cfg(test)]
mod tests {
    use super::{Keys, Unusable};

    #[test]
    fn a_combination_is_shown_as_the_person_writes_it() {
        for (text, shown) in [
            ("ctrl-,", "Ctrl+,"),
            ("ctrl--", "Ctrl+-"),
            ("ctrl-alt-i", "Ctrl+Alt+I"),
            ("alt-f", "Alt+F"),
            ("f1", "F1"),
            ("f11", "F11"),
            ("shift-f24", "Shift+F24"),
            ("alt-left", "Alt+Left"),
            ("ctrl-alt-down", "Ctrl+Alt+Down"),
        ] {
            let keys = Keys::parse(text).unwrap();

            assert_eq!(keys.to_string(), shown);
            assert_eq!(keys.binding(), text);
        }
    }

    #[test]
    fn two_spellings_of_one_combination_are_equal() {
        let keys = Keys::parse("shift-ctrl-p").unwrap();

        assert_eq!(Ok(&keys), Keys::parse("ctrl-shift-p").as_ref());
        assert_eq!(keys.to_string(), "Ctrl+Shift+P");
        assert_eq!(keys.binding(), "ctrl-shift-p");
    }

    #[test]
    fn what_typing_needs_is_not_taken() {
        for text in [
            "a",
            "shift-a",
            "1",
            "-",
            "shift-/",
            "left",
            "ctrl-left",
            "ctrl-shift-right",
        ] {
            assert_eq!(Keys::parse(text), Err(Unusable::Typing), "{text:?}");
        }
    }

    #[test]
    fn what_names_no_combination_is_refused() {
        for text in [
            "",
            "ctrl",
            "ctrl-",
            "ctrl-ctrl-a",
            "ctrl-shift-ctrl-a",
            "ctrl-ab",
            "ctrl-A",
            "ctrl-?",
            "ctrl-б",
            "ctrl- ",
            "Ctrl-a",
            "f0",
            "f01",
            "f25",
            "f+1",
            "win-a",
        ] {
            assert_eq!(Keys::parse(text), Err(Unusable::Unreadable), "{text:?}");
        }
    }
}
