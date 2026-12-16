# language — Language

Depends on: —

## Purpose

The texts of the interface in each language the product speaks, and the choice of the one in use.

## Requirements

### language.1 — Every text in each language

Every text that the interface shows or gives to assistive technology exists in each language of the product. Where another requirement names a text in English, that is its English form. The name of the product and its version are the same in every language.

- Accept: a check goes through every text and finds it in each language, none of them empty; in each language every text is shown whole in a window of the smallest size
- Rev: 1 — C3
- Assumption: the languages are English and Russian — if wrong: the set differs; /magicspec spec amend language.1 "add or drop a language"

### language.2 — The language in use

The choice is `System`, `English` or `Russian`. With `System` the language of the operating system is used when the product speaks it, and English otherwise. A new choice changes every text of the window at once, without a restart.

- Accept: each choice shows the texts of its language without a restart; with `System` and a language the product does not speak the texts are English
- Rev: 1 — C3
- Assumption: a new installation follows the system — if wrong: it starts in English
