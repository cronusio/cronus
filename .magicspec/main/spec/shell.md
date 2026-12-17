# shell — Main window

Depends on: design

## Purpose

The window the person sees when Cronus starts. It is a surface to operate: a title strip, a content area and a status bar that look like one surface, and it gives every later part a place to stand.

## Requirements

### shell.1 — One window on start

Starting the program opens one window, titled `Cronus`, in the middle of the main display and in front of other windows. It is 1280 by 800 units, or as large as the free area of the display allows when that is smaller. The window draws its own title strip (shell.9) in place of the one of the operating system; its edges stay those of the operating system.

- Accept: after a start exactly one window is open; the system knows it by the name `Cronus`, its size is 1280 by 800 on a display that has the room, and there is one title strip, the one of the product
- Rev: 2 — C1
- Was (rev 1): The title, the edges and the buttons that minimise, maximise and close are those of the operating system.

### shell.2 — Resizing

The person can resize, maximise and restore the window. It cannot be made smaller than 640 by 400 units. After every change of size the title strip spans the full width of the window at its top edge, the status bar at its bottom edge, and the content area fills the space between with no gap and no overlap.

- Accept: at 640 by 400, 1280 by 800 and maximised, the title strip begins at the top edge, the status bar ends at the bottom edge, both are as wide as the window, and the content area begins where the strip ends and ends where the bar begins
- Rev: 2 — C1
- Was (rev 1): After every change of size the status bar spans the full width of the window at its bottom edge, and the content area fills the rest with no gap and no overlap.

### shell.3 — Closing

Closing the window ends the program. Nothing of it keeps running, and it ends with a result that reports success.

- Accept: after the window is closed by its button or by the operating system's keyboard shortcut, the operating system no longer lists the program as running after 2 seconds, and its result is success

### shell.4 — When the window cannot open

When the window cannot be opened, the program writes the reason to its log and ends with a result that reports failure. It does not stay running without a window.

- Accept: with an opening that is made to fail in a test, the log holds one error entry with the reason and the result is failure

### shell.5 — Empty content area

The content area is drawn in the ground colour of the design system. It holds nothing yet: no text, no picture and no control. While the settings are open (settings.1) they are shown in it.

- Accept: a picture of the window with the settings closed shows the content area in one colour from edge to edge
- Rev: 4 — C9
- Was (rev 3): the settings took the whole window instead of showing in the content area
- Was (rev 2): While no page was open in it, it held nothing; the settings page was the one page it could show.

### shell.6 — Status bar

The status bar is drawn in the ground colour, with no line between it and the content area in the main view (design.5). It shows one item, at its right end: the version of the running program, as in `0.1.0`, without the name of the product. The version is taken from the one place where it is declared. Under the pointer the item is shaded over the whole height of the bar and as far as the edge of the window. Pressing the version opens the version panel (shell.12).

- Accept: the text at the right end equals the declared version; after the declared version is changed and the program is built again, the new version is shown with no other edit; the shade of the item leaves no gap at the right edge; pressing it opens the panel
- Rev: 5 — C20
- Was (rev 4): the shade ended four units before the edge
- Was (rev 3): a line always set the bar off
- Was (rev 2): no line stood between the bar and the content area
- Was (rev 1): The status bar is drawn in the chrome colour with the separating line on its upper edge. It shows one item, at its right end: the name of the product and its version, as in `Cronus 0.1.0`. The status bar only informs; nothing in it reacts to the pointer.

### shell.7 — Status bar at narrow widths

The status bar keeps its height and shows its item on one line, uncut, at every allowed width of the window. A text too long for the width ends with `…` and never moves outside the bar.

- Accept: at 640 units the text `0.1.0` is whole; a version text of 200 characters ends with `…` inside the bar and the bar keeps its height
- Rev: 2 — C1
- Was (rev 1): at 640 units the text `Cronus 0.1.0` is whole.

### shell.8 — Assistive technology

Every control of the title strip and the version in the status bar has a name that assistive technology reads, and the status bar is announced as a status area. Tab moves the focus through the controls that can be used, in the order of the screen, the focused control is visibly marked, and Enter or Space operates it. The window buttons are reached through the commands of the operating system.

- Accept: the description that assistive technology reads from the window holds each control with its name and a status area; pressing Tab visits the main menu and the version, skips a dimmed button, and marks the focused one
- Rev: 2 — C1
- Was (rev 1): The status bar is announced as a status area whose name is the text it shows. The window holds nothing that takes the keyboard focus.

### shell.9 — Title strip

A strip runs along the whole top edge of the window in the ground colour, with no line under it in the main view (design.5). At its left end, in this order: the logo, the button of the main menu, back and forward. At its right end: minimise, maximise or restore, and close. The three act as the buttons of the operating system do, the arrangements it offers on its own maximise button included. Dragging an empty part of the strip moves the window; a double click on it maximises or restores. A button under the pointer is marked, close in the danger colour. The logo is the mark of the previous generation, a light letter C on a dark square.

- Accept: each of the three buttons does what its name says; dragging an empty part moves the window and a double click there maximises it and restores it; a press on a control of the strip does not move the window
- Rev: 3 — C15
- Was (rev 2): a line always set the strip off
- Was (rev 1): no line stood under the strip
- Assumption: the old mark serves until a new one is made — if wrong: only the picture of the logo changes

### shell.10 — Main menu

The button with three horizontal dots opens a list under it of the groups `File`, `Edit`, `View`, `Window` and `Help`, each opening a list of its entries beside it. `File` holds `Settings`, which opens the settings (settings.1), and `Exit`, which closes the application. `View` holds `Full screen`, which fills the screen with the window and gives it back. Every other entry stands for a feature that does not exist yet: choosing it closes the menu and does nothing else. An entry that has a keyboard shortcut states it at its right (shell.13). Escape, a press outside the menu or a second press on the button closes it and does nothing else. The arrow keys move through the groups and entries, Enter or the right arrow enters a group, the left arrow leaves it, Enter chooses an entry, and the focus returns to the button.

- Accept: the menu opens with its five groups; `File` then `Settings` shows the settings, `File` then `Exit` closes the application and `View` then `Full screen` fills the screen; any other entry and each way of closing leave the content area as it was
- Rev: 3 — C10
- Was (rev 2): no entry stated a keyboard shortcut, and `Full screen` did nothing
- Was (rev 1): the list held `Settings` alone

### shell.11 — Back and forward

Back and forward move through the tabs the person visited most recently, as those of a web browser do. While there is nowhere to go, a button is shown dimmed and does nothing. This version has no tabs, so both are always dimmed.

- Accept: both buttons are shown dimmed, pressing them changes nothing and Tab does not stop on them
- Rev: 1 — C1

### shell.12 — Version panel

Pressing the version in the status bar opens a small panel above it with the name of the product, the running version and a button `Check for updates`. Nothing is contacted until that button is pressed, and the request carries nothing about the person or their files. The panel shows where the check stands: not checked; checking, with the button unavailable; up to date; a newer version, with its number and a link to its notes that opens in the browser of the person; no release published yet; or that the check failed, after which it can be pressed again. A release is newer when its version number is higher. Escape, a press outside or a second press on the version closes the panel.

- Accept: with the source of releases replaced in a test, each of the states is reached and shows what it states; without a press on the button nothing is requested
- Rev: 1 — C1

### shell.13 — Keyboard shortcuts

`Ctrl+,` opens the settings, `Ctrl+Q` closes the application and `F11` fills the screen with the window and gives it back. A combination follows the place of its key on the keyboard, so it works in a layout without Latin letters. The menu states beside each entry the keys it is or will be reached by; the keys of a feature that does not exist yet do nothing.

- Accept: each of the three does what it says, in a Latin and in a non-Latin layout; the menu states them beside their entries
- Rev: 1 — C10

### shell.14 — The strips are always seen

The title strip and the status bar are seen in every state of the window. A page, a dialog, a list or anything else laid over the window stays between them.

- Accept: with each list and panel of the window open at its smallest size, both strips are uncovered
- Rev: 1 — C13
