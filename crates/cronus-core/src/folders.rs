//! The folders of the projects: one folder can be written in many ways, and is one project.

use std::path::{Component, Path, PathBuf, Prefix};
use std::{fs, io};

/// The whole path of a folder that a person wrote in any way, with the letters it has on the disk.
/// A folder reached through a link keeps the way that leads to it.
pub fn whole(folder: &Path) -> io::Result<PathBuf> {
    // The components leave out a separator at the end.
    let written: PathBuf = std::path::absolute(folder)?.components().collect();
    let on_disk = fs::canonicalize(&written).map(|path| plain(&path));
    Ok(match on_disk {
        Ok(on_disk) if folded(&on_disk) == folded(&written) => on_disk,
        _ => written,
    })
}

/// Whether two paths lead to one folder. Those that are not there are compared as they are written.
pub fn same(one: &Path, other: &Path) -> bool {
    if folded(one) == folded(other) {
        return true;
    }
    match (fs::canonicalize(one), fs::canonicalize(other)) {
        (Ok(one), Ok(other)) => one == other,
        _ => false,
    }
}

/// The path as it is compared: Windows takes capitals and small letters for the same.
fn folded(path: &Path) -> String {
    let text = path.to_string_lossy();
    if cfg!(windows) {
        text.replace('/', "\\").to_lowercase()
    } else {
        text.into_owned()
    }
}

/// A path without the `\\?\` that the system puts before a resolved one, which people do not write
/// and not every program reads.
fn plain(path: &Path) -> PathBuf {
    let mut parts = path.components();
    let Some(Component::Prefix(prefix)) = parts.next() else {
        return path.to_path_buf();
    };
    let start = match prefix.kind() {
        Prefix::VerbatimDisk(letter) => format!("{}:", char::from(letter)),
        Prefix::VerbatimUNC(server, share) => format!(
            r"\\{}\{}",
            server.to_string_lossy(),
            share.to_string_lossy()
        ),
        _ => return path.to_path_buf(),
    };
    let mut plain = std::ffi::OsString::from(start);
    plain.push(parts.as_path());
    PathBuf::from(plain)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use super::{same, whole};

    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path = whole(&std::env::temp_dir())
                .unwrap()
                .join(format!("cronus-folders-{}-{name}", std::process::id()));
            fs::create_dir_all(path.join("Shop")).unwrap();
            Self(path)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn every_way_of_writing_a_folder_gives_one_path() {
        let folder = Folder::new("ways");
        let shop = folder.0.join("Shop");
        let name = folder.0.file_name().unwrap().to_str().unwrap();

        for written in [
            shop.clone(),
            shop.join(""),
            shop.join("."),
            shop.join("..").join("Shop"),
            folder.0.join("..").join(name).join("Shop"),
        ] {
            assert_eq!(whole(&written).unwrap(), shop, "{written:?}");
            // As text too, for that is what is kept.
            assert_eq!(whole(&written).unwrap().to_str(), shop.to_str());
        }
        assert!(whole(Path::new(".")).unwrap().is_absolute());
    }

    #[cfg(windows)]
    #[test]
    fn the_letters_are_those_of_the_disk() {
        let folder = Folder::new("letters");
        let shop = folder.0.join("Shop");
        let written = PathBuf::from(shop.to_str().unwrap().to_uppercase().replace('\\', "/"));

        assert_eq!(whole(&written).unwrap().to_str(), shop.to_str());
        assert!(same(&written, &shop));
    }

    #[test]
    fn a_folder_that_is_gone_is_known_by_its_path() {
        let folder = Folder::new("gone");
        let gone = folder.0.join("gone");

        assert_eq!(whole(&gone).unwrap(), gone);
        assert!(same(&gone, &gone));
        assert!(!same(&gone, &folder.0.join("Shop")));
    }
}
