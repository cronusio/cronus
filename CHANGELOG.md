# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- The desktop application for Windows opens a window of one colour, with its own title strip and window buttons, a main menu that opens the settings and closes the application (its other entries are placeholders), settings with a side panel of sections of which the general and appearance ones are built, a choice of the interface language (system, English or Russian) from a list, of the colour scheme (system, dark or light) and of the theme (Cronus, Nord, Catppuccin or Gruvbox), all kept between starts, a file (`interface.ron`) in which corner rounding, text, the side panel and other sizes are set by hand and which the running application follows, a side panel whose width can be dragged, the Geist and JetBrains Mono fonts carried with it, scroll bars on long lists, keyboard shortcuts for the settings, closing and full screen, a command palette (`Ctrl+Shift+P`) that finds a command by words in either language, also when they are typed in the wrong keyboard layout, dimmed back and forward buttons, a strip of tabs with a home tab and a tab for each project folder the person adds (`Ctrl+O`), which stands at the top, the bottom, the left or the right as chosen in the appearance settings or by the `tabs` key of the interface file, scrolls when there are more than fit and then offers a list of all the projects, has in each tab under the pointer a menu to show the folder, copy its path or close it, and does not keep the projects between starts yet, and a status bar that shows the version. A name that does not fit its place ends with `…` and runs along while the pointer is on it. Pressing the version opens a panel that looks for a newer release on GitHub; nothing is requested until its button is pressed.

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
