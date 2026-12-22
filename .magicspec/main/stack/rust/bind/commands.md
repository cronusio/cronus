# commands — binding for rust

## Interface

Package `cronus-commands` in `crates/cronus-commands`, a library without GPUI and without any other dependency: modules `name`, `keys`, `declaration`, `registry` and `find`, their types exported from the root. The commands of Cronus itself, and whatever else its programs share, stand in the package `cronus-core` (commands.b6, commands.b7), and the command line is the package `cronus-cli` (commands.b8).

## Units

### commands.b1 — Package

`crates/cronus-commands/Cargo.toml` inherits what every package of the workspace inherits and has no dependency; the workspace lists the package by its path among its dependencies and `cronus-desktop` takes it from there. It is a package from the start, and not a module of the desktop program, so that nothing of GPUI can enter it. It writes no log: what goes wrong is returned.

- Defines: —
- Visibility: internal
- Realizes: —
- Accept: `cargo tree -p cronus-commands` lists the package alone
- Rev: 1 — C27

### commands.b2 — Declaration

```rust
// [REFERENCE]
pub struct Declaration<'a> {
    pub name: &'a str,
    pub title: Title<'a>,
    pub words: &'a [&'a str],
    pub takes: Takes<'a>,
    pub change: Change,
    pub reach: Reach,
    pub keys: Option<&'a str>,
}
pub struct Title<'a> { pub english: &'a str, pub russian: &'a str }
pub enum Takes<'a> { Nothing, OneOf(&'a [Value<'a>]), Folder }
pub struct Value<'a> { pub code: &'a str, pub title: Title<'a> }
pub enum Change { Nothing, View, Kept, Final }
pub enum Reach { Device, Outside }
```

A declaration is plain data, written as a constant with every field, so that one that leaves a field out does not compile; no type here has a default. `CommandName` is a checked name with its two halves. `Change` is ordered from the least to the most. `words` may be empty but must be written; it holds words of any language in one list.

- Defines: Declaration, Title, Takes, Value, Change, Reach, CommandName
- Visibility: interface
- Realizes: commands.2, commands.3, commands.4, commands.8
- Accept: unit tests accept the three names and refuse each malformed one of commands.3
- Rev: 3 — C78

### commands.b3 — Combinations

`Keys` is read from the form GPUI binds, `ctrl-shift-p`, with the key named as on the United States keyboard: any of `ctrl`, `alt` and `shift`, once each and in any order, then one character, `f1` to `f24` or, with `alt` among them, an arrow key: `left`, `right`, `up` or `down`. Two spellings of one combination are equal. It gives back the form to bind and, through `Display`, the form to show, `Ctrl+Shift+P`, so that no one writes a combination twice. What is shown comes from here and never from a bound keystroke, which names the character of the layout in use.

- Defines: Keys
- Visibility: interface
- Realizes: commands.2, commands.5
- Accept: unit tests: `ctrl-,`, `ctrl--`, `f11`, `alt-left` and `shift-ctrl-p` are shown as `Ctrl+,`, `Ctrl+-`, `F11`, `Alt+Left` and `Ctrl+Shift+P`; `a`, `shift-a`, `left`, `ctrl-left`, `ctrl-`, `ctrl-ctrl-a` and an empty text are refused
- Rev: 2 — C71

### commands.b4 — Registry

`Registry<H>` keeps the commands in the order they joined, each a `Command` with its owner, its checked declaration and its handler of the type `H`, which the program that owns the registry chooses. `register(owner, set)` takes pairs of a declaration and a handler, so that no command is without one, checks the whole set before it adds any of it, copies what it keeps, and returns the combinations that were dropped, each with the command that holds it or the reason it cannot be used, or a `Refusal`. `get(name)` and `iter()` read it; a `Command` gives its `values`, a `value` by its code, and whether it `takes_folder`.

- Defines: Registry, Command, Refusal, DroppedKeys
- Visibility: interface
- Realizes: commands.2, commands.5
- Accept: unit tests over a registry of plain numbers as handlers: a good set, each refusal with the list unchanged, a taken combination, a combination for typing, the order
- Rev: 2 — C78

### commands.b5 — Finding

`Registry::find(text, shown)` gives the commands a text finds, best first, each as a `Found` with the command and, when it does not fit by its title in the language `shown`, the text it fits by. It is a plain function over the registry in the module `find`, without GPUI, so that the command line can offer the nearest commands by the same rule. The titles of the values are among those places, in both languages. The places of a text are compared as folded text: small letters, `ё` as `е`. The second reading maps the characters of the Russian layout to those on the same keys of the United States one and back, by one constant table. The list is searched whole for every change of the text: it holds tens of commands, hundreds with plugins.

- Defines: Found, Shown
- Visibility: interface
- Realizes: commands.7
- Accept: unit tests for each text commands.7 names, for the four steps of the order and for the second reading both ways
- Rev: 2 — C78

### commands.b6 — What Cronus knows without a window

The package `cronus-core` in `crates/cronus-core`, a library without GPUI, holds what more than one program of Cronus reads. `ColorScheme`, `Theme` and `LanguageChoice` are its enums of what can be chosen, each with `ALL`, `code`, `from_code` and `title` as constant functions, so that the declarations take their values from them. `offers` holds the declarations of Cronus and `OFFERS`, all of them in the order they are offered. The colours of a theme and the texts of the interface stay in the desktop program.

- Defines: ColorScheme, Theme, LanguageChoice, OFFERS
- Visibility: interface
- Realizes: commands.1, commands.8
- Accept: `cargo tree -p cronus-core` holds no GPUI; unit tests register `OFFERS` with no refusal and no dropped combination, find each choice by its code, and find the values of each command equal to its enum
- Rev: 1 — C78

### commands.b7 — Files that several programs change

`cronus_core::kept_file` reads and writes a kept file: `look` tells a missing file from a damaged one, `read` takes both for empty with a line in the log, `write` goes through a temporary file and a rename. `alone(path, work)` does a reading and the writing after it while no other program does the same, by the lock of the system on a file with the ending `lock` beside it; it waits one second at most and then goes on without, so that a program that hangs does not stop another. The lock is let go by the system when a program ends. `stamp` is the time and the length of the file, by which a change is seen; the window asks for it twice a second, as for the interface file. `kept_projects` and `kept_choices` are what stands in the two files, and `folders` tells whether two paths lead to one folder and gives a path the letters it has on the disk.

The window keeps what it last knew of a file beside what is in force. What is new in the file against that is put in force where nothing was changed here since; before each writing this is done once more, under the lock.

- Defines: Kept, Choices
- Visibility: interface
- Realizes: commands.10, settings.4, workspaces.9
- Accept: a unit test lets four threads change one file at once and finds every change; `#[gpui::test]`s change the files beside an open window, at the same moment as the window does, and break and remove them
- Rev: 1 — C79

### commands.b8 — The program of the command line

The package `cronus-cli` in `crates/cronus-cli` builds the program `cronus`. `line::answer` takes the words, the places of the two files and the locale of the system and gives an `Answer`: the text of each output and the outcome, which `main` writes and turns into the number the program ends with; so all of it is tested without a process. It registers `OFFERS` with `Option<CarryOut>` as the handler, none for what only the window does. No library reads the line: the list of commands is the grammar, and there are three words and three options. `default-run` of `cronus-desktop` keeps `cargo run` for the window.

- Defines: Answer, Outcome
- Visibility: internal
- Realizes: commands.9
- Accept: unit tests of each wrong line, of help, of each command over a temporary directory and of a damaged file; the built program is run beside a real window
- Rev: 1 — C79
