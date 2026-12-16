# design — Design system

Depends on: —

## Purpose

The one place that defines how Cronus looks: a quiet and dense surface made to be operated for hours, dark or light. Every part of the interface takes its colours, text styles and sizes from here and defines none of its own. The values come from the approved desktop design of the previous generation of Cronus. It holds only what is on the screen today and grows with the interface.

## Requirements

### design.1 — Colours

The interface is light or dark as the person chose (settings.2), in the colour scheme they chose (design.6). The title strip, the content area and the status bar have one colour. These are the colours, each named by its use, with their values in the two variants of the scheme `Cronus`:

| Name | Dark | Light | Use |
| --- | --- | --- | --- |
| ground | `#0a0a0a` | `#ffffff` | the title strip, the content area and the status bar |
| surface | `#141414` | `#f5f5f5` | a menu or a panel that floats above the window |
| line | `#ffffff` at 7 % opacity | `#000000` at 9 % opacity | the edge of a floating panel and a separator inside it |
| hover | `#ffffff` at 8 % opacity | `#000000` at 6 % opacity | under the control the pointer is on |
| danger | `#c42b1c` | `#c42b1c` | under the close button while the pointer is on it |
| text primary | `#ededed` | `#171717` | what the person reads or chooses |
| text secondary | `#a1a1a1` | `#5c5c5c` | text that informs and does not ask for attention |

Values are red, green and blue in hexadecimal.

- Accept: each name gives exactly the value of the table in each variant of `Cronus`; the three areas of the window are one colour in every scheme and variant
- Rev: 2 — C1
- Was (rev 1): The interface has one appearance, dark, whatever appearance the operating system uses. Its colours are ground `#0a0a0a`, chrome `#0d0d0d` for the permanent bars, line `#ffffff` at 7 % opacity and text secondary `#a1a1a1`.


### design.2 — Text

Text uses the standard interface font of the operating system. The small size, for the status bar, is 12 units high in regular weight. A unit, here and in every size of the interface, is one dot of the screen at 100 % display scaling; at another scaling it grows with the scaling.

- Accept: the status bar text is drawn in the operating system's interface font at 12 units; at 200 % display scaling it is 24 dots high
- Assumption: the operating system's font is enough until the brand look is settled — if wrong: a font of the product's own is shipped with it

### design.3 — Sizes

The title strip is 32 units high and each window button 46 units wide. The status bar is 26 units high, with 12 units of space between its left and right edges and what it shows. An entry of a menu is 28 units high. The panel the version opens is 260 units wide. A line is 1 unit thick.

- Accept: the sizes measured in the drawn window equal these values
- Rev: 2 — C1
- Was (rev 1): The status bar is 26 units high, the line on its upper edge included, with 12 units of space between its left and right edges and what it shows. A separating line is 1 unit thick.

### design.4 — Readable contrast

Every text colour has a contrast ratio of at least 4.5 to 1 against each area colour it is drawn on, computed by the formula of WCAG 2.2.

- Accept: a test computes the ratio for text secondary on chrome and on ground and finds both at 4.5 or more

### design.5 — Patterns not used

The interface draws no gradient, no shadow under a permanent bar, no coloured status bar and no rounded corner on an area that touches the edge of the window. No line and no change of colour separates the title strip, the content area and the status bar. A floating panel is set apart by the surface colour and a thin line around it.

- Accept: a picture of the window shows none of these patterns
- Rev: 2 — C1
- Was (rev 1): A separation is made by a thin line or by the next area colour.

### design.6 — Colour schemes

There are four schemes: `Cronus`, the neutral one and the default, `Nord`, `Catppuccin` and `Gruvbox`. Each defines every name of design.1 in a dark and a light variant and keeps the contrast of design.4. The other three take their colours from their published palettes: Nord from Polar Night and Snow Storm, Catppuccin from Mocha and Latte, Gruvbox from its dark and light forms; where a colour of a palette misses the contrast, the nearest colour of the same palette that meets it is taken.

- Accept: a test reads every name in both variants of every scheme and finds the contrast of design.4 in each
- Rev: 1 — C1
