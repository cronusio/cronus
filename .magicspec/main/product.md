# Cronus

## Purpose

A desktop workspace for a person who runs several projects at once and wants them in one place instead of many separate tools.
It is built from a thin base application that almost every later capability joins as a plugin.
This version holds the first visible part of the base: the main window with its title strip and status bar, the tabs of the projects, and the settings of its appearance.

## Scope

- P1 In (must): open one main window that looks like Cronus and closes cleanly → shell, design
- P2 In (must): show a status bar along the bottom of the main window, with the version of the product → shell, design (rev 2, C1)
- P3 Out: in this version the workspace of a project holds its side panel with the name of the project and the page of the chat, where nothing answers: it shows no files, and there are no plugins (rev 5, C80)
- P4 Out: in the first stage the product runs on no operating system other than Windows
- P10 In (must): the window draws its own title strip with the logo, the main menu, back and forward, and the window buttons → shell, design (rev 1, C1)
- P11 In (must): choose a light, dark or system colour scheme and a theme in the application settings → settings, design (rev 3, C6)
- P12 In (should): see details of the running version, and of a newer one, from the status bar → shell (rev 1, C1)
- P15 In (must): choose the language of the interface in the application settings → settings, language (rev 1, C3)
- P16 In (must): shape the interface by hand in a file, and drag the side panel to a width → settings, design (rev 1, C8)
- P17 In (should): open the settings, close the application and fill the screen from the keyboard → shell (rev 1, C10)
- P18 In (must): whatever the person can ask of the product is declared once, and the menu and the keyboard follow that declaration → commands, shell (rev 1, C27)
- P19 In (must): find any command by words in either language and run it from the keyboard → palette, commands, shell (rev 1, C28)
- P20 In (must): keep several projects open side by side, each as a tab after that of the home workspace → workspaces, commands, shell (rev 1, C29)
- P21 In (must): place the strip of tabs at the top, the bottom, the left or the right, in the application settings and by a key of the interface file → workspaces, settings (rev 1, C30)
- P22 In (must): find the open projects again after a restart → workspaces, commands (rev 1, C31)
- P23 In (should): give a project a picture of one's own → workspaces (rev 1, C32)
- P24 In (should): see the mark of Cronus on its button in the taskbar, in the list of windows and on its file → shell (rev 1, C42)
- P25 In (must): see which project one is in, in a side panel that later leads to its features, search in it and see what it will lead to; the home workspace is a project of the system and has the same panel → workspaces (rev 3, C47)
- P26 In (must): put the tabs of the projects in the order one likes by dragging them, the home tab staying first → workspaces (rev 1, C65)
- P27 In (should): give a project a name of one's own on its tab, its folder keeping the name it has → workspaces (rev 1, C68)
- P28 In (should): recognise a project by the icon or the logo it already has in its folder → workspaces (rev 1, C69)
- P29 In (must): add a project by dropping its folder on the strip of tabs → workspaces (rev 1, C72)
- P30 In (must): put the features in the side panel in the order one likes by dragging them, those that Cronus fastens staying in their places → workspaces (rev 1, C73)
- P31 In (must): create a project by its name in the folder where one keeps projects, and say in the settings which folder that is → workspaces, settings (rev 1, C74)
- P32 In (must): find the window at the next start as it was left: its size, its place and whether it filled the display → shell (rev 1, C75)
- P33 In (must): see which setting is not what it was at first and give it back with one press → settings (rev 1, C76)
- P34 In (should): close a project with the middle button of the mouse on its tab, and open the menu of a tab with the right one → workspaces (rev 1, C77)
- P35 In (must): choose the theme, the colour scheme and the language from the palette → commands, palette (rev 1, C78)
- P36 In (must): open, list and close projects and choose the theme, the colour scheme and the language from the command line, with a running window following → commands, settings, workspaces (rev 1, C79)
- P37 In (must): write to the chat of each workspace, on the page where a model will answer later → workspaces (rev 1, C80)
- P38 In (should): come to the documentation, to what is new, to the report of a problem and to the look for updates from one menu of help → workspaces, commands, shell (rev 1, C81)
- P39 In (should): in a development build, comment on a part of the window by pointing at it, and have a queue on the device from which the comments are carried out and answered → comments, shell (rev 1, C82)
- P40 In (should): shape each part of the interface by hand in the style table of the project, and see it in the running development build as soon as the table is saved → design (rev 1, C85)
- P41 In (must): find everything Cronus keeps for the person in one folder of theirs, and what belongs to a project in the folder of the project, with what stays on the device apart from what may travel → folders, settings, comments (rev 1, C94)
- P42 In (must): install Cronus with an installer, for oneself or for everyone on the computer, into a folder one chooses, and remove it without losing what is one's own → delivery, folders (rev 1, C95)
- P43 In (must): bring an installed Cronus to a newer version from inside it, and go back to the one before → delivery, shell, settings (rev 1, C95)

## Glossary

- term:window — the main window of the product, the one area of the screen that Cronus owns
- term:bar — the status bar: the strip along the bottom edge of the window that belongs to the whole application and not to one project
- term:content — the content area: everything between the title strip and the status bar
- term:strip — the title strip: the strip along the top edge of the window that the product draws itself
- term:scheme — the colour scheme: whether the interface is light, dark or as the operating system says
- term:theme — a theme: a named set of colours in a dark and a light variant
- term:command — a command: one thing the person can ask of the product, with a name that stays the same wherever it is asked for; not used: action, operation
- term:combination — a combination: the keys that are pressed together to ask for a command; not used: hotkey
- term:palette — the palette: the panel that lists the commands, finds them by words and runs the chosen one
- term:project — a project: a folder the person works on; its name is that of the folder
- term:workspace — a workspace: what Cronus shows for one project, or for the person as a whole, in the content area
- term:home — the home workspace: the one that belongs to no project, always open and always first
- term:tab — a tab: the sign of one open workspace, which shows it when pressed
- term:tabs — the strip of tabs: the strip that holds the tabs and the button that adds a project
- term:part — a part of the window: anything in it that has a name in the source, such as a button, a card or a text
- term:comment — a comment: what the person wrote about one part of the window, for whoever changes the interface
- term:owner — the owner of a command: the part that brought it, Cronus itself or, later, a plugin
- term:program-folder — the program folder: where the installed program lies; only an installation, an update and a removal write there
- term:own-folder — the person's folder: the folder `.cronus` in the home folder of the person, which holds what Cronus keeps for them
- term:project-folder — the Cronus folder of a project: the folder `.cronus` directly in the folder of the project
- term:local-part — the local part: the folder `local` in either of the two, for what is true on this device only

## Components

| Key | Kind | Responsibility (one line) | Depends on |
| --- | --- | --- | --- |
| design | code | The one place where the colours, text styles and sizes of the interface are defined | — |
| shell | code | The main window: its opening and closing, the title strip, the content area and the status bar | design |
| commands | code | The list of what the person can ask of the product, and the one way to ask for it | — |
| palette | code | The panel that finds a command by words and runs it | commands, design, shell |
| workspaces | code | The open workspaces, the one that is shown, and the strip of their tabs | commands, design, shell |
| settings | code | The settings page of the application and the choices it keeps: colour scheme, theme, language and the interface file | design, shell |
| language | code | The texts of the interface in each language, and which language is in use | — |
| comments | code | The comments left on the parts of the window in a development build: pointing, the queue on the device and the commands that work it off | commands, design, shell |
| folders | code | Where Cronus keeps what it writes: the person's folder, the Cronus folder of a project and the local part of each | — |
| delivery | code | How the program gets onto a computer, is brought to another version and is removed | design, folders, settings, shell |

## Cross-cutting decisions

- P5 What the product decides and computes can be used without its interface; the interface only shows it and passes on what the person does — Why: the same operation is later offered on the command line
- P6 The interface shows only what is true now: a value that is not known is left out, never filled with a sample or a guess — Why: a status that may be invented cannot be relied on
- P7 Nothing is sent outside the device unless the person has allowed it — Why: the person's data belongs to the person
- P14 Settings have two levels: those of the application, for the whole of Cronus, and those of one project, which hold for that project alone and arrive with projects — Why: what suits one project must not change the others (rev 1, C3)
- P46 The Cronus folder of a project may have been written by somebody else: what it holds that would run something, reach the network or widen what is allowed takes no effect before the person has agreed to it for that project, and a refusal or no answer means no — Why: a project is often taken from strangers (rev 1, C94)

## External needs

- P8 Needs: a window with drawing, text and a description for assistive technology — for design, shell
- P9 Needs: a structured log of what the program does and why it failed — for shell
- P13 Needs: the list of published releases of the product, read over the network (rev 1, C1) — for shell
- P44 Needs: an installer builder whose installer asks for whom and into which folder it installs, and can run without questions (rev 1, C95) — for delivery
- P45 Needs: a check that a file was signed with the key of the product, and a digest of a file (rev 1, C95) — for delivery
