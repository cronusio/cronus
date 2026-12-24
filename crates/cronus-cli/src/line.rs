//! Reading the line that was typed: which command it asks for and with what.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use cronus_commands::{Command, Registry, Shown};
use cronus_core::kept_choices::Choices;
use cronus_core::{OFFERS, kept_file, places};

use crate::answer::{Answer, say};
use crate::carried_out;

/// Where the files are that the commands read and change.
#[derive(Clone, Debug, Default)]
pub(crate) struct Places {
    pub(crate) settings: Option<PathBuf>,
    pub(crate) projects: Option<PathBuf>,
}

impl Places {
    pub(crate) fn of_the_person() -> Self {
        let places = places::ready();
        Self {
            settings: places.as_ref().map(places::Places::settings),
            projects: places.as_ref().map(places::Places::projects),
        }
    }
}

/// What a command is given to do its work with.
pub(crate) struct Asked<'a> {
    pub(crate) places: &'a Places,
    pub(crate) shown: Shown,
    /// The value or the folder it was told; empty for a command that takes nothing.
    pub(crate) told: &'a OsStr,
}

/// Does the work of a command.
pub(crate) type CarryOut = fn(&Asked) -> Answer;

/// What a command does here; nothing for one that only the window can do.
pub(crate) type Handler = Option<CarryOut>;

/// The words that ask for help and for the version.
const HELP: [&str; 3] = ["help", "--help", "-h"];
const VERSION: [&str; 2] = ["--version", "-V"];

/// The most commands that are offered in place of one that is not there.
const MOST_OFFERED: usize = 3;

/// Does what the line asks for. `system` is the name of the locale of the system.
pub(crate) fn answer(words: &[OsString], places: &Places, system: Option<&str>) -> Answer {
    let shown = language(places.settings.as_deref(), system);
    let mut commands = Registry::<Handler>::default();
    let set = OFFERS.map(|offered| (offered, carried_out::handler(offered.name)));
    if let Err(refusal) = commands.register("cronus", set) {
        return Answer::failed(refusal.to_string());
    }

    let is = |word: &OsString, one_of: &[&str]| one_of.iter().any(|one| word == one);
    let first = words.first();
    if first.is_none_or(|word| is(word, &HELP)) {
        return Answer::told(help(&commands, shown));
    }
    if first.is_some_and(|word| is(word, &VERSION)) {
        return Answer::told(concat!("cronus ", env!("CARGO_PKG_VERSION")));
    }

    let mut asks_help = false;
    let mut plain = Vec::new();
    let mut rest = words.iter();
    while let Some(word) = rest.next() {
        if word == "--" {
            // What follows is taken as it is, also when it begins like an option.
            plain.extend(rest.by_ref());
        } else if is(word, &HELP[1..]) {
            asks_help = true;
        } else if word.to_string_lossy().starts_with('-') {
            let no = say(shown, "There is no option", "Нет параметра");
            return Answer::misasked(format!("{no} {}", word.display()));
        } else {
            plain.push(word);
        }
    }

    let (name, told) = match plain.as_slice() {
        [group, verb, told @ ..] => (format!("{}.{}", group.display(), verb.display()), told),
        [group] => return group_alone(&commands, &group.to_string_lossy(), asks_help, shown),
        [] => return Answer::told(help(&commands, shown)),
    };
    let Some(command) = commands.get(&name) else {
        return unknown(&commands, &name.replacen('.', " ", 1), shown);
    };
    let Some(handler) = command.handler() else {
        let only = say(
            shown,
            "works only in the window of Cronus",
            "работает только в окне Cronus",
        );
        return Answer::misasked(format!("`{}` {only}", call(command)));
    };
    if asks_help {
        return Answer::told(line_of(command, shown));
    }
    let told = match read(command, told, shown) {
        Ok(told) => told,
        Err(answer) => return answer,
    };
    handler(&Asked {
        places,
        shown,
        told: &told,
    })
}

/// What the command is told, when that is what it takes.
fn read(command: &Command<Handler>, told: &[&OsString], shown: Shown) -> Result<OsString, Answer> {
    let usage = |what: &str| Answer::misasked(format!("{what}\n{}", line_of(command, shown)));
    let takes_value = command.values().next().is_some();
    match told {
        [] if takes_value => Err(usage(say(shown, "Say which one:", "Укажите, что именно:"))),
        [] if command.takes_folder() => Err(usage(say(
            shown,
            "Say which folder; a full stop is the current one:",
            "Укажите папку; точка — текущая:",
        ))),
        [] => Ok(OsString::new()),
        [value] if takes_value => {
            let code = value.to_string_lossy().to_lowercase();
            if command.value(&code).is_some() {
                Ok(code.into())
            } else {
                let no = say(shown, "There is no", "Нет значения");
                Err(usage(&format!("{no} `{}`:", value.display())))
            }
        }
        [folder] if command.takes_folder() => Ok((*folder).clone()),
        _ => Err(usage(say(
            shown,
            "That is more than the command takes:",
            "Это больше, чем принимает команда:",
        ))),
    }
}

/// The language the person chose for Cronus.
fn language(settings: Option<&Path>, system: Option<&str>) -> Shown {
    let stored = settings.and_then(|path| kept_file::look(path).ok().flatten());
    stored
        .map(|stored| Choices::of(&stored))
        .unwrap_or_default()
        .language
        .resolve(system)
}

/// The commands that can be asked for here.
fn here(commands: &Registry<Handler>) -> impl Iterator<Item = &Command<Handler>> {
    commands
        .iter()
        .filter(|command| command.handler().is_some())
}

/// The command as it is typed.
fn call(command: &Command<Handler>) -> String {
    let name = command.name();
    format!("cronus {} {}", name.group(), name.verb())
}

/// The command as it is typed, with what it takes.
fn usage(command: &Command<Handler>, shown: Shown) -> String {
    let mut usage = call(command);
    let codes: Vec<_> = command.values().map(|value| value.code).collect();
    if !codes.is_empty() {
        usage.push_str(&format!(" <{}>", codes.join("|")));
    } else if command.takes_folder() {
        usage.push_str(say(shown, " <folder>", " <папка>"));
    }
    usage
}

/// The command as it is typed and what it is called.
fn line_of(command: &Command<Handler>, shown: Shown) -> String {
    lines([command], shown)
}

fn lines<'a>(commands: impl IntoIterator<Item = &'a Command<Handler>>, shown: Shown) -> String {
    let lines: Vec<_> = commands
        .into_iter()
        .map(|command| {
            // The dots say that the window asks for more; here it is told at once.
            let title = command.title().shown(shown).trim_end_matches('.');
            (usage(command, shown), title)
        })
        .collect();
    let width = lines
        .iter()
        .map(|(usage, _)| usage.chars().count())
        .max()
        .unwrap_or_default();
    lines
        .iter()
        .map(|(usage, title)| format!("  {usage:width$}  {title}\n"))
        .collect()
}

fn help(commands: &Registry<Handler>, shown: Shown) -> String {
    format!(
        "Cronus {}\n\n{}\n{}",
        env!("CARGO_PKG_VERSION"),
        lines(here(commands), shown),
        say(
            shown,
            "A window of Cronus that is open follows at once.\n",
            "Открытое окно Cronus сразу следует за изменениями.\n",
        )
    )
}

/// Only the first word was typed: the commands that begin with it.
fn group_alone(commands: &Registry<Handler>, group: &str, asks_help: bool, shown: Shown) -> Answer {
    let of_group: Vec<_> = here(commands)
        .filter(|command| command.name().group() == group)
        .collect();
    if of_group.is_empty() {
        return unknown(commands, group, shown);
    }
    let lines = lines(of_group, shown);
    if asks_help {
        Answer::told(lines)
    } else {
        let say = say(shown, "Say what to do:", "Укажите, что сделать:");
        Answer::misasked(format!("{say}\n{lines}"))
    }
}

/// There is no such command; those that the words find are offered.
fn unknown(commands: &Registry<Handler>, typed: &str, shown: Shown) -> Answer {
    let no = say(shown, "There is no command", "Нет команды");
    let offered: Vec<_> = commands
        .find(typed, shown)
        .into_iter()
        .map(|found| found.command)
        .filter(|command| command.handler().is_some())
        .take(MOST_OFFERED)
        .collect();
    if offered.is_empty() {
        let see = say(shown, "All of them:", "Все команды:");
        return Answer::misasked(format!("{no} `{typed}`. {see} cronus help"));
    }
    let perhaps = say(shown, "Perhaps:", "Возможно:");
    Answer::misasked(format!(
        "{no} `{typed}`. {perhaps}\n{}",
        lines(offered, shown)
    ))
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use super::{Places, answer};
    use crate::answer::{Answer, Outcome};

    /// Asks in English for what neither reads nor writes a file.
    fn ask(line: &str) -> Answer {
        let words: Vec<_> = line.split_whitespace().map(OsString::from).collect();
        answer(&words, &Places::default(), Some("en-US"))
    }

    #[test]
    fn help_shows_what_can_be_done_here_and_only_that() {
        for line in ["", "help", "--help", "-h"] {
            let help = ask(line);
            assert_eq!(help.outcome, Outcome::Done, "{line:?}");
            assert!(help.notes.is_empty());
            for part in [
                "cronus project add <folder>",
                "cronus project list",
                "cronus theme choose <cronus|nord|catppuccin|gruvbox>",
                "cronus language choose <system|en|ru>",
                "Choose Theme\n",
            ] {
                assert!(help.output.contains(part), "{part}\n{}", help.output);
            }
            assert!(!help.output.contains("settings open"));
        }
    }

    #[test]
    fn help_speaks_the_language_of_the_person() {
        let help = answer(&[], &Places::default(), Some("ru-RU"));
        assert!(help.output.contains("cronus project add <папка>"));
        assert!(help.output.contains("Открыть проект\n"));
    }

    #[test]
    fn the_version_is_told() {
        let version = format!("cronus {}\n", env!("CARGO_PKG_VERSION"));
        assert_eq!(ask("--version").output, version);
        assert_eq!(ask("-V").output, version);
    }

    #[test]
    fn help_of_one_command_and_of_a_group() {
        let one = ask("theme choose --help");
        assert_eq!(one.outcome, Outcome::Done);
        assert_eq!(one.output.lines().count(), 1);
        assert!(one.output.contains("<cronus|nord|catppuccin|gruvbox>"));

        assert_eq!(ask("project --help").output.lines().count(), 3);
    }

    #[test]
    fn what_is_asked_wrongly_is_said_and_nothing_goes_to_the_output() {
        for (line, part) in [
            ("theme", "cronus theme choose"),
            ("theme choose", "<cronus|nord|catppuccin|gruvbox>"),
            ("theme choose plaid", "`plaid`"),
            ("theme choose nord extra", "more than"),
            ("project list extra", "more than"),
            ("project add", "<folder>"),
            ("project add a b", "more than"),
            ("project open", "cronus project add"),
            ("project list --json", "--json"),
            ("settings open", "only in the window"),
            ("burn everything", "cronus help"),
            ("burn", "cronus help"),
        ] {
            let answer = ask(line);
            assert_eq!(answer.outcome, Outcome::Misasked, "{line}");
            assert!(answer.output.is_empty(), "{line}");
            assert!(answer.notes.contains(part), "{line}\n{}", answer.notes);
            assert!(answer.notes.ends_with('\n'));
        }
    }
}
