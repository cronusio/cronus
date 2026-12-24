---
name: cronus-build
description: Use when Cronus is to be built, started, checked or packed into an installer - "build the app", "run cargo dev", "start Cronus", "make the installer", "a trial build", "run the checks", in any language.
argument-hint: "[dev | run | check | release | installer | trial]"
---

# Building Cronus

One word, one build. Run cargo from the root of the project in PowerShell: the native parts do not compile reliably from Git Bash. The first build compiles GPUI and takes several minutes.

Asked for: $ARGUMENTS (nothing means `dev`)

| Word | What runs | What comes out |
|---|---|---|
| `dev` | `cargo dev`, in the background | the window with the developer tools |
| `run` | `cargo run -p cronus-desktop`, in the background | the window without them |
| `check` | see "Checks" below | a verdict |
| `release` | `cargo build --release --locked -p cronus-desktop -p cronus-cli` | `target/release/cronus-desktop.exe` and `cronus.exe` |
| `installer` | `powershell -ExecutionPolicy Bypass -File packaging/windows/build.ps1` | `target/installer/cronus-<version>-x64-setup.exe`, unsigned, for trials only |
| `trial` | the same with `-Trial` | `...-x64-trial-setup.exe`, see "Trial" below |

## A Window That Is Running

Windows locks the program file of a running window, so `dev`, `run` and `release` fail to write over it. Look before building:

```powershell
Get-Process cronus-desktop, cronus -ErrorAction SilentlyContinue | Select-Object Id, ProcessName, Path
```

When a process runs from the folder you are about to build into, ask the person to close it. Do not stop it yourself: it is their window. An installed copy elsewhere does not matter.

## Checks

```powershell
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
```

A change of the developer tools or of the name of a part: run the last two again with `--features cronus-desktop/devtools`.

A change in `crates/cronus-delivery` or in the handling of updates: run them again with `--features cronus-desktop/trial`, after setting placeholders in the same shell:

```powershell
$env:CRONUS_TRIAL_RELEASES = 'http://127.0.0.1:8099/releases/'
$env:CRONUS_TRIAL_KEY = 'RWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3'
```

## Installer

The first run downloads Inno Setup into `target/tools` and checks its digest. Do not run the installer it makes: it changes the computer of the person. An unsigned installer is never published; publishing is `/cronus-release`.

## Trial

A trial takes its releases from this device and believes the key it is given. Both `CRONUS_TRIAL_RELEASES` (an address beginning with `http://127.0.0.1:`) and `CRONUS_TRIAL_KEY` (the public key of a minisign key made for the trial) must be set; ask for the key rather than inventing one, since a placeholder builds but accepts no list. How to serve the releases is under "Trying an Update" in `CONTRIBUTING.md`.

## Report

Say what was run, how it ended and where the result is. On a failure show the first errors as the compiler wrote them.
