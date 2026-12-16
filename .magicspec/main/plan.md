# Plan

## M1 — The window

- Priority: must
- Works after it: the person starts Cronus and sees an empty window of one colour, with its own title strip that moves, minimises, maximises and closes it, and a status bar that shows the version
- Observed by: the checks of design and shell that this milestone reaches pass; then the program is started, a picture of its window shows the title strip with minimise, maximise and close, the empty content area and the status bar with the declared version, all in one colour and in the sizes of the design system, at the opening size and at the smallest one; after the window is closed the program is no longer running and its result is success
- Needs: —
- Closes: design, shell

## M2 — Logo, menu and navigation

- Priority: must
- Works after it: the title strip shows the logo, a menu whose `Settings` opens an empty settings page, and back and forward, dimmed
- Observed by: the check of settings on the page and of the shell requirements on the strip pass; then the program is started, the menu is opened and `Settings` chosen, and pictures show the list and the page
- Needs: M1
- Extends: shell — the logo, the main menu and back and forward
- Closes: settings

## M6 — Language

- Priority: must
- Works after it: the person chooses the system language, English or Russian on the settings page, and every text of the window changes at once
- Observed by: the checks of language and of settings on the language pass; then each choice is made, and pictures show the menu and the settings page in both languages
- Needs: M2
- Extends: settings — the choice of a language; shell — its texts come from the language component
- Closes: language

## M3 — Version and newer releases

- Priority: should
- Works after it: the status bar shows the version alone, and pressing it opens a panel that looks for a newer release when asked
- Observed by: the checks of shell on the status bar and the panel pass; then the program is started, the version is pressed and the search run, and pictures show the panel before and after
- Needs: M1
- Extends: shell — the version panel and the version without the name
- Closes: —

## M4 — Appearance

- Priority: must
- Works after it: the person chooses a system, dark or light appearance on the settings page, and it holds after a restart
- Observed by: the checks of settings on appearance and kept choices pass; then each appearance is chosen, pictures show the window in dark and light, and after a restart the choice holds
- Needs: M2, M6
- Extends: settings — appearance and the keeping of choices, the language among them; design — the light variant
- Closes: —

## M5 — Colour schemes

- Priority: must
- Works after it: the person chooses one of four colour schemes
- Observed by: the checks of the schemes pass; then each scheme is chosen in both appearances and pictures show the window
- Needs: M4
- Extends: settings — the choice of a scheme; design — Nord, Catppuccin and Gruvbox
- Closes: —

## Backlog

- The way Cronus reaches a person: a packaged build, its installation and its updates on Windows — should — waits until there is something worth installing; until then the program is built and started from its source
