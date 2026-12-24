# Contributing

Thank you for your interest in Cronus.

The project is at an early stage and its architecture is still being shaped. Please open an issue to discuss a change before you start working on it.

## Code of Conduct

By participating, you agree to the [Code of Conduct](CODE_OF_CONDUCT.md).

## Reporting Bugs and Suggesting Features

Check the [issue tracker](https://github.com/cronusio/cronus/issues) first, then use the **Bug Report** or **Feature Request** template. Report security problems privately, as described in [SECURITY.md](SECURITY.md).

## Development Setup

Requirements:

- Windows
- The latest stable Rust, installed with [rustup](https://rustup.rs)
- MSVC C++ build tools and a Windows SDK, needed by GPUI

```sh
git clone https://github.com/<your-username>/cronus.git
cd cronus
```

Build and start the desktop application. The first build compiles GPUI and takes several minutes:

```sh
cargo run -p cronus-desktop
```

The developer tools come with a build of their own:

```sh
cargo dev
```

- `Ctrl+Alt+I` shows the sizes, the padding and the source line of any element of the running window.
- `Ctrl+Alt+C`, or the button beside the gear, lets you comment on its parts. Point at a part, turn the wheel to choose the one around it, press it and write what should change. `Esc` or the button ends it.

The comments wait in a queue on your device, in `.cronus/local/comments.json` in your home folder, each with a picture of the window beside it, until you or an agent takes them:

```sh
cargo comments              # what is waiting
cargo comments show 3       # one comment: the words, the source line, the picture
cargo comments take 3       # you work on it
cargo comments done 3 "The button is 4 px wider"
cargo comments wait         # returns once a comment is waiting
cargo comments remove 3     # forgets it with its picture
```

The number of a comment stands at its part in the window and shows how far it has come; press it to read the answer, or to change the words and ask again.

Sizes and spaces are in [`crates/cronus-desktop/src/style.ron`](crates/cronus-desktop/src/style.ron). While `cargo dev` runs, save the file and the window follows it: today for the strip of tabs, the block `tabs`, the panels at the side, the block `side_panel`, the cards of the settings, the block `card`, the dialogs, the block `dialog`, the command palette, the block `command_palette`, the menus, the block `menu`, the title strip, the block `title_strip`, the status bar, the block `status_bar`, the pages, the block `page`, and the chat, the block `chat`. The named values at the top that the code reads itself follow with the next build. After a mistake the window stays as it was, and the terminal says the line and what is wrong. The notes at the top of the file list what can be set.

The checks are:

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```

A change of the developer tools, or of the names of the parts they show, is checked with `--features cronus-desktop/devtools` as well.

## The Installer

One command builds the programs and packs them into `target/installer/cronus-<version>-x64-setup.exe`:

```sh
powershell -ExecutionPolicy Bypass -File packaging/windows/build.ps1
```

The first run fetches [Inno Setup](https://jrsoftware.org/isinfo.php) into `target/tools`, checks its digest and leaves nothing in the system. What the installer decides about folders and the search path is in `packaging/windows/folders.iss`; `tests.iss` checks it at every build, without installing anything.

An installer built this way is unsigned and for trials only. `-SignCommand` takes the command that signs a file.

### Trying an Update

Updating is tried without publishing anything. With `-Trial` the program takes its releases from the device it runs on, and believes the key it is given; no other address is accepted:

```powershell
$env:CRONUS_TRIAL_RELEASES = 'http://127.0.0.1:8099/releases/'
$env:CRONUS_TRIAL_KEY = '<the public key of a minisign key made for the trial>'
powershell -ExecutionPolicy Bypass -File packaging/windows/build.ps1 -Trial
```

Build two versions this way and serve from that address, in Windows Sandbox or another computer you can throw away, `latest/download/releases.json` with its signature `releases.json.minisig`, and each installer at the address the list gives for it:

```json
{ "releases": [ { "version": "0.1.1", "notes": "http://127.0.0.1:8099/releases/tag/v0.1.1", "installers": {
  "x86_64-pc-windows-msvc": {
    "address": "http://127.0.0.1:8099/releases/download/v0.1.1/setup.exe",
    "length": 10585909, "sha256": "<in lowercase>" } } } ] }
```

The list names every version there is, the installed one as well: the way back needs its installer. A published release is never built with `-Trial`.

## Architecture Principles

- The core stays small. A new feature is a plugin unless it cannot work as one.
- Domain logic does not depend on the interface: the desktop application and the CLI call the same code.
- User data stays on the device unless the user decides otherwise.

## Coding Standards

- Code, identifiers, comments, documentation and commit messages are in English.
- No `unwrap()` or `panic!()` on production paths.
- Every feature and fix comes with tests.
- Add a third-party crate only when it is justified, and say why in the pull request.
- Never commit secrets.

## Pull Requests

1. Fork the repository and branch from `master`. Name the branch `type/short-description`, for example `feat/project-tabs`.
2. Keep the change small and focused on one concern.
3. Write commit messages in the [Conventional Commits](https://www.conventionalcommits.org/) style.
4. Update the documentation and `CHANGELOG.md` when users can notice the change.
5. Open the pull request against `master` using the template.

A maintainer reviews every pull request. Address feedback with new commits and do not force-push during review.

## Writing Plugins

_To be written when the plugin interface exists._

## License

Your contributions are licensed under the [MIT License](LICENSE).
