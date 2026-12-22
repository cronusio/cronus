# palette — binding for rust

## Interface

Module `crate::palette` in `crates/cronus-desktop`. `palettes.rs`, with an `s`, holds the colours of the themes and has nothing to do with it.

## Units

### palette.b1 — The palette in the window

`Shell` holds an `Option<Entity<CommandPalette>>` and draws it inside the content area, over the page, so that it cannot cover the strips. It is made anew at every opening, which is what empties the field, and keeps the `FocusHandle` that had the focus before. `commands::run` closes it, gives the focus back and only then calls the handler, whether the command was asked for by a row or by its keys. It is made with a `Scope`, the commands, the settings, the settings of the shown project what the shown project holds, whose list is empty for now, or the values of the command of a name, put into a `Registry` of their own so that they are found as commands are; `commands::run` stops after closing the palette when the command asked for opens the same scope, and goes on when it opens the other. In the settings its rows ask for `GoTo` (settings.b9), in the settings of a project for `GoToProjectSection` (workspaces.b12). A layer over the whole window behind it takes a press outside.

- Defines: CommandPalette
- Visibility: interface
- Realizes: palette.1, palette.2, palette.3, palette.4, palette.7
- Accept: `#[gpui::test]`s open it over the main view, the settings and the open menu, close it in each way, run a command by Enter and by a press, and find the focus where it was; its box lies between the strips at the smallest size
- Rev: 5 — C78

### palette.b2 — The field and the list

`kit::Finder` gives the field and the list: the `Command` of GPUI Kit without its border, inside a box of ours, with an `Input` of the library as its header in place of its own field, whose height and text size cannot be set. The owner draws it anew after every change of the text and hands it the rows. The rows are ours by its `child`: the title, what it was found by and the combination from `Keys`, because the library would show the keys of the layout in use. Its rows have the rounding of a control and its box that of a block, which is what design.10 asks, so nothing of it is drawn anew. Escape is taken before the library sees it. A row that is in force ends with a check. The row to start at is given to the list after its first drawing, because it knows its rows only then. The line height of the list is set to that of a row, because the library takes a row for as high as a line of text until it has measured it. The bar of its list is set to be shown always in the theme of the library.

- Defines: —
- Visibility: internal
- Realizes: palette.2, palette.4, palette.5, palette.6, design.7
- Accept: a `#[gpui::test]` types into the field, moves the choice around both ends and reads the rows; pictures of the real window show the rows in the sizes of design.3 and the shade of the chosen one; the tree of assistive technology holds what palette.6 states
- Rev: 2 — C78
