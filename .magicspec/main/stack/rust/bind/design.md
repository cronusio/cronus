# design — binding for rust

## Interface

Modules `crate::theme` (the sizes and the colours in use), `crate::palettes` (the colours of every theme), `crate::fonts` (the fonts carried), `crate::scroll` (long lists) and `crate::kit` (what is taken from GPUI Kit) in `crates/cronus-desktop`. They hold constants and functions without state, all `pub(crate)`.

## Units

### design.b1 — Theme values

`theme::Palette` is a plain struct of `gpui::Rgba` fields, one for each name of the table, and `theme::palette(cx)` gives the one in use, of the chosen theme, dark or light as the colour scheme says. Sizes are `f32` constants in logical pixels in `theme`, and those the interface file sets are functions there that answer for the running application; a size or colour is added when the first element needs it. The sizes of text other than ordinary follow the size of ordinary text. No module but these two writes a colour, and none but `theme` a text size or a size of the strips; the size of the window belongs to `shell`. `even_padding(height, text)` gives the space at the sides of an element of that height with a line of text of that size, as much as its capitals leave above and below; the version item, the drop-down and the buttons of a card take it. `block_radius`, `control_radius` and `detail_radius` are the three levels of rounding, parts of the one the interface file sets, and `radius_inside(outer, gap, cx)` gives the rounding of an element that lies that far inside a container of that rounding: the difference, but never under the next level. The picture of a window in its tile takes it, and so does the shade of a row of the menu and of the drop-down. `palettes` builds the shades and the line of a `Palette` from its text colour and one strength for each.

- Defines: Palette, palette, title_strip_height, WINDOW_BUTTON_WIDTH, status_bar_height, SPACE_WIDE, even_padding, block_radius, control_radius, detail_radius, radius_inside, text_small, text_status, text_code
- Visibility: interface
- Realizes: design.1, design.2, design.3, design.5, design.9, design.10, design.11
- Accept: compiles; a unit test compares each value of both variants of `Cronus` with the table, and a search of the other modules for `rgb(` and `rgba(` finds nothing
- Rev: 12 — C26
- Was (rev 11): a theme listed its shades and its line
- Was (rev 10): the rounding of a nested element was the difference alone, and a tile took the rounding of a card
- Was (rev 9): only the picture of a window in its tile took the rounding of a nested element
- Was (rev 8): nothing gave the rounding of a nested element
- Was (rev 7): the wide space was named after the status bar, and elements padded by it whatever their height
- Was (rev 6): there was no size of code
- Was (rev 5): the status bar had the size of small text, and no font family was set
- Was (rev 4): every size was a constant
- Was (rev 3): the colours of `Cronus` were given by two functions in `theme`
- Was (rev 2): there was the dark variant alone

### design.b2 — Contrast check

A test-only function in the test module of `palettes.rs` computes the WCAG contrast ratio of two opaque colours. The tests apply it, in every theme and variant, to the pairs design.4 names, a shade first laid over its area. Another test finds the steps of design.11 in order by their luminance.

- Defines: —
- Visibility: internal
- Realizes: design.4, design.11
- Accept: every ratio is at least 4.5, and every step goes from the ground towards the text
- Rev: 3 — C26
- Was (rev 2): no shade was laid over an area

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
- Was (rev 1): Geist alone was carried

### design.b5 — Scrolling

`crate::scroll` holds `Scrolling`, the scrolling of one list: it keeps the scroll handle and puts the list in a box with its bar, which is the one of `crate::kit`. The bar is drawn after the list, from what the list measured in the same frame.

- Defines: Scrolling
- Visibility: interface
- Realizes: design.7
- Accept: a `#[gpui::test]` scrolls a list by its bar, both ways
- Rev: 2 — C16
- Was (rev 1): the bar was painted by this module

### design.b6 — GPUI Kit

`crate::kit` is the one module that names GPUI Kit. It sets the library up before the first window opens, gives it the pictures its controls are drawn with, and dresses what is taken from it: the scroll bar, shown always, the surface of a popup and the symbols. The drop-down `Select`, which lists any set that implements `Choice` and writes the chosen one, and the menu `Menu`, made of groups of rows, are the module's own on that surface: they draw their rows in one place, and handle their keys and the pointer, because the rows of the library are rounded like the list around them. The sizes of the lists grow with the text and are whole numbers; the drop-down opens under its field, or over it where the status bar is in the way. The theme of the library takes the colours, roundings and fonts in use whenever the appearance or the interface file changes.

- Defines: Select, Choice, Menu, Group, Row
- Visibility: interface
- Realizes: design.2, design.3, design.7, design.10
- Accept: a search of the other modules for `gpui_kit` finds nothing; a `#[gpui::test]` finds the colours of each variant in the theme of the library; pictures of the real window show the bar, the list and the menu in the colours and sizes of the theme
- Rev: 5 — C24
- Was (rev 4): the drop-down was the library's
- Was (rev 3): the menu was the library's, its rows and their keys included
- Was (rev 2): the menu was not taken
- Was (rev 1): the scroll bar was the only control taken

### design.b7 — Symbols

`crate::icons` draws a symbol of the Windows icon font `Segoe Fluent Icons`, or of `Segoe MDL2 Assets` where it is absent, in a box as wide and high as its size. The font draws its symbols in the middle of that box, while the line of a text is taller and leaves them above the middle of what holds them.

- Defines: icon
- Visibility: internal
- Realizes: design.8
- Accept: a `#[gpui::test]` finds the box of a symbol as high as its size; a picture of the real window shows the symbols of the title strip in its middle
- Rev: 1 — C18
