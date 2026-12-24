---
name: cronus-comments
description: Use when the comments left on parts of the running Cronus window (`cargo dev`, Ctrl+Alt+C) are to be carried out, or the queue of `cargo comments` is to be worked off or watched - "carry out the comments", "work off the queue", "watch the comments", in any language.
argument-hint: "[numbers | watch]"
---

# Carrying Out the Comments on the Interface

Each comment is one small change of its own: made, checked and answered before the next one begins. The person reads the answer in the window, at the part they pointed at.

Asked for: $ARGUMENTS

- Nothing: every open comment, the oldest first.
- Numbers: only those, in that order.
- `watch`: every open comment, then those that come later, as "Watching" below says.

## Before the First Change

1. `cargo comments` lists what is open or taken. With nothing open, say so and stop, unless watching.
2. `cargo comments show <number>` for each comment you are to carry out. Read them all first: two may speak of one part, or one may change what another asks.
3. A comment that is `taken` already may be in the hands of another session. Leave it and name it in the report. When the person says to go on with it, work on it without `take`, which refuses it.

## One Comment

1. **Take it**: `cargo comments take <number>`. If it is refused, somebody was faster: go to the next one.
2. **Find the part.** Open the picture with the Read tool. `Bounds` are in units of the window, so scale them by the width of the picture over the width of the window. `Source` is the line at the time of the comment; if the code has moved, search for the name in `Part`, then for those in `Inside`, the nearest first. `Look` is the theme, the scheme and the language it was seen in.
3. **Decide whether it can be carried out as written.** When it has two readings that look different, contradicts another comment or a rule of `CLAUDE.md`, or asks for something beyond the interface, change nothing. Leave it taken, keep the question for the chat, and go to the next one.
4. **Change it** by the rules of `CLAUDE.md`, as any other change. Sizes and spaces belong in `crates/cronus-desktop/src/style.ron`. If the same element stands in other places, keep them alike and say so in the answer. What else you notice goes into the report, not into the code.
5. **Check it** with the three commands under "Done" in `CLAUDE.md`. After a change of the developer tools or of the name of a part, run them with `--features cronus-desktop/devtools` too.
6. **Read the comment again** with `show`. If its state is `open`, the person has changed the words meanwhile and `done` would answer words you have not read: begin again at step 1.
7. **Answer it**: `cargo comments done <number> '<answer>'`. An answer cannot be corrected afterwards, so give it only once the checks pass.

The answer is one or two sentences in the language of the comment: what is different now, with the numbers, as the person sees it, without names from the code. For example:

> The picture now fills the whole 14×14 square and is centred, with corners rounded by 3 px. The same in the header of the side panel.

If a comment cannot be finished, undo only your own edits for it, leave it taken and say in the report what stopped you.

## The Window of the Person

- It is probably running. Do not close it: on Windows its program file is locked while it runs, so start no second build of the application over it.
- A block of `style.ron` is followed as soon as the file is saved. The named `values` that the code reads, and any change of code, are seen only after `cargo dev` is started again. Say in the report which of the two holds.
- The pictures show the projects of the person. They stay on the device.

## Watching

When no comment is open, run `cargo comments wait` in the background. It ends as soon as one is open; carry out what it lists, then start it again. Comments left taken with a question do not wake it, and one whose words the person changes becomes open and does.

## At the End

Report in the chat, then stop and wait for the reaction:

- each comment by its number, with what changed;
- the questions, each with the number of its comment and the reading you recommend;
- those left because another session has them;
- whether `cargo dev` must be started again, and what you have not seen in a window yourself.

Do not commit, push or `remove` a comment unless the person asks for it in the chat.
