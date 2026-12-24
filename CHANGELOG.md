# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- The desktop application for Windows opens a window of one colour, with its own title strip and window buttons, a main menu, some of whose entries are placeholders yet, settings with a side panel of sections of which the general and appearance ones are built, a choice of the interface language (system, English or Russian) from a list, of the colour scheme (system, dark or light) and of the theme (Cronus, Nord, Catppuccin or Gruvbox), all kept between starts, a file (`interface.ron`) in which corner rounding, text, the side panel and other sizes are set by hand and which the running application follows, the sizes and spaces of the layout written in one table of the project, `style.ron`, which the next build carries, a side panel whose width can be dragged, the Geist and JetBrains Mono fonts carried with it, scroll bars on long lists, keyboard shortcuts for the settings, closing and full screen, a command palette (`Ctrl+Shift+P`) that finds a command by words in either language, also when they are typed in the wrong keyboard layout, a search of the settings (`Ctrl+F`, or the button above the sections, which shows its keys on caps while the pointer is over it) that finds a section or a setting the same way and takes the person to it, dimmed back and forward buttons, a strip of tabs with a home tab and a tab for each project folder the person adds (`Ctrl+O`), which stands at the top, the bottom, the left or the right as chosen in the appearance settings or by the `tabs` key of the interface file, scrolls when there are more than fit and then offers a list of all the projects, has in each tab under the pointer, that of the home workspace too, a menu with the settings of the project and its run, pause and stop, and in a project's own tab also showing its folder, copying its path and closing it, in the workspace of each project a side panel, at the left or the right as chosen in the appearance settings, that begins with a picture made of its letters, its name and its folder, beside a place for content that is still empty, the same panel for the home workspace, which is a project of the system, a search button under it (`Ctrl+Shift+J`) that opens a palette of the project, which has nothing to find yet, under that the features of the workspace, of which all but the chat show only their names for now, and at the bottom of the panel a foot with buttons for the settings of the project and for help and for run, pause and stop, as on a player, one that runs and pauses and one that stops, which say what each workspace was last asked to do and do nothing else yet, shown on its tab in place of its picture and in the menu of the tab, a page of the settings of a project that opens from that foot or that menu beside the panel of the project with a panel of its own at the left, which has a search of its sections, and a status bar that shows the version. A name that does not fit its place ends with `…` and runs along while the pointer is on it, and a button that shows only a symbol says what it does, and by which keys, when the pointer rests on it. Pressing the version opens a panel that looks for a newer release on GitHub; nothing is requested until its button is pressed or the person has allowed it. The application has an icon of its own, the mark of its title strip, on its window, its button in the taskbar and its file.
- The projects that are open, the tab that is shown and the place and size of the window are kept between starts.
- A project is created from the main menu or the `+` button of the tabs, in a folder chosen in the settings, and a folder dropped on the strip of tabs is opened as one.
- Tabs and the features in the side panel are put in another order by dragging.
- A project has a name and a picture of its own in its settings; without one, the picture is found among the files of its folder.
- A gear in the title strip opens and closes the settings, and its back and forward buttons go through the tabs that were shown.
- A sign beside a changed setting gives it its first value back.
- The `cronus` command line adds, lists and closes projects and chooses the theme, the colour scheme and the language; an open window follows it.
- The page of the chat, with a field of several lines and the messages of the person. No model answers there yet, and the messages last until the window is closed.
- The `?` button of the side panel opens a menu of help: the command palette, the documentation, what's new, a report of a problem and a look for updates.
- An installer for Windows, in English and Russian, for one person or for everyone on the computer, into a folder of one's choice, with the `cronus` command in the terminal. Removing Cronus leaves the settings and the list of projects. None is published yet.
- Cronus looks for a new version by itself, once a day at most, when the person allows it: at the installation or in the general settings. It is not allowed at first. A list of releases that the product did not sign is refused. A dot at the number in the status bar tells of a newer version.
- An installed Cronus updates itself from the panel of the version: one press downloads and checks the new version, another restarts into it, with the same projects open. The general settings bring the version from before back. An update that fails leaves the version from before running.

### Changed

### Deprecated

### Removed

### Fixed

### Security

<!-- ─────────────────────────────────────────────────────────────────────── -->
<!-- RELEASE ENTRY TEMPLATE (copy above the [Unreleased] section on release) -->
<!--
## [X.Y.Z] - YYYY-MM-DD

### Added
- New features.

### Changed
- Changes in existing functionality.

### Deprecated
- Soon-to-be removed features.

### Removed
- Now removed features.

### Fixed
- Any bug fixes.

### Security
- Vulnerabilities addressed.
-->

[Unreleased]: https://github.com/[OWNER]/[REPO]/compare/HEAD...HEAD
