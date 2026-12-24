# settings — Settings

Depends on: design, shell

## Purpose

The page where the person sets how Cronus looks and speaks, and the keeping of what they chose.

## Requirements

### settings.1 — Settings of the application

The settings take the place of the content area; the title strip and the status bar stay as they are in the main view. A side panel begins with `Back to app`; it and Escape bring the main view back. Opening the settings while they are open changes nothing. What is opened anew shows the general section.

- Accept: with the settings open the main menu and the version can be used; after they are left by either way the main view is as before
- Rev: 3 — C9

### settings.2 — Colour scheme

In the appearance section, under the heading `Color scheme`, the person chooses one of `System`, `Dark` and `Light`, each shown as a small picture of the window in the colours of the theme in use, the system one half in each. Every part of a picture keeps its rounded corners. The chosen one is marked. The choice applies to the whole window at once. With `System` the window follows the appearance of the operating system, also when that changes while Cronus runs.

- Accept: each choice gives its colour scheme without a restart; with `System`, changing the appearance of the operating system changes the window
- Rev: 3 — C6
- Assumption: a new installation follows the system — if wrong: it starts dark

### settings.3 — Themes

Under the colour scheme, under the heading `Themes`, the themes of design.6 stand as cards, each with its name and a small picture of the window in the theme, in the variant in use. The chosen one is marked. Choosing one applies it at once, in the variant the colour scheme calls for.

- Accept: each theme can be chosen and changes the colours of the whole window without a restart; the cards lie inside the page at the smallest size of the window
- Rev: 3 — C7

### settings.4 — Choices are kept

What the person chose is kept on the device and holds after a restart. What is stored carries the version of its form, so that a later form reads an earlier one. A missing or unreadable store, or a value that is not known, gives the default and a line in the log, and no error for the person. An interrupted save leaves either the earlier choices or the new ones, never a part of them.

- Accept: a choice holds after the program is closed and started again; with a damaged store the program starts with the defaults and the log says why
- Rev: 1 — C1

### settings.5 — Language

The general section has a field that shows the chosen language. Pressing it opens a list of `System`, `English` and `Russian` with the chosen one marked. Each language is named in itself, so that a person finds their own whatever is in use. Choosing one closes the list and applies it at once (language.2). The list also closes without a choice by Escape, which leaves the settings open, by a press outside it and by a second press on the field. A list longer than the room for it scrolls.

- Accept: each choice can be made by pointer and by keys and the texts of the window change at once; the chosen one is marked; the list closes in each way and lies inside the window at its smallest size
- Rev: 2 — C6

### settings.6 — Sections

The side panel lists the sections under their groups, after the way back and the search button (settings.9): `Onboarding checklist`; under `Agents`: `Agent roster`, `Providers / ACP`, `Orchestration`, `Computer use`, `Voice`; under `Set up`: `General`, `Integrations`, `Process monitor`; under `Workflows`: `Git & source control`, `Task sources`, `Terminal`, `Quick commands`, `Scheduler`; under `Interface`: `Appearance`, `Input & editing`, `Notifications`. The open one is marked, and beside the panel is its page under its name. `General` holds the language, the folder of the projects (settings.11) and the updates (delivery.5), and `Appearance` the colour scheme, the themes, the place of the strip of tabs (workspaces.8) and the side of the panel of a project (settings.10); every other page says that it is not built yet. The way back and the search stand still above the sections, which scroll (design.7), as the page does.

- Accept: each section can be opened by pointer and by keys and its page carries its name; the panel and the page lie inside the window at its smallest size
- Rev: 9 — C95

### settings.7 — Interface file

The shape of the interface is set by hand in the file `interface.ron`, in the RON format, beside the kept choices on the device. Cronus writes it, with every key as a comment, when there is none, and never writes over it; a key written in it takes the place of the value the program starts with (design.16). It sets: the rounding of corners (0 to 10), the font family, left empty for the one Cronus carries, and the size of ordinary text (11 to 16), the same two for code (10 to 20), the side of the side panel, which the settings of a project override once chosen (settings.10), its width and the limits of that width (180 to 600), the heights of the title strip (28 to 44) and of the status bar (20 to 36), the widest a page grows (560 to 1400), and the place of the strip of tabs (workspaces.8). A key left out keeps its default. A saved change is taken up within a second while Cronus runs. A value outside its range is brought inside it, a font that is not installed is not used, and a file that cannot be read leaves the values in force; each of these is said in the log. The settings do not show the file. Language, colour scheme and theme are not in the file.

- Accept: a new installation has the file and it changes nothing; a saved change of each key shows in the window without a restart; a broken file changes nothing and is reported in the log with its place; the appearance page shows no card for the file
- Rev: 6 — C58

### settings.8 — Width of the side panel

The edge of the side panel that faces the page can be dragged to set its width, within the limits of the file. The width is kept (settings.4) and holds while the file starts the panel from the same width; a double click on the edge returns to the width of the file. The panel leaves at least 320 units of a narrow window to the page.

- Accept: the panel follows the pointer at either side and stops at its limits; the width holds after a restart; a double click returns it
- Rev: 1 — C8

### settings.9 — Search

The side panel holds, under the way back, a button with the sign of a search and the words `Search settings`, in the look of a field (design.11). Pressing it, or Enter or Space while the keyboard is on it, or the command `settings.search`, opens the palette over the page, looking in the settings (palette.1). With an empty field it lists every section, each followed by the cards of its page; a text finds a section or a card by its name in either language and by words that people use for it, in the way commands.7 finds a command. A row says the name; a card says, in text secondary, the section it stands on. Choosing a row closes the palette, opens the section and, for a card, scrolls the page to bring the card in sight, as near its top as the page can go. The command opens the settings first when they are closed. While the pointer is over the button, the combination of the command shows at its end on a cap for each key, `Ctrl` and `F` (design.15); with the pointer away the caps are not seen.

- Accept: the button stands between the way back and the sections, and is a stop of the Tab key between them; `Ctrl+F` from the main view opens the settings and the palette, and pressed again closes the palette; `tabs` finds `Project tabs` and Enter brings the card in sight in the smallest window; `вкладки` and `tabs` both find it with Russian in use; `zzz` says `Nothing found`; Escape gives the keyboard back to the button; the caps of `Ctrl` and `F` are drawn side by side inside the end of the button only while the pointer is over it, and not when the keyboard is on it; pictures of the real window show the button at rest and under the pointer with its caps, the rows and the page after the choice, in both variants
- Rev: 2 — C41
- Assumption: `Ctrl+F` is the combination until the keys can depend on what the window shows, since it answers wherever the window is — if wrong: the editor, when it arrives, takes `Ctrl+F` and the search of the settings moves to another combination

### settings.10 — Side of the panel of a project

The side panel of a project stands at the left or at the right of its place; until the person chooses, at the side the file names (settings.7), which is the left. The choice is made in the appearance section, in a card `Project panel`, from a field that opens a list of two, `Left` and `Right`, as the language is chosen. It applies at once, is kept (settings.4) and holds while the file names the side it named when the choice was made; a later change of the key in the file takes its turn. The panel of the settings of a project, like those of the settings of the application, keeps the side the file names, which is the left, whatever side the panel of the project is at.

- Accept: choosing each side moves the panel of the project, with its content beside it; the panel of its settings stays at the left; the side holds after a restart; the sections of the settings of the application do not move; `sidebar` finds the card and Enter brings it in sight; the card fits the smallest window
- Rev: 2 — C61

### settings.11 — Folder of the projects

The section `General` has a card `Projects folder` with the folder the person keeps projects in and a button that chooses another in the dialog of the operating system, which starts in the present one. A new project is offered to be made there (workspaces.22), and the choice of a project to open starts there (workspaces.4). Until the person chooses, it is `Projects` in the folder of the person; Cronus makes it only with the first project that is created in it. The choice is kept (settings.4). It moves nothing: the projects that are open stay where they are.

- Accept: the card says the folder and is found by `folder` and by `папка`; a chosen folder shows at once, is offered for a new project and holds after a restart; leaving the dialog changes nothing; a stored value that is not a whole path gives the first folder and a line in the log; no folder is made by looking at the card or by starting the program
- Rev: 1 — C74
- Assumption: the first folder is `Projects` in that of the person, for a name in the language of the interface would change with it — if wrong: the person is asked at the first start

### settings.12 — Giving a setting back

A setting that is not what it was at first has a sign after its name: an open circle with an arrow against the clock, in text secondary. Resting on it tells `Reset to:` and the first value by its name; pressing it, or Enter or the space bar on it, puts that value in force and keeps it, the sign goes, and the keyboard is on what the setting is chosen with. A setting that is as at first has no sign, and a card is as high with it as without it. The language, the folder of the projects, the colour scheme, the theme, the place of the tabs and the side of the panels have one. The first value of the last two is the one the interface file names (settings.7). What is not chosen on a page has none: the width of the panel, which goes back by a double click on its edge, and the order of the entries of the side panel. What a person gave one project, its name and its picture, has its own way back there.

- Accept: each of the six gets the sign when it is changed and loses it when it is given back by the sign or by choosing; the tip and what assistive technology reads name the first value in the language in use; the value holds after a restart
- Rev: 1 — C76
