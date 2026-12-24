//! Where Cronus keeps what it writes for the person: the folder `.cronus` in their home folder.
//!
//! Directly in it lies what may be copied to another computer; in the folder `local` lies what is
//! true on this device only. No other module joins a path under it.

use std::ffi::OsString;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::{env, fs, process};

/// The name of the folder in the home folder of the person.
const FOLDER: &str = ".cronus";
/// The variable that names another folder in its place.
const NAMED_BY: &str = "CRONUS_HOME";
/// The part of the folder that stays on the device.
const LOCAL: &str = "local";

const SETTINGS: &str = "settings.json";
const INTERFACE: &str = "interface.ron";
const PROJECTS: &str = "projects.json";
const WINDOW: &str = "window.json";
const COMMENTS: &str = "comments.json";
const UPDATES: &str = "updates.json";
const INSTALLERS: &str = "updates";

/// What versions before the folder kept in the application data of the system, by where it belongs.
const EARLIER_TRAVELLING: [&str; 2] = [SETTINGS, INTERFACE];
const EARLIER_LOCAL: [&str; 3] = [PROJECTS, WINDOW, COMMENTS];
/// The folders with the pictures of the projects and of the comments, each beside its file.
const EARLIER_PICTURES: [&str; 2] = ["pictures", "comments"];

/// Keeps out of version control what is of this device, and what programs leave for a moment.
const IGNORED: &str = "/local/\n*.lock\n*.tmp\n";

/// The person's folder, and where each file lies in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Places {
    root: PathBuf,
}

impl Places {
    /// The places under a folder of any name.
    pub fn at(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// What the person chose for the whole of Cronus.
    pub fn settings(&self) -> PathBuf {
        self.root.join(SETTINGS)
    }

    /// The shape of the interface, set by hand.
    pub fn interface(&self) -> PathBuf {
        self.root.join(INTERFACE)
    }

    /// The open projects. The copies of their pictures lie beside it.
    pub fn projects(&self) -> PathBuf {
        self.local(PROJECTS)
    }

    /// How the window was left.
    pub fn window(&self) -> PathBuf {
        self.local(WINDOW)
    }

    /// The comments on the interface. Their pictures lie beside it.
    pub fn comments(&self) -> PathBuf {
        self.local(COMMENTS)
    }

    /// When Cronus last looked for a new version, and which one can be gone back to.
    pub fn updates(&self) -> PathBuf {
        self.local(UPDATES)
    }

    /// The folder of the installers that are kept for that.
    pub fn installers(&self) -> PathBuf {
        self.local(INSTALLERS)
    }

    fn local(&self, name: &str) -> PathBuf {
        self.root.join(LOCAL).join(name)
    }
}

/// The places of the person, ready to be used. Each program asks once, at its start, before it
/// reads anything: what an earlier version kept elsewhere is copied here first.
///
/// Nothing when the system names no home folder, or when that copying failed: a program that saved
/// something then would keep the next start from trying again.
pub fn ready() -> Option<Places> {
    let earlier = env::var_os("LOCALAPPDATA").map(|data| PathBuf::from(data).join("Cronus"));
    ready_from(env::var_os(NAMED_BY), env::home_dir(), earlier)
}

fn ready_from(
    named: Option<OsString>,
    home: Option<PathBuf>,
    earlier: Option<PathBuf>,
) -> Option<Places> {
    let named = named.filter(|named| !named.is_empty()).map(PathBuf::from);
    let (places, earlier) = match named {
        // A folder for a trial begins empty.
        Some(named) if named.is_absolute() => (Places::at(named), None),
        refused => {
            if let Some(refused) = refused {
                tracing::warn!(
                    ?refused,
                    "CRONUS_HOME is not a complete path; it is not used"
                );
            }
            let home = home.filter(|home| home.is_absolute())?;
            (Places::at(home.join(FOLDER)), earlier)
        }
    };
    if let Some(earlier) = earlier {
        match carry_over(&earlier, &places) {
            Ok(true) => {
                tracing::info!(from = ?earlier, to = ?places.root, "the kept files were copied");
            }
            Ok(false) => {}
            Err(error) => {
                tracing::error!(%error, from = ?earlier, to = ?places.root,
                    "the kept files could not be copied; nothing is kept until the next start");
                return None;
            }
        }
    }
    if let Err(error) = make(&places.root) {
        // What is there can still be read, and each writing tells its own failure.
        tracing::warn!(%error, folder = ?places.root, "the folder of the person cannot be made");
    }
    Some(places)
}

/// Makes the folder and the file for version control; one that is there is left as it is.
fn make(root: &Path) -> io::Result<()> {
    fs::create_dir_all(root)?;
    match fs::File::create_new(root.join(".gitignore")) {
        Ok(mut file) => file.write_all(IGNORED.as_bytes()),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(error),
    }
}

/// Copies what an earlier version kept in `earlier`, when the folder of the person is not there
/// yet, and says whether it did. The folder appears with all of it or not at all, and `earlier` is
/// only read.
fn carry_over(earlier: &Path, places: &Places) -> io::Result<bool> {
    if fs::exists(&places.root)? {
        return Ok(false);
    }
    let is_there = |name: &str| earlier.join(name).is_file();
    if !EARLIER_TRAVELLING
        .iter()
        .chain(&EARLIER_LOCAL)
        .any(|name| is_there(name))
    {
        return Ok(false);
    }

    // Beside the folder, so that giving it its name is one step, and never shared by two.
    static DRAFTS: AtomicU32 = AtomicU32::new(0);
    let number = DRAFTS.fetch_add(1, Ordering::Relaxed);
    let mut draft = places.root.clone().into_os_string();
    draft.push(format!("-{}-{number}.tmp", process::id()));
    let draft = PathBuf::from(draft);
    let copied = copy_all(earlier, &Places::at(draft.clone()))
        .and_then(|()| fs::rename(&draft, &places.root));
    let Err(error) = copied else {
        return Ok(true);
    };
    let _ = fs::remove_dir_all(&draft);
    // Another program of Cronus that started at the same moment was first.
    if fs::exists(&places.root)? {
        return Ok(false);
    }
    Err(error)
}

fn copy_all(earlier: &Path, draft: &Places) -> io::Result<()> {
    let local = draft.root.join(LOCAL);
    fs::create_dir_all(&local)?;
    for name in EARLIER_TRAVELLING {
        copy_file(&earlier.join(name), &draft.root.join(name))?;
    }
    for name in EARLIER_LOCAL {
        copy_file(&earlier.join(name), &local.join(name))?;
    }
    for name in EARLIER_PICTURES {
        copy_files(&earlier.join(name), &local.join(name))?;
    }
    Ok(())
}

/// Copies one file; one that is not there is left out.
fn copy_file(from: &Path, to: &Path) -> io::Result<()> {
    match fs::copy(from, to) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        copied => copied.map(drop),
    }
}

/// Copies the files directly in a folder; one that is not there is left out.
fn copy_files(from: &Path, to: &Path) -> io::Result<()> {
    let entries = match fs::read_dir(from) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        entries => entries?,
    };
    fs::create_dir_all(to)?;
    for entry in entries {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            copy_file(&entry.path(), &to.join(entry.file_name()))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};
    use std::{fs, thread};

    use super::{FOLDER, IGNORED, Places, carry_over, ready_from};

    /// A home folder and an earlier place of one test, removed when the test ends.
    struct Device(PathBuf);

    impl Device {
        fn new(name: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("cronus-places-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(path.join("home")).unwrap();
            fs::create_dir_all(path.join("earlier")).unwrap();
            Self(path)
        }

        /// With every file an earlier version could have left, and what is not to be copied.
        fn used(name: &str) -> Self {
            let device = Self::new(name);
            for (file, holds) in [
                ("settings.json", "settings"),
                ("interface.ron", "interface"),
                ("projects.json", "projects"),
                ("window.json", "window"),
                ("comments.json", "comments"),
                ("settings.lock", ""),
                ("settings.12.tmp", "half"),
                ("pictures/a.png", "a picture"),
                ("comments/1.png", "a comment"),
                ("Logs/old.log", "of the previous generation"),
            ] {
                let path = device.earlier().join(file);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, holds).unwrap();
            }
            device
        }

        fn home(&self) -> PathBuf {
            self.0.join("home")
        }

        fn earlier(&self) -> PathBuf {
            self.0.join("earlier")
        }

        fn root(&self) -> PathBuf {
            self.home().join(FOLDER)
        }

        /// The places as a program finds them that starts on this device.
        fn start(&self, named: Option<&str>) -> Option<Places> {
            ready_from(
                named.map(Into::into),
                Some(self.home()),
                Some(self.earlier()),
            )
        }
    }

    impl Drop for Device {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// Every file under a folder with what it holds.
    fn files(folder: &Path) -> BTreeMap<String, String> {
        fn walk(top: &Path, folder: &Path, found: &mut BTreeMap<String, String>) {
            for entry in fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(top, &path, found);
                } else {
                    let name = path.strip_prefix(top).unwrap().to_str().unwrap();
                    found.insert(name.replace('\\', "/"), fs::read_to_string(&path).unwrap());
                }
            }
        }
        let mut found = BTreeMap::new();
        walk(folder, folder, &mut found);
        found
    }

    #[test]
    fn what_travels_lies_apart_from_what_stays() {
        let root = PathBuf::from("person");
        let places = Places::at(root.clone());
        let local = root.join("local");

        assert_eq!(places.settings(), root.join("settings.json"));
        assert_eq!(places.interface(), root.join("interface.ron"));
        assert_eq!(places.projects(), local.join("projects.json"));
        assert_eq!(places.updates(), local.join("updates.json"));
        assert_eq!(places.installers(), local.join("updates"));
        assert_eq!(places.window(), local.join("window.json"));
        assert_eq!(places.comments(), local.join("comments.json"));
    }

    #[test]
    fn a_first_start_makes_the_folder_and_keeps_the_local_part_out_of_version_control() {
        let device = Device::new("first");
        let places = device.start(None).unwrap();

        assert_eq!(places.root(), device.root());
        assert_eq!(files(&device.root())[".gitignore"], IGNORED);
        assert_eq!(files(&device.root()).len(), 1);

        fs::write(device.root().join(".gitignore"), "mine").unwrap();
        device.start(None).unwrap();
        assert_eq!(files(&device.root())[".gitignore"], "mine");
    }

    #[test]
    fn the_variable_names_another_folder_and_only_a_complete_path_counts() {
        let device = Device::used("variable");
        let other = device.0.join("other");

        let places = device.start(other.to_str()).unwrap();
        assert_eq!(places.root(), other);
        // A trial begins empty and touches nothing of the person.
        assert_eq!(files(&other).len(), 1);
        assert!(!device.root().exists());

        for refused in ["here", ""] {
            assert_eq!(
                device.start(Some(refused)).unwrap().root(),
                device.root(),
                "{refused:?}"
            );
        }
        assert_eq!(ready_from(None, None, None), None);
    }

    #[test]
    fn the_earlier_files_are_copied_to_where_they_belong_and_left_as_they_were() {
        let device = Device::used("copied");
        let before = files(&device.earlier());

        device.start(None).unwrap();

        let expected = [
            (".gitignore", IGNORED),
            ("settings.json", "settings"),
            ("interface.ron", "interface"),
            ("local/projects.json", "projects"),
            ("local/window.json", "window"),
            ("local/comments.json", "comments"),
            ("local/pictures/a.png", "a picture"),
            ("local/comments/1.png", "a comment"),
        ]
        .map(|(name, holds)| (name.to_owned(), holds.to_owned()));
        assert_eq!(files(&device.root()), BTreeMap::from(expected));
        assert_eq!(files(&device.earlier()), before);
        // No draft is left beside the folder.
        assert_eq!(fs::read_dir(device.home()).unwrap().count(), 1);
    }

    #[test]
    fn the_earlier_place_is_taken_over_once() {
        let device = Device::used("once");
        let places = device.start(None).unwrap();
        fs::remove_file(places.settings()).unwrap();
        fs::write(places.projects(), "newer").unwrap();

        device.start(None).unwrap();

        assert!(!places.settings().exists());
        assert_eq!(fs::read_to_string(places.projects()).unwrap(), "newer");
    }

    #[test]
    fn a_folder_that_is_there_is_the_persons_even_when_it_is_empty() {
        let device = Device::used("empty");
        fs::create_dir(device.root()).unwrap();

        let places = Places::at(device.root());
        assert!(!carry_over(&device.earlier(), &places).unwrap());
        assert!(files(&device.root()).is_empty());
    }

    #[test]
    fn a_part_of_the_files_is_enough_and_nothing_known_is_nothing_to_copy() {
        let device = Device::new("part");
        fs::create_dir_all(device.earlier().join("Logs")).unwrap();
        let places = Places::at(device.root());
        assert!(!carry_over(&device.earlier(), &places).unwrap());
        assert!(!carry_over(&device.0.join("gone"), &places).unwrap());
        assert!(!device.root().exists());

        fs::write(device.earlier().join("projects.json"), "projects").unwrap();
        assert!(carry_over(&device.earlier(), &places).unwrap());
        assert_eq!(files(&device.root()).len(), 1);
    }

    #[test]
    fn a_copying_that_fails_leaves_no_folder_and_the_next_start_does_it_anew() {
        let device = Device::used("fails");
        // A file where a folder is expected: found after others were copied.
        let pictures = device.earlier().join("pictures");
        fs::remove_dir_all(&pictures).unwrap();
        fs::write(&pictures, "not a folder").unwrap();

        assert_eq!(device.start(None), None);
        assert_eq!(fs::read_dir(device.home()).unwrap().count(), 0);

        fs::remove_file(&pictures).unwrap();
        let places = device.start(None).unwrap();
        assert_eq!(fs::read_to_string(places.settings()).unwrap(), "settings");
    }

    #[test]
    fn of_programs_that_start_at_once_each_finds_the_whole_folder() {
        let device = Device::used("at-once");
        let places = Places::at(device.root());
        let first = thread::scope(|scope| {
            let programs: Vec<_> = (0..4)
                .map(|_| {
                    scope.spawn(|| {
                        let copied = carry_over(&device.earlier(), &places).unwrap();
                        assert_eq!(files(&device.root()).len(), 7);
                        copied
                    })
                })
                .collect();
            let copied = programs.into_iter().map(|program| program.join().unwrap());
            copied.filter(|copied| *copied).count()
        });
        assert_eq!(first, 1);
        assert_eq!(fs::read_dir(device.home()).unwrap().count(), 1);
    }
}
