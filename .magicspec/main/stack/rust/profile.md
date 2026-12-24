# Stack: rust

## Tools

Rust 1.100.1, the latest stable toolchain for `x86_64-pc-windows-msvc`, with Cargo 1.100.1 and its own test runner, rustfmt and Clippy. Building needs the Microsoft C++ build tools and the Windows SDK. The toolchain is not frozen: it moves with each stable release.

## Notions

| Neutral notion | Here |
| --- | --- |
| component | a module of the package `cronus-desktop` in `crates/cronus-desktop`; it becomes a package of its own when something other than the desktop program needs it, and `commands` is one from the start; the queue of `comments` is the package `cronus-comments`; the reader of the style table is the package `cronus-style`, which nothing of the product is known to; what the window and the command line share is `cronus-core`; what a copy knows of its installation and of newer versions is `cronus-delivery` |
| interface | what the module exports with `pub` or `pub(crate)` |
| manifest | `Cargo.toml` at the root, for the whole workspace, and one in each package |
| optional integration | a Cargo feature |
| test | a `#[cfg(test)]` module beside the code it checks |
| observe | `cargo build`, `cargo test`, `cargo fmt --all` and `cargo clippy --all-targets -- -D warnings`, run from PowerShell; what is visible is observed by starting `cargo run -p cronus-desktop` and taking a picture of the real window |

## Components

- none

## Vocabulary

rust, cargo, crate, clippy, rustfmt, gpui, direct3d, directwrite, tracing, stderr, struct, enum, trait, unwrap
