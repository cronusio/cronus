# design — binding for rust

## Interface

Module `crate::theme` in `crates/cronus-desktop/src/theme.rs`. It holds constants and functions without state, all `pub(crate)`.

## Units

### design.b1 — Theme values

`theme::Palette` is a plain struct of `gpui::Rgba` fields, one for each name: `ground`, `surface`, `line`, `hover`, `danger`, `text_primary`, `text_secondary`. `theme::DARK` and `theme::LIGHT` hold the two variants of `Cronus`; `theme::palette() -> Palette` gives the one in use, which is `DARK` until the appearance can be chosen. Sizes are `f32` constants in logical pixels: `TITLE_STRIP_HEIGHT` 32.0, `WINDOW_BUTTON_WIDTH` 46.0, `STATUS_BAR_HEIGHT` 26.0, `STATUS_BAR_PADDING` 12.0, `MENU_ENTRY_HEIGHT` 28.0, `LINE_THICKNESS` 1.0, `TEXT_SMALL` 12.0; a size or colour is added here when the first element needs it. No font family is set. No other module writes a colour, a text size or a size of the strips of its own; the size of the window belongs to `shell`.

- Defines: Palette, DARK, palette, TITLE_STRIP_HEIGHT, WINDOW_BUTTON_WIDTH, STATUS_BAR_HEIGHT, STATUS_BAR_PADDING, TEXT_SMALL
- Visibility: interface
- Realizes: design.1, design.2, design.3, design.5
- Accept: compiles; a unit test compares each value with the table, and a search of the other modules for `rgb(` and `rgba(` finds nothing
- Rev: 2 — C1

### design.b2 — Contrast check

A test-only function in the test module of `theme.rs` computes the WCAG contrast ratio of two opaque colours. The tests apply it to `text_secondary` on `chrome` and on `ground`.

- Defines: —
- Visibility: internal
- Realizes: design.4
- Accept: both ratios are at least 4.5, and black on white gives 21

### design.b3 — Colour schemes

`theme::Scheme` is an enum of the four schemes; each gives a `Palette` for a dark and a light variant, as constants in `theme.rs`.

- Defines: Scheme
- Visibility: interface
- Realizes: design.6
- Accept: a unit test reads every palette of every variant and finds both contrast ratios at 4.5 or more
- Rev: 1 — C1
