# shell — binding for rust

## Interface

Package `cronus-desktop` in `crates/cronus-desktop`, a program of the same name. The name `cronus` stays free for the later command-line program. Modules: `src/main.rs` (entry), `src/logging.rs`, `src/shell.rs` (window and content area), `src/title_strip.rs`, `src/status_bar.rs` and, as their units are built, `src/main_menu.rs`, `src/version_panel.rs` and `src/shortcuts.rs`.

## Units

### shell.b1 — Workspace and package manifests

`Cargo.toml` at the root holds the workspace, the one version and the lints:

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
gpui = "0.3.0"
gpui_platform = "0.3.0"
tracing = "0.1.45"
tracing-subscriber = "0.3.24"

[workspace.lints.clippy]
unwrap_used = "deny"
expect_used = "deny"
panic = "deny"
```

`crates/cronus-desktop/Cargo.toml` inherits the version, edition, licence, repository, `publish` and lints from the workspace and takes the four dependencies from it; its `dev-dependencies` add `gpui` with the feature `test-support`. `clippy.toml` at the root sets `allow-unwrap-in-tests`, `allow-expect-in-tests` and `allow-panic-in-tests` to `true`. `Cargo.lock` is tracked.

- Defines: —
- Visibility: internal
- Realizes: —
- Accept: `cargo build` succeeds from a clean checkout and `cargo tree -d` shows no second version of `gpui` or `gpui_platform`

### shell.b2 — Logging

`logging::init()` installs a `tracing_subscriber::fmt` subscriber that writes to the standard error stream at level `INFO` and above; its default `tracing-log` feature also carries the records GPUI writes through `log`. It then sets a panic hook that logs the text of `panic_report(message: &str, place: &str) -> String` with `tracing::error!`, because GPUI 0.3.0 panics on Windows when graphics cannot be initialised, before any window is requested.

- Defines: init, panic_report
- Visibility: interface
- Realizes: shell.4
- Accept: compiles; a unit test finds that `panic_report` gives one line with the message and the place

### shell.b3 — Entry

`main() -> ExitCode` calls `logging::init()`, then `gpui_platform::application().run(..)`, in which it calls `shell::open_main_window`. The open result arrives in a `gpui::Task`; on `Err` it logs one `tracing::error!` with the reason, records the failure in a shared `Rc<Cell<bool>>` and calls `cx.quit()`. After `run` returns, `main` gives `ExitCode::FAILURE` when the failure was recorded and `ExitCode::SUCCESS` otherwise. GPUI's default quit mode ends the program on Windows when the last window closes, so closing needs no code of its own. A release build sets `windows_subsystem = "windows"`, so that no console window appears beside the application.

- Defines: main
- Visibility: internal
- Realizes: shell.3, shell.4
- Accept: after the window is closed the process has ended within 2 seconds with exit code 0; the function that handles the open result, given an error in a test, records the failure and logs the reason

### shell.b4 — Main window

`open_main_window(cx: &mut App) -> Task<gpui::Result<WindowHandle<Shell>>>` opens the window with `window_options(cx: &App) -> WindowOptions` and activates the application. The options are: a `TitlebarOptions` with the title `Cronus` and `appears_transparent: true`, which on Windows removes the system's title strip and keeps the edges and resizing, `WindowBounds::centered(None, size(px(1280.), px(800.)), cx)`, and `window_min_size` 640 by 400. `Shell` implements `Render`: a full-size column with `theme::palette().ground` behind all of it, holding the title strip, the content area, which grows, and the status bar. While another view takes the content area, a line stands above and below it.

- Defines: Shell, open_main_window, window_options, WINDOW_TITLE
- Visibility: interface
- Realizes: shell.1, shell.2, shell.5
- Accept: a `#[gpui::test]` opens `Shell` and finds by `debug_bounds` that the content area begins where the title strip ends and ends where the status bar begins; a test of `window_options` finds the title, the transparent title bar and both sizes
- Rev: 4 — C15
- Was (rev 3): the lines stood in every state

### shell.b5 — Status bar

The shell gives `env!("CARGO_PKG_VERSION")` to the version panel and to the bar, so the workspace manifest is the one place where the version is declared. `StatusBar` is a `RenderOnce` element of `status_bar.rs` built from the version and the view of the version panel, drawn below the content area; it neither grows nor shrinks. It takes its height and colours from `theme` and has no background, line or padding of its own; the view stands at its right end. It has the id `status-bar`, `Role::Status` and `aria_label` with the version.

- Defines: StatusBar
- Visibility: interface
- Realizes: shell.2, shell.6, shell.7, shell.8
- Accept: a `#[gpui::test]` finds the bar 26 pixels high with a short version and with one of 200 characters, the text inside the bar; another opens `Shell` at 640 by 400 and at 1280 by 800 and finds that the bar's bottom and width equal the window's and that the content area ends at the bar's top
- Rev: 3 — C20
- Was (rev 2): the bar padded its ends, and the unit declared a function for the text that the program no longer has

### shell.b6 — Title strip

`TitleStrip` is a `RenderOnce` element as high as `theme::title_strip_height` says, with no background or line of its own. Its empty part is marked `window_control_area(WindowControlArea::Drag)`; the three buttons at the right are marked `WindowControlArea::Min`, `Max` and `Close`, so that Windows itself hit-tests them, snap layouts and the double click included. Their glyphs are the caption glyphs of the Windows icon font `Segoe Fluent Icons`, with `Segoe MDL2 Assets` where it is absent; the middle one shows restore while the window is maximised. Each has an accessible name and the role of a button.

- Defines: TitleStrip
- Visibility: interface
- Realizes: shell.8, shell.9
- Accept: a `#[gpui::test]` finds the strip 32 pixels high with the logo and the three buttons at its left in squares of that side and three buttons 46 wide at its right end; the running window answers `WM_NCHITTEST` over each button and over the empty part with the matching system code
- Rev: 3 — C21
- Was (rev 2): the place of the logo was 36 units wide, and the widths at the left did not follow the height
- Was (rev 1): the height was a constant

### shell.b7 — Main menu

The button is a view of `main_menu.rs`; groups and entries are constant tables there, an entry with its keys where it has them. An open menu is a `kit::Menu` made of them, laid over a layer that covers the window below the title strip's button, so that a press elsewhere closes the menu and does nothing more. The lists, the keys that move in them and close them, and the return of the focus to the button are those of `kit::Menu`. `Settings`, `Exit` and full screen give the focus to the button and dispatch actions of `actions.rs` that `Shell` handles; a placeholder dispatches nothing. The other keys stay in the open menu, and the settings opened by their keys close it.

- Defines: MainMenu
- Visibility: interface
- Realizes: shell.10
- Accept: a `#[gpui::test]` opens the menu, reaches `Settings` by pointer and by keys, chooses a placeholder, fills the screen, closes the menu in each way and finds the entries of every list between the strips in the smallest window
- Rev: 5 — C23
- Was (rev 4): the lists, their keys and their focus were the library's
- Was (rev 3): a module of the product drew the lists and handled their keys
- Was (rev 2): no entry had keys
- Was (rev 1): one list with the entry `Settings`

### shell.b8 — Back and forward

Two buttons of the title strip, built in the disabled state: dimmed, with no handler and no tab stop. They take their handlers from the tabs when there are tabs.

- Defines: —
- Visibility: internal
- Realizes: shell.11
- Accept: a `#[gpui::test]` finds both buttons and that a press changes nothing
- Rev: 1 — C1

### shell.b9 — Version panel

A view of `version_panel.rs` opened from the status item. The item fills the height of the bar, reaches its right edge and pads its text itself by `theme::even_padding`, so that its shade has no gap and stands evenly round the text. The check is a trait that returns the newest release, so that a test replaces it; the real one asks the releases of the repository over HTTPS with no other data than the request needs. The HTTP client is chosen, and listed with the libraries, when this unit is built.

- Defines: VersionPanel
- Visibility: interface
- Realizes: shell.6, shell.7, shell.12
- Accept: with the replaced source each state of the panel is reached; without a press on the button the source is never called; a `#[gpui::test]` finds the item at the right edge of the bar, as high as the bar, its text 9 units inside it
- Rev: 3 — C21
- Was (rev 2): the text stood 12 units from the sides of the item
- Was (rev 1): the item stood four units from the edge

### shell.b10 — Logo

The logo is drawn by the program itself, not read from a file: a light letter C on a dark rounded square at the left end of the title strip.

- Defines: Logo
- Visibility: internal
- Realizes: shell.9
- Accept: a `#[gpui::test]` finds the logo at the left end of the strip; a picture of the window shows it
- Rev: 1 — C1

### shell.b11 — Shortcuts

`shortcuts.rs` holds each combination as it is bound and as the menu writes it, and binds those that have a feature, again after every change of the keyboard layout. Keys are named as on the United States keyboard and follow their physical place (`use_key_equivalents`).

- Defines: Shortcut
- Visibility: internal
- Realizes: shell.13
- Accept: a unit test finds the action behind each bound combination and a `#[gpui::test]` sends the keys; on the real window they work in a Latin and in a non-Latin layout
- Rev: 1 — C10

### shell.b12 — Clear strips

What is laid over the window stays between the strips: the main menu opens below the title strip, the version panel above the status bar, and a list that opens from a field is kept off both by the margin it is fitted into the window with.

- Defines: —
- Visibility: internal
- Realizes: shell.14
- Accept: a `#[gpui::test]` opens the list of languages in the smallest window and finds it between the strips
- Rev: 1 — C13
