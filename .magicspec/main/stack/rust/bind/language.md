# language — binding for rust

## Interface

Module `crate::language` in `crates/cronus-desktop`; the texts and the resolution of a choice are callable without GPUI.

## Units

### language.b1 — Texts

`Text` is an enum with one variant for each text of the interface, and `Text::in_language(Language)` returns it through exhaustive matches, so that a text without a translation does not compile. `Language` is `English` or `Russian`. The views take their strings from it. The titles of commands are not among them: they stand in the declarations (commands.b2), and `Language` gives the form of a title through an exhaustive match too.

- Defines: Text, Language
- Visibility: interface
- Realizes: language.1
- Accept: a unit test goes through every variant in each language and finds no empty text
- Rev: 2 — C27

### language.b2 — The language in use

`LanguageChoice` is `System`, `English` or `Russian`; a function resolves it with the locale name of the operating system to a `Language`. Reading that name takes one call of the operating system; the library for it is chosen, and listed with the libraries, when this unit is built.

- Defines: LanguageChoice
- Visibility: interface
- Realizes: language.2
- Accept: a unit test resolves each choice against a Russian, an English and another locale name
- Rev: 1 — C3
