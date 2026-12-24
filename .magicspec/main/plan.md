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

## M7 — Settings layout

- Priority: must
- Works after it: the settings take the window, with a side panel of sections beside the page of the open one; only the general section holds anything
- Observed by: the checks of settings on the page and its sections pass; then the settings are opened, a section and the general one are chosen, and pictures show them at the opening size and at the smallest one
- Needs: M6
- Extends: settings — the side panel and its sections; design — the card and selected colours and the sizes of a page; shell — the content area holds nothing
- Closes: —

## M4 — Appearance

- Priority: must
- Works after it: the person chooses a system, dark or light appearance on the settings page, and it holds after a restart
- Observed by: the checks of settings on appearance and kept choices pass; then each appearance is chosen, pictures show the window in dark and light, and after a restart the choice holds
- Needs: M2, M6, M7
- Extends: settings — appearance and the keeping of choices, the language among them; design — the light variant
- Closes: —

## M5 — Themes

- Priority: must
- Works after it: the person chooses one of four themes, and the language of the interface from a list
- Observed by: the checks of the themes and of the language list pass; then each theme is chosen in both colour schemes, the list is opened, and pictures show the window
- Needs: M4
- Extends: settings — the choice of a theme and the list of languages; design — Nord, Catppuccin and Gruvbox and the accent colour
- Closes: —

## M8 — Interface file

- Priority: must
- Works after it: the person sets corners, text, the side panel and other sizes in a file the running application follows, and drags the side panel to a width
- Observed by: the checks of settings on the file and the width pass; then the file is changed and broken while Cronus runs, the edge is dragged, and pictures show each
- Needs: M5
- Extends: settings — the interface file and the width of the side panel; design — the sizes and the font the file sets; shell — the heights of the strips and the font come from the file
- Closes: —

## M9 — Bars, keys and font

- Priority: must
- Works after it: the title strip and the status bar stay around the settings, three keyboard shortcuts work and the menu states the keys, and the window is drawn in Geist in the declared sizes
- Observed by: the checks of shell on the menu and the shortcuts and of settings on the page pass; then the settings are opened by keys in both layouts, and pictures show the bars around them, the menu and the full screen
- Needs: M8
- Extends: shell — the shortcuts; design — the font and the text sizes; settings — the page between the bars
- Closes: —

## M10 — Code font, lines and scrolling

- Priority: must
- Works after it: a path is shown in JetBrains Mono, lines set the strips off, and the sections of the settings scroll under a fixed way back with a bar
- Observed by: the checks of design on long lists and of shell on the strips pass; then the settings are scrolled by the bar, and pictures show both schemes and the smallest size
- Needs: M9
- Extends: design — the font of code and long lists; shell — the strips; settings — the side panel
- Closes: —

## M11 — The library's scroll bar

- Priority: must
- Works after it: long lists show the bar of the component library in the colours of the theme, and the main view has no lines while the settings have them
- Observed by: the checks of design on long lists pass; then the settings are scrolled by the bar, and pictures show the main view and the settings
- Needs: M10
- Extends: design — the component library; shell — the lines
- Closes: —

## M12 — The library's drop-down and an even title strip

- Priority: must
- Works after it: the language is chosen from the drop-down of the component library, the symbols of the title strip stand in its middle and the way back of the settings is an arrow like those of the strip
- Observed by: the checks of the language list pass on the drop-down of the library; then pictures of the real window show the strip, the way back and the open list
- Needs: M11
- Extends: design — symbols and the component library; settings — the field of the language
- Closes: —

## M13 — The library's menu, and the version item at the edge

- Priority: must
- Works after it: the main menu is the menu of the component library at the sizes of the theme, and the shade of the version item reaches the edge of the window
- Observed by: the checks of the menu pass on the menu of the library; then pictures of the real window show the menu and its lists in both variants and the shaded version item
- Needs: M12
- Extends: design — the menu of the component library; shell — the main menu and the status bar
- Closes: —

## M14 — Even padding

- Priority: must
- Works after it: the strips and the body between them add no padding, and every element with a shade or an edge holds its text evenly
- Observed by: the checks of the places of the title strip and of the version item pass; then pictures of the real window show the shaded item with the same space around its digits
- Needs: M13
- Extends: design — padding; shell — the title strip and the status item
- Closes: —

## M15 — Roundings inside roundings

- Priority: must
- Works after it: what the product itself draws inside a rounded box is rounded by the box's radius less the gap between them
- Observed by: the checks of the function pass; then a picture of the real window shows the pictures inside their tiles rounded less than the tiles
- Needs: M14
- Extends: design — corners
- Closes: —

## M16 — The rows of the menu

- Priority: must
- Works after it: the shade of a row of the menu is rounded by the rounding of its list less the distance between them; nothing else about the menu changes
- Observed by: the checks of the menu pass; then a picture of the real window shows the shaded row rounded less than its list, with its rows where they were
- Needs: M15
- Extends: design — corners; shell — the main menu
- Closes: —

## M17 — The rows of the drop-down

- Priority: must
- Works after it: the shade of a row of the drop-down is rounded by the rounding of its list less the distance between them, as in the menu, and its text stands under the text of the field
- Observed by: the checks of the drop-down pass; then a picture of the real window shows the shaded row rounded less than its list
- Needs: M16
- Extends: design — corners
- Closes: —

## M18 — Levels of rounding and of shade

- Priority: must
- Works after it: what stands inside a rounded box is always rounded less than the box, and every area and control is a step away from what it lies on, in one direction, in every theme
- Observed by: the checks of the levels and of the steps pass; then pictures of the real window show the appearance section in every theme and variant, the version panel, the menu and the language list
- Needs: M17
- Extends: design — corners, colours, contrast, themes and depth
- Closes: —

## M19 — One list of commands

- Priority: must
- Works after it: the person notices no change; the settings, the exit and the full screen are declared once, and the menu and the keys follow that declaration
- Observed by: the checks of commands and of shell on the menu and the shortcuts pass; then the program is started, each of the three commands is used from the menu and by its combination, in a Latin and a non-Latin layout, and a picture shows the menu as it was
- Needs: M1, M6
- Extends: shell — the menu, the shortcuts and the commands of Cronus; language — the titles of commands
- Closes: commands

## M20 — The command palette

- Priority: must
- Works after it: the person presses `Ctrl+Shift+P`, types part of what they want in either language and runs it with Enter
- Observed by: the checks of palette, of commands on finding and of shell on the menu and the shortcuts pass; then the program is started, the palette is opened from the main view, from the settings and from the menu, a command is found by its title, by a word of the other language and in the wrong layout and is run, and pictures show the palette in both variants and at the smallest size
- Needs: M1, M19
- Extends: commands — finding commands by a text and the words they are found by; design — the text, the sizes and the corners of the palette; shell — its entry in the menu and its combination
- Closes: palette

## M21 — The tabs of the workspaces

- Priority: must
- Works after it: the person sees a strip of tabs under the title strip with the home workspace first, adds their projects by the plus, goes from one to another and closes them, also when there are more than fit
- Observed by: the checks of workspaces, of design on the sizes and the contrast, and of shell on the menu and the shortcuts pass; then the program is started, folders are added by the button, and pictures show the strip with none, a few and sixteen projects in both variants and at the smallest size, with the list of all the projects open
- Needs: M1, M19, M20
- Extends: design — the text, the sizes and the corners of the tabs; shell — the strip in the content area, the entry in the menu and the combination; commands — the command that adds a project
- Closes: workspaces

## M22 — The place of the strip of tabs

- Priority: must
- Works after it: the person puts the strip of tabs at the top, the bottom, the left or the right, on the appearance page or by a key of the interface file
- Observed by: the checks of workspaces on the place and of settings on the sections and the file pass; then the program is started, each place is chosen in the settings and by the file, and pictures show the four places with a few and with sixteen projects
- Needs: M2, M21
- Extends: workspaces — the place of the strip; settings — the choice and the key
- Revises: workspaces — when the dots of a tab are seen and how far its name stands from its picture; design — the column at a side and its menus
- Closes: —

## M23 — Projects are kept

- Priority: must
- Works after it: the person starts Cronus again and finds the projects they had open
- Observed by: the checks of workspaces on keeping and of commands on what a command changes pass; then the program is started twice, with a folder moved away in between, and pictures show the tabs
- Needs: M19, M21
- Extends: workspaces — keeping the open projects; commands — what adding a project changes
- Closes: —

## M24 — Pictures of projects

- Priority: should
- Works after it: the person gives a project a picture of their own and recognises its tab by it
- Observed by: the checks of workspaces on the picture pass; then a picture is chosen and taken back on the real window
- Needs: M21
- Observed after: M23
- Extends: workspaces — the picture and the menu of a tab
- Closes: —

## M25 — The tabs of the component library

- Priority: must
- Works after it: the person sees the tabs of the component library, and opens the menu of a tab by its three dots to show its folder, copy its path or close it
- Observed by: the checks of workspaces and of design on the library pass; then the program is started, folders are added, and pictures show the strip, the menu of a tab and the list of sixteen projects in both variants and at the smallest size
- Needs: M1, M21
- Revises: workspaces — how the tabs look, what a tab holds and how it is closed; design — the sizes and corners of the tabs
- Closes: —

## M26 — One line and one text

- Priority: must
- Works after it: at the bottom the tabs and the status bar read as one, and the text of the tabs is that of the side panel of the settings
- Observed by: the checks of workspaces pass; then the program is started and pictures show the four places and the menu in both variants
- Needs: M1, M22
- Revises: workspaces — the line at the bottom and the row of tabs; design — the text of the tabs and of their menus
- Closes: —

## M27 — The shape of a tab and names that do not fit

- Priority: must
- Works after it: the strip shows the button of the list only when tabs are out of sight, the shown tab is a shade rounded away from the line, and a cut name can be read by putting the pointer on it
- Observed by: the checks of workspaces and of design pass; then the program is started and pictures show a few and many tabs at the four places, a long name at rest and running, and the list
- Needs: M1, M26
- Revises: workspaces — the shape of a tab and when the list is offered; design — names that do not fit
- Closes: —

## M28 — A round button on a tab, words at a side

- Priority: must
- Works after it: the dots of a tab stand in an even circle, and at a side the button that adds says what it does
- Observed by: the checks of workspaces pass; then the program is started and pictures show the button under the pointer and the column
- Needs: M1, M27
- Revises: workspaces — the button of a tab and the button that adds at a side; design — the corners of the button on a tab
- Closes: —

## M29 — Tips on buttons without words, and no `Close others`

- Priority: must
- Works after it: a button that shows only a symbol tells what it does, and by which keys, when the pointer rests on it, and the menu of a tab ends with `Close`
- Observed by: the checks of design and of workspaces pass; then the program is started and pictures show the tips of the buttons of the strips and the menu of a tab
- Needs: M1, M28
- Revises: design — tips on buttons without words; workspaces — the menu of a tab and what closes a project
- Closes: —

## M30 — The search of the settings

- Priority: must
- Works after it: the search in the side panel is a button; it opens the palette looking in the settings, and a chosen card is brought in sight
- Observed by: the checks of settings, palette, commands and shell pass; then the program is started and pictures show the button, its tip, the palette with its rows and the page after the choice
- Needs: M2, M19, M20
- Observed after: M29
- Revises: settings — the search; palette — what it looks in; commands — the command that opens the search; shell — its combination
- Closes: —

## M31 — The direction of reading

- Priority: must
- Works after it: the library reads from left to right on every system, and the product says how text and interface stand with languages that read from right to left
- Observed by: the check of design passes; then the program is started and pictures show tabs named in Arabic and in Hebrew
- Needs: M1
- Revises: design — reading direction
- Closes: —

## M32 — Keys on caps

- Priority: must
- Works after it: the search button in the side panel shows its keys on caps while the pointer is over it, and has no tip
- Observed by: the checks of design and settings pass; then the program is started and pictures show the button at rest and under the pointer in both variants
- Needs: M1, M2
- Observed after: M30
- Revises: design — tips on buttons without words, and keys on caps; settings — the search
- Closes: —

## M33 — An icon of its own

- Priority: should
- Works after it: the window of the program, its button in the taskbar and its file carry the mark of Cronus
- Observed by: the check of shell passes; then the program is started and its window class answers with the icon
- Needs: M1
- Observed after: M32
- Revises: shell — the icon
- Closes: —

## M34 — Room at the left edge of the strip

- Priority: must
- Works after it: the first tab of the strip stands 4 units in from its left edge at every place
- Observed by: the check of workspaces passes; then the program is started and pictures show the strip at the four places
- Needs: M21
- Observed after: M33
- Revises: workspaces — the strip of tabs
- Closes: —

## M35 — A log that tells about Cronus

- Priority: should
- Works after it: a development build logs no warning that comes from the machine or from a library's own habit
- Observed by: the check of shell passes; then the development build is started and its log holds only information
- Needs: M1
- Observed after: M34
- Revises: shell — the log
- Closes: —

## M36 — A side panel in the workspace of a project

- Priority: must
- Works after it: the shown project has a side panel that begins with its picture, its name and its folder, and an empty place for content beside it
- Observed by: the checks of workspaces and settings pass; then the program is started and pictures show the panel in both variants and at the smallest size
- Needs: M8, M21, M22
- Observed after: M35
- Revises: settings — the side panel is shared; product — what a project holds
- Closes: —

## M37 — The sizes of the layout in a table of the project

- Priority: should
- Works after it: the sizes and spaces of the layout are changed in one file of the project and the next build carries them; the appearance page no longer shows the interface file
- Observed by: the checks of design and settings pass; then a number is changed in the table, the program is built and the window shows it, and a word in place of a number stops the build
- Needs: M8
- Observed after: M36
- Revises: design — sizes; settings — the interface file
- Closes: —

## M37 — The home workspace is a project, and a project has a search

- Priority: must
- Works after it: the home workspace has the side panel of a project, with a house, `Home` and `System project`, and under what a workspace is stands a search that opens a palette of the project
- Observed by: the checks of workspaces, palette and commands pass; then the program is started and pictures show the panel at home and in a project, the caps under the pointer and the open palette in both variants
- Needs: M20, M30, M32, M36
- Observed after: M36
- Revises: workspaces — the side panel; palette — its scopes; commands — the search
- Closes: —

## M38 — The features in the side panel, as a look only

- Priority: must
- Works after it: under the search the panel lists Dashboard, Chat, Kanban and Schedule; pressing one marks it and shows its name in the place beside the panel
- Observed by: the check of workspaces passes; then the program is started and pictures show the entries at rest, under the pointer and chosen in both variants
- Needs: M36, M37
- Observed after: M37
- Revises: workspaces — the side panel
- Closes: —

## M39 — The foot of the side panel, as a look only

- Priority: must
- Works after it: the panel ends in a foot pinned to its bottom, with the settings of the project and help at its start and run, pause and stop, as on a player, at its end; pressing one of the three marks it for the shown workspace
- Observed by: the check of workspaces passes; then the program is started and pictures show the foot at rest, under the pointer and with its tips in both variants
- Needs: M38
- Observed after: M38
- Revises: workspaces — the side panel
- Closes: —

## M40 — The sign of a project on its tab, as a look only

- Priority: must
- Works after it: the tab of a workspace that was last asked to run shows a triangle, and one asked to pause shows two bars, after its name and before its three dots
- Observed by: the check of workspaces passes; then the program is started and pictures show the sign on a project and on the home tab
- Needs: M39
- Observed after: M39
- Revises: workspaces — the strip
- Closes: —

## M41 — A line above the status bar in the main view

- Priority: must
- Works after it: a thin line lies between the content area and the status bar in the main view, with the tabs of the projects at any of the four places
- Observed by: the check of shell passes; then the program is started and pictures show the line with the tabs at the top and at the bottom
- Needs: M40
- Observed after: M40
- Revises: design — patterns not used; shell — the status bar
- Closes: —

## M42 — The player of two buttons

- Priority: must
- Works after it: the foot has a button that runs and pauses and one that stops, with every state leading to the others
- Observed by: the check of workspaces passes; then the program is started and pictures show the foot at rest and after each press
- Needs: M41
- Observed after: M41
- Revises: workspaces — the foot
- Closes: —

## M43 — The sign in place of the picture, and the player in the menu of a tab

- Priority: must
- Works after it: a tab shows what goes on in its project in place of its picture, and the menu of its three dots holds the buttons that run, pause and stop it before the closing
- Observed by: the check of workspaces passes; then the program is started and pictures show the sign and the menu
- Needs: M42
- Observed after: M42
- Revises: workspaces — the tabs
- Closes: —

## M44 — The settings of a project

- Priority: must
- Works after it: the settings of a project open from the foot and from the menu of its tab in the place for content, beside the panel of the project, with a panel of their own
- Observed by: the check of workspaces passes; then the program is started and pictures show the page
- Needs: M43
- Observed after: M43
- Revises: workspaces — the settings of a project
- Closes: —

## M45 — The panel inside the settings of a project has a width of its own

- Priority: must
- Works after it: dragging the edge of the panel of the settings of a project changes it alone, without a jerk, and dragging the edge of the panel of the project changes it alone
- Observed by: the check of workspaces passes; the edges are dragged stepwise in tests
- Needs: M44
- Observed after: M44
- Revises: workspaces — the settings of a project
- Closes: —

## M46 — Help as a question mark in a circle

- Priority: must
- Works after it: the help button of the foot shows a question mark in a circle
- Observed by: the check of workspaces passes; then the program is started and a picture shows the foot
- Needs: M45
- Observed after: M45
- Revises: workspaces — the foot
- Closes: —

## M47 — The home tab keeps its house and has the dots and the menu

- Priority: must
- Works after it: the home tab shows its house, its name, the sign while its workspace runs or is paused, and the three dots with a menu of the settings of the project and the player
- Observed by: the check of workspaces passes; then the program is started and pictures show the tab and its menu
- Needs: M46
- Observed after: M46
- Revises: workspaces — the home workspace, the sign of a tab
- Closes: —

## M48 — The player in the menu as entries with symbols

- Priority: must
- Works after it: the menu of a tab holds `Run`, `Pause` or `Resume`, and `Stop` as entries of the kind the others are, with a symbol before their words
- Observed by: the check of workspaces passes; then the program is started and a picture shows the menu
- Needs: M47
- Observed after: M47
- Revises: workspaces — what a tab shows
- Closes: —

## M49 — The side of the panels of a project is chosen in the settings

- Priority: must
- Works after it: the appearance section holds a card that puts the panel of a project, and the panel of its settings, at the left or at the right; the choice holds after a restart
- Observed by: the check of settings and workspaces passes; then the program is started and pictures show the card and the panel at the right
- Needs: M48
- Observed after: M48
- Revises: settings — the sections, the interface file; workspaces — the side panel of a workspace
- Closes: —

## M50 — The sign takes the place of the house on the home tab

- Priority: must
- Works after it: the home tab shows the triangle or the two bars where its house stood, with its name and its three dots where they were
- Observed by: the check of workspaces passes; then the program is started and a picture shows the tab running
- Needs: M49
- Observed after: M49
- Revises: workspaces — the sign of a tab
- Closes: —

## M51 — The line under the name in the head of the panel is small and of the ordinary type

- Priority: must
- Works after it: the path of a project, and `System project` at home, stand under the name in 10 units of the ordinary type
- Observed by: the check of workspaces passes; then the program is started and a picture shows the head
- Needs: M50
- Observed after: M50
- Revises: workspaces — the side panel of a workspace
- Closes: —

## M52 — The panel of the settings of a project stays at the left

- Priority: must
- Works after it: with the panel of a project at the right, the panel inside its settings stands at the left edge and the page lies between the two
- Observed by: the check of workspaces passes; then the program is started and a picture shows the settings with the panel at the right
- Needs: M51
- Observed after: M51
- Revises: settings — the side of the panel of a project; workspaces — the settings of a project
- Closes: —

## M53 — A search in the settings of a project

- Priority: must
- Works after it: a button under `Back to project` opens a palette that finds the sections of the settings of the project
- Observed by: the check of workspaces and palette passes; then the program is started and pictures show the button and the palette
- Needs: M52
- Observed after: M52
- Revises: workspaces — the settings of a project; palette — opening and closing
- Closes: —

## M54 — A gear on the title strip

- Priority: must
- Works after it: a gear button stands at the right end of the title strip before minimise, and pressing it opens the settings of the application
- Observed by: the check of shell passes; then the program is started and pictures show the strip with the gear and the settings it opened
- Needs: M1
- Observed after: M53
- Revises: shell — the title strip
- Closes: —

## M55 — The libraries of the desktop program in its own manifest

- Priority: must
- Works after it: the manifest at the root holds the workspace alone, and the manifest of the desktop program names the libraries it uses
- Observed by: the check of shell passes; then the program is built and started and shows what it showed, and the locked versions are the same
- Needs: M1
- Observed after: M54
- Revises: shell — the manifests
- Closes: —

## M56 — Moving a tab

- Priority: must
- Works after it: the person drags a tab of a project over another and the order of the tabs changes, with the home tab staying first, and the order is there after a restart
- Observed by: the check of workspaces on moving a tab passes; then the program is started and pictures show a tab being carried and the order after it
- Needs: M23
- Extends: workspaces — moving a tab
- Closes: —

## M57 — A button stays shaded while what it opened is open

- Priority: must
- Works after it: the gear of the title strip, the gear of a project, the version in the status bar and the three dots of the main menu stay shaded while what they opened is open, and a second press on either gear closes the settings
- Observed by: the check of shell and workspaces passes; then the program is started and pictures show the four buttons at rest, open and closed again
- Needs: M54, M56
- Observed after: M56
- Revises: design — depth; shell — the title strip, the main menu, the version panel; workspaces — the foot of the side panel, the settings of a project
- Closes: —

## M58 — The picture of a project is given in its settings

- Priority: should
- Works after it: the person gives a project a picture and takes it back on the page `General` of the settings of the project, and the menu of a tab has no entry for it
- Observed by: the checks of workspaces on the picture and on the settings of a project pass; then the program is started and pictures show the menu of a tab, the page with the card and the page after the picture is taken back
- Needs: M24, M57
- Observed after: M57
- Revises: workspaces — a picture of one's own, the settings of a project
- Closes: —

## M59 — A name of one's own on the tab

- Priority: should
- Works after it: the person writes a name for a project on the page `General` of its settings and sees it on the tab, in the head of the side panel and after a restart, while the folder keeps its name, and takes it back there
- Observed by: the checks of workspaces on the name of a project and on the settings of a project pass; then the program is started, a name is typed and taken by Enter and taken back by the button, and pictures show the page and the tab in both variants
- Needs: M58
- Observed after: M58
- Revises: workspaces — what a tab shows, projects are kept, the settings of a project; design — the controls of the pages
- Closes: —

## M60 — The picture a project brings with it

- Priority: should
- Works after it: a project that has an icon or a logo in its folder is shown with it on the tab, in the head of the side panel and on the card of its settings, which names the file, until the person gives another picture; the log of the program names no font that is not used
- Observed by: the checks of workspaces on the found picture and of shell on the log pass; then the program is started with real projects, and pictures show the tabs and the card in both variants
- Needs: M59
- Observed after: M59
- Revises: workspaces — what a tab shows, a picture of one's own; shell — a log that tells about Cronus
- Closes: —

## M61 — Back and forward

- Priority: must
- Works after it: the person goes back and forward through the visited tabs by the two buttons of the title strip, by `Alt+Left` and `Alt+Right`, by the side buttons of a mouse and from the palette; a button with nowhere to go is dimmed
- Observed by: the checks of shell, commands and workspaces on the way through the tabs pass; then the program is started with real projects, the buttons and a mouse are used, and pictures show the strip in both variants
- Needs: M57
- Revises: shell — back and forward, keyboard shortcuts; commands — the combinations that are allowed; workspaces — the open workspaces keep the way through them
- Closes: —

## M62 — A folder dropped on the strip

- Priority: must
- Works after it: the person carries a folder from the file manager over the strip of tabs, sees by a line where its tab will stand, and lets it go there: the project is open and shown
- Observed by: the checks of workspaces on the dropped folder pass; then the program is started and the person drops a folder of their own
- Needs: M56, M61
- Observed after: M61
- Revises: workspaces — the open workspaces take folders at a place and from another program
- Closes: —

## M63 — Moving the entries of the side panel

- Priority: must
- Works after it: the person carries Kanban and Schedule to another place in the side panel, sees by a line where they will stand, and finds the order again after a restart; Dashboard and Chat stay in their places
- Observed by: the checks of workspaces on the moving of an entry and of settings on the kept choices pass; then the program is started, an entry is carried, and pictures show it in both variants
- Needs: M56, M62
- Observed after: M62
- Revises: workspaces — the features in the side panel, the copy of a carried tab; settings — the kept choices
- Closes: —

## M64 — Creating a project

- Priority: must
- Works after it: the person makes a new project from the menu, the plus or the keys, by typing its name, sees it opened, and says in the settings in which folder projects are kept
- Observed by: the checks of workspaces on creating and adding a project and of settings on the folder of the projects pass; then the program is started, a project is created, and pictures show the dialog in both variants
- Needs: M63
- Observed after: M63
- Revises: workspaces — the strip of tabs, adding a project, the tabs of the library; settings — the sections, the kept choices; shell — the main menu, the keyboard shortcuts; commands — what a command changes; design — the tips, what is taken from the kit
- Closes: —

## M65 — The window opens as it was left

- Priority: must
- Works after it: the person closes the program and finds the window at the next start with the size, at the place and as full as it was
- Observed by: the checks of shell on the opening of the window pass; then the program is started, its window is moved, maximised, minimised and closed, and it stands as it was left when it is started again
- Needs: M64
- Observed after: M64
- Revises: shell — one window on start; settings — the kept choices
- Closes: —

## M66 — A sign that gives a changed setting back

- Priority: must
- Works after it: the person sees in the settings what is not as it was at first, reads what it was, and gives it back with one press
- Observed by: the checks of settings on giving a setting back pass; then pictures of the real window show the sign and its tip in both variants
- Needs: M65
- Observed after: M65
- Revises: settings — settings of the application; design — what is taken from the kit
- Closes: —

## M67 — The other buttons of the mouse on a tab

- Priority: must
- Works after it: the person closes a project with the middle button and opens the menu of a tab with the right one
- Observed by: the checks of workspaces on the other buttons of the mouse pass; then the real window is driven by both buttons at two sizes
- Needs: M21
- Observed after: M66
- Revises: workspaces — what a tab shows, closing a project, the tabs of the library
- Closes: —

## M68 — Commands with a value to choose

- Priority: must
- Works after it: the person finds the theme, the colour scheme and the language in the palette and chooses among them there
- Observed by: the checks of commands on what a command has to be told and of palette on the values pass; then the real window is driven through a choice in both variants
- Needs: M1, M6, M19, M20
- Observed after: M67
- Revises: commands — what a command declares, joining the list, finding; palette — opening, what is listed, choosing; language — the language in use; shell — the manifests, the commands of Cronus
- Closes: —

## M69 — Cronus on the command line

- Priority: must
- Works after it: the person, a script or an agent opens, lists and closes projects and chooses the theme, the colour scheme and the language by `cronus`, and an open window follows
- Observed by: the checks of commands on the command line and on programs that run at the same time pass; then the program is run beside the real window, which follows each change
- Needs: M1, M2, M19, M21, M68
- Observed after: M68
- Revises: commands — the names, what a command changes; settings — the kept choices; workspaces — the kept projects; shell — the manifests, the commands of Cronus
- Closes: —

## M70 — The page of the chat

- Priority: must
- Works after it: the person opens the chat of a workspace, writes, sends and reads what was said, each workspace apart
- Observed by: the checks of workspaces on the page of the chat pass; then the real window is driven through two messages in both variants
- Needs: M21
- Observed after: M69
- Revises: workspaces — the features in the side panel; design — GPUI Kit
- Closes: —

## M71 — A menu of help

- Priority: must
- Works after it: the person comes from the question mark in the foot to the palette, the documentation, what is new, the report of a problem and the look for updates
- Observed by: the checks of workspaces on the menu of help and of commands on the names pass; then the real window shows the menu in both variants
- Needs: M1, M19, M21
- Observed after: M70
- Revises: workspaces — the foot of the side panel; commands — the names, what a command changes; shell — the main menu, the version panel, the commands of Cronus; design — GPUI Kit
- Closes: —

## M72 — Comments on the parts of the window

- Priority: should
- Works after it: the person points at a part of the running window, leaves a comment, and sees the answer of whoever carried it out
- Observed by: the checks of comments pass with the feature of the development build; then one comment goes from the real window through the commands and back in both variants
- Needs: M1, M19, M69
- Observed after: M71
- Revises: shell — the manifests, the commands of Cronus
- Closes: comments

## M73 — A picture covers its square

- Priority: should
- Works after it: the picture of a project fills its square on the tab, in the head of the panel and in the settings, with round corners
- Observed by: the check of workspaces on the picture passes; then the real window shows a picture that is not square in both variants
- Needs: M21
- Observed after: M72
- Revises: workspaces — a picture of one's own
- Closes: —

## M74 — What a card of a project holds stays in it

- Priority: should
- Works after it: the buttons and the field in the settings of a project stay inside their cards at every width of the window
- Observed by: the check of workspaces on the settings of a project passes; then the real window shows the cards at 1000 units and at its least width
- Needs: M21
- Observed after: M73
- Revises: workspaces — the settings of a project
- Closes: —

## M75 — The style table shapes the strip of tabs

- Priority: should
- Works after it: the developer changes the sizes and spaces of the strip of tabs in the style table, for the row and the column apart, and the running development build shows them when the table is saved
- Observed by: the checks of design on the style table pass; then the real window of the development build follows a changed, a broken and a repaired table, and with the table untouched the strip looks as before at its four places
- Needs: M1
- Observed after: M74
- Revises: design — the style table
- Closes: —

## M76 — The style table shapes the side panel

- Priority: should
- Works after it: the developer changes the sizes and spaces of the side panels in the style table, and the running development build shows them when the table is saved
- Observed by: the checks of design on the style table pass; with the table untouched the side panels stand as before
- Needs: M1
- Observed after: M75
- Revises: design — the style table
- Closes: —

## M77 — The style table shapes the cards of the settings

- Priority: should
- Works after it: the developer changes the sizes and spaces of the cards of the settings in the style table, and the running development build shows them when the table is saved
- Observed by: the checks of design on the style table pass; with the table untouched the pages of the settings look as before
- Needs: M1
- Observed after: M76
- Revises: design — the style table
- Closes: —

## M78 — The style table shapes the dialogs

- Priority: should
- Works after it: the developer changes the sizes and spaces of a dialog in the style table, and the running development build shows them when the table is saved
- Observed by: the checks of design on the style table pass; with the table untouched the dialog looks as before
- Needs: M1
- Observed after: M77
- Revises: design — the style table
- Closes: —

## M79 — The style table shapes the command palette

- Priority: should
- Works after it: the developer changes the sizes and spaces of the command palette and of the searches made like it in the style table, and the running development build shows them when the table is saved
- Observed by: the checks of design on the style table pass; with the table untouched the palette looks as before
- Needs: M1
- Observed after: M78
- Revises: design — the style table
- Closes: —

## M80 — The style table shapes the menus

- Priority: should
- Works after it: the developer changes the sizes and spaces of the main menu and of the list of a drop-down, and the width of the words of the other menus, in the style table, and the running development build shows them when the table is saved
- Observed by: the checks of design on the style table pass; with the table untouched the menus look as before
- Needs: M1
- Observed after: M79
- Revises: design — the style table
- Closes: —

## M81 — The style table shapes the title strip and the status bar

- Priority: should
- Works after it: the developer changes the sizes and spaces of the title strip, of the status bar and of the panel the version opens in the style table, and the running development build shows them when the table is saved
- Observed by: the checks of design on the style table pass; with the table untouched the two strips look as before
- Needs: M1
- Observed after: M80
- Revises: design — the style table
- Closes: —

## M82 — The style table shapes the pages

- Priority: should
- Works after it: the developer changes the room around a page, in a wide and in a narrow window, and the line under its heading in the style table, and the running development build shows them when the table is saved
- Observed by: the checks of design on the style table pass; with the table untouched the pages look as before
- Needs: M1
- Observed after: M81
- Revises: design — the style table
- Closes: —

## M83 — The style table shapes the chat

- Priority: should
- Works after it: the developer changes the sizes and spaces of the messages, of the box of the field and of the button that sends in the style table, and the running development build shows them when the table is saved
- Observed by: the checks of design on the style table pass; with the table untouched the chat looks as before
- Needs: M1
- Observed after: M82
- Revises: design — the style table
- Closes: —

## M84 — One folder for the person

- Priority: must
- Works after it: the person finds the settings and everything else Cronus keeps for them in `.cronus` in their home folder, with what is true on this device only in `local` inside it, and their projects, pictures and choices are there as before
- Observed by: the checks of folders pass; then the program is started with the files of the earlier place and no person's folder, shows the same tabs, theme and place of the window, and the earlier files are as they were; the command line and the comments find the same files
- Needs: M4, M69, M72
- Observed after: M1, M83
- Revises: settings — where the kept choices stand; comments — where the queue stands
- Closes: folders

## M85 — An installer for Windows

- Priority: must
- Works after it: the person runs one file, says for whom and into which folder, and starts Cronus from the menu of the system; `cronus` works in a new terminal; removing Cronus leaves what is theirs
- Observed by: the checks of delivery on installing, on the command and on removing are gone through on a disposable Windows with an unsigned build for trials: for one person, for everyone, into a chosen folder, over itself, without questions, and removed (P42 observed in M85)
- Needs: M1, M84
- Observed after: M4
- Closes: delivery

## M86 — Cronus looks for a new version when allowed

- Priority: must
- Works after it: the person allows Cronus in the settings to look for new versions once a day, and reads in the version panel only of versions the product published
- Observed by: the checks of delivery on looking and on what the product published pass with a list served from the device; each forged list and file is refused
- Needs: M1, M4, M85
- Extends: delivery — the looking and the checking of what is found
- Revises: settings — a card for the updates; shell — the check that was allowed; folders — the place of the day of the last look
- Closes: —

## M87 — Updating from inside, and the way back

- Priority: must
- Works after it: the person brings an installed Cronus to the next version with two presses and goes back to the one before with one, with the same projects open
- Observed by: the checks of delivery on updating, on the way back and on who brings the updates are gone through on a disposable Windows with a list and two installers served from the device; nothing is published for it
- Needs: M1, M4, M85, M86
- Extends: delivery — the replacing of the program and the way back
- Revises: settings — the way back in the card; shell — the states of getting a version, and the mark at its number; folders — the place of the received installers
- Closes: —

## Backlog

- The features behind the entries of the side panel: Dashboard, Chat, which holds the sessions, Kanban and Schedule, as plugins that come with Cronus. Plugins are installed, removed, switched off and updated on a page of the global settings; the settings of a project can only switch them off and update them. The model of a plugin is not thought out yet; the way the harness the person named does it is looked at then — must — after the look of the panel is approved
- What the player of the foot does: it runs, pauses and stops the work of the project — must — waits for work that Cronus can run
- What answers in the chat, how a chat is kept, and which of the features is built next — must — put off by the user on 2026-12-22 until the base of the desktop version stands
- Sub-levels under a feature in the side panel, such as the sessions under Chat, one system for all such cases — must — decided with the user when Chat is built
- A sign on a tab for a project that waits for the person, and signs that tell the truth about work that really runs — must — waits for work that Cronus can run; the signs of running and paused are drawn already and follow the buttons of the foot
- A drop-down whose list outgrows the window has no scroll bar, against design.7 — must — waits for a set of choices that long; the only set has three

- The interface for a language that reads from right to left: every layout with logical edges, a mirrored side panel, strip and menus, and a translation to read it — should — waits for the first such translation, and the text of the chat and the editor (caret, selection, the direction of each paragraph) waits for them (design.14, D43)
- The first file in the Cronus folder of a project (folders.3, folders.b3) and the question before what a stranger's project brings takes effect (P46) — must — waits for the first setting or plugin that is shared by those who work on a project
- The signature of the publisher (delivery.10), the key of the updates and the first published release — must — waits for the user to settle who signs; until then a build is for trials
- Installation and updates on macOS and Linux (D50) — should — waits for the first build of the program on them, after the first stage
