# Decisions

## D1 — The first look comes from the previous generation's approved design

- Layer: neutral
- Why: its dark colours and status bar sizes were already settled with the user, so nothing is invented; read 2026-12-16 from its dark colour scheme and its status bar
- Rejected: new values chosen now — they would be a guess; the look of a ready-made component library — it is not the look of Cronus
- Affects: design.1, design.3
- Moves to: stays

## D2 — No component library in the first window

- Layer: stack
- Why: an empty window with one line of text needs none of its controls, and GPUI alone keeps the first build smaller; GPUI Kit joins, behind a layer of our own, with the first control that needs it
- Rejected: adding GPUI Kit at once — it meets no present need and slows the first build
- Affects: shell.b1, shell.b4, shell.b5
- Moves to: stays

## D3 — The system title bar for now

- Layer: neutral
- Why: the window's own title strip belongs to the step that brings the logo and the menu, and this step stays small; the system's strip follows the system's light or dark setting, so on a light system it is light above a dark window
- Rejected: an own title strip at once — it adds dragging, snapping and three buttons to a step about an empty window
- Affects: shell.1
- Moves to: stays

## D4 — What is visible is checked on the real window

- Layer: stack
- Why: GPUI 0.3.0 offers no headless picture on Windows (`current_headless_renderer` returns `None` there), although its main branch already does; layout is tested without a screen and the look by a picture of the running window
- Rejected: following GPUI's main branch for this alone — an unreleased version for a convenience of tests
- Affects: shell.b4, shell.b5
- Moves to: stays

## D5 — The window draws its own title strip

- Layer: neutral
- Why: the person asked for one tone from the top edge to the bottom and for the logo, menu and navigation in the strip; this replaces D3
- Rejected: keeping the system's strip with a second bar under it — two strips for what one holds
- Affects: shell.1, shell.9
- Moves to: stays

## D6 — A newer version is looked for only when asked

- Layer: neutral
- Why: nothing leaves the device unless the person allowed it (product.P7), and the person decided the same for the previous generation
- Rejected: a check at every start — a request the person did not make
- Affects: shell.12
- Moves to: stays

## D7 — Four colour schemes and the old mark

- Layer: neutral
- Why: the person approved on 2026-12-16 the neutral scheme with Nord, Catppuccin and Gruvbox, and the old logo for now
- Rejected: schemes from plugins — there are no plugins yet
- Affects: design.6, shell.9
- Moves to: stays

## D8 — The menu shows entries that do nothing yet

- Layer: neutral
- Why: the person asked for it on 2026-12-16 to judge the whole menu; a temporary exception to product.P6
- Rejected: entries shown dimmed — the person asked for the menu as it is meant to look; shortcut hints — no shortcut exists
- Affects: shell.10
- Moves to: stays

## D9 — Two levels of settings; English and Russian first

- Layer: neutral
- Why: the person asked on 2026-12-16 for application settings with a change of language and for settings of each project; they write in Russian and the product is documented in English
- Rejected: one set of settings for everything — a choice for one project would change the others; languages loaded from files — no one needs a third language yet
- Affects: settings.5, language.1
- Moves to: stays

## D10 — The settings follow the person's sketch, without what would not be true

- Layer: neutral
- Why: the person asked on 2026-12-16 for the settings in the form of a sketch they keep; every section of it is listed to judge the whole, a temporary exception to product.P6
- Rejected: the marks `Optional` and `Not installed` and the shortcut of the search — nothing can be installed and the search does not work; the word `offices` in a group name — the product speaks of projects; a drop-down for the language — three choices fit a row of segments
- Affects: settings.6, settings.5
- Moves to: stays

## D11 — Themes are chosen by their pictures

- Layer: neutral
- Why: the person asked on 2026-12-16 for the themes in the appearance section, with other applications as examples; a picture shows what a theme gives before it is chosen, and the same place will show the colour schemes
- Rejected: a row of segments as for the language — a theme is judged by its look; a drop-down — three choices
- Affects: settings.2
- Moves to: stays

## D12 — The words of a reference application, and a list for the language

- Layer: neutral
- Why: the person asked on 2026-12-16 to name these sections as a reference application does, where light, dark and system are the colour scheme and the named sets of colours are themes; a list replaces the row of segments of D10, since there will be many languages
- Rejected: a theme of its own for light and for dark, themes the person makes or brings, a contrast setting — the reference has them and nobody asked for them yet
- Affects: settings.2, settings.3, settings.5
- Moves to: stays

## D13 — The interface file is written once and then only read

- Layer: neutral
- Why: the person asked on 2026-12-16 to change it by hand, so their comments and order must stay; what the application itself remembers, the dragged width, goes to the kept choices. A change is found by looking at the file twice a second
- Rejected: writing the dragged width into the file — it would lose what the person typed; a library that watches files — one file does not need it; language, colour scheme and theme in the file — they are chosen on the page, and two places for one choice disagree
- Affects: settings.7, settings.8
- Moves to: stays

## D14 — Cronus carries Geist

- Layer: neutral
- Why: the person asked on 2026-12-16 for the fonts of a reference application, or a free analogue if they are not free; its font, Geist, is itself free under the SIL Open Font License, so it is carried as four static weights, those the interface draws
- Rejected: the font of Windows — it is not what was asked; the letter spacing of the reference — GPUI offers no setting for it
- Affects: design.2, design.3
- Moves to: stays

## D15 — A shortcut follows the place of its key

- Layer: neutral
- Why: the person asked on 2026-12-16 for shortcuts after the examples, and their computer has a Latin and a Cyrillic layout; the menu states the keys of entries that do nothing yet too, as it shows the entries themselves (D8)
- Rejected: binding what a layout types — the keys would not work in Russian; binding keys for entries that do nothing; keys set in the interface file — nobody asked for it yet
- Affects: shell.13, shell.10
- Moves to: stays

## D16 — Code is set in JetBrains Mono

- Layer: neutral
- Why: the person named it; it is free under the SIL Open Font License, so it is carried as Geist is, with the licence of each family beside its files, which that licence asks of every copy
- Rejected: the monospaced font of Windows — not what was asked
- Affects: design.2, settings.7
- Moves to: stays

## D17 — A line sets each strip off

- Layer: neutral
- Why: the person asked for it on 2026-12-16, on the example of the settings; the lines stand in every state, the strips being the same in all of them
- Rejected: lines only around the settings — the frame would change with what is open
- Affects: design.5, shell.6, shell.9, shell.14
- Moves to: stays

## D18 — The scroll bar is our own

- Layer: stack
- Why: the GUI library draws none, and one small element did not justify the component library, as with the list of languages
- Rejected: taking in GPUI Kit for it now
- Affects: design.b5
- Moves to: stays

## D19 — No lines in the main view

- Layer: neutral
- Why: the person said on 2026-12-16 that the separators appear only when a view such as the settings is open; this replaces D17
- Rejected: lines in every state — not what was asked
- Affects: design.5, shell.6, shell.9
- Moves to: stays

## D20 — GPUI Kit is taken in, control by control

- Layer: stack
- Why: the person asked on 2026-12-16; it is built on the same version of GPUI, and it was the plan from the first window (D2); each control moves over in a small step of its own, so that the look can be judged; this replaces D18
- Rejected: going on with controls of our own — the list, the menu and a text field would be written and kept a second time
- Affects: design.b5, design.b6
- Moves to: stays

## D21 — The drop-down is the library's, dressed through its theme

- Layer: stack
- Why: it brings the keys, the focus, what assistive technology reads and the placing of the list; its colours, roundings and fonts follow ours through the theme of the library, which also serves the next controls taken from it
- Rejected: the drop-down of the library without a look, drawn by the product — the look and the rows would again be kept by hand
- Affects: design.b6, settings.b5
- Moves to: stays

## D22 — A shaft for going somewhere, a chevron for a list

- Layer: neutral
- Why: the person asked on 2026-12-16
- Rejected: chevrons everywhere — the person chose the shaft for going back and forward
- Affects: design.8
- Moves to: stays

## D23 — The library's menu at the sizes of the theme

- Layer: stack
- Why: the library gives its menus in rems and offers no size for them, so inside the menu the rem is set to what makes its text the text of a menu, and the height of a line to that of an entry
- Rejected: the sizes of the library, 14 and 26 units — the menu would be larger than the rest of the interface; a menu of our own — keys, focus and placing would again be kept by hand
- Affects: design.b6, shell.b7
- Moves to: stays

## D24 — Padding is measured to the capitals

- Layer: neutral
- Why: the line of a text is taller than its letters, so equal numbers above and beside do not look equal; the space beside is what the capitals and digits leave above and below
- Rejected: one number of units on every side of the box of the line — the sides would look narrower than the top; the window buttons squared as well — they keep the shape Windows gives its own
- Affects: design.9
- Moves to: stays

## D25 — One list of commands, with its own package and one handler beside each declaration

- Layer: neutral
- Why: the person approved it on 2026-12-17. Three comparable applications were read: each keeps apart the keys, the palette, the menu and the command line, and holds them together by tests, by fallbacks or by hand; here the declaration carries all of it and a command cannot exist without what it does
- Rejected: the actions of the GUI library as the list — it is fixed when the program is built, so a plugin could add nothing, and the command line would carry the library; a list inside the desktop program, taken out later — the library would grow into it
- Affects: commands.1, commands.2, commands.5
- Moves to: stays

## D26 — A clash of keys costs the keys, never the command

- Layer: neutral
- Why: of the applications read one refuses the command and one switches off both plugins that clash, so a person loses a feature over a key
- Rejected: the later one wins — a plugin could take `Ctrl+Q`; refusing the set — the loss is out of proportion
- Affects: commands.5
- Moves to: stays

## D27 — What joins the declaration later, and with what

- Layer: neutral
- Why: each part is specified with the first thing that uses it, so that nothing is kept that no one reads; a part added later must be given by every declaration, so none is forgotten. With the palette: words to search by, and the search reads the titles of every language. With theme, colour scheme and language: parameters, each a closed list of values with a code and a title, checked before the command runs and read by the palette and the command line alike. With the first command that cannot always run: why it cannot now, as a reason shown to the person. With the command line: where a command can run, in the window or anywhere, and what it answers. With plugins: leaving the list with the owner, and names that cannot collide. With the choice of keys by the person: only what differs from the declaration is kept
- Rejected: declaring all of it now — parts without a use are guesses
- Affects: commands.2, commands.5
- Moves to: stays

## D28 — The search is one for the whole product and knows the layout

- Layer: neutral
- Why: the person works in two languages and two keyboard layouts. Three comparable applications were looked at: one searches the displayed language and English and also guesses at typing errors, one finds only what it displays, one has other names for a command; none tells why a row was found by something it does not show, and none reads a text typed in the wrong layout. With short lists of commands an order in four steps is enough and can be foreseen
- Rejected: guessing at typing errors and skipped letters — with few commands it mostly finds what was not meant; the filter of the component library — it keeps no order by fit and knows nothing of what it found a row by; showing the last used commands first — worth it with dozens of commands and needs something kept
- Affects: commands.7, palette.3
- Moves to: stays

## D29 — The palette does not dim the window

- Layer: neutral
- Why: menus and panels of Cronus are set apart by the colour of a popup and a thin line (design.5), and what lies behind may be what the person is looking for a command about
- Rejected: a dark layer over the window, as the applications looked at have — the strips would have to be dimmed too or stand out, and it flashes at every opening
- Affects: palette.2
- Moves to: stays

## D30 — Tabs get narrower, then scroll, then a list helps

- Layer: neutral
- Why: each step keeps more than the next one: a narrower tab still shows its picture and the start of its name, a scrolled strip still shows whole tabs, and the list shows every name at once when neither is enough. The widest tabs give way first, so that short names are not cut for the sake of a long one. The home tab and the button that adds never move
- Rejected: tabs that shrink to their picture — with letters for pictures several look the same; a second row of tabs — it takes height from the work for good; the list alone, with the tabs that do not fit left out — the shown order would change with the width of the window
- Affects: workspaces.6, design.3, design.7
- Moves to: stays

## D31 — The button adds real folders from the first day

- Layer: neutral
- Why: the interface shows only what is true (product.P6), so a strip of sample projects could not be shown; with folders of their own the person judges the strip by using it
- Rejected: sample tabs until projects exist — invented, and to be removed again
- Affects: workspaces.4
- Moves to: stays

## D32 — The settings of the application cover the strip of tabs

- Layer: neutral
- Why: they hold for the whole of Cronus (product.P14) and stand above the workspaces; a strip left over them would say that they belong to the shown project. The settings of one project will open inside its workspace, under the strip
- Rejected: the settings as a tab of their own — a tab is a workspace, and it would be closed, scrolled and listed like one
- Affects: workspaces.1, settings.1
- Moves to: stays

## D33 — The place of the tabs is in the file and in the settings, and the last change wins

- Layer: neutral
- Why: the person asked for both. The dragged width of the side panel already lives in both places by one rule (settings.8), and a second rule would have to be learnt
- Rejected: the settings writing into the interface file — Cronus never writes over a file the person edits (settings.7); the file always winning — the choice in the settings would then do nothing for whoever once wrote the key
- Affects: workspaces.8
- Moves to: stays

## D34 — New parts of the interface start from the library as it is

- Layer: neutral
- Why: the person asked not to spend time on drawing at this stage. The library brings the tabs with their keys, scrolling and list, and a menu, and only its colours are ours. This replaces the narrowing of D30 and the letter in the picture. Where the library and design.3, design.9 or design.10 differ, the library is left as it is and the exception is stated there
- Rejected: the own tabs of C29 — everything they did beyond the library had to be kept up by us; the avatar of the library with the letters of the name — it has colours of its own, outside the themes
- Affects: workspaces.1, workspaces.3, workspaces.6, design.10
- Moves to: stays

## D35 — The place of the strip is chosen from a list

- Layer: neutral
- Why: the person asked to take what the library and the product already have and not to spend time on drawing. The field with its list is there since the language; four pictures of the window would be drawn for this one choice
- Rejected: four small pictures of the window, as the card of the themes has — new drawing for one setting
- Affects: workspaces.8
- Moves to: stays

## D36 — The menus of the tabs are the library's popover and menu put together

- Layer: neutral
- Why: from a strip at the bottom or a long column the menu button of the library opens a menu over the status bar, which the rule of the window forbids. Its popover takes a boundary, its menu is a part of its own, and both are public
- Rejected: the menu button as it is — menus over the status bar and the strip; a menu of our own — drawing and keys of what the library has
- Affects: workspaces.8, workspaces.b3
- Moves to: stays

## D37 — The product's own system stands above the defaults of the library

- Layer: neutral
- Why: the person asked for one system of lines and sizes. The bar of the library draws a line under itself with no way to turn it off, and its tab and its menu set their own text size on themselves. The tab, the list of tabs, the button, the popover and the menu stay the library's; only the row that holds the tabs is ours, as the column already was
- Rejected: the line covered by a strip of the ground colour, or cut off — a trick on the library; the library's text size changed through its theme — it sizes every part of the library
- Affects: workspaces.1, workspaces.8, workspaces.b3, design.2
- Moves to: stays

## D38 — The look of a tab is the product's, its behaviour the library's

- Layer: neutral
- Why: the person asked for no lines at the sides of a tab and for rounded corners away from the line. The tab of the component library sets both on itself after what it is given, so the headless tab of the library carries the look: keys, chosen state and assistive technology stay as they were, and the sizes and colours are kept
- Rejected: the variant of the library shaped as a folder — separators between tabs and curves outwards, and only for the top; the corners painted over — a trick on the library
- Affects: workspaces.1, workspaces.b3, design.10
- Moves to: stays

## D39 — A running name is an element of our own

- Layer: neutral
- Why: the person asked for it everywhere and the component library has no such element. One element stands wherever a name is cut, so that every place behaves alike
- Rejected: a tooltip with the whole name — not what was asked; a second copy of the text moved by an animation — it has to measure itself one frame late and changes what tests and assistive technology see
- Affects: design.12, design.b6
- Moves to: stays

## D40 — A circle for the button on a tab, the name of the command beside the plus

- Layer: neutral
- Why: the person offered a circle in place of a rounded square: it sits evenly beside the rounded corner of the tab and beside the square one, with no rounding to work out from the distance. The words beside the plus are the title of the command, as the menu and the palette say it
- Rejected: a square with a rounding inside that of the tab — nothing at all with the roundings off and different at a side; a shorter word of its own for the button — a second name for one command
- Affects: workspaces.3, workspaces.8
- Moves to: stays
