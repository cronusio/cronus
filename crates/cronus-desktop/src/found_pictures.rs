//! The picture a project brings with it: the icon or the logo that lies in its folder. It is looked
//! for by the name of the file, near the top of the folder first, and only on this computer: nothing
//! is asked over the network and no link is followed. Nothing here knows how a picture is shown.

use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use image::{DynamicImage, ImageFormat};

use crate::project_pictures;

/// How many folders down from the project a picture may lie: `apps/desktop/src/icons` is four.
const DEEPEST: usize = 4;

/// How many files and folders are looked at. A folder that holds everything a person has may be
/// opened as a project.
const MOST_ENTRIES: usize = 20_000;

/// How many files that have the right name are read before the search is given up.
const MOST_READ: usize = 12;

/// A smaller picture is a dot that holds a place; a longer one is a line of text in a small square.
const SMALLEST_SIDE: u32 = 16;
const LONGEST_TO_SHORTEST: u32 = 2;

/// Folders whose pictures belong to something else: what was built or downloaded, and what is there
/// to be tried.
const FOREIGN: [&str; 28] = [
    "__pycache__",
    "__tests__",
    "addons",
    "bin",
    "bower_components",
    "build",
    "builds",
    "coverage",
    "deps",
    "dist",
    "env",
    "example",
    "examples",
    "external",
    "fixtures",
    "node_modules",
    "obj",
    "out",
    "sample",
    "samples",
    "target",
    "temp",
    "test",
    "tests",
    "third_party",
    "tmp",
    "vendor",
    "venv",
];

/// Hidden folders that do hold the picture of a project.
const HIDDEN: [&str; 2] = [".github", ".idea"];

/// The kinds of files, the one that is sharp at every size first.
const EXTENSIONS: [&str; 8] = ["svg", "png", "webp", "ico", "jpg", "jpeg", "gif", "bmp"];

/// A picture found in the folder of a project.
#[derive(Debug, PartialEq)]
pub(crate) struct Found {
    /// Where it lies, from the folder of the project.
    pub(crate) file: PathBuf,
    /// A small copy of it.
    pub(crate) png: Vec<u8>,
    /// How light it is, from 0 to 1, when it is a mark in black, grey or white with nothing around
    /// it, which a ground of the same shade hides. A picture that fills its place, and one with
    /// colours of its own, has none.
    pub(crate) lightness: Option<f32>,
}

/// Looks for the picture of the project in the folder `project`.
pub(crate) fn find(project: &Path) -> Option<Found> {
    // A whole disk has no name, and what lies on it is not one project.
    let own = words(&project.file_name()?.to_string_lossy()).0;
    let mut level = vec![PathBuf::new()];
    let (mut entries_left, mut reads_left) = (MOST_ENTRIES, MOST_READ);
    // Level by level: what lies nearer the top speaks for the whole project.
    for _ in 0..=DEEPEST {
        let (mut named, mut below) = (Vec::new(), Vec::new());
        for folder in &level {
            let Ok(entries) = fs::read_dir(project.join(folder)) else {
                continue;
            };
            let entries: Vec<_> = entries.flatten().take(entries_left).collect();
            entries_left -= entries.len();
            // A project inside the project has a picture of its own.
            let is_inner = !folder.as_os_str().is_empty();
            if is_inner && entries.iter().any(|entry| entry.file_name() == ".git") {
                continue;
            }
            for entry in entries {
                // A link is neither: it may lead to another computer.
                let Ok(kind) = entry.file_type() else {
                    continue;
                };
                let path = folder.join(entry.file_name());
                if kind.is_file() {
                    named.extend(rank(&path, &own).map(|rank| (rank, path)));
                } else if kind.is_dir() && is_looked_into(&entry.file_name().to_string_lossy()) {
                    below.push(path);
                }
            }
        }
        named.sort();
        for (_, file) in named {
            if reads_left == 0 {
                return None;
            }
            reads_left -= 1;
            if let Some(found) = taken(project, file) {
                return Some(found);
            }
        }
        below.sort();
        level = below;
    }
    None
}

/// Reads a file that has the right name, if it is a picture that can stand for a project.
fn taken(project: &Path, file: PathBuf) -> Option<Found> {
    let picture = project_pictures::read(&project.join(&file)).ok()?;
    if !is_telling(&picture) {
        return None;
    }
    let mut png = Vec::new();
    picture
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .ok()?;
    Some(Found {
        file,
        png,
        lightness: lightness(&picture),
    })
}

fn is_looked_into(folder: &str) -> bool {
    let folder = folder.to_lowercase();
    if folder.starts_with('.') {
        HIDDEN.contains(&folder.as_str())
    } else {
        !FOREIGN.contains(&folder.as_str())
    }
}

/// How well the name of a file says that it is the picture of the project, the best first: what it
/// is called, the size it names and its kind. Nothing for a file that is called something else.
fn rank(file: &Path, own: &[String]) -> Option<(usize, u32, usize)> {
    let extension = file.extension()?.to_str()?.to_lowercase();
    let extension = EXTENSIONS.iter().position(|known| *known == extension)?;
    let (words, size) = words(&file.file_stem()?.to_string_lossy());
    // `cronus-icon` in the project `cronus` is its icon.
    let kind = kind(&words.concat()).or_else(|| {
        let rest: Vec<_> = words
            .into_iter()
            .filter(|word| !own.contains(word))
            .collect();
        kind(&rest.concat())
    })?;
    // One that names no size is the original; among the others a larger one is better.
    Some((kind, size.map_or(0, |size| u32::MAX - size), extension))
}

/// An icon is made for small places, a logo may not be; those of a site are the smallest.
fn kind(name: &str) -> Option<usize> {
    match name {
        "icon" | "appicon" => Some(0),
        "logo" | "applogo" => Some(1),
        "appletouchicon" | "androidchrome" => Some(2),
        "favicon" => Some(3),
        _ => None,
    }
}

/// The words of a name in small letters, without the size it may hold, and the largest number of
/// that size: `logo_64px` and `Icon-128x128@2x` are a logo and an icon.
fn words(name: &str) -> (Vec<String>, Option<u32>) {
    let name = name.to_lowercase();
    let mut size = None;
    let mut found = Vec::new();
    for part in name.split(|letter: char| !letter.is_alphanumeric()) {
        for number in part.split(|letter: char| !letter.is_ascii_digit()) {
            size = size.max(number.parse().ok());
        }
        found.extend(
            part.split(|letter: char| letter.is_ascii_digit())
                .filter(|word| !matches!(*word, "" | "x" | "px"))
                .map(str::to_owned),
        );
    }
    (found, size)
}

/// Whether a picture says anything in a small square.
fn is_telling(picture: &DynamicImage) -> bool {
    let (long, short) = (
        picture.width().max(picture.height()),
        picture.width().min(picture.height()),
    );
    let pixels = picture.to_rgba8();
    let mut seen = pixels.pixels();
    let first = seen.next();
    short >= SMALLEST_SIDE
        && long <= short * LONGEST_TO_SHORTEST
        && seen.any(|pixel| Some(pixel) != first)
}

/// See [`Found::lightness`]: the mean of the relative luminance of what the picture covers.
fn lightness(picture: &DynamicImage) -> Option<f32> {
    /// The part of the square that is covered when no ground is seen around it. The rounded corners
    /// of a tile leave out less than the rest.
    const FULL: f32 = 0.9;
    /// How far apart the parts of a colour are, at most, for it to be a grey.
    const GREY: f32 = 0.15;

    let pixels = picture.to_rgba8();
    let (mut light, mut colour, mut cover) = (0.0, 0.0, 0.0);
    for pixel in pixels.pixels() {
        let [red, green, blue, alpha] = pixel.0.map(|part| f32::from(part) / 255.0);
        light += luminance(red, green, blue) * alpha;
        colour += (red.max(green).max(blue) - red.min(green).min(blue)) * alpha;
        cover += alpha;
    }
    let all = (pixels.width() * pixels.height()) as f32;
    (cover > 0.0 && cover < all * FULL && colour < cover * GREY).then(|| light / cover)
}

/// The relative luminance of a colour whose parts go from 0 to 1.
pub(crate) fn luminance(red: f32, green: f32, blue: f32) -> f32 {
    let [red, green, blue] = [red, green, blue].map(|part| {
        if part <= 0.040_45 {
            part / 12.92
        } else {
            ((part + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use image::{Rgba, RgbaImage};

    use super::{Found, MOST_READ, find};

    /// The folder of a project of one test, removed when the test ends.
    struct Project(PathBuf);

    impl Project {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir()
                .join(format!("cronus-found-{}-{name}", std::process::id()))
                .join("my-app");
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn file(&self, name: &str) -> PathBuf {
            let file = self.0.join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            file
        }

        /// A picture of two colours that fills its place.
        fn picture(&self, name: &str) {
            self.sized(name, 32, 32);
        }

        fn sized(&self, name: &str, width: u32, height: u32) {
            RgbaImage::from_fn(width, height, |x, _| {
                Rgba([if x % 2 == 0 { 200 } else { 20 }, 30, 30, 255])
            })
            .save(self.file(name))
            .unwrap();
        }

        /// A disc of one colour on nothing.
        fn disc(&self, name: &str, [red, green, blue]: [u8; 3]) {
            RgbaImage::from_fn(32, 32, |x, y| {
                let (x, y) = (x as i32 - 16, y as i32 - 16);
                let alpha = if x * x + y * y < 100 { 255 } else { 0 };
                Rgba([red, green, blue, alpha])
            })
            .save(self.file(name))
            .unwrap();
        }

        fn found(&self) -> Option<Found> {
            find(&self.0)
        }

        fn found_file(&self) -> Option<String> {
            self.found()
                .map(|found| found.file.to_string_lossy().replace('\\', "/"))
        }
    }

    impl Drop for Project {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(self.0.parent().unwrap());
        }
    }

    const SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20">
        <rect width="20" height="20" fill="#d02020"/><circle cx="10" cy="10" r="6" fill="#fff"/>
        </svg>"##;

    #[test]
    fn a_folder_without_a_picture_or_that_is_not_there_has_none() {
        let project = Project::new("none");
        fs::write(project.file("README.md"), "# logo.png").unwrap();
        project.picture("docs/screenshot.png");

        assert_eq!(project.found(), None);
        assert_eq!(find(&project.0.join("missing")), None);
        // The top of a disk is not a project, whatever lies on it.
        let disk = project.0.ancestors().last().unwrap();
        assert_eq!(find(disk), None);
    }

    #[test]
    fn the_picture_nearest_the_top_is_taken() {
        let project = Project::new("near");
        project.picture("crates/desktop/assets/images/icon.png");
        assert_eq!(
            project.found_file().as_deref(),
            Some("crates/desktop/assets/images/icon.png")
        );

        project.picture("crates/desktop/icon.png");
        assert_eq!(
            project.found_file().as_deref(),
            Some("crates/desktop/icon.png")
        );

        project.picture("public/favicon.png");
        assert_eq!(project.found_file().as_deref(), Some("public/favicon.png"));
    }

    #[test]
    fn a_picture_deeper_than_the_search_goes_is_not_found() {
        let project = Project::new("deep");
        project.picture("a/b/c/d/e/icon.png");

        assert_eq!(project.found(), None);
    }

    #[test]
    fn in_one_place_the_best_name_wins() {
        let project = Project::new("names");
        // From the worst to the best: each new one takes the place of those before it.
        for name in [
            "favicon.png",
            "android-chrome-192x192.png",
            "logo192.png",
            "logo512.png",
            "My-App_Logo.webp",
            "logo.png",
            "icon_16px.png",
            "icon_64px.png",
            "icon.ico",
            "icon.png",
        ] {
            project.picture(name);
            assert_eq!(project.found_file().as_deref(), Some(name));
        }
        fs::write(project.file("icon.svg"), SVG).unwrap();
        assert_eq!(project.found_file().as_deref(), Some("icon.svg"));
    }

    #[test]
    fn a_name_with_the_words_of_the_project_is_its_own_and_another_is_not() {
        let project = Project::new("own");
        project.picture("icon-search.png");
        project.picture("client-logo.png");
        project.picture("lexicon.png");
        assert_eq!(project.found(), None);

        project.picture("my_app_logo.png");
        assert_eq!(project.found_file().as_deref(), Some("my_app_logo.png"));
    }

    #[test]
    fn what_was_built_or_downloaded_and_projects_inside_are_not_looked_into() {
        let project = Project::new("foreign");
        for folder in [
            "node_modules/pkg",
            "target",
            "Build",
            "addons/gut",
            ".cache",
        ] {
            project.picture(&format!("{folder}/icon.png"));
        }
        project.picture("inner/icon.png");
        fs::create_dir_all(project.0.join("inner/.git")).unwrap();
        // A submodule has a file in place of the folder.
        project.picture("module/icon.png");
        fs::write(
            project.file("module/.git"),
            "gitdir: ../.git/modules/module",
        )
        .unwrap();
        assert_eq!(project.found(), None);

        // The mark of the project itself does not stop the search.
        fs::create_dir_all(project.0.join(".git")).unwrap();
        project.picture(".idea/icon.png");
        assert_eq!(project.found_file().as_deref(), Some(".idea/icon.png"));
    }

    #[test]
    fn a_file_that_says_nothing_gives_way_to_the_next() {
        let project = Project::new("empty");
        fs::write(project.file("icon.png"), "").unwrap();
        fs::write(project.file("icon.svg"), "<svg").unwrap();
        // One colour, a dot, and a line of text.
        RgbaImage::from_pixel(64, 64, Rgba([50, 140, 255, 255]))
            .save(project.file("logo.png"))
            .unwrap();
        project.sized("apple-touch-icon.png", 8, 8);
        project.sized("logo.webp", 100, 20);
        assert_eq!(project.found(), None);

        project.picture("public/favicon.ico");
        assert_eq!(project.found_file().as_deref(), Some("public/favicon.ico"));
    }

    #[test]
    fn the_search_reads_no_more_files_than_it_may() {
        let project = Project::new("many");
        for at in 0..MOST_READ {
            fs::write(project.file(&format!("icon{at}.png")), "").unwrap();
        }
        project.picture("assets/icon.png");

        assert_eq!(project.found(), None);
    }

    #[test]
    fn the_copy_is_small_and_the_file_is_left_as_it_was() {
        let project = Project::new("copy");
        project.sized("logo.png", 600, 400);
        let before = fs::read(project.0.join("logo.png")).unwrap();

        let copy = image::load_from_memory(&project.found().unwrap().png).unwrap();

        assert_eq!((copy.width(), copy.height()), (128, 85));
        assert_eq!(fs::read(project.0.join("logo.png")).unwrap(), before);
        assert_eq!(fs::read_dir(&project.0).unwrap().count(), 1);
    }

    #[test]
    fn only_a_mark_without_a_colour_and_a_ground_has_a_lightness() {
        let project = Project::new("light");
        project.picture("icon.png");
        assert_eq!(project.found().unwrap().lightness, None);

        project.disc("icon.png", [0, 0, 0]);
        assert!(project.found().unwrap().lightness.unwrap() < 0.01);
        project.disc("icon.png", [255, 255, 255]);
        assert!(project.found().unwrap().lightness.unwrap() > 0.99);
        project.disc("icon.png", [250, 220, 40]);
        assert_eq!(project.found().unwrap().lightness, None);
    }

    #[cfg(windows)]
    #[test]
    fn a_link_is_not_followed() {
        let project = Project::new("link");
        let elsewhere = project.0.parent().unwrap().join("elsewhere");
        fs::create_dir_all(&elsewhere).unwrap();
        RgbaImage::from_fn(32, 32, |x, _| Rgba([x as u8, 0, 0, 255]))
            .save(elsewhere.join("icon.png"))
            .unwrap();
        // A junction, which needs no rights of the administrator.
        let made = std::process::Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .arg(project.0.join("assets"))
            .arg(&elsewhere)
            .output()
            .unwrap();
        assert!(made.status.success());
        assert!(Path::new(&project.0).join("assets/icon.png").exists());

        assert_eq!(project.found(), None);
        // Taken away first, so that clearing up does not reach through it.
        fs::remove_dir(project.0.join("assets")).unwrap();
    }
}
