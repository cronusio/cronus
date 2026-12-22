//! The open projects kept on the device: which folders, in which order, and which workspace was
//! shown. Nothing here knows how they are shown.
//!
//! One JSON file of its own beside the kept choices. A path is stored as text; one that is not valid
//! Unicode is stored as the numbers it is made of, so that reading it gives back the same path.

use std::io;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::kept_file::{self, Unreadable};

/// What the file holds, for the log.
const HOLDS: &str = "the open projects";

/// What is kept of the open projects.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Kept {
    /// The folders of the open projects, in the order of their tabs.
    pub open: Vec<PathBuf>,
    /// The folder of the shown project; none is the home workspace.
    pub shown: Option<PathBuf>,
    /// The picture each project was given, by its folder: the name of the copy Cronus keeps.
    /// Projects that are closed keep theirs, for when they are opened again.
    pub pictures: Vec<(PathBuf, String)>,
    /// The name each project was given for its tab, by its folder. Projects that are closed keep
    /// theirs, for when they are opened again.
    pub titles: Vec<(PathBuf, String)>,
}

/// Where the file lives, or nothing when the system names no place for application data.
pub fn default_path() -> Option<PathBuf> {
    kept_file::place("projects.json")
}

/// Reads what is kept. A file that is missing gives nothing, and one that cannot be read or has
/// entries that are not paths gives what can be read and a line in the log.
pub fn load(path: &Path) -> Kept {
    of(&kept_file::read(path, HOLDS))
}

/// What is kept as another program of Cronus left it; nothing when the file is not there or holds
/// no list, which says nothing about the projects.
pub fn look(path: &Path) -> Result<Option<Kept>, Unreadable> {
    let stored = kept_file::look(path)?;
    Ok(stored
        .filter(|stored| stored.get("projects").is_some_and(Value::is_array))
        .map(|stored| of(&stored)))
}

fn of(stored: &Map<String, Value>) -> Kept {
    let open = match stored.get("projects") {
        None => Vec::new(),
        Some(Value::Array(entries)) => entries
            .iter()
            .filter_map(|entry| {
                let folder = decode(entry);
                if folder.is_none() {
                    tracing::warn!("an entry of the kept projects is not a path; it is left out");
                }
                folder
            })
            .collect(),
        Some(_) => {
            tracing::warn!("the kept projects are not a list; there are none");
            Vec::new()
        }
    };
    Kept {
        open,
        shown: stored.get("shown").and_then(decode),
        pictures: pictures(stored.get("pictures")),
        titles: titles(stored.get("titles")),
    }
}

/// The names of the file: each a folder and the words it was given. An entry that is not both, or
/// whose words are blank, is left out.
fn titles(entry: Option<&Value>) -> Vec<(PathBuf, String)> {
    let Some(entry) = entry else {
        return Vec::new();
    };
    let Value::Array(entries) = entry else {
        tracing::warn!("the kept names are not a list; there are none");
        return Vec::new();
    };
    entries
        .iter()
        .filter_map(|entry| {
            let title = entry.get("folder").and_then(decode).zip(
                entry
                    .get("title")
                    .and_then(Value::as_str)
                    .filter(|title| !title.trim().is_empty()),
            );
            if title.is_none() {
                tracing::warn!("an entry of the kept names is not usable; it is left out");
            }
            title.map(|(folder, title)| (folder, title.to_owned()))
        })
        .collect()
}

/// The pictures of the file: each a folder and the name of a copy. An entry that is not both, or
/// whose name leads out of the place of the copies, is left out.
fn pictures(entry: Option<&Value>) -> Vec<(PathBuf, String)> {
    let Some(entry) = entry else {
        return Vec::new();
    };
    let Value::Array(entries) = entry else {
        tracing::warn!("the kept pictures are not a list; there are none");
        return Vec::new();
    };
    entries
        .iter()
        .filter_map(|entry| {
            let picture = entry.get("folder").and_then(decode).zip(
                entry
                    .get("file")
                    .and_then(Value::as_str)
                    .filter(|name| is_picture_name(name)),
            );
            if picture.is_none() {
                tracing::warn!("an entry of the kept pictures is not usable; it is left out");
            }
            picture.map(|(folder, name)| (folder, name.to_owned()))
        })
        .collect()
}

/// Whether `name` can be the name of a copy: one plain file name, which leads nowhere else.
pub fn is_picture_name(name: &str) -> bool {
    !name.is_empty()
        && Path::new(name)
            .file_name()
            .is_some_and(|plain| plain == name)
}

/// A path of the file, or nothing when the entry is not one.
pub fn decode(entry: &Value) -> Option<PathBuf> {
    match entry {
        Value::String(text) if !text.is_empty() => Some(PathBuf::from(text)),
        Value::Object(parts) => decode_wide(parts.get("wide")?),
        _ => None,
    }
}

/// A path as the file holds it: text, or its numbers where the text would change it.
pub fn encode(path: &Path) -> Value {
    match path.to_str() {
        Some(text) => Value::String(text.to_owned()),
        None => encode_wide(path),
    }
}

#[cfg(windows)]
fn encode_wide(path: &Path) -> Value {
    use std::os::windows::ffi::OsStrExt as _;

    json!({ "wide": path.as_os_str().encode_wide().collect::<Vec<u16>>() })
}

#[cfg(windows)]
fn decode_wide(numbers: &Value) -> Option<PathBuf> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt as _;

    let units: Option<Vec<u16>> = numbers
        .as_array()?
        .iter()
        .map(|number| {
            number
                .as_u64()
                .and_then(|number| u16::try_from(number).ok())
        })
        .collect();
    Some(PathBuf::from(OsString::from_wide(&units?)))
}

// Cronus runs on Windows at this stage; elsewhere the text is all there is to keep.
#[cfg(not(windows))]
fn encode_wide(path: &Path) -> Value {
    Value::String(path.to_string_lossy().into_owned())
}

#[cfg(not(windows))]
fn decode_wide(_: &Value) -> Option<PathBuf> {
    None
}

/// Writes what is kept.
pub fn save(path: &Path, kept: &Kept) -> io::Result<()> {
    let mut stored = kept_file::read(path, HOLDS);
    stored.insert(
        "projects".into(),
        Value::Array(kept.open.iter().map(|folder| encode(folder)).collect()),
    );
    match &kept.shown {
        Some(folder) => stored.insert("shown".into(), encode(folder)),
        None => stored.remove("shown"),
    };
    if kept.pictures.is_empty() {
        stored.remove("pictures");
    } else {
        stored.insert(
            "pictures".into(),
            Value::Array(
                kept.pictures
                    .iter()
                    .map(|(folder, name)| json!({ "folder": encode(folder), "file": name }))
                    .collect(),
            ),
        );
    }
    if kept.titles.is_empty() {
        stored.remove("titles");
    } else {
        stored.insert(
            "titles".into(),
            Value::Array(
                kept.titles
                    .iter()
                    .map(|(folder, title)| json!({ "folder": encode(folder), "title": title }))
                    .collect(),
            ),
        );
    }

    kept_file::write(path, stored)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::{Kept, is_picture_name, load, look, save};

    /// A folder of one test, removed when the test ends.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("cronus-kept-{}-{name}", std::process::id()));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        /// The file, in a folder that does not exist yet.
        fn file(&self) -> PathBuf {
            self.0.join("Cronus").join("projects.json")
        }

        fn holding(&self, text: &str) -> PathBuf {
            let file = self.file();
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(&file, text).unwrap();
            file
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn kept(open: &[&str], shown: Option<&str>) -> Kept {
        Kept {
            open: open.iter().map(PathBuf::from).collect(),
            shown: shown.map(PathBuf::from),
            pictures: Vec::new(),
            titles: Vec::new(),
        }
    }

    #[test]
    fn what_is_saved_is_read_back_in_its_order_and_no_draft_stays() {
        let folder = Folder::new("round-trip");
        let file = folder.file();
        let now = kept(
            &["c:/work/api", "d:/with space/web", "c:/проекты/ёж"],
            Some("d:/with space/web"),
        );

        save(&file, &now).unwrap();

        assert_eq!(load(&file), now);
        assert_eq!(fs::read_dir(file.parent().unwrap()).unwrap().count(), 1);
    }

    #[test]
    fn the_home_workspace_shown_is_kept_as_no_folder() {
        let folder = Folder::new("home");
        let file = folder.file();

        save(&file, &kept(&["c:/a"], Some("c:/a"))).unwrap();
        save(&file, &kept(&["c:/a"], None)).unwrap();

        assert_eq!(load(&file), kept(&["c:/a"], None));
        assert!(!fs::read_to_string(&file).unwrap().contains("shown"));
    }

    #[cfg(windows)]
    #[test]
    fn a_path_that_is_not_unicode_comes_back_as_it_was() {
        use std::ffi::OsString;
        use std::os::windows::ffi::OsStringExt as _;

        let folder = Folder::new("wide");
        let file = folder.file();
        // A lone surrogate, which Windows allows in a name and text cannot hold.
        let odd = PathBuf::from(OsString::from_wide(&[0x63, 0x3a, 0x5c, 0xd800, 0x61]));
        assert!(odd.to_str().is_none());
        let now = Kept {
            open: vec![odd.clone(), PathBuf::from("c:/plain")],
            shown: Some(odd.clone()),
            pictures: vec![(odd.clone(), "1-0.png".to_owned())],
            titles: vec![(odd, "Odd name".to_owned())],
        };

        save(&file, &now).unwrap();

        assert_eq!(load(&file), now);
    }

    #[test]
    fn only_a_plain_file_name_is_a_name() {
        assert!(is_picture_name("17-1.png"));
        for name in ["", "..", ".", "a/b.png", "a\\b.png", "../x.png", "c:/x.png"] {
            assert!(!is_picture_name(name), "{name:?}");
        }
    }

    #[test]
    fn a_missing_file_keeps_nothing() {
        let folder = Folder::new("missing");

        assert_eq!(load(&folder.file()), Kept::default());
        assert_eq!(look(&folder.file()).unwrap(), None);
        // One without a list says nothing about the projects, unlike one with an empty list.
        assert_eq!(look(&folder.holding("{}")).unwrap(), None);
        let empty = folder.holding(r#"{"projects": []}"#);
        assert_eq!(look(&empty).unwrap(), Some(Kept::default()));
        assert!(look(&folder.holding("[1")).is_err());
    }

    #[test]
    fn a_damaged_file_keeps_nothing_and_can_be_written_over() {
        let folder = Folder::new("damaged");

        for text in ["", "{\"projects\": ", "[1, 2]", "\u{0}\u{0}"] {
            let file = folder.holding(text);
            assert_eq!(load(&file), Kept::default(), "{text:?}");

            save(&file, &kept(&["c:/a"], Some("c:/a"))).unwrap();
            assert_eq!(load(&file), kept(&["c:/a"], Some("c:/a")), "{text:?}");
        }
    }

    #[test]
    fn an_entry_that_is_not_a_path_is_left_out_and_the_rest_is_read() {
        let folder = Folder::new("entries");

        let file = folder
            .holding(r#"{"projects": ["c:/a", 7, "", {"wide": "x"}, null, "c:/b"], "shown": 3}"#);

        assert_eq!(load(&file), kept(&["c:/a", "c:/b"], None));
        let file = folder.holding(r#"{"projects": "c:/a"}"#);
        assert_eq!(load(&file), Kept::default());
    }

    #[test]
    fn the_pictures_are_kept_with_their_folders_also_of_closed_projects() {
        let folder = Folder::new("pictures");
        let file = folder.file();
        let now = Kept {
            pictures: vec![
                (PathBuf::from("c:/work/api"), "a-1.png".to_owned()),
                (PathBuf::from("d:/closed"), "b-2.png".to_owned()),
            ],
            ..kept(&["c:/work/api"], None)
        };

        save(&file, &now).unwrap();
        assert_eq!(load(&file), now);

        // With none left the key goes.
        save(&file, &kept(&["c:/work/api"], None)).unwrap();
        assert!(!fs::read_to_string(&file).unwrap().contains("pictures"));
    }

    #[test]
    fn the_given_names_are_kept_with_their_folders_also_of_closed_projects() {
        let folder = Folder::new("titles");
        let file = folder.file();
        let now = Kept {
            titles: vec![
                (PathBuf::from("c:/work/api"), "Shop backend".to_owned()),
                (PathBuf::from("d:/closed"), "Старый сайт".to_owned()),
            ],
            ..kept(&["c:/work/api"], None)
        };

        save(&file, &now).unwrap();
        assert_eq!(load(&file), now);

        // With none left the key goes.
        save(&file, &kept(&["c:/work/api"], None)).unwrap();
        assert!(!fs::read_to_string(&file).unwrap().contains("titles"));
    }

    #[test]
    fn a_name_that_is_blank_or_has_no_folder_is_left_out() {
        let folder = Folder::new("bad-titles");
        let file = folder.holding(
            r#"{"titles": [
                {"folder": "c:/a", "title": "Good"},
                {"folder": "c:/b", "title": "   "},
                {"folder": "c:/c", "title": 7},
                {"folder": "c:/d"},
                {"title": "lost"},
                null,
                {"folder": "c:/e", "title": "Also good"}
            ]}"#,
        );

        assert_eq!(
            load(&file).titles,
            vec![
                (PathBuf::from("c:/a"), "Good".to_owned()),
                (PathBuf::from("c:/e"), "Also good".to_owned()),
            ]
        );
        let file = folder.holding(r#"{"titles": "Good"}"#);
        assert!(load(&file).titles.is_empty());
    }

    #[test]
    fn a_picture_that_leads_out_of_its_place_or_is_not_whole_is_left_out() {
        let folder = Folder::new("bad-pictures");
        let file = folder.holding(
            r#"{"pictures": [
                {"folder": "c:/a", "file": "good.png"},
                {"folder": "c:/b", "file": "../../secret.png"},
                {"folder": "c:/c", "file": "sub/other.png"},
                {"folder": "c:/d", "file": ""},
                {"folder": "c:/e"},
                {"file": "lost.png"},
                7,
                {"folder": "c:/f", "file": "also-good.png"}
            ]}"#,
        );

        assert_eq!(
            load(&file).pictures,
            vec![
                (PathBuf::from("c:/a"), "good.png".to_owned()),
                (PathBuf::from("c:/f"), "also-good.png".to_owned()),
            ]
        );
        let file = folder.holding(r#"{"pictures": "good.png"}"#);
        assert!(load(&file).pictures.is_empty());
    }

    #[test]
    fn what_a_later_form_holds_is_left_alone() {
        let folder = Folder::new("later");
        let file = folder.holding(r#"{"version": 4, "projects": ["c:/old"], "pinned": ["c:/x"]}"#);

        save(&file, &kept(&["c:/a"], None)).unwrap();

        let stored: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!(
            stored,
            serde_json::json!({ "version": 4, "projects": ["c:/a"], "pinned": ["c:/x"] })
        );
    }
}
