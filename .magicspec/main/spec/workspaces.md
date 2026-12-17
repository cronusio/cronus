# workspaces — Workspaces and their tabs

Depends on: commands, design, shell

## Purpose

The second layer of the interface. Inside the one window the person keeps a home workspace and a workspace for each project they work on or try out, and goes from one to another by its tab.

## Requirements

### workspaces.1 — Strip of tabs

A strip of tabs runs along the top of the content area, under the title strip and as wide as the window, in the ground colour and with a thin line under it; the person can put it at another edge (workspaces.8). The tabs stand side by side with no line between or around them: the shown one is told by its shade alone, with its two corners away from the line rounded (design.10) and its foot on the line. They are in the colours of the theme, with their names in ordinary text (design.2). It holds, from the left: the tab of the home workspace, a tab for each open project in the order they were opened, and after the last one the button of the list (workspaces.6) and a button with a plus that adds a project (workspaces.4). What is under the strip belongs to the shown workspace. Pressing a tab shows its workspace. The settings of the application belong to no workspace and cover the strip while they are open.

- Accept: in a started product the strip begins where the title strip ends and holds the home tab and the button; with two projects both buttons stand right after the second tab; with the settings open the strip is not seen, and after them it is as before
- Rev: 5 — C36

### workspaces.2 — Home workspace

The home workspace is always open and its tab is always the first. It shows a picture of a house and the name `Home`, has no menu, cannot be closed, and does not scroll away with the others. A started product shows it.

- Accept: no way of closing a tab closes the home one; with more tabs than fit it is seen at every place of the scroll
- Rev: 2 — C33
- Assumption: the tab is named `Home` in the language in use until the assistant that lives there has a name of its own — if wrong: the name of the assistant stands on the tab

### workspaces.3 — What a tab shows

The tab of a project shows its picture, its name 8 units after it, and a button with three dots, one above another, that opens the menu of the tab. It is a circle 20 units across, as far from the end of the tab as from its top and bottom, 6 units, and round also when the roundings are set to none. The button is seen while the pointer is over the tab, while its menu is open and while the keyboard is on it; the tab is as wide without it as with it. The picture is the symbol of a folder. The name is the name of the folder; when two open projects have one name, each adds the folder that holds it, as in `app — client`. A name too long for its tab ends with `…`, and runs along under the pointer (design.12). The tab of the shown workspace has the shade of what is chosen.

The menu holds, in this order: `Project settings`, dimmed until a project has settings of its own (product.P14); `Show in folder`, which shows the folder in the file manager of the system; `Copy path`; `Close`; and `Close others`, dimmed while there is no other. The menu of a tab that is not shown opens without showing its workspace.

- Accept: the dots are seen only in the three cases, and the tabs do not move when they appear; two folders named `app` in `one` and `two` are told apart; exactly one tab has the shade of what is chosen; each entry that is not dimmed does what its name says to the project of its own tab
- Rev: 5 — C37

### workspaces.4 — Adding a project

The command `project.add` asks for folders in the dialog of the operating system, where several can be chosen at once. Each becomes a project with a tab after the last one, and the last of them is shown. A folder that is open already is not opened twice: its tab is shown. Leaving the dialog changes nothing. When the settings are open they are left, so that the new tab is seen. Nothing is written into the folder, and the folder is not read.

- Accept: two folders chosen at once give two tabs, the second shown; the same folder chosen again adds none; a dialog that is left adds none; the folders are as they were
- Rev: 1 — C29

### workspaces.5 — Closing a project

Closing a tab from its menu takes the project out of the window and touches nothing on the device. When it was the shown one, the next tab is shown, or the one before it when there is none after, or the home one. Closing another tab leaves the shown one as it is. `Close others` leaves the one project, which is then shown unless the home workspace is.

- Accept: each of the three neighbours is shown in its case; the folder of a closed project is as it was and can be added again
- Rev: 2 — C33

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

The open projects, their order and the shown workspace are kept on the device, under the rules of settings.4, and are there again after a restart. A project whose folder is not found keeps its tab, which is dimmed and says so, because the folder may lie on a disk that comes back; it can be closed. What is kept holds paths only and nothing of what the folders contain.

- Accept: after the program is closed and started again the same tabs stand in the same order with the same one shown; with one folder moved away its tab is dimmed and the others work; with a damaged store the program starts with the home workspace alone and the log says why
- Rev: 1 — C31

### workspaces.10 — A picture of one's own

From the menu of its tab the person gives a project a picture from an image file, or takes it back, which returns the folder. The picture takes the place of the folder and keeps its proportions. Cronus keeps a copy of its own, so that the project folder is not touched and the file may be moved. A file that cannot be read as a picture changes nothing, and the person is told.

- Accept: a chosen picture is on the tab, in the list of all the projects and after a restart, also when its file was moved; after it is taken back the folder is there; a text file named as a picture changes nothing and is reported
- Rev: 1 — C32
- Assumption: an image file is enough — if wrong: a set of ready symbols is offered beside it
