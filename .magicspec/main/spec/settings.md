# settings — Settings

Depends on: design, shell

## Purpose

The page where the person sets how Cronus looks and speaks, and the keeping of what they chose.

## Requirements

### settings.1 — Settings of the application

The settings take the place of the content area; the title strip and the status bar stay as they are in the main view. A side panel begins with `Back to app`; it and Escape bring the main view back. Opening the settings while they are open changes nothing. What is opened anew shows the general section.

- Accept: with the settings open the main menu and the version can be used; after they are left by either way the main view is as before
- Rev: 3 — C9
- Was (rev 2): the settings took the whole window, with a strip of their own and neither the main menu nor the status bar
- Was (rev 1): The settings page takes the place of the content area, under the heading `Settings`; the title strip and the status bar stay. It has a close button.

### settings.2 — Colour scheme

In the appearance section, under the heading `Color scheme`, the person chooses one of `System`, `Dark` and `Light`, each shown as a small picture of the window in the colours of the theme in use, the system one half in each. Every part of a picture keeps its rounded corners. The chosen one is marked. The choice applies to the whole window at once. With `System` the window follows the appearance of the operating system, also when that changes while Cronus runs.

- Accept: each choice gives its colour scheme without a restart; with `System`, changing the appearance of the operating system changes the window
- Rev: 3 — C6
- Was (rev 2): the choice was called the theme, and its pictures had the colours of `Cronus`
- Was (rev 1): the choice had no place of its own on the page
- Assumption: a new installation follows the system — if wrong: it starts dark

### settings.3 — Themes

Under the colour scheme, under the heading `Themes`, the themes of design.6 stand as cards, each with its name and a small picture of the window in the theme, in the variant in use. The chosen one is marked. Choosing one applies it at once, in the variant the colour scheme calls for.

- Accept: each theme can be chosen and changes the colours of the whole window without a restart; the cards lie inside the page at the smallest size of the window
- Rev: 3 — C7
- Was (rev 2): a card showed the colours of the two variants as two dots
- Was (rev 1): the sets of colours were called colour schemes and were listed by name

### settings.4 — Choices are kept

What the person chose is kept on the device and holds after a restart. What is stored carries the version of its form, so that a later form reads an earlier one. A missing or unreadable store, or a value that is not known, gives the default and a line in the log, and no error for the person. An interrupted save leaves either the earlier choices or the new ones, never a part of them.

- Accept: a choice holds after the program is closed and started again; with a damaged store the program starts with the defaults and the log says why
- Rev: 1 — C1

### settings.5 — Language

The general section has a field that shows the chosen language. Pressing it opens a list of `System`, `English` and `Russian` with the chosen one marked. Each language is named in itself, so that a person finds their own whatever is in use. Choosing one closes the list and applies it at once (language.2). The list also closes without a choice by Escape, which leaves the settings open, by a press outside it and by a second press on the field. A list longer than the room for it scrolls.

- Accept: each choice can be made by pointer and by keys and the texts of the window change at once; the chosen one is marked; the list closes in each way and lies inside the window at its smallest size
- Rev: 2 — C6
- Was (rev 1): the three choices stood in a row

### settings.6 — Sections

The side panel lists the sections under their groups, after the way back and a search field: `Onboarding checklist`; under `Agents`: `Agent roster`, `Providers / ACP`, `Orchestration`, `Computer use`, `Voice`; under `Set up`: `General`, `Integrations`, `Process monitor`; under `Workflows`: `Git & source control`, `Task sources`, `Terminal`, `Quick commands`, `Scheduler`; under `Interface`: `Appearance`, `Input & editing`, `Notifications`. The open one is marked, and beside the panel is its page under its name. `General` holds the language and `Appearance` the colour scheme and the themes; every other page says that it is not built yet. The way back and the search stand still above the sections, which scroll (design.7), as the page does. The search field takes no text, and tells assistive technology so.

- Accept: each section can be opened by pointer and by keys and its page carries its name; the panel and the page lie inside the window at its smallest size
- Rev: 4 — C14
- Was (rev 3): the way back and the search scrolled with the sections, and no bar showed it
- Was (rev 2): `Appearance` held the colour scheme alone
- Was (rev 1): only the general section held anything

### settings.7 — Interface file

The shape of the interface is set by hand in the file `interface.ron`, in the RON format, beside the kept choices on the device. Cronus writes it, with a comment on its keys, when there is none, and never writes over it. It sets: the rounding of corners (0 to 10), the font family, left empty for the one Cronus carries, and the size of ordinary text (11 to 16), the same two for code (10 to 20), the side of the side panel, its width and the limits of that width (180 to 600), the heights of the title strip (28 to 44) and of the status bar (20 to 36), and the widest a page grows (560 to 1400). A key left out keeps its default. A saved change is taken up within a second while Cronus runs. A value outside its range is brought inside it, a font that is not installed is not used, and a file that cannot be read leaves the values in force; each of these is said on the appearance page and in the log. That page shows where the file is, opens it in Notepad and shows it in its folder. Language, colour scheme and theme are not in the file.

- Accept: a new installation has the file and it gives the defaults; a saved change of each key shows in the window without a restart; a broken file changes nothing and is reported with its place
- Assumption: Notepad is the editor offered, Windows having no program for this kind of file — if wrong: the program the person chose for it is asked
- Rev: 3 — C12
- Was (rev 2): the file set nothing for code
- Was (rev 1): a font family left empty was the font of the operating system

### settings.8 — Width of the side panel

The edge of the side panel that faces the page can be dragged to set its width, within the limits of the file. The width is kept (settings.4) and holds while the file starts the panel from the same width; a double click on the edge returns to the width of the file. The panel leaves at least 320 units of a narrow window to the page.

- Accept: the panel follows the pointer at either side and stops at its limits; the width holds after a restart; a double click returns it
- Rev: 1 — C8
