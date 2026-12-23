# design — binding for rust

## Interface

Modules `crate::theme` (the sizes and the colours in use), `crate::palettes` (the colours of every theme), `crate::fonts` (the fonts carried), `crate::scroll` (long lists), `crate::style` (the named values of the style table as constants), `crate::sheet` (its parts) and `crate::kit` (what is taken from GPUI Kit) in `crates/cronus-desktop`. They hold constants and functions without state, all `pub(crate)`. The reader of the table is the package `cronus-style` in `crates/cronus-style`, which knows neither Cronus nor GPUI.

## Units

### design.b1 — Theme values

`theme::Palette` is a plain struct of `gpui::Rgba` fields, one for each name of the table, and `theme::palette(cx)` gives the one in use, of the chosen theme, dark or light as the colour scheme says. Sizes are `f32` constants in logical pixels, written in the style table (design.b8) and read through `theme`, and those the interface file sets are functions in `theme` that answer for the running application; a size or colour is added when the first element needs it. The sizes of text other than ordinary follow the size of ordinary text. No module but these two writes a colour, and none but `theme` a text size or a size of the strips; the size of the window belongs to `shell`. `even_padding(height, text)` gives the space at the sides of an element of that height with a line of text of that size, as much as its capitals leave above and below; the version item, the drop-down and the buttons of a card take it. `block_radius`, `control_radius` and `detail_radius` are the three levels of rounding, parts of the one the interface file sets, and `radius_inside(outer, gap, cx)` gives the rounding of an element that lies that far inside a container of that rounding: the difference, but never under the next level. The picture of a window in its tile takes it, and so does the shade of a row of the menu and of the drop-down. `palettes` builds the shades and the line of a `Palette` from its text colour and one strength for each.

- Defines: Palette, palette, title_strip_height, WINDOW_BUTTON_WIDTH, status_bar_height, SPACE_WIDE, even_padding, block_radius, control_radius, detail_radius, radius_inside, text_small, text_status, text_code
- Visibility: interface
- Realizes: design.1, design.2, design.3, design.5, design.9, design.10, design.11
- Accept: compiles; a unit test compares each value of both variants of `Cronus` with the table, and a search of the other modules for `rgb(` and `rgba(` finds nothing
- Rev: 13 — C46

### design.b2 — Contrast check

A test-only function in the test module of `palettes.rs` computes the WCAG contrast ratio of two opaque colours. The tests apply it, in every theme and variant, to the pairs design.4 names, a shade first laid over its area. Another test finds the steps of design.11 in order by their luminance.

- Defines: —
- Visibility: internal
- Realizes: design.4, design.11
- Accept: every ratio is at least 4.5, and every step goes from the ground towards the text
- Rev: 3 — C26

### design.b3 — Themes

`appearance::Theme` is an enum of the four themes, each with its name; `palettes::of(theme, variant)` gives its `Palette`, from constants in `palettes.rs`.

- Defines: Theme
- Visibility: interface
- Realizes: design.6
- Accept: a unit test reads every palette of every variant and finds the contrast ratios at 4.5 or more
- Rev: 2 — C6

### design.b4 — Fonts

`crate::fonts` holds the names of the two fonts Cronus carries, Geist and JetBrains Mono, and hands their files to the text system at the start. The files under `assets/fonts` are compiled into the program; the licence of each family lies beside them.

- Defines: FAMILY, MONO_FAMILY
- Visibility: interface
- Realizes: design.2
- Accept: compiles; a picture of the real window shows its text in Geist and a path in JetBrains Mono
- Rev: 2 — C12

### design.b5 — Scrolling

`crate::scroll` holds `Scrolling`, the scrolling of one list: it keeps the scroll handle and puts the list in a box with its bar, which is the one of `crate::kit`. The bar is drawn after the list, from what the list measured in the same frame.

- Defines: Scrolling
- Visibility: interface
- Realizes: design.7
- Accept: a `#[gpui::test]` scrolls a list by its bar, both ways
- Rev: 2 — C16

### design.b6 — GPUI Kit

`crate::kit` is the one module that names GPUI Kit. It sets the library up before the first window opens, gives it the pictures its controls are drawn with, and dresses what is taken from it: the scroll bar, shown always, the surface of a popup and the symbols. The drop-down `Select`, which lists any set that implements `Choice` and writes the chosen one, and the menu `Menu`, made of groups of rows, are the module's own on that surface: they draw their rows in one place, and handle their keys and the pointer, because the rows of the library are rounded like the list around them. Their sizes are in the style table (design.b10): the spaces and the arrow grow with the text and are whole numbers, heights and widths stay; the drop-down opens under its field, or over it where the status bar is in the way, and a list of the menu that would reach the status bar stands higher. `running` is a name that may not fit: an element of the module's own, since the library has none. At rest it is a text cut with `…`; while its hitbox is under the pointer it paints the whole line shifted inside its bounds and asks for the next frame, by whole pixels. `language::fitting` is the same with the mark the tests find a text by. `Tabs` is the tabs, side by side or one under another, with a menu in each tab that stays inside an area (workspaces.b3). `tip` is the tip GPUI shows once the pointer has rested on an element, drawn by the library's `Tooltip` with the combination it finds from an action; `Tipped` lays one over a button, off while its menu is open. The library's own tip of a button is not used: its root view is not in the window. `Finder` is a field over a list of what its text finds, made of the library's own (palette.b2). `Field` is the `Input` of the library as a control of a page: as high as a button, with its words as far from its sides as from its top and bottom, and in the shade of a control, since the library fills it with the ground, which on a card is a step back. It tells its owner when the person is done with it, by Enter or by leaving it while the window is in use, and Escape brings back the words the owner put in before it is handed on; its box is a group in the order of the Tab key, for the input has no number of its own there. `Words` is the same input for several lines, which grows between two numbers of them, tells its owner about Enter and leaves Shift and Enter to the input; it takes the smallest size of the library, whose padding inside a field of several lines cannot be set, and says how much space its owner has to leave beside it; the box around it is drawn by its owner. `menu_button` makes any element of ours the trigger of a menu of the library (workspaces.b25). `dialog` lays the bare `Dialog` of the library over the window, which gives Escape, Enter, a press outside and what assistive technology reads; the panel, the shade over the content area, a layer that keeps the pointer from what lies under it, and the round of the Tab key are the module's own, since the dressed one of the library needs its root view. `reset_sign` is the sign of settings.12, a square no higher than a line of text. The library brings only its default symbols into the program; one that is not among them, such as that of this sign, is named in a list of the module, whose pictures are asked for before those of the library. `Keycaps` draws the keys that a window has bound to an action as the library's `Kbd` with a label, one for each key, outlined, with no fill and in the size of `theme::text_keycap`; it reads the binding of the window, so it shows only keys that work, splits what the library writes, such as `Ctrl+F`, at its plus signs, and can keep itself out of sight, its place held, until the pointer is over a named group of the control it stands in. `init` tells the library to read from left to right, which it would otherwise decide by the language of the system. The theme of the library takes the colours, roundings and fonts in use whenever the appearance or the interface file changes.

- Defines: Select, Choice, Menu, Group, Row, Finder, Field, Words, Offer, menu_button, dialog, running, tip, Tipped, reset_sign, Keycaps
- Visibility: interface
- Realizes: design.2, design.3, design.7, design.10, design.12, design.13, design.14, design.15
- Accept: a search of the other modules for `gpui_kit` finds nothing; a `#[gpui::test]` finds the colours of each variant in the theme of the library; pictures of the real window show the bar, the list and the menu in the colours and sizes of the theme
- Rev: 19 — C90

### design.b7 — Symbols

`crate::icons` draws a symbol of the Windows icon font `Segoe Fluent Icons`, or of `Segoe MDL2 Assets` where it is absent, in a box as wide and high as its size. The font draws its symbols in the middle of that box, while the line of a text is taller and leaves them above the middle of what holds them.

- Defines: icon
- Visibility: internal
- Realizes: design.8
- Accept: a `#[gpui::test]` finds the box of a symbol as high as its size; a picture of the real window shows the symbols of the title strip in its middle
- Rev: 1 — C18

### design.b8 — The style table

`style.ron` in `crates/cronus-desktop/src` is read by `cronus-style` (design.b9), with `//` notes above the names. `build.rs` reads it with the names of `sheet_names.rs`, which the program shares, and writes `style.rs` into the output folder with one `pub(crate) const NAME: f32` for each named value, the name in capitals and the note lines before it as its documentation; one that the table itself refers to may be left unused by the code. It asks cargo to run again when the table changes, and fails with `src/style.ron:`, the line and the reason for a table with a fault. `crate::style` includes that file, `crate::theme` re-exports it, so the layout reads `theme::CARD_PADDING`, and `Interface::DEFAULT` takes from it the values the interface file may override.

- Defines: style
- Visibility: internal
- Realizes: design.16
- Accept: a unit test finds `Interface::DEFAULT` inside its ranges; a build after a changed number carries it and one after a word for a number stops with the line
- Rev: 2 — C85

### design.b9 — The reader of the table

The package `cronus-style` reads a table in RON and depends on `ron` and `serde` only. `Sheet::read(text, names)` takes the text and the `Names` a program knows, the paths of its parts and of its variants such as `tabs.tab` and `tabs.vertical`, and gives the `Sheet` or an `Error` with the line, the column and the reason. `Sheet::part(path, variants)` gives the `PartStyle` of a part, its own properties with those of the variants laid over them, each an `Option<f32>`; `Sheet::values` gives the named values. The text is read twice, first for the `values` and then for the parts, so the order of the blocks does not matter, while a named value may refer to one above it as `"$name"`. The blocks are read by seeds of `serde` and not as a `ron::Value`, which would drop a name written twice and lose the place of a fault; a block stands in round brackets, any other is a fault.

- Defines: Sheet, Names, PartStyle, Sides, Error
- Visibility: interface
- Realizes: design.16, design.17
- Accept: unit tests of the package read each property in each form, a variant, a named value and each fault with its line; `cargo tree -p cronus-style` names no package of GPUI and none of the others of the workspace
- Rev: 1 — C85

### design.b10 — The parts on the elements

`crate::sheet` holds what the table says for the running program. `tabs(place, cx)` gives the parts of the strip in the variant of its place, `panel(cx)` those of the side panels, `card(cx)` those of the cards of the settings, `dialog(cx)` those of a dialog, `command_palette(cx)` those of the palette, `menu(cx)` those of the menus, with their spaces grown with the text, `title_strip(cx)` and `status_bar(cx)` those of the two strips, `page(wide, cx)` those of a page in a window that wide, in the variant `narrow` under the narrow width, `chat(cx)` those of the chat, and `StyledBy::styled_by` puts every property of a `PartStyle` that is set on any `Styled` element. The table is compiled into the program and read once. With the feature `devtools` `follow(cx, path)` looks at the file of the project twice a second by its `Stamp`, as the interface file is followed (settings.7), and keeps the last table without a fault as a global.

- Defines: tabs, panel, card, sheet::dialog, sheet::command_palette, sheet::menu, sheet::title_strip, sheet::status_bar, sheet::page, sheet::chat, StyledBy, follow
- Visibility: internal
- Realizes: design.17, design.18
- Accept: a `#[gpui::test]` finds each property on an element; with `devtools` one writes a table, changes it, breaks it and repairs it, and finds the tab following and the fault in the log
- Rev: 9 — C93
