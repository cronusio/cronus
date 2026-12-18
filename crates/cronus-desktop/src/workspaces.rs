//! The workspaces of the window: the home one, which is always there, and the open projects, each a
//! folder on the disk. Nothing here knows how they are shown.

use std::path::{Path, PathBuf};

/// Which workspace is shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Workspace {
    /// The workspace of the person themselves. It stands first and cannot be closed.
    #[default]
    Home,
    /// The open project at this position.
    Project(usize),
}

/// What a workspace is doing. Nothing runs yet, so it only says what the person last asked for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum RunState {
    Running,
    Paused,
    #[default]
    Stopped,
}

#[derive(Debug, Default)]
pub(crate) struct Workspaces {
    /// The folders of the open projects, in the order of their tabs.
    projects: Vec<PathBuf>,
    /// What each project is doing, in the same order, and what the home workspace is doing.
    states: Vec<RunState>,
    home: RunState,
    shown: Workspace,
}

impl Workspaces {
    pub(crate) fn projects(&self) -> &[PathBuf] {
        &self.projects
    }

    pub(crate) fn shown(&self) -> Workspace {
        self.shown
    }

    /// What a workspace is doing; a workspace that is not there is stopped.
    pub(crate) fn run_state(&self, workspace: Workspace) -> RunState {
        match workspace {
            Workspace::Home => self.home,
            Workspace::Project(at) => self.states.get(at).copied().unwrap_or_default(),
        }
    }

    /// Says what a workspace is doing; one that is not there changes nothing.
    pub(crate) fn set_run_state(&mut self, workspace: Workspace, state: RunState) {
        match workspace {
            Workspace::Home => self.home = state,
            Workspace::Project(at) => {
                if let Some(slot) = self.states.get_mut(at) {
                    *slot = state;
                }
            }
        }
    }

    /// Shows a workspace; one that is not there changes nothing.
    pub(crate) fn show(&mut self, workspace: Workspace) {
        if let Workspace::Project(at) = workspace
            && at >= self.projects.len()
        {
            return;
        }
        self.shown = workspace;
    }

    /// Opens the project of a folder after the others and shows it. A folder that is open already
    /// is only shown.
    pub(crate) fn open(&mut self, folder: PathBuf) {
        let at = self
            .projects
            .iter()
            .position(|open| *open == folder)
            .unwrap_or_else(|| {
                self.projects.push(folder);
                self.states.push(RunState::default());
                self.projects.len() - 1
            });
        self.shown = Workspace::Project(at);
    }

    /// Closes a project; its folder is left as it is. In place of a closed one that was shown comes
    /// the next, else the one before it, else the home workspace.
    pub(crate) fn close(&mut self, at: usize) {
        if at >= self.projects.len() {
            return;
        }
        self.projects.remove(at);
        self.states.remove(at);
        if let Workspace::Project(shown) = self.shown {
            let left = if shown > at { shown - 1 } else { shown };
            self.shown = match self.projects.len().checked_sub(1) {
                Some(last) => Workspace::Project(left.min(last)),
                None => Workspace::Home,
            };
        }
    }

    /// What the project at `at` is called: the name of its folder and, when another open project
    /// has the same one, the folder it lies in.
    pub(crate) fn name(&self, at: usize) -> String {
        let Some(folder) = self.projects.get(at) else {
            return String::new();
        };
        let name = folder_name(folder);
        let is_repeated = self
            .projects
            .iter()
            .enumerate()
            .any(|(other, path)| other != at && folder_name(path) == name);
        match folder.parent() {
            Some(parent) if is_repeated => format!("{name} — {}", folder_name(parent)),
            _ => name,
        }
    }
}

/// The last part of a path, or all of it for the root of a disk.
fn folder_name(folder: &Path) -> String {
    folder
        .file_name()
        .unwrap_or(folder.as_os_str())
        .to_string_lossy()
        .into_owned()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::{RunState, Workspace, Workspaces};

    fn open(folders: &[&str]) -> Workspaces {
        let mut workspaces = Workspaces::default();
        for folder in folders {
            workspaces.open(PathBuf::from(folder));
        }
        workspaces
    }

    #[test]
    fn it_starts_with_the_home_workspace_alone() {
        let workspaces = Workspaces::default();

        assert!(workspaces.projects().is_empty());
        assert_eq!(workspaces.shown(), Workspace::Home);
    }

    #[test]
    fn a_folder_is_opened_last_and_shown_and_never_twice() {
        let mut workspaces = open(&["c:/work/api", "c:/work/web"]);
        assert_eq!(workspaces.shown(), Workspace::Project(1));

        workspaces.open(PathBuf::from("c:/work/api"));

        assert_eq!(workspaces.projects().len(), 2);
        assert_eq!(workspaces.shown(), Workspace::Project(0));
    }

    #[test]
    fn closing_shows_a_neighbour_and_at_last_the_home_workspace() {
        let mut workspaces = open(&["c:/a", "c:/b", "c:/c"]);

        // One that is not shown leaves the shown one.
        workspaces.close(0);
        assert_eq!(workspaces.name(1), "c");
        assert_eq!(workspaces.shown(), Workspace::Project(1));

        workspaces.show(Workspace::Project(0));
        workspaces.close(0);
        assert_eq!(workspaces.shown(), Workspace::Project(0));
        assert_eq!(workspaces.name(0), "c");

        workspaces.close(0);
        assert_eq!(workspaces.shown(), Workspace::Home);
        // Nothing is there any more.
        workspaces.close(0);
        workspaces.show(Workspace::Project(0));
        assert_eq!(workspaces.shown(), Workspace::Home);
    }

    #[test]
    fn closing_a_project_leaves_the_home_workspace_shown() {
        let mut workspaces = open(&["c:/a", "c:/b"]);
        workspaces.show(Workspace::Home);

        workspaces.close(0);

        assert_eq!(workspaces.shown(), Workspace::Home);
    }

    #[test]
    fn each_workspace_keeps_what_it_was_asked_to_do() {
        let mut workspaces = open(&["c:/a", "c:/b", "c:/c"]);
        assert_eq!(workspaces.run_state(Workspace::Home), RunState::Stopped);

        workspaces.set_run_state(Workspace::Project(1), RunState::Running);
        workspaces.set_run_state(Workspace::Project(2), RunState::Paused);
        workspaces.set_run_state(Workspace::Home, RunState::Running);
        // One that is not there changes nothing.
        workspaces.set_run_state(Workspace::Project(9), RunState::Running);

        assert_eq!(
            workspaces.run_state(Workspace::Project(0)),
            RunState::Stopped
        );
        assert_eq!(
            workspaces.run_state(Workspace::Project(9)),
            RunState::Stopped
        );
        // Closing a project takes its state and leaves the others with theirs.
        workspaces.close(0);
        assert_eq!(
            workspaces.run_state(Workspace::Project(0)),
            RunState::Running
        );
        assert_eq!(
            workspaces.run_state(Workspace::Project(1)),
            RunState::Paused
        );
        assert_eq!(workspaces.run_state(Workspace::Home), RunState::Running);
        // A folder opened again starts stopped.
        workspaces.open(PathBuf::from("c:/a"));
        assert_eq!(
            workspaces.run_state(Workspace::Project(2)),
            RunState::Stopped
        );
    }

    #[test]
    fn projects_of_one_name_are_told_apart_by_where_they_lie() {
        let workspaces = open(&["c:/shop/api", "c:/bank/api", "c:/web"]);

        assert_eq!(workspaces.name(0), "api — shop");
        assert_eq!(workspaces.name(1), "api — bank");
        assert_eq!(workspaces.name(2), "web");
    }
}
