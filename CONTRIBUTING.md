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

To see the sizes, the padding and the source line of any element of the running window, start it with the developer tools and press `Ctrl+Alt+I`:

```sh
cargo dev
```

The checks are:

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```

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
