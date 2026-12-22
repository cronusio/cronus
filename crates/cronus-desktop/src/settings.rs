//! What the person chose, kept on the device between starts.
//!
//! One JSON file under the user's local application data. Keys this version does not know are left
//! as they are, so that an earlier build does not drop what a later one kept.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use gpui::{App, Global};
use serde_json::{Map, Value};

use crate::appearance::{self, ColorScheme, Theme};
use crate::features::{self, FeatureOrder};
use crate::interface::{self, ChosenPlace, ChosenSide, DraggedWidth, Side, TabsPlace};
use crate::language::{self, LanguageChoice, LanguageSetting};

/// The version of the form of the file.
const FORM_VERSION: u64 = 1;

/// The choices that are kept.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Settings {
    pub(crate) language: LanguageChoice,
    pub(crate) color_scheme: ColorScheme,
    pub(crate) theme: Theme,
    /// The width the side panel was dragged to.
    pub(crate) side_panel: Option<DraggedWidth>,
    /// Where the tabs of the projects were put.
    pub(crate) tabs: Option<ChosenPlace>,
    /// Which side the side panels were put at.
    pub(crate) panel: Option<ChosenSide>,
    /// The order of the entries of the side panel of a workspace.
    pub(crate) features: FeatureOrder,
}

/// Where the file lives, or nothing when the system names no place for application data.
pub(crate) fn default_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(|data| PathBuf::from(data).join("Cronus").join("settings.json"))
}

/// Reads the kept choices. What cannot be read or is not known gives the default and a line in the
/// log.
pub(crate) fn load(path: &Path) -> Settings {
    let stored = read(path);
    Settings {
        language: kept(&stored, "language", LanguageChoice::from_code),
        color_scheme: kept(&stored, "appearance", ColorScheme::from_code),
        theme: kept(&stored, "theme", Theme::from_code),
        side_panel: stored.get("side_panel").and_then(dragged_width),
        tabs: stored.get("tabs").and_then(chosen_place),
        panel: stored.get("panel").and_then(chosen_side),
        features: stored
            .get("features")
            .map(feature_order)
            .unwrap_or_default(),
    }
}

/// The chosen place of the tabs of the file, when it is one.
fn chosen_place(value: &Value) -> Option<ChosenPlace> {
    let side = |key| value.get(key)?.as_str().and_then(TabsPlace::from_code);
    let chosen = side("place").zip(side("from"));
    if chosen.is_none() {
        tracing::warn!("the kept place of the tabs cannot be read");
    }
    chosen.map(|(place, from)| ChosenPlace { place, from })
}

/// The order of the entries of the side panel in the file, or the one it starts with.
fn feature_order(value: &Value) -> FeatureOrder {
    let Some(entries) = value.as_array() else {
        tracing::warn!("the kept order of the side panel cannot be read");
        return FeatureOrder::default();
    };
    FeatureOrder::from_codes(entries.iter().filter_map(Value::as_str))
}

/// The chosen side of the side panels of the file, when it is one.
fn chosen_side(value: &Value) -> Option<ChosenSide> {
    let side = |key| value.get(key)?.as_str().and_then(Side::from_code);
    let chosen = side("side").zip(side("from"));
    if chosen.is_none() {
        tracing::warn!("the kept side of the side panels cannot be read");
    }
    chosen.map(|(side, from)| ChosenSide { side, from })
}

/// The dragged width of the file, when it is one.
fn dragged_width(value: &Value) -> Option<DraggedWidth> {
    let number = |key| value.get(key)?.as_u64()?.try_into().ok();
    let width = number("width").zip(number("from"));
    if width.is_none() {
        tracing::warn!("the kept width of the side panel cannot be read");
    }
    width.map(|(width, from)| DraggedWidth { width, from })
}

/// One choice of the file, or its default when the file names none or one that is not known.
fn kept<T: Default>(
    stored: &Map<String, Value>,
    key: &str,
    from_code: impl Fn(&str) -> Option<T>,
) -> T {
    let Some(value) = stored.get(key) else {
        return T::default();
    };
    value.as_str().and_then(from_code).unwrap_or_else(|| {
        tracing::warn!(key, "a kept choice is not known; using the default");
        T::default()
    })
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
    stored.insert("appearance".into(), settings.color_scheme.code().into());
    stored.insert("theme".into(), settings.theme.code().into());
    match settings.side_panel {
        Some(DraggedWidth { width, from }) => stored.insert(
            "side_panel".into(),
            serde_json::json!({ "width": width, "from": from }),
        ),
        None => stored.remove("side_panel"),
    };
    match settings.tabs {
        Some(ChosenPlace { place, from }) => stored.insert(
            "tabs".into(),
            serde_json::json!({ "place": place.code(), "from": from.code() }),
        ),
        None => stored.remove("tabs"),
    };
    match settings.panel {
        Some(ChosenSide { side, from }) => stored.insert(
            "panel".into(),
            serde_json::json!({ "side": side.code(), "from": from.code() }),
        ),
        None => stored.remove("panel"),
    };
    if settings.features == FeatureOrder::default() {
        stored.remove("features");
    } else {
        stored.insert(
            "features".into(),
            settings.features.codes().as_slice().into(),
        );
    }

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
    appearance::choose_color_scheme(cx, settings.color_scheme);
    appearance::choose_theme(cx, settings.theme);
    interface::set_dragged(cx, settings.side_panel);
    interface::set_chosen_place(cx, settings.tabs);
    interface::set_chosen_side(cx, settings.panel);
    features::set_order(cx, settings.features);
    match path {
        Some(path) => cx.set_global(Store(path)),
        None => tracing::warn!("no place for application data; choices will not be kept"),
    }
}

/// Puts a language in force and keeps the choice.
pub(crate) fn choose_language(cx: &mut App, language: LanguageChoice) {
    language::choose(cx, language);
    keep(cx);
}

/// Puts a colour scheme in force and keeps the choice.
pub(crate) fn choose_color_scheme(cx: &mut App, scheme: ColorScheme) {
    appearance::choose_color_scheme(cx, scheme);
    keep(cx);
}

/// Puts a theme in force and keeps the choice.
pub(crate) fn choose_theme(cx: &mut App, theme: Theme) {
    appearance::choose_theme(cx, theme);
    keep(cx);
}

/// Puts the tabs of the projects at a side of the content area and keeps the choice.
pub(crate) fn choose_tabs_place(cx: &mut App, place: TabsPlace) {
    interface::place_tabs(cx, place);
    keep(cx);
}

/// Puts the side panels at a side of their place and keeps the choice.
pub(crate) fn choose_panel_side(cx: &mut App, side: Side) {
    interface::place_panel(cx, side);
    keep(cx);
}

/// Puts the entries of the side panel in an order and keeps it.
pub(crate) fn order_features(cx: &mut App, order: FeatureOrder) {
    features::set_order(cx, order);
    keep(cx);
}

/// Keeps the width the side panel was dragged to, once the drag is over.
pub(crate) fn keep_panel_width(cx: &App) {
    keep(cx);
}

/// Writes the choices in force. A choice that cannot be kept still holds until the application
/// closes.
fn keep(cx: &App) {
    let Some(Store(path)) = cx.try_global::<Store>() else {
        return;
    };
    let settings = Settings {
        language: language::choice(cx),
        color_scheme: appearance::color_scheme(cx),
        theme: appearance::theme(cx),
        side_panel: interface::dragged(cx),
        tabs: interface::chosen_place(cx),
        panel: interface::chosen_side(cx),
        features: features::order(cx),
    };
    if let Err(error) = save(path, &settings) {
        tracing::warn!(%error, "the choice could not be kept");
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use gpui::{Modifiers, TestAppContext, px, size};

    use super::{Settings, load, save, start};
    use crate::appearance::{self, ColorScheme, Theme};
    use crate::commands::{self, Run, SETTINGS_OPEN};
    use crate::features::{Feature, FeatureOrder};
    use crate::interface::{ChosenPlace, DraggedWidth, TabsPlace};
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
        color_scheme: ColorScheme::Light,
        theme: Theme::Nord,
        side_panel: None,
        tabs: None,
        panel: None,
        features: FeatureOrder::STARTING,
    };

    #[test]
    fn what_is_saved_is_read_back_and_no_draft_stays() {
        let folder = Folder::new("round-trip");
        let file = folder.file();

        for language in LanguageChoice::ALL {
            for color_scheme in ColorScheme::ALL {
                for theme in Theme::ALL {
                    let settings = Settings {
                        language,
                        color_scheme,
                        theme,
                        side_panel: None,
                        tabs: None,
                        panel: None,
                        features: FeatureOrder::default(),
                    };
                    save(&file, &settings).unwrap();
                    assert_eq!(load(&file), settings);
                }
            }
        }
        assert_eq!(fs::read_dir(file.parent().unwrap()).unwrap().count(), 1);
    }

    #[test]
    fn a_dragged_width_is_kept_and_forgotten() {
        let folder = Folder::new("width");
        let file = folder.file();
        let dragged = Settings {
            side_panel: Some(DraggedWidth {
                width: 340,
                from: 264,
            }),
            ..Settings::default()
        };

        save(&file, &dragged).unwrap();
        assert_eq!(load(&file), dragged);
        save(&file, &Settings::default()).unwrap();
        assert_eq!(load(&file), Settings::default());
        assert!(!fs::read_to_string(&file).unwrap().contains("side_panel"));
    }

    #[test]
    fn the_chosen_place_of_the_tabs_is_kept_and_forgotten() {
        let folder = Folder::new("tabs");
        let file = folder.file();

        for place in TabsPlace::ALL {
            let chosen = Settings {
                tabs: Some(ChosenPlace {
                    place,
                    from: TabsPlace::Top,
                }),
                ..Settings::default()
            };
            save(&file, &chosen).unwrap();
            assert_eq!(load(&file), chosen);
        }
        save(&file, &Settings::default()).unwrap();
        assert!(!fs::read_to_string(&file).unwrap().contains("tabs"));

        let unknown = folder.holding(r#"{"tabs": {"place": "middle", "from": "top"}}"#);
        assert_eq!(load(&unknown).tabs, None);
    }

    #[test]
    fn the_chosen_side_of_the_panels_is_kept_and_forgotten() {
        use crate::interface::{ChosenSide, Side};

        let folder = Folder::new("panel");
        let file = folder.file();

        for side in Side::ALL {
            let chosen = Settings {
                panel: Some(ChosenSide {
                    side,
                    from: Side::Left,
                }),
                ..Settings::default()
            };
            save(&file, &chosen).unwrap();
            assert_eq!(load(&file), chosen);
        }
        save(&file, &Settings::default()).unwrap();
        assert!(!fs::read_to_string(&file).unwrap().contains("panel"));

        let unknown = folder.holding(r#"{"panel": {"side": "top", "from": "left"}}"#);
        assert_eq!(load(&unknown).panel, None);
    }

    #[test]
    fn the_order_of_the_side_panel_is_kept_and_forgotten() {
        let folder = Folder::new("features");
        let file = folder.file();
        let changed = Settings {
            features: FeatureOrder::default().moved(Feature::Kanban, 4),
            ..Settings::default()
        };

        save(&file, &changed).unwrap();
        assert_eq!(load(&file), changed);
        save(&file, &Settings::default()).unwrap();
        assert!(!fs::read_to_string(&file).unwrap().contains("features"));

        for text in [r#"{"features": "kanban"}"#, r#"{"features": [7, null]}"#] {
            let file = folder.holding(text);
            assert_eq!(load(&file), Settings::default(), "{text}");
        }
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

        for text in [
            r#"{"language": "de"}"#,
            r#"{"language": 7}"#,
            r#"{"appearance": "sepia"}"#,
            r#"{"appearance": null}"#,
            r#"{"theme": "solarized"}"#,
        ] {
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
            serde_json::json!({
                "version": 3,
                "language": "ru",
                "appearance": "light",
                "theme": "nord",
                "accent": "teal"
            })
        );
    }

    #[gpui::test]
    fn a_choice_made_on_the_page_holds_in_the_next_run(cx: &mut TestAppContext) {
        let folder = Folder::new("next-run");
        let file = folder.file();
        cx.update(|cx| {
            crate::kit::init(cx);
            commands::start(cx);
            start(cx, Some(file.clone()));
        });
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));
        window.simulate_resize(size(px(1280.0), px(1000.0)));
        window.dispatch_action(Run::new(SETTINGS_OPEN.name));

        for part in [
            "language-field",
            "language-Russian",
            "settings-section-Appearance",
            "scheme-Light",
            "theme-Nord",
        ] {
            let bounds = window.debug_bounds(part).unwrap();
            window.simulate_click(bounds.center(), Modifiers::default());
        }

        assert_eq!(load(&file), RUSSIAN);
        window.update(|_, cx| {
            cx.set_global(LanguageSetting::default());
            appearance::choose_color_scheme(cx, ColorScheme::System);
            appearance::choose_theme(cx, Theme::Cronus);
            start(cx, Some(file.clone()));
            assert_eq!(language::choice(cx), LanguageChoice::Russian);
            assert_eq!(appearance::color_scheme(cx), ColorScheme::Light);
            assert_eq!(appearance::theme(cx), Theme::Nord);
        });
    }
}
