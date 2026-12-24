# folders — binding for rust

## Interface

The module `cronus_core::places` in `crates/cronus-core`, without GPUI.

## Units

### folders.b1 — Places

`Places` holds the root of the person's folder and gives the path of every file Cronus keeps: `settings()`, `interface()`, `projects()`, `window()`, `comments()`, `updates()`; `installers()` is the folder `local/updates` of the received installers; the pictures of the projects and of the comments lie beside their files. `Places::of_person()` takes `CRONUS_HOME` when it is absolute, else `std::env::home_dir()` joined with `.cronus`, and gives nothing when there is neither. `Places::at(root)` serves the tests. No other code joins a path under the root; `kept_file::place` goes. No path under the folder of the running program is among them. `places::ready()` is what each of the three programs calls once at its start, before anything is read: it takes over what folders.b2 says, makes the folder, writes `.gitignore` with the lines `/local/`, `*.lock` and `*.tmp` where there is none, and gives the `Places`, or nothing, with a line in the log, when the taking over failed.

- Defines: Places
- Visibility: interface
- Realizes: folders.1, folders.2, folders.5
- Accept: unit tests over a temporary root find each file in its part, refuse a relative `CRONUS_HOME` and leave a changed `.gitignore` alone; a search of the sources finds `LOCALAPPDATA` in `carry_over` alone
- Rev: 3 — C95

### folders.b2 — What is taken over

`carry_over(earlier, places)` is a step of `places::ready()`. When the root is missing and `%LOCALAPPDATA%\Cronus` holds one of the known files, it copies `settings.json` and `interface.ron` to the root and `projects.json`, `window.json`, `comments.json` and the folders `pictures` and `comments` to `local`, all into a folder beside the root named by the process, and renames that folder to the root. A rename that finds the root there already means that another program was first: the copy is removed and its folder is used. Locks and drafts are not copied, nor is `Logs`, which is of the previous generation. With `CRONUS_HOME` set nothing is taken over.

- Defines: carry_over
- Visibility: internal
- Realizes: folders.4
- Accept: unit tests over temporary folders: every file, only some of them, none, a root that is there, a copy that fails half-way, two at once; the earlier files are compared byte for byte
- Rev: 1 — C94

### folders.b3 — The folder of a project

`places::of_project(folder, places)` gives `folder/.cronus`, or nothing when that is the root of the person, compared by `folders` (commands.b7), which knows two paths of one folder. It makes nothing.

- Defines: of_project
- Visibility: interface
- Realizes: folders.3
- Accept: unit tests with a project, with the home folder in two spellings and with a project under the home folder
- Rev: 1 — C94
