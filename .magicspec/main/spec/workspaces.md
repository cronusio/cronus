# workspaces — Workspaces and their tabs

Depends on: commands, design, shell

## Purpose

The second layer of the interface. Inside the one window the person keeps a home workspace and a workspace for each project they work on or try out, and goes from one to another by its tab.

## Requirements

### workspaces.1 — Strip of tabs

A strip of tabs runs along the top of the content area, under the title strip and as wide as the window, in the ground colour and with a thin line under it; the person can put it at another edge (workspaces.8). It keeps 4 units of room at its left edge, before the first tab, at every place; the line under a row still runs to the edge. The tabs stand side by side with no line between or around them: the shown one is told by its shade alone, with its two corners away from the line rounded (design.10) and its foot on the line. They are in the colours of the theme, with their names in ordinary text (design.2). It holds, from the left: the tab of the home workspace, a tab for each open project in the order they were opened, and after the last one the button of the list (workspaces.6) and a button with a plus that adds a project (workspaces.4). What is under the strip belongs to the shown workspace. Pressing a tab shows its workspace. The settings of the application belong to no workspace and cover the strip while they are open.

- Accept: in a started product the strip begins where the title strip ends and holds the home tab and the button; with two projects both buttons stand right after the second tab; with the settings open the strip is not seen, and after them it is as before; the home tab starts 4 units in from the left edge of the strip at each of the four places
- Rev: 6 — C43

### workspaces.2 — Home workspace

The home workspace is always open and its tab is always the first. It shows a picture of a house and the name `Home`, has the button of three dots of the other tabs and a menu under it that holds only what the system allows, `Project settings` and the player (workspaces.3), cannot be closed, and does not scroll away with the others. A started product shows it.

- Accept: no way of closing a tab closes the home one; with more tabs than fit it is seen at every place of the scroll; the dots are seen under the pointer and open a menu without `Show in folder`, `Copy path` and `Close`
- Rev: 3 — C56
- Assumption: the tab is named `Home` in the language in use until the assistant that lives there has a name of its own — if wrong: the name of the assistant stands on the tab

### workspaces.3 — What a tab shows

The tab of a project shows its picture, its name 8 units after it, and a button with three dots, one above another, that opens the menu of the tab. It is a circle 20 units across, as far from the end of the tab as from its top and bottom, 6 units, and round also when the roundings are set to none. The button is seen while the pointer is over the tab, while its menu is open and while the keyboard is on it; the tab is as wide without it as with it. The picture is the one the person gave the project (workspaces.10), or else the one found in its folder (workspaces.19), or else the symbol of a folder, and is replaced by the sign of the project while it runs or is paused (workspaces.15). The name is the one the person gave the project (workspaces.18), or else the name of the folder; when the folders of two open projects have one name, a project without a given name adds the folder that holds it, as in `app — client`. A name too long for its tab ends with `…`, and runs along under the pointer (design.12). The tab of the shown workspace has the shade of what is chosen.

The menu holds, in this order: `Project settings`, which opens the settings of the project (workspaces.16); `Show in folder`, which shows the folder in the file manager of the system; `Copy path`; the player (workspaces.14) as two entries of the kind the others are, each with a symbol before its words: `Run`, which reads `Pause` while the project runs and `Resume` while it is paused and has a triangle or two bars, and `Stop`, with a square, which is dimmed and passed over by the keys while there is nothing to stop; a press on an entry does what it says to the project of the tab and closes the menu; and `Close`. Lines set apart the settings, the two folder entries, the player and the closing. The menu of a tab that is not shown opens without showing its workspace.

- Accept: the dots are seen only in the three cases, and the tabs do not move when they appear; two folders named `app` in `one` and `two` are told apart; exactly one tab has the shade of what is chosen; each entry that is not dimmed does what its name says to the project of its own tab; the player entries have their symbols and the words of the others, and the first changes its words and symbol with the state
- Rev: 9 — C69

### workspaces.4 — Adding a project

The command `project.add` asks for folders in the dialog of the operating system, where several can be chosen at once. Each becomes a project with a tab after the last one, and the last of them is shown. A folder that is open already is not opened twice: its tab is shown. Leaving the dialog changes nothing. When the settings are open they are left, so that the new tab is seen. Nothing is written into the folder, and the folder is not read.

- Accept: two folders chosen at once give two tabs, the second shown; the same folder chosen again adds none; a dialog that is left adds none; the folders are as they were
- Rev: 1 — C29

### workspaces.5 — Closing a project

Closing a tab from its menu takes the project out of the window and touches nothing on the device. When it was the shown one, the next tab is shown, or the one before it when there is none after, or the home one. Closing another tab leaves the shown one as it is.

- Accept: each of the three neighbours is shown in its case; the folder of a closed project is as it was and can be added again
- Rev: 3 — C38

### workspaces.6 — More tabs than fit

A tab is as wide as its name needs, between a least and a greatest width (design.3), and does not get narrower because there are many. Tabs that do not fit scroll between the home tab and the two buttons, by the wheel. The button with a chevron, there only while the tabs do not all fit, opens a list of all the open projects with the shown one marked; taking one shows it, and Escape or a press outside closes the list. The tab of the shown project comes into sight whenever another is shown and whenever the window changes its size.

- Accept: the button with the chevron is absent while every tab fits, also when one unit fewer would have hidden a tab, and appears when one does not; with 16 projects at 640 by 400 and at 1280 by 800 units the home tab and both buttons are whole, the shown tab is in sight, every project can be reached by the wheel and by the list, and the list lies between the strips of the window
- Rev: 3 — C36

### workspaces.7 — Keys and assistive technology

The keys are those of the component library. The tabs are one stop of the Tab key; on them the left and right arrows move to the neighbour and go around the ends, Home and End go to the first and the last, and Enter or Space shows the workspace. The button of the menu of the shown tab and the buttons after the tabs are the next stops. In an open menu or list the arrows move, Enter takes and Escape leaves. At a side (workspaces.8) the up and down arrows take the part of left and right. Opening the palette closes an open menu. Assistive technology reads the strip as a list of tabs with their names and which is the shown one; the button of a menu names its project, and the button of the list says what it opens.

- Accept: with the keyboard alone each workspace is shown, a project is closed and a project is added
- Rev: 4 — C35

### workspaces.8 — Place of the strip

The strip stands at the edge of the content area the person chose: top, bottom, left or right; until they choose, at the top. The choice applies at once and holds for the whole of Cronus.

- At the bottom the strip mirrors the top: right above the status bar with no line between them, and with one line between it and the workspace; the menus of the tabs and the list open upwards.
- At the left or the right it is a column between the title strip and the status bar, 200 units wide, with a line between it and the workspace. The tabs are those of the library, one under another: the home tab at the top, each as wide as the column, its name after the picture, and right after the last one the button that adds, as high and as wide as a tab, with its plus and its name where the picture and the name of a tab stand; the button of the list, when it is there, at its end. When the tabs do not fit they scroll up and down between the home tab and the buttons, with a bar (design.7). The up and down arrows take the part of left and right.

The menus of the tabs and the list stay between the title strip and the status bar at every place.

The place is the key `tabs` of the interface file (settings.7), one of `Top`, `Bottom`, `Left` and `Right`, and a choice in the appearance section of the settings (settings.6), a list of the four that opens from a field, as the language is chosen. The choice is kept (settings.4) and holds while the file names the place it named when the choice was made; a later change of the key in the file takes its turn.

- Accept: at the top and at the bottom no line lies between the strip and the strip of the window it stands at; each of the four places is reached by the settings and by the file without a restart; the one of the two that was changed last is in force, also after a restart; at each place and at the smallest size of the window the home tab, the plus and the shown tab are in sight, and an open menu lies between the strips
- Rev: 4 — C37
- Assumption: at a side the tabs keep their names — if wrong: the column can be narrowed to the pictures

### workspaces.9 — Projects are kept

The open projects, their order and the shown workspace are kept on the device, under the rules of settings.4, and are there again after a restart. A project whose folder is not found keeps its tab, which is dimmed and says so, because the folder may lie on a disk that comes back; it can be closed. What is kept holds paths, the names the projects were given for their tabs (workspaces.18) and the names of the pictures they were given (workspaces.10), and nothing of what the folders contain.

- Accept: after the program is closed and started again the same tabs stand in the same order with the same one shown; with one folder moved away its tab is dimmed and the others work; with a damaged store the program starts with the home workspace alone and the log says why; a picture that is named in the store with a name that leads out of the folder of the copies is not used
- Rev: 3 — C68

### workspaces.10 — A picture of one's own

On the page `General` of the settings of the project (workspaces.16) the person gives the project a picture from an image file with `Choose picture...`, or takes it back with `Remove picture`, which the page holds only while the project has a picture; the card shows the picture as it is now, and taking it back returns the picture found in the folder of the project (workspaces.19) or, without one, the folder on the tab and the letters in the head of the side panel. The files that are read are PNG, JPEG, GIF, WebP, BMP, ICO and SVG. The menu of a tab has no entry for it. The picture takes the place of the folder on the tab and of the letters in the head of the side panel (workspaces.11), whole and with its proportions; while the project runs or is paused, its sign takes the place of the picture on the tab as it takes the place of the folder (workspaces.15). The dialog of the system asks for one file. Cronus keeps a small copy of its own, no more than 128 pixels on a side and in the same proportions, beside the file that keeps the projects, so that the project folder is not touched and the file may be moved or deleted; a new choice replaces the copy, and taking the picture back removes it. The picture belongs to the folder and is kept while the project is closed, so that it is there when the folder is opened again. A file that cannot be read as a picture, one over 64 MB or over 16 384 pixels on a side, and a copy that cannot be written change nothing, and the person is told in a message. Where the system names no place for application data nothing is kept, and the page does not offer pictures.

- Accept: the menu of a tab has no entry for a picture; a picture chosen on the page is on the tab, in the head of the panel and on the card of that project and of no other, and after a restart, also when its file was moved or deleted; a new choice replaces the old picture and its copy; after it is taken back the folder and the letters are there and the copy is gone; a text file named as a picture and a picture over the limits change nothing and are reported; the picture of a closed project is there when it is opened again; the tab keeps its width and its name its place; the sign of a running project is shown over the picture; the settings of the home workspace offer no picture
- Rev: 3 — C69
- Assumption: an image file is enough — if wrong: a set of ready symbols is offered beside it
- Assumption: the list of all the tabs shows names only, so the picture is not there — if wrong: it joins the list

### workspaces.11 — Side panel of a workspace

Every workspace, the home one included, is a side panel and, beside it, the place where the open feature of the workspace is shown. The panel is the one the settings have: the same width, limits and dragged edge (settings.8), one width for both, at the side chosen for the panels of a project (settings.10), and a thin line on the edge that faces the content. Where the strip of tabs stands at a side, its column is not counted as room. The panel begins with what the workspace is, over a thin line: a picture 32 units across with the roundings of a control, the name of the project as on its tab (workspaces.3) in semibold ordinary text, and under it the path of its folder, 10 units high, in text faint and the ordinary type. Both are cut as design.12 says. The picture shows the first letters of the first two words of the name, or the first two letters of a single word, on a colour that goes with those letters, the same at every start; this is the avatar of the component library, whose colours are its own and keep the contrast of design.4. The home workspace is a project of the system and has the same panel: its picture is a house on the shade of a control, its name is `Home` and its second line says `System project`, in the same text as the path. What a project has the home workspace has too, less of it where the system forbids; nothing is forbidden yet. Under what the workspace is stands its search (workspaces.12).

- Accept: the panel names the project whose tab is shown and changes with it; the home workspace has the same panel with the house, `Home` and `System project`; at each of the four places of the strip and at 640 by 400 and 1280 by 800 units the panel and the content fill the workspace, the content is at least 200 units wide and a long name and path push nothing; a width dragged here is the width in the settings; the panel stands at the left or the right as the settings say; the line under the name is 10 units high and of the ordinary type for a folder and for the system project
- Rev: 4 — C60
- Assumption: the second line is the path — if wrong: a line the person writes about the project stands there

### workspaces.12 — Search in a workspace

Under what the workspace is, between lines of the panel's own padding, stands a button in the look of the one in the settings: the sign of a search, the word `Search`, and at its end the keys of the command `project.search`, `Ctrl+Shift+J`, on caps while the pointer is over it (design.15). Assistive technology reads it as `Search project`. Pressing it, Enter or Space on it, or the command opens the palette over the main view, looking in what the workspace holds (palette.1); the settings are left for it. The workspace holds nothing to find yet, so the palette says `Nothing found` to every text, and the words `Type what to find in the project` stand in its empty field. The button and the palette are the same for the home workspace.

- Accept: the button stands under the line of the panel's head, as wide as the panel less its padding and 32 units high; pressing it, the keys and the command each open the palette of the project, and Escape closes it with the keyboard back on the button; from the settings the keys leave them; the caps are there only under the pointer; in Russian the word on the button is not cut at 264 units
- Rev: 1 — C46
- Assumption: the keys are those of the sketch — if wrong: another combination in the declaration of the command

### workspaces.13 — Features in the side panel

Under the search the panel lists what the workspace leads to, one under another: `Dashboard`, `Chat`, `Kanban` and `Schedule`, each with a symbol before its name, in this order until the person changes it (workspaces.21). An entry is as high as an entry of the settings (design.3), has no shade at rest, the shade of what the pointer is on under the pointer, and the shade of what is chosen while its feature is open (design.11). `Dashboard` is open when a window opens. Pressing an entry, or Enter or Space on it, opens its feature; the place beside the panel then shows its name as a heading and `This section is not built yet.`, for nothing stands behind the entries yet. The choice is one for the window and holds when another workspace is shown. The search stays in sight while the entries scroll when they do not fit, with a bar (design.7). The entries are stops of the Tab key after the search; assistive technology reads them as a list of tabs with the open one marked.

- Accept: four entries stand in their order under the search; pressing each opens its heading; with the keyboard alone each is reached and opened; at 640 by 330 units the last entry is reached by the bar while the search stays; the shades are those of design.11 in both variants
- Rev: 2 — C73
- Assumption: the four are the first features that Cronus brings, shown before they work so that the person can judge the panel — if wrong: the list is the one that plugins make

### workspaces.14 — The foot of the side panel

The panel ends in a foot that is pinned to its bottom and stays while the entries scroll. A line separates it from them. At its start stand two buttons with only a symbol: the settings of the project, which opens them (workspaces.16), is shaded as under the pointer while they are open (design.11), and help, a question mark in a circle. At its end stand two buttons in a frame with the shade of a control and a line, as on a player: the first runs and pauses, the second stops. The first shows the symbol of what its next press does: a triangle while the workspace is stopped or paused, two bars while it runs. Pressing it runs a stopped workspace, pauses a running one and runs a paused one again; pressing the second ends the work of a running or paused workspace for good, so that the next press of the first runs it anew. While there is nothing to stop, the second is dimmed, does nothing and is passed over by the Tab key. Every button says what it does in a tip when the pointer rests on it (design.13): `Run`, `Pause`, `Resume`, `Stop`. Each workspace, the home one included, keeps its own state, which starts stopped. Nothing runs yet; the buttons only say what the person asked for. The foot is the same for the home workspace. The buttons are stops of the Tab key after the entries, and assistive technology reads the two as a group.

- Accept: the foot ends at the bottom of the panel at the four places of the tabs and at 640 by 400 and 1280 by 800 units, holds the same space above and below its buttons and at both ends, and does not move while the entries scroll; the first button runs, pauses and runs again; the second stops a running and a paused workspace and does nothing while stopped; the state of one workspace does not change another's; with the keyboard alone each active button is reached; the tips are shown in both variants; the help button is a circle with a question mark in it, as thin in line as the symbol of the settings beside it; the settings button is shaded with the pointer elsewhere while the settings of the project are open and not after they are closed
- Rev: 4 — C66
- Assumption: the buttons are a look only, so that the person can judge where they stand and how they are used — if wrong: the buttons are those of what the project runs, once that exists

### workspaces.15 — The sign of a tab

While a workspace was last asked to run, its tab shows a triangle in place of its picture; while it was asked to pause, two bars; while it is stopped the picture stands. The sign has the room of the picture, so the name does not move, has the colour of the text of its tab and says `Running` or `Paused` in a tip when the pointer rests on it and to assistive technology. The tab of the home workspace does the same with its house, and its three dots stay where they were. Nothing runs yet, so the sign shows only what the buttons of the player were last pressed to say (workspaces.14).

- Accept: pressing run puts the sign in place of the picture of the shown tab and of no other, with the name where it was and the tab as wide; pause changes it and stop brings the picture back; the home tab has its own, with its name and its dots where they were and the tab as wide; the entries of the menu of a tab change the project of that tab, shown or not
- Rev: 4 — C59
- Assumption: a sign for waiting on the person is added when there is something to wait for — if wrong: it joins here

### workspaces.16 — The settings of a project

`Project settings`, in the foot of the panel and in the menu of a tab, opens a page like the settings of the application, but set in the place for content, beside the side panel of the project, which stays: the project is shown if it was not, and the page takes the place of its feature. The page has a panel of its own beside the panel of the project, starting at the same width and keeping a width of its own after that, which is kept while the window is open, and, as wide as is left, the page of the open section. The dragged edge of either moves its own panel and no other, for the edge of the inner panel stands where the outer one ends, and with one width for both the two would chase each other. The panel stands at the left, whatever side the panel of the project is at, and the page lies between the two. It begins with `Back to project` and, under it, a button in the look of the one in the settings, `Search settings`, which opens the palette over the page, looking in the sections of the settings of the project (palette.1); it holds one section, `General`, whose page holds, for a project, the card of its name (workspaces.18) and under it the card of its picture (workspaces.10), and for the home workspace says that it is not built yet, for that has nothing to set yet. The page is no wider than the pages of the settings of the application, and one taller than its place scrolls with a visible scrollbar. The search of the project, in the panel of the project, stays as it is, for what the project holds. `Back to project`, Escape and a second press on the button of the foot close the settings, and the feature that was open shows again. The settings are open or shut for each workspace, the home one included, and stay while another is shown. While the settings of the application are open they cover this page, as they cover the rest.

- Accept: the foot and the menu each open the settings of their project; the panel of the project stays, the panel of the settings stands beside it at the same width at first, and the page fills the rest to the edge of the place and to the foot; the settings of one workspace do not show on another and are there again when it is shown; `Back to project`, Escape and a second press on the button of the foot close them; dragging the edge of the new panel changes its width and not that of the panel of the project, and dragging the edge of the panel of the project changes its width and not the other's, with no jerk while the pointer moves; with the panel of the project at the right the panel of the settings stands at the left edge and the page between; the search button stands under `Back to project`, opens the palette of the settings of the project with the section in it, and Escape closes the palette and nothing else; the page of a project holds the cards of its name and its picture, stays inside its place in the smallest window and scrolls there, and the page of the home workspace says that it is not built
- Rev: 6 — C68
- Assumption: the one section `General` stands for the sections that projects will have, among them one for plugins that can only be switched off and updated — if wrong: the sections are those that are decided with the user

### workspaces.17 — Moving a tab

The tab of a project is taken with the pointer and carried along the strip; the home tab is not taken. While it is carried, a copy of the tab, with its name, follows the pointer, a little off the strip towards the content, so that the strip and the line on it stay in sight. Over another tab of a project the pointer is nearer one of the two ends of the tab, its start and its end, at a side its top and its bottom, and a line of the accent colour, 2 units thick, lies along that end: the carried tab will stand there. Over the carried tab itself, and where letting go would leave the order as it is, no line is seen. Letting go puts the carried tab where the line is and the tabs between move over by one; letting go anywhere else, over the home tab and the buttons among them, changes nothing, and nothing is put before the home tab. Each project goes with its tab, with what it is doing and with the settings it has open, and the shown workspace stays the shown one, wherever its tab has gone. The order is kept as workspaces.9 says. A press that moves less than a few units is a press on a tab and shows its workspace, as before; the dots of a tab and the menu they open work as before.

- Accept: carrying the first of three tabs over the end half of the second shows the line at the end of the second, and letting go makes the order second, first, third; carrying the last over the start half of the first shows the line at the start of the first and letting go puts it first, after the home tab; over the halves that would leave the order as it is, the line is not seen and letting go changes nothing; letting go over the home tab, over a button and over nothing changes nothing, and the home tab cannot be taken; the shown workspace, its state and its settings stay with their project after the move, whether the carried tab was shown or another was; at each of the four places of the strip the line lies along the end the pointer is nearer; the order is there again after the program starts anew; a press without a move shows the workspace
- Rev: 1 — C65
- Assumption: the row does not scroll by itself while a tab is carried, and the keyboard has no way to move a tab yet — if wrong: both are added

### workspaces.18 — A name of one's own on the tab

On the page `General` of the settings of the project (workspaces.16) the card `Name on the tab` holds a field with the name the tab shows now. What the person writes there becomes the name of the project where Cronus names it, on its tab, in the head of the side panel (workspaces.11), whose letters follow it, and in the list of the tabs; the folder and everything in it keep their names, and the path under the name says which folder it is. The name is taken when the person is done with it, by Enter, by leaving the field, by closing the settings or by going to another project, and not while it is being typed; going to another window is not the end of it. Escape gives up what was typed and has not been taken, and only a second Escape closes the settings. The room before and after the words is left out. Blank words, or the name the project has without a given one, take the given name back, as does the button `Use the name of the folder`, which the card holds only while there is a given name. A given name stands as it was written, also when another project has it. It belongs to the folder and is kept while the project is closed, as its picture is.

- Accept: while a name is being typed the tab stays as it was; after each of the ways to be done the name is on the tab and in the head of the panel of its own project and of no other, and the folder on the disk has its old name; a name half written when another window is taken is not on the tab; after Escape the field holds the name of the tab and the settings are open, and after another they are closed; blank words, the name of the folder and the button each bring back the name of the folder, and the button is gone; one of two projects whose folders have one name can be called by that name alone; the name is there after a restart and when a closed project is opened again; the Tab key goes from the section to the field, to its button and to the card of the picture; the home workspace has no such field
- Rev: 1 — C68
- Assumption: two projects may have one name on their tabs, for the person chose it and the path tells them apart — if wrong: the second adds the folder that holds it

### workspaces.19 — The picture a project brings with it

A project the person gave no picture is shown with the icon or the logo that lies in its folder, wherever a given picture would be: on its tab, in the head of the side panel and on the card of the settings, which says under its note where the file lies. It is looked for on this computer only, when the program starts, when a project is opened and when its settings are opened, while the window goes on working; nothing is written into the folder, nothing of what is found is kept, and nothing is asked over the network. The search goes from the folder of the project down four levels, and what lies nearer the top wins. In one level the name of the file decides: an icon, then a logo, then the large pictures of a site for the screens of telephones, then its favicon; the words of the name of the project and a size may stand in the name, and any other word means that the file is the picture of something else. Not looked into are hidden folders, but for `.github` and `.idea`, folders of what was built, downloaded or is there for tests and examples, a project inside the project, which has a `.git` of its own, and links, which may lead to another computer. The top of a disk is not a project. A file that cannot be read, is smaller than 16 pixels on a side, more than twice as long as it is short or of one colour all over gives way to the next. A mark in black, grey or white with nothing around it is not shown on a ground that hides it, and the folder and the letters stay there until another theme shows it.

- Accept: a project with an icon in its folder has it on the tab, in the head of the panel and on the card, which names the file, as soon as it is opened and after a restart, and `Remove picture` is not there; another project keeps the folder and the letters; a given picture takes the place of the found one and gives it back; an icon that is put into the folder or taken out of it is seen when the settings of the project are opened; of two files the one nearer the top wins, and in one level the better name; pictures in a folder of what was downloaded, in a project inside and behind a link are not taken; an empty file, a dot, a line of text and a plain square give way to the next; a black mark is shown in the light variant and not in the dark one; the folder of the project is as it was
- Rev: 1 — C69
- Assumption: a person who does not like the found picture chooses another; there is no way back to the letters — if wrong: the card gets a switch

### workspaces.20 — Dropping a folder on the strip

A folder that is carried from another program, such as the file manager of the system, and let go over the strip becomes a project there. While it is carried over the strip, a line of the accent colour, as that of a tab that is moved (workspaces.17), shows where its tab will stand: over the tab of a project at the end the pointer is nearer, over the home tab right after it, and over the buttons and the empty rest of the strip after the last tab. Several folders let go at once stand one after another in the order they were carried, and the last of them is shown. A folder that is open already is not opened twice and stays where it is; it is only shown. Files are left out, for a project is a folder: when nothing but files is carried, no line is seen and letting go changes nothing. Letting go anywhere else in the window changes nothing. Nothing is written into the folder, nor is it moved or copied.

- Accept: a folder let go over the start half of the second of two tabs stands between them and is shown, and the line was there; let go over the home tab it stands first, and over the button that adds and the empty rest last; the same holds at each of the four places of the strip; two folders at once stand side by side in their order; an open one is shown and the order stays; a file shows no line and changes nothing, and beside a folder it is left out; a folder carried away or let go outside the strip opens nothing; the folder is as it was
- Rev: 1 — C72
- Assumption: only the strip takes a folder, not the whole window, since the place for content will take files for the features to come — if wrong: the empty home workspace takes them too

### workspaces.21 — Moving an entry of the side panel

An entry of the side panel is either fastened to its place or can be moved. `Dashboard` and `Chat` are fastened: they cannot be taken, and nothing takes their places. `Kanban` and `Schedule` are taken with the pointer and carried along the panel. While an entry is carried, a copy of it, with its name, follows the pointer beside the panel, over the content, so that the entries and the line stay in sight. Over an entry that can be moved a line of the accent colour, 2 units thick, lies in the gap at the end the pointer is nearer, its top or its bottom: the carried entry will stand there. Where letting go would leave the order as it is, and over a fastened entry, no line is seen. Letting go puts the entry where the line is; letting go anywhere else changes nothing. The feature that is open stays open, and carrying an entry does not open it. The order is one for all workspaces and is kept (settings.4). The Tab key follows it.

- Accept: `Kanban` carried over the lower half of `Schedule` shows the line under it, and letting go puts it last; carried back over the upper half it stands before it again; `Dashboard` and `Chat` cannot be taken, and nothing is let go over them; letting go over the search and over the content changes nothing; the copy stands beside the panel at the left and at the right; the order is the same in every workspace and after a restart; the Tab key goes through the entries from the top; a press without a move opens the feature
- Rev: 1 — C73
- Assumption: one order for all workspaces, as the open feature is one for the window — if wrong: each project keeps its own
- Assumption: which entries are fastened is a choice for the trial, made by the user — if wrong: every feature says it for itself once features are plugins
