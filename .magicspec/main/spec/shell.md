# shell — Main window

Depends on: design

## Purpose

The window the person sees when Cronus starts. It is a surface to operate: a title strip, a content area and a status bar that look like one surface, and it gives every later part a place to stand.

## Requirements

### shell.1 — One window on start

Starting the program opens one window, titled `Cronus`, in front of other windows. It stands as it was left (shell.17); the first time it is in the middle of the main display and 1280 by 800 units, or as large as the free area of the display allows when that is smaller. The window draws its own title strip (shell.9) in place of the one of the operating system; its edges stay those of the operating system.

- Accept: after the first start exactly one window is open; the system knows it by the name `Cronus`, its size is 1280 by 800 on a display that has the room, and there is one title strip, the one of the product
- Rev: 3 — C75

### shell.2 — Resizing

The person can resize, maximise and restore the window. It cannot be made smaller than 640 by 400 units. After every change of size the title strip spans the full width of the window at its top edge, the status bar at its bottom edge, and the content area fills the space between with no gap and no overlap.

- Accept: at 640 by 400, 1280 by 800 and maximised, the title strip begins at the top edge, the status bar ends at the bottom edge, both are as wide as the window, and the content area begins where the strip ends and ends where the bar begins
- Rev: 2 — C1

### shell.3 — Closing

Closing the window ends the program. Nothing of it keeps running, and it ends with a result that reports success.

- Accept: after the window is closed by its button or by the operating system's keyboard shortcut, the operating system no longer lists the program as running after 2 seconds, and its result is success

### shell.4 — When the window cannot open

When the window cannot be opened, the program writes the reason to its log and ends with a result that reports failure. It does not stay running without a window.

- Accept: with an opening that is made to fail in a test, the log holds one error entry with the reason and the result is failure

### shell.5 — Content area

The content area is drawn in the ground colour of the design system. At its top it holds the strip of tabs (workspaces.1). The workspace under it holds nothing yet: no text, no picture and no control. While the settings are open (settings.1) they are shown in it.

- Accept: a picture of the window with the settings closed shows the content area under the strip of tabs in one colour from edge to edge
- Rev: 5 — C29

### shell.6 — Status bar

The status bar is drawn in the ground colour, with a thin line between it and the content area (design.5). It shows one item, at its right end: the version of the running program, as in `0.1.0`, without the name of the product. The version is taken from the one place where it is declared. Under the pointer the item is shaded over the whole height of the bar and as far as the edge of the window. While a newer version is known, a small dot in the accent colour stands before the number, and assistive technology reads which version it is; the number keeps its place and its width. A look that runs or fails does not take the dot away; an answer that nothing is newer does. Pressing the version opens the version panel (shell.12).

- Accept: the text at the right end equals the declared version; after the declared version is changed and the program is built again, the new version is shown with no other edit; the shade of the item leaves no gap at the right edge; pressing it opens the panel; the dot is there after an answer with a newer version and not after any other, and the number is not cut at the smallest window
- Rev: 7 — C96

### shell.7 — Status bar at narrow widths

The status bar keeps its height and shows its item on one line, uncut, at every allowed width of the window. A text too long for the width ends with `…` and never moves outside the bar.

- Accept: at 640 units the text `0.1.0` is whole; a version text of 200 characters ends with `…` inside the bar and the bar keeps its height
- Rev: 2 — C1

### shell.8 — Assistive technology

Every control of the title strip and the version in the status bar has a name that assistive technology reads, and the status bar is announced as a status area. Tab moves the focus through the controls that can be used, in the order of the screen, the focused control is visibly marked, and Enter or Space operates it. The window buttons are reached through the commands of the operating system.

- Accept: the description that assistive technology reads from the window holds each control with its name and a status area; pressing Tab visits the main menu, the strip of tabs (workspaces.7) and the version, skips a dimmed button, and marks the focused one
- Rev: 3 — C29

### shell.9 — Title strip

A strip runs along the whole top edge of the window in the ground colour, with no line under it in the main view (design.5). At its left end, in this order: the logo, the button of the main menu, back and forward. At its right end: the button of the settings, drawn as a gear, then minimise, maximise or restore, and close. Pressing the gear opens the settings of the application as the entry `Settings` of the main menu does (shell.10); while they are open the gear is shaded as under the pointer (design.11), and pressing it then closes them, as `Back to app` does. The three window buttons act as the buttons of the operating system do, the arrangements it offers on its own maximise button included. Dragging an empty part of the strip moves the window; a double click on it maximises or restores. A button under the pointer is marked, close in the danger colour. The logo is the mark of the previous generation, a light letter C on a dark square.

- Accept: each of the three buttons does what its name says; pressing the gear opens the settings and shades it, pressing it again closes them and takes the shade away, and it opens them once more after that; dragging an empty part moves the window and a double click there maximises it and restores it; a press on a control of the strip does not move the window
- Rev: 5 — C66
- Assumption: the old mark serves until a new one is made — if wrong: only the picture of the logo changes

### shell.10 — Main menu

The button with three horizontal dots opens a list under it of the groups `File`, `Edit`, `View`, `Window` and `Help`, each opening a list of its entries beside it. `File` begins with `Open Project...`, which opens a project (workspaces.4), and `Create Project...`, which makes a new one (workspaces.22), and holds `Settings`, which opens the settings (settings.1), and `Exit`, which closes the application. `View` begins with `Command palette`, which opens the palette (palette.1), and holds `Full screen`, which fills the screen with the window and gives it back. `Help` holds `Documentation`, `What's New`, `Report a Problem` and `Check for Updates`, which do what the menu of help does (workspaces.25). Every other entry stands for a feature that does not exist yet: choosing it closes the menu and does nothing else. An entry that does something is a command and shows its title and, at its right, its combination (commands.1). An entry of a missing feature states the keys it will have, where it will have any (shell.13). While the lists are open the button is shaded as under the pointer (design.11). Escape, a press outside the menu or a second press on the button closes it and does nothing else. The arrow keys move through the groups and entries, Enter or the right arrow enters a group, the left arrow leaves it, Enter chooses an entry, and the focus returns to the button.

- Accept: the menu opens with its five groups; `File` then `Open Project...` asks for a folder, `File` then `Create Project...` shows the dialog, `File` then `Settings` shows the settings, `File` then `Exit` closes the application, `View` then `Command palette` opens the palette and `View` then `Full screen` fills the screen; any other entry and each way of closing leave the content area as it was; the button is shaded with the pointer elsewhere while the menu is open and not after it is closed
- Rev: 9 — C81

### shell.11 — Back and forward

Back and forward move through the tabs the person visited most recently, as those of a web browser do. While there is nowhere to go, a button is shown dimmed and does nothing, and Tab does not stop on it. The side buttons of a mouse and the keys (shell.13) do the same as the two buttons, and both are commands (commands.1). Showing another tab in any way is a step, and ends the way forward; opening several projects at once is one step. A closed project is left out of the way, and no step leads to the tab that is shown already. An open menu closes first. While the settings of the application are open, back leaves them for the tab they lie over, and there is no way forward. The last 100 steps are kept while the program runs; a start has no way behind it.

- Accept: after three tabs were shown one after another, back shows the second and the first and is then dimmed, and forward shows the second and the third and is then dimmed; showing another tab after a step back dims forward; the keys and the side buttons of a mouse do the same; a closed project is not shown again; with the settings of the application open, back closes them and the same tab is shown; after a restart both are dimmed, a press on them changes nothing and Tab does not stop on them
- Rev: 3 — C71

### shell.12 — Version panel

Pressing the version in the status bar opens a small panel above it with the name of the product, the running version and a button `Check for updates`. Nothing is contacted until that button is pressed, the command `help.check-updates` is asked for, which opens the panel and begins the check, or the person has allowed Cronus to look by itself (delivery.5), and the request carries nothing about the person or their files. The panel shows where the check stands: not checked; checking, with the button unavailable; up to date; a newer version, with its number, a link to its notes that opens in the browser of the person and what delivery.7 and delivery.9 say of getting it; no release published yet; or that the check failed, after which it can be pressed again. A release is newer when its version number is higher. While the panel is open the version is shaded as under the pointer (design.11). Escape, a press outside or a second press on the version closes the panel.

- Accept: with the source of releases replaced in a test, each of the states is reached and shows what it states; without a press on the button, the command or the permission nothing is requested; the version is shaded with the pointer elsewhere while the panel is open and not after it is closed
- Rev: 4 — C95

### shell.13 — Keyboard shortcuts

`Ctrl+Shift+P` opens the palette, `Ctrl+O` opens a project, `Ctrl+Shift+N` creates one, `Ctrl+,` opens the settings, `Ctrl+F` opens the search of the settings, `Ctrl+Q` closes the application, `Alt+Left` and `Alt+Right` go back and forward (shell.11) and `F11` fills the screen with the window and gives it back. They are the combinations of the commands (commands.2). A combination follows the place of its key on the keyboard, so it works in a layout without Latin letters. The menu states beside each entry the keys it is or will be reached by; the keys of a feature that does not exist yet do nothing.

- Accept: each of the nine does what it says, in a Latin and in a non-Latin layout; the menu states those of its entries beside them
- Rev: 7 — C74

### shell.14 — The strips are always seen

The title strip and the status bar are seen in every state of the window. A page, a dialog, a list or anything else laid over the window stays between them.

- Accept: with each list and panel of the window open at its smallest size, both strips are uncovered
- Rev: 1 — C13

### shell.15 — Icon of the application

The running application has an icon of its own in the operating system: on its button in the taskbar, in the list of windows that is shown when switching between them, and on the file of the program in a folder. It is the mark of the title strip (shell.9): a light capital C in the bold type of the interface on a dark rounded square that fills the picture, the corners rounded by a third of its side, in the same two colours in the light and the dark scheme, and, from 32 pixels up, with a faint light edge so that the square is seen on a dark ground. The file holds pictures of 16, 20, 24, 32, 40, 48, 64, 128 and 256 pixels, each drawn at its size and not scaled from another.

- Accept: a test finds in the icon file a picture of each size the system asks for, each a PNG, and the resource that names the icon by the number 1, which is the one the window asks for; the window of the started program carries the icon at its large and small size; a picture shows the icon at each size over a dark and a light ground
- Rev: 1 — C42
- Assumption: the mark of the previous generation serves until a new one is made (shell.9) — if wrong: the file is drawn again and nothing else changes

### shell.16 — A log that tells about Cronus

The log of the program holds what happened to Cronus, from information up, with its time, its level and where it came from. Reports of the libraries that only tell the state of the machine or the way a library looks at things, and that come at every start whatever the program does, are left out: that the debug layer of DirectX is missing in a development build, that the component library probes the text system with a font that cannot exist, that the developer tools ask for a font called `monospace`, and which font the system has for programs that carry none. Every other report, also of the same libraries and of the same kind, such as a font that the program itself needs and does not get, stays.

- Accept: a test finds each of the four reports, as the libraries write them, missing from the log and another failure to load a font present; a started development build logs only information at start
- Rev: 2 — C70

### shell.17 — The window opens as it was left

The window opens with the size and at the place it had when it was closed, on the same display, and fills the display when it did. A window that fills the display goes back, when it is restored, to the size and the place it had before. One that is closed while it is minimised opens as it was before that, and so does one that is closed in full screen: neither is a state to start in. The place is kept on the device a moment after each change and at the end, so that a program that is ended from outside does not lose it.

A place is used only where the window can be reached: its display is there, the window is no larger than it, and its middle and its top edge are on it. Otherwise the window opens in the middle of the display it was on, or of the main one when that is gone, with its size as far as there is room. A stored place that cannot be read counts as none, with a line in the log.

- Accept: after moving, resizing, maximising, minimising from the maximised state and full screen, the window opened again stands to the pixel where this unit says; three starts in a row do not move it; it is kept when the window is closed at once after a change, when the program is left by its command, and when it is ended from outside a second after a change; a place mostly outside the display or on a display that is gone gives the middle; the window is not seen in another size before it fills the display
- Rev: 1 — C75
- Assumption: a window that Windows holds at a half of the display opens with the size and the place it had before that, as the programs of Windows do — if wrong: the place it is seen at is kept instead
