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

### settings.b2 — Colour scheme

`appearance::ColorScheme` is an enum `System`, `Dark`, `Light`; with `System` the variant follows `window.appearance()`, watched with `observe_window_appearance`.

- Defines: ColorScheme
- Visibility: interface
- Realizes: settings.2
- Accept: a unit test resolves each colour scheme against both system appearances
- Rev: 2 — C6

### settings.b3 — Themes

The page shows a card for each `appearance::Theme`, with a picture of the window drawn as for the colour scheme, and writes the choice; `theme::palette(cx)` then answers for the chosen theme and variant.

- Defines: —
- Visibility: internal
- Realizes: settings.3
- Accept: a `#[gpui::test]` chooses themes and finds their ground colour in use
- Rev: 3 — C7

### settings.b4 — Kept choices

`Settings` is a struct with the language choice, the colour scheme, the theme, the width the side panel was dragged to, the place of the tabs, the side of the panels of a project, the order of their entries, the folder of the projects and whether Cronus may look for new versions (`look_for_versions`, left out until the switch is used), read and written without GPUI with the version of its form as the file `settings.json` in the person's folder (folders.b1), through a temporary file and a rename, by `cronus_core::kept_file`, which every kept file is read and written by. The language, the scheme and the theme are read and written there by `Choices`, which the command line uses too, and what another program changed is taken up as commands.b7 says. The serialisation library is chosen, and listed with the libraries, when this unit is built.

- Defines: Settings
- Visibility: interface
- Realizes: settings.4
- Accept: unit tests over a temporary directory: a round trip, a missing file, a damaged file, an unknown value
- Rev: 10 — C95

### settings.b5 — Language

`LanguageChoice` implements `kit::Choice`, each language named in itself, and the general page holds a `kit::Select` of it. A choice redraws every view, and the field and its rows take their names anew when the language changes.

- Defines: —
- Visibility: internal
- Realizes: settings.5
- Accept: a `#[gpui::test]` chooses languages by pointer and by keys, finds the texts in them, and closes the list in each way
- Rev: 3 — C17

### settings.b6 — Sections

`crate::settings_sections` holds `Section`, one variant for each section with its name and its symbol in the Windows icon fonts, and the constant `GROUPS` the side panel is built from.

- Defines: Section
- Visibility: internal
- Realizes: settings.6
- Accept: a `#[gpui::test]` opens sections by pointer and by keys and finds the text of their pages
- Rev: 1 — C4

### settings.b7 — Interface file

`crate::interface` holds `Interface`, the values of the file with their defaults, which `crate::style` gives, and their ranges, the fonts of text and of code among them, read with `ron` through `serde` without GPUI. The values in force are a global the sizes of the theme answer from. At the start the file is written when there is none, with every key as a comment, so that it shadows no value of the style table until a key is written; after that it is looked at every 500 ms and read again when its time or length changed, and it is never written.

- Defines: Interface
- Visibility: interface
- Realizes: settings.7
- Accept: unit tests: the written file changes nothing, a key left out, a value outside its range, a mistake with its place, the file written once; a `#[gpui::test]` saves changes and a broken file under a running application
- Rev: 3 — C46

### settings.b8 — Width of the side panel

`crate::interface` holds `DraggedWidth`, the width the panel was dragged to with the width the file started it from, and `panel_width`, the width it takes. `side_panel::SidePanel` puts a panel and a page side by side, drags the edge with the drag events of GPUI and writes the choices when the button is let go; the settings page and the workspace of a project both use it.

- Defines: DraggedWidth, SidePanel
- Visibility: internal
- Realizes: settings.8
- Accept: a unit test of `panel_width`; a `#[gpui::test]` drags the edge past both limits and returns it by a double click
- Rev: 2 — C45

### settings.b9 — Search

`crate::settings_index` lists what the search finds. `Target` is a `Section` or a `Card`, a block of a page that has a name and a place among the cards of its page. `index()` turns every target into a declaration, named `section.general` or `card.language`, with its title in each language from `Text` and the words people use for it, and registers them in a `Registry<Target>`, so that `Registry::find` (commands.b5) ranks them, reads the other layout and says what a text was found by. `GoTo` is the one action that asks to go to a target by its name; `Shell` handles it by closing the palette, opening the settings and calling `SettingsPage::go_to`. The page reads the bounds of the children of its column when they are laid out: the heading, what it is about and a line stand before the cards, so a card is the child after those. It sets the offset of its `Scrolling` to the card, less one gap and no further than the end, and draws once more. The search button is `side_panel::search_button`, a focusable element with the role of a button that dispatches `Run` with the command it is given, here `settings.search`, and it holds the keys of that command on `Keycaps` (design.b6), which show while the pointer is over the group that the button names; the side panel of a workspace uses it too.

- Defines: Target, Card, GoTo
- Visibility: internal
- Realizes: settings.9, settings.6
- Accept: unit tests find each card by its title, by a word of the other language and by a text typed in the other layout, and find every target once; `#[gpui::test]`s open the search by the button, by the keys from the main view and by the keyboard, choose a card in the smallest window and find it inside the page, and find the keyboard back on the button
- Rev: 3 — C46

### settings.b10 — Side of the panels of a project

`crate::interface` holds `ChosenSide`, the side chosen with the side the file named when it was chosen, and `panel_side`, the side in force: the choice while the file still names what it named, else the file's. `Side` has its codes for the settings file. `settings::choose_panel_side` puts it in force and keeps it under the key `panel` of the file of choices. `side_panel::SidePanel::project` stands at `panel_side`; `SidePanel::new` and `nested`, which the settings page and the settings of a project use, stand at the side of the interface file. The settings page has a card `Project panel` with a `Select<Side>`, and `settings_index::Card::PanelSide` makes it found by the search.

- Defines: ChosenSide, panel_side
- Visibility: internal
- Realizes: settings.10, settings.6
- Accept: unit tests keep, read, forget and ignore a bad `panel` key and give the side in force over a change of the file; `#[gpui::test]`s choose each side by the card and find the panel of a project at it, its settings at the left and the panel of the settings of the application where it was; the search finds the card by a word
- Rev: 2 — C61

### settings.b11 — Folder of the projects

`crate::projects_folder` holds the chosen folder as a global: `current` gives it, or `Projects` under `std::env::home_dir`, and `start` gives it only when it is there. `settings::choose_projects_folder` puts a folder in force and keeps it under the key `projects_folder` of the file of choices, a path that is not Unicode as `kept_projects` writes one; a value that is not a whole path is left out with a line in the log. The page has the card `Projects folder`, and `settings_index::Card::ProjectsFolder` makes it found by the search.

- Defines: —
- Visibility: internal
- Realizes: settings.11, settings.6
- Accept: unit tests keep, read, forget and ignore a bad key and give the folder in force; a `#[gpui::test]` chooses a folder on the page, leaves the dialog once, and finds the folder in the next run
- Rev: 1 — C74

### settings.b12 — Giving a setting back

`crate::setting_reset` says, for each `settings_index::Card`, the name of its first value when another one is in force, and puts it back: `first_value(card)` and `reset(card)`. Both go through the enum, so a new card does not compile without an answer. For the folder, the place of the tabs and the side of the panels giving back means forgetting the choice, so that a later change of the interface file is followed. The page draws `kit::reset_sign` in the heading of the card and keeps one focus handle for each.

- Defines: —
- Visibility: internal
- Realizes: settings.12
- Accept: a `#[gpui::test]` goes through every card, by the pointer and by Enter, and finds the first value in force, kept in the file, and the keyboard on the setting
- Rev: 1 — C76
