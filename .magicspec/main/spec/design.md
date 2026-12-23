# design — Design system

Depends on: —

## Purpose

The one place that defines how Cronus looks: a quiet and dense surface made to be operated for hours, dark or light. Every part of the interface takes its colours, text styles and sizes from here and defines none of its own. The values come from the approved desktop design of the previous generation of Cronus. It holds only what is on the screen today and grows with the interface.

## Requirements

### design.1 — Colours

The interface is light or dark as the colour scheme says (settings.2), in the theme the person chose (design.6). The title strip, the content area and the status bar have one colour. A theme decides these colours, each named by its use, given here with the values of the theme `Cronus`:

| Name | Dark | Light | Use |
| --- | --- | --- | --- |
| ground | `#0a0a0a` | `#ffffff` | the title strip, the content area and the status bar |
| card | `#111111` | `#fafafa` | a block of a page that holds related rows |
| popup | `#181818` | `#f5f5f5` | a menu or a panel that floats above the window |
| accent | `#ededed` | `#171717` | the edge of the chosen card and the mark of a chosen entry |
| text primary | `#ededed` | `#171717` | what the person reads or chooses |
| text secondary | `#a1a1a1` | `#5c5c5c` | text that informs and does not ask for attention |
| text faint | `#8a8a8a` | `#666666` | the name of a group and other small signposts |

Every theme draws the button that closes the window as the system does: danger `#c42b1c` under it while the pointer is on it, and its symbol on danger `#ffffff`. The shades of controls and the lines are not colours of a theme but follow from these (design.11). Values are red, green and blue in hexadecimal.

- Accept: each name gives exactly the value of the table in each variant of `Cronus`; the three areas of the window are one colour in every theme and variant
- Rev: 6 — C26

### design.2 — Text

Text uses Geist, a font with a free licence that Cronus carries with it, or the font the person named in their interface file. Ordinary text is 13 units high until that file says otherwise, and the other sizes move with it. The palette is in ordinary text. The text of a menu, a field, a button, any other panel and a note is 12 units, of the status bar 11, of the name of a group in a side panel 12 in medium weight, of a label of a block and of what a page says it is about 14, of the heading of a block 15 and of the heading of a page 24. The names on the tabs of the workspaces are ordinary text, as the names in a side panel are, and their menus and their list have the text of a menu. Code, paths and whatever else is read character by character use JetBrains Mono, a free monospaced font that Cronus carries too, or the one named in the interface file, in 12 units until that file says otherwise. A unit, here and in every size of the interface, is one dot of the screen at 100 % display scaling; at another scaling it grows with the scaling.

- Accept: with no font named and no size set, the window is drawn in Geist in these sizes, Cyrillic letters included; at 200 % display scaling the status bar text is 22 dots high
- Rev: 8 — C35

### design.3 — Sizes

These are the sizes until the person's interface file says otherwise. The title strip is 32 units high and each window button 46 units wide. The status bar is 26 units high; the space beside what it shows follows design.9. An entry of a menu is 28 units high. The panel the version opens is 260 units wide. The palette is 600 units wide, its field 40 high and each of its rows 32, at most ten of them in sight. The strip of tabs and what it opens keep the sizes of the component library, the strip 32 units high; a tab is at least 120 and at most 200 units wide, and at a side the column of tabs is 200 wide. A line is 1 unit thick. The side panel of the settings is 264 units wide and each of its entries 32 high. A page of the settings is at most 860 units wide, with 52 units at its sides, 24 in a window narrower than 900; its text sizes are those of design.2. A card has corners of 10 units, from which the others follow (design.10), and 22 units inside its edge.

- Accept: the sizes measured in the drawn window equal these values
- Rev: 12 — C36

### design.4 — Readable contrast

Every text colour has a contrast ratio of at least 4.5 to 1 against each area colour it is drawn on, computed by the formula of WCAG 2.2. A shade counts as the colour that is seen where it lies.

- Accept: a test computes the ratio for every text colour on ground, card and popup, for text primary on each of them under the shades of hover and selected, for text secondary on each of them under the shade of hover, for text faint on ground and card under the shade of a control, and for on danger on danger, and finds each at 4.5 or more
- Rev: 6 — C33

### design.5 — Patterns not used

The interface draws no gradient, no shadow under a permanent bar, no coloured status bar and no rounded corner on an area that touches the edge of the window. In the main view no line and no change of colour separates the title strip from the content area, and a thin line separates the content area, whether the second level or the tabs of the projects stand above it, from the status bar. A view that takes the content area over the main one, such as the settings, is set off from both strips by a thin line. A floating panel is set apart by the colour of a popup and a thin line around it.

- Accept: a picture of the window shows none of these patterns
- Rev: 6 — C50

### design.6 — Themes

There are four themes: `Cronus`, the neutral one and the default, `Nord`, `Catppuccin` and `Gruvbox`. Each defines every name of design.1 in a dark and a light variant, keeps the contrast of design.4 and orders its areas as design.11 says. The other three take their colours from their published palettes: Nord from Polar Night and Snow Storm, Catppuccin from Mocha and Latte, Gruvbox from its dark and light forms; where a colour of a palette misses the contrast, the nearest colour of the same palette that meets it is taken, or, when that is the colour of the text itself, the missing colour moved towards the text as far as the contrast needs.

- Accept: a test reads every name in both variants of every theme and finds the contrast of design.4 and the order of design.11 in each
- Rev: 4 — C28

### design.7 — Long lists

A list that can outgrow its place scrolls, and while part of it is out of sight a thin bar at its right says how much and where. The bar is dragged, and a press beside its thumb goes there. What leads out of such a list or narrows it stands above it and does not scroll. The list follows the keyboard: what takes the focus comes into sight. The strip of tabs above and below is the exception: it has the button of workspaces.6 in place of a bar; at a side it has both.

- Accept: in the smallest window every entry of such a list is reached by the wheel, by the bar and by keys, while what stands above it stays
- Rev: 4 — C34

### design.8 — Symbols

A symbol on a control stands in the middle of it, the symbols of the title strip in the middle of the strip. An arrow that leads back or forward, in the title strip as in a side panel, has a shaft. A sign that a list or a further level opens is a chevron, without one.

- Accept: in a picture of the real window the middle of each symbol of the title strip lies within one unit of the middle of the strip; the way back of the settings and the two arrows of the strip have one shape
- Rev: 1 — C18

### design.9 — Padding

The title strip, the content area between the strips and the status bar have no padding of their own: what stands in them may reach their edges. An element that is shaded or edged under the pointer or in any state holds its text or symbol as far from its sides as from its top and bottom, measured to the capitals and digits of the text. The logo and the buttons at the left of the title strip therefore stand in squares as high as the strip; the three window buttons keep the shape the operating system gives its own.

- Accept: in a picture of the real window the space around the digits of the shaded version item differs by one unit at most between its four sides, and the logo stands as far from the left edge as from the top
- Rev: 3 — C33

### design.10 — Corners

Roundings make three levels, and an element takes the level of its role:

| Level | Part of the rounding of a card | At 10 units | What takes it |
| --- | --- | --- | --- |
| block | whole | 10 | a card of a page, the palette and a floating panel that holds controls |
| control | 0.6 | 6 | a button, a field, an entry of a side panel, a row of the palette, a tile that is chosen, a menu and an open list |
| detail | 0.3 | 3 | a row of a menu or of an open list, a picture in a tile |

What stands inside a rounded element is always rounded less than it. Near its edge the inner rounding is the outer one less the distance between the edges, so that the two curves share a centre; where that would come out under the next level, it is the next level, half a detail being the one under a detail. A tab of a workspace is a control: above or below the workspace its two corners away from the line are rounded and the two on the line are square; at a side it is square. The button with three dots on a tab is a circle at every rounding of a card, also at none. The menus of the tabs and their list are exempt: they keep the corners of the component library, whose rows are rounded like their list. Elements that stand side by side in one container have one rounding.

- Accept: a test finds the rounding of what lies inside less than that of its container at every level and distance; in pictures of the real window every tile, row, picture, field and button inside a rounded box is rounded less than the box
- Rev: 7 — C37

### design.11 — Depth

What lies on something else is told from it by a step of its colour from the ground towards the colour of the text, lighter in a dark variant and darker in a light one. No step goes the other way. The areas step first: ground, card, popup. The shades of controls are text primary thinned to a part of its strength, so that each is one step over whatever area it lies on:

| Shade | Strength | Use |
| --- | --- | --- |
| control | 4 % | a field, a button or a tile at rest |
| hover | 8 % | any control, entry or row under the pointer, or an entry that has the keyboard |
| selected | 12 % | what is open or chosen among several |
| selected with the keyboard | 16 % | the same while it has the keyboard |
| line | 9 % | the edge of an area or a control, and a separator |

An entry of a list and a button of the title strip have no shade at rest. What is chosen is always stronger than what the pointer is on. A button that opens a menu, a panel or a page keeps the shade of the pointer for as long as what it opened is open, though the pointer is elsewhere; the buttons of the library that do the same, the dots of a tab and the list of the tabs, keep the chosen one.

- Accept: a test finds ground, card and popup, and over each of them the four shades in the order of the table, each farther from the ground than the one before, in both variants of every theme; pictures of the real window show a field and a button a step away from the card they stand on; the buttons of the main menu, of the settings, of the version and of the settings of a project are shaded with the pointer elsewhere while what they opened is open, and not after it is closed
- Rev: 2 — C66

### design.12 — A name that does not fit

Wherever a name is given less room than it needs, it stays on one line and ends with `…`. While the pointer is on it, it runs along to its end and back, resting 0.7 seconds at each end and passing 40 units a second; nothing else moves or changes its size, and when the pointer leaves it is as before. This holds for every name the product draws: on tabs, in entries of menus and lists, in rows of the palette, as the chosen value of a field, in entries of side panels and in items of the status bar. Assistive technology reads the whole name either way.

- Accept: a test finds a name that does not fit moved while the pointer is on it and at rest otherwise; pictures of the real window show the name cut, and two moments of it running
- Rev: 1 — C36

### design.13 — Tips on buttons without words

A button that shows a symbol and no words has a tip. When the pointer has rested on the button for half a second, a small popup in the colour of popups says, in the language in use, what the button does, in small text, and after it, in text secondary, the combination of the command that does the same where there is one. The tip goes when the pointer leaves, when the button is pressed and while a menu of the button is open. It holds for the buttons of the title strip (the window buttons, back and forward, the main menu), and for the buttons of the strip of tabs (the three dots of a tab, the plus, the list). A tab has none, nor has any button that has words.

- Accept: a test finds a tip drawn after the pointer rests on each of these buttons and none over a tab; the tip of the button of the settings holds `Ctrl+,`, and that of the plus, which opens a menu, names no keys, for the entries of the menu do; pictures of the real window show the tips in both variants
- Rev: 3 — C74

### design.14 — Reading direction

The interface reads from left to right in every language it has. Text that a person or a project brings, such as the names of projects, folders and files, is drawn in its own direction whatever the language of the interface: Arabic letters join, Hebrew runs from the right, and numbers and Latin words inside them stand in their places; a name too long for its place still ends with `…`. A language that reads from right to left is not offered until the whole interface can mirror. A system whose own language reads from right to left does not mirror the controls of the component library either, since half a mirror is worse than none.

- Accept: a test finds the library reading from left to right after it is set up, also when the system had set right to left before; pictures of the real window show a tab named in Arabic, one in Hebrew and one in Hebrew with Latin letters and digits, each in its right order
- Rev: 1 — C40

### design.15 — Keys on caps

Where a control shows the keys of a command, each key stands on a cap of its own, side by side in the order they are pressed: `Ctrl` and `F`, not `Ctrl+F`. A cap has a thin outline in the colour of lines and no fill, so that it adds no shade of its own over the control it stands on (design.11); its text is in the secondary colour, in small type three sizes under that of ordinary text; it has the rounding of a detail (design.10) and is at least as wide as it is high. The text is centred, and stands farther from the sides of the cap than from its top and bottom, as it does on the keys of a keyboard; this is the one place where design.9 yields. A control may keep its caps out of sight until the pointer is over it. They hold their place meanwhile, so that nothing moves when they appear, and the keyboard alone does not show them.

- Accept: a test finds a cap for each key of a command and none while the pointer is away from the control; pictures of the real window show the caps in both variants over the control under the pointer, and none at rest
- Rev: 1 — C41

### design.16 — The style table

The sizes and spaces of the layout are written once, in a table that lies in the project beside the code, with notes above them that say what they set. The table holds named values, a name and a number each, and the parts of the interface (design.17). The program is made from the table, so a number is changed there and nowhere else, and the next build carries it; a fault in the table stops the build, which says the line and what is wrong. The table holds the values the program starts with for everything the interface file can override (settings.7), and every other size and space of the layout that is not a colour. A size that belongs to one control and follows from another stays with that control. Colours are in the tables of the themes and are not here.

- Accept: a test finds every value that the interface file can override standing inside the range the file allows; a build after a changed number carries it with no other edit, and a build after a name given a word for its number stops and names the table and the line
- Rev: 2 — C85

### design.17 — The parts in the table

A part of the interface has a block of its own in the style table, inside the block of what it belongs to. The block gives the properties of the part, in units: the margin, the padding, the gap between what stands in it, the size of its letters and symbols, the width and the height, one number for both of them, and the least and the most of each of the two. A margin and a padding are given with one number for every side, with two for the top and bottom and for the sides, with four for each side clockwise from the top, or for one side by its name; of two that speak of the same side the later one holds. In place of a number may stand the name of a named value. A block may hold variants, such as the strip of tabs in a row and in a column, and a variant says only what differs. A property that is left out is not set, and every property takes effect on every part with no change of the code. A part or a property that is not known, a name no value has, something written twice, and a size or a padding under zero are faults, each told with its line. Written so are the strip of tabs, with a tab, its name and the buttons after the tabs, the panel at the side of a workspace and of the settings, with its head, its list, its entries and its foot, and the cards of the settings of the application and of a project, with their rows, the choices among pictures and the picture of a project, the dialogs, with their panel, their fields and their buttons, the command palette with the searches made like it, and the menus: the lists of the main menu and of a drop-down, their rows and lines, and the width of the words of a menu of the library, the title strip, with its buttons and the logo, and the status bar with the panel the version opens, and the pages of the settings, of a project and of a feature, with their column and the line under a heading, and the chat, with its messages, the box of its field and the button that sends; the other parts follow one after another and until then take the named values.

- Accept: a test gives a part each property in each of its forms and finds it on the element; a variant changes what it names and nothing else; each fault is told with its line; the strip of tabs, the side panel, the cards, the dialogs, the command palette, the menus, the two strips, the pages and the chat stand as they did before
- Rev: 9 — C93

### design.18 — The table followed while the program runs

The development build reads the style table of the project again whenever it is saved, and within a second the window shows what the table says of the parts. A table with a fault changes nothing: the window keeps the last good one, and the log says the line and what is wrong. A named value that the code reads by itself follows with the next build. Any other build carries the table it was made with and reads no file for it.

- Accept: in the running development build a changed number of a tab is seen without a build, a fault keeps the window as it is and is told in the log with its line, and its repair is seen
- Rev: 1 — C85
