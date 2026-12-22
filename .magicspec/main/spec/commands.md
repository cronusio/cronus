# commands — Commands

Depends on: —

## Purpose

The one list of what the person can ask of the product. Each command is declared once; the menu, the keyboard and the palette, and later the command line and plugins, read the declaration and add nothing of their own to it.

## Requirements

### commands.1 — One declaration

What the person can ask of the product from more than one place is a command and is declared once. Every place that offers it takes its title and its combination from the declaration and runs it as commands.6 states. No other list of titles or combinations of commands exists. A feature that is not built yet is not a command.

- Accept: after the title and the combination of one command are changed in its declaration alone, the entry of the menu shows both and the new combination runs the command
- Rev: 1 — C27

### commands.2 — What a command declares

A command declares its name (commands.3), its title in each language of the product, the words it is also found by or that it has none, its combination or that it has none, what it changes and what it reaches (commands.4), and what it does. A declaration that leaves one of these out is rejected at the earliest stage the stack offers; none is filled in by a guess.

- Accept: a declaration without one of the parts does not reach a running product; the list gives every part of each command back as it was declared
- Rev: 2 — C28

### commands.3 — Names

The name of a command is what it acts on and what it does, joined by a full stop, as in `settings.open`. Each half is made of the letters a to z, the digits 0 to 9 and the hyphen, begins with a letter and does not end with a hyphen. A name is the same in every language, belongs to one command and is not shown to the person in place of the title. Cronus declares `settings.open`, `project.add`, `app.exit`, `palette.open`, `settings.search` and `window.toggle-full-screen`.

- Accept: the six names are in the list of a started product; `Settings.open`, `settings`, `settings.open.now`, `settings.`, `1st.open` and `settings.open-` are refused as names
- Rev: 4 — C39
- Assumption: names may change freely until the first published release — if wrong: an old name goes on being answered beside the new one from now on

### commands.4 — What a command changes and reaches

A command declares the farthest that it changes: `nothing`, it only tells; `view`, what the window shows now; `kept`, something that stays after the command and can be set back; `final`, something that cannot be taken back, or the end of work that runs. It declares what it reaches: `device`, or `outside` when it sends anything off the device. Who offers or runs a command for the person can then decide by the declaration and not by its name.

- Accept: `settings.open`, `settings.search`, `project.search`, `palette.open`, `workspace.back`, `workspace.forward` and `window.toggle-full-screen` are declared `view`, `project.add` `kept` and `app.exit` `final`, all nine reach the `device`
- Rev: 6 — C71

### commands.5 — Joining the list

Commands join the list while the product runs, as a set with one owner, and Cronus itself brings its own in the same way as any other owner. A set joins whole or not at all. It is refused when a name is malformed, is in the list already or is twice in the set, or when a title is empty in one language or a word to find the command by is empty; the refusal names the command and what is wrong with it and, for a name that is taken, the owner that has it. A refused set leaves the list as it was.

A combination never costs the person a command. When a combination is taken already, cannot be read or is one that typing needs, the command joins without it, the earlier command keeps its own, and the log says which command lost which combination and why. Typing needs every combination without Ctrl and without Alt, except the keys F1 to F24, and every combination of an arrow key without Alt. Cronus brings no command that loses its combination.

- Accept: a set with one bad command adds none of its commands and the reason names that command; a command with a taken combination is in the list without one and runs by its name, and the earlier one is still reached by the combination; all commands of Cronus join and keep their combinations
- Rev: 3 — C71

### commands.6 — Running

A command is asked for by its name and does the same from wherever it was asked for. Asking for a name that is not in the list changes nothing, and the log holds one line with the name.

- Accept: each command of Cronus has the same effect from the menu and by its combination; an unknown name leaves the window as it was and writes one line
- Rev: 1 — C27

### commands.7 — Finding

Commands are found by a text, the same way wherever they are looked for. The text is split into words at its spaces and at `+`. A command is found when each word stands in its title in any language of the product, in one of the words it is also found by or in its name, or is one of the keys of its combination. Capitals and small letters are equal, and so are `ё` and `е`. A text without words finds every command.

What is found is ordered by how well it fits, and what fits equally by the order of the list:

1. the title in the language in use begins with the text
2. every word begins a word of that title
3. every word begins a word of the title in another language, of a word it is also found by or of the name, or is a key of the combination
4. a word stands inside another one

A command that fits by its title in the language in use says nothing more; one that fits only by something else tells by what, unless it is its combination, so that the person sees why it is there.

When nothing is found, the text is read once more as if its keys had been pressed in the other keyboard layout, Latin or Russian, and what that finds is the answer. A command not found in either way is not guessed at.

- Accept: with Russian in use `полн`, `screen`, `fullscr`, `window.tog`, `f11`, `экран во` and `gjky` each find `window.toggle-full-screen`, and all but `экран во` and `f11` tell by what; `нгыя` finds nothing; an empty text gives the whole list in its order; a command whose title begins with the text stands before one that has it inside a word
- Rev: 1 — C28
