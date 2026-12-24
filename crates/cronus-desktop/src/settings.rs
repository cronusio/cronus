//! What the person chose, kept on the device between starts.
//!
//! One JSON file in the folder of the person. Keys this version does not know are left
//! as they are, so that an earlier build does not drop what a later one kept.

use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use cronus_core::kept_choices::Choices;
use cronus_core::kept_file::{self, stamp};
use cronus_core::kept_projects::{decode, encode};
use gpui::{App, Global};
use serde_json::{Map, Value};

use crate::appearance::{self, ColorScheme, Theme};
use crate::features::{self, FeatureOrder};
use crate::interface::{self, ChosenPlace, ChosenSide, DraggedWidth, Side, TabsPlace};
use crate::language::{self, LanguageChoice, LanguageSetting};
use crate::projects_folder;
use crate::updates;

/// How often the file is looked at for a change made by another program.
const CHECK_EVERY: Duration = Duration::from_millis(500);

/// What the file holds, for the log.
const HOLDS: &str = "the settings";

/// The choices that are kept.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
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
    /// The folder the projects are kept in, when one was chosen.
    pub(crate) projects_folder: Option<PathBuf>,
    /// Whether Cronus may look for new versions by itself, when the person said so here.
    pub(crate) look_for_versions: Option<bool>,
}

/// Reads the kept choices. What cannot be read or is not known gives the default and a line in the
/// log.
pub(crate) fn load(path: &Path) -> Settings {
    of(&kept_file::read(path, HOLDS))
}

/// The choices that stand in the file.
fn of(stored: &Map<String, Value>) -> Settings {
    let Choices {
        language,
        color_scheme,
        theme,
    } = Choices::of(stored);
    Settings {
        language,
        color_scheme,
        theme,
        side_panel: stored.get("side_panel").and_then(dragged_width),
        tabs: stored.get("tabs").and_then(chosen_place),
        panel: stored.get("panel").and_then(chosen_side),
        features: stored
            .get("features")
            .map(feature_order)
            .unwrap_or_default(),
        projects_folder: stored.get("projects_folder").and_then(folder),
        look_for_versions: stored.get("look_for_versions").and_then(yes_or_no),
    }
}

/// The answer of the file, when it is one.
fn yes_or_no(value: &Value) -> Option<bool> {
    let answer = value.as_bool();
    if answer.is_none() {
        tracing::warn!("the kept answer about new versions cannot be read");
    }
    answer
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

/// The folder of the file, when it is a whole path.
fn folder(value: &Value) -> Option<PathBuf> {
    let folder = decode(value).filter(|folder| folder.is_absolute());
    if folder.is_none() {
        tracing::warn!("the kept folder of the projects cannot be read");
    }
    folder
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

/// Writes the choices.
pub(crate) fn save(path: &Path, settings: &Settings) -> io::Result<()> {
    let mut stored = kept_file::read(path, HOLDS);
    let choices = Choices {
        language: settings.language,
        color_scheme: settings.color_scheme,
        theme: settings.theme,
    };
    choices.put_into(&mut stored);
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
    match &settings.projects_folder {
        Some(folder) => stored.insert("projects_folder".into(), encode(folder)),
        None => stored.remove("projects_folder"),
    };
    match settings.look_for_versions {
        Some(allowed) => stored.insert("look_for_versions".into(), allowed.into()),
        None => stored.remove("look_for_versions"),
    };
    if settings.features == FeatureOrder::default() {
        stored.remove("features");
    } else {
        stored.insert(
            "features".into(),
            settings.features.codes().as_slice().into(),
        );
    }

    kept_file::write(path, stored)
}

/// The file the running application keeps its choices in.
struct Store {
    path: PathBuf,
    /// What the file holds, as far as is known.
    seen: Settings,
}

impl Global for Store {}

/// Puts the kept choices in force and remembers where to keep later ones.
pub(crate) fn start(cx: &mut App, path: Option<PathBuf>) {
    let settings = path.as_deref().map(load).unwrap_or_default();
    let seen = settings.clone();
    cx.set_global(LanguageSetting::from_system(settings.language));
    appearance::choose_color_scheme(cx, settings.color_scheme);
    appearance::choose_theme(cx, settings.theme);
    interface::set_dragged(cx, settings.side_panel);
    interface::set_chosen_place(cx, settings.tabs);
    interface::set_chosen_side(cx, settings.panel);
    features::set_order(cx, settings.features);
    projects_folder::set_chosen(cx, settings.projects_folder);
    updates::set_chosen(cx, settings.look_for_versions);
    match path {
        Some(path) => {
            cx.set_global(Store { path, seen });
            watch(cx);
        }
        None => tracing::warn!("no folder of the person; choices will not be kept"),
    }
}

/// Goes on looking whether another program of Cronus changed the file.
fn watch(cx: &App) {
    cx.spawn(async move |cx| {
        let mut seen = cx.update(|cx| cx.try_global::<Store>().map(|store| stamp(&store.path)));
        loop {
            cx.background_executor().timer(CHECK_EVERY).await;
            let now = cx.update(|cx| cx.try_global::<Store>().map(|store| stamp(&store.path)));
            if seen != now {
                seen = now;
                cx.update(take_up);
            }
        }
    })
    .detach();
}

/// Puts in force what another program changed in the file since it was read or written here. What
/// was changed here in the meantime and is not kept yet holds against it.
fn take_up(cx: &mut App) {
    let Some(Store { path, seen }) = cx.try_global::<Store>() else {
        return;
    };
    let now = match kept_file::look(path) {
        Ok(Some(stored)) => of(&stored),
        // A file that was taken away says nothing.
        Ok(None) => return,
        Err(error) => {
            tracing::warn!(%error, "the changed settings cannot be read; the old ones hold");
            return;
        }
    };
    if now == *seen {
        return;
    }
    let (seen, mine) = (seen.clone(), in_force(cx));

    if let Some(language) = news(&seen.language, &mine.language, &now.language) {
        language::choose(cx, language);
    }
    if let Some(scheme) = news(&seen.color_scheme, &mine.color_scheme, &now.color_scheme) {
        appearance::choose_color_scheme(cx, scheme);
    }
    if let Some(theme) = news(&seen.theme, &mine.theme, &now.theme) {
        appearance::choose_theme(cx, theme);
    }
    if let Some(width) = news(&seen.side_panel, &mine.side_panel, &now.side_panel) {
        interface::set_dragged(cx, width);
    }
    if let Some(place) = news(&seen.tabs, &mine.tabs, &now.tabs) {
        interface::set_chosen_place(cx, place);
    }
    if let Some(side) = news(&seen.panel, &mine.panel, &now.panel) {
        interface::set_chosen_side(cx, side);
    }
    if let Some(order) = news(&seen.features, &mine.features, &now.features) {
        features::set_order(cx, order);
    }
    let folder = news(
        &seen.projects_folder,
        &mine.projects_folder,
        &now.projects_folder,
    );
    if let Some(folder) = folder {
        projects_folder::set_chosen(cx, folder);
    }
    let looking = news(
        &seen.look_for_versions,
        &mine.look_for_versions,
        &now.look_for_versions,
    );
    if let Some(allowed) = looking {
        updates::set_chosen(cx, allowed);
    }
    cx.global_mut::<Store>().seen = now;
    cx.refresh_windows();
}

/// What the file says now, when that is new and nothing else was chosen here since.
fn news<T: Clone + PartialEq>(seen: &T, mine: &T, now: &T) -> Option<T> {
    (now != seen && mine == seen).then(|| now.clone())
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

/// Makes a folder the one the projects are kept in and keeps the choice.
pub(crate) fn choose_projects_folder(cx: &mut App, folder: PathBuf) {
    projects_folder::set_chosen(cx, Some(folder));
    keep(cx);
}

/// Lets Cronus look for new versions by itself, or not, and keeps the choice.
pub(crate) fn choose_looking(cx: &mut App, allowed: bool) {
    updates::set_chosen(cx, Some(allowed));
    keep(cx);
}

/// Goes back to what was answered about new versions at the installation, and keeps that.
pub(crate) fn forget_looking(cx: &mut App) {
    updates::set_chosen(cx, None);
    keep(cx);
}

/// Gives the tabs of the projects back the place the interface file names, and keeps that.
pub(crate) fn forget_tabs_place(cx: &mut App) {
    interface::set_chosen_place(cx, None);
    keep(cx);
}

/// Gives the side panels back the side the interface file names, and keeps that.
pub(crate) fn forget_panel_side(cx: &mut App) {
    interface::set_chosen_side(cx, None);
    keep(cx);
}

/// Gives the projects back the folder they are kept in at first, and keeps that.
pub(crate) fn forget_projects_folder(cx: &mut App) {
    projects_folder::set_chosen(cx, None);
    keep(cx);
}

/// Keeps the width the side panel was dragged to, once the drag is over.
pub(crate) fn keep_panel_width(cx: &mut App) {
    keep(cx);
}

/// The choices in force.
fn in_force(cx: &App) -> Settings {
    Settings {
        language: language::choice(cx),
        color_scheme: appearance::color_scheme(cx),
        theme: appearance::theme(cx),
        side_panel: interface::dragged(cx),
        tabs: interface::chosen_place(cx),
        panel: interface::chosen_side(cx),
        features: features::order(cx),
        projects_folder: projects_folder::chosen(cx),
        look_for_versions: updates::chosen(cx),
    }
}

/// Writes the choices in force, those another program made in the meantime among them. A choice that
/// cannot be kept still holds until the application closes.
fn keep(cx: &mut App) {
    let Some(path) = cx.try_global::<Store>().map(|store| store.path.clone()) else {
        return;
    };
    kept_file::alone(&path, || {
        take_up(cx);
        let settings = in_force(cx);
        match save(&path, &settings) {
            Ok(()) => cx.global_mut::<Store>().seen = settings,
            Err(error) => tracing::warn!(%error, "the choice could not be kept"),
        }
    });
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use gpui::{Modifiers, TestAppContext, VisualTestContext, px, size};

    use super::{Settings, load, save, start};
    use crate::appearance::{self, ColorScheme, Theme};
    use crate::commands::{self, Run, SETTINGS_OPEN};
    use crate::features::{Feature, FeatureOrder};
    use crate::interface::{ChosenPlace, DraggedWidth, TabsPlace};
    use crate::language::{self, LanguageChoice, LanguageSetting};
    use crate::projects_folder;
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
        projects_folder: None,
        look_for_versions: None,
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
                        projects_folder: None,
                        look_for_versions: None,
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
    fn the_answer_about_new_versions_is_kept_and_forgotten() {
        let folder = Folder::new("looking");
        let file = folder.file();

        for allowed in [true, false] {
            let chosen = Settings {
                look_for_versions: Some(allowed),
                ..Settings::default()
            };
            save(&file, &chosen).unwrap();
            assert_eq!(load(&file), chosen);
        }
        save(&file, &Settings::default()).unwrap();
        assert!(!fs::read_to_string(&file).unwrap().contains("look_for"));

        let unclear = folder.holding(r#"{"look_for_versions": "yes"}"#);
        assert_eq!(load(&unclear).look_for_versions, None);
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
    fn the_folder_of_the_projects_is_kept_and_forgotten() {
        let folder = Folder::new("projects");
        let file = folder.file();
        let chosen = Settings {
            projects_folder: Some(folder.0.join("Мои проекты")),
            ..Settings::default()
        };

        save(&file, &chosen).unwrap();
        assert_eq!(load(&file), chosen);
        save(&file, &Settings::default()).unwrap();
        assert!(
            !fs::read_to_string(&file)
                .unwrap()
                .contains("projects_folder")
        );

        // Only a whole path says where the folder is.
        for text in [
            r#"{"projects_folder": "work"}"#,
            r#"{"projects_folder": ""}"#,
            r#"{"projects_folder": 7}"#,
        ] {
            assert_eq!(load(&folder.holding(text)).projects_folder, None, "{text}");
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

    /// Lets the application look at the file again.
    fn wait(window: &VisualTestContext) {
        window.executor().advance_clock(super::CHECK_EVERY * 2);
        window.run_until_parked();
    }

    #[gpui::test]
    fn what_another_program_changes_is_taken_up_and_not_written_over(cx: &mut TestAppContext) {
        let folder = Folder::new("another");
        let file = folder.holding(r#"{"theme": "nord", "language": "en"}"#);
        cx.update(|cx| {
            crate::kit::init(cx);
            commands::start(cx);
            start(cx, Some(file.clone()));
        });
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));
        let changed = |theme, language| Settings {
            theme,
            language,
            ..Settings::default()
        };

        save(&file, &changed(Theme::Gruvbox, LanguageChoice::English)).unwrap();
        wait(window);
        window.update(|_, cx| assert_eq!(appearance::theme(cx), Theme::Gruvbox));

        // Changed there and here before the application looked: both hold.
        save(&file, &changed(Theme::Catppuccin, LanguageChoice::English)).unwrap();
        window.update(|_, cx| super::choose_language(cx, LanguageChoice::Russian));
        assert_eq!(
            load(&file),
            changed(Theme::Catppuccin, LanguageChoice::Russian)
        );
        window.update(|_, cx| assert_eq!(appearance::theme(cx), Theme::Catppuccin));

        // The same choice made in both: the one made last, here, holds.
        save(&file, &changed(Theme::Cronus, LanguageChoice::Russian)).unwrap();
        window.update(|_, cx| super::choose_theme(cx, Theme::Nord));
        assert_eq!(load(&file).theme, Theme::Nord);
    }

    #[gpui::test]
    fn a_file_that_goes_or_breaks_while_it_runs_changes_nothing(cx: &mut TestAppContext) {
        let folder = Folder::new("breaks");
        let file = folder.holding(r#"{"theme": "nord"}"#);
        cx.update(|cx| {
            crate::kit::init(cx);
            start(cx, Some(file.clone()));
        });
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));

        fs::write(&file, r#"{"theme": "#).unwrap();
        wait(window);
        window.update(|_, cx| assert_eq!(appearance::theme(cx), Theme::Nord));
        fs::remove_file(&file).unwrap();
        wait(window);
        window.update(|_, cx| assert_eq!(appearance::theme(cx), Theme::Nord));
    }

    #[gpui::test]
    fn the_folder_chosen_on_the_page_holds_in_the_next_run(cx: &mut TestAppContext) {
        let folder = Folder::new("next-folder");
        let file = folder.file();
        cx.update(|cx| {
            crate::kit::init(cx);
            commands::start(cx);
            start(cx, Some(file.clone()));
        });
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));
        window.simulate_resize(size(px(1280.0), px(1000.0)));
        window.dispatch_action(Run::new(SETTINGS_OPEN.name));
        let choose = |window: &mut VisualTestContext, answer: Option<PathBuf>| {
            let button = window.debug_bounds("settings-folder-choose").unwrap();
            window.simulate_click(button.center(), Modifiers::default());
            window.simulate_path_prompt_response(|options| {
                assert!(options.directories && !options.multiple && !options.files);
                Some(vec![answer?])
            });
            window.run_until_parked();
        };

        choose(window, None);
        assert!(!file.exists());
        choose(window, Some(folder.0.clone()));

        assert_eq!(load(&file).projects_folder, Some(folder.0.clone()));
        window.update(|_, cx| {
            projects_folder::set_chosen(cx, None);
            start(cx, Some(file.clone()));
            assert_eq!(projects_folder::current(cx), folder.0);
        });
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
