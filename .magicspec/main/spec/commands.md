# commands — Commands

Depends on: —

## Purpose

The one list of what the person can ask of the product. Each command is declared once; the menu, the keyboard, the palette and the command line, and later plugins, read the declaration and add nothing of their own to it.

## Requirements

### commands.1 — One declaration

What the person can ask of the product from more than one place is a command and is declared once. Every place that offers it takes its title and its combination from the declaration and runs it as commands.6 states. No other list of titles or combinations of commands exists. A feature that is not built yet is not a command.

- Accept: after the title and the combination of one command are changed in its declaration alone, the entry of the menu shows both and the new combination runs the command
- Rev: 1 — C27

### commands.2 — What a command declares

A command declares its name (commands.3), its title in each language of the product, the words it is also found by or that it has none, its combination or that it has none, what it has to be told (commands.8) or that it is nothing, what it changes and what it reaches (commands.4), and what it does. A declaration that leaves one of these out is rejected at the earliest stage the stack offers; none is filled in by a guess.

- Accept: a declaration without one of the parts does not reach a running product; the list gives every part of each command back as it was declared
- Rev: 3 — C78

### commands.3 — Names

The name of a command is what it acts on and what it does, joined by a full stop, as in `settings.open`. Each half is made of the letters a to z, the digits 0 to 9 and the hyphen, begins with a letter and does not end with a hyphen. A name is the same in every language, belongs to one command and is not shown to the person in place of the title. Cronus declares `settings.open`, `project.add`, `app.exit`, `palette.open`, `settings.search`, `window.toggle-full-screen`, `theme.choose`, `color-scheme.choose`, `language.choose`, `help.documentation`, `help.whats-new`, `help.report-problem`, `help.check-updates`, `project.list` and `project.close` among others.

- Accept: the names are in the list, the last two in that of the command line alone; `Settings.open`, `settings`, `settings.open.now`, `settings.`, `1st.open` and `settings.open-` are refused as names
- Rev: 6 — C81
- Assumption: names may change freely until the first published release — if wrong: an old name goes on being answered beside the new one from now on

### commands.4 — What a command changes and reaches

A command declares the farthest that it changes: `nothing`, it only tells; `view`, what the window shows now; `kept`, something that stays after the command and can be set back; `final`, something that cannot be taken back, or the end of work that runs. It declares what it reaches: `device`, or `outside` when it sends anything off the device. Who offers or runs a command for the person can then decide by the declaration and not by its name.

- Accept: `settings.open`, `settings.search`, `project.search`, `palette.open`, `workspace.back`, `workspace.forward` and `window.toggle-full-screen` are declared `view`, `project.add`, `project.create`, `project.close`, `theme.choose`, `color-scheme.choose` and `language.choose` `kept`, `app.exit` `final` and `project.list` `nothing`, and all of these reach the `device`; the four commands of `help` are declared `view` and reach `outside`
- Rev: 9 — C81

### commands.5 — Joining the list

Commands join the list while the product runs, as a set with one owner, and Cronus itself brings its own in the same way as any other owner. A set joins whole or not at all. It is refused when a name is malformed, is in the list already or is twice in the set, or when a title is empty in one language, a word to find the command by is empty or a value cannot be used (commands.8); the refusal names the command and what is wrong with it and, for a name that is taken, the owner that has it. A refused set leaves the list as it was.

A combination never costs the person a command. When a combination is taken already, cannot be read or is one that typing needs, the command joins without it, the earlier command keeps its own, and the log says which command lost which combination and why. Typing needs every combination without Ctrl and without Alt, except the keys F1 to F24, and every combination of an arrow key without Alt. Cronus brings no command that loses its combination.

- Accept: a set with one bad command adds none of its commands and the reason names that command; a command with a taken combination is in the list without one and runs by its name, and the earlier one is still reached by the combination; all commands of Cronus join and keep their combinations
- Rev: 4 — C78

### commands.6 — Running

A command is asked for by its name and does the same from wherever it was asked for. Asking for a name that is not in the list changes nothing, and the log holds one line with the name.

- Accept: each command of Cronus has the same effect from the menu and by its combination; an unknown name leaves the window as it was and writes one line
- Rev: 1 — C27

### commands.7 — Finding

Commands are found by a text, the same way wherever they are looked for. The text is split into words at its spaces and at `+`. A command is found when each word stands in its title in any language of the product, in one of the words it is also found by, in the title of one of its values or in its name, or is one of the keys of its combination. Capitals and small letters are equal, and so are `ё` and `е`. A text without words finds every command.

What is found is ordered by how well it fits, and what fits equally by the order of the list:

1. the title in the language in use begins with the text
2. every word begins a word of that title
3. every word begins a word of the title in another language, of a word it is also found by, of the title of a value or of the name, or is a key of the combination
4. a word stands inside another one

A command that fits by its title in the language in use says nothing more; one that fits only by something else tells by what, unless it is its combination, so that the person sees why it is there.

When nothing is found, the text is read once more as if its keys had been pressed in the other keyboard layout, Latin or Russian, and what that finds is the answer. A command not found in either way is not guessed at.

- Accept: with Russian in use `полн`, `screen`, `fullscr`, `window.tog`, `f11`, `экран во` and `gjky` each find `window.toggle-full-screen`, and all but `экран во` and `f11` tell by what; `нгыя` finds nothing; `nord` finds `theme.choose` and tells it by `Nord`; an empty text gives the whole list in its order; a command whose title begins with the text stands before one that has it inside a word
- Rev: 2 — C78

### commands.8 — What a command has to be told

A command does its work as it is, or has to be told one of its values, or a folder. The values stand in its declaration in the order they are offered, each with a code, which is written like a half of a name (commands.3), is the same in every language and is what a program asks for, and with a title in each language, which is what a person reads. A set with a command that has no value to offer, a malformed code, a code twice or a value without a title in one language is refused. Asking for a command without a value asks the person for it in the way of the place it was asked from: the palette offers the values (palette.7), a command that takes a folder opens the dialog of the system, and the command line says what may be told. A value that the command does not have changes nothing, and the log holds one line with it.

`theme.choose` takes the themes, `color-scheme.choose` the colour schemes and `language.choose` the languages, each with the choices of the settings and the codes of the kept file. Choosing from any place is the same choice, kept and shown on the page of the settings.

- Accept: each value of the three commands puts the choice in force and keeps it; the page of the settings shows it; an unknown value leaves everything as it was and writes one line; each malformed set is refused with the name of the command and the value
- Rev: 1 — C78

### commands.9 — The command line

The program `cronus` asks for a command by the two halves of its name as two words, and what the command has to be told as a third: `cronus theme choose nord`, `cronus project add .`. It needs no window. It offers what can be done without one: `project.add`, `project.list`, `project.close`, `theme.choose`, `color-scheme.choose` and `language.choose`; for any other command of the list it says that the command works only in the window.

- `project add` takes a folder written in any way, opens it after the others and makes it the shown one; one that is open already, however it is written, is not opened twice; what is not a folder is refused.
- `project list` writes the folders of the open projects, one on a line, in the order of their tabs, and nothing else.
- `project close` takes the folder out of the open projects, also when it is gone from the disk, and leaves the folder as it is.
- `cronus`, `cronus help` and `--help` show what can be asked for, and `--version` the version. After a command `--help` shows that one.

What was asked for goes to the standard output, everything else to the standard error. The program ends with 0 when it is done, 1 when it was understood and could not be done, and 2 when it cannot be asked for like this; then nothing was tried, and it says what can be asked for, or offers the commands that the words find (commands.7). It speaks the language chosen for Cronus. A kept file that cannot be read is left as it is, and nothing is changed.

- Accept: each command does what this unit says and the kept files hold the rest as it was; each wrong line gives its number and its words and nothing on the standard output; a damaged file is the same byte for byte afterwards
- Rev: 1 — C79
- Assumption: what a command has to be told is a word of its own and not a flag — if wrong: `--theme nord` is read beside it

### commands.10 — Programs that run at the same time

The window and the command line change the same kept choices and the same kept projects. A running window takes up within a second what another program changed: the choices are put in force, a project opened there gets its tab and is shown when it was opened to be shown, and a project closed there loses its tab, with the menu of a tab that is open going first. Which workspace is shown is otherwise the matter of each window. No program writes over what another one changed since: what each changed holds, and when both changed the same choice, the later one. A file that goes away or cannot be read while a window runs changes nothing in it.

- Accept: with a window open, each command of the command line that changes something is seen in it within a second; a project opened from the command line and one closed in the window at the same moment both hold; several programs that write at once lose nothing
- Rev: 1 — C79
