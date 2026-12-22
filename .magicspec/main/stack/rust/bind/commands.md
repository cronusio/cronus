# commands — binding for rust

## Interface

Package `cronus-commands` in `crates/cronus-commands`, a library without GPUI and without any other dependency: modules `name`, `keys`, `declaration`, `registry` and `find`, their types exported from the root. The commands of Cronus itself stand in the desktop program (shell.b13).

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
    pub change: Change,
    pub reach: Reach,
    pub keys: Option<&'a str>,
}
pub struct Title<'a> { pub english: &'a str, pub russian: &'a str }
pub enum Change { Nothing, View, Kept, Final }
pub enum Reach { Device, Outside }
```

A declaration is plain data, written as a constant with every field, so that one that leaves a field out does not compile; no type here has a default. `CommandName` is a checked name with its two halves. `Change` is ordered from the least to the most. `words` may be empty but must be written; it holds words of any language in one list.

- Defines: Declaration, Title, Change, Reach, CommandName
- Visibility: interface
- Realizes: commands.2, commands.3, commands.4
- Accept: unit tests accept the three names and refuse each malformed one of commands.3
- Rev: 2 — C28

### commands.b3 — Combinations

`Keys` is read from the form GPUI binds, `ctrl-shift-p`, with the key named as on the United States keyboard: any of `ctrl`, `alt` and `shift`, once each and in any order, then one character, `f1` to `f24` or, with `alt` among them, an arrow key: `left`, `right`, `up` or `down`. Two spellings of one combination are equal. It gives back the form to bind and, through `Display`, the form to show, `Ctrl+Shift+P`, so that no one writes a combination twice. What is shown comes from here and never from a bound keystroke, which names the character of the layout in use.

- Defines: Keys
- Visibility: interface
- Realizes: commands.2, commands.5
- Accept: unit tests: `ctrl-,`, `ctrl--`, `f11`, `alt-left` and `shift-ctrl-p` are shown as `Ctrl+,`, `Ctrl+-`, `F11`, `Alt+Left` and `Ctrl+Shift+P`; `a`, `shift-a`, `left`, `ctrl-left`, `ctrl-`, `ctrl-ctrl-a` and an empty text are refused
- Rev: 2 — C71

### commands.b4 — Registry

`Registry<H>` keeps the commands in the order they joined, each a `Command` with its owner, its checked declaration and its handler of the type `H`, which the program that owns the registry chooses. `register(owner, set)` takes pairs of a declaration and a handler, so that no command is without one, checks the whole set before it adds any of it, copies what it keeps, and returns the combinations that were dropped, each with the command that holds it or the reason it cannot be used, or a `Refusal`. `get(name)` and `iter()` read it.

- Defines: Registry, Command, Refusal, DroppedKeys
- Visibility: interface
- Realizes: commands.2, commands.5
- Accept: unit tests over a registry of plain numbers as handlers: a good set, each refusal with the list unchanged, a taken combination, a combination for typing, the order
- Rev: 1 — C27

### commands.b5 — Finding

`Registry::find(text, shown)` gives the commands a text finds, best first, each as a `Found` with the command and, when it does not fit by its title in the language `shown`, the text it fits by. It is a plain function over the registry in the module `find`, without GPUI, so that the command line can offer the nearest commands by the same rule. The places of a text are compared as folded text: small letters, `ё` as `е`. The second reading maps the characters of the Russian layout to those on the same keys of the United States one and back, by one constant table. The list is searched whole for every change of the text: it holds tens of commands, hundreds with plugins.

- Defines: Found, Shown
- Visibility: interface
- Realizes: commands.7
- Accept: unit tests for each text commands.7 names, for the four steps of the order and for the second reading both ways
- Rev: 1 — C28
