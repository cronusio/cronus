//! The pictures people give their projects. Cronus keeps a small copy of each in a folder of its
//! own, so that the project folder is not touched and the file the person chose may be moved or
//! deleted. Nothing here knows how a picture is shown.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use image::{DynamicImage, ImageFormat, ImageReader, Limits};

/// The longest side of the copy that is kept, in pixels: more than the largest place a picture is
/// shown in, at the largest scaling of a screen.
const LONGEST_SIDE: u32 = 128;

/// The largest file that is read, in bytes, and the largest picture, in pixels on a side: the file
/// comes from anywhere, and a small file can hold a picture that fills the memory when it is read.
const LARGEST_FILE: u64 = 64 * 1024 * 1024;
const LARGEST_SIDE: u32 = 16_384;
const LARGEST_MEMORY: u64 = 256 * 1024 * 1024;

/// Why a picture could not be taken.
#[derive(Debug)]
pub(crate) enum Error {
    /// The file is missing, cannot be opened or is not an image of a kind Cronus reads.
    Unreadable,
    /// The copy could not be written.
    Store(io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable => out.write_str("the file is not a picture that can be read"),
            Self::Store(error) => write!(out, "the copy of the picture could not be kept: {error}"),
        }
    }
}

/// The folder for the copies, beside the file that keeps the projects.
pub(crate) fn folder_beside(projects_file: &Path) -> PathBuf {
    projects_file
        .parent()
        .unwrap_or(Path::new(""))
        .join("pictures")
}

/// Whether `name` can be the name of a copy: one plain file name, which leads nowhere else.
pub(crate) fn is_name(name: &str) -> bool {
    !name.is_empty()
        && Path::new(name)
            .file_name()
            .is_some_and(|plain| plain == name)
}

/// Reads the picture at `source` and keeps a small copy of it in `folder`, with its proportions.
/// Gives the name of the copy.
pub(crate) fn keep(source: &Path, folder: &Path) -> Result<String, Error> {
    let file = fs::metadata(source).map_err(|_| Error::Unreadable)?;
    if !file.is_file() || file.len() > LARGEST_FILE {
        return Err(Error::Unreadable);
    }
    let mut reader = ImageReader::open(source)
        .and_then(|reader| reader.with_guessed_format())
        .map_err(|_| Error::Unreadable)?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(LARGEST_SIDE);
    limits.max_image_height = Some(LARGEST_SIDE);
    limits.max_alloc = Some(LARGEST_MEMORY);
    reader.limits(limits);
    let picture = reader.decode().map_err(|_| Error::Unreadable)?;
    let picture = shrunk(picture);

    fs::create_dir_all(folder).map_err(Error::Store)?;
    let name = new_name();
    // Written aside and then moved, so that a copy that is there is a whole one.
    let draft = folder.join(format!("{name}.tmp"));
    let copy = folder.join(&name);
    let written = picture
        .save_with_format(&draft, ImageFormat::Png)
        .map_err(|error| Error::Store(io::Error::other(error)))
        .and_then(|()| fs::rename(&draft, &copy).map_err(Error::Store));
    if let Err(error) = written {
        let _ = fs::remove_file(&draft);
        return Err(error);
    }
    Ok(name)
}

/// Takes the copy `name` out of `folder`. One that is not there is already gone.
pub(crate) fn forget(folder: &Path, name: &str) {
    if !is_name(name) {
        return;
    }
    match fs::remove_file(folder.join(name)) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => tracing::warn!(%error, "a copy of a picture could not be removed"),
    }
}

/// The picture, no larger than the copies are kept at and with the same proportions.
fn shrunk(picture: DynamicImage) -> DynamicImage {
    if picture.width() <= LONGEST_SIDE && picture.height() <= LONGEST_SIDE {
        picture
    } else {
        picture.thumbnail(LONGEST_SIDE, LONGEST_SIDE)
    }
}

/// A name no other copy has: the time, and a count for the copies made in the same instant.
fn new_name() -> String {
    static MADE: AtomicU32 = AtomicU32::new(0);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos());
    let count = MADE.fetch_add(1, Ordering::Relaxed);
    format!("{now:x}-{count:x}.png")
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use image::{Rgba, RgbaImage};

    use super::{Error, folder_beside, forget, is_name, keep};

    /// A folder of one test, removed when the test ends.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("cronus-pictures-{}-{name}", std::process::id()));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn picture(&self, name: &str, width: u32, height: u32) -> PathBuf {
            let file = self.0.join(name);
            RgbaImage::from_pixel(width, height, Rgba([200, 30, 30, 255]))
                .save(&file)
                .unwrap();
            file
        }

        fn copies(&self) -> PathBuf {
            self.0.join("pictures")
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn size_of(file: &PathBuf) -> (u32, u32) {
        image::image_dimensions(file).unwrap()
    }

    #[test]
    fn a_large_picture_is_kept_smaller_with_its_proportions() {
        let folder = Folder::new("large");
        let source = folder.picture("wide.png", 1000, 250);

        let name = keep(&source, &folder.copies()).unwrap();

        assert_eq!(size_of(&folder.copies().join(name)), (128, 32));
        // The file the person chose is as it was.
        assert_eq!(size_of(&source), (1000, 250));
    }

    #[test]
    fn a_small_picture_is_not_enlarged() {
        let folder = Folder::new("small");
        let source = folder.picture("small.png", 20, 30);

        let name = keep(&source, &folder.copies()).unwrap();

        assert_eq!(size_of(&folder.copies().join(name)), (20, 30));
    }

    #[test]
    fn the_formats_the_person_may_have_are_read() {
        let folder = Folder::new("formats");
        for extension in ["png", "jpg", "gif", "bmp", "webp"] {
            let source = folder.0.join(format!("picture.{extension}"));
            let picture = image::DynamicImage::ImageRgba8(RgbaImage::from_pixel(
                8,
                8,
                Rgba([10, 120, 200, 255]),
            ));
            // Jpeg has no transparency; the others are written as they are.
            if extension == "jpg" {
                picture.to_rgb8().save(&source).unwrap();
            } else {
                picture.save(&source).unwrap();
            }
            assert!(keep(&source, &folder.copies()).is_ok(), "{extension}");
        }
    }

    #[test]
    fn the_name_of_the_file_does_not_decide_what_it_is() {
        let folder = Folder::new("liar");
        let text = folder.0.join("notes.png");
        fs::write(&text, "not a picture at all").unwrap();
        let renamed = folder.picture("real.png", 10, 10);
        let renamed_as_text = folder.0.join("real.txt");
        fs::rename(renamed, &renamed_as_text).unwrap();

        assert!(matches!(
            keep(&text, &folder.copies()),
            Err(Error::Unreadable)
        ));
        // A picture under another extension is still a picture.
        assert!(keep(&renamed_as_text, &folder.copies()).is_ok());
    }

    #[test]
    fn a_picture_larger_than_the_limit_is_refused_and_one_at_it_is_taken() {
        let folder = Folder::new("limit");
        let too_wide = folder.picture("wide.png", super::LARGEST_SIDE + 1, 1);
        let widest = folder.picture("widest.png", super::LARGEST_SIDE, 1);

        assert!(matches!(
            keep(&too_wide, &folder.copies()),
            Err(Error::Unreadable)
        ));
        assert!(keep(&widest, &folder.copies()).is_ok());
    }

    #[test]
    fn a_file_that_is_not_there_or_cannot_be_read_leaves_nothing_behind() {
        let folder = Folder::new("none");
        let empty = folder.0.join("empty.png");
        fs::write(&empty, "").unwrap();

        for source in [folder.0.join("missing.png"), empty, folder.0.clone()] {
            assert!(matches!(
                keep(&source, &folder.copies()),
                Err(Error::Unreadable)
            ));
        }
        assert!(!folder.copies().exists());
    }

    #[test]
    fn copies_of_one_picture_are_apart_and_forgetting_one_leaves_the_other() {
        let folder = Folder::new("apart");
        let source = folder.picture("one.png", 10, 10);

        let first = keep(&source, &folder.copies()).unwrap();
        let second = keep(&source, &folder.copies()).unwrap();
        assert_ne!(first, second);

        forget(&folder.copies(), &first);
        assert!(!folder.copies().join(&first).exists());
        assert!(folder.copies().join(&second).exists());
        // Twice is harmless, and nothing else is taken.
        forget(&folder.copies(), &first);
        forget(&folder.copies(), "..");
        assert!(folder.copies().join(&second).exists());
        assert!(folder.0.join("one.png").exists());
    }

    #[test]
    fn only_a_plain_file_name_is_a_name() {
        assert!(is_name("17-1.png"));
        for name in ["", "..", ".", "a/b.png", "a\\b.png", "../x.png", "c:/x.png"] {
            assert!(!is_name(name), "{name:?}");
        }
    }

    #[test]
    fn the_copies_live_beside_the_file_of_the_projects() {
        assert_eq!(
            folder_beside(&PathBuf::from("data").join("Cronus").join("projects.json")),
            PathBuf::from("data").join("Cronus").join("pictures")
        );
    }
}
