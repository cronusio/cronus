# settings — binding for rust

## Interface

Modules `crate::settings` (the choices and their keeping, callable without GPUI) and `crate::settings_page` (the page) in `crates/cronus-desktop`.

## Units

### settings.b1 — Settings page

`SettingsPage` is a view that `Shell` shows in place of the empty content area; an action opens it, its close button and Escape close it.

- Defines: SettingsPage
- Visibility: interface
- Realizes: settings.1
- Accept: a `#[gpui::test]` opens and closes the page in both ways
- Rev: 1 — C1

### settings.b2 — Appearance

`Appearance` is an enum `System`, `Dark`, `Light`; with `System` the variant follows `window.appearance()`, watched with `observe_window_appearance`.

- Defines: Appearance
- Visibility: interface
- Realizes: settings.2
- Accept: a unit test resolves each appearance against both system appearances
- Rev: 1 — C1

### settings.b3 — Colour scheme

The page lists `theme::Scheme` and writes the choice; `theme::palette()` then answers for the chosen scheme and variant.

- Defines: —
- Visibility: internal
- Realizes: settings.3
- Accept: a `#[gpui::test]` chooses each scheme and finds its ground colour in use
- Rev: 1 — C1

### settings.b4 — Kept choices

`Settings` is a struct with the language choice, the appearance and the scheme, read and written without GPUI with the version of its form as one file under the user's local application data, through a temporary file and a rename. The serialisation library is chosen, and listed with the libraries, when this unit is built.

- Defines: Settings
- Visibility: interface
- Realizes: settings.4
- Accept: unit tests over a temporary directory: a round trip, a missing file, a damaged file, an unknown value
- Rev: 2 — C3
- Was (rev 1): the struct held the appearance and the scheme

### settings.b5 — Language

The page lists the three choices of `LanguageChoice`, each named in itself, writes the chosen one and redraws every view.

- Defines: —
- Visibility: internal
- Realizes: settings.5
- Accept: a `#[gpui::test]` chooses each language and finds the heading of the page in it
- Rev: 1 — C3
