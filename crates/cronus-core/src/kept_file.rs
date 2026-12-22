//! A small JSON file under the user's local application data: how each of them is read and written.
//! What stands in it is the matter of the module that keeps it.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};
use std::{error, fmt, fs, io, thread};

use serde_json::{Map, Value};

/// The version of the form of the files.
const FORM_VERSION: u64 = 1;

/// Where a file of this name lives, or nothing when the system names no place for application data.
pub fn place(name: &str) -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|data| PathBuf::from(data).join("Cronus").join(name))
}

/// Why a file that is there gives nothing.
#[derive(Debug)]
pub enum Unreadable {
    /// The system did not let it be read.
    Closed(io::Error),
    /// It holds something else than such a file does.
    Damaged(serde_json::Error),
}

impl fmt::Display for Unreadable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Closed(error) => error.fmt(f),
            Self::Damaged(error) => error.fmt(f),
        }
    }
}

impl error::Error for Unreadable {}

/// The file as it stands, or nothing when there is none.
pub fn look(path: &Path) -> Result<Option<Map<String, Value>>, Unreadable> {
    match fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text)
            .map(Some)
            .map_err(Unreadable::Damaged),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(Unreadable::Closed(error)),
    }
}

/// The file as it stands; empty when there is none or it cannot be read, which the log tells with
/// the words of `holds`.
pub fn read(path: &Path, holds: &'static str) -> Map<String, Value> {
    look(path)
        .unwrap_or_else(|error| {
            tracing::warn!(%error, holds, "a kept file cannot be read; going on without it");
            None
        })
        .unwrap_or_default()
}

/// What tells one saved state of a file from another.
pub type Stamp = Option<(SystemTime, u64)>;

pub fn stamp(path: &Path) -> Stamp {
    let data = fs::metadata(path).ok()?;
    Some((data.modified().ok()?, data.len()))
}

/// How long a program waits for another one that is changing the same file.
const PATIENCE: Duration = Duration::from_millis(1000);
/// How often it asks whether the other one is done.
const ASK_EVERY: Duration = Duration::from_millis(5);

/// Does `work`, which reads the file and writes it anew, while no other program of Cronus does the
/// same, so that neither loses what the other wrote. One that holds the file for too long is not
/// waited for.
pub fn alone<T>(path: &Path, work: impl FnOnce() -> T) -> T {
    // Held until the end of the function; the system lets it go when the program ends.
    let _held = hold(path);
    work()
}

fn hold(path: &Path) -> Option<fs::File> {
    // A file of its own, for the kept one is replaced by each writing.
    let beside = path.with_extension("lock");
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).ok()?;
    }
    let file = fs::File::create(&beside).ok()?;
    let started = Instant::now();
    loop {
        match file.try_lock() {
            Ok(()) => return Some(file),
            Err(fs::TryLockError::WouldBlock) if started.elapsed() < PATIENCE => {
                thread::sleep(ASK_EVERY);
            }
            Err(error) => {
                tracing::warn!(%error, "a kept file is changed without waiting for its turn");
                return None;
            }
        }
    }
}

/// Writes the file. The whole of it is written beside the old one and then takes its place, so an
/// interrupted save leaves one of the two.
pub fn write(path: &Path, mut stored: Map<String, Value>) -> io::Result<()> {
    // A file of a later form keeps its number.
    let version = stored
        .get("version")
        .and_then(Value::as_u64)
        .map_or(FORM_VERSION, |version| version.max(FORM_VERSION));
    stored.insert("version".into(), version.into());

    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    // Named by the process, so that two running copies do not write into one draft.
    let draft = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut file = fs::File::create(&draft)?;
    serde_json::to_writer_pretty(&mut file, &stored)?;
    file.sync_all()?;
    drop(file);
    fs::rename(&draft, path)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::{fs, thread};

    use serde_json::Value;

    use super::{Unreadable, alone, look, read, stamp, write};

    /// A folder of one test, removed when the test ends.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("cronus-file-{}-{name}", std::process::id()));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_file_that_is_not_there_is_told_from_a_damaged_one() {
        let folder = Folder::new("damaged");
        let file = folder.0.join("kept.json");
        assert!(matches!(look(&file), Ok(None)));

        fs::write(&file, "{\"a\": ").unwrap();
        assert!(matches!(look(&file), Err(Unreadable::Damaged(_))));
        assert!(read(&file, "a test").is_empty());
    }

    #[test]
    fn a_saved_change_has_another_stamp() {
        let folder = Folder::new("stamp");
        let file = folder.0.join("kept.json");
        assert_eq!(stamp(&file), None);
        fs::write(&file, "{}").unwrap();
        let before = stamp(&file);
        assert!(before.is_some());
        fs::write(&file, "{\"a\": 1}").unwrap();
        assert_ne!(stamp(&file), before);
    }

    #[test]
    fn those_that_change_a_file_at_once_do_not_lose_each_others_changes() {
        let folder = Folder::new("alone");
        let file = folder.0.join("kept.json");

        thread::scope(|scope| {
            for writer in 0..4 {
                let file = &file;
                scope.spawn(move || {
                    for change in 0..5 {
                        alone(file, || {
                            let mut stored = read(file, "a test");
                            stored.insert(format!("{writer}-{change}"), Value::Null);
                            write(file, stored).unwrap();
                        });
                    }
                });
            }
        });

        // The twenty and the version of the form.
        assert_eq!(read(&file, "a test").len(), 21);
    }
}
