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

## D41 — A tip is the one GPUI shows, in the look of the library

- Layer: neutral
- Why: the library draws the tip of its own buttons through its root view, which the window does not have, so its tip would never appear. GPUI shows a tip of any element after the pointer rests on it, and the library's `Tooltip` gives the look and the combination found from an action, so the tip is built from it
- Rejected: making the window the root of the library — it brings its dialogs, notifications and focus handling along for the sake of one tip; a tip of our own drawing — a second look for one thing the library already draws
- Affects: design.13, design.b6
- Moves to: stays

## D42 — One palette that looks in two places; `Ctrl+F` until keys have contexts

- Layer: neutral
- Why: the person asked for a window on the principle of `Ctrl+Shift+P`, so the palette is the same panel and the same finder with another list: the sections and cards of the settings go through the matcher of the commands, with the names, titles and words declared beside each, and nothing is ranked twice. The button opens it by the command `settings.search`, whose combination is `Ctrl+F`, as in the sketch. The keys cannot yet depend on what the window shows, so `Ctrl+F` answers everywhere and opens the settings from the main view; an editor will want `Ctrl+F` for itself, and the search will take another combination then
- Rejected: a field inside the side panel that filters the sections — it cannot reach a card, and a card is what a person looks for; a second window of its own — one more look for the same thing; `Ctrl+F` working in the settings only — keys that depend on the view are not there yet
- Affects: settings.9, palette.1, commands.3, shell.13
- Moves to: stays

## D43 — Right to left: the text yes, the mirror when there is a language for it

- Layer: neutral
- Why: the research found that the text system of Windows, which GPUI draws with, orders and shapes Arabic and Hebrew, also mixed with Latin letters and digits, which a picture of tabs confirmed; that its breaking of lines is not complete for such text, which matters when a long paragraph wraps; and that the component library has one global direction with logical edges, which mirrors its own parts. Our own layouts use physical edges in about 60 places of twelve modules, so mirroring them is a pass of its own, with a translation to read it and a language to choose it by, and neither is there. What matters most to people who write in such languages is the text they type and read, in the chat and the editor, where caret movement, selection and the direction of each paragraph are what will need work
- Rejected: mirroring now — nothing to read it and nobody to choose it; leaving the library to follow the system — it would mirror alone on such a system, and the interface would be half mirrored
- Affects: design.14, design.b6
- Moves to: stays
- Revisit when: a translation into a language that reads from right to left is wanted, or the editor or the chat arrives

## D44 — Keys on caps, from the library's key, under the pointer only

- Layer: neutral
- Why: the person asked for the keys of the search as keys, each on its own cap, shown only when the pointer is over the button. The library has a key element with an outline form and a label, which is taken as it is and given the colours and sizes of the theme; its only departures are the fill, which is removed because a fill is a shade that steps back towards the ground inside a control that is already shaded (design.11), and the size of the text, which comes from the theme. The caps take the keys from the bindings of the window and not from a second copy of the text, so a key that stops working stops being shown. They are hidden, not removed, so that the label does not move when they appear. The caps keep the library's padding, which is wider than it is high, as the sketch has it; this makes the one place where design.9 yields
- Rejected: keeping the tip as well — two ways to say the same thing; showing the caps while the keyboard is on the button — the person said under the pointer; a cap with a fill, as the library draws its outline form — it would be a lighter or darker patch inside the hovered button; one cap for the whole `Ctrl+F` — the keys are read one by one
- Affects: design.13, design.15, settings.9, design.b6, settings.b9
- Moves to: stays
- Revisit when: another control shows its keys, or the keys are made to depend on what the window shows

## D45 — The icon is the mark, compiled into the program

- Layer: neutral
- Why: the title strip already has a mark that the person sees, so the icon is that mark and not a new one: the same two colours in every scheme, the bold type of the interface and the rounding of a third of the side, at nine sizes each drawn at its size, which is what keeps the small ones sharp. It is put into the program through a resource with the number 1, because that is the number under which GPUI loads the icon of the window class. The step uses `embed-resource`, which GPUI already pulls in for its own build and which is already in the lock, in place of a second tool or a hand-made call of the resource compiler. It is required, since a build that silently makes a program with no icon is worse than one that stops
- Rejected: the icon of the previous generation — a different letter and square corners, not the mark in use; a library with version information as well — nothing here needs it yet; an optional step — a lost icon would go unseen; setting the icon on the window by code — GPUI offers no option for it, and the file would still show none in a folder
- Affects: shell.15, shell.b14
- Moves to: stays
- Revisit when: the program is packaged and installed, which brings its own icon files, or it runs on another system

## D46 — The reports of the libraries are left out of the log by name

- Layer: neutral
- Why: each of the reports has a cause outside the program. The debug layer of DirectX is the Windows feature `Graphics Tools`, which a development build asks for and goes on without. The component library probes the text system with a family that cannot exist, inside its own start-up and before the program can name its fonts; the library is not changed here, so the report belongs to its makers. The developer tools ask for a family called `monospace`, which Windows does not have, and fall back. A filter that names the target and the words of each keeps every other report, so a font that Cronus needs and does not get is still told. The filter reads the real target from the field the `log` bridge sets, since the libraries write through `log`
- Rejected: silencing a target or a level — a failing font of ours would go with it; installing `Graphics Tools` — it changes the machine and is not asked for; changing the library — the rule for the component library; the pattern filter of the logging crate — it brings the crates for patterns to match three phrases
- Affects: shell.16, shell.b2
- Moves to: stays
- Revisit when: a library stops writing one of them, or a new one that the program cannot act on comes at every start

## D47 — One side panel for the settings and the projects, the avatar of the library for a project

- Layer: neutral
- Why: the two panels stand at the same place of the window, so a different width or edge in one of them would read as a mistake; the frame moved out of the settings page and both use it. The picture of a project is the avatar of the library, which gives the letters, a steady colour with enough contrast in both variants, and later takes a picture of one's own (workspaces.10) in the same place
- Rejected: the side bar of the library — it brings a width, a list and an edge of its own beside the ones the settings have, and cannot be dragged; the folder symbol of the tab — it is the same for every project and says nothing at this size; a colour of the theme for every project — the pictures would not tell projects apart
- Affects: workspaces.11, workspaces.b8, settings.b8
- Moves to: stays
- Revisit when: the panel is to fold to its symbols, which the side bar of the library can do

## D48 — The style table is read by a build step, and the interface file stays hidden

- Layer: neutral
- Why: a number in the table must reach the program with no other edit, and a mistake in the table must stop the build and not a start; a build script writes a constant for each name, with its note as the documentation, so that the table is the one place and an unused name is told by the compiler. The interface file stays as a way to override the first group on one device, but its card is taken from the page since nobody was meant to edit it by hand there; it is written with every key as a comment, since a file with every value would shadow later edits of the table. What follows from another size in one control, the shades and the sizes of single controls stay where they are: they are not choices of the layout
- Rejected: reading the table at start — a wrong table would show at a start and not at a build, and the values would not be constants; a macro that reads the file — it hides the generated names from search and from the compiler's messages; removing the interface file — a person's own device settings are lost; moving every constant of every module — the single controls give nothing by it
- Affects: design.16, design.b8, settings.7, settings.b7
- Moves to: stays
- Revisit when: a person asks to change sizes without building, or the plugins bring layouts of their own

## D48 — The search of a project is the palette with an empty list, on `Ctrl+Shift+J`

- Layer: neutral
- Why: the person asked for the search of the settings but for a project, and the panel must have it before there is anything in a project to find; the palette is the same panel and finder, with a list that is empty until the features of a project join it, so the button, the command, the keys and the place are in their final form and only the list grows. The interface shows only what is true (P6), so the palette says `Nothing found` and does not list a sample. The keys are those of the sketch. The word on the button is `Search` and not `Search project`, which three caps leave no room for at the width of the panel; assistive technology still reads the whole phrase
- Rejected: a field in the panel that filters — it could not reach what lies in the features, as D42 found for the settings; a button that does nothing until there is something to find — a control that is not true; `Ctrl+F` — taken by the search of the settings until keys have contexts (D42)
- Affects: workspaces.12, palette.1, commands.3
- Moves to: stays
- Revisit when: a feature of a project has something to find, or keys can depend on what the window shows

## D49 — `~/.cronus` with a local part, in the same shape as in a project

- Layer: neutral
- Why: chosen by the user on 2026-12-24. One path on every system, found and copied at once, as the agents people use beside Cronus have it. The person's folder and that of a project have one shape, so that there is one rule to learn: directly in the folder travels, `local` stays. The local part follows the decision of the user of 2026-10-22 for projects. The earlier files are copied, not moved, so that the version from before still finds its own
- Rejected: the application data of the system — another path on each system, two of them on Windows, and one is taken by files of the previous generation; searching upwards for `.cronus` — every project in the home folder would find the person's; moving the earlier files — an interrupted move or a step back loses them; a setting for the place — it would have to stand somewhere else than the settings, which is what the variable is for
- Affects: folders.1, folders.2, folders.3, folders.4
- Moves to: stays
- Revisit when: settings are carried between devices, or an organisation needs the place its administrators prescribe

## D50 — Inno Setup and an updater of our own, Windows first

- Layer: rust
- Why: chosen by the user on 2026-12-24 from three ways. Inno Setup 7 has the questions for whom and where built in and remembers both, installs without questions, and is free for any use; Zed, also made with GPUI, installs with it and updates by running the new installer silently. The updater is then small: read a signed list, check, start. One installer serves the first installation, the update and the way back
- Rejected: Velopack 1.2.161 — its installer asks nothing, and it deletes its whole folder at a removal, by default the one where our settings were; only AppImage for Linux; cargo-packager 0.11.8 — with the choice of the audience it always asks for an administrator, it makes no rpm, and its last release is of November 2025; MSIX — no folder of the person's choice
- For the other systems, when they come: on macOS an image with `Cronus.app` for `/Applications` or `~/Applications`, replaced whole by the update; on Linux an archive for `~/.local` that updates itself, and deb and rpm packages that the system updates. The list of releases names each target from the start, and the reading and checking of it is common to all
- Sources: the help of Inno Setup, the documentation of Velopack, the readme and the configuration of cargo-packager, `zed.iss` and `auto_update.rs` of Zed, read 2026-12-24
- Affects: delivery.1, delivery.2, delivery.7, delivery.8, delivery.b1, delivery.b4
- Moves to: stays
- Revisit when: the first build for macOS or Linux is made, or updates grow so large that sending only the difference matters

## D51 — A running program is found by its file, not by a named mutex

- Layer: rust
- Why: the installer has to replace or remove two files, and whether they are in use is the very question. The file answers for the copy that is installed, in every session of the computer; a mutex would also answer for a build from the source that runs beside it, and would need a call to the system in the program
- Rejected: `AppMutex` — for the reasons above; `CloseApplications` — in a run without questions it closes the window by itself, and it does nothing at a removal
- Affects: delivery.b1, delivery.b4
- Moves to: stays
- Revisit when: the updating from inside waits for the window to close

## D52 — The installer says by a file that it is ready, and only then the window closes

- Layer: rust
- Why: with an installation for everyone the system asks the person for the rights of an administrator, who may say no or walk away. The window must not close before the answer, and a program without those rights cannot look into one that has them. The program makes an empty file and tries to open it; the installer, which may already change the computer then, opens it for itself alone, and the refusal of the system is the sign. Nothing is written by one and read by the other, so nothing can be forged that matters
- Rejected: closing first and asking afterwards — a no would leave the person without a window; a named event of the system — a call to it in the program and in the script, for the same answer; the end of the started process — the one that is started only starts another with the rights
- Affects: delivery.b4, delivery.b1
- Moves to: stays
- Revisit when: the first update for another system is built
