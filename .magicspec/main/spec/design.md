# design — Design system

Depends on: —

## Purpose

The one place that defines how Cronus looks: a quiet and dense surface made to be operated for hours, dark or light. Every part of the interface takes its colours, text styles and sizes from here and defines none of its own. The values come from the approved desktop design of the previous generation of Cronus. It holds only what is on the screen today and grows with the interface.

## Requirements

### design.1 — Colours

The interface is light or dark as the colour scheme says (settings.2), in the theme the person chose (design.6). The title strip, the content area and the status bar have one colour. These are the colours, each named by its use, with their values in the two variants of the theme `Cronus`:

| Name | Dark | Light | Use |
| --- | --- | --- | --- |
| ground | `#0a0a0a` | `#ffffff` | the title strip, the content area and the status bar |
| surface | `#141414` | `#f5f5f5` | a menu or a panel that floats above the window |
| line | `#ffffff` at 7 % opacity | `#000000` at 9 % opacity | the edge of a floating panel and a separator inside it |
| hover | `#ffffff` at 8 % opacity | `#000000` at 6 % opacity | under the control the pointer is on |
| danger | `#c42b1c` | `#c42b1c` | under the close button while the pointer is on it |
| on danger | `#ffffff` | `#ffffff` | the symbol of that button meanwhile |
| text primary | `#ededed` | `#171717` | what the person reads or chooses |
| text secondary | `#a1a1a1` | `#5c5c5c` | text that informs and does not ask for attention |
| card | `#111111` | `#fafafa` | a block of a page that holds related rows, and a field |
| selected | `#1c1c1c` | `#ececec` | under the entry of a side panel that is open |
| text faint | `#808080` | `#6e6e6e` | the name of a group and other small signposts |
| accent | `#ededed` | `#171717` | the edge of the chosen card and the mark of a chosen entry |

Values are red, green and blue in hexadecimal.

- Accept: each name gives exactly the value of the table in each variant of `Cronus`; the three areas of the window are one colour in every theme and variant
- Rev: 5 — C6
- Was (rev 4): the table had no accent
- Was (rev 3): the table had no on danger
- Was (rev 2): the table had no card, selected or text faint
- Was (rev 1): The interface has one appearance, dark, whatever appearance the operating system uses. Its colours are ground `#0a0a0a`, chrome `#0d0d0d` for the permanent bars, line `#ffffff` at 7 % opacity and text secondary `#a1a1a1`.


### design.2 — Text

Text uses Geist, a font with a free licence that Cronus carries with it, or the font the person named in their interface file. Ordinary text is 13 units high until that file says otherwise, and the other sizes move with it. The text of a menu, a field, a button, a panel and a note is 12 units, of the status bar 11, of the name of a group in a side panel 12 in medium weight, of a label of a block and of what a page says it is about 14, of the heading of a block 15 and of the heading of a page 24. Code, paths and whatever else is read character by character use JetBrains Mono, a free monospaced font that Cronus carries too, or the one named in the interface file, in 12 units until that file says otherwise. A unit, here and in every size of the interface, is one dot of the screen at 100 % display scaling; at another scaling it grows with the scaling.

- Accept: with no font named and no size set, the window is drawn in Geist in these sizes, Cyrillic letters included; at 200 % display scaling the status bar text is 22 dots high
- Rev: 4 — C12
- Was (rev 3): no font for code was declared
- Was (rev 2): text used the font of the operating system, and that of the status bar was 12 units
- Was (rev 1): the font and the size could not be set

### design.3 — Sizes

These are the sizes until the person's interface file says otherwise. The title strip is 32 units high and each window button 46 units wide. The status bar is 26 units high; the space beside what it shows follows design.9. An entry of a menu is 28 units high. The panel the version opens is 260 units wide. A line is 1 unit thick. The side panel of the settings is 264 units wide and each of its entries 32 high. A page of the settings is at most 860 units wide, with 52 units at its sides, 24 in a window narrower than 900; its text sizes are those of design.2. A card has corners of 10 units and 22 units inside its edge.

- Accept: the sizes measured in the drawn window equal these values
- Rev: 6 — C21
- Was (rev 5): the status bar had 12 units of space between its left and right edges and what it shows
- Was (rev 4): the heading of a page was 26 units high and its text 13
- Was (rev 3): the sizes could not be set, and a card had corners of 12 units
- Was (rev 2): no sizes of a side panel, a page or a card
- Was (rev 1): The status bar is 26 units high, the line on its upper edge included, with 12 units of space between its left and right edges and what it shows. A separating line is 1 unit thick.

### design.4 — Readable contrast

Every text colour has a contrast ratio of at least 4.5 to 1 against each area colour it is drawn on, computed by the formula of WCAG 2.2.

- Accept: a test computes the ratio for every text colour on ground, surface and card, for text primary on selected and for on danger on danger, and finds each at 4.5 or more
- Rev: 2 — C6
- Was (rev 1): the test computed text secondary on chrome and on ground

### design.5 — Patterns not used

The interface draws no gradient, no shadow under a permanent bar, no coloured status bar and no rounded corner on an area that touches the edge of the window. In the main view no line and no change of colour separates the title strip, the content area and the status bar. A view that takes the content area over the main one, such as the settings, is set off from both strips by a thin line. A floating panel is set apart by the surface colour and a thin line around it.

- Accept: a picture of the window shows none of these patterns
- Rev: 4 — C15
- Was (rev 3): the lines stood in every state
- Was (rev 2): no line separated the three areas
- Was (rev 1): A separation is made by a thin line or by the next area colour.

### design.6 — Themes

There are four themes: `Cronus`, the neutral one and the default, `Nord`, `Catppuccin` and `Gruvbox`. Each defines every name of design.1 in a dark and a light variant and keeps the contrast of design.4. The other three take their colours from their published palettes: Nord from Polar Night and Snow Storm, Catppuccin from Mocha and Latte, Gruvbox from its dark and light forms; where a colour of a palette misses the contrast, the nearest colour of the same palette that meets it is taken.

- Accept: a test reads every name in both variants of every theme and finds the contrast of design.4 in each
- Rev: 2 — C6
- Was (rev 1): the four sets of colours were called schemes

### design.7 — Long lists

A list that can outgrow its place scrolls, and while part of it is out of sight a thin bar at its right says how much and where. The bar is dragged, and a press beside its thumb goes there. What leads out of such a list or narrows it stands above it and does not scroll. The list follows the keyboard: what takes the focus comes into sight.

- Accept: in the smallest window every entry of such a list is reached by the wheel, by the bar and by keys, while what stands above it stays
- Rev: 1 — C14

### design.8 — Symbols

A symbol on a control stands in the middle of it, the symbols of the title strip in the middle of the strip. An arrow that leads back or forward, in the title strip as in a side panel, has a shaft. A sign that a list or a further level opens is a chevron, without one.

- Accept: in a picture of the real window the middle of each symbol of the title strip lies within one unit of the middle of the strip; the way back of the settings and the two arrows of the strip have one shape
- Rev: 1 — C18

### design.9 — Padding

The title strip, the content area between the strips and the status bar have no padding of their own: what stands in them may reach their edges. An element that is shaded or edged under the pointer or in any state holds its text or symbol as far from its sides as from its top and bottom, measured to the capitals and digits of the text. The logo and the buttons at the left of the title strip therefore stand in squares as high as the strip; the three window buttons keep the shape the operating system gives its own.

- Accept: in a picture of the real window the space around the digits of the shaded version item differs by one unit at most between its four sides, and the logo stands as far from the left edge as from the top
- Rev: 1 — C21

### design.10 — Corners

A rounded element that lies closer to the edge of a rounded container than that edge's radius is rounded by the radius less the distance, not below nothing, so that the two curves share a centre. An element farther inside keeps a rounding of its own.

- Accept: in pictures of the real window every shaded row, picture and field close inside a rounded box is rounded less than the box, by the distance between them
- Rev: 1 — C22
