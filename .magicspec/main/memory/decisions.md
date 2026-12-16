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
