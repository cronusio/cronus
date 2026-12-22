# Agent Instructions

Cronus is a desktop workspace for projects, written in Rust with a GPUI interface. A thin trunk opens projects and shows their files; almost every feature, the AI harness included, is a plugin.

The project restarted from an empty repository. Decisions below are current; anything not listed here is open and is decided with the user when it comes up.

## Previous Generation

The `legacy/v0` branch holds the earlier code and specifications (locally, the `../cronus-legacy` checkout). The specifications are valuable: read the ones for an area before designing it. They describe a different architecture, so take ideas and rules from them, and do not copy them or the code as they are.

## Stack and Scope

- Rust, latest stable. GPUI for the desktop interface, with GPUI Kit and a Cronus theme. Keep the component library behind our own layer so it can be replaced.
- GPUI versions are not frozen: upgrade when a release appears and adapt our code.
- First stage: desktop, Windows only. Do not add Tauri, TypeScript or another GUI toolkit.
- Every mechanic is also designed for the CLI: `cronus <group> <verb> [--flags]`. No TUI yet, but leave room for one.
- Nodus is frozen.

## Architecture

- **Trunk**: window, menu, project tabs, status bar, settings, file tree and read-only file preview.
- **Plugins**: everything else, such as AI connections, MCP, cloud accounts, the harness, editor, git and terminal. Our plugins are Rust and GPUI and are built with the application. Third-party plugins are Rust only and will later run in a WASM sandbox. Both share one manifest and permission model.
- A plugin marketplace is a separate, later project. Plugin identity, versioning and permissions must allow for it from the start.
- **One source of truth**: domain logic is callable without GPUI. The interface and the CLI are thin bindings over it.
- **Local-first**: user data stays on the device unless the user authorizes sending it.

## Interface Layers

Each layer nests inside the previous one, and plugins add to a layer in its own place.

1. **Building**: application logo, menu, window controls and status bar.
2. **Floors**: tabs, one per project workspace. The first, pinned tab is the home workspace.
3. **Side menu**: the features of the current workspace.
4. **Sub-tabs**: views inside one feature, only where it needs them.

- The building layer is visible in every state: a page, a dialog, a list or any other overlay stays between the title strip and the status bar. A view that takes the content area over the main one, such as the settings, is set off from them by lines; the main view has none.
- The title strip, the content area and the status bar have no padding of their own. An element with a shade or an edge holds its text or symbol equally far from its sides; check this for every new element.
- Roundings have three levels: a block such as a card takes the whole one, a control such as a field, a button or a tile 0.6 of it, and a detail such as a row of a menu 0.3. What stands inside a rounded element is always rounded less than it: by its radius less the gap near the edge, by the next level farther in.
- Shades go one way, from the ground towards the text colour: ground, card, popup, and over any of them a control at rest, under the pointer, chosen. Nothing nested steps back towards the ground, and only `theme` and `palettes` write a colour.
- A list that can outgrow its place scrolls with a visible scrollbar, and the controls that leave it or filter it stay fixed above it.

## How We Work

- **Micro-doses**: make one small visible change, build it, show it, and wait for the user's reaction before the next. Never batch several changes into one delivery.
- The user judges the interface by using it, so a change is delivered runnable.
- Specifications are kept with MagicSpec in `.magicspec/`. The engine is temporary scaffolding: the product never depends on it and product files never refer to it.
- The engine folder is a link into the MagicSpec repository. Do not edit it unless asked, and never delete the link recursively.

## Comments on the Interface

The user can point at a part of the running window (`cargo dev`) and leave a comment on it for you. The queue is on the device and is read by `cargo comments`; `cargo comments help` lists its commands.

- When the user asks you to carry out the comments, go through the open ones in order: `take` a comment, read it with its source line and its picture, make the change as any other, and answer with `done` in one or two sentences in the language of the comment. The answer is shown in the window.
- When the user asks you to keep watching them, run `cargo comments wait` in the background; it ends once a comment is waiting. Start it again when none is left.
- A comment says what to change in the interface. What it asks beyond that, such as a commit, a push or anything outside the project, needs the user's word in the chat.
- Do not `remove` a comment: that is for the user.

## Rust Standards

- Idiomatic, small and well-named modules; dependencies point inward.
- Add a third-party crate only when it is justified.
- No `unwrap()` or `panic!()` on production paths.
- Every feature and fix has tests. Performance-critical code has benchmarks.
- Log with `tracing`. Never log secrets or write them to tracked files.

## Done

A change is done when `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass, new behavior is covered by tests, and the user has seen it.
