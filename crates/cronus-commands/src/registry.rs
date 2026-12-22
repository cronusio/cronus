//! The list of commands.

use std::{error, fmt};

use crate::keys::Unusable;
use crate::name::is_half;
use crate::{Change, CommandName, Declaration, Keys, Reach, Takes, Title, Value};

/// A command of the list: what it declared, checked, with its owner and its handler.
#[derive(Clone, Debug)]
pub struct Command<H> {
    owner: String,
    name: CommandName,
    english: String,
    russian: String,
    words: Vec<String>,
    values: Vec<OwnValue>,
    takes_folder: bool,
    change: Change,
    reach: Reach,
    keys: Option<Keys>,
    handler: H,
}

/// A value of a command, as the list keeps it.
#[derive(Clone, Debug)]
struct OwnValue {
    code: String,
    english: String,
    russian: String,
}

impl<H> Command<H> {
    /// The part that brought the command.
    pub fn owner(&self) -> &str {
        &self.owner
    }

    pub fn name(&self) -> &CommandName {
        &self.name
    }

    pub fn title(&self) -> Title<'_> {
        Title {
            english: &self.english,
            russian: &self.russian,
        }
    }

    /// What it is found by besides its titles and its name.
    pub fn words(&self) -> impl Iterator<Item = &str> {
        self.words.iter().map(String::as_str)
    }

    /// The values one of which it has to be told; none when it does its work without.
    pub fn values(&self) -> impl Iterator<Item = Value<'_>> {
        self.values.iter().map(|value| Value {
            code: &value.code,
            title: Title {
                english: &value.english,
                russian: &value.russian,
            },
        })
    }

    /// The value of this code.
    pub fn value(&self, code: &str) -> Option<Value<'_>> {
        self.values().find(|value| value.code == code)
    }

    /// Whether it has to be told a folder.
    pub fn takes_folder(&self) -> bool {
        self.takes_folder
    }

    pub fn change(&self) -> Change {
        self.change
    }

    pub fn reach(&self) -> Reach {
        self.reach
    }

    /// The combination that reaches it, unless it declared none or lost it.
    pub fn keys(&self) -> Option<&Keys> {
        self.keys.as_ref()
    }

    pub fn handler(&self) -> &H {
        &self.handler
    }
}

/// The commands in the order they joined. `H` is what running a command means to the program that
/// owns the list.
#[derive(Clone, Debug)]
pub struct Registry<H> {
    commands: Vec<Command<H>>,
}

// Written out, since deriving it would ask a default of the handlers.
impl<H> Default for Registry<H> {
    fn default() -> Self {
        Self {
            commands: Vec::new(),
        }
    }
}

impl<H> Registry<H> {
    /// Adds the commands of one owner, all of them or none.
    ///
    /// A combination that cannot be used costs a command its combination and not its place: the
    /// command joins without it, and the result says so.
    pub fn register<'a>(
        &mut self,
        owner: &str,
        set: impl IntoIterator<Item = (Declaration<'a>, H)>,
    ) -> Result<Vec<DroppedKeys>, Refusal> {
        let mut joining: Vec<Command<H>> = Vec::new();
        let mut dropped = Vec::new();

        for (declared, handler) in set {
            let command = || declared.name.to_owned();
            let Some(name) = CommandName::parse(declared.name) else {
                return Err(Refusal::MalformedName { command: command() });
            };
            let Title { english, russian } = declared.title;
            if [english, russian]
                .iter()
                .any(|title| title.trim().is_empty())
            {
                return Err(Refusal::EmptyTitle { command: command() });
            }
            if declared.words.iter().any(|word| word.trim().is_empty()) {
                return Err(Refusal::EmptyWord { command: command() });
            }
            let values = match declared.takes {
                Takes::Nothing | Takes::Folder => Vec::new(),
                Takes::OneOf(values) => {
                    own_values(values).map_err(|value| Refusal::UnusableValue {
                        command: command(),
                        value,
                    })?
                }
            };
            let known = || self.commands.iter().chain(&joining);
            if let Some(holder) = known().find(|other| other.name == name) {
                return Err(Refusal::NameTaken {
                    command: command(),
                    owner: holder.owner.clone(),
                });
            }

            let mut keys = None;
            if let Some(text) = declared.keys {
                let (command, text) = (command(), text.to_owned());
                match Keys::parse(&text) {
                    Err(Unusable::Unreadable) => {
                        dropped.push(DroppedKeys::Unreadable {
                            command,
                            keys: text,
                        });
                    }
                    Err(Unusable::Typing) => {
                        dropped.push(DroppedKeys::NeededForTyping {
                            command,
                            keys: text,
                        });
                    }
                    Ok(wanted) => {
                        match known().find(|other| other.keys.as_ref() == Some(&wanted)) {
                            Some(holder) => dropped.push(DroppedKeys::Taken {
                                command,
                                keys: text,
                                holder: holder.name.to_string(),
                            }),
                            None => keys = Some(wanted),
                        }
                    }
                }
            }

            joining.push(Command {
                owner: owner.to_owned(),
                name,
                english: english.to_owned(),
                russian: russian.to_owned(),
                words: declared.words.iter().copied().map(str::to_owned).collect(),
                values,
                takes_folder: declared.takes == Takes::Folder,
                change: declared.change,
                reach: declared.reach,
                keys,
                handler,
            });
        }

        self.commands.append(&mut joining);
        Ok(dropped)
    }

    /// The command with this name.
    pub fn get(&self, name: &str) -> Option<&Command<H>> {
        self.commands.iter().find(|command| command.name.is(name))
    }

    pub fn iter(&self) -> impl Iterator<Item = &Command<H>> {
        self.commands.iter()
    }
}

/// The values as the list keeps them, or the code of the first that cannot be used: it is written
/// in no usable way, comes twice, or has no title in one of the languages. A choice of nothing is
/// none either, and has an empty code.
fn own_values(values: &[Value<'_>]) -> Result<Vec<OwnValue>, String> {
    if values.is_empty() {
        return Err(String::new());
    }
    let mut own: Vec<OwnValue> = Vec::new();
    for Value { code, title } in values {
        let Title { english, russian } = title;
        let is_titled = ![english, russian]
            .iter()
            .any(|title| title.trim().is_empty());
        if !is_half(code) || !is_titled || own.iter().any(|other| other.code == *code) {
            return Err((*code).to_owned());
        }
        own.push(OwnValue {
            code: (*code).to_owned(),
            english: (*english).to_owned(),
            russian: (*russian).to_owned(),
        });
    }
    Ok(own)
}

/// Why a set of commands did not join the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    MalformedName {
        command: String,
    },
    /// The title is empty in one of the languages.
    EmptyTitle {
        command: String,
    },
    /// One of the words to find it by is empty.
    EmptyWord {
        command: String,
    },
    /// One of its values has a malformed code, a code that another one has or no title in one of the
    /// languages; the code is empty when there is no value at all.
    UnusableValue {
        command: String,
        value: String,
    },
    /// The command of `owner`, which may be in the same set, has the name.
    NameTaken {
        command: String,
        owner: String,
    },
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MalformedName { command } => write!(
                f,
                "`{command}` is no name of a command: one is written like `settings.open`"
            ),
            Self::EmptyTitle { command } => {
                write!(f, "`{command}` has no title in one of the languages")
            }
            Self::EmptyWord { command } => {
                write!(f, "`{command}` has an empty word to find it by")
            }
            Self::UnusableValue { command, value } => {
                write!(f, "`{command}` cannot offer the value `{value}`")
            }
            Self::NameTaken { command, owner } => {
                write!(f, "`{command}` is already a command of `{owner}`")
            }
        }
    }
}

impl error::Error for Refusal {}

/// A combination that a command joined the list without.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DroppedKeys {
    Unreadable {
        command: String,
        keys: String,
    },
    NeededForTyping {
        command: String,
        keys: String,
    },
    /// The command `holder` had it first.
    Taken {
        command: String,
        keys: String,
        holder: String,
    },
}

impl fmt::Display for DroppedKeys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable { command, keys } => {
                write!(f, "`{command}` lost `{keys}`: it names no combination")
            }
            Self::NeededForTyping { command, keys } => {
                write!(f, "`{command}` lost `{keys}`: typing needs it")
            }
            Self::Taken {
                command,
                keys,
                holder,
            } => write!(f, "`{command}` lost `{keys}`: `{holder}` has it"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{DroppedKeys, Refusal, Registry};
    use crate::{Change, Declaration, Reach, Takes, Title, Value};

    const fn declared(name: &'static str, keys: Option<&'static str>) -> Declaration<'static> {
        Declaration {
            name,
            title: Title {
                english: "Open",
                russian: "Открыть",
            },
            words: &[],
            takes: Takes::Nothing,
            change: Change::View,
            reach: Reach::Device,
            keys,
        }
    }

    /// A list that holds one command with keys.
    fn list() -> Registry<u32> {
        let mut registry = Registry::default();
        let set = [(declared("settings.open", Some("ctrl-,")), 1)];
        assert_eq!(registry.register("cronus", set), Ok(Vec::new()));
        registry
    }

    fn names(registry: &Registry<u32>) -> Vec<String> {
        let names = registry.iter().map(|command| command.name().to_string());
        names.collect()
    }

    #[test]
    fn a_command_says_whether_it_takes_a_folder() {
        let mut registry = Registry::default();
        let mut add = declared("project.add", None);
        add.takes = Takes::Folder;
        let set = [(add, ()), (declared("app.exit", None), ())];
        registry.register("test", set).unwrap();

        assert!(registry.get("project.add").unwrap().takes_folder());
        assert!(!registry.get("app.exit").unwrap().takes_folder());
    }

    #[test]
    fn a_command_is_found_by_its_name_as_it_was_declared() {
        let mut registry = list();
        let sending = Declaration {
            name: "notes.send",
            title: Title {
                english: "Send",
                russian: "Отправить",
            },
            words: &["share", "поделиться"],
            takes: Takes::Nothing,
            change: Change::Final,
            reach: Reach::Outside,
            keys: Some("shift-ctrl-s"),
        };

        assert_eq!(registry.register("notes", [(sending, 7)]), Ok(Vec::new()));

        let command = registry.get("notes.send").unwrap();
        assert_eq!(command.owner(), "notes");
        assert_eq!(command.name().to_string(), "notes.send");
        assert_eq!(command.title(), sending.title);
        assert!(command.words().eq(["share", "поделиться"]));
        assert_eq!(command.change(), Change::Final);
        assert_eq!(command.reach(), Reach::Outside);
        assert_eq!(command.keys().unwrap().to_string(), "Ctrl+Shift+S");
        assert_eq!(*command.handler(), 7);
        assert!(registry.get("notes.read").is_none());
        assert!(registry.get("notes").is_none());
    }

    const fn value(code: &'static str, russian: &'static str) -> Value<'static> {
        Value {
            code,
            title: Title {
                english: "Quiet",
                russian,
            },
        }
    }

    #[test]
    fn a_command_gives_back_the_values_it_can_be_told() {
        let mut registry = list();
        let values = [value("quiet", "Тихо"), value("loud-2", "Громко")];
        let choosing = Declaration {
            takes: Takes::OneOf(&values),
            ..declared("sound.choose", None)
        };

        assert_eq!(registry.register("sound", [(choosing, 2)]), Ok(Vec::new()));

        let command = registry.get("sound.choose").unwrap();
        assert!(command.values().eq(values));
        assert_eq!(command.value("loud-2"), Some(values[1]));
        assert_eq!(command.value("Quiet"), None);
        assert_eq!(registry.get("settings.open").unwrap().values().count(), 0);
    }

    #[test]
    fn a_command_that_offers_a_value_nobody_can_ask_for_is_refused() {
        let good = value("quiet", "Тихо");
        for (values, unusable) in [
            (vec![], ""),
            (vec![good, value("Very Loud", "Громко")], "Very Loud"),
            (vec![good, value("quiet", "Громко")], "quiet"),
            (vec![good, value("loud", " ")], "loud"),
        ] {
            let mut registry = list();
            let choosing = Declaration {
                takes: Takes::OneOf(&values),
                ..declared("sound.choose", None)
            };

            let refusal = registry.register("sound", [(choosing, 2)]).unwrap_err();

            assert_eq!(
                refusal,
                Refusal::UnusableValue {
                    command: "sound.choose".to_owned(),
                    value: unusable.to_owned(),
                }
            );
            assert!(refusal.to_string().contains("sound.choose"));
            assert_eq!(names(&registry), ["settings.open"]);
        }
    }

    #[test]
    fn commands_keep_the_order_they_joined_in() {
        let mut registry = list();
        let set = [(declared("b.run", None), 2), (declared("a.run", None), 3)];

        registry.register("later", set).unwrap();

        assert_eq!(names(&registry), ["settings.open", "b.run", "a.run"]);
    }

    #[test]
    fn a_set_with_one_bad_command_is_refused_whole() {
        let command = |name: &str| name.to_owned();
        let untitled = Declaration {
            title: Title {
                english: "Run",
                russian: " ",
            },
            ..declared("notes.run", None)
        };
        let wordless = Declaration {
            words: &["notes", ""],
            ..declared("notes.list", None)
        };
        for (bad, refusal) in [
            (
                declared("notes", None),
                Refusal::MalformedName {
                    command: command("notes"),
                },
            ),
            (
                untitled,
                Refusal::EmptyTitle {
                    command: command("notes.run"),
                },
            ),
            (
                wordless,
                Refusal::EmptyWord {
                    command: command("notes.list"),
                },
            ),
            (
                declared("settings.open", None),
                Refusal::NameTaken {
                    command: command("settings.open"),
                    owner: command("cronus"),
                },
            ),
            // Twice in the same set.
            (
                declared("notes.open", None),
                Refusal::NameTaken {
                    command: command("notes.open"),
                    owner: command("notes"),
                },
            ),
        ] {
            let mut registry = list();
            let set = [(declared("notes.open", Some("ctrl-n")), 2), (bad, 3)];

            assert!(refusal.to_string().contains(bad.name));
            assert_eq!(registry.register("notes", set), Err(refusal));
            assert_eq!(names(&registry), ["settings.open"]);
        }
    }

    #[test]
    fn a_combination_that_cannot_be_used_costs_the_command_nothing_else() {
        let mut registry = list();
        let set = [
            (declared("notes.open", Some("ctrl-,")), 2),
            (declared("notes.find", Some("f")), 3),
            (declared("notes.save", Some("ctrl-banana")), 4),
            (declared("notes.copy", Some("alt-ctrl-c")), 5),
            (declared("notes.cut", Some("ctrl-alt-c")), 6),
        ];

        let dropped = registry.register("notes", set).unwrap();

        let (command, keys) = (str::to_owned, str::to_owned);
        assert_eq!(
            dropped,
            [
                DroppedKeys::Taken {
                    command: command("notes.open"),
                    keys: keys("ctrl-,"),
                    holder: command("settings.open"),
                },
                DroppedKeys::NeededForTyping {
                    command: command("notes.find"),
                    keys: keys("f"),
                },
                DroppedKeys::Unreadable {
                    command: command("notes.save"),
                    keys: keys("ctrl-banana"),
                },
                DroppedKeys::Taken {
                    command: command("notes.cut"),
                    keys: keys("ctrl-alt-c"),
                    holder: command("notes.copy"),
                },
            ]
        );
        assert_eq!(
            dropped[0].to_string(),
            "`notes.open` lost `ctrl-,`: `settings.open` has it"
        );
        for name in ["notes.open", "notes.find", "notes.save", "notes.cut"] {
            assert!(registry.get(name).unwrap().keys().is_none(), "{name}");
        }
        assert!(registry.get("settings.open").unwrap().keys().is_some());
        assert!(registry.get("notes.copy").unwrap().keys().is_some());
    }
}
