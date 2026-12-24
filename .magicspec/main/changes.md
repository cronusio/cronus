# Changes

## C1 — Own title strip, one tone, version panel, appearance and colour schemes

- Source: request of the user, 2026-12-16, given in words from a phone and confirmed with the plan of five small deliveries
- Kind: revision
- Status: built
- Affects: P2, P3, P10, P11, P12, P13, design.1, design.3, design.5, design.6, shell.1, shell.2, shell.5, shell.6, shell.7, shell.8, shell.9, shell.10, shell.11, shell.12, settings.1, settings.2, settings.3, settings.4, design.b1, design.b3, settings.b1, settings.b2, settings.b3, settings.b4, shell.b4, shell.b5, shell.b6, shell.b7, shell.b8, shell.b9, shell.b10
- Changes: P2 — the version without the name; P3 — menu and settings are no longer left out; design.1 — light and dark, one colour for the three areas, chrome withdrawn; design.3 — sizes of the title strip and menu, no line on the status bar; design.5 — no separation between the areas; shell.1 — own title strip; shell.2 — the strip in the layout; shell.5 — the settings page may be shown; shell.6 — version only, ground colour, opens a panel; shell.7 — the shorter text; shell.8 — controls take the focus
- Built by: M1, M2, M3, M4, M5
- Evidence: shell.1 keeps the title strip of the operating system, design.1 states one dark appearance and a chrome tone apart from the ground, shell.6 shows the name with the version and reacts to nothing
- Why: the window is to look like one surface and to carry its own menu, navigation and settings

## C2 — The main menu holds placeholder entries

- Source: request of the user, 2026-12-16: make the dropdown menu with placeholder items like the reference application
- Kind: revision
- Status: built
- Affects: shell.10, shell.b7
- Changes: shell.10 — five groups of entries in place of `Settings` alone; only `Settings` and `Exit` do anything; shell.b7 — constant tables and two actions
- Built by: M2
- Evidence: shell.10 names a list that holds `Settings` and nothing else
- Why: the person wants to see and judge the shape of the whole menu before its features exist

## C3 — Two levels of settings, and the language of the interface

- Source: request of the user, 2026-12-16: there will be two levels of settings, one for the whole application and one for each project; the application settings offer a change of language
- Kind: addition
- Status: built
- Affects: P11, P14, P15, language, language.1, language.2, language.b1, language.b2, settings.5, settings.b4, settings.b5, shell
- Changes: P11 — the settings are those of the application; P14 — new, the two levels; P15 — new, the choice of a language; language.1 and language.2 — new, the texts in each language and the one in use; settings.5 — new, the choice on the settings page; settings.b4 — the kept choices hold the language too; shell — its texts come from the language component
- Built by: M4, M6
- Evidence: the documents name one settings page with appearance and colour scheme, and no language
- Why: the person works in more than one language, and what differs between projects is set for each project

## C4 — The settings take the window, with their sections at the side

- Source: request of the user, 2026-12-16: make the application settings with a side panel, in the form of a sketch they keep
- Kind: revision
- Status: built
- Affects: settings.1, settings.6, shell.5, design.1, design.3, settings.b1, settings.b6
- Changes: settings.1 — the settings take the whole window, with a strip of their own; settings.6 — new, the side panel and its sections, only the general one built; shell.5 — the content area holds nothing; design.1 — card, selected and text faint; design.3 — sizes of the side panel and of a page
- Built by: M7
- Evidence: settings.1 puts one page in the content area with the title strip and the status bar around it
- Why: the person wants to see and judge the whole of the settings before the sections are built

## C5 — The theme is chosen in the appearance section

- Source: request of the user, 2026-12-16: make the themes in the appearance section, taking other applications as further examples
- Kind: revision
- Status: built
- Affects: settings.2, settings.6, design.1, design.b1
- Changes: settings.2 — the choice stands in the appearance section as three small pictures of the window; settings.6 — the appearance section is built too; design.1 — on danger; design.b1 — the variant in use follows the choice
- Built by: M4
- Evidence: settings.6 says that only the general section holds anything
- Why: the settings now have a place of their own for the appearance

## C6 — Colour scheme and themes by their names, the language from a list

- Source: request of the user, 2026-12-16: make the colour schemes, name these sections as a reference application does, round the dark picture, and make the choice of a language a drop-down list, since there will be many
- Kind: revision
- Status: built
- Affects: P11, settings.2, settings.3, settings.5, settings.6, design.1, design.4, design.6, design.b1, design.b2, design.b3, settings.b2, settings.b3, settings.b4, settings.b5
- Changes: P11 — a colour scheme and a theme; settings.2 — light, dark or system is called the colour scheme, and each picture keeps its rounded corners; settings.3 — the named sets of colours are called themes and are shown as cards; settings.5 — a list that opens; settings.6 — what the appearance section holds; design.1 — accent; design.4 — the colours it is computed against; design.6 — the name; design.b1 and design.b2 — the colours live in `palettes`; design.b3, settings.b2 and settings.b3 — `Theme` and `ColorScheme`; settings.b4 — what is kept; settings.b5 — the list
- Built by: M5
- Evidence: settings.3 names the sets of colours colour schemes, settings.2 calls light or dark the theme, and settings.5 offers the languages in a row
- Why: the words are to mean what the person knows them to mean, and a row does not hold many languages

## C7 — A theme is shown by a picture of the window

- Source: request of the user, 2026-12-16: the themes as blocks like those of the colour scheme, not circles
- Kind: revision
- Status: built
- Affects: settings.3, settings.b3
- Changes: settings.3 and settings.b3 — a small picture of the window in the theme in place of the two dots
- Built by: M5
- Evidence: settings.3 shows the colours of the two variants of a theme
- Why: a picture shows what a theme does to the window, and two dots do not

## C8 — An interface file set by hand, and a side panel whose width is dragged

- Source: request of the user, 2026-12-16: a configuration of the interface with keys and values that can be changed by hand, such as the rounding of boxes from 0 to 10 and a side panel at the left or right between a narrowest and a widest width; in the RON format with comments in English
- Kind: addition
- Status: built
- Affects: P16, settings.7, settings.8, design.2, design.3, design.b1, settings.b4, settings.b7, settings.b8, shell.b6
- Changes: P16 — new; settings.7 and settings.8 — new, the file and the width of the panel; design.2 and design.3 — the values are those until the file says otherwise, and a card has corners of 10 units; design.b1 — the sizes the file sets are functions; settings.b4 — the dragged width is kept; settings.b7 and settings.b8 — new; shell.b6 — the height of the strip
- Built by: M8
- Evidence: every size of the interface is a constant, and the side panel has one width at one side
- Why: the person wants to shape the interface without a new build

## C9 — The bars stay around the settings

- Source: request of the user, 2026-12-16: the status bar, like the bar at the top, is seen in every state
- Kind: revision
- Status: built
- Affects: settings.1, settings.b1, shell.5
- Changes: settings.1 and settings.b1 — the settings show between the title strip and the status bar and have no strip of their own; shell.5 — the content area shows the settings
- Built by: M9
- Evidence: settings.1 gives the settings the whole window, over the status bar
- Why: the bars belong to the application and not to one view

## C10 — Keyboard shortcuts

- Source: request of the user, 2026-12-16: keyboard shortcuts, after the examples of other applications
- Kind: revision
- Status: built
- Affects: P17, shell.10, shell.13, shell.b7, shell.b11
- Changes: P17 — new; shell.13 and shell.b11 — new, the combinations and their binding; shell.10 and shell.b7 — the menu states the keys, and full screen works
- Built by: M9
- Evidence: shell.10 says that no entry states a keyboard shortcut
- Why: what is used often is reached without the pointer

## C11 — The font and the text sizes of a reference application

- Source: request of the user, 2026-12-16: the fonts and their sizes as in a reference application, everywhere, the status bar included, with a free analogue if its font is not free
- Kind: revision
- Status: built
- Affects: design.2, design.3, design.b1, design.b4, settings.7
- Changes: design.2 — Geist and a size for each use of text; design.3 — the text sizes of a page move to design.2; design.b1 and design.b4 — the sizes and the font in the code; settings.7 — an empty font family is Geist
- Built by: M9
- Evidence: design.2 uses the font of the operating system, with 12 units in the status bar
- Why: the text is to read as it does in an application the person knows

## C12 — A monospaced font for code

- Source: request of the user, 2026-12-16: a monospaced font for code, JetBrains Mono if it can be used, else a free one like it
- Kind: revision
- Status: built
- Affects: design.2, design.b1, design.b4, settings.7, settings.b7
- Changes: design.2 and design.b4 — JetBrains Mono for code and paths; design.b1 — its size; settings.7 and settings.b7 — its family and size are set in the interface file
- Built by: M10
- Evidence: design.2 declares one font, for all text
- Why: code is read character by character

## C13 — Lines set the strips off, and the strips are always seen

- Source: request of the user, 2026-12-16: horizontal separators between the upper and the lower bar, taking the settings window as the example, and for the future the bars are seen in every state, under any modal window as well
- Kind: revision
- Status: built
- Affects: shell.6, shell.9, shell.14, design.5, shell.b4, shell.b12
- Changes: shell.6, shell.9 and design.5 — a thin line between each strip and the content area; shell.14 — new, nothing covers the strips; shell.b4 — the lines belong to the content area; shell.b12 — new, what is laid over the window is fitted between the strips
- Built by: M10
- Evidence: design.5 says that no line separates the three areas
- Why: the strips are to read as the frame of the application, whatever is open

## C14 — Long lists show a bar, and their head stays

- Source: request of the user, 2026-12-16: a scroll bar for the side panel, with the way back and the search fixed above, and the same in what is built later
- Kind: revision
- Status: built
- Affects: design.7, design.b5, settings.6, settings.b1
- Changes: design.7 and design.b5 — new, scrolling lists and their bar; settings.6 and settings.b1 — the way back and the search stand above the scrolling sections
- Built by: M10
- Evidence: settings.6 lists the way back and the search with the sections, and nothing shows that the panel scrolls
- Why: what leads out must stay at hand, and a list must say that there is more of it

## C15 — Lines only around a view over the main one

- Source: request of the user, 2026-12-16: the separators are not there by default, they appear when windows like the settings are open
- Kind: revision
- Status: built
- Affects: shell.6, shell.9, design.5, shell.b4
- Changes: design.5, shell.6 and shell.9 — the main view is one surface with the strips, and a view over it is set off by lines; shell.b4 — the lines come with such a view
- Built by: M11
- Evidence: design.5 sets the strips off in every state
- Why: the line is there to tell a view from the frame around it

## C16 — The scroll bar is the one of GPUI Kit

- Source: request of the user, 2026-12-16: take GPUI Kit in and replace the scroll bar with its one
- Kind: revision
- Status: built
- Affects: design.b5, design.b6
- Changes: design.b6 — new, the one module that names the library; design.b5 — its bar in place of the own one
- Built by: M11
- Evidence: design.b5 paints the bar itself, while the project is built on GPUI Kit
- Why: controls of the library are not written a second time

## C17 — The list of languages is the drop-down of GPUI Kit

- Source: request of the user, 2026-12-16: move the list of languages to GPUI Kit
- Kind: revision
- Status: built
- Affects: design.b6, settings.b5
- Changes: design.b6 — the module dresses the drop-down, keeps the theme of the library in step with ours and carries its pictures; settings.b5 — the field of the library in place of the own one
- Built by: M12
- Evidence: the list of languages was drawn and moved by a module of the product, while the project is built on GPUI Kit
- Why: controls of the library are not written a second time

## C18 — Symbols stand in the middle, and back arrows have one shape

- Source: request of the user, 2026-12-16: centre the top strip, and give the arrows of the strip and of the settings one style, with a shaft, while menus keep chevrons
- Kind: addition
- Status: built
- Affects: design.8, design.b7
- Changes: design.8 — new, where a symbol stands and which arrow means what; design.b7 — new, the one place that draws a symbol
- Built by: M12
- Evidence: in a picture of the real window the symbols of the title strip stood one and a half units above the middle, and the way back of the settings was a chevron beside an arrow with a shaft in the strip
- Why: the frame of the window has to look even

## C19 — The main menu is the menu of GPUI Kit

- Source: request of the user, 2026-12-17: go on moving to GPUI Kit
- Kind: revision
- Status: built
- Affects: design.b6, shell.b7
- Changes: design.b6 — the module builds the menu of the library and gives it the sizes of the theme; shell.b7 — the lists, their keys and their focus are the library's
- Built by: M13
- Evidence: the menu, its lists and their keys were kept by hand in the product, while the project is built on GPUI Kit
- Why: controls of the library are not written a second time

## C20 — The shade of the version item reaches the edge of the window

- Source: request of the user, 2026-12-17: no gap between the shaded version item and the edge of the application, the padding of the item is enough
- Kind: revision
- Status: built
- Affects: shell.6, shell.b5, shell.b9
- Changes: shell.6 — the shade reaches the right edge and fills the height of the bar; shell.b5 — the bar has no padding of its own, and the unit brought in line with the built bar; shell.b9 — the item pads its text itself
- Built by: M13
- Evidence: under the pointer a strip of four units stayed unshaded between the item and the edge of the window
- Why: the person pointed at the gap

## C21 — The containers have no padding, and elements pad evenly

- Source: request of the user, 2026-12-17: no padding in the status bar, the title strip and the body between them; the inner padding of an element, as of the version in the status bar, the same on its sides
- Kind: revision
- Status: built
- Affects: design.3, design.9, design.b1, shell.b6, shell.b9
- Changes: design.9 — new, where padding belongs and how much; design.3 — the space beside the version follows it; design.b1 — the function of the even padding, and the wide space named for what it is; shell.b6 — the places at the left of the strip are square; shell.b9 — the padding of the item
- Built by: M14
- Evidence: the version stood 12 units from the sides of its shade and 9 from its top and bottom; the logo stood 9 units from the edge of the window and 7 from the top
- Why: a shade of uneven padding looks off centre

## C22 — Roundings inside roundings share a centre

- Source: request of the user, 2026-12-17, over a picture of the menu: the radius must shrink with the distance from the edge of the container; remember it and check every such place
- Kind: addition
- Status: built
- Affects: design.10, design.b1
- Changes: design.10 — new, the rounding of an element close inside a rounded one; design.b1 — the function that gives it
- Built by: M15
- Evidence: the shaded row of the menu was rounded like the list around it, and the picture of a window inside its tile more than the gap to the tile's edge allows
- Why: two curves of one radius a few units apart look wrong

## C23 — The rows of the menu are drawn by the product

- Source: request of the user, 2026-12-17: draw the rows ourselves, in a standard way, and change only the rounding of the shade of a menu entry
- Kind: revision
- Status: built
- Affects: design.b1, design.b6, shell.b7
- Changes: design.b6 — the menu is drawn by the module on the popup surface of the library; design.b1 — the shade of a row takes the rounding of a nested element; shell.b7 — the lists and their keys are those of the module
- Built by: M16
- Evidence: the shaded row of the menu was rounded like the list around it, and the library offers no setting that separates the two
- Why: a rounding inside a rounding shares its centre

## C24 — The rows of the drop-down are drawn by the product

- Source: request of the user, 2026-12-17: do the drop-down of the language the same way, and everywhere it is needed
- Kind: revision
- Status: built
- Affects: design.b6
- Changes: design.b6 — the drop-down is drawn by the module, with the rows of the menu, on the popup surface of the library
- Built by: M17
- Evidence: the shaded row of the drop-down was rounded like the list around it, and its text stood one unit from the edge of the shade
- Why: a rounding inside a rounding shares its centre, and a shade holds its text evenly

## C25 — Roundings have levels

- Source: request of the user, 2026-12-17: a block and the tile inside it have the same rounding; work out a system, after how other desktop applications do it
- Kind: revision
- Status: built
- Affects: design.3, design.10, design.b1
- Changes: design.10 — three levels by role, and what stands inside is always rounded less; design.3 — the other roundings follow from that of a card; design.b1 — the levels and the function that gives the rounding inside
- Built by: M18
- Evidence: a tile of the colour scheme stands 23 units inside its card, farther than the rounding of the card, so design.10 left it a rounding of its own, the same 10 units; the version panel and the button in it both had 6
- Why: three applications looked at all give a card more than a control and a control more than a row in a menu, at about the same ratio

## C26 — Shades have one direction

- Source: request of the user, 2026-12-17: look at how the panels are coloured, where lighter and where darker, and work out a system
- Kind: revision
- Status: built
- Affects: design.1, design.4, design.5, design.6, design.11, design.b1, design.b2
- Changes: design.11 — new, every step goes from the ground towards the text, and the shades of controls are the text colour thinned; design.1 — the shades and the line leave the table of a theme, surface is called popup, text faint is a little stronger; design.4 — the shades are computed too; design.5 — the name; design.6 — the order of the areas; design.b1 and design.b2 — the same in code and its tests
- Built by: M18
- Evidence: the language field was darker than its card while the search field was lighter than its ground, the shade under the pointer was stronger than that of what is chosen, and in the dark variant of Catppuccin a card was darker than the ground
- Why: the person reads depth from the shade only while it always goes one way

## C27 — Commands are declared once

- Source: request of the user, 2026-12-17: design a list of commands that the menu, the keys, a later palette, the command line and plugins all read; look at how three comparable applications build theirs, and do better
- Kind: addition
- Status: built
- Affects: P18, shell.10, shell.13, commands.1, commands.2, commands.3, commands.4, commands.5, commands.6, commands.b1, commands.b2, commands.b3, commands.b4, shell.b7, shell.b11, shell.b13, language.b1
- Changes: P18 — new; commands.1 to commands.6 — new, the declaration, its name, what it changes and reaches, joining the list and running; shell.10 — an entry that does something is a command and shows its title and keys; shell.13 — the combinations are those of the commands; commands.b1 to commands.b4 — new, the package; shell.b13 — new, the commands of Cronus and how they run; shell.b7 — the entries name commands; shell.b11 — the keys come from the list; language.b1 — the titles of commands stand in their declarations
- Built by: M19
- Evidence: `Settings` is described in four places, an action, a combination, an entry of the menu and a handler, and nothing but care keeps them in step
- Why: almost everything that comes later is asked for by a command, and a second list of them is what the applications looked at keep in step by tests or by hand

## C28 — A palette of commands

- Source: request of the user, 2026-12-17: the command palette on `Ctrl+Shift+P`, the second step of the order approved with C27
- Kind: addition
- Status: built
- Affects: P19, commands.2, commands.3, commands.4, commands.5, commands.7, palette.1, palette.2, palette.3, palette.4, palette.5, palette.6, design.2, design.3, design.4, design.6, design.10, design.b6, shell.10, shell.13, commands.b2, commands.b5, palette.b1, palette.b2, shell.b13
- Changes: P19 — new; commands.2 — words a command is also found by; commands.3 and commands.4 — `palette.open`; commands.5 — an empty word is refused; commands.7 and commands.b5 — new, finding commands by a text; palette.1 to palette.6, palette.b1 and palette.b2 — new, the panel; design.2, design.3 and design.10 — its text, sizes and corners; shell.10 and shell.13 — its entry and its combination; commands.b2 and shell.b13 — the same in code; design.4 and design.6 — grey text on a chosen row of a popup is readable in every theme; design.b6 — the field over a list
- Built by: M20
- Evidence: a command can be reached only by its place in the menu or by a combination the person remembers
- Why: with plugins there will be more commands than a menu can hold or a person can remember

## C29 — The tabs of the workspaces

- Source: request of the user, 2026-12-17: the second layer, the level of projects, fills the content area; tabs along the top, the first one pinned and the home one, then the projects; a tab has a picture, a name and a way to close it; after the last one a button that adds a project; a way to deal with more tabs than fit; at first only what is seen, and the rest written down
- Kind: addition
- Status: built
- Affects: P3, P20, workspaces.1, workspaces.2, workspaces.3, workspaces.4, workspaces.5, workspaces.6, workspaces.7, workspaces.b1, workspaces.b2, workspaces.b3, workspaces.b4, shell.5, shell.8, shell.10, shell.11, shell.13, design.2, design.3, design.4, design.7, design.9, design.10, commands.3, commands.4, shell.b4, shell.b8, shell.b13, design.b6
- Changes: P3 — tabs are no longer left out, what a project holds is; P20 — new; workspaces.1 to workspaces.7 and workspaces.b1 to workspaces.b4 — new, the strip, the home workspace, the tab, adding, closing, more tabs than fit, keys; shell.5 — the strip at the top of the content area; shell.8 — the strip among the stops of Tab; shell.10 and shell.13 — the entry and the combination that add a project; shell.11 — why back and forward are dimmed, now that there are tabs; design.2, design.3, design.4, design.9 and design.10 — the text, sizes, contrast, padding and corners of the tabs; design.7 — the strip of tabs has no bar; commands.3 and commands.4 — `project.add`; shell.b4, shell.b8, shell.b13 and design.b6 — the same in code
- Built by: M21
- Evidence: P3 left project tabs out of this version, and shell.5 keeps the content area empty
- Why: the person runs several projects at once, and the tabs are where each of them gets its place

## C30 — The place of the strip of tabs

- Source: request of the user, 2026-12-17: the place of the strip of tabs can be changed, to the bottom or a side; a key in the configuration of the application and in the global settings
- Kind: addition
- Status: built
- Affects: P21, workspaces.8, workspaces.b5, settings.6, settings.7
- Changes: P21 — new; workspaces.8 and workspaces.b5 — new, the four places and which of the file and the settings is in force; settings.6 — the choice in the appearance section; settings.7 — the key `tabs`
- Built by: M22
- Evidence: workspaces.1 states one place, the top
- Why: with many projects, or on a wide screen, a column shows more names than a row

## C31 — Projects are kept between starts

- Source: follows from the request of C29: the tabs are the projects the person works on
- Kind: addition
- Status: built
- Affects: P22, workspaces.9, workspaces.b6, commands.4
- Changes: P22 — new; workspaces.9 and workspaces.b6 — new, what is kept and what a missing folder does; commands.4 — `project.add` changes something that stays
- Built by: M23
- Evidence: the strip of C29 forgets its projects when the program ends
- Why: a project is worked on for weeks, not for one start

## C32 — A picture of one's own on a tab

- Source: request of the user, 2026-12-17: the picture of a project is the default one, or the person gives it a picture or an icon
- Kind: addition
- Status: built
- Affects: P23, workspaces.9, workspaces.10, workspaces.b6, workspaces.b7
- Changes: P23 — new; workspaces.10 and workspaces.b7 — new, choosing a picture, keeping a copy of it and taking it back; workspaces.9 and workspaces.b6 — what is kept holds the pictures of the projects
- Built by: M24
- Evidence: tests give a picture by the menu of a tab with the dialog answered, find it on that tab and in the head of the panel of that project and no other, read the small copy and its proportions, replace it, take it back and find the copy gone, refuse a text file named as a picture and a picture over the limits with a message and nothing changed, find it after a restart and after a closed project is opened again, and find the sign of a running project in its place; unit tests over temporary folders read each format, refuse what is not a picture and keep the pairs of folders and names in the file, leaving out a name that leads out of the folder of the copies; each test fails when its part is taken out; pictures of the real window show a picture on the tab and in the head of the panel and the menu with both entries, and the picture taken back; the dialog of the system opens from the entry, and the answering of it was not driven by a script
- Assumption: the picture is shown on the tab and in the head of the panel, and the list of all the tabs shows names only — if wrong: it joins the list
- Why: a picture is found faster than a name

## C33 — The tabs are those of the component library, with a menu

- Source: request of the user, 2026-12-17, after using the strip: take the ready parts of GPUI Kit and do not copy the tabs of a reference or draw anew what is ready; in place of the cross a tab has three dots, one above another, with a menu of actions, the settings and closing among them
- Kind: revision
- Status: built
- Affects: workspaces.1, workspaces.2, workspaces.3, workspaces.5, workspaces.6, workspaces.7, workspaces.b1, workspaces.b2, workspaces.b3, design.2, design.3, design.4, design.7, design.9, design.10, design.b6
- Changes: workspaces.1 — the bar of the library, with a line under it; workspaces.2 — the home tab has no menu; workspaces.3 — a folder in place of the letter, the three dots and the menu; workspaces.5 — closing from the menu, closing the others; workspaces.6 — tabs scroll and do not get narrower, the list is always at hand; workspaces.7 — the keys of the library; workspaces.b1, workspaces.b2 and workspaces.b3 — the same in code; design.2, design.3, design.4, design.7, design.9, design.10 and design.b6 — the sizes, text, padding and corners that were declared for our own tabs are withdrawn
- Built by: M25
- Evidence: the strip of C29 was drawn by the product and closed a tab by a cross
- Why: at the start the time goes into what the product does, and the ready parts are good enough

## C34 — The dots on hover, and the strip at every edge

- Source: request of the user, 2026-12-17, after using the tabs of the library: less distance between the picture and the name of a tab; the three dots appear when the pointer is over the tab; the switching of the place of the strip at once, below and at the sides, where the same tabs stand one under another
- Kind: revision
- Status: built
- Affects: workspaces.1, workspaces.3, workspaces.7, workspaces.8, workspaces.b2, workspaces.b3, workspaces.b5, design.3, design.7, design.b6
- Changes: workspaces.3 — when the dots are seen and how far the name stands; workspaces.1 and workspaces.7 — the other places; workspaces.8 and workspaces.b5 — the column is 200 units wide and made of the library's tabs, the place is chosen from a list, the menus stay between the strips; workspaces.b2 and workspaces.b3 — the same in code; design.3, design.7 and design.b6 — the width of the column, its scroll bar and the menus
- Built by: M22
- Evidence: the strip of M25 showed the dots always, stood 16 units from picture to name and only at the top
- Why: the tabs are used many times a day; what is not needed stays out of sight, and the place is the person's

## C35 — One line at the bottom, and the text of the product

- Source: request of the user, 2026-12-17: with the strip at the bottom draw no line between the status bar and the tabs, as none lies between the title strip and the tabs at the top; make the text smaller, as in the side panel of the settings, so that there is a system
- Kind: revision
- Status: built
- Affects: workspaces.1, workspaces.7, workspaces.8, workspaces.b2, workspaces.b3, design.2, design.b6
- Changes: workspaces.8 — one line at the bottom, towards the workspace; workspaces.1 and design.2 — the names in ordinary text, the menus in the text of a menu; workspaces.7 — the button of the list is named at every place; workspaces.b2, workspaces.b3 and design.b6 — the row is put together from the tabs of the library in place of its bar
- Built by: M26
- Evidence: the bar of the library draws a line under itself at every place, and its tabs and menus have 14 units beside the 13 and 12 of the product
- Why: the strips of the window and the tabs are read as one whole

## C36 — The shape of a tab, the button of the list, and names that do not fit

- Source: request of the user, 2026-12-17: the button with the list of tabs appears only when the tabs do not fit; no vertical lines at the sides of the tabs, only the shade, and with rounding the two corners away from the line rounded and the two on the line square, where the tabs stand side by side; a tab has a least and a greatest width, a name that does not fit is cut in the usual way and runs under the pointer, and this holds everywhere in the application
- Kind: revision
- Status: built
- Affects: workspaces.1, workspaces.3, workspaces.6, workspaces.b2, workspaces.b3, design.3, design.10, design.12, design.b6
- Changes: workspaces.6 — the button of the list only while the tabs do not fit, a least width of a tab; workspaces.1, design.3 and design.10 — no lines at the sides, rounded corners away from the line, 120 to 200 units; design.12 — new, a name that does not fit; workspaces.3, workspaces.b2, workspaces.b3 and design.b6 — the same in code
- Built by: M27
- Evidence: the button of the list stood beside two tabs that fit; the tab of the component library has a line at each side and square corners; a long name was cut with no way to read it on the tab
- Why: what is on the strip is what is needed, and every name can be read where it stands

## C37 — A round button on a tab, and words on the button that adds at a side

- Source: request of the user, 2026-12-17: the three dots stand so that the shade under the pointer is as far from the top, the bottom and the side, rounded inside the rounding of the tab, or a circle, round also with the roundings off; with the tabs one under another the button that adds a project has its picture and words beside it
- Kind: revision
- Status: built
- Affects: workspaces.3, workspaces.8, workspaces.b3, design.10
- Changes: workspaces.3 and design.10 — a circle 6 units from the edges; workspaces.8 — the button that adds is a line of the column with its name; workspaces.b3 — the same in code
- Built by: M28
- Evidence: the button stood 6 units from the top and 8 from the end of the tab; at a side the plus stood alone in a column as wide as a name
- Why: what is under the pointer sits evenly in its place, and in a column there is room to say what the plus does

## C38 — Tips on buttons that have no words, and no `Close others`

- Source: request of the user, 2026-12-18: tips over the buttons that have only a symbol; `Close others` taken out of the menu of a tab
- Kind: addition
- Status: built
- Affects: design.13, design.b6, workspaces.3, workspaces.5, workspaces.b1, workspaces.b3
- Changes: design.13 — a tip with the name and the combination on every button without words; design.b6 — the tip and what lays it over a button; workspaces.3, workspaces.5, workspaces.b1 — the menu of a tab ends with `Close`; workspaces.b3 — the tips of the buttons of the strip
- Built by: M29
- Evidence: a button with a symbol alone said nothing of what it does or by which keys; the menu of a tab offered two ways to close and one of them was not wanted
- Why: a symbol is read by a person who knows it, and a tip tells the others; the menu of a tab says only what is wanted

## C39 — The search of the settings is a button that opens a palette

- Source: request of the user, 2026-12-18: the search of the settings like the searches of other desktop programs and like the sketch of the interface, with its keys shown when the pointer is on it; that is, a button, and a window on the principle of `Ctrl+Shift+P`
- Kind: revision
- Status: built
- Affects: settings.6, settings.9, settings.b9, palette.1, palette.2, palette.3, palette.b1, commands.3, commands.4, shell.13, shell.b13
- Changes: settings.9 — the search of the settings, a button, its combination and what it finds; settings.6 — the search is that button; palette.1, palette.2, palette.3, palette.b1 — the palette looks in the commands or in the settings; commands.3, commands.4, shell.13, shell.b13 — the command `settings.search` and its combination
- Built by: M30
- Evidence: the search was a field that took no text and said so
- Why: a list of settings that grows is found by a name, and the one window that finds by words is the palette

## C40 — Reading direction: the text is right, the mirror is not built

- Source: request of the user, 2026-12-18: research whether the direction of text and of the whole application for languages read from right to left can be built, and whether it is needed
- Kind: addition
- Status: built
- Affects: design.14, design.b6
- Changes: design.14 — the interface reads from left to right and what people bring is drawn in its own direction; design.b6 — the library is told to read from left to right
- Built by: M31
- Evidence: names in Arabic and Hebrew on tabs are shaped and ordered rightly by the text system of Windows; the library would have mirrored itself on a system in such a language while our own layouts stay as they are
- Why: the research says the text already works and the mirror is a project of its own for which nothing waits yet; what had to be stopped is half a mirror

## C41 — Keys on caps under the pointer

- Source: request of the user, 2026-12-18: the button of the search of the settings shows the keys as in the desktop sketch, drawn as keys of a keyboard, and not until the pointer is over it
- Kind: addition
- Status: built
- Affects: design.13, design.15, design.b6, settings.9, settings.b9
- Changes: design.15 — keys are drawn as caps; design.13 — the search of the settings is no longer an exception to the tips; settings.9 — the keys show on caps under the pointer in place of a tip; design.b6 — `Keycaps`; settings.b9 — the button holds them
- Built by: M32
- Evidence: a test draws the caps of `Ctrl` and `F` side by side inside the end of the button only while the pointer is over it, and not when the keyboard is on it; pictures of the real window show the button at rest and under the pointer in both variants
- Why: the keys of the combination are what a person looks for on hovering a search, and keys read as keys when each stands on its own cap
- Layer: neutral

## C42 — An icon of its own

- Source: request of the user, 2026-12-18: if it can be done at this stage, give the running application an icon in the operating system
- Kind: addition
- Status: built
- Affects: P24, shell.15, shell.b14
- Changes: P24 — new; shell.15 — the application has the mark as its icon; shell.b14 — the file, the resource and the build step
- Built by: M33
- Evidence: tests read the file and the resource; the window class of a started debug build answers with the icon at 32 and 16 pixels
- Why: a window of a program with no icon is the one Windows gives a blank page, and the mark already exists in the title strip
- Layer: neutral

## C43 — Room at the left edge of the strip of tabs

- Source: request of the user, 2026-12-18: the strip of project tabs gets 4 pixels of padding at its left
- Kind: revision
- Status: built
- Affects: workspaces.1, workspaces.b3
- Changes: workspaces.1 — the strip keeps 4 units of room at its left edge at every place; workspaces.b3 — the row and the column take it
- Built by: M34
- Evidence: a test finds the home tab 4 units in from the left edge of the strip at the four places, the line of a column on the right before them; pictures of the real window show the strip at the four places
- Why: the first tab stood hard against the edge of the window
- Layer: neutral

## C44 — A log that tells about Cronus

- Source: request of the user, 2026-12-18: fix the warnings that `cargo dev` prints at start and when the developer tools open
- Kind: addition
- Status: built
- Affects: shell.16, shell.b2
- Changes: shell.16 — new, what the log leaves out; shell.b2 — the log is a registry with a filter that knows the reports
- Built by: M35
- Evidence: tests find the reports missing from the log and another failure to load a font kept; a started development build logs three lines of information and no warning or error
- Why: the three reports come from libraries and say nothing the program can act on, and they hid the lines that could be about Cronus
- Layer: neutral

## C45 — A side panel in the workspace of a project

- Source: request of the user, 2026-12-18: the body of the second layer, a side panel with the functions of a project and a place for content, starting with the block of the picture and the name of the project
- Kind: addition
- Status: built
- Affects: P3, P25, workspaces.11, workspaces.b8, settings.b8
- Changes: P3 — the workspace holds the panel; P25 — new; workspaces.11 — new; workspaces.b8 — new; settings.b8 — the panel with its edge is shared
- Built by: M36
- Evidence: tests measure the panel at the four places of the strip and two sizes of the window; pictures of the real window show it in both variants
- Why: every later feature of a project is reached from this panel
- Layer: neutral

## C46 — The sizes of the layout in a table of the project

- Source: request of the user, 2026-12-18: the file for adjusting the interface should lie in the project beside the layout, be changed by the user and by the agent, and be taken up by the code at build time, like a style sheet in the RON format; the interface file for the person stays but is not shown
- Kind: revision
- Status: built
- Affects: design.16, design.b1, design.b8, settings.7, settings.b7
- Changes: design.16 — new, the style table; design.b8 — new, how it becomes constants; design.b1 — the sizes are read from it; settings.7 — the file is not shown on the appearance page and starts with every key as a comment; settings.b7 — its defaults come from the table
- Built by: M37
- Evidence: tests find the defaults of the file inside their ranges and the card of the file gone; a build after a changed number carries it, and one after a word in place of a number stops with the line; the window is drawn as it was
- Why: the sizes were scattered in code and in a file the person never needed to see; a table beside the code is one place that the person and the agent both change
- Layer: neutral

## C46 — The home workspace is a project, and a project has a search

- Source: request of the user, 2026-12-18: the home tab is a project of the system with the same functions as the others and with limits, and the plan goes on with the search of a project
- Kind: revision
- Status: built
- Affects: P25, workspaces.11, workspaces.12, workspaces.b8, palette.1, palette.b1, commands.3, settings.b9
- Changes: workspaces.11 — the home workspace has the panel, with a house and `System project`; workspaces.12 — new, the search button and its command; palette.1 — a third scope; palette.b1 — the scope; settings.b9 — the button is shared
- Built by: M37
- Evidence: tests find the panel at home, the button, the keys, the caps under the pointer and the palette of the project; pictures of the real window show them in both variants and at a side
- Why: a person must meet the same panel in every workspace, and the search is the first thing the panel offers
- Layer: neutral

## C47 — The features in the side panel, as a look only

- Source: request of the user, 2026-12-18: the four placeholders are drawn first, with no thought of function, so that the person can see how the panel looks and how it is used
- Kind: addition
- Status: built
- Affects: P25, workspaces.13, workspaces.b9
- Changes: workspaces.13 — new; workspaces.b9 — new
- Built by: M38
- Evidence: tests find the entries, open them by a press and the keyboard and scroll them; pictures of the real window show them in both variants
- Why: the person judges an interface by using it, and the panel is the way into every later feature
- Layer: neutral

## C48 — The foot of the side panel, as a look only

- Source: request of the user, 2026-12-18: at the bottom of the panel, pinned, the settings of the project, help and the controls of a player; only the look first, so that the person can see how it is used
- Kind: addition
- Status: built
- Affects: P25, workspaces.14, workspaces.b10
- Changes: workspaces.14 — new; workspaces.b10 — new
- Built by: M39
- Evidence: tests measure the foot at the four places of the tabs and two sizes of the window, press the buttons of the player in two workspaces and reach them by the keyboard; pictures of the real window show the foot at rest, under the pointer and with its tips in both variants
- Why: the foot is where the person will start, pause and stop the work of a project, and the settings and help of the project are one press from anywhere in it
- Layer: neutral

## C49 — The sign of what a project was asked to do, on its tab

- Source: request of the user, 2026-12-18: the tab of a project shows its state, working or paused, before its three dots
- Kind: addition
- Status: built
- Affects: P25, workspaces.15, workspaces.b11
- Changes: workspaces.15 — new; workspaces.b11 — new
- Built by: M40
- Evidence: a test presses run, pause and stop for a project and for the home workspace and finds the sign before the dots, centred on them and taking no room from the tab; pictures of the real window show run, pause and the tip
- Why: the person sees from any tab which projects are going without opening them
- Layer: neutral

## C50 — A line between the content area and the status bar in the main view

- Source: request of the user, 2026-12-18: a horizontal line sets the second level off from the status bar when the strip of the tabs is at the top, and the strip from it when the tabs are at the bottom
- Kind: revision
- Status: built
- Affects: design.5, shell.6
- Changes: design.5 — the main view has a line above the status bar; shell.6 — the same
- Built by: M41
- Evidence: a test finds the line lying on the status bar and across its width at the four places of the tabs, with the tabs and the workspace above it; the test of the lines around the settings now expects the bottom line in the main view too; pictures of the real window show it with the tabs at the top and at the bottom
- Why: with the tabs at the top the second level ran into the bar with nothing between; with them at the bottom the strip did
- Layer: neutral

## C51 — The player of two buttons

- Source: request of the user, 2026-12-18: run and stop are enough; the first becomes pause and back, stop ends the work and turns pause back into run
- Kind: revision
- Status: built
- Affects: workspaces.14, workspaces.b10
- Changes: workspaces.14 — two buttons with their states; workspaces.b10 — the same
- Built by: M42
- Evidence: unit tests give every change of state; tests press the buttons through them in two workspaces and reach them by the keyboard; pictures of the real window show the foot
- Why: one button for what goes on and one for what ends it is what a player has, and every state of the work has a way to the others
- Layer: neutral

## C52 — The sign in place of the picture, and the player in the menu of a tab

- Source: request of the user, 2026-12-18: the sign is an indicator only, so it takes the place of the picture of the project while it runs or is paused; the buttons of the player stand in the menu of the three dots before closing
- Kind: revision
- Status: built
- Affects: workspaces.3, workspaces.15, workspaces.b11
- Changes: workspaces.3 — the picture and the menu; workspaces.15 — in place of the picture; workspaces.b11 — the same and the row of the menu
- Built by: M43
- Evidence: tests find the sign in place of the picture with the name and the tab unmoved, and run the project of a tab that is not shown by the menu; pictures of the real window show the sign and the menu
- Why: the tab keeps its width and shows what goes on without a place of its own, and the person can run a project without opening it
- Layer: neutral

## C53 — The settings of a project

- Source: request of the user, 2026-12-18: the settings of the project, from the menu of its tab and from the foot, open a page like the settings of the application, set in the place for content with a panel of its own
- Kind: addition
- Status: built
- Affects: P25, workspaces.16, workspaces.b12
- Changes: workspaces.16 — new; workspaces.b12 — new
- Built by: M44
- Evidence: tests open the page from the foot, from the menu and at home, measure the two panels and the page, close it by the button and by Escape and drag the edge of the new panel; a picture of the real window shows the page
- Why: a project has a place for what is set in it, and its panel is where the plugins of the project will be switched off and updated
- Layer: neutral

## C54 — The panel inside the settings of a project has a width of its own

- Source: request of the user, 2026-12-18: with the settings of a project open, dragging the edge of the panel of the settings moved the panel of the project too, and the two shook
- Kind: revision
- Status: built
- Affects: workspaces.16, workspaces.b12
- Changes: workspaces.16 — a width of its own for each of the two panels; workspaces.b12 — the same
- Built by: M45
- Evidence: a test drags each edge stepwise and finds the other panel where it was; the edge of the inner panel follows the pointer without a jerk; a double click on it returns it to the shared width
- Why: the inner panel stands where the outer one ends, so one width for both made the edge chase itself
- Layer: neutral

## C55 — Help as a question mark in a circle

- Source: request of the user, 2026-12-18: the help button at the foot of the panel is to be more elegant, a question mark in a circle as in the sketch
- Kind: revision
- Status: built
- Affects: workspaces.14, workspaces.b10
- Changes: workspaces.14 — the symbol of help; workspaces.b10 — the same
- Built by: M46
- Evidence: a picture of the real window shows the circle with its question mark beside the gear, of the same line
- Why: a bare mark did not hold the place the gear holds beside it
- Layer: neutral

## C56 — The home tab keeps its house and has the dots and the menu

- Source: request of the user, 2026-12-18: the house is to be back on the tab of the system project, with the three dots and a menu as on the other tabs
- Kind: revision
- Status: built
- Affects: workspaces.2, workspaces.15, workspaces.b11
- Changes: workspaces.2 — the dots and a menu of what the system allows; workspaces.15 — the house stays and the sign stands before the dots; workspaces.b11 — the same
- Built by: M47
- Evidence: tests find the house, the sign and the dots on the home tab, open its menu and run the project from it; pictures of the real window show the tab and the menu
- Why: the home workspace is a project of the system with what the others have, less what the system forbids
- Layer: neutral
- Assumption: the house stays while the sign shows, as the house is no folder to be replaced — if wrong: the sign takes its place as on the other tabs

## C57 — The player in the menu as entries with symbols

- Source: request of the user, 2026-12-18: the player in the menu of a tab is to be standard entries with words, a symbol before them, not a bar of buttons
- Kind: revision
- Status: built
- Affects: workspaces.3, workspaces.b11
- Changes: workspaces.3 — two entries with symbols; workspaces.b11 — an entry may carry a symbol and the row is gone
- Built by: M48
- Evidence: a test runs, pauses, resumes and stops the project by the entries and by the keys, and finds the dimmed `Stop` passed over; a picture of the real window shows the menu
- Why: a menu is a list of entries, and a bar of buttons in it was a thing of its own
- Layer: neutral

## C58 — The side of the panels of a project is chosen in the settings

- Source: request of the user, 2026-12-18: the person can choose the place of the panel with the features of a project in the global settings, at the sides only, left or right
- Kind: addition
- Status: built
- Affects: settings.6, settings.7, settings.10, settings.b10, workspaces.11, workspaces.b8
- Changes: settings.6 — the card in the appearance section; settings.7 — the key of the file is overridden by the choice; settings.10 — new; settings.b10 — new; workspaces.11 and workspaces.b8 — the panel stands at the chosen side
- Built by: M49
- Evidence: tests keep and forget the choice, move the panel and the panel of its settings to each side and leave the panel of the settings of the application, and find the card by search; pictures of the real window show the card and the panel at the right
- Why: where the features stand is a matter of habit, and the strip of tabs already has its place chosen
- Layer: neutral
- Assumption: the choice moves the panels of a project and not the sections of the settings of the application, which keep the side the file names — if wrong: it moves every side panel

## C59 — The sign takes the place of the house on the home tab

- Source: request of the user, 2026-12-18: the sign of run and pause takes the place of the house on the home tab too, as on the other tabs; the earlier reading was a misunderstanding
- Kind: revision
- Status: built
- Affects: workspaces.15, workspaces.b11
- Changes: workspaces.15 — the sign in place of the house; workspaces.b11 — the same; the assumption of C56 about the house is withdrawn
- Built by: M50
- Evidence: a test finds the sign of the home tab in place of its house with the name, the dots and the tab where they were, and the house back after stop; a picture of the real window shows it
- Why: one rule for every tab
- Layer: neutral

## C60 — The line under the name in the head of the panel is small and of the ordinary type

- Source: request of the user, 2026-12-18: the path of the project in the card of the side panel is to be 10 units, in the ordinary font and not the monospaced one
- Kind: revision
- Status: built
- Affects: workspaces.11
- Changes: workspaces.11 — the size and the type of the second line, for a folder and for the system project alike
- Built by: M51
- Evidence: a test finds one line height for the path and for the system project, smaller than the name's; a picture of the real window shows the head
- Why: the path is a note under the name, not a thing to read letter by letter
- Layer: neutral

## C61 — The panel of the settings of a project stays at the left

- Source: request of the user, 2026-12-18: when the side of the panel of the project is changed, the panel inside the settings of the project is not to move, but to stand at the left always
- Kind: revision
- Status: built
- Affects: settings.10, settings.b10, workspaces.16, workspaces.b12
- Changes: settings.10 — the choice moves the panel of the project alone; settings.b10 — the same; workspaces.16 and workspaces.b12 — the panel of the settings stands at the left with the page between the two panels
- Built by: M52
- Evidence: a test puts the panel of the project at each side and finds the panel of the settings at the left edge with the page between, and beside the panel of the project at the left; pictures of the real window show both
- Why: the settings of a project are laid out as the settings of the application, which stand at the left
- Layer: neutral
- Assumption: the left is the side the interface file names for the panels of the settings, so a person who writes another side there moves them both — if wrong: it is the left for ever

## C62 — A search in the settings of a project

- Source: request of the user, 2026-12-18: the settings of a project have a search of their own, and the search of the panel of the project may take them in later
- Kind: addition
- Status: built
- Affects: workspaces.16, workspaces.b12, palette.1, palette.3, palette.b1
- Changes: workspaces.16 — the button under the way back; workspaces.b12 — the index, the action and the handler; palette.1, palette.3 and palette.b1 — a fourth scope
- Built by: M53
- Evidence: tests find the button, open the palette by it and by the command from the palette of commands, find the one section, close the palette by Escape and by choosing; pictures of the real window show the button and the palette at both sides
- Why: the page is the twin of the settings of the application, which have a search; the person inside it looks for a setting and not for what the project holds
- Layer: neutral
- Assumption: no combination of keys yet, for `Ctrl+F` answers for the settings of the application wherever the window is — if wrong: the nearest settings page takes it when the keys can depend on what the window shows

## C63 — A gear on the title strip opens the settings

- Source: request of the user, 2026-12-19: a gear button at the right end of the title strip, before minimise, maximise and close, for quick access to the settings of the application; the gear is the one the application already draws
- Kind: revision
- Status: built
- Affects: shell.9, shell.b6
- Changes: shell.9 — the gear stands at the right end before the three buttons and opens the settings; shell.b6 — the same, with its place among the stops of the Tab key
- Built by: M54
- Evidence: a test finds the gear between the empty part of the strip and minimise, as high as the strip and as wide as the strip is high, and opens the settings by pressing it with the pointer and with the keyboard; a picture of the real window shows the strip with the gear and the settings it opened
- Why: the settings of the application are one press away from every state of the window, with no menu between
- Layer: neutral

## C64 — The libraries of the desktop program stand in its own manifest

- Source: request of the user, 2026-12-19: the dependencies needed to make the desktop version move from the manifest at the root into the manifest of the desktop crate, which is more logical
- Kind: revision
- Status: built
- Affects: shell.b1
- Changes: shell.b1 — the root holds the workspace, the one version, the lints and the path of the crate of commands; every other library is named, with its version, in the manifest of the desktop crate
- Built by: M55
- Evidence: `cargo build` from a clean checkout and `cargo tree -d` show what they showed before, and the locked versions did not change
- Why: the desktop program is the only one that uses them; a crate that serves programs without a window takes what it needs itself, and the root stays short
- Layer: neutral
- Assumption: a library that a second crate comes to need returns to the table of the workspace then, so that its version stays in one place — if wrong: each crate names its own

## C65 — A tab of a project is moved by dragging it

- Source: request of the user, 2026-12-19: drag the tabs to change their order on the strip of the tabs of the projects, the home tab staying where it is
- Kind: addition
- Status: built
- Affects: P26, workspaces.17, workspaces.b17
- Changes: P26 — new; workspaces.17 — new; workspaces.b17 — new
- Built by: M56
- Evidence: tests carry a tab over the halves of another stepwise at each place of the strip and read the order, the line and the shown workspace; the home tab is not taken and nothing is put before it; a press that does not move still shows the workspace; a picture of the real window shows a tab being carried
- Why: the order in which projects were opened is seldom the order in which the person wants them; the person puts the ones they work on side by side
- Layer: neutral
- Assumption: the row does not scroll by itself while a tab is carried, and the keyboard has no way to move a tab yet — if wrong: both are added

## C66 — A button stays shaded while what it opened is open, and the gears close what they opened

- Source: request of the user, 2026-12-19: the gear that opens the settings, of the application and of a project, stays in the active state while they are open (grey as under the pointer) and when it is pressed again the settings close; the same for the version in the status bar and for the three dots of the main menu, which stay grey while their menu is open
- Kind: revision
- Status: built
- Affects: design.11, shell.9, shell.10, shell.12, workspaces.14, workspaces.16, shell.b6, shell.b7, shell.b9, workspaces.b10
- Changes: design.11 — a button that opens something keeps the shade of the pointer while it is open; shell.9 — the gear is shaded while the settings are open and a second press closes them, where it changed nothing; shell.10 — the button is shaded while the list is open; shell.12 — the version is shaded while the panel is open; workspaces.14 — the gear of the project is shaded while the settings of the project are open; workspaces.16 — a second press on the gear of the foot closes them; shell.b6, shell.b7, shell.b9, workspaces.b10 — the same in the binding
- Built by: M57
- Evidence: tests move the pointer away after each opening and find the shade on the button while what it opened is open and not before or after it; the gears open on a press, close on the next and open again; each test fails when the shade is taken off its button; pictures of the real window show each of the four buttons at rest, open and closed again
- Why: a button that stays marked while its menu, panel or page is open tells where the person is and what a next press does
- Layer: neutral
- Assumption: the shade is the one of the pointer (8 %), as the person asked, while the dots of a tab and the list of the tabs, buttons of the library, keep the shade of the chosen (12 %) that the library gives them — if wrong: the chosen shade for all

## C67 — The picture of a project is given in the settings of the project, not in the menu of its tab

- Source: request of the user, 2026-12-20: the pictures of projects work, but the menu of a project is not the place for them; the picture, like the name of the project on its tab, belongs in the settings of the project; and, where there is no other way, a picture may be drawn from the folder or the git repository of the project
- Kind: revision
- Status: built
- Affects: workspaces.10, workspaces.16, workspaces.b7, workspaces.b12
- Changes: workspaces.10 — the picture is chosen and taken back on the page `General` of the settings of the project, and the menu of a tab has no entry for it; workspaces.16 — that page holds the card of the picture for a project; workspaces.b7 and workspaces.b12 — the same in the binding
- Built by: M58
- Evidence: tests find no entry for a picture in the menu of a tab; press `Choose picture...` on the page with the dialog answered and find the picture on the tab, in the head of the panel and on the card, press `Remove picture`, which stands only while there is a picture, and find the folder, the letters and the copy gone; the home workspace offers no picture; each test fails when the button does nothing or `Remove picture` stands without a picture; pictures of the real window show the menu without the entries, the page with the card and the page after the picture is taken back; the dialog of the system opens from the button, and the answering of it was not driven by a script
- Why: the menu of a tab is for what is done with a tab; what the project looks like is a setting of the project
- Layer: neutral
- Assumption: the rest of the request, the name of the project on its tab alone and a picture taken from the folder or from the git repository, is done in later steps, each shown first — if wrong: the order changes

## C68 — A project is given a name of one's own on its tab

- Source: request of the user, 2026-12-20: the name of a project is changed in the settings of the project and only within its tab, the name of the project and of its folder staying as they are; and the answer to which step comes next: begin with what seems reasonable and logical
- Kind: addition
- Status: built
- Affects: P27, workspaces.3, workspaces.9, workspaces.16, workspaces.18, workspaces.b1, workspaces.b6, workspaces.b12, workspaces.b18, design.b6
- Changes: P27 — new; workspaces.18 — new; workspaces.3 — the name on the tab is the given one, or else that of the folder; workspaces.9 — the given names are kept; workspaces.16 — the page `General` holds the card of the name before that of the picture, and scrolls when it is taller than its place; workspaces.b18 — new; workspaces.b1, workspaces.b6 and workspaces.b12 — the given names in the list, in the file and on the page; design.b6 — a field of one line for the pages
- Built by: M59
- Evidence: tests type a name and find the tab as it was until Enter, or until the field is left, and the name on the tab, in the head of the panel and in the file after it; take the name back by the button, by a blank field and by the name of the folder; give up what was typed by Escape; close the page and go to another project while a name is being typed, and find it at its own project; leave the window with a name half written and find it not taken; start anew, and close and open the project, and find the name; seven of these tests fail when the parts they are for are taken out; in the real window, dark and light, a name was typed, taken by Enter and taken back by the button, and the folder kept its own name
- Why: folders are often named for the machine, and the person knows their projects by other words; a name on the tab costs nothing, while renaming a folder breaks what points at it
- Layer: neutral

## C69 — A project is shown with the picture that lies in its folder

- Source: request of the user, 2026-12-20: a picture is added by hand where there is no other way to draw one from the project, perhaps from its git repository; and 2026-12-22: go on with the automatic picture from the folder of the project
- Kind: addition
- Status: built
- Affects: P28, workspaces.3, workspaces.10, workspaces.19, workspaces.b7, workspaces.b12, workspaces.b19
- Changes: P28 — new; workspaces.19 — new; workspaces.3 — the picture of a tab is the given one, the found one or the symbol of a folder; workspaces.10 — taking the picture back returns the found one where there is one, and ICO and SVG files are read too; workspaces.b19 — new; workspaces.b7 — one function reads a picture for both, with SVG drawn by `resvg`; workspaces.b12 — the card says where the found picture lies
- Built by: M60
- Evidence: unit tests over temporary folders for the order of places and names, what is not looked into, links, limits, files that say nothing and marks in black and white; tests of the window for the tab, the head and the card, a given picture over a found one, a picture that comes and goes while the program runs and a black mark in both variants; ten parts were broken at once and ten tests failed; the search was run over 47 real projects, found the own picture of those that have one and took from under a millisecond to two seconds, away from the window; pictures of the real window in both variants
- Why: most projects have an icon already, and a person should not have to look for a file the program can find
- Layer: neutral
- Assumption: a picture of the account or the repository on a server is not asked for, since that sends a request about the project over the network — if wrong: it is asked for after the person allows it

## C70 — The log does not name a font that is not used

- Source: remark of the user, 2026-12-22: it is odd that the font is another one when the program is started from the command line, where the log says `Use Segoe UI as UI font`
- Kind: revision
- Status: built
- Affects: shell.16, shell.b2
- Changes: shell.16 — the report of the library on the font of the system is left out too; shell.b2 — four reports in place of three
- Built by: M60
- Evidence: windows of the development and the release build, started with the same settings, show the same pixels, in Geist; a test finds the line missing from the log, and the log of the real program no longer holds it
- Why: the program carries its own font, and the line reads as if it did not
- Layer: neutral

## C71 — Back and forward go through the visited tabs

- Source: request of the user, 2026-12-22: leave the pictures only local, go on by the plan; the plan holds back and forward as a must
- Kind: revision
- Status: built
- Affects: shell.11, shell.13, shell.b8, commands.4, commands.5, commands.b3, workspaces.b1
- Changes: shell.11 — both buttons work, by the pointer, by keys and by the side buttons of a mouse; shell.13 — `Alt+Left` and `Alt+Right`; shell.b8 — the buttons have their handlers; commands.4 — two commands more; commands.5 and commands.b3 — the arrow keys make a combination with Alt; workspaces.b1 — keeps the way through the visited tabs
- Built by: M61
- Evidence: unit tests of the way over closed and moved projects, several folders at once, a start and the limit; tests of the window for the buttons, the keys, the mouse, the settings and an open menu; seven parts were broken at once and ten tests failed; the real window was driven through three projects by the buttons and the mouse in both variants
- Why: the picture of a git server leaves the backlog, for the user decided that pictures stay local, as they are; and with several projects open the person goes between two of them most of the time, and the buttons were there without doing anything
- Layer: neutral

## C72 — A folder dropped on the strip becomes a project

- Source: request of the user, 2026-12-22: go on by the plan, add a project by dragging its folder onto the strip of tabs
- Kind: addition
- Status: built
- Affects: P29, workspaces.20, workspaces.b1, workspaces.b20
- Changes: P29 — new; workspaces.20 — new; workspaces.b1 — folders are opened at a place among the others; workspaces.b20 — new
- Built by: M62
- Evidence: unit tests of the place, of the shown workspace and of a folder that is open already; tests of the window with the drag of the system for the line and the place at the four places of the strip, over the home tab and beside the tabs, for files, for a folder carried away and let go outside; seven parts were broken and the tests found each; the real window shows the strip as before at the top and at the left, while a drag of the system over it was not tried, for the computer was in use and such a drag takes the pointer
- Why: the folder is often in sight already in another program, and carrying it over is shorter than finding it again in a dialog
- Layer: neutral

## C73 — The entries of the side panel are moved by dragging

- Source: request of the user, 2026-12-19: a drag and drop on the side panel, with the plugins that come with Cronus fastened each to its place; and 2026-12-22: unfasten Kanban and Schedule so that the dragging can be tried
- Kind: addition
- Status: built
- Affects: P30, workspaces.13, workspaces.21, workspaces.b9, workspaces.b17, workspaces.b21, settings.b4
- Changes: P30 — new; workspaces.21 — new; workspaces.13 — the order is the one the person made; workspaces.b9 — the order and the pinned features; workspaces.b17 — the copy of what is carried is shared with the panel and has the font of the window; workspaces.b21 — new; settings.b4 — the order is among the kept choices
- Built by: M63
- Evidence: unit tests of the order, of what is pinned and of an order that is read back with mistakes in it; tests of the window for the line, the order, the pinned entries, the copy at either side, a restart and the keyboard; five parts were broken and the tests found each; the real window was driven by messages of the pointer in both variants, with the panel at the left and at the right, and kept the order over a restart; its pictures showed the copy in the font of the system, which was put right
- Why: the person puts what is used most where it is wanted, and the entries of plugins to come will need the same
- Layer: neutral

## C74 — A project can be created

- Source: request of the user, 2026-12-22: beside opening a project, create one, from the menu of the title strip and from a menu of the button with a plus; and a folder in the global settings where projects are kept, in which a new one is offered to be created and from which one is opened
- Kind: addition
- Status: built
- Affects: P31, workspaces.1, workspaces.4, workspaces.22, workspaces.b3, workspaces.b4, workspaces.b22, settings.6, settings.11, settings.b4, settings.b11, shell.10, shell.13, commands.4, design.13, design.b6
- Changes: P31 — new; workspaces.22, workspaces.b22, settings.11, settings.b11 — new; workspaces.1 — the plus opens a menu; workspaces.4 — the choice of a folder starts where projects are kept; workspaces.b3 — the menu of the plus; workspaces.b4 — the dialog is asked for by a library that can be told where to start; settings.6 — `General` holds the folder; settings.b4 — the folder is among the kept choices; shell.10, shell.13, commands.4 — the new command, and `project.add` is called `Open Project...`; design.13 — the tip of the plus names no keys; design.b6 — a dialog
- Built by: M64
- Evidence: unit tests of the names Windows takes and refuses and of the making of the folder; tests of the window for the dialog by the keys, by the pointer and by the menu of the plus at each place of the strip, for a taken name, a folder that cannot be made, another folder, each way of leaving, the keyboard and three sizes; parts were broken and the tests found them; the real window was driven in both variants: a project was made, and the dialog of the system opened in the folder of the projects
- Why: a new project is the first thing a person does here, and leaving for the file manager to make a folder breaks it
- Layer: neutral

## C75 — The window opens as it was left

- Source: request of the user, 2026-12-22: at the start the window has the state it had before, filling the screen or not
- Kind: addition
- Status: built
- Affects: P32, shell.1, shell.17, shell.b4, shell.b15, settings.b4
- Changes: P32 — new; shell.17, shell.b15 — new; shell.1 — the size and the middle of the display are those of the first start; shell.b4 — the options take the kept place; settings.b4 — the reading and writing of the file is shared by all that is kept
- Built by: M65
- Evidence: unit tests of the file and of what fits a display; tests of the window for a change that settles, for closing, for leaving the program and for a window that is minimised or in full screen; parts were broken and the tests found them; the real window was placed, maximised, minimised, put in full screen, closed at once after a change, ended from outside and left mostly outside the display, and opened again to the pixel where it was meant to
- Why: a person arranges the windows of their desk once, and a program that forgets it has to be arranged at every start
- Layer: neutral

## C76 — A sign that gives a changed setting back

- Source: request of the user, 2026-12-22: a setting that was changed gets a circle with an arrow against the clock, which sets it back; its tip names the first value where that is more than on or off; not every setting needs one
- Kind: addition
- Status: built
- Affects: P33, settings.12, settings.b12, design.b6
- Changes: P33 — new; settings.12, settings.b12 — new; design.b6 — the sign, and a source of its own for the pictures that the default set of the library leaves out
- Built by: M66
- Evidence: a test of the window presses the sign of each setting, finds the first value in force and kept, the sign gone and the keyboard on the setting; a test finds every picture the program names in the program; parts were broken and the tests found them; pictures of the real window in both variants show the sign and its tip, and pressing it gave the theme back
- Why: a person tries a setting out more freely when one press takes it back, and need not remember what it was
- Layer: neutral

## C77 — The other buttons of the mouse on a tab

- Source: the backlog, taken up on the request of the user to go on with the plan without stops, 2026-12-22
- Kind: addition
- Status: built
- Affects: P34, workspaces.3, workspaces.5, workspaces.23, workspaces.b3, workspaces.b23
- Changes: P34 — new; workspaces.23, workspaces.b23 — new; workspaces.3, workspaces.5 — the menu and the closing have a second way; workspaces.b3 — the menu of a tab is made in one place for both
- Built by: M67
- Evidence: tests of the window close by the middle button and not the home tab, open the menu by the right button at every place of the strip inside the content area, and find the keyboard where it was; parts were broken and the tests found them; the real window was driven in both variants and at its smallest size
- Why: the two gestures are what people know from the tabs of a browser, and the button with three dots is a small target
- Layer: neutral

## C78 — Commands with a value to choose

- Source: the backlog, taken up on the request of the user to go on with the plan without stops, 2026-12-22
- Kind: addition
- Status: built
- Affects: P35, commands.2, commands.3, commands.4, commands.5, commands.7, commands.8, commands.b2, commands.b4, commands.b5, commands.b6, palette.1, palette.3, palette.4, palette.7, palette.b1, palette.b2, language.b2, shell.b1, shell.b13
- Changes: P35 — new; commands.8 — new; commands.2 — a command declares what it takes; commands.3, commands.4 — three new commands; commands.5 — a value that cannot be used refuses the set; commands.7 — a command is found by its values; commands.b6 — the crate of what Cronus knows without a window; palette.7 — new; palette.1, palette.3, palette.4 — the values of a command are a fourth thing the palette looks in; language.b2 — the choice stands in that crate; shell.b1 — its path
- Built by: M68
- Evidence: unit tests of the values and their refusals; tests of the window choose a value by its name and by the arrows, find the one in force marked and chosen first, and leave without a change; parts were broken and the tests found them; the real window was driven in both variants
- Why: looks and language are changed from the keyboard where everything else is asked for, and a value is what a command line cannot do without
- Layer: neutral

## C79 — Cronus on the command line

- Source: the backlog and P5, taken up on the request of the user to go on with the plan without stops, 2026-12-22
- Kind: addition
- Status: built
- Affects: P36, commands.3, commands.4, commands.9, commands.10, commands.b7, commands.b8, shell.b1, shell.b13, settings.b4, workspaces.9, workspaces.b6
- Changes: P36 — new; commands.9, commands.10, commands.b7, commands.b8 — new; commands.3, commands.4 — two commands that only the command line has; shell.b13 — the declarations stand where both programs read them; settings.b4, workspaces.b6, workspaces.9 — a running window takes up what another program changed, and neither writes over the other
- Built by: M69
- Evidence: unit tests of the reading of a line, of every command and of a damaged file; tests of the window follow a change of the file, merge it with one made here at the same moment and stay with a file that goes or breaks; four writers at once lose nothing; parts were broken and the tests found them; the program was run beside the real window, which showed the project it opened, the theme and the language it chose
- Why: what the product does has to be reachable by scripts and agents, and the command line proves that it can be done without the interface
- Layer: neutral

## C80 — The page of the chat

- Source: request of the user, 2026-12-22: go on with the plan and begin with the chat, while the connection to a model and the order of the other features wait until the base of the desktop version stands
- Kind: addition
- Status: built
- Affects: P3, P37, workspaces.13, workspaces.24, workspaces.b24, design.b6
- Changes: P37 — new; workspaces.24, workspaces.b24 — new; P3, workspaces.13 — the entry of the chat has a page behind it; design.b6 — a field of several lines
- Built by: M70
- Evidence: tests of the window type, send, go to another workspace and back, close a project, scroll away from the end and use the keyboard alone; parts were broken and the tests found them; pictures of the real window in both variants, and at 640 by 400 in the dark one, show two messages and one line of text level with the button
- Why: how the person writes and reads can be judged before a model is connected, and the page is what every connection will need
- Layer: neutral

## C81 — A menu of help

- Source: request of the user, 2026-12-22: the button with the question mark opens a menu of what helps, as others do
- Kind: addition
- Status: built
- Affects: P38, workspaces.14, workspaces.25, workspaces.b10, workspaces.b25, commands.3, commands.4, shell.10, shell.12, shell.b13, design.b6
- Changes: P38 — new; workspaces.25, workspaces.b25 — new; workspaces.14, workspaces.b10 — the button of help opens the menu; commands.3, commands.4 — four commands, the first that reach outside; shell.10 — the group of help in the main menu holds the same ones; shell.12 — the check is asked for by a command too; shell.b13 — the pages they open; design.b6 — a button of our own that opens a menu
- Built by: M71
- Evidence: tests of the window press every entry, read the page the system was asked to open, close the menu in each way and find the shade; parts were broken and the tests found them; pictures of the real window in both variants show the menu; the pages themselves were not opened
- Why: the button stood without a use, and a person who is stuck looks for it there
- Layer: neutral

## C82 — Comments on the parts of the window

- Source: request of the user, 2026-12-22: in the development build a button in the title strip lets the person point at a part of the window and leave a comment on it, which waits in a queue until an agent carries it out
- Kind: addition
- Status: built
- Affects: P39, comments.1, comments.2, comments.3, comments.4, comments.5, comments.b1, comments.b2, comments.b3, comments.b4, shell.b1, shell.b13
- Changes: P39 — new; comments — a new component with its units; shell.b1 — the development build takes the package of the queue and the test support of GPUI; shell.b13 — a second command of the development build
- Built by: M72
- Evidence: tests drive the mode over the main view, a menu, a dialog and the palette and work a queue off; parts were broken and the tests found them; in the real window a comment was written on an entry of the side panel in both variants, taken and answered by the commands beside it, and each of its states was seen at the part and the answer in the form; assistive technology reads the form
- Why: the person judges the interface by using it, and a comment made on the spot says which part is meant, where it is written and how it looked, which a message in a chat does not
- Layer: neutral

## C83 — A picture covers its square

- Source: comment 1 of the user on the picture of a tab, 2026-12-23: a square of the size it has, rounded by 3 pixels, which the picture covers without losing its proportions
- Kind: revision
- Status: built
- Affects: workspaces.10, workspaces.b7
- Changes: workspaces.10 — the picture fills its square and is cut in the middle instead of standing whole on the ground
- Built by: M73
- Evidence: a test finds the rounding on the picture itself; pictures of the real window in both variants show a picture wider than high over the whole of its square, with round corners, on the tab, in the head of the panel and on the card
- Why: a strip of the ground above and below a picture looks like a mistake at so small a size
- Layer: neutral

## C84 — What a card of a project holds stays in it

- Source: the user asked on 2026-12-23 to repair the button `Remove picture`, which stood out over the edge of its card in a window 1000 units wide
- Kind: revision
- Status: built
- Affects: workspaces.16, workspaces.b12
- Changes: workspaces.16 — the cards say what goes to the next line and what is cut where they are narrow
- Built by: M74
- Evidence: a test finds the field, the picture, the buttons and a heading inside their card and apart from each other in both languages at six widths down to the least one of the window, and failed before the repair; pictures of the real window at 1000, 800 and 640 units show it
- Why: beside two panels a card is narrow in a window of a common width
- Layer: neutral

## C85 — The style table shapes each part and is followed as it is saved

- Source: request of the user, 2026-12-23: a table like a style sheet with blocks for the parts, without repeated values, so that the developer adjusts the look by hand and need not ask for every small thing; the form, a package of its own and the strip of tabs as the first step were agreed the same day
- Kind: revision
- Status: built
- Affects: P40, design.16, design.17, design.18, design.b8, design.b9, design.b10
- Changes: P40 — new; design.16, design.b8 — the numbers of the table become its named values, beside which stand the parts; design.17, design.b9, design.b10 — new, the parts with their properties, sides and variants; design.18 — new, the development build follows the table
- Built by: M75
- Evidence: tests read every property in every form, the variants and the faults with their lines, and drive the window with a table that is changed, broken, repaired and removed; the window tests pass with other numbers in the table too; in the real window the strip is the same dot for dot at its four places, a saved change is seen without a build, a fault keeps the window and is told in the log; a build with a word for a number stops with the line
- Why: the paddings of the tabs stood in the code, one space held for the row and the column alike, and every change of a number needed a build
- Layer: neutral

## C86 — The side panel is shaped by the style table

- Source: request of the user, 2026-12-23: move the side panel into the table
- Kind: revision
- Status: built
- Affects: design.17, design.b10
- Built by: M76
- Changes: design.17 — the size of letters and one number for width and height join the properties, the side panel joins the parts; design.b10 — the parts of the side panels
- Evidence: the bounds of 63 parts of the side panels are the same before and after at two window sizes; the window tests pass with other numbers in the table
- Layer: neutral

## C87 — The cards of the settings are shaped by the style table

- Source: request of the user, 2026-12-23: move the settings cards into the table
- Kind: revision
- Status: built
- Affects: design.17, design.b10
- Built by: M77
- Changes: design.17 — the cards of the settings join the parts; design.b10 — the parts of the cards
- Evidence: pictures of the real window before and after are the same dot for dot on both pages of the settings and on the page of a project; a saved change of the cards is seen in the running development build; the bounds of the parts of the cards are the same at three widths
- Layer: neutral

## C88 — The dialogs are shaped by the style table

- Source: request of the user, 2026-12-23: move the dialogs into the table
- Kind: revision
- Status: built
- Affects: design.17, design.b10
- Built by: M78
- Changes: design.17 — the dialogs join the parts; design.b10 — the parts of a dialog
- Evidence: the bounds of the parts of the dialog are the same before and after; pictures of the real window are the same dot for dot; a saved change is seen in the running development build
- Layer: neutral

## C89 — The command palette is shaped by the style table

- Source: request of the user, 2026-12-23: move the command palette into the table
- Kind: revision
- Status: built
- Affects: design.17, design.b10
- Built by: M79
- Changes: design.17 — the command palette joins the parts; design.b10 — the parts of the palette
- Evidence: pictures of the real window before and after are the same dot for dot with the commands, the values of one, the settings and nothing found; a saved change is seen in the running development build; the window tests pass with other numbers in the table
- Layer: neutral

## C90 — The menus are shaped by the style table

- Source: request of the user, 2026-12-23: move the menus into the table
- Kind: revision
- Status: built
- Affects: design.17, design.b6, design.b10
- Built by: M80
- Changes: design.17 — the menus join the parts; design.b6 — the sizes of the lists are the table's; design.b10 — the parts of the menus
- Evidence: pictures of the real window show the main menu with its lists, the menus of a tab, of the add button and of help and the list of a field the same dot for dot; a saved change is seen in the running development build
- Layer: neutral

## C91 — The title strip and the status bar are shaped by the style table

- Source: request of the user, 2026-12-23: move the title of the window and the status bar into the table
- Kind: revision
- Status: built
- Affects: design.17, design.b10
- Built by: M81
- Changes: design.17 — the two strips join the parts; design.b10 — the parts of the two strips
- Evidence: pictures of the real window before and after are the same dot for dot with the strips, the version panel, the main menu and the settings; a saved change is seen in the running development build; the window tests pass with other numbers in the table
- Layer: neutral

## C92 — The pages are shaped by the style table

- Source: request of the user, 2026-12-23: move the pages into the table
- Kind: revision
- Status: built
- Affects: design.17, design.b10
- Built by: M82
- Changes: design.17 — the pages join the parts; design.b10 — the parts of a page
- Evidence: pictures of the real window before and after are the same dot for dot with the pages of the settings, of a project, of a feature and the chat, wide and narrow; a saved change is seen in the running development build; the window tests pass with other numbers in the table
- Layer: neutral

## C93 — The chat is shaped by the style table

- Source: request of the user, 2026-12-24: move the chat into the table
- Kind: revision
- Status: built
- Affects: design.17, design.b10
- Built by: M83
- Changes: design.17 — the chat joins the parts; design.b10 — the parts of the chat
- Evidence: pictures of the real window before and after are the same dot for dot with the chat empty, with messages and narrow; a saved change is seen in the running development build; the window tests pass with other numbers in the table
- Layer: neutral

## C94 — One folder for the person, one for a project

- Source: request of the user, 2026-12-24: the files of the home project, the plugins and the settings in a folder of the person, and `.cronus` in a project for what is shared, with caches and temporary files ignored; the place `~/.cronus` chosen the same day
- Kind: addition
- Status: built
- Affects: P41, P46, folders.1, folders.2, folders.3, folders.4, folders.5, folders.b1, folders.b2, folders.b3, settings.b4, comments.b1
- Changes: P41, P46 — new; folders — a new component with its units; settings.b4, comments.b1 — the files stand in the person's folder
- Built by: M84
- Evidence: settings.b4 keeps the settings in the application data of the system, where an installed program would lie by the default of common installers and be deleted with them; on other systems nothing is kept at all
- Why: the program can be replaced and removed without touching what is the person's, and one folder is easy to find, copy and share

## C95 — Installation and updates

- Source: request of the user, 2026-12-24: installers and a mechanism for updates, for one person or for everyone, into a folder of one's choice; Inno Setup and Windows first chosen the same day
- Kind: addition
- Status: built
- Affects: P42, P43, P44, P45, delivery.1, delivery.2, delivery.3, delivery.4, delivery.5, delivery.6, delivery.7, delivery.8, delivery.9, delivery.10, delivery.b1, delivery.b2, delivery.b3, delivery.b4, delivery.b5, settings.6, shell.12, settings.b4, shell.b9, folders.b1
- Changes: P42, P43, P44, P45 — new; delivery — a new component with its units; settings.6 — a card for the updates; shell.12 — the check that was allowed, and getting the newer version; settings.b4, shell.b9, folders.b1 — the answer about new versions, who looks and where the day of the last look is kept
- Built by: M85, M86, M87
- Evidence: shell.12 shows a newer version and only links to its notes; no unit says how the program gets onto a computer
- Why: until now the program is started from its source, which nobody but its maker does

## C96 — A mark at the version while a newer one is known

- Source: request of the user, 2026-12-24: a mark at the number of the version in the status bar
- Kind: addition
- Status: built
- Affects: shell.6, shell.b9
- Changes: shell.6 — a dot before the number while a newer version is known; shell.b9 — where that is remembered and what draws it
- Built by: M87
- Evidence: a look by itself finds a newer version, and nothing shows it until the panel is opened
- Why: who allowed the looking learns of a new version without a message that interrupts
