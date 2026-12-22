//! Finding commands by a text.

use crate::{Command, Registry, Title};

/// The language whose titles the person sees.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    English,
    Russian,
}

impl<'a> Title<'a> {
    /// The title in the language shown.
    pub fn shown(self, shown: Shown) -> &'a str {
        match shown {
            Shown::English => self.english,
            Shown::Russian => self.russian,
        }
    }

    /// The title in the other language.
    fn hidden(self, shown: Shown) -> &'a str {
        match shown {
            Shown::English => self.russian,
            Shown::Russian => self.english,
        }
    }
}

/// A command that a text finds.
#[derive(Debug)]
pub struct Found<'a, H> {
    pub command: &'a Command<H>,
    /// What it was found by, when that is neither the title shown nor the combination.
    pub by: Option<String>,
}

/// How well a command fits, the best first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Fit {
    TitleBegins,
    TitleWords,
    OtherWords,
    Inside,
}

/// The characters of the same keys, without Shift, in the Latin and in the Russian layout.
const LATIN: &str = "`qwertyuiop[]asdfghjkl;'zxcvbnm,.";
const RUSSIAN: &str = "ёйцукенгшщзхъфывапролджэячсмитьбю";

impl<H> Registry<H> {
    /// The commands that `text` finds, best first; those that fit equally stay in the order of the
    /// list. Every word of the text has to be found. When nothing is, the text is read as typed in
    /// the other keyboard layout.
    pub fn find(&self, text: &str, shown: Shown) -> Vec<Found<'_, H>> {
        let found = self.read(text, shown);
        if found.is_empty() {
            self.read(&in_other_layout(text), shown)
        } else {
            found
        }
    }

    fn read(&self, text: &str, shown: Shown) -> Vec<Found<'_, H>> {
        let text = fold(text);
        let words: Vec<&str> = parts(&text).collect();
        let mut found: Vec<_> = self
            .iter()
            .filter_map(|command| {
                let (fit, by) = fit(command, text.trim(), &words, shown)?;
                Some((fit, Found { command, by }))
            })
            .collect();
        // Keeps the order of those that are equal.
        found.sort_by_key(|(fit, _)| *fit);
        found.into_iter().map(|(_, found)| found).collect()
    }
}

/// How well the command fits the folded text with these words, and by what, or none when a word is
/// nowhere in it.
fn fit<H>(
    command: &Command<H>,
    text: &str,
    words: &[&str],
    shown: Shown,
) -> Option<(Fit, Option<String>)> {
    let title = fold(command.title().shown(shown));
    if title.starts_with(text) {
        return Some((Fit::TitleBegins, None));
    }
    if words.iter().all(|word| begins_a_word(&title, word)) {
        return Some((Fit::TitleWords, None));
    }

    let keys = command.keys().map(|keys| fold(&keys.to_string()));
    let is_key = |word: &str| {
        let mut keys = keys.iter().flat_map(|keys| parts(keys));
        keys.any(|key| key == word)
    };
    let name = command.name().to_string();
    let others: Vec<(&str, String)> = [command.title().hidden(shown)]
        .into_iter()
        .chain(command.words())
        .chain(
            command
                .values()
                .flat_map(|value| [value.title.shown(shown), value.title.hidden(shown)]),
        )
        .chain([name.as_str()])
        .map(|other| (other, fold(other)))
        .collect();

    let mut fit = Fit::OtherWords;
    let mut by = None;
    for word in words {
        let beginning = others.iter().find(|(_, other)| begins_a_word(other, word));
        let inside = || others.iter().find(|(_, other)| other.contains(word));
        let key = is_key(word);
        let seen = key || title.contains(word);
        if !key && !begins_a_word(&title, word) && beginning.is_none() {
            fit = Fit::Inside;
        }
        if !seen {
            let (other, _) = beginning.or_else(inside)?;
            by.get_or_insert_with(|| (*other).to_owned());
        }
    }
    Some((fit, by))
}

/// The words of a text, which spaces and `+` part.
fn parts(text: &str) -> impl Iterator<Item = &str> {
    text.split(|part: char| part.is_whitespace() || part == '+')
        .filter(|word| !word.is_empty())
}

/// The text as it is compared: without capitals, and with `ё` as `е`.
fn fold(text: &str) -> String {
    text.to_lowercase().replace('ё', "е")
}

/// Whether `word` stands in `text` where a word of it begins.
fn begins_a_word(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(at, _)| {
        let before = text.get(..at).and_then(|before| before.chars().next_back());
        !before.is_some_and(char::is_alphanumeric)
    })
}

/// The text that the same keys type in the other layout.
fn in_other_layout(text: &str) -> String {
    let other = |typed: char| {
        LATIN
            .chars()
            .zip(RUSSIAN.chars())
            .find_map(|(latin, russian)| match typed {
                _ if typed == latin => Some(russian),
                _ if typed == russian => Some(latin),
                _ => None,
            })
    };
    text.to_lowercase()
        .chars()
        .map(|typed| other(typed).unwrap_or(typed))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{LATIN, RUSSIAN, Shown};
    use crate::{Change, Declaration, Reach, Registry, Takes, Title, Value};

    const fn declared(
        name: &'static str,
        english: &'static str,
        russian: &'static str,
        words: &'static [&'static str],
        keys: Option<&'static str>,
    ) -> Declaration<'static> {
        Declaration {
            name,
            title: Title { english, russian },
            words,
            takes: Takes::Nothing,
            change: Change::View,
            reach: Reach::Device,
            keys,
        }
    }

    fn list() -> Registry<()> {
        let mut registry = Registry::default();
        let set = [
            declared(
                "settings.open",
                "Settings",
                "Настройки",
                &["параметры"],
                Some("ctrl-,"),
            ),
            declared("app.exit", "Exit", "Выход", &["quit"], Some("ctrl-q")),
            declared(
                "window.toggle-full-screen",
                "Toggle Full Screen",
                "Во весь экран",
                &["fullscreen", "полный экран"],
                Some("f11"),
            ),
        ];
        registry
            .register("cronus", set.map(|one| (one, ())))
            .unwrap();
        registry
    }

    /// The names a text finds in the list, each with what it was found by.
    fn found(text: &str, shown: Shown) -> Vec<(String, Option<String>)> {
        let list = list();
        let found = list.find(text, shown).into_iter();
        found
            .map(|found| (found.command.name().to_string(), found.by))
            .collect()
    }

    #[test]
    fn a_command_is_found_by_everything_it_is_called() {
        for (text, by) in [
            ("экран во", None),
            ("ВЕСЬ", None),
            ("f11", None),
            ("полн", Some("полный экран")),
            ("screen", Some("Toggle Full Screen")),
            ("full screen", Some("Toggle Full Screen")),
            ("fullscr", Some("fullscreen")),
            ("window.tog", Some("window.toggle-full-screen")),
            // Inside a word.
            ("кран", None),
            ("creen", Some("Toggle Full Screen")),
            // Typed in the other layout.
            ("gjky", Some("полный экран")),
            ("'rhfy", None),
        ] {
            let name = "window.toggle-full-screen".to_owned();
            let expected = [(name, by.map(str::to_owned))];
            assert_eq!(found(text, Shown::Russian), expected, "{text}");
        }
    }

    #[test]
    fn the_keys_count_whole() {
        for text in ["ctrl+q", "Ctrl Q", "q", "quit"] {
            assert_eq!(found(text, Shown::English)[0].0, "app.exit", "{text}");
        }
        assert_eq!(found("ctrl+,", Shown::English).len(), 1);
        // A part of the name of a key finds nothing by it.
        assert_eq!(found("ctr", Shown::English), []);
    }

    #[test]
    fn the_language_shown_decides_what_needs_telling() {
        assert_eq!(found("screen", Shown::English)[0].1, None);
        let by = found("экран", Shown::English).remove(0).1;
        assert_eq!(by.as_deref(), Some("Во весь экран"));
    }

    #[test]
    fn what_is_nowhere_finds_nothing() {
        for text in ["нгыя", "zzz", "full banana"] {
            assert_eq!(found(text, Shown::Russian), [], "{text}");
        }
    }

    #[test]
    fn a_text_without_words_finds_everything_in_order() {
        for text in ["", "  ", "+"] {
            let names: Vec<_> = found(text, Shown::English)
                .into_iter()
                .map(|(name, _)| name)
                .collect();
            assert_eq!(
                names,
                ["settings.open", "app.exit", "window.toggle-full-screen"],
                "{text:?}"
            );
        }
    }

    #[test]
    fn what_fits_better_comes_first() {
        let mut registry = Registry::default();
        let set = [
            declared("a.inside", "Reopen", "А", &[], None),
            declared("b.other", "B", "Б", &["open"], None),
            declared("c.word", "Now Open", "В", &[], None),
            declared("d.begins", "Open File", "Г", &[], None),
            declared("e.begins", "Open Tab", "Д", &[], None),
        ];
        registry.register("test", set.map(|one| (one, ()))).unwrap();

        let names: Vec<_> = registry
            .find("open", Shown::English)
            .iter()
            .map(|found| found.command.name().to_string())
            .collect();

        assert_eq!(
            names,
            ["d.begins", "e.begins", "c.word", "b.other", "a.inside"]
        );
    }

    #[test]
    fn yo_is_equal_to_ye() {
        let mut registry = Registry::default();
        let set = [(declared("go.forward", "Forward", "Вперёд", &[], None), ())];
        registry.register("test", set).unwrap();

        for text in ["вперед", "вперёд", "ВПЕРЁД", "dgth`l"] {
            assert_eq!(registry.find(text, Shown::Russian).len(), 1, "{text}");
        }
    }

    #[test]
    fn a_command_is_found_by_the_titles_of_its_values() {
        const NIGHT: Title<'static> = Title {
            english: "Night",
            russian: "Ночь",
        };
        let mut command = declared("theme.choose", "Choose Theme", "Выбрать тему", &[], None);
        command.takes = Takes::OneOf(&[Value {
            code: "n1",
            title: NIGHT,
        }]);
        let mut registry = Registry::default();
        registry.register("test", [(command, ())]).unwrap();

        for (text, by) in [("nig", "Night"), ("ноч", "Ночь")] {
            let found = registry.find(text, Shown::English);
            assert_eq!(found[0].by.as_deref(), Some(by), "{text}");
        }
        // The code is not something a person reads.
        assert!(registry.find("n1", Shown::English).is_empty());
    }

    #[test]
    fn the_two_layouts_have_the_same_keys() {
        assert_eq!(LATIN.chars().count(), RUSSIAN.chars().count());
    }
}
