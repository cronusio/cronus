# Window

## S-1: Start Cronus

**Actor:** the person who uses Cronus on their own computer
**Verifies:** shell.md §shell.1, shell.md §shell.5
**Preconditions:** the program is built and no instance of it is running

**Steps:**

1. Start the program → expect: one window titled `Cronus` appears, 1280 by 800 units on a display that has the room, in front of other windows
2. Look at the content area → expect: one colour, `#0a0a0a`, from edge to edge, with no text, picture or control

**Variants:** a display with a smaller free area — the window is as large as that area allows

**Last run:** 2026-12-16 · v0.1.0

- Step 1: pass · live — one window titled `Cronus`, 1280 by 800 at 100 % scaling; a debug build also opens its console, and being in front of other windows was not checked
- Step 2: pass · live — every sampled point of the content area was `#0a0a0a`
- Experience: counts only — 2 steps, 1 input, 0 elements

## S-2: Close Cronus

**Actor:** the person who uses Cronus on their own computer
**Verifies:** shell.md §shell.3
**Preconditions:** the window is open

**Steps:**

1. Close the window by its button or the keyboard shortcut of the operating system → expect: within 2 seconds the program no longer runs and its result is success

**Variants:** none

**Last run:** 2026-12-16 · v0.1.0

- Step 1: pass · live — the window was asked to close the way its button asks it; the program ended in under 0.1 seconds with result 0; the button and the shortcut themselves were not pressed
- Experience: counts only — 1 step, 1 input, 1 element

## S-3: The window cannot open

**Actor:** the person who uses Cronus on their own computer
**Verifies:** shell.md §shell.4
**Preconditions:** the system refuses to open the window

**Steps:**

1. Start the program → expect: the log holds one error entry with the reason, and the program ends with a result that reports failure without staying in the background

**Variants:** graphics cannot be initialised — the reason is logged as the program ends

**Last run:** 2026-12-16 · v0.1.0

- Step 1: pass · traced — a test hands the program a failed opening and finds one error entry and the remembered failure; no real refusal was produced
- Experience: counts only — 1 step, 1 input, 0 elements

## S-4: Read the status bar

**Actor:** the person who uses Cronus on their own computer, with or without assistive technology
**Verifies:** shell.md §shell.6, shell.md §shell.7, shell.md §shell.8
**Preconditions:** the window is open

**Steps:**

1. Look at the bottom edge of the window → expect: a bar with the version of the running program at its right end, without the name
2. Read the window with assistive technology → expect: a status area named by the version, holding a button that names what it opens
3. Press Shift and Tab → expect: the version is marked as holding the focus

**Variants:** a text too long for the width — it ends with `…` inside the bar

**Last run:** 2026-12-16 · v0.1.0

- Step 1: pass · live — `0.1.0` at the right end, in a picture of the real window
- Step 2: pass · live — read through the accessibility interface; a screen reader was not used
- Step 3: inconclusive · traced — the tests reach the version by the keyboard; nobody has seen the mark on the real window
- Experience: counts only — 3 steps, 1 input, 1 element

## S-5: Resize the window

**Actor:** the person who uses Cronus on their own computer
**Verifies:** shell.md §shell.2
**Preconditions:** the window is open

**Steps:**

1. Make the window as small as it goes → expect: it stops at 640 by 400 units, with the status bar along the whole bottom edge
2. Maximise the window, then restore it → expect: each time the status bar spans the full width at the bottom edge and the content area fills the rest

**Variants:** none

**Last run:** 2026-12-16 · v0.1.0

- Step 1: inconclusive · live — the window stopped at 640 by 400; the screen was locked and no new frame was drawn after the resize. A window opened at that size showed the bar along the whole bottom edge
- Step 2: inconclusive · traced — a test resizes the window and finds the layout right; the maximised window was not seen, the screen being locked
- Experience: counts only — 2 steps, 2 inputs, 0 elements

## S-6: Use the title strip

**Actor:** the person who uses Cronus on their own computer
**Verifies:** shell.md §shell.1, shell.md §shell.9
**Preconditions:** the window is open

**Steps:**

1. Look at the top edge → expect: one strip of the colour of the window, with minimise, maximise and close at its right end and no other title strip above it
2. Press maximise and then press it again → expect: the window fills the display and returns to its size
3. Press minimise and bring the window back → expect: the window leaves the display and returns
4. Drag an empty part of the strip, then double click it → expect: the window moves; then it maximises
5. Press close → expect: within 2 seconds the program no longer runs and its result is success

**Variants:** the pointer rests on maximise — the arrangements the operating system offers appear

**Last run:** 2026-12-16 · v0.1.0

- Step 1: pass · live — pictures of the real window at its opening size, smallest and maximised show one strip with the three buttons and one colour
- Step 2: pass · live — the press was sent to the button as the system sends it: 1920 by 1080, then 1280 by 800
- Step 3: pass · live — minimised by a press sent to the button, brought back by a command of the system
- Step 4: inconclusive · live — the system reads the empty part as the drag area; nothing was dragged or clicked twice by hand
- Step 5: pass · live — ended with result 0
- Experience: counts only — 5 steps, 6 inputs, 3 elements

## S-7: Use the main menu

**Actor:** the person who uses Cronus on their own computer
**Verifies:** shell.md §shell.10, shell.md §shell.11, settings.md §settings.1
**Preconditions:** the window is open

**Steps:**

1. Press the three dots → expect: a menu with File, Edit, View, Window and Help
2. Press File, then Settings → expect: the menu closes and the settings show between the title strip and the status bar
3. Open the menu, then close it by Escape, by a press outside and by a second press on the three dots → expect: each time the menu is gone and nothing else changed
4. Open the menu, press Edit, then Copy → expect: the menu closes and nothing else changed
5. Press back and forward, with no other tab visited → expect: nothing changes
6. Open the menu, press File, then Exit → expect: within 2 seconds the program no longer runs and its result is success

**Variants:** the same by keys — Tab to the three dots, Enter, the arrows, Enter

**Last run:** 2026-12-16 · v0.1.0

- Step 1: pass · live — presses were sent to the window as the system sends them; the groups were read through the accessibility interface
- Step 2: pass · live — the page and its close button were read the same way
- Step 3: pass · live — all three ways
- Step 4: pass · live
- Step 5: pass · live — no menu and no page afterwards
- Step 6: pass · live — ended with result 0
- Experience: counts only — 6 steps, 15 inputs, 3 elements

## S-8: Choose the language

**Actor:** the person who uses Cronus on their own computer
**Verifies:** settings.md §settings.5, language.md §language.1, language.md §language.2
**Preconditions:** the operating system speaks Russian; the window is open

**Steps:**

1. Look at the window → expect: every text is in Russian
2. Open the settings, then the language list → expect: the field shows the system language, and the list holds it, English and Russian, the first marked
3. Choose English → expect: every text of the window is in English at once
4. Choose Russian, then the system language → expect: every text is in Russian
5. Close the program and start it again → expect: the choice made before holds

**Variants:** the same by keys — Tab to a choice, Enter

**Last run:** 2026-12-16 · v0.1.0

- Step 1: pass · live — read through the accessibility interface
- Step 2: pass · live
- Step 3: pass · live
- Step 4: pass · live — run while the choices stood in a row; with the list, a test chooses Russian
- Step 5: pass · live — started three times with a folder of its own for the application data; each start had the language chosen before
- Experience: counts only — 5 steps, 6 inputs, 4 elements

## S-9: Look for a newer release

**Actor:** the person who uses Cronus on their own computer
**Verifies:** shell.md §shell.6, shell.md §shell.12
**Preconditions:** the window is open; no release of the product has been published

**Steps:**

1. Press the version in the status bar → expect: a panel above it with the name, the version, that no check was made and a button to check; nothing is sent
2. Press the button → expect: within 15 seconds the panel says that no release has been published
3. Press Escape, open it again and press outside, open it again and press the version → expect: each time the panel is gone

**Variants:** no network — the panel says that the check failed and the button can be pressed again

**Last run:** 2026-12-16 · v0.1.0

- Step 1: pass · live — pictures of the real window; that nothing is sent before the press is shown by the tests
- Step 2: pass · live — the releases of the repository were asked over the network
- Step 3: inconclusive · traced — the tests close it in the three ways; on the real window it was closed by a second press
- Experience: counts only — 3 steps, 7 inputs, 3 elements

## S-10: Look through the settings

**Actor:** the person who uses Cronus on their own computer
**Verifies:** settings.md §settings.1, settings.md §settings.6
**Preconditions:** the window is open

**Steps:**

1. Open the settings from the menu → expect: they show between the title strip and the status bar, the sections at the side and the general page beside them
2. Choose Integrations → expect: it is marked and its page says that it is not built yet
3. Choose General → expect: the language is there again
4. Make the window as small as it goes → expect: the panel and the card stay inside it
5. Press Back to app → expect: the main view is as before

**Variants:** the same by keys — Tab to a section, Enter; Escape to leave

**Last run:** 2026-12-16 · v0.1.0

- Step 1: pass · live — the page was opened by its keys; a picture shows the menu button and the status bar around it
- Step 2: pass · live — run with Appearance while it was not built
- Step 3: pass · live
- Step 4: pass · live — at 640 by 400
- Step 5: pass · live
- Experience: counts only — 5 steps, 7 inputs, 4 elements

## S-11: Choose the colour scheme

**Actor:** the person who uses Cronus on their own computer
**Verifies:** settings.md §settings.2, settings.md §settings.4
**Preconditions:** the operating system is dark; the window is open

**Steps:**

1. Open the settings and choose Appearance → expect: the system, dark and light colour schemes as three pictures, the system one marked
2. Choose the light colour scheme → expect: the whole window is light at once
3. Leave the settings, open the menu and the version panel → expect: both are light
4. Close the program and start it again → expect: the window opens light
5. Choose the dark colour scheme → expect: the whole window is dark
6. Choose the system colour scheme, then change the theme of the operating system → expect: the window follows

**Variants:** the same by keys — Tab to a colour scheme, Enter

**Last run:** 2026-12-16 · v0.1.0

- Step 1: pass · live — presses were sent to the window as the system sends them
- Step 2: pass · live
- Step 3: pass · live
- Step 4: pass · live — the folder for the application data was one of its own
- Step 5: pass · live
- Step 6: not run — the theme of the operating system belongs to the person; a test covers what follows the message of the system
- Experience: counts only — 6 steps, 8 inputs, 3 elements

## S-12: Choose a theme

**Actor:** the person who uses Cronus on their own computer
**Verifies:** settings.md §settings.3, settings.md §settings.4
**Preconditions:** the window is open

**Steps:**

1. Open the settings and choose Appearance → expect: under the colour scheme, four themes as cards, `Cronus` marked
2. Choose each theme in the dark and in the light colour scheme → expect: the whole window takes its colours at once
3. Close the program and start it again → expect: the theme chosen last holds
4. Make the window as small as it goes → expect: the cards lie inside the page

**Variants:** the same by keys — Tab to a theme, Enter

**Last run:** 2026-12-16 · v0.1.0

- Step 1: pass · live — presses were sent to the window as the system sends them
- Step 2: pass · live — a picture of each of the eight
- Step 3: pass · live — the folder for the application data was one of its own
- Step 4: pass · traced — a test lays the page out at the smallest size; the picture of the real window shows only its upper part
- Experience: counts only — 4 steps, 12 inputs, 4 elements

## S-13: Shape the interface

**Actor:** the person who uses Cronus on their own computer
**Verifies:** settings.md §settings.7, settings.md §settings.8
**Preconditions:** a folder for application data with no interface file; the window is open

**Steps:**

1. Look for the file → expect: it is there, with its comments
2. Open the settings and choose Appearance → expect: a card that names the file, with a button for Notepad and one for the folder
3. Drag the edge of the side panel → expect: the panel follows and the width is kept
4. Change the rounding, the side of the panel, its width and the font in the file and save it → expect: the window follows without a restart
5. Save a file that cannot be read → expect: the window stays as it was and the page says what is wrong, with the place
6. Save values outside their ranges and a font that is not installed → expect: the nearest values and the font of Cronus are used, and the page says so
7. Double click the edge → expect: the panel returns to the width of the file
8. Press the two buttons → expect: the file opens in Notepad; the folder shows the file

**Variants:** none

**Last run:** 2026-12-16 · v0.1.0

- Step 1: pass · live — a folder of its own for the application data
- Step 2: pass · live — the elements were read through the accessibility interface
- Step 3: pass · live — presses and moves were sent to the window as the system sends them
- Step 4: pass · live
- Step 5: pass · live
- Step 6: pass · live — the page and the log were looked at; the lines of the report on the page lie below the part pictured
- Step 7: pass · traced — a test sends the double click; it was not made on the real window
- Step 8: not run — both start a program of the person
- Experience: counts only — 8 steps, 12 inputs, 4 elements

## S-14: Reach Cronus by keys

**Actor:** the person who uses Cronus on their own computer
**Verifies:** shell.md §shell.10, shell.md §shell.13
**Preconditions:** the window is open; the computer has a Latin and a Cyrillic layout

**Steps:**

1. In the Latin layout press Ctrl and the comma key → expect: the settings open
2. Leave them, switch to the Cyrillic layout and press the same keys → expect: the settings open
3. Press F11 and press it again → expect: the window fills the screen, then returns
4. Open the menu and look at its groups → expect: the keys stand at the right of their entries
5. Press Ctrl+Q → expect: within 2 seconds the program no longer runs and its result is success

**Variants:** none

**Last run:** 2026-12-16 · v0.1.0

- Step 1: pass · live — the keys were sent to the window with Ctrl held in its keyboard state
- Step 2: pass · live
- Step 3: pass · live — a picture at the size of the screen, then one at the size before
- Step 4: pass · live — a picture of the `View` group
- Step 5: pass · live — ended with result 0
- Experience: counts only — 5 steps, 6 inputs, 2 elements

## S-15: Look through long lists

**Actor:** the person who uses Cronus on their own computer
**Verifies:** design.md §design.7, shell.md §shell.14, settings.md §settings.6
**Preconditions:** the settings are open

**Steps:**

1. Look at the top and the bottom of the window, then leave the settings → expect: a line under the title strip and one above the status bar, and none in the main view
2. Drag the bar of the side panel to the end → expect: the last section comes into sight; the way back and the search stay
3. Open the appearance page and drag its bar → expect: the page scrolls to the interface file, whose path is in a monospaced font
4. Make the window as small as it goes and open the language list → expect: neither strip is covered
5. Press Tab down the sections → expect: the list follows the focused one

**Variants:** the wheel instead of the bar

**Last run:** 2026-12-16 · v0.1.0

- Step 1: pass · live — pictures of the real window in the dark and the light scheme
- Step 2: pass · live — presses and moves were sent to the window as the system sends them
- Step 3: pass · live
- Step 4: pass · live — at 640 by 400
- Step 5: pass · traced — a test sends the keys; not tried on the real window
- Experience: counts only — 5 steps, 6 inputs, 4 elements

## S-16: Find a command and run it

**Actor:** the person who uses Cronus on their own computer
**Verifies:** palette.md §palette.1, palette.md §palette.3, palette.md §palette.4, palette.md §palette.5, commands.md §commands.7, shell.md §shell.13
**Preconditions:** the window is open and the interface is in Russian

**Steps:**

1. Press `Ctrl+Shift+P` → expect: the palette opens with an empty field and lists the commands with their combinations, itself left out
2. Type `screen` → expect: `Во весь экран` alone, with `Toggle Full Screen` beside it
3. Press Escape, open the palette again, type `yfcnh` and press Enter → expect: the settings open and the palette is gone
4. Open the palette over the settings and type `zzz` → expect: it says that nothing was found
5. Press Escape → expect: the palette is gone and the settings are as they were
6. Open the palette from `View` of the main menu → expect: the menu is gone and the palette open

**Variants:** the light scheme; the smallest window; the Russian keyboard layout

**Last run:** 2026-12-17 · v0.1.0

- Step 1: pass · live — by the keys in the English and the Russian layout
- Step 2: pass · live — pictures in the dark and the light scheme
- Step 3: pass · live
- Step 4: pass · live
- Step 5: pass · live
- Step 6: pass · live
- Experience: counts only — 6 steps, 12 inputs, 4 elements
