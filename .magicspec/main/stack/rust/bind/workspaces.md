# workspaces — binding for rust

## Interface

Modules `crate::workspaces` (what is open and shown, callable without GPUI) and `crate::tab_strip` (the strip) in `crates/cronus-desktop`.

## Units

### workspaces.b1 — Open workspaces

`Workspace` is `Home` or `Project(usize)`, the place of a project among the open ones. `Workspaces` keeps the folders of the open projects in their order and the shown workspace, and has `open`, `show` and `close`; `name(at)` gives the name of a project among the others. There is no state without a shown workspace, because `Home` is always one. Nothing here reads the disk.

- Defines: Workspace, Workspaces
- Visibility: interface
- Realizes: workspaces.2, workspaces.3, workspaces.4, workspaces.5
- Accept: unit tests open and close in every case workspaces.4 and workspaces.5 name, and tell two folders of one name apart
- Rev: 3 — C38

### workspaces.b2 — The strip

`TabStrip` is a view that `Shell` draws at its edge of the content area while the settings are closed. It hands what is open to `kit::Tabs` and does what the person asks for there; the entries of the menu of a tab are made when the menu opens. It brings the shown tab into sight after every change and after every change of the size of the window, of the place or of whether the button of the list is there. It holds that last answer, which `kit::Tabs` gives after it has measured how far the tabs go past their place. It tells `kit::Tabs` what part of the window the menus stay inside. The button that adds dispatches `Run` with `project.add`, so that it does what the menu and the keys do. `close_menu` closes an open menu from outside by giving the tabs another identity, since the library offers no call for it.

- Defines: TabStrip
- Visibility: interface
- Realizes: workspaces.1, workspaces.2, workspaces.3, workspaces.5, workspaces.6, workspaces.7
- Accept: `#[gpui::test]`s find the places of the tabs and the buttons, copy a path and close tabs from the menu, open the palette over an open menu, and at two sizes of the window find the shown tab in sight with more tabs than fit, at the top and at a side; a test opens the menus at every place in the smallest window and finds nothing they paint outside the content area; pictures of the real window show the strip, the menu and the list at the four places in both variants
- Rev: 5 — C36

### workspaces.b3 — The tabs of the library

`kit::Tabs` is made of the parts of GPUI Kit. A tab is `gpui_kit::base::Tab`, which gives the keys, the chosen state and what assistive technology reads, with a look of the product: an `Icon`, the name, and after it a ghost `Button` with `EllipsisVertical`, clear until the tab's group is hovered, its menu is open or the keyboard is on it. `Tab` of the component library is not used: it sets square corners and a line at each side on itself, over whatever it is given. The tabs stand in `gpui_kit::base::Tabs`, which moves the keyboard by the arrows of its axis: side by side above and below, in a row that scrolls across and draws one line on the side of the workspace, under the tabs; one under another at a side, scrolling in `Scrolling`. The row and the column take `theme::TABS_INSET` of room at their left edge, inside their own line, so that the line under a row reaches the edge. `TabBar` of the library is not used: it always draws a line under itself. The button with three dots is rounded to a circle by `ButtonRounded::Size`, whatever the roundings. The three buttons that have no words, the dots, the plus in a row and the list, are wrapped in `kit::Tipped`, and the plus is given the action of `project.add` so that its tip tells the keys. At a side the button that adds is a square ghost `Button` of the height of a tab, its picture and its name laid out as those of a tab. A `canvas` after the tabs reads how far their `ScrollHandle` goes past its place; in a row the room of the button of the list is taken off while the button is there, so that the answer does not turn with every drawing. The name is `kit::running` with the size of ordinary text, and an entry of a menu is a `PopupMenuItem::element` with `kit::running` in the text of a menu, no wider than 280 units. The button of a tab and the button of the list open a `PopupMenu` in a `Popover` given the content area as its boundary, because `DropdownMenu` of the library keeps a menu inside the whole window only. The theme of the library takes the colours of a tab from ours.

- Defines: Tabs, TabAction, Pinned, Adds
- Visibility: interface
- Realizes: workspaces.1, workspaces.3, workspaces.6, workspaces.7
- Accept: the tests of workspaces.b2; a `#[gpui::test]` finds the button of the list only while the tabs do not fit, also at a window that fits them to the pixel, and a tab between its two widths; a unit test finds the button with three dots clear until its menu is open; a `#[gpui::test]` finds the colour of the chosen tab of each variant in the theme of the library
- Rev: 8 — C43

### workspaces.b4 — Asking for folders

`Shell::add_project` is the handler of `project.add`. It calls `App::prompt_for_paths` for folders, several at once, which is the dialog of Windows, waits for the answer in a task, then leaves the settings and hands the folders to the strip. A dialog that cannot be shown is logged.

- Defines: —
- Visibility: internal
- Realizes: workspaces.4
- Accept: `#[gpui::test]`s answer the dialog with folders, with nothing, and from the settings
- Rev: 1 — C29

### workspaces.b5 — Place of the strip

`interface::TabsPlace` is an enum `Top`, `Bottom`, `Left`, `Right`, read by `serde` as the key `tabs` of `Interface`, `Top` when the key is left out; the file Cronus writes gains the key with its comment, and a file that exists is not touched. `ChosenPlace` holds the choice with the place the file named at that moment, as `DraggedWidth` does for the side panel, and `tabs_place` gives the one in force. `Shell` puts the strip before or after the workspace, in a column or a row, and `kit::Tabs` takes the shape of its tabs from the place (workspaces.b3). The choice on the settings page is a `kit::Select` of `TabsPlace`.

- Defines: TabsPlace, ChosenPlace, tabs_place
- Visibility: interface
- Realizes: workspaces.8, settings.6, settings.7
- Accept: a unit test of `tabs_place` and of a file without the key; `#[gpui::test]`s find the strip at each place, by the settings and by the file, at two sizes of the window
- Rev: 2 — C34

### workspaces.b6 — Keeping the projects

The paths of `Workspaces` and the shown one are written without GPUI to a file of their own beside the choices of the settings, with the version of its form, through a temporary file and a rename, after every change; a path is stored so that one that is not valid Unicode is not changed. At the start a task away from the window looks whether each folder is there, so that a slow disk does not hold up the first picture. The pairs of folders and picture names of workspaces.b7 are written in the same file.

- Defines: —
- Visibility: internal
- Realizes: workspaces.9, commands.4
- Accept: unit tests over a temporary directory: a round trip, a missing file, a damaged file, a missing folder, the pictures with their folders and the entries that are left out; a `#[gpui::test]` starts with kept projects
- Rev: 2 — C32

### workspaces.b7 — Pictures of projects

`project_pictures` has no GPUI in it. It reads the file with the `image` crate, with the formats PNG, JPEG, GIF, WebP and BMP, under limits on the size of the file, the sides and the memory, shrinks a picture over 128 pixels on a side with its proportions and writes it as a PNG under a name of its own, beside the file of workspaces.b6, through a draft and a rename. `kept_projects` holds the pairs of a folder and the name of its copy under `pictures`, and leaves out a name that is not one plain file name. `TabStrip` asks the dialog for one file (`choose_picture`), reads it away from the window (`give_picture`), sets or takes back the pair (`set_picture`), which removes the copy it replaces, tells the person in a message of the window (`Window::prompt`) when the file is refused, and gives the file of a workspace to the views (`picture_of`); its menu has no entry for it. The two buttons are on the card of `ProjectSettings` (workspaces.b12), which is there only where the place of the copies is known. `kit::given_picture` draws the copy with the image element, whole in a box of the size of the glyph on the tab, rounded as a detail, and of the size of the picture in the head of the panel, rounded as a control, with the folder or the letters where the file cannot be read.

- Defines: project_pictures, given_picture
- Visibility: internal
- Realizes: workspaces.10
- Accept: unit tests over a temporary directory: each format, a text file named as a picture, a picture under another extension, an empty file, a folder, the limits at and over their edge, the proportions, copies apart, the pairs in the file and a name that leads out; `#[gpui::test]`s find no entry for a picture in the menu of a tab, give a picture from the page with the dialog answered, find it on the tab, in the head and on the card, take it back, refuse a text file, restart, close and open again, and show the sign over it
- Rev: 2 — C67

### workspaces.b8 — The shown workspace

`WorkspaceView` is a view that `Shell` draws in what the strip leaves of the content area. It reads the open workspaces from `TabStrip`, observes it, and draws the same for `Home` and for a project, which differ in their picture, name and second line. It hands its panel and its content to `side_panel::SidePanel::beside`, which the settings page uses as well (settings.b8), with the width of the window less `kit::TABS_COLUMN` while the strip is at a side. `kit::project_picture` is `Avatar` of the component library, given the name with a space between its words, since the library splits at spaces only; `kit::home_picture` is a house of the icon font on the shade of a control. Under the head stands `side_panel::search_button`, which the settings page uses as well, with `Search` for the word on it and `Search project` for assistive technology; the view keeps its focus handle as a stop of the Tab key. Its panel is made by `SidePanel::project`, which stands at the side chosen in the settings (settings.b10).

- Defines: WorkspaceView, project_picture, home_picture
- Visibility: interface
- Realizes: workspaces.11, workspaces.12
- Accept: `#[gpui::test]`s go from one project to another and to the home workspace, measure the panel and the content at the four places and two sizes of the window and at both sides, and drag the edge; a unit test splits names into words; pictures of the real window show the panel in both variants
- Rev: 3 — C58

### workspaces.b9 — The features of the panel

`features::Feature` is an enum `Dashboard`, `Chat`, `Kanban`, `Schedule` with its name as a `Text`, its symbol from the icon fonts and the name tests find it by. `WorkspaceView` keeps the open one and a focus handle for each entry, which are stops of the Tab key after the search, and draws the entries in the shape of an entry of the settings (`side_panel::entry`) inside a `Scrolling` area under the search. Pressing an entry sets the open feature; the content shows its name as a heading and the text of an unbuilt section.

- Defines: Feature
- Visibility: internal
- Realizes: workspaces.13
- Accept: `#[gpui::test]`s find the four entries in order, open each by a press and by the keyboard, and scroll them in a window that is too low while the search stays; pictures of the real window show them in both variants
- Rev: 1 — C47

### workspaces.b10 — The foot of the panel

`workspace_footer::foot` draws the foot under the scrolling entries of `WorkspaceView`: a row with a line above, the buttons of the symbol font with a tip (`kit::tip`) at its start, the gear is shaded with `palette.hover` and lettered in the primary colour while `Workspaces::settings_open` says so for the workspace, and its press then closes them through `TabStrip::set_settings_open`, the help one a circle with a question mark in it (`e9ce`) of the same line as the gear and the group of `player::player` at its end. `workspaces::RunState` (`Running`, `Paused`, `Stopped`, the last by default) knows what each button leads to (`after_run_or_pause`, `after_stop`, `can_stop`) and is kept for each project and for the home workspace inside `Workspaces`, which gives and sets it and drops it with its project; `TabStrip::run_or_pause` and `TabStrip::stop` change it for the workspace they are given and notify the views. The sizes of the buttons are in the table of the layout. The view keeps a focus handle for each button, as stops of the Tab key after those of the entries; the one of the button that stops takes its place in the order only while there is something to stop.

- Defines: RunState, foot
- Visibility: internal
- Realizes: workspaces.14
- Accept: `#[gpui::test]`s measure the foot at the four places and two sizes of the window, press the buttons through every change of state in two workspaces and reach them with the keyboard; unit tests give the changes of state and keep and drop the states with the projects; pictures of the real window show the foot in both variants; a `#[gpui::test]` finds the gear shaded with the pointer elsewhere while the settings of the project are open, and a second press closes them
- Rev: 4 — C66

### workspaces.b11 — The sign on a tab

`kit::Sign` is a symbol of the icon font and its words. `kit::Tabs` takes one optional sign for each project and one for the pinned tab; `kit/tabs.rs` draws it, in a box as large as the picture it replaces, in place of the picture, with the words as a tip. `TabStrip` makes the signs from `Workspaces::run_state`: a triangle for `Running`, two bars for `Paused`, none for `Stopped`. An entry of the menu of a tab, `TabAction::Item`, may carry an `IconName` that the library draws before its words, and may be dimmed, which the library passes over with the keys. `TabStrip` gives the player two entries, `Run`, `Pause` or `Resume` with a triangle or two bars and `Stop` with a square, dimmed while stopped, and a press runs `run_or_pause` or `stop` for the project of the tab; the library closes the menu after a press. The pinned tab of the home workspace has the button of three dots and the same menu less the folder entries and `Close`, and its sign takes the place of the house, as on the others.

- Defines: Sign
- Visibility: internal
- Realizes: workspaces.15
- Accept: `#[gpui::test]`s press the buttons of the foot and the entries of the menu and find the sign of the tab in the place of the picture, with the name and the tab where they were, then not, and find the dots and the menu of the home tab and its sign in place of the house; pictures of the real window show them
- Rev: 4 — C59

### workspaces.b12 — The settings of a project

`project_settings::ProjectSettings` is a view that `WorkspaceView` draws in place of the content while `Workspaces::settings_open` says so for the shown workspace. It draws a `SidePanel` of its own, `project-settings-panel`, with `Back to project` and one entry, over a `Scrolling` list, beside a page with a heading and, for a project, the card of its picture, built with `settings_page::card` and `note`, with the picture as it is now, the note and the buttons `Choose picture...` and, while there is a picture, `Remove picture` (`page_button`, a control with a stop of the Tab key each), and, for the home workspace, `This section is not built yet.`; the room it gives the panel is what the window leaves beside the panel of the project (`workspace_view::room_beside_panel`). `SidePanel` tells its edge by name, so that a drag moves only the panel whose edge was taken, and `SidePanel::nested` keeps a width of its own for the panel, which starts as the shared width and is not written to the settings, and stands at the side of the interface file, as the panels of the settings do, whatever side the panel of the project was put at. Under the way back stands `side_panel::search_button` with the command `project.search-settings`, which `Shell::search_project_settings` carries out by opening the settings of the shown workspace and the palette with `Scope::ProjectSettings`; `project_settings_index` lists the sections for it, and `GoToProjectSection` closes the palette and leaves the settings open. `TabStrip::set_settings_open` shows the workspace and opens or closes its settings; the shell takes Escape to close them when the settings of the application are not open.

- Defines: ProjectSettings
- Visibility: internal
- Realizes: workspaces.16, palette.1
- Accept: `#[gpui::test]`s open the settings from the foot, from the menu of a tab that is not shown and from the home workspace, measure the two panels and the page, close them by the button and by Escape, and drag the edge of each panel stepwise to see that the other stays, put the panel of the project at each side and find the panel of the settings at the left, open the search by its button and by the command, and find the section in it; unit tests find the section by its name in either language; pictures of the real window show the page at both sides; `#[gpui::test]`s press the buttons of the card, with the dialog answered, and find that `Remove picture` stands only while there is a picture and that the home workspace has no card
- Rev: 4 — C67

### workspaces.b17 — Moving a tab

`Workspaces::move_project(from, to)` takes the project at `from` out of the list and puts it at `to`, with its slot, and the shown workspace follows the project it was; an index that is not there, or the same two, change nothing. `TabStrip::move_project` makes the move through its one funnel for changes, so the kept projects are written. `kit::Tabs` takes `moved`, called with the two places. In `kit/tabs.rs` each tab of a project is a source with `on_drag` of a `DraggedTab` that holds its place, drawn while carried by the view `DragGhost`, centred across the pointer and set off the strip towards the content; and holds two zones laid over its halves, one at each end, that take `on_drop` and show the line through `drag_over`: a border of the accent colour along their outer side, with the roundings of the tab at its corners, and none where the place the zone stands for is the carried tab's own or the one just after it. The place a zone stands for is the place of its tab, or the one after it; the place a project takes is that place less one when it lies after the carried one. The pinned tab has neither.

- Defines: DraggedTab, DragGhost
- Visibility: internal
- Realizes: workspaces.17
- Accept: `#[gpui::test]`s carry a tab with the pointer stepwise over the halves of another and find the line, let go and read the order and the shown workspace, let go over the home tab, a button and nothing, carry at each place of the strip and press a tab without a move; unit tests move projects in the list and find the slots, the marks of folders not found and the shown workspace with them; a picture of the real window shows a tab being carried
- Rev: 1 — C65
