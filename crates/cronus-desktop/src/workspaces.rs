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

/// Which way through the visited workspaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Way {
    Back,
    Forward,
}

/// How many visits are remembered each way.
const MOST_VISITS: usize = 100;

/// What a workspace is doing. Nothing runs yet, so it only says what the person last asked for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum RunState {
    Running,
    Paused,
    #[default]
    Stopped,
}

impl RunState {
    /// What the one button that runs and pauses leads to: a stopped or paused workspace runs, a
    /// running one pauses.
    pub(crate) fn after_run_or_pause(self) -> Self {
        match self {
            Self::Running => Self::Paused,
            Self::Paused | Self::Stopped => Self::Running,
        }
    }

    /// What the button that stops leads to: the work is over, not paused.
    pub(crate) fn after_stop(self) -> Self {
        Self::Stopped
    }

    /// Whether there is anything to stop.
    pub(crate) fn can_stop(self) -> bool {
        self != Self::Stopped
    }
}

/// What a workspace is doing and which of its own pages is open over its features.
#[derive(Clone, Copy, Debug, Default)]
struct Slot {
    run: RunState,
    settings_open: bool,
}

#[derive(Debug, Default)]
pub(crate) struct Workspaces {
    /// The folders of the open projects, in the order of their tabs.
    projects: Vec<PathBuf>,
    /// The state of each project, in the same order, and that of the home workspace.
    slots: Vec<Slot>,
    home: Slot,
    shown: Workspace,
    /// The folders of open projects that were looked for and not found.
    missing: Vec<PathBuf>,
    /// The name a person gave a project for its tab, by its folder. A project that is closed keeps
    /// its name, for when it is opened again.
    titles: Vec<(PathBuf, String)>,
    /// The workspaces visited before the shown one and those gone back from, the nearest last. A
    /// project is known by its folder, for its place changes when tabs are moved and closed; the
    /// home workspace has none.
    back: Vec<Option<PathBuf>>,
    forward: Vec<Option<PathBuf>>,
}

impl Workspaces {
    /// The workspaces that were kept: the folders in their order, and the one of them that was
    /// shown, or the home workspace when none is or it is no longer among them. `titles` are the
    /// names people gave their projects.
    pub(crate) fn restore(
        folders: Vec<PathBuf>,
        shown: Option<&Path>,
        titles: Vec<(PathBuf, String)>,
    ) -> Self {
        let mut workspaces = Self {
            titles,
            ..Self::default()
        };
        for folder in folders {
            workspaces.add(folder, workspaces.projects.len());
        }
        workspaces.shown = workspaces.workspace_of(shown);
        workspaces
    }

    pub(crate) fn projects(&self) -> &[PathBuf] {
        &self.projects
    }

    /// The folder of the shown project; the home workspace has none.
    pub(crate) fn shown_folder(&self) -> Option<&Path> {
        match self.shown {
            Workspace::Home => None,
            Workspace::Project(at) => self.projects.get(at).map(PathBuf::as_path),
        }
    }

    /// Says which of the folders of the open projects are not there. Those that are not open are
    /// of no interest, and what was said before is replaced.
    pub(crate) fn set_missing(&mut self, folders: Vec<PathBuf>) {
        self.missing = folders
            .into_iter()
            .filter(|folder| self.projects.contains(folder))
            .collect();
    }

    /// Whether the folder of the project at `at` was looked for and not found.
    pub(crate) fn is_missing(&self, at: usize) -> bool {
        self.projects
            .get(at)
            .is_some_and(|folder| self.missing.contains(folder))
    }

    pub(crate) fn shown(&self) -> Workspace {
        self.shown
    }

    fn slot_mut(&mut self, workspace: Workspace) -> Option<&mut Slot> {
        match workspace {
            Workspace::Home => Some(&mut self.home),
            Workspace::Project(at) => self.slots.get_mut(at),
        }
    }

    /// What a workspace is doing; a workspace that is not there is stopped.
    pub(crate) fn run_state(&self, workspace: Workspace) -> RunState {
        match workspace {
            Workspace::Home => self.home.run,
            Workspace::Project(at) => self.slots.get(at).copied().unwrap_or_default().run,
        }
    }

    /// Says what a workspace is doing; one that is not there changes nothing.
    pub(crate) fn set_run_state(&mut self, workspace: Workspace, state: RunState) {
        if let Some(slot) = self.slot_mut(workspace) {
            slot.run = state;
        }
    }

    /// Whether the settings of a workspace are open in its place for content.
    pub(crate) fn settings_open(&self, workspace: Workspace) -> bool {
        match workspace {
            Workspace::Home => self.home.settings_open,
            Workspace::Project(at) => self.slots.get(at).is_some_and(|slot| slot.settings_open),
        }
    }

    /// Opens or closes the settings of a workspace; one that is not there changes nothing.
    pub(crate) fn set_settings_open(&mut self, workspace: Workspace, open: bool) {
        if let Some(slot) = self.slot_mut(workspace) {
            slot.settings_open = open;
        }
    }

    /// Shows a workspace; one that is not there changes nothing.
    pub(crate) fn show(&mut self, workspace: Workspace) {
        if let Workspace::Project(at) = workspace
            && at >= self.projects.len()
        {
            return;
        }
        self.visit(workspace);
    }

    /// Shows a workspace and remembers the one that was shown. As in a browser, going somewhere
    /// anew ends the way forward.
    fn visit(&mut self, workspace: Workspace) {
        if workspace == self.shown {
            return;
        }
        self.back.push(self.shown_folder().map(PathBuf::from));
        if self.back.len() > MOST_VISITS {
            self.back.remove(0);
        }
        self.forward.clear();
        self.shown = workspace;
    }

    /// Whether there is a visited workspace that way.
    pub(crate) fn can_go(&self, way: Way) -> bool {
        match way {
            Way::Back => !self.back.is_empty(),
            Way::Forward => !self.forward.is_empty(),
        }
    }

    /// Shows the nearest visited workspace that way; without one nothing changes.
    pub(crate) fn go(&mut self, way: Way) {
        let from = self.shown_folder().map(PathBuf::from);
        let (ahead, behind) = match way {
            Way::Back => (&mut self.back, &mut self.forward),
            Way::Forward => (&mut self.forward, &mut self.back),
        };
        let Some(to) = ahead.pop() else {
            return;
        };
        behind.push(from);
        self.shown = self.workspace_of(to.as_deref());
    }

    /// The workspace of a folder; without one, or when it is not open, the home workspace.
    fn workspace_of(&self, folder: Option<&Path>) -> Workspace {
        folder
            .and_then(|folder| self.projects.iter().position(|open| open == folder))
            .map_or(Workspace::Home, Workspace::Project)
    }

    /// Takes a closed project out of the visited ones. Two visits of one workspace that it stood
    /// between become one, so that every step leads to another workspace.
    fn forget_visits(&mut self, closed: &Path) {
        let shown = self.shown_folder().map(PathBuf::from);
        for visits in [&mut self.back, &mut self.forward] {
            visits.retain(|visit| visit.as_deref() != Some(closed));
            visits.dedup();
            if visits.last() == Some(&shown) {
                visits.pop();
            }
        }
    }

    /// Opens the projects of these folders after the others and shows the last of them. A folder
    /// that is open already is only shown.
    pub(crate) fn open(&mut self, folders: impl IntoIterator<Item = PathBuf>) {
        self.open_at(folders, self.projects.len());
    }

    /// Opens the projects of these folders one after another from the place `at` on, or after the
    /// others when there is no such place, and shows the last of them. A folder that is open already
    /// stays where it is.
    pub(crate) fn open_at(&mut self, folders: impl IntoIterator<Item = PathBuf>, at: usize) {
        let mut at = at.min(self.projects.len());
        let mut last = None;
        for folder in folders {
            if self.add(folder.clone(), at) {
                at += 1;
            }
            last = Some(folder);
        }
        if last.is_some() {
            self.visit(self.workspace_of(last.as_deref()));
        }
    }

    /// Opens the project of a folder at the place `at` without showing it, unless it is open. Says
    /// whether it was not. The shown workspace stays the one it was.
    fn add(&mut self, folder: PathBuf, at: usize) -> bool {
        if self.projects.contains(&folder) {
            return false;
        }
        self.projects.insert(at, folder);
        self.slots.insert(at, Slot::default());
        if let Workspace::Project(shown) = &mut self.shown
            && *shown >= at
        {
            *shown += 1;
        }
        true
    }

    /// Closes a project; its folder is left as it is. In place of a closed one that was shown comes
    /// the next, else the one before it, else the home workspace.
    pub(crate) fn close(&mut self, at: usize) {
        if at >= self.projects.len() {
            return;
        }
        let closed = self.projects.remove(at);
        self.slots.remove(at);
        self.missing.retain(|folder| *folder != closed);
        if let Workspace::Project(shown) = self.shown {
            let left = if shown > at { shown - 1 } else { shown };
            self.shown = match self.projects.len().checked_sub(1) {
                Some(last) => Workspace::Project(left.min(last)),
                None => Workspace::Home,
            };
        }
        self.forget_visits(&closed);
    }

    /// Opens and closes what another program opened and closed, without showing what is opened: the
    /// person is somewhere else. Says whether anything was closed.
    pub(crate) fn follow(&mut self, opened: &[PathBuf], closed: &[PathBuf]) -> bool {
        let before = self.projects.len();
        for folder in closed {
            if let Some(at) = self.projects.iter().position(|open| open == folder) {
                self.close(at);
            }
        }
        let is_closed = self.projects.len() < before;
        for folder in opened {
            self.add(folder.clone(), self.projects.len());
        }
        is_closed
    }

    /// Takes the names from another program.
    pub(crate) fn set_titles(&mut self, titles: Vec<(PathBuf, String)>) {
        self.titles = titles;
    }

    /// Puts the project at `from` where `to` stands among the others, the ones between moving over
    /// by one. What the project is doing and which of its pages are open go with it, and the shown
    /// workspace stays the one it was. A place that is not there, or the same place, changes
    /// nothing. Says whether the order changed.
    pub(crate) fn move_project(&mut self, from: usize, to: usize) -> bool {
        if from == to || from >= self.projects.len() || to >= self.projects.len() {
            return false;
        }
        let project = self.projects.remove(from);
        self.projects.insert(to, project);
        let slot = self.slots.remove(from);
        self.slots.insert(to, slot);
        if let Workspace::Project(shown) = self.shown {
            self.shown = Workspace::Project(if shown == from {
                to
            } else if from < shown && shown <= to {
                shown - 1
            } else if to <= shown && shown < from {
                shown + 1
            } else {
                shown
            });
        }
        true
    }

    /// The names people gave their projects, each with its folder.
    pub(crate) fn titles(&self) -> &[(PathBuf, String)] {
        &self.titles
    }

    /// The name a person gave the project of `folder` for its tab, if they did.
    pub(crate) fn title(&self, folder: &Path) -> Option<&str> {
        self.titles
            .iter()
            .find(|(kept, _)| kept == folder)
            .map(|(_, title)| title.as_str())
    }

    /// Gives the project of `folder` a name for its tab; the folder and its name on the disk stay
    /// as they are. Blank words, and the name the tab has without a given one, take the given
    /// name back. Says whether anything changed.
    pub(crate) fn set_title(&mut self, folder: &Path, title: &str) -> bool {
        let title = title.trim();
        let before = self.title(folder).map(str::to_owned);
        let after = (!title.is_empty() && title != self.own_name(folder)).then(|| title.to_owned());
        if before == after {
            return false;
        }
        self.titles.retain(|(kept, _)| kept != folder);
        if let Some(title) = after {
            self.titles.push((folder.to_path_buf(), title));
        }
        true
    }

    /// What the project at `at` is called: the name a person gave it, else the one of its folder.
    pub(crate) fn name(&self, at: usize) -> String {
        let Some(folder) = self.projects.get(at) else {
            return String::new();
        };
        self.title(folder)
            .map_or_else(|| self.own_name(folder), str::to_owned)
    }

    /// What the project of `folder` is called when nobody named it: the name of the folder and,
    /// when another open project has the same one, the folder it lies in.
    fn own_name(&self, folder: &Path) -> String {
        let name = folder_name(folder);
        let is_repeated = self
            .projects
            .iter()
            .any(|other| other != folder && folder_name(other) == name);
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
    use std::path::{Path, PathBuf};

    use super::{MOST_VISITS, RunState, Way, Workspace, Workspaces};

    fn open(folders: &[&str]) -> Workspaces {
        let mut workspaces = Workspaces::default();
        for folder in folders {
            workspaces.open([PathBuf::from(folder)]);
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

        workspaces.open([PathBuf::from("c:/work/api")]);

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
    fn what_another_program_opens_and_closes_leaves_the_shown_one() {
        let mut workspaces = open(&["c:/a", "c:/b", "c:/c"]);
        let folders = |names: &[&str]| names.iter().map(PathBuf::from).collect::<Vec<_>>();

        assert!(workspaces.follow(&folders(&["c:/d", "c:/b"]), &folders(&["c:/a", "c:/gone"])));

        assert_eq!(workspaces.projects(), folders(&["c:/b", "c:/c", "c:/d"]));
        assert_eq!(workspaces.shown(), Workspace::Project(1));
        assert!(!workspaces.follow(&folders(&["c:/e"]), &[]));
        assert_eq!(workspaces.shown(), Workspace::Project(1));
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
        workspaces.open([PathBuf::from("c:/a")]);
        assert_eq!(
            workspaces.run_state(Workspace::Project(2)),
            RunState::Stopped
        );
    }

    #[test]
    fn one_button_runs_and_pauses_and_another_stops_for_good() {
        let mut state = RunState::Stopped;
        assert!(!state.can_stop());

        state = state.after_run_or_pause();
        assert_eq!(state, RunState::Running);
        assert!(state.can_stop());
        state = state.after_run_or_pause();
        assert_eq!(state, RunState::Paused);
        assert!(state.can_stop());
        state = state.after_run_or_pause();
        assert_eq!(state, RunState::Running);

        // Stopping ends the work, whether it runs or is paused, and the next press starts anew.
        assert_eq!(RunState::Running.after_stop(), RunState::Stopped);
        assert_eq!(RunState::Paused.after_stop(), RunState::Stopped);
        assert_eq!(RunState::Stopped.after_stop(), RunState::Stopped);
        assert_eq!(RunState::Stopped.after_run_or_pause(), RunState::Running);
    }

    #[test]
    fn the_settings_of_a_workspace_are_open_for_it_alone_and_go_with_it() {
        let mut workspaces = open(&["c:/a", "c:/b"]);
        workspaces.set_settings_open(Workspace::Project(0), true);
        workspaces.set_settings_open(Workspace::Home, true);
        // One that is not there changes nothing.
        workspaces.set_settings_open(Workspace::Project(7), true);

        assert!(workspaces.settings_open(Workspace::Project(0)));
        assert!(!workspaces.settings_open(Workspace::Project(1)));
        assert!(workspaces.settings_open(Workspace::Home));
        assert!(!workspaces.settings_open(Workspace::Project(7)));

        workspaces.close(0);
        assert!(!workspaces.settings_open(Workspace::Project(0)));
        // A folder opened again starts with them shut.
        workspaces.open([PathBuf::from("c:/a")]);
        assert!(!workspaces.settings_open(Workspace::Project(1)));
    }

    fn folders(names: &[&str]) -> Vec<PathBuf> {
        names.iter().map(PathBuf::from).collect()
    }

    #[test]
    fn what_was_kept_comes_back_in_its_order_with_the_shown_one_shown() {
        let workspaces = Workspaces::restore(
            folders(&["c:/a", "c:/b", "c:/a", "c:/c"]),
            Some(Path::new("c:/b")),
            Vec::new(),
        );

        // A folder named twice is one project.
        assert_eq!(workspaces.projects(), folders(&["c:/a", "c:/b", "c:/c"]));
        assert_eq!(workspaces.shown(), Workspace::Project(1));
        assert_eq!(workspaces.shown_folder(), Some(Path::new("c:/b")));
    }

    #[test]
    fn the_home_workspace_is_shown_when_no_shown_folder_was_kept_or_it_is_not_there() {
        let nothing = Workspaces::restore(folders(&["c:/a", "c:/b"]), None, Vec::new());
        let gone = Workspaces::restore(
            folders(&["c:/a", "c:/b"]),
            Some(Path::new("c:/z")),
            Vec::new(),
        );
        let empty = Workspaces::restore(Vec::new(), Some(Path::new("c:/a")), Vec::new());

        for workspaces in [nothing, gone, empty] {
            assert_eq!(workspaces.shown(), Workspace::Home);
            assert_eq!(workspaces.shown_folder(), None);
        }
    }

    #[test]
    fn a_project_that_was_not_found_is_told_apart_and_goes_with_its_tab() {
        let mut workspaces = open(&["c:/a", "c:/b", "c:/c"]);
        // A folder that is not open is of no interest.
        workspaces.set_missing(folders(&["c:/b", "c:/z"]));

        assert!(!workspaces.is_missing(0));
        assert!(workspaces.is_missing(1));
        assert!(!workspaces.is_missing(2));
        assert!(!workspaces.is_missing(9));

        // A tab before it goes, and the mark stays with the folder, not with the place.
        workspaces.close(0);
        assert!(workspaces.is_missing(0));
        assert!(!workspaces.is_missing(1));

        // Closed, the folder is no longer looked for; opened again it is not marked until it is
        // looked for again.
        workspaces.close(0);
        workspaces.open([PathBuf::from("c:/b")]);
        assert!(!workspaces.is_missing(1));

        // What was said before is replaced.
        workspaces.set_missing(folders(&["c:/c"]));
        workspaces.set_missing(Vec::new());
        assert!(!workspaces.is_missing(0));
    }

    fn order(workspaces: &Workspaces) -> Vec<String> {
        (0..workspaces.projects().len())
            .map(|at| workspaces.name(at))
            .collect()
    }

    #[test]
    fn a_project_is_put_in_another_place_and_the_ones_between_move_over() {
        let mut workspaces = open(&["c:/a", "c:/b", "c:/c", "c:/d"]);

        assert!(workspaces.move_project(0, 2));
        assert_eq!(order(&workspaces), ["b", "c", "a", "d"]);
        assert!(workspaces.move_project(3, 0));
        assert_eq!(order(&workspaces), ["d", "b", "c", "a"]);
        // A step to the neighbour is a swap.
        assert!(workspaces.move_project(1, 2));
        assert_eq!(order(&workspaces), ["d", "c", "b", "a"]);
    }

    #[test]
    fn a_place_that_is_not_there_or_is_the_same_changes_nothing() {
        let mut workspaces = open(&["c:/a", "c:/b", "c:/c"]);
        workspaces.show(Workspace::Project(1));

        for (from, to) in [(1, 1), (0, 3), (3, 0), (9, 9), (0, usize::MAX)] {
            assert!(!workspaces.move_project(from, to), "{from} to {to}");
        }

        assert_eq!(order(&workspaces), ["a", "b", "c"]);
        assert_eq!(workspaces.shown(), Workspace::Project(1));
        assert!(!Workspaces::default().move_project(0, 0));
    }

    #[test]
    fn the_shown_workspace_stays_the_same_whichever_tab_is_moved() {
        let moved = |shown: Workspace, from: usize, to: usize| {
            let mut workspaces = open(&["c:/a", "c:/b", "c:/c", "c:/d"]);
            workspaces.show(shown);
            let before = workspaces.shown_folder().map(PathBuf::from);
            workspaces.move_project(from, to);
            (
                before,
                workspaces.shown_folder().map(PathBuf::from),
                workspaces.shown(),
            )
        };

        // Every shown project against every move: it is still the one that was shown.
        for shown in 0..4 {
            for from in 0..4 {
                for to in 0..4 {
                    let (before, after, _) = moved(Workspace::Project(shown), from, to);
                    assert_eq!(before, after, "shown {shown}, {from} to {to}");
                }
            }
        }
        // The home workspace stays shown and is not one of the places.
        let (before, after, shown) = moved(Workspace::Home, 0, 3);
        assert_eq!((before, after, shown), (None, None, Workspace::Home));
    }

    #[test]
    fn what_a_project_is_doing_and_has_open_goes_with_it() {
        let mut workspaces = open(&["c:/a", "c:/b", "c:/c"]);
        workspaces.set_run_state(Workspace::Project(0), RunState::Running);
        workspaces.set_run_state(Workspace::Project(1), RunState::Paused);
        workspaces.set_settings_open(Workspace::Project(0), true);
        workspaces.set_missing(folders(&["c:/a"]));
        workspaces.set_run_state(Workspace::Home, RunState::Running);

        workspaces.move_project(0, 2);

        assert_eq!(order(&workspaces), ["b", "c", "a"]);
        let states = [0, 1, 2].map(|at| workspaces.run_state(Workspace::Project(at)));
        assert_eq!(
            states,
            [RunState::Paused, RunState::Stopped, RunState::Running]
        );
        assert!(workspaces.settings_open(Workspace::Project(2)));
        assert!(!workspaces.settings_open(Workspace::Project(0)));
        // The mark of a folder that is not found is the folder's, not the place's.
        assert!(workspaces.is_missing(2));
        assert!(!workspaces.is_missing(0) && !workspaces.is_missing(1));
        assert_eq!(workspaces.run_state(Workspace::Home), RunState::Running);
    }

    #[test]
    fn projects_of_one_name_are_told_apart_by_where_they_lie() {
        let workspaces = open(&["c:/shop/api", "c:/bank/api", "c:/web"]);

        assert_eq!(workspaces.name(0), "api — shop");
        assert_eq!(workspaces.name(1), "api — bank");
        assert_eq!(workspaces.name(2), "web");
    }

    #[test]
    fn a_given_name_replaces_the_name_of_the_folder_on_its_tab_alone() {
        let mut workspaces = open(&["c:/shop/api", "c:/bank/api", "c:/web"]);

        assert!(workspaces.set_title(Path::new("c:/shop/api"), "  Shop backend "));

        // The words are trimmed, and stand as they are: no folder is added to them.
        assert_eq!(workspaces.name(0), "Shop backend");
        assert_eq!(
            workspaces.title(Path::new("c:/shop/api")),
            Some("Shop backend")
        );
        // The others are as they were, and the folders are not touched.
        assert_eq!(workspaces.name(1), "api — bank");
        assert_eq!(workspaces.name(2), "web");
        assert_eq!(
            workspaces.projects(),
            folders(&["c:/shop/api", "c:/bank/api", "c:/web"])
        );
    }

    #[test]
    fn blank_words_and_the_name_of_the_folder_take_the_given_name_back() {
        let mut workspaces = open(&["c:/work/web"]);
        let folder = Path::new("c:/work/web");

        assert!(workspaces.set_title(folder, "Site"));
        assert!(!workspaces.set_title(folder, "Site"));
        assert!(workspaces.set_title(folder, "   "));
        assert_eq!(workspaces.name(0), "web");
        assert!(workspaces.titles().is_empty());

        assert!(workspaces.set_title(folder, "Site"));
        assert!(workspaces.set_title(folder, "web"));
        assert!(workspaces.titles().is_empty());
        // Nothing was given, so nothing changes.
        assert!(!workspaces.set_title(folder, ""));
    }

    #[test]
    fn one_of_two_projects_of_one_name_can_be_called_by_that_name_alone() {
        let mut workspaces = open(&["c:/shop/api", "c:/bank/api"]);
        let folder = Path::new("c:/shop/api");

        // What the tab says without a given name is no name of its own.
        assert!(!workspaces.set_title(folder, "api — shop"));
        assert!(workspaces.set_title(folder, "api"));

        assert_eq!(order(&workspaces), ["api", "api — bank"]);
    }

    #[test]
    fn a_given_name_goes_with_its_project_and_waits_while_it_is_closed() {
        let mut workspaces = open(&["c:/a", "c:/b", "c:/c"]);
        workspaces.set_title(Path::new("c:/c"), "See");

        workspaces.move_project(2, 0);
        assert_eq!(order(&workspaces), ["See", "a", "b"]);

        workspaces.close(0);
        assert_eq!(order(&workspaces), ["a", "b"]);
        workspaces.open([PathBuf::from("c:/c")]);
        assert_eq!(workspaces.name(2), "See");
    }

    #[test]
    fn the_given_names_come_back_with_what_was_kept() {
        let kept = vec![(PathBuf::from("c:/a"), "Alpha".to_owned())];

        let workspaces = Workspaces::restore(folders(&["c:/a", "c:/b"]), None, kept.clone());

        assert_eq!(workspaces.name(0), "Alpha");
        assert_eq!(workspaces.name(1), "b");
        assert_eq!(workspaces.titles(), kept);
    }

    /// The names of the projects shown on the way there, the home workspace as a dash, until the
    /// way ends.
    fn walk(workspaces: &mut Workspaces, way: Way) -> Vec<String> {
        let mut seen = Vec::new();
        while workspaces.can_go(way) {
            workspaces.go(way);
            seen.push(match workspaces.shown() {
                Workspace::Home => "-".to_owned(),
                Workspace::Project(at) => workspaces.name(at),
            });
        }
        seen
    }

    #[test]
    fn the_visited_workspaces_are_gone_through_back_and_forward() {
        let mut workspaces = open(&["c:/a", "c:/b", "c:/c"]);
        workspaces.show(Workspace::Project(0));

        assert!(!workspaces.can_go(Way::Forward));
        assert_eq!(walk(&mut workspaces, Way::Back), ["c", "b", "a", "-"]);
        assert_eq!(walk(&mut workspaces, Way::Forward), ["a", "b", "c", "a"]);
        // At the end of the way nothing changes.
        workspaces.go(Way::Forward);
        assert_eq!(workspaces.shown(), Workspace::Project(0));
    }

    #[test]
    fn going_somewhere_anew_ends_the_way_forward_and_showing_the_shown_one_does_not() {
        let mut workspaces = open(&["c:/a", "c:/b", "c:/c"]);
        workspaces.go(Way::Back);
        assert_eq!(workspaces.shown(), Workspace::Project(1));

        workspaces.show(Workspace::Project(1));
        workspaces.show(Workspace::Project(9));
        assert!(workspaces.can_go(Way::Forward));

        workspaces.show(Workspace::Home);
        assert!(!workspaces.can_go(Way::Forward));
        assert_eq!(walk(&mut workspaces, Way::Back), ["b", "a", "-"]);
    }

    #[test]
    fn a_closed_project_is_left_out_of_the_way_and_no_step_leads_to_where_one_is() {
        let mut workspaces = open(&["c:/a", "c:/b"]);
        // - a b a c a, and the last one is shown.
        workspaces.show(Workspace::Project(0));
        workspaces.open([PathBuf::from("c:/c")]);
        workspaces.show(Workspace::Project(0));

        workspaces.close(1);
        workspaces.close(1);
        assert_eq!(workspaces.shown(), Workspace::Project(0));
        assert_eq!(walk(&mut workspaces, Way::Back), ["-"]);

        // The closed one was shown: the workspace in its place is not a step either.
        let mut workspaces = open(&["c:/a", "c:/b"]);
        workspaces.close(1);
        assert_eq!(workspaces.shown(), Workspace::Project(0));
        assert_eq!(walk(&mut workspaces, Way::Back), ["-"]);
        assert_eq!(walk(&mut workspaces, Way::Forward), ["a"]);
    }

    #[test]
    fn the_way_follows_projects_that_are_moved() {
        let mut workspaces = open(&["c:/a", "c:/b", "c:/c"]);
        workspaces.move_project(0, 2);

        assert_eq!(walk(&mut workspaces, Way::Back), ["b", "a", "-"]);
    }

    #[test]
    fn a_start_has_no_way_and_folders_opened_at_once_are_one_step() {
        let folders = || ["c:/a", "c:/b", "c:/c"].map(PathBuf::from);
        let workspaces = Workspaces::restore(folders().into(), Some(Path::new("c:/b")), Vec::new());
        assert!(!workspaces.can_go(Way::Back) && !workspaces.can_go(Way::Forward));

        let mut workspaces = Workspaces::default();
        workspaces.open(folders());
        assert_eq!(workspaces.shown(), Workspace::Project(2));
        assert_eq!(walk(&mut workspaces, Way::Back), ["-"]);
        // No folders: the dialog was left.
        workspaces.open([]);
        assert_eq!(workspaces.shown(), Workspace::Home);
    }

    #[test]
    fn folders_are_opened_at_a_place_among_the_others() {
        let mut workspaces = open(&["c:/a", "c:/b", "c:/c"]);
        workspaces.show(Workspace::Project(1));
        workspaces.set_run_state(Workspace::Project(1), RunState::Running);

        // One of them is open already: it stays where it is and nothing is put in its place.
        workspaces.open_at(["c:/x", "c:/c", "c:/y"].map(PathBuf::from), 1);

        let order = ["c:/a", "c:/x", "c:/y", "c:/b", "c:/c"].map(PathBuf::from);
        assert_eq!(workspaces.projects(), order);
        assert_eq!(workspaces.shown(), Workspace::Project(2));
        assert_eq!(
            workspaces.run_state(Workspace::Project(3)),
            RunState::Running
        );
        // All at once are one step, from the one that was shown, which moved over.
        workspaces.go(Way::Back);
        assert_eq!(workspaces.shown(), Workspace::Project(3));
    }

    #[test]
    fn opening_at_a_place_shows_a_folder_that_is_open_and_takes_a_place_too_far_as_the_end() {
        let mut workspaces = open(&["c:/a", "c:/b"]);

        workspaces.open_at([PathBuf::from("c:/a")], 2);
        assert_eq!(workspaces.shown(), Workspace::Project(0));
        assert_eq!(workspaces.projects().len(), 2);

        workspaces.open_at([PathBuf::from("c:/z")], 9);
        assert_eq!(workspaces.shown(), Workspace::Project(2));

        workspaces.open_at([], 0);
        assert_eq!(workspaces.shown(), Workspace::Project(2));
    }

    #[test]
    fn only_so_many_visits_are_remembered() {
        let mut workspaces = open(&["c:/a"]);
        for _ in 0..MOST_VISITS {
            workspaces.show(Workspace::Home);
            workspaces.show(Workspace::Project(0));
        }

        assert_eq!(walk(&mut workspaces, Way::Back).len(), MOST_VISITS);
    }
}
