# shell — binding for rust

## Interface

Package `cronus-desktop` in `crates/cronus-desktop`, a program of the same name. The name `cronus` stays free for the later command-line program. Modules: `src/main.rs` (entry), `src/logging.rs`, `src/shell.rs` (window and content area), `src/title_strip.rs`, `src/status_bar.rs` and, as their units are built, `src/main_menu.rs` and `src/version_panel.rs`.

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

`open_main_window(cx: &mut App) -> Task<gpui::Result<WindowHandle<Shell>>>` opens the window with `window_options(cx: &App) -> WindowOptions` and activates the application. The options are: a `TitlebarOptions` with the title `Cronus` and `appears_transparent: true`, which on Windows removes the system's title strip and keeps the edges and resizing, `WindowBounds::centered(None, size(px(1280.), px(800.)), cx)`, and `window_min_size` 640 by 400. `Shell` implements `Render`: a full-size column with `theme::palette().ground` behind all of it, holding the title strip, the content area, which grows, and the status bar.

- Defines: Shell, open_main_window, window_options, WINDOW_TITLE
- Visibility: interface
- Realizes: shell.1, shell.2, shell.5
- Accept: a `#[gpui::test]` opens `Shell` and finds by `debug_bounds` that the content area begins where the title strip ends and ends where the status bar begins; a test of `window_options` finds the title, the transparent title bar and both sizes
- Rev: 2 — C1

### shell.b5 — Status bar

`status_text(version: &str) -> String` joins `Cronus`, one space and the version; it knows nothing of GPUI. The shell gives it `env!("CARGO_PKG_VERSION")`, so the workspace manifest is the one place where the version is declared. `Shell` keeps that text and draws the bar below the content area; the bar neither grows nor shrinks. `StatusBar` is a `RenderOnce` element built from the text: height, padding and colours from `theme`, no background and no line of its own, the text at the right end with `truncate()` and `min_w_0()`, with the id `status-bar`, `Role::Status` and `aria_label` with the same text, and no pointer or focus handler.

- Defines: StatusBar, status_text
- Visibility: interface
- Realizes: shell.2, shell.6, shell.7, shell.8
- Accept: a unit test finds `status_text("0.1.0")` equal to `Cronus 0.1.0`; a `#[gpui::test]` finds the bar 26 pixels high both with that text and with a version of 200 characters, with the text inside the bar; another opens `Shell` at 640 by 400 and at 1280 by 800 and finds that the bar's bottom and width equal the window's and that the content area ends at the bar's top; Narrator or an accessibility inspector reads the same text from the running window
- Rev: 2 — C1

### shell.b6 — Title strip

`TitleStrip` is a `RenderOnce` element of `theme::TITLE_STRIP_HEIGHT`, with no background or line of its own. Its empty part is marked `window_control_area(WindowControlArea::Drag)`; the three buttons at the right are marked `WindowControlArea::Min`, `Max` and `Close`, so that Windows itself hit-tests them, snap layouts and the double click included. Their glyphs are the caption glyphs of the Windows icon font `Segoe Fluent Icons`, with `Segoe MDL2 Assets` where it is absent; the middle one shows restore while the window is maximised. Each has an accessible name and the role of a button.

- Defines: TitleStrip
- Visibility: interface
- Realizes: shell.8, shell.9
- Accept: a `#[gpui::test]` finds the strip 32 pixels high with three buttons 46 wide at its right end; the running window answers `WM_NCHITTEST` over each button and over the empty part with the matching system code
- Rev: 1 — C1

### shell.b7 — Main menu

The button and the lists are a view of `main_menu.rs`, drawn with `deferred` and `anchored` so that they float over the content; groups and entries are constant tables. `Settings` and `Exit` dispatch actions of `actions.rs` that `Shell` handles; a placeholder dispatches nothing. Escape, a press outside and the arrow keys are handled by the list's focus.

- Defines: MainMenu
- Visibility: interface
- Realizes: shell.10
- Accept: a `#[gpui::test]` opens the menu, reaches `Settings` by pointer and by keys, chooses a placeholder and closes it in each way
- Rev: 2 — C2
- Was (rev 1): one list with the entry `Settings`

### shell.b8 — Back and forward

Two buttons of the title strip, built in the disabled state: dimmed, with no handler and no tab stop. They take their handlers from the tabs when there are tabs.

- Defines: —
- Visibility: internal
- Realizes: shell.11
- Accept: a `#[gpui::test]` finds both buttons and that a press changes nothing
- Rev: 1 — C1

### shell.b9 — Version panel

A view of `version_panel.rs` opened from the status item. The check is a trait that returns the newest release, so that a test replaces it; the real one asks the releases of the repository over HTTPS with no other data than the request needs. The HTTP client is chosen, and listed with the libraries, when this unit is built.

- Defines: VersionPanel
- Visibility: interface
- Realizes: shell.6, shell.7, shell.12
- Accept: with the replaced source each state of the panel is reached; without a press on the button the source is never called
- Rev: 1 — C1

### shell.b10 — Logo

The logo is drawn by the program itself, not read from a file: a light letter C on a dark rounded square at the left end of the title strip.

- Defines: Logo
- Visibility: internal
- Realizes: shell.9
- Accept: a `#[gpui::test]` finds the logo at the left end of the strip; a picture of the window shows it
- Rev: 1 — C1
