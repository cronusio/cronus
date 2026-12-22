//! A project that is not there yet: whether a name can be its folder's, and making that folder.
//! Nothing here knows how it is asked for.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// What no name of a folder can hold on Windows.
const FORBIDDEN: &[char] = &['<', '>', ':', '"', '/', '\\', '|', '?', '*'];

/// The names Windows keeps for its devices, whatever follows a dot after them.
const DEVICES: &[&str] = &["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"];

/// The devices that are numbered.
const NUMBERED: &[&str] = &["COM", "LPT"];

/// The digits of those numbers; the raised ones count as well.
const NUMBERS: &[char] = &['1', '2', '3', '4', '5', '6', '7', '8', '9', '¹', '²', '³'];

/// The longest name of a folder, in the units Windows counts it in.
const LONGEST: usize = 255;

/// Why a project cannot be made with a name in a folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// There is no folder to make it in.
    Folder,
    /// The name has no words yet.
    Blank,
    /// The name holds a sign that cannot stand in one.
    Sign,
    /// The name ends with a dot, which Windows would drop.
    Dot,
    /// The name is that of a device of Windows.
    Device,
    Long,
    /// Something of this name is in the folder already.
    Taken,
}

/// The folder a project called `name` gets in `folder`. Spaces around the name are not a part of it.
pub(crate) fn place(folder: &Path, name: &str) -> Result<PathBuf, Refusal> {
    let name = name.trim();
    if !folder.is_absolute() {
        return Err(Refusal::Folder);
    }
    if name.is_empty() {
        return Err(Refusal::Blank);
    }
    if name.contains(|sign: char| sign.is_control() || FORBIDDEN.contains(&sign)) {
        return Err(Refusal::Sign);
    }
    if name.ends_with('.') {
        return Err(Refusal::Dot);
    }
    if is_device(name) {
        return Err(Refusal::Device);
    }
    if name.encode_utf16().count() > LONGEST {
        return Err(Refusal::Long);
    }
    let place = folder.join(name);
    // A link that leads nowhere has the name as well.
    if place.symlink_metadata().is_ok() {
        return Err(Refusal::Taken);
    }
    Ok(place)
}

fn is_device(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name).trim_end();
    if DEVICES
        .iter()
        .any(|device| stem.eq_ignore_ascii_case(device))
    {
        return true;
    }
    let mut signs = stem.chars();
    let is_numbered = signs
        .next_back()
        .is_some_and(|last| NUMBERS.contains(&last));
    is_numbered
        && NUMBERED
            .iter()
            .any(|device| signs.as_str().eq_ignore_ascii_case(device))
}

/// Makes the folder of a project, and the folders it lies in where they are missing. What is there
/// already is never touched: a folder of the same name is an error.
pub(crate) fn create(place: &Path) -> io::Result<()> {
    if let Some(folder) = place.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::create_dir(place)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::ErrorKind;
    use std::path::{Path, PathBuf};

    use super::{Refusal, create, place};

    /// A folder of one test, removed when the test ends.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir()
                .join(format!("cronus-new-project-{}-{name}", std::process::id()));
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
    fn a_name_is_the_name_of_the_folder_without_the_spaces_around_it() {
        let folder = Folder::new("names");

        for (name, called) in [
            ("cronus", "cronus"),
            ("  Мой проект  ", "Мой проект"),
            (".config", ".config"),
            ("v1.2", "v1.2"),
            // They only look like the names of devices.
            ("console", "console"),
            ("com", "com"),
            ("com10", "com10"),
            ("lpt0", "lpt0"),
        ] {
            assert_eq!(place(&folder.0, name), Ok(folder.0.join(called)), "{name}");
        }
        let longest = "я".repeat(255);
        assert_eq!(place(&folder.0, &longest), Ok(folder.0.join(&longest)));
    }

    #[test]
    fn a_name_windows_does_not_take_is_refused_with_the_reason() {
        let folder = Folder::new("refused");

        for (name, refusal) in [
            ("", Refusal::Blank),
            (" \t ", Refusal::Blank),
            ("a/b", Refusal::Sign),
            ("..\\b", Refusal::Sign),
            ("c:", Refusal::Sign),
            ("what?", Refusal::Sign),
            ("a\u{7}b", Refusal::Sign),
            (".", Refusal::Dot),
            ("..", Refusal::Dot),
            ("name.", Refusal::Dot),
            ("nul", Refusal::Device),
            ("Con.txt", Refusal::Device),
            ("aux .d", Refusal::Device),
            ("COM1", Refusal::Device),
            ("lpt³.x", Refusal::Device),
        ] {
            assert_eq!(place(&folder.0, name), Err(refusal), "{name:?}");
        }
        assert_eq!(place(&folder.0, &"a".repeat(256)), Err(Refusal::Long));
        // Counted as Windows does: such a sign takes two places.
        assert_eq!(place(&folder.0, &"🙂".repeat(128)), Err(Refusal::Long));
    }

    #[test]
    fn a_taken_name_and_a_folder_that_is_none_are_refused() {
        let folder = Folder::new("taken");
        fs::create_dir(folder.0.join("there")).unwrap();
        fs::write(folder.0.join("file"), "").unwrap();

        assert_eq!(place(&folder.0, "there"), Err(Refusal::Taken));
        assert_eq!(place(&folder.0, " file "), Err(Refusal::Taken));
        for none in ["", "relative/folder"] {
            assert_eq!(place(Path::new(none), "name"), Err(Refusal::Folder));
        }
    }

    #[test]
    fn the_folder_is_made_with_those_it_lies_in_and_nothing_is_touched() {
        let folder = Folder::new("made");
        let place = folder.0.join("projects").join("cronus");

        create(&place).unwrap();
        assert!(place.is_dir());

        fs::write(place.join("kept.txt"), "words").unwrap();
        let again = create(&place).unwrap_err();
        assert_eq!(again.kind(), ErrorKind::AlreadyExists);
        assert_eq!(fs::read_to_string(place.join("kept.txt")).unwrap(), "words");
    }
}
