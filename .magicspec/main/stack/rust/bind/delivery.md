# delivery — binding for rust

## Interface

The folder `packaging/windows` with the script of the installer, the package `cronus-delivery` in `crates/cronus-delivery` with the reading and checking of releases, without GPUI, and `crate::updates` in `crates/cronus-desktop`, which shows it.

## Units

### delivery.b1 — The installer

`packaging/windows/build.ps1` is the one command: it fetches Inno Setup (X19) into the build folder in its portable form and checks its digest, runs the tests of the installer, builds the programs and packs them with `cronus.iss` into `target/installer`. The programs are built for `x86_64-pc-windows-msvc` with the C runtime in them, since a fresh Windows lacks its library. `PrivilegesRequired=lowest` with `PrivilegesRequiredOverridesAllowed=dialog` asks for whom; `DefaultDirName={autopf}\Cronus` is then `%LOCALAPPDATA%\Programs\Cronus` or `C:\Program Files\Cronus`; `DisableDirPage=auto` asks for the folder at the first installation, and `UsePreviousAppDir`, on by default, takes the earlier one after it. `AppId` is a fixed identifier that never changes after the first release. A running program is found by its file, which the system lets nobody write to meanwhile (D51). The programs go to `{app}\cronus-desktop.exe` and `{app}\bin\cronus.exe`; the choice of the command adds `{app}\bin` to `Path` of the audience, whose value keeps its type, and the removal takes out that entry alone. What is decided about folders and about `Path` stands in `folders.iss`, which changes nothing and is checked by `tests.iss` without installing. A folder named `.cronus` or inside one, one that holds `.cronus` or `.git`, and one with `;` or `%` in its path is refused. The version is given to the script by the build, from `Cargo.toml`. The two programs are signed before they are packed and the installer after it, by a command given to the build; without one the build says that it is unsigned and is for trials.

- Defines: —
- Visibility: internal
- Realizes: delivery.1, delivery.2, delivery.3, delivery.4, delivery.10
- Accept: the installer is built from a clean checkout by one command and run on a disposable Windows: both audiences, a chosen folder, over itself, without questions, removed; `Path` before and after is compared
- Rev: 1 — C95

### delivery.b2 — What the installer tells the program

The installer writes `{app}\installation.json` with the keys `version` (1), `origin` (`installer`), `audience` (`person` or `everyone`) and `look_for_versions`, and the removal takes it away. An installation over an earlier one proposes the earlier answer, also without questions. `Installation::running()` reads it from the folder of the program. It is not written to the person's folder, since an installation for everyone runs as an administrator, who may be somebody else. The answer holds until the settings have one of their own (settings.b4). Without the file the program is a build from the source. A package of another origin brings its own file, under any other origin.

- Defines: Installation
- Visibility: interface
- Realizes: delivery.5, delivery.9
- Accept: unit tests of each origin, of a missing and of a damaged file, which counts as a build from the source with looking not allowed
- Rev: 1 — C95

### delivery.b3 — The list of releases

`look::look` asks a `Source`, of which `GitHub` reads `releases.json` and `releases.json.minisig` from the newest release over `ureq`, a megabyte at most and for 15 seconds at most, and answers with an `Outcome`: up to date, newer with an `Offer` (the release, the entry of the running version and the list as it was received), left, when the person went back from the newest one, no release, refused, or failed. `releases` in the list is an array whose entries name `version`, `notes`, the address of the page, and `installers`, a map from the name of a target, such as `x86_64-pc-windows-msvc`, to `address`, `length` and `sha256`; it holds every published version, since the way back is checked against it, and a key that is not known is passed over. `List::signed` checks the signature, Ed25519 in the form of minisign (X20), before the text is parsed, and refuses an address that does not begin with that of the releases of the repository or steps out of it. `Installer::receive` copies a file, gives it up past its length and compares its digest (X21). The secret half of the key is never in the repository or a log; the key is made with the first release, on its own consent, and until then `origin::KEY` is empty and every list is refused. With the feature `trial` the address and the key come from `CRONUS_TRIAL_RELEASES` and `CRONUS_TRIAL_KEY` at the time of the build, and only an address of the device itself is taken; a published release is never built with it. `turn::take` gives the turn of a day, counted in universal time, once: the day is kept in `local/updates.json` (folders.b1) under the lock of `kept_file` before anything is requested, and a day that cannot be kept gives no turn.

- Defines: Source, Outcome, Offer, List, Release, Installer
- Visibility: interface
- Realizes: delivery.6
- Accept: unit tests with a key made for them make each attempt of delivery.6 and see it refused; an address outside the releases of the repository is refused
- Rev: 2 — C95

### delivery.b4 — Replacing the program

`Store` keeps `local/updates`: `fetch` downloads the installer of the new version and, when it is not there yet, that of the running one, each into a draft that takes its name once it is checked, and then keeps the signed list, against which a file is checked again whenever it is used. The checked file is held open against writing until the installer has started, so that nothing can take its place between the check and the question for the rights of an administrator. `hand_over` starts it with `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART`, `/CURRENTUSER` or `/ALLUSERS` by the audience, `/DIR` with the folder the program runs from and `/UPDATE` with the path of a sign, an empty file. The installer opens the sign for itself alone once it may change the computer (D52); at that the program closes as at a press on its button, and when the installer ends without it the window stays and says so. The installer waits a minute at most until no program of the folder runs, copies the two programs aside, replaces them, puts the copies back when it breaks off, and in each case starts the window for the person who asked, with `--still-running` when a program kept it from beginning. Which version was asked for stands in `local/updates.json` under `replacing`; `settle` at the next start makes it `before`, the version of the way back and the one it belongs to, or `left`, the version the person went back from, or a failure to tell, and deletes the installers no way leads to. The way back is the same with the installer that was kept, so that there is one way of replacing and not two.

- Defines: Store, hand_over, STILL_RUNNING
- Visibility: internal
- Realizes: delivery.7, delivery.8
- Accept: a list and two installers served from the device drive an installed copy forward, back, and into a failure, for both audiences and a chosen folder, on a disposable Windows; no release is published for it
- Rev: 2 — C95

### delivery.b5 — The states in the window

`VersionPanel` (shell.b9) gains the states of downloading, with the bar of the library (`kit::progress`) and a button that gives it up, ready, handing over, stopped with a reason, and not replaced, with which the panel is open at the start. Its last button is one that changes its name with the state, so that the keyboard stays on it. The card `Updates` of the general page has the switch of the library (`kit::switch`) and, when `updates::before` names a version, a row with it and the button `Go back`, which asks the panel by the action `GoBack`. `updates::Product` stands for the store and the running copy, and `updates::Replacing`, a global, for what the start learned. Their sizes stand in the style table.

- Defines: —
- Visibility: internal
- Realizes: delivery.5, delivery.7, delivery.8, delivery.9
- Accept: `#[gpui::test]`s with a replaced source reach each state by pointer and by keys and measure it at the smallest window
- Rev: 2 — C95
