//! The installers that are kept on the device: that of the version to go to, and that of the version
//! to come back to. Nothing here is believed for lying here: whatever is used is checked again
//! against the list the product signed, which is kept beside them.

use std::fs::{self, File};
use std::io::{self, Read, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, SystemTime};
use std::{error, fmt};

use cronus_core::kept_file;
use semver::Version;
use serde_json::{Map, Value, json};

use crate::list::{Installer, Interrupted, List, Refusal};
use crate::look::{Failure, Offer, Received, Source};
use crate::origin::KEY;

/// What the files hold, for the log.
const HOLDS: &str = "what is known of the updates";
const HOLDS_LIST: &str = "the kept list of releases";
/// The list with its signature, as it was received.
const LIST: &str = "releases.json";

/// The version that was asked for, and the one it was asked from, until a start sees what came of it.
const REPLACING: &str = "replacing";
/// The version to go back to, and the one from which there is this way back.
const BEFORE: &str = "before";
/// The version the person went back from.
const LEFT: &str = "left";

/// How long a file that was not received whole is let lie: another window may be receiving it.
const ABANDONED_AFTER: Duration = Duration::from_secs(24 * 60 * 60);

/// Why a version was not brought in.
#[derive(Debug)]
pub enum Trouble {
    /// The person gave it up.
    Cancelled,
    /// It is not what the product published. It was deleted.
    Refused(Refusal),
    /// It could not be reached.
    Unreachable(Failure),
    /// It could not be kept on the device, or read from it.
    NotKept(io::Error),
    /// There is no installer of it for this computer.
    NoInstaller,
    /// The installer did not begin, or ended before anything was replaced.
    NotInstalled(String),
}

impl fmt::Display for Trouble {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cancelled => f.write_str("it was given up"),
            Self::Refused(refusal) => refusal.fmt(f),
            Self::Unreachable(error) => write!(f, "it could not be reached: {error}"),
            Self::NotKept(error) => write!(f, "it could not be kept: {error}"),
            Self::NoInstaller => f.write_str("there is no installer of it for this computer"),
            Self::NotInstalled(why) => write!(f, "it was not installed: {why}"),
        }
    }
}

impl error::Error for Trouble {}

/// How far the receiving is, and the way to give it up from elsewhere.
#[derive(Debug, Default)]
pub struct Progress {
    received: AtomicU64,
    whole: AtomicU64,
    cancelled: AtomicBool,
}

impl Progress {
    /// The part that is received, from 0 to 1.
    pub fn part(&self) -> f32 {
        let whole = self.whole.load(Ordering::Relaxed);
        if whole == 0 {
            return 0.0;
        }
        #[expect(
            clippy::cast_precision_loss,
            clippy::cast_possible_truncation,
            reason = "a part of a bar on a display"
        )]
        let part = (self.received.load(Ordering::Relaxed) as f64 / whole as f64) as f32;
        part.min(1.0)
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }
}

/// A file on its way, counted and given up when it is told to.
struct Watched<'a> {
    source: Box<dyn Read>,
    progress: &'a Progress,
}

impl Read for Watched<'_> {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        if self.progress.is_cancelled() {
            return Err(io::Error::other("given up"));
        }
        let read = self.source.read(into)?;
        self.progress
            .received
            .fetch_add(read as u64, Ordering::Relaxed);
        Ok(read)
    }
}

/// What a start learns of the updates.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settled {
    /// The version that was asked for and does not run.
    pub failed: Option<Version>,
    /// The version there is a way back to.
    pub before: Option<Version>,
}

/// An installer that was checked and is held: until it is let go nobody can put another in its place.
#[derive(Debug)]
pub struct Checked {
    pub path: PathBuf,
    _held: File,
}

/// The folder of the installers and the file with what is known of them.
#[derive(Clone, Debug)]
pub struct Store {
    folder: PathBuf,
    record: PathBuf,
}

impl Store {
    pub fn new(folder: PathBuf, record: PathBuf) -> Self {
        Self { folder, record }
    }

    pub(crate) fn folder(&self) -> &Path {
        &self.folder
    }

    /// Sees at the start of a program what came of the last replacing, and throws away the installers
    /// no way leads to any more.
    pub fn settle(&self, running: &Version) -> Settled {
        self.settle_with(KEY, running)
    }

    fn settle_with(&self, key: Option<&str>, running: &Version) -> Settled {
        if !self.record.exists() {
            return Settled::default();
        }
        let (failed, before) = kept_file::alone(&self.record, || {
            let mut kept = kept_file::read(&self.record, HOLDS);
            let earlier = kept.clone();
            let failed = learn(&mut kept, running);
            if kept != earlier
                && let Err(error) = kept_file::write(&self.record, kept.clone())
            {
                tracing::warn!(%error, "what came of the replacing could not be kept");
            }
            (failed, pair(&kept, BEFORE).map(|(before, _)| before))
        });
        // Only a version whose installer is there and stands in the kept list can be gone back to.
        let before = before
            .filter(|before| self.file(before).is_file() && self.installer(key, before).is_ok());
        self.clean(running, before.as_ref());
        Settled { failed, before }
    }

    /// The version the person went back from.
    pub fn left(&self) -> Option<Version> {
        version(kept_file::read(&self.record, HOLDS).get(LEFT))
    }

    /// Receives the installer of the offered version and, for the way back, that of the running one,
    /// unless they are there.
    pub fn fetch(
        &self,
        source: &dyn Source,
        offer: &Offer,
        progress: &Progress,
    ) -> Result<(), Trouble> {
        let wanted = offer.release.installer().ok_or(Trouble::NoInstaller)?;
        let mut missing = vec![(&offer.release.version, wanted)];
        match offer
            .current
            .as_ref()
            .and_then(|current| Some((&current.version, current.installer()?)))
        {
            Some(current) => missing.push(current),
            None => tracing::warn!("the list has no installer of the running version"),
        }
        missing.retain(|(version, installer)| self.check(version, installer).is_err());

        let whole = missing.iter().map(|(_, installer)| installer.length).sum();
        progress.whole.store(whole, Ordering::Relaxed);
        fs::create_dir_all(&self.folder).map_err(Trouble::NotKept)?;
        for (version, installer) in missing {
            self.receive(source, version, installer, progress)?;
        }
        // Last: until all is there, the way back is that of the list before.
        self.keep_list(&offer.signed)
    }

    fn receive(
        &self,
        source: &dyn Source,
        version: &Version,
        installer: &Installer,
        progress: &Progress,
    ) -> Result<(), Trouble> {
        let path = self.file(version);
        let draft = path.with_extension(format!("{}.tmp", std::process::id()));
        let received = (|| {
            let file = source
                .file(&installer.address)
                .map_err(Trouble::Unreachable)?;
            let mut into = File::create(&draft).map_err(Trouble::NotKept)?;
            let watched = Watched {
                source: file,
                progress,
            };
            installer
                .receive(watched, &mut into)
                .map_err(|end| match end {
                    Interrupted::Refused(refusal) => Trouble::Refused(refusal),
                    Interrupted::Lost(error) => Trouble::Unreachable(error.into()),
                    Interrupted::NotKept(error) => Trouble::NotKept(error),
                })?;
            into.flush()
                .and_then(|()| into.sync_all())
                .map_err(Trouble::NotKept)?;
            drop(into);
            fs::rename(&draft, &path).map_err(Trouble::NotKept)
        })();
        if received.is_err() {
            let _ = fs::remove_file(&draft);
        }
        if progress.is_cancelled() {
            return Err(Trouble::Cancelled);
        }
        received
    }

    /// The kept installer of a version, checked and held.
    pub(crate) fn open(&self, version: &Version) -> Result<Checked, Trouble> {
        self.open_with(KEY, version)
    }

    fn open_with(&self, key: Option<&str>, version: &Version) -> Result<Checked, Trouble> {
        let checked = self.check(version, &self.installer(key, version)?);
        if let Err(Trouble::Refused(_)) = checked {
            let _ = fs::remove_file(self.file(version));
        }
        checked
    }

    fn check(&self, version: &Version, installer: &Installer) -> Result<Checked, Trouble> {
        let path = self.file(version);
        let held = hold(&path).map_err(Trouble::NotKept)?;
        match installer.receive(&held, &mut io::sink()) {
            Ok(()) => Ok(Checked { path, _held: held }),
            Err(Interrupted::Refused(refusal)) => Err(Trouble::Refused(refusal)),
            Err(Interrupted::Lost(error) | Interrupted::NotKept(error)) => {
                Err(Trouble::NotKept(error))
            }
        }
    }

    /// What the kept list, its signature checked again, says of the installer of a version.
    fn installer(&self, key: Option<&str>, version: &Version) -> Result<Installer, Trouble> {
        let kept = kept_file::read(&self.folder.join(LIST), HOLDS_LIST);
        let text = |name| kept.get(name).and_then(Value::as_str).unwrap_or_default();
        let key = key.ok_or(Trouble::Refused(Refusal::NoKey))?;
        let list = List::signed(text("list").as_bytes(), text("signature"), key)
            .map_err(Trouble::Refused)?;
        list.find(version)
            .and_then(|release| release.installer())
            .cloned()
            .ok_or(Trouble::NoInstaller)
    }

    fn keep_list(&self, signed: &Received) -> Result<(), Trouble> {
        let mut kept = Map::new();
        // It was read as JSON already, so it is text.
        kept.insert("list".into(), String::from_utf8_lossy(&signed.list).into());
        kept.insert("signature".into(), signed.signature.as_str().into());
        kept_file::write(&self.folder.join(LIST), kept).map_err(Trouble::NotKept)
    }

    /// Writes down that another version was asked for, for the next start to see.
    pub(crate) fn ask(&self, running: &Version, wanted: &Version) -> io::Result<()> {
        self.change(|kept| {
            kept.insert(
                REPLACING.into(),
                json!({ "version": wanted.to_string(), "of": running.to_string() }),
            );
        })
    }

    /// Takes that back: the program that asked goes on running.
    pub(crate) fn ask_no_more(&self) -> io::Result<()> {
        self.change(|kept| {
            kept.remove(REPLACING);
        })
    }

    fn change(&self, change: impl FnOnce(&mut Map<String, Value>)) -> io::Result<()> {
        kept_file::alone(&self.record, || {
            let mut kept = kept_file::read(&self.record, HOLDS);
            change(&mut kept);
            kept_file::write(&self.record, kept)
        })
    }

    fn file(&self, version: &Version) -> PathBuf {
        self.folder.join(format!("cronus-{version}.exe"))
    }

    /// Deletes every installer but that of the running version and that of the way back.
    fn clean(&self, running: &Version, before: Option<&Version>) {
        let Ok(entries) = fs::read_dir(&self.folder) else {
            return;
        };
        let wanted: Vec<_> = [Some(running), before]
            .into_iter()
            .flatten()
            .map(|version| self.file(version))
            .collect();
        for path in entries.flatten().map(|entry| entry.path()) {
            let is_done = match path.extension().and_then(|end| end.to_str()) {
                Some("exe") => !wanted.contains(&path),
                Some("tmp") => is_abandoned(&path),
                _ => false,
            };
            if is_done && let Err(error) = fs::remove_file(&path) {
                tracing::warn!(%error, ?path, "an installer that is not needed stays");
            }
        }
    }
}

/// Goes on from what was kept to what holds while `running` runs. Gives the version that was asked
/// for and did not come.
fn learn(kept: &mut Map<String, Value>, running: &Version) -> Option<Version> {
    let mut failed = None;
    let asked = pair(kept, REPLACING);
    kept.remove(REPLACING);
    match asked {
        Some((wanted, from)) if wanted == *running => {
            if from < *running {
                kept.insert(
                    BEFORE.into(),
                    json!({ "version": from.to_string(), "of": running.to_string() }),
                );
            } else {
                kept.remove(BEFORE);
                kept.insert(LEFT.into(), from.to_string().into());
            }
        }
        Some((wanted, _)) => failed = Some(wanted),
        None => {}
    }
    // Somebody else may have installed another version since.
    if pair(kept, BEFORE).is_none_or(|(_, of)| of != *running) {
        kept.remove(BEFORE);
    }
    if version(kept.get(LEFT)).is_none_or(|left| left <= *running) {
        kept.remove(LEFT);
    }
    failed
}

fn version(value: Option<&Value>) -> Option<Version> {
    Version::parse(value?.as_str()?).ok()
}

fn pair(kept: &Map<String, Value>, key: &str) -> Option<(Version, Version)> {
    let pair = kept.get(key)?;
    Some((version(pair.get("version"))?, version(pair.get("of"))?))
}

fn is_abandoned(path: &Path) -> bool {
    fs::metadata(path)
        .and_then(|data| data.modified())
        .is_ok_and(|changed| {
            SystemTime::now()
                .duration_since(changed)
                .is_ok_and(|age| age > ABANDONED_AFTER)
        })
}

/// Opens a file so that nobody can write to it, rename it or delete it meanwhile.
#[cfg(windows)]
fn hold(path: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt as _;

    const SHARE_READ: u32 = 1;
    File::options().read(true).share_mode(SHARE_READ).open(path)
}

#[cfg(not(windows))]
fn hold(path: &Path) -> io::Result<File> {
    File::open(path)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::fs;
    use std::io::{self, Read};
    use std::path::PathBuf;
    use std::sync::Arc;

    use semver::Version;

    use super::{Progress, Settled, Store, Trouble, hold};
    use crate::list::tests::{Signer, list};
    use crate::list::{List, Refusal};
    use crate::look::{Failure, Offer, Received, Source};

    /// What each installer of the lists of the tests holds.
    const INSTALLER: &[u8] = b"hello";

    fn version(text: &str) -> Version {
        Version::parse(text).unwrap()
    }

    /// A server that has the same file at each address, and tells which were asked for.
    struct Server {
        holds: &'static [u8],
        asked: RefCell<Vec<String>>,
        /// Given up by the person when so many were asked for.
        cancelled_at: Option<(usize, Arc<Progress>)>,
    }

    impl Server {
        fn with(holds: &'static [u8]) -> Self {
            Self {
                holds,
                asked: RefCell::default(),
                cancelled_at: None,
            }
        }

        fn asked(&self) -> usize {
            self.asked.borrow().len()
        }
    }

    impl Source for Server {
        fn newest(&self) -> Result<Option<Received>, Failure> {
            Ok(None)
        }

        fn file(&self, address: &str) -> Result<Box<dyn Read>, Failure> {
            self.asked.borrow_mut().push(address.to_owned());
            if let Some((at, progress)) = &self.cancelled_at
                && self.asked() == *at
            {
                progress.cancel();
            }
            Ok(Box::new(self.holds))
        }
    }

    /// A store of one test, with a key of its own. It is removed when the test ends.
    struct Trial {
        folder: PathBuf,
        store: Store,
        signer: Signer,
        key: String,
    }

    impl Drop for Trial {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.folder);
        }
    }

    impl Trial {
        fn new(name: &str) -> Self {
            let folder =
                std::env::temp_dir().join(format!("cronus-store-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&folder);
            let signer = Signer::new();
            Self {
                store: Store::new(folder.join("updates"), folder.join("updates.json")),
                folder,
                key: signer.key(),
                signer,
            }
        }

        fn offer(&self, wanted: &str, running: &str) -> Offer {
            let text = list(&["0.1.0", "0.2.0", "0.3.0"]);
            let signature = self.signer.sign(&text);
            let list = List::signed(text.as_bytes(), &signature, &self.key).unwrap();
            Offer {
                release: list.find(&version(wanted)).unwrap().clone(),
                current: list.find(&version(running)).cloned(),
                signed: Arc::new(Received {
                    list: text.into_bytes(),
                    signature,
                }),
            }
        }

        fn fetch(&self, wanted: &str, running: &str) {
            let server = Server::with(INSTALLER);
            self.store
                .fetch(&server, &self.offer(wanted, running), &Progress::default())
                .unwrap();
        }

        fn settle(&self, running: &str) -> Settled {
            self.store.settle_with(Some(&self.key), &version(running))
        }

        fn ask(&self, running: &str, wanted: &str) {
            self.store.ask(&version(running), &version(wanted)).unwrap();
        }

        /// The installers that lie in the folder.
        fn kept(&self) -> Vec<String> {
            let mut names: Vec<_> = fs::read_dir(&self.store.folder)
                .unwrap()
                .map(|entry| entry.unwrap().file_name().into_string().unwrap())
                .filter(|name| name.starts_with("cronus-"))
                .collect();
            names.sort();
            names
        }
    }

    #[test]
    fn an_update_and_the_way_back() {
        let trial = Trial::new("both-ways");
        assert_eq!(trial.settle("0.1.0"), Settled::default());
        trial.fetch("0.2.0", "0.1.0");
        assert_eq!(trial.kept(), ["cronus-0.1.0.exe", "cronus-0.2.0.exe"]);

        trial.ask("0.1.0", "0.2.0");
        let after = Settled {
            failed: None,
            before: Some(version("0.1.0")),
        };
        assert_eq!(trial.settle("0.2.0"), after);
        // Each later start knows the same.
        assert_eq!(trial.settle("0.2.0"), after);
        assert_eq!(trial.store.left(), None);

        trial.ask("0.2.0", "0.1.0");
        assert_eq!(trial.settle("0.1.0"), Settled::default());
        assert_eq!(trial.store.left(), Some(version("0.2.0")));
        assert_eq!(trial.kept(), ["cronus-0.1.0.exe"]);

        // A still newer one ends it, and the installer that is there is not received again.
        let server = Server::with(INSTALLER);
        let offer = trial.offer("0.3.0", "0.1.0");
        trial
            .store
            .fetch(&server, &offer, &Progress::default())
            .unwrap();
        assert_eq!(server.asked(), 1);
        trial.ask("0.1.0", "0.3.0");
        assert_eq!(trial.settle("0.3.0").before, Some(version("0.1.0")));
        assert_eq!(trial.store.left(), None);
    }

    #[test]
    fn a_replacing_that_did_not_come_about_is_told_once() {
        let trial = Trial::new("failed");
        trial.fetch("0.2.0", "0.1.0");
        trial.ask("0.1.0", "0.2.0");

        assert_eq!(trial.settle("0.1.0").failed, Some(version("0.2.0")));
        assert_eq!(trial.settle("0.1.0"), Settled::default());

        trial.ask("0.1.0", "0.2.0");
        trial.store.ask_no_more().unwrap();
        assert_eq!(trial.settle("0.1.0"), Settled::default());
    }

    #[test]
    fn a_failed_way_back_can_be_gone_again() {
        let trial = Trial::new("back-failed");
        trial.fetch("0.2.0", "0.1.0");
        trial.ask("0.1.0", "0.2.0");
        trial.settle("0.2.0");

        trial.ask("0.2.0", "0.1.0");

        assert_eq!(
            trial.settle("0.2.0"),
            Settled {
                failed: Some(version("0.1.0")),
                before: Some(version("0.1.0")),
            }
        );
    }

    #[test]
    fn a_version_somebody_else_installed_has_no_way_back() {
        let trial = Trial::new("else");
        trial.fetch("0.2.0", "0.1.0");
        trial.ask("0.1.0", "0.2.0");
        trial.settle("0.2.0");

        assert_eq!(trial.settle("0.3.0"), Settled::default());
        assert_eq!(trial.settle("0.2.0"), Settled::default());

        // An older one, too.
        trial.fetch("0.2.0", "0.1.0");
        trial.ask("0.1.0", "0.2.0");
        assert!(trial.settle("0.2.0").before.is_some());
        assert_eq!(trial.settle("0.1.5"), Settled::default());
    }

    #[test]
    fn a_file_that_is_not_the_published_one_is_deleted_and_the_rest_stays() {
        for (holds, name) in [(&b"hellp"[..], "other"), (&b"hello and more"[..], "longer")] {
            let trial = Trial::new(name);
            let server = Server::with(holds);

            let end = trial.store.fetch(
                &server,
                &trial.offer("0.2.0", "0.1.0"),
                &Progress::default(),
            );

            assert!(matches!(end, Err(Trouble::Refused(_))), "{name}");
            assert_eq!(server.asked(), 1);
            assert_eq!(trial.kept(), [""; 0]);
        }
    }

    #[test]
    fn a_kept_installer_that_was_changed_is_not_used() {
        let trial = Trial::new("changed");
        trial.fetch("0.2.0", "0.1.0");
        let open = |wanted| trial.store.open_with(Some(&trial.key), &version(wanted));
        assert!(open("0.1.0").unwrap().path.ends_with("cronus-0.1.0.exe"));

        fs::write(trial.store.file(&version("0.2.0")), "hellp").unwrap();
        assert!(matches!(
            open("0.2.0"),
            Err(Trouble::Refused(Refusal::Digest))
        ));
        assert_eq!(trial.kept(), ["cronus-0.1.0.exe"]);

        // Nor does another list make another file right.
        let list = trial.store.folder.join("releases.json");
        let changed = fs::read_to_string(&list)
            .unwrap()
            .replace("2cf24d", "2cf24e");
        fs::write(&list, changed).unwrap();
        assert!(matches!(
            open("0.1.0"),
            Err(Trouble::Refused(Refusal::Signature(_)))
        ));
        assert!(matches!(
            trial.store.open_with(None, &version("0.1.0")),
            Err(Trouble::Refused(Refusal::NoKey))
        ));
    }

    #[test]
    fn a_way_back_without_its_installer_is_none() {
        let trial = Trial::new("gone");
        trial.fetch("0.2.0", "0.1.0");
        trial.ask("0.1.0", "0.2.0");
        fs::remove_file(trial.store.file(&version("0.1.0"))).unwrap();

        assert_eq!(trial.settle("0.2.0"), Settled::default());
    }

    #[test]
    fn a_way_back_the_kept_list_does_not_name_is_none() {
        let trial = Trial::new("not-listed");
        trial.fetch("0.2.0", "0.1.0");
        trial.ask("0.1.0", "0.2.0");
        fs::remove_file(trial.store.folder.join("releases.json")).unwrap();

        assert_eq!(trial.settle("0.2.0"), Settled::default());
    }

    #[test]
    fn nothing_is_received_before_it_began() {
        assert!(Progress::default().part() < f32::EPSILON);
    }

    #[test]
    fn a_receiving_that_was_given_up_can_be_begun_again() {
        let trial = Trial::new("cancelled");
        let progress = Arc::new(Progress::default());
        let server = Server {
            cancelled_at: Some((2, Arc::clone(&progress))),
            ..Server::with(INSTALLER)
        };

        let end = trial
            .store
            .fetch(&server, &trial.offer("0.2.0", "0.1.0"), &progress);

        assert!(matches!(end, Err(Trouble::Cancelled)));
        assert!((progress.part() - 0.5).abs() < f32::EPSILON);
        // What was there whole stays, and nothing half does.
        assert_eq!(trial.kept(), ["cronus-0.2.0.exe"]);
        trial.fetch("0.2.0", "0.1.0");
        assert_eq!(trial.kept(), ["cronus-0.1.0.exe", "cronus-0.2.0.exe"]);
    }

    #[test]
    fn a_connection_that_breaks_off_is_no_refusal() {
        struct Broken;
        impl Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::ErrorKind::ConnectionReset.into())
            }
        }
        struct Far;
        impl Source for Far {
            fn newest(&self) -> Result<Option<Received>, Failure> {
                Ok(None)
            }
            fn file(&self, _: &str) -> Result<Box<dyn Read>, Failure> {
                Ok(Box::new(Broken))
            }
        }
        let trial = Trial::new("broken");

        let end = trial
            .store
            .fetch(&Far, &trial.offer("0.2.0", "0.1.0"), &Progress::default());

        assert!(matches!(end, Err(Trouble::Unreachable(_))));
        assert_eq!(trial.kept(), [""; 0]);
    }

    #[test]
    fn a_running_version_the_list_does_not_name_is_updated_without_a_way_back() {
        let trial = Trial::new("unnamed");
        trial.fetch("0.2.0", "0.1.5");
        assert_eq!(trial.kept(), ["cronus-0.2.0.exe"]);
        trial.ask("0.1.5", "0.2.0");

        assert_eq!(trial.settle("0.2.0"), Settled::default());
    }

    #[test]
    fn what_else_is_kept_of_the_updates_stays() {
        let trial = Trial::new("else-kept");
        trial.fetch("0.2.0", "0.1.0");
        fs::write(&trial.store.record, r#"{"looked_on_day": 7}"#).unwrap();

        trial.ask("0.1.0", "0.2.0");
        trial.settle("0.2.0");

        let kept = fs::read_to_string(&trial.store.record).unwrap();
        assert!(kept.contains(r#""looked_on_day": 7"#), "{kept}");
    }

    #[cfg(windows)]
    #[test]
    fn nobody_puts_another_file_in_the_place_of_a_held_one() {
        let trial = Trial::new("held");
        trial.fetch("0.2.0", "0.1.0");
        let path = trial.store.file(&version("0.2.0"));

        let held = hold(&path).unwrap();
        assert!(fs::write(&path, "other").is_err());
        assert!(fs::remove_file(&path).is_err());
        assert!(fs::rename(&trial.store.folder, trial.folder.join("moved")).is_err());
        assert_eq!(fs::read(&path).unwrap(), INSTALLER);
        drop(held);
        fs::write(&path, "other").unwrap();
    }
}
