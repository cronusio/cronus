# comments — Comments on the parts of the window

Depends on: commands, design, shell

## Purpose

The person who judges the interface by using it says what should change on the spot, by pointing at it, and whoever changes the interface, an AI agent above all, takes the comments one by one, knows for each which part is meant, where it is written and how it looked, and answers. It is a tool for making Cronus: a released program does not hold it.

## Requirements

### comments.1 — Pointing at a part

The development build has a button with a speech bubble in the title strip, left of the settings, and the command `devtools.comment`, `Ctrl+Alt+C`; either begins the mode and ends it, and the button is shaded while it lasts. In the mode the part under the pointer has a shade and an edge in the accent colour and beside it a label with its name, its source file and its line. The wheel goes to the part around it and back. Presses, the wheel and moves of the pointer reach nothing under the tool, not even the window buttons; an open menu, dialog or palette stays open when the mode begins, so that it can be commented too. Escape, with no form open, ends the mode. The tip of the button says how many comments wait.

- Accept: the shade lies over the part under the pointer, over the one around it after a turn of the wheel and over the inner one after a turn back; a press on a button in the mode does not do what the button does; a menu, a dialog and the palette that were open are commented; the mode ends by the button, by the keys and by Escape, and the keyboard is where it was; a build without the feature has neither the button nor the command
- Rev: 1 — C82

### comments.2 — Writing a comment

A press on a part opens a form beside it, inside the content area, with the name of the part, a field of several lines that has the keyboard, and the buttons `Cancel` and `Send`. Enter sends and Shift and Enter begins a new line; a comment without words is not sent. Sending puts the comment into the queue, closes the form and leaves the mode on for the next one. Escape and `Cancel` leave the form and drop what was written; a press beside the form does so only while nothing is written. When the queue cannot be written, the form stays with its words and says so. The Tab key goes round inside the form.

- Accept: a comment of two lines is in the queue as written; a press beside a form with words in it loses nothing; a queue that cannot be written leaves the form; at 640 by 400 the form lies between the strips wherever its part is
- Rev: 1 — C82

### comments.3 — The queue

The comments stand in one file on the device, the oldest first, and are never sent anywhere. Each has a number that is never given to another one, its words, its state, `open`, `taken` or `done`, its answer once it is done, and what it is about: the name of the part and of those around it, the source file and the line, the place and size of the part, the size of the window, the theme, the colour scheme and the language. Beside the file lies a picture of the window for each comment, taken at the press, with the shade over the part and before the form covers anything. The window and the commands change the file at the same time without losing anything (commands.10), and a file that cannot be read is not written over.

- Accept: a comment and its picture are found by whoever is told of the comment; the number of a removed comment is not given again; two writers at once lose nothing; a damaged file stays as it is
- Rev: 1 — C82

### comments.4 — The answer in the window

In the mode each comment whose part is in sight has its number at the corner of the part: on the accent colour while it is open, in an edge while it is taken, and a check once it is done; those of one part stand side by side. The window follows the queue within a second. Pressing a number opens the form with the words, the state and the answer: sending other words opens the comment again, and `Remove` drops it with its picture. A part is found again by its name, so that a comment stays with it when it moves or its line changes; a comment on a text that has changed stands at what the text stood in.

- Accept: an answer given while the window runs is seen at the number and in the form; other words make the comment open again without its answer; a comment on a text whose words were changed is still in sight
- Rev: 1 — C82

### comments.5 — Working the queue off

The commands of the queue stand on the command line of the project. Without a word they list the comments that are open or taken, `list all` the done ones too, `show` all that is known of one, with the place of its picture, `take` says that somebody works on one, `done` gives its answer, `remove` drops one, and `wait` ends as soon as one is open, so that an agent that runs it in the background is woken by the next comment. What was done goes to the standard output and what was wrong to the error output; the program ends with 0, with 1 when the thing asked for cannot be done and with 2 when the line is not understood. `take` refuses a comment that is taken or done already, so that two agents do not begin the same one.

- Accept: each command does what this unit says on a temporary queue; `wait` ends within a second after a comment comes; the outcome is told by the number the program ends with
- Rev: 1 — C82
- Assumption: a file and commands are enough for an agent, and no server for the protocol of agents is needed — if wrong: such a server stands over the same library
