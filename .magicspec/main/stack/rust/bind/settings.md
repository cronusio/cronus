# settings — binding for rust

## Interface

Modules `crate::settings` (the choices and their keeping, callable without GPUI) and `crate::settings_page` (the page) in `crates/cronus-desktop`.

## Units

### settings.b1 — Settings page

`SettingsPage` is a view that `Shell` shows in the content area; an action opens it, its way back and Escape close it. It keeps which section is open and the scrolling of the side panel and of the page.

- Defines: SettingsPage
- Visibility: interface
- Realizes: settings.1
- Accept: a `#[gpui::test]` finds the page between the title strip and the status bar at two sizes of the window and leaves it in both ways
- Rev: 4 — C14
- Was (rev 3): the side panel scrolled as a whole and no bar showed it
- Was (rev 2): the view was as large as the window and drew a strip of its own
- Was (rev 1): the view took the place of the content area and had a close button

### settings.b2 — Colour scheme

`appearance::ColorScheme` is an enum `System`, `Dark`, `Light`; with `System` the variant follows `window.appearance()`, watched with `observe_window_appearance`.

- Defines: ColorScheme
- Visibility: interface
- Realizes: settings.2
- Accept: a unit test resolves each colour scheme against both system appearances
- Rev: 2 — C6
- Was (rev 1): the enum was called `Appearance`

### settings.b3 — Themes

The page shows a card for each `appearance::Theme`, with a picture of the window drawn as for the colour scheme, and writes the choice; `theme::palette(cx)` then answers for the chosen theme and variant.

- Defines: —
- Visibility: internal
- Realizes: settings.3
- Accept: a `#[gpui::test]` chooses themes and finds their ground colour in use
- Rev: 3 — C7
- Was (rev 2): a card showed two dots
- Was (rev 1): the page listed schemes

### settings.b4 — Kept choices

`Settings` is a struct with the language choice, the colour scheme, the theme and the width the side panel was dragged to, read and written without GPUI with the version of its form as one file under the user's local application data, through a temporary file and a rename. The serialisation library is chosen, and listed with the libraries, when this unit is built.

- Defines: Settings
- Visibility: interface
- Realizes: settings.4
- Accept: unit tests over a temporary directory: a round trip, a missing file, a damaged file, an unknown value
- Rev: 4 — C8
- Was (rev 3): no width of the side panel was kept
- Was (rev 2): the appearance and the scheme were their names; the colour scheme keeps the stored key `appearance`, so that an earlier file reads
- Was (rev 1): the struct held the appearance and the scheme

### settings.b5 — Language

`LanguageChoice` implements `kit::Choice`, each language named in itself, and the general page holds a `kit::Select` of it. A choice redraws every view, and the field and its rows take their names anew when the language changes.

- Defines: —
- Visibility: internal
- Realizes: settings.5
- Accept: a `#[gpui::test]` chooses languages by pointer and by keys, finds the texts in them, and closes the list in each way
- Rev: 3 — C17
- Was (rev 2): a module of the product drew the field and the list
- Was (rev 1): the choices stood in a row

### settings.b6 — Sections

`crate::settings_sections` holds `Section`, one variant for each section with its name and its symbol in the Windows icon fonts, and the constant `GROUPS` the side panel is built from.

- Defines: Section
- Visibility: internal
- Realizes: settings.6
- Accept: a `#[gpui::test]` opens sections by pointer and by keys and finds the text of their pages
- Rev: 1 — C4

### settings.b7 — Interface file

`crate::interface` holds `Interface`, the values of the file with their defaults and ranges, the fonts of text and of code among them, read with `ron` through `serde` without GPUI. The values in force are a global the sizes of the theme answer from. At the start the file is written when there is none; after that it is looked at every 500 ms and read again when its time or length changed, and it is never written.

- Defines: Interface
- Visibility: interface
- Realizes: settings.7
- Accept: unit tests: the written file says the defaults, a key left out, a value outside its range, a mistake with its place, the file written once; a `#[gpui::test]` saves changes and a broken file under a running application
- Rev: 2 — C12
- Was (rev 1): the file set nothing for code

### settings.b8 — Width of the side panel

`crate::interface` holds `DraggedWidth`, the width the panel was dragged to with the width the file started it from, and `panel_width`, the width it takes. The page drags the edge with the drag events of GPUI and writes the choices when the button is let go.

- Defines: DraggedWidth
- Visibility: internal
- Realizes: settings.8
- Accept: a unit test of `panel_width`; a `#[gpui::test]` drags the edge past both limits and returns it by a double click
- Rev: 1 — C8
