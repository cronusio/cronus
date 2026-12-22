# palette — Command palette

Depends on: commands, design, shell

## Purpose

The quickest way to anything Cronus can do: the person presses one combination, types part of what they want in the language that comes to mind and presses Enter. It shows the list of commands and adds nothing of its own to it.

## Requirements

### palette.1 — Opening and closing

The command `palette.open` opens the palette over whatever the content area shows, with an empty field that has the keyboard; an open menu, list or panel closes first. It looks in the commands, or, when the command `settings.search` opens it (settings.9), in the settings, or, when the command `project.search-settings` opens it (workspaces.16), in the sections of the settings of the shown project, or, when the command `project.search` opens it (workspaces.12), in what the shown workspace holds, which is nothing yet, or, when a command that takes a value is asked for without one, in its values (palette.7). Asking for the one that is open closes it, and asking for the other one opens that, with an empty field. Escape or a press outside closes it and does nothing else, whatever the field holds. When it closes, the keyboard goes back to what had it before.

- Accept: the palette opens from the main view, from the settings and with the main menu open; after each way of closing, the control that had the keyboard has it again and the content area is as it was; asking for each palette while another is open swaps them
- Rev: 5 — C78

### palette.2 — Place and look

The palette is a panel of the colour popup with a thin line around it, in the middle of the width of the window. Its top stands an eighth of the height of the content area under the title strip and stays there while the list grows and shrinks. At the top is the field, with the sign of a search before the text and, while it is empty, the words `Type a command`, or `Type a setting` in the settings; a thin line parts it from the list. A row holds the title of a command at its left and its combination, in text secondary, at its right. What a command was found by, where commands.7 tells it, stands beside the title in text secondary. In the settings a row holds a name, and a card has its section beside it in the same way. What lies behind is not dimmed.

- Accept: at 640 by 400 and at 1280 by 800 units the palette lies between the two strips and inside both sides of the window; its top does not move while a text is typed; a title too long for its row ends with `…` and its combination stays whole; pictures in both variants show the panel apart from the page behind it
- Rev: 2 — C39

### palette.3 — What is listed

With an empty field the palette lists every command of the list in its order; while a text is typed, those it finds, in the order of commands.7. The command that opens the palette is left out, because it would only close it. Features that do not exist are not commands and are not listed. A command that joins while the palette is open is shown. In the settings it lists their sections and cards instead (settings.9), in the settings of a project their sections (workspaces.16), and for a command that takes a value its values (palette.7).

- Accept: the rows of an opened palette are the commands of the list without `palette.open`; the placeholder entries of the main menu are not among them; a command registered in a test is found at once by its title
- Rev: 4 — C78

### palette.4 — Choosing

One row is always chosen while there is any: the first one after the palette opens, or the value in force where values are listed, and after every change of the text. The up and down arrows move the choice and go around the ends, the pointer chooses the row it moves onto, and a list that scrolls keeps the chosen row in sight (design.7). Enter or a press on a row closes the palette, gives the keyboard back and then runs the command (commands.6), so that a command finds the window as it was. Every other key goes to the field. The shortcuts of the window work as they do without the palette and close it.

- Accept: `Ctrl+Shift+P`, `sett` and Enter open the settings and the keyboard is in them; the arrows reach every row both ways; `Ctrl+,` in an open palette opens the settings and leaves no palette behind
- Rev: 2 — C78

### palette.5 — Nothing found

When no command is found, the place of the list says `Nothing found` in text secondary. Enter then does nothing and the palette stays open with its text.

- Accept: `zzz` shows the words and no row, and Enter leaves the palette and the window as they were; after the text is deleted every command is back
- Rev: 1 — C28

### palette.6 — Assistive technology

The field has the name `Command palette` and the list the role of a list to choose from. Each row gives its title and its combination and says whether it is chosen. That nothing was found is given too.

- Accept: the description that assistive technology reads from the open palette holds the field with its name, each row with its title and combination, and the chosen one marked
- Rev: 1 — C28

### palette.7 — The values of a command

Asked for a command that takes one of its values (commands.8), from its rows or from any other place, the palette lists the values in their order, found by their titles in any language as commands are. The empty field says the title of the command, which is also the name of the palette for assistive technology. The value in force has a check at the end of its row, is the one chosen at first and is read as in use, so that Enter pressed at once changes nothing. Choosing a value closes the palette and tells it to the command; leaving changes nothing.

- Accept: with `Nord` in force the palette of `theme.choose` opens with `Nord` checked and chosen, Enter leaves it in force, and the arrow down and Enter choose the next one; Escape leaves the one in force
- Rev: 1 — C78
