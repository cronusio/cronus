# shell — binding for rust

## Interface

Package `cronus-desktop` in `crates/cronus-desktop`, a program of the same name. The name `cronus` stays free for the later command-line program. Modules: `src/main.rs` (entry), `src/logging.rs`, `src/shell.rs` (window and content area), `src/title_strip.rs`, `src/status_bar.rs` and, as their units are built, `src/main_menu.rs`, `src/version_panel.rs`, `src/shortcuts.rs` and `src/commands.rs`.

## Units

### shell.b1 — Workspace and package manifests

`Cargo.toml` at the root holds the workspace, the one version, the paths of the crates that others take and the lints:

```toml
[workspace]
resolver = "3"
members = ["crates/*"]

[workspace.package]
version = "0.1.0"
edition = "2024"
license = "MIT"
repository = "https://github.com/cronusio/cronus"
publish = false

[workspace.dependencies]
cronus-commands = { path = "crates/cronus-commands" }
cronus-core = { path = "crates/cronus-core" }

[workspace.lints.clippy]
unwrap_used = "deny"
expect_used = "deny"
panic = "deny"
```

`crates/cronus-desktop/Cargo.toml` inherits the version, edition, licence, repository, `publish` and lints from the workspace and takes the crates of commands and of what Cronus knows without a window from it. It is the one `cargo run` starts, by `default-run`. Every other library of the program, the build dependencies and the development ones included, is named in it with its version; `gpui-devtools` and `cronus-comments` are optional, behind the feature `devtools`, which also asks `gpui_platform` for `test-support`, without which GPUI draws no picture of a window, and the development dependencies add `gpui` with the feature `test-support`. `clippy.toml` at the root sets `allow-unwrap-in-tests`, `allow-expect-in-tests` and `allow-panic-in-tests` to `true`. `Cargo.lock` is tracked.

- Defines: —
- Visibility: internal
- Realizes: —
- Accept: `cargo build` succeeds from a clean checkout and `cargo tree -d` shows no second version of `gpui` or `gpui_platform`; the locked versions are those that were locked before the libraries moved
- Rev: 4 — C82

### shell.b2 — Logging

`logging::init()` installs a `tracing_subscriber` registry with one `fmt` layer that writes to the standard error stream, behind a filter of its own: it lets through `INFO` and above, and asks of each event its target and its message, leaving out those on a short list of the four reports of shell.16. The default `tracing-log` feature of the library carries the records GPUI writes through `log`, and for those the real target is in the field `log.target`, which the filter reads before the target of the event. An entry of the list names a target and the words that all stand in the message. The filter replaces the level and the target filters that `fmt()` had, so that no crate for patterns in the environment is needed. It then sets a panic hook that logs the text of `panic_report(message: &str, place: &str) -> String` with `tracing::error!`, because GPUI 0.3.0 panics on Windows when graphics cannot be initialised, before any window is requested.

- Defines: init, panic_report
- Visibility: interface
- Realizes: shell.4, shell.16
- Rev: 3 — C70
- Accept: compiles; a unit test finds that `panic_report` gives one line with the message and the place; tests find the four reports of the libraries missing from what the log writes, in the forms `log` and `tracing` give them, and a font that fails for another family present, with information shown and detail not

### shell.b3 — Entry

`main() -> ExitCode` calls `logging::init()`, then `gpui_platform::application().run(..)`, in which it calls `shell::open_main_window`. The open result arrives in a `gpui::Task`; on `Err` it logs one `tracing::error!` with the reason, records the failure in a shared `Rc<Cell<bool>>` and calls `cx.quit()`. After `run` returns, `main` gives `ExitCode::FAILURE` when the failure was recorded and `ExitCode::SUCCESS` otherwise. GPUI's default quit mode ends the program on Windows when the last window closes, so closing needs no code of its own. A release build sets `windows_subsystem = "windows"`, so that no console window appears beside the application.

- Defines: main
- Visibility: internal
- Realizes: shell.3, shell.4
- Accept: after the window is closed the process has ended within 2 seconds with exit code 0; the function that handles the open result, given an error in a test, records the failure and logs the reason

### shell.b4 — Main window

`open_main_window(cx: &mut App) -> Task<gpui::Result<WindowHandle<Shell>>>` opens the window with `window_options(cx: &App) -> WindowOptions` and activates the application. The options are: a `TitlebarOptions` with the title `Cronus` and `appears_transparent: true`, which on Windows removes the system's title strip and keeps the edges and resizing, the display and the bounds that `window_place::kept` gives (shell.b15) or else `WindowBounds::centered(None, size(px(1280.), px(800.)), cx)`, and `window_min_size` 640 by 400. `Shell` implements `Render`: a full-size column with `theme::palette().ground` behind all of it, holding the title strip, the content area, which grows, and the status bar. The content area begins with `TabStrip` (workspaces.b2). While another view takes the content area, it covers the strip, and a line stands above and below it.

- Defines: Shell, open_main_window, window_options, WINDOW_TITLE
- Visibility: interface
- Realizes: shell.1, shell.2, shell.5
- Accept: a `#[gpui::test]` opens `Shell` and finds by `debug_bounds` that the content area begins where the title strip ends and ends where the status bar begins; a test of `window_options` finds the title, the transparent title bar and both sizes
- Rev: 6 — C75

### shell.b5 — Status bar

The shell gives `env!("CARGO_PKG_VERSION")` to the version panel and to the bar, so the workspace manifest is the one place where the version is declared. `StatusBar` is a `RenderOnce` element of `status_bar.rs` built from the version and the view of the version panel, drawn below the content area; it neither grows nor shrinks. It takes its height and colours from `theme` and has no background, line or padding of its own; the view stands at its right end. It has the id `status-bar`, `Role::Status` and `aria_label` with the version.

- Defines: StatusBar
- Visibility: interface
- Realizes: shell.2, shell.6, shell.7, shell.8
- Accept: a `#[gpui::test]` finds the bar 26 pixels high with a short version and with one of 200 characters, the text inside the bar; another opens `Shell` at 640 by 400 and at 1280 by 800 and finds that the bar's bottom and width equal the window's and that the content area ends at the bar's top
- Rev: 3 — C20

### shell.b6 — Title strip

`TitleStrip` is a `RenderOnce` element as high as `theme::title_strip_height` says, with no background or line of its own. Its empty part is marked `window_control_area(WindowControlArea::Drag)`; the three buttons at the right are marked `WindowControlArea::Min`, `Max` and `Close`, so that Windows itself hit-tests them, snap layouts and the double click included. Their glyphs are the caption glyphs of the Windows icon font `Segoe Fluent Icons`, with `Segoe MDL2 Assets` where it is absent; the middle one shows restore while the window is maximised. Each has an accessible name and the role of a button. Before them stands the button of the settings: a square as wide as the strip is high, with the gear symbol `\u{e713}` of the same icon font, which dispatches the command `settings.open` as the entry of the menu does, or `CloseSettings` while `Shell` holds the settings open, and is then shaded with `palette.hover` and marked expanded; `TitleStrip` is given whether they are open. It is a stop of the Tab key after the main menu, has the id `settings-button`, the role of a button, and its name and its tip are the title of that command in the language in use. It is not marked as a part that drags or acts for the window.

- Defines: TitleStrip
- Visibility: interface
- Realizes: shell.8, shell.9
- Accept: a `#[gpui::test]` finds the strip 32 pixels high with the logo and the three buttons at its left in squares of that side and three buttons 46 wide at its right end, and the gear 32 wide, as high as the strip, left of them; pressing the gear by the pointer and by Enter on its focus opens the settings, and a second press closes them; with the pointer elsewhere the gear is shaded while they are open and not after; the running window answers `WM_NCHITTEST` over each button and over the empty part with the matching system code, and over the gear with the client code
- Rev: 5 — C66

### shell.b7 — Main menu

The button is a view of `main_menu.rs`; groups and entries are constant tables there. An entry is the name of a command, whose title and keys the menu reads from the registry, a placeholder with a text and the keys it will have, or a separator; a command that is not registered is left out and logged. An open menu is a `kit::Menu` made of them, laid over a layer that covers the window below the title strip's button, so that a press elsewhere closes the menu and does nothing more. The lists, the keys that move in them and close them, and the return of the focus to the button are those of `kit::Menu`. A command gives the focus to the button and dispatches `Run` with its name, which `Shell` handles (shell.b13); a placeholder dispatches nothing. The other keys stay in the open menu, and the settings opened by their keys close it. The button is given the shade `palette.hover` while the menu is open.

- Defines: MainMenu
- Visibility: interface
- Realizes: shell.10
- Accept: a `#[gpui::test]` opens the menu, reaches `Settings` by pointer and by keys, chooses a placeholder, fills the screen, closes the menu in each way and finds the entries of every list between the strips in the smallest window; a unit test finds every command of the tables in the registry; with the pointer elsewhere the button is shaded while the menu is open and not after
- Rev: 7 — C66

### shell.b8 — Back and forward

Two buttons of the title strip, each given as a `Step`: its `Way`, its focus and whether it leads anywhere. One that leads nowhere is dimmed, with no handler and no tab stop, and its description for assistive technology says so. The others dispatch the commands `workspace.back` and `workspace.forward`, as `Shell` does for `MouseButton::Navigate`. `Shell::go` closes an open menu and then the settings of the application, where they are open and the way is back, or asks `TabStrip::go`, which steps in `Workspaces` (workspaces.b1).

- Defines: Step
- Visibility: internal
- Realizes: shell.11
- Accept: `#[gpui::test]`s go through three tabs by the buttons, by the keys and by the side buttons of a mouse, find the buttons dimmed and passed over by Tab at the ends and that a press on them changes nothing, leave the settings by back and close an open menu on the way
- Rev: 3 — C71

### shell.b9 — Version panel

A view of `version_panel.rs` opened from the status item. The item fills the height of the bar, reaches its right edge and pads its text itself by `theme::even_padding`, so that its shade has no gap and stands evenly round the text; the item is given the shade `palette.hover` while the panel is open. The check is the trait `updates::ReleaseSource`, so that a test replaces it; the real one, `updates::Product`, is `look` of delivery.b3. `updates::Permission`, a global, holds the answer of the installation and that of the settings; while the window is open the panel asks each minute whether it may look and the day has a turn left (delivery.b3), and then looks. A failure of such a look leaves the panel as if nothing had been asked; what a list was refused for stands in the log. `known` is the newer version of the last answer, apart from the state of the panel, and as long as there is one `kit::dot`, the badge of the library in the accent colour, stands before the number; its size is `status_bar.mark` of the style table.

- Defines: VersionPanel
- Visibility: interface
- Realizes: shell.6, shell.7, shell.12
- Accept: with the replaced source each state of the panel is reached; without a press on the button or the permission the source is never called; a `#[gpui::test]` finds the item at the right edge of the bar, as high as the bar, its text 9 units inside it, and shaded with the pointer elsewhere while the panel is open and not after
- Rev: 6 — C96

### shell.b10 — Logo

The logo is drawn by the program itself, not read from a file: a light letter C on a dark rounded square at the left end of the title strip.

- Defines: Logo
- Visibility: internal
- Realizes: shell.9
- Accept: a `#[gpui::test]` finds the logo at the left end of the strip; a picture of the window shows it
- Rev: 1 — C1

### shell.b11 — Shortcuts

`shortcuts.rs` binds the combination of every command of the registry to `Run` with its name, again after every change of the keyboard layout, when the bindings of others, such as those of the component library, are put back as they were. Keys are named as on the United States keyboard and follow their physical place (`use_key_equivalents`).

- Defines: —
- Visibility: internal
- Realizes: shell.13
- Accept: a unit test finds the command behind each bound combination and a `#[gpui::test]` sends the keys; on the real window they work in a Latin and in a non-Latin layout
- Rev: 2 — C27

### shell.b12 — Clear strips

What is laid over the window stays between the strips: the main menu opens below the title strip, the version panel above the status bar, and a list that opens from a field is kept off both by the margin it is fitted into the window with.

- Defines: —
- Visibility: internal
- Realizes: shell.14
- Accept: a `#[gpui::test]` opens the list of languages in the smallest window and finds it between the strips
- Rev: 1 — C13

### shell.b13 — The commands of Cronus

`crate::commands` of `cronus-desktop` takes the declarations of Cronus from `cronus-core` (commands.b6), gives each its `Handler`, which acts on the window or tells the value in force and puts another one in force, and registers them with the owner `cronus` when the main window opens, in a registry that is a global. Dropped combinations and a refusal go to the log as warnings. `Run` is the one GPUI action for all commands and carries the name and, where one is told, the code of the value; `Shell` handles it by `run`, which takes the handler out of the registry before it calls it, and logs a name it does not find. GPUI fixes its list of actions when the program is built, so a command that arrives later can have no action of its own. `palette.open` and `settings.search` are handled by the palette (palette.b1, settings.b9), and `project.add` as workspaces.b4 says. The commands of help open the pages of the module `pages` with `App::open_url`, or ask the version panel to open and look. The development build adds `devtools.comment` (comments.b3) and `devtools.toggle-inspector` to the same set; the first of them runs without closing what is open. `CloseSettings` stays an action of the settings page: it is the way out of one page and nothing the person asks for elsewhere.

- Defines: Run
- Visibility: internal
- Realizes: commands.1, commands.3, commands.4, commands.6, commands.8
- Accept: a unit test registers the set of Cronus with no refusal and no dropped combination; a `#[gpui::test]` runs each command from the menu and by its keys, and an unknown name, and finds the same result and the line in the log
- Rev: 6 — C82

### shell.b14 — Icon

`crates/cronus-desktop/assets/icon.ico` holds the pictures, each a PNG, drawn from the logo (shell.b10) with the bold Geist of the interface. `crates/cronus-desktop/app.rc` names it by the number 1, the number under which the window class of GPUI loads its icon from the program, and `build.rs` compiles that file with `embed-resource`, a library that GPUI already brings into the dependency tree, so no new package comes in. The step is required: a machine that cannot compile the resource fails the build rather than making a program with no icon. The program that comes out carries the icon at its large and small size on its window class, and Explorer shows it on the file. An integration test reads the file and the resource file.

- Defines: —
- Visibility: internal
- Realizes: shell.15
- Accept: `cargo test` runs the three tests of the icon file and the resource; a started debug build answers with the large and small icons of its window class, 32 and 16 pixels, drawn as the file holds them
- Rev: 1 — C42

### shell.b15 — The place of the window

`crate::window_place` keeps the bounds, whether the window is maximised and the `uuid` of its display in `window.json`, beside the kept choices and through the same `kept_file`. `start` reads it, `kept` gives the display and the `WindowBounds` to open with, and `watch` writes it: half a second after the last call of `observe_window_bounds`, in `on_window_should_close` and in `on_app_quit`, the last two because the window is gone or the timer is not awaited any more. The bounds are those of `Window::window_bounds`, which on Windows are the ones a maximised window goes back to and which GPUI gives back unchanged when it opens a window with them; `Window::bounds` differs from them by the invisible border. A minimised window reports itself as a normal one there, so nothing is written while `is_visible` is false, nor in full screen, whose bounds do not say whether the window was maximised before. The same place is not written twice.

- Defines: Place
- Visibility: internal
- Realizes: shell.17
- Accept: unit tests over a temporary directory of a round trip, a missing, damaged and later file; `#[gpui::test]`s of the options for a place that fits and that does not, and of when the file is written; the real window is driven through the cases of shell.17
- Rev: 1 — C75
