# Stack rules: rust

## S1 — Format, lints and tests pass

Before a change is delivered `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings` and `cargo test` all pass.

- Applies to: all
- Checked by: the three commands
- Realizes: R2
- Why: a broken check found later costs more than one found now

## S2 — No panicking shortcuts

Code outside tests uses no `unwrap()`, `expect()` or `panic!()`. It returns a `Result` or handles the case.

- Applies to: Rust source files
- Checked by: the Clippy lints `unwrap_used`, `expect_used` and `panic`, denied for the workspace and allowed in tests by `clippy.toml`
- Realizes: R3
- Why: a panic ends the program in front of the person

## S3 — Log with tracing

Log through the macros of `tracing`, with the values as fields and not joined into the message. Never log a secret or the content of a file.

- Applies to: Rust source files
- Checked by: review
- Realizes: R4
- Why: fields can be filtered and checked, a joined sentence cannot

## S4 — GPUI crates move together

`gpui` and `gpui_platform` always have the same version. When a release appears, upgrade both in one change and adapt the code; do not stay on an old version to avoid the work.

- Applies to: changing a dependency
- Checked by: `cargo tree -d` lists no second version of either crate
- Realizes: —
- Why: the project grows with GPUI, and mixed versions do not fit together
