# settings — Settings

Depends on: design, shell

## Purpose

The page where the person sets how Cronus looks and speaks, and the keeping of what they chose.

## Requirements

### settings.1 — Settings page

The settings page takes the place of the content area, under the heading `Settings`; the title strip and the status bar stay. It has a close button, and Escape closes it too. Opening it while it is open changes nothing.

- Accept: after it is opened the heading is shown in the content area; after it is closed by either way the content area is as before
- Rev: 1 — C1

### settings.2 — Appearance

The person chooses one of `System`, `Dark` and `Light`. The choice applies to the whole window at once. With `System` the window follows the appearance of the operating system, also when that changes while Cronus runs.

- Accept: each choice gives its appearance without a restart; with `System`, changing the appearance of the operating system changes the window
- Rev: 1 — C1
- Assumption: a new installation follows the system — if wrong: it starts dark

### settings.3 — Colour scheme

Under the appearance the schemes of design.6 are listed and the chosen one is marked. Choosing one applies it at once, in the variant the appearance calls for.

- Accept: each scheme can be chosen and changes the colours of the whole window without a restart
- Rev: 1 — C1

### settings.4 — Choices are kept

What the person chose is kept on the device and holds after a restart. What is stored carries the version of its form, so that a later form reads an earlier one. A missing or unreadable store, or a value that is not known, gives the default and a line in the log, and no error for the person. An interrupted save leaves either the earlier choices or the new ones, never a part of them.

- Accept: a choice holds after the program is closed and started again; with a damaged store the program starts with the defaults and the log says why
- Rev: 1 — C1

### settings.5 — Language

The settings page offers `System`, `English` and `Russian` for the interface and marks the chosen one. Each language is named in itself, so that a person finds their own whatever is in use. Choosing one applies it at once (language.2).

- Accept: each choice can be made and the texts of the window change at once; the chosen one is marked
- Rev: 1 — C3
