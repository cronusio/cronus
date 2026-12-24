# Cronus

A desktop workspace for your projects, written in Rust with [GPUI](https://crates.io/crates/gpui). The application stays small and grows through plugins: you add only what you use.

## Project Status

Early development. Cronus has been restarted from an empty repository. It currently opens a window with its own title strip, a main menu and a status bar, and no release has been published yet. The previous generation is kept on the [`legacy/v0`](https://github.com/cronusio/cronus/tree/legacy/v0) branch.

## The Idea

Think of Cronus as a building:

- **The building** is the application: its menu and status bar.
- **The floors** are your projects, one tab each. The first floor is your home workspace.
- **The rooms** on a floor are the features you have added to that project.

The core opens projects and shows their files. AI models, MCP servers, an agent harness, an editor, git, a terminal and other features are planned as plugins.

## Screenshots

_Coming with the first visible builds._

## Requirements

- Windows. macOS and Linux are planned for later.

## Installation

_No releases yet._ To try the current state, build it from source as described in [CONTRIBUTING.md](CONTRIBUTING.md#development-setup), or make an [installer](CONTRIBUTING.md#the-installer) for yourself.

## Usage

Every feature of the desktop application is also planned as a `cronus` command, and a window that is open follows what the command changes:

```sh
cronus project add .        # open the current folder as a project
cronus project list         # the folders of the open projects
cronus project close .      # close it; the folder stays as it is
cronus theme choose nord
cronus color-scheme choose dark
cronus language choose en
cronus help                 # everything that can be asked for
```

From the source, put `cargo run -p cronus-cli --` in place of `cronus`.

## Plugins

_To be written._

## Roadmap

Planned direction, without dates:

- Desktop shell: window, menu, project tabs and status bar
- File tree and file preview
- Plugin system
- First plugins, including AI model connections and the agent harness
- Plugin marketplace
- Terminal interface

## Documentation

See the [project site](https://cronusio.github.io/cronus/).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and the [Code of Conduct](CODE_OF_CONDUCT.md).

## Support

Open an [issue](https://github.com/cronusio/cronus/issues). Report security problems as described in [SECURITY.md](SECURITY.md).

## Acknowledgments

_To be written._

## License

[MIT](LICENSE)
