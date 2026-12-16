//! What the person chose, kept on the device between starts.
//!
//! One JSON file under the user's local application data. Keys this version does not know are left
//! as they are, so that an earlier build does not drop what a later one kept.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use gpui::{App, Global};
use serde_json::{Map, Value};

use crate::language::{self, LanguageChoice, LanguageSetting};

/// The version of the form of the file.
const FORM_VERSION: u64 = 1;

/// The choices that are kept.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Settings {
    pub(crate) language: LanguageChoice,
}

/// Where the file lives, or nothing when the system names no place for application data.
pub(crate) fn default_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(|data| PathBuf::from(data).join("Cronus").join("settings.json"))
}

/// Reads the kept choices. What cannot be read or is not known gives the default and a line in the
/// log.
pub(crate) fn load(path: &Path) -> Settings {
    let mut settings = Settings::default();
    if let Some(value) = read(path).get("language") {
        match value.as_str().and_then(LanguageChoice::from_code) {
            Some(language) => settings.language = language,
            None => tracing::warn!("the kept language is not known; using the default"),
        }
    }
    settings
}

/// The file as it stands; empty when there is none or it cannot be read.
fn read(path: &Path) -> Map<String, Value> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Map::new(),
        Err(error) => {
            tracing::warn!(%error, "the settings could not be read; using the defaults");
            return Map::new();
        }
    };
    serde_json::from_str(&text).unwrap_or_else(|error| {
        tracing::warn!(%error, "the settings file is damaged; using the defaults");
        Map::new()
    })
}

/// Writes the choices. The whole file is written beside the old one and then takes its place, so an
/// interrupted save leaves one of the two.
pub(crate) fn save(path: &Path, settings: &Settings) -> io::Result<()> {
    let mut stored = read(path);
    // A file of a later form keeps its number.
    let version = stored
        .get("version")
        .and_then(Value::as_u64)
        .map_or(FORM_VERSION, |version| version.max(FORM_VERSION));
    stored.insert("version".into(), version.into());
    stored.insert("language".into(), settings.language.code().into());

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

/// The file the running application keeps its choices in.
struct Store(PathBuf);

impl Global for Store {}

/// Puts the kept choices in force and remembers where to keep later ones.
pub(crate) fn start(cx: &mut App, path: Option<PathBuf>) {
    let settings = path.as_deref().map(load).unwrap_or_default();
    cx.set_global(LanguageSetting::from_system(settings.language));
    match path {
        Some(path) => cx.set_global(Store(path)),
        None => tracing::warn!("no place for application data; choices will not be kept"),
    }
}

/// Puts a language in force and keeps the choice. A choice that cannot be kept still holds until the
/// application closes.
pub(crate) fn choose_language(cx: &mut App, language: LanguageChoice) {
    language::choose(cx, language);
    let Some(Store(path)) = cx.try_global::<Store>() else {
        return;
    };
    if let Err(error) = save(path, &Settings { language }) {
        tracing::warn!(%error, "the choice could not be kept");
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use gpui::{Modifiers, TestAppContext, px, size};

    use super::{Settings, load, save, start};
    use crate::actions::OpenSettings;
    use crate::language::{self, LanguageChoice, LanguageSetting};
    use crate::shell::Shell;

    /// A folder of one test, removed when the test ends.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("cronus-settings-{}-{name}", std::process::id()));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        /// The file, in a folder that does not exist yet.
        fn file(&self) -> PathBuf {
            self.0.join("Cronus").join("settings.json")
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

    const RUSSIAN: Settings = Settings {
        language: LanguageChoice::Russian,
    };

    #[test]
    fn what_is_saved_is_read_back_and_no_draft_stays() {
        let folder = Folder::new("round-trip");
        let file = folder.file();

        for language in LanguageChoice::ALL {
            save(&file, &Settings { language }).unwrap();
            assert_eq!(load(&file), Settings { language });
        }
        assert_eq!(fs::read_dir(file.parent().unwrap()).unwrap().count(), 1);
    }

    #[test]
    fn a_missing_file_gives_the_default() {
        let folder = Folder::new("missing");

        assert_eq!(load(&folder.file()), Settings::default());
    }

    #[test]
    fn a_damaged_file_gives_the_default_and_can_be_written_over() {
        let folder = Folder::new("damaged");

        for text in ["", "{\"language\": ", "[1, 2]", "\u{0}\u{0}"] {
            let file = folder.holding(text);
            assert_eq!(load(&file), Settings::default(), "{text:?}");

            save(&file, &RUSSIAN).unwrap();
            assert_eq!(load(&file), RUSSIAN, "{text:?}");
        }
    }

    #[test]
    fn an_unknown_value_gives_the_default() {
        let folder = Folder::new("unknown");

        for text in [r#"{"language": "de"}"#, r#"{"language": 7}"#] {
            assert_eq!(load(&folder.holding(text)), Settings::default(), "{text}");
        }
    }

    #[test]
    fn what_a_later_version_kept_is_left_alone() {
        let folder = Folder::new("later");
        let file = folder.holding(r#"{"version": 3, "language": "en", "accent": "teal"}"#);

        save(&file, &RUSSIAN).unwrap();

        let text = fs::read_to_string(&file).unwrap();
        let stored: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(
            stored,
            serde_json::json!({"version": 3, "language": "ru", "accent": "teal"})
        );
    }

    #[gpui::test]
    fn a_choice_made_on_the_page_holds_in_the_next_run(cx: &mut TestAppContext) {
        let folder = Folder::new("next-run");
        let file = folder.file();
        cx.update(|cx| start(cx, Some(file.clone())));
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));
        window.simulate_resize(size(px(640.0), px(400.0)));
        window.dispatch_action(OpenSettings);

        let russian = window.debug_bounds("language-Russian").unwrap();
        window.simulate_click(russian.center(), Modifiers::default());

        assert_eq!(load(&file), RUSSIAN);
        window.update(|_, cx| {
            cx.set_global(LanguageSetting::default());
            start(cx, Some(file.clone()));
            assert_eq!(language::choice(cx), LanguageChoice::Russian);
        });
    }
}
