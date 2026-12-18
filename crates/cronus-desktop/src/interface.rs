//! How the interface is shaped: the values a person sets by hand in `interface.ron`.
//!
//! The file is written once, with a comment on its keys, when there is none. After that it is only
//! read: what a person typed there, comments included, is theirs. A saved change is taken up while
//! the application runs.

use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use gpui::{App, Global, SharedString};
use serde::Deserialize;

use crate::{fonts, style};

/// How often the file is looked at for a change.
const CHECK_EVERY: Duration = Duration::from_millis(500);

/// The narrowest and the widest a side panel may be set to.
const PANEL_LIMITS: (f32, f32) = (180.0, 600.0);
/// What a side panel leaves of a narrow window for the page beside it.
const PAGE_ROOM: f32 = 320.0;

/// The file as it is written when there is none.
const TEMPLATE: &str = r#"// Cronus interface.
//
// The program starts with its own values, so every key below is written as a comment: take the two
// slashes off a line to set it. Change a value and save the file: the window follows at once.
// Lengths are in units, one unit being one dot of the screen at 100 % display scaling. A key that
// is left out keeps what the program starts with.
// A value outside its range is brought to the nearest end of the range. While the file cannot be
// read the values stay as they were, and the appearance settings show what is wrong.
// Delete the file and start Cronus again to get it back as it was written.
//
// Language, colour scheme and theme are chosen in the settings of the application.
(
    // Where the tabs of the projects stand: Top, Bottom, Left or Right. At a side they stand one
    // under another. The appearance settings have the same choice; the one changed last holds.
    // tabs: Top,

    // Rounding of the corners of cards and panels: 0 is square, 10 is the roundest.
    // Fields, buttons, menus and whatever else stands inside them follow it and are rounded less.
    // corner_radius: 10,

    // The text of the interface.
    // text: (
        // "" is Geist, the font Cronus comes with. Or name an installed font family,
        // for example "Segoe UI" or "Cascadia Code".
        // font: "",
        // Size of ordinary text, from 11 to 16. Headings and small text follow it.
        // size: 13,
    // ),

    // Code, paths and whatever else is read character by character.
    // code: (
        // "" is JetBrains Mono, which Cronus comes with. Or name an installed monospaced
        // family, for example "Cascadia Code" or "Consolas".
        // font: "",
        // From 10 to 20.
        // size: 12,
    // ),

    // The panel at the side of the settings and of a project.
    // side_panel: (
        // Left or Right.
        // position: Left,
        // The width it starts with. Its edge can be dragged to another width;
        // a double click on the edge returns to this one.
        // width: 264,
        // The narrowest and the widest it can be, both from 180 to 600.
        // min_width: 220,
        // max_width: 420,
    // ),

    // The strips along the top and the bottom of the window.
    // bars: (
        // title_height: 32, // from 28 to 44
        // status_height: 26, // from 20 to 36
    // ),

    // A page of the settings.
    // page: (
        // The widest its column grows, from 560 to 1400.
        // max_width: 860,
    // ),
)
"#;

/// Everything the file sets.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Interface {
    pub(crate) tabs: TabsPlace,
    pub(crate) corner_radius: f32,
    pub(crate) text: Lettering,
    pub(crate) code: Code,
    pub(crate) side_panel: SidePanel,
    pub(crate) bars: Bars,
    pub(crate) page: Page,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Lettering {
    /// Name of a font family; empty for the font the application carries.
    pub(crate) font: String,
    pub(crate) size: f32,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Code {
    /// Name of a monospaced font family; empty for the one the application carries.
    pub(crate) font: String,
    pub(crate) size: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub(crate) enum Side {
    #[default]
    #[serde(alias = "left")]
    Left,
    #[serde(alias = "right")]
    Right,
}

impl Side {
    pub(crate) const ALL: [Self; 2] = [Self::Left, Self::Right];

    /// How the choice is written in the settings file.
    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }

    pub(crate) fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|side| side.code() == code)
    }
}

/// The side of the content area the tabs of the projects stand at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub(crate) enum TabsPlace {
    #[default]
    #[serde(alias = "top")]
    Top,
    #[serde(alias = "bottom")]
    Bottom,
    #[serde(alias = "left")]
    Left,
    #[serde(alias = "right")]
    Right,
}

impl TabsPlace {
    pub(crate) const ALL: [Self; 4] = [Self::Top, Self::Bottom, Self::Left, Self::Right];

    /// How the choice is written in the settings file.
    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
            Self::Left => "left",
            Self::Right => "right",
        }
    }

    pub(crate) fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|place| place.code() == code)
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct SidePanel {
    pub(crate) position: Side,
    pub(crate) width: f32,
    pub(crate) min_width: f32,
    pub(crate) max_width: f32,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Bars {
    pub(crate) title_height: f32,
    pub(crate) status_height: f32,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Page {
    pub(crate) max_width: f32,
}

impl Interface {
    pub(crate) const DEFAULT: Self = Self {
        tabs: TabsPlace::Top,
        corner_radius: style::CORNER_RADIUS,
        text: Lettering {
            font: String::new(),
            size: style::TEXT_SIZE,
        },
        code: Code {
            font: String::new(),
            size: style::CODE_SIZE,
        },
        side_panel: SidePanel {
            position: Side::Left,
            width: style::PANEL_WIDTH,
            min_width: style::PANEL_MIN_WIDTH,
            max_width: style::PANEL_MAX_WIDTH,
        },
        bars: Bars {
            title_height: style::TITLE_HEIGHT,
            status_height: style::STATUS_HEIGHT,
        },
        page: Page {
            max_width: style::PAGE_MAX_WIDTH,
        },
    };

    /// Brings every value inside its range and says which were outside.
    fn bring_into_range(&mut self) -> Vec<String> {
        let mut notes = Vec::new();
        let default = Self::DEFAULT;
        let mut within = |name, value: &mut f32, (low, high): (f32, f32), fallback: f32| {
            // Not a number is inside no range.
            let set = if value.is_nan() {
                fallback
            } else {
                value.clamp(low, high)
            };
            if set != *value {
                notes.push(format!(
                    "{name}: {value} is outside {low} to {high}, {set} is used"
                ));
                *value = set;
            }
        };

        within(
            "corner_radius",
            &mut self.corner_radius,
            (0.0, 10.0),
            default.corner_radius,
        );
        within(
            "text.size",
            &mut self.text.size,
            (11.0, 16.0),
            default.text.size,
        );
        within(
            "code.size",
            &mut self.code.size,
            (10.0, 20.0),
            default.code.size,
        );
        let panel = &mut self.side_panel;
        within(
            "side_panel.min_width",
            &mut panel.min_width,
            PANEL_LIMITS,
            default.side_panel.min_width,
        );
        within(
            "side_panel.max_width",
            &mut panel.max_width,
            (panel.min_width, PANEL_LIMITS.1),
            default.side_panel.max_width,
        );
        within(
            "side_panel.width",
            &mut panel.width,
            (panel.min_width, panel.max_width),
            default.side_panel.width.max(panel.min_width),
        );
        within(
            "bars.title_height",
            &mut self.bars.title_height,
            (28.0, 44.0),
            default.bars.title_height,
        );
        within(
            "bars.status_height",
            &mut self.bars.status_height,
            (20.0, 36.0),
            default.bars.status_height,
        );
        within(
            "page.max_width",
            &mut self.page.max_width,
            (560.0, 1400.0),
            default.page.max_width,
        );
        notes
    }
}

impl Default for Interface {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl Default for Lettering {
    fn default() -> Self {
        Interface::DEFAULT.text
    }
}

impl Default for Code {
    fn default() -> Self {
        Interface::DEFAULT.code
    }
}

impl Default for SidePanel {
    fn default() -> Self {
        Interface::DEFAULT.side_panel
    }
}

impl Default for Bars {
    fn default() -> Self {
        Interface::DEFAULT.bars
    }
}

impl Default for Page {
    fn default() -> Self {
        Interface::DEFAULT.page
    }
}

/// Reads the text of the file: the values, inside their ranges, and what had to be brought there.
pub(crate) fn parse(text: &str) -> Result<(Interface, Vec<String>), String> {
    // Some editors begin a file with a byte order mark.
    let text = text.trim_start_matches('\u{feff}');
    let mut values: Interface = ron::from_str(text).map_err(|error| error.to_string())?;
    let notes = values.bring_into_range();
    Ok((values, notes))
}

/// Where the file lives, or nothing when the system names no place for application data.
pub(crate) fn default_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(|data| PathBuf::from(data).join("Cronus").join("interface.ron"))
}

/// Writes the file when there is none; one that is there is left as it is.
fn create(path: &Path) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    match fs::File::create_new(path) {
        Ok(mut file) => file.write_all(TEMPLATE.as_bytes()),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(error),
    }
}

/// What tells one saved state of a file from another.
type Stamp = Option<(SystemTime, u64)>;

fn stamp(path: &Path) -> Stamp {
    let data = fs::metadata(path).ok()?;
    Some((data.modified().ok()?, data.len()))
}

/// The file the running application takes the values from.
struct InterfaceFile {
    path: PathBuf,
    values: Interface,
    /// What is wrong with the file as it was last read.
    problems: Vec<String>,
    /// The state that was last read; nothing before the first reading.
    seen: Option<Stamp>,
}

impl Global for InterfaceFile {}

static DEFAULT: Interface = Interface::DEFAULT;

/// The values in force.
pub(crate) fn current(cx: &App) -> &Interface {
    cx.try_global::<InterfaceFile>()
        .map_or(&DEFAULT, |file| &file.values)
}

/// Calls `changed` whenever the values of the file are read again.
pub(crate) fn observe(cx: &mut App, changed: fn(&mut App)) {
    cx.observe_global::<InterfaceFile>(changed).detach();
}

/// The family the interface is written in.
pub(crate) fn text_font(cx: &App) -> SharedString {
    family(&current(cx).text.font, fonts::FAMILY)
}

/// The family code and paths are written in.
pub(crate) fn code_font(cx: &App) -> SharedString {
    family(&current(cx).code.font, fonts::MONO_FAMILY)
}

/// The family the file names, or the one the application carries.
fn family(named: &str, carried: &'static str) -> SharedString {
    if named.is_empty() {
        carried.into()
    } else {
        named.to_owned().into()
    }
}

/// What is wrong with the file; empty when nothing is. The page no longer shows it, the log does.
#[cfg(test)]
pub(crate) fn problems(cx: &App) -> &[String] {
    cx.try_global::<InterfaceFile>()
        .map_or(&[], |file| file.problems.as_slice())
}

/// Takes the values from the file, writing it first when there is none, and goes on looking for
/// changes of it.
pub(crate) fn start(cx: &mut App, path: Option<PathBuf>) {
    let Some(path) = path else {
        tracing::warn!("no place for application data; the interface keeps its default shape");
        return;
    };
    if let Err(error) = create(&path) {
        tracing::warn!(%error, "the interface file could not be written");
    }
    cx.set_global(InterfaceFile {
        path,
        values: Interface::DEFAULT,
        problems: Vec::new(),
        seen: None,
    });
    look(cx);
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(CHECK_EVERY).await;
            cx.update(look);
        }
    })
    .detach();
}

/// Reads the file again when it has changed. A file that cannot be read keeps the values in force.
fn look(cx: &mut App) {
    let Some(file) = cx.try_global::<InterfaceFile>() else {
        return;
    };
    let seen = stamp(&file.path);
    if file.seen == Some(seen) {
        return;
    }
    let read = match fs::read_to_string(&file.path) {
        Ok(text) => parse(&text),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            Ok((Interface::DEFAULT, Vec::new()))
        }
        Err(error) => Err(error.to_string()),
    };
    let read = read.map(|(mut values, mut notes)| {
        let installed = cx.text_system().all_font_names();
        for (key, font, carried) in [
            ("text.font", &mut values.text.font, fonts::FAMILY),
            ("code.font", &mut values.code.font, fonts::MONO_FAMILY),
        ] {
            if !font.is_empty() && font != carried && !installed.contains(font) {
                notes.push(format!(
                    "{key}: no font named \"{font}\" is installed, {carried} is used"
                ));
                font.clear();
            }
        }
        (values, notes)
    });

    let file = cx.global_mut::<InterfaceFile>();
    file.seen = Some(seen);
    match read {
        Ok((values, notes)) => {
            file.values = values;
            file.problems = notes;
        }
        Err(error) => file.problems = vec![error],
    }
    for problem in &file.problems {
        tracing::warn!(%problem, "the interface file needs a look");
    }
    cx.refresh_windows();
}

/// A width a side panel was dragged to, and the width the file started it from then.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DraggedWidth {
    pub(crate) width: u16,
    pub(crate) from: u16,
}

#[derive(Default)]
struct Dragged(Option<DraggedWidth>);

impl Global for Dragged {}

/// The width the side panel was last dragged to.
pub(crate) fn dragged(cx: &App) -> Option<DraggedWidth> {
    cx.try_global::<Dragged>().and_then(|dragged| dragged.0)
}

/// Puts a dragged width in force, or forgets it.
pub(crate) fn set_dragged(cx: &mut App, width: Option<DraggedWidth>) {
    cx.set_global(Dragged(width));
    cx.refresh_windows();
}

/// Takes the side panel to the width its edge was dragged to, inside its limits.
pub(crate) fn drag_panel(cx: &mut App, width: f32) {
    let panel = &current(cx).side_panel;
    let dragged = DraggedWidth {
        width: width.clamp(panel.min_width, panel.max_width).round() as u16,
        from: panel.width.round() as u16,
    };
    set_dragged(cx, Some(dragged));
}

/// The place of the tabs that was chosen in the settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ChosenPlace {
    pub(crate) place: TabsPlace,
    /// What the interface file named when the choice was made.
    pub(crate) from: TabsPlace,
}

#[derive(Default)]
struct Chosen(Option<ChosenPlace>);

impl Global for Chosen {}

/// The place last chosen in the settings.
pub(crate) fn chosen_place(cx: &App) -> Option<ChosenPlace> {
    cx.try_global::<Chosen>().and_then(|chosen| chosen.0)
}

/// Puts a chosen place in force, or forgets it.
pub(crate) fn set_chosen_place(cx: &mut App, chosen: Option<ChosenPlace>) {
    cx.set_global(Chosen(chosen));
    cx.refresh_windows();
}

/// The side of the side panels that was chosen in the settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ChosenSide {
    pub(crate) side: Side,
    /// What the interface file named when the choice was made.
    pub(crate) from: Side,
}

#[derive(Default)]
struct ChosenPanel(Option<ChosenSide>);

impl Global for ChosenPanel {}

/// The side last chosen in the settings.
pub(crate) fn chosen_side(cx: &App) -> Option<ChosenSide> {
    cx.try_global::<ChosenPanel>().and_then(|chosen| chosen.0)
}

/// Puts a chosen side in force, or forgets it.
pub(crate) fn set_chosen_side(cx: &mut App, chosen: Option<ChosenSide>) {
    cx.set_global(ChosenPanel(chosen));
    cx.refresh_windows();
}

/// Takes the side panels to a side of their place.
pub(crate) fn place_panel(cx: &mut App, side: Side) {
    let from = current(cx).side_panel.position;
    set_chosen_side(cx, Some(ChosenSide { side, from }));
}

/// Where the side panels stand: what was chosen in the settings, while the file still names what
/// it named then, else what the file names.
pub(crate) fn panel_side(cx: &App) -> Side {
    let file = current(cx).side_panel.position;
    match chosen_side(cx) {
        Some(chosen) if chosen.from == file => chosen.side,
        _ => file,
    }
}

/// Takes the tabs to a side of the content area.
pub(crate) fn place_tabs(cx: &mut App, place: TabsPlace) {
    let from = current(cx).tabs;
    set_chosen_place(cx, Some(ChosenPlace { place, from }));
}

/// Where the tabs stand: what was chosen in the settings, while the file still names what it named
/// then, else what the file names.
pub(crate) fn tabs_place(cx: &App) -> TabsPlace {
    let file = current(cx).tabs;
    match chosen_place(cx) {
        Some(chosen) if chosen.from == file => chosen.place,
        _ => file,
    }
}

/// The width the side panel takes in a window: what it was dragged to, while the file still starts
/// it from the same width, else the width of the file; inside the limits and leaving room for the
/// page.
pub(crate) fn panel_width(panel: &SidePanel, dragged: Option<DraggedWidth>, window: f32) -> f32 {
    let chosen = match dragged {
        Some(dragged) if f32::from(dragged.from) == panel.width.round() => f32::from(dragged.width),
        _ => panel.width,
    };
    keep_in_room(panel, chosen, window)
}

/// `width` inside the limits of the side panel and leaving room for the page in a place `window`
/// wide.
pub(crate) fn keep_in_room(panel: &SidePanel, width: f32, window: f32) -> f32 {
    width
        .clamp(panel.min_width, panel.max_width)
        .min((window - PAGE_ROOM).max(PANEL_LIMITS.0))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::time::Duration;

    use gpui::TestAppContext;

    use super::{
        ChosenSide, DraggedWidth, Interface, Side, TEMPLATE, TabsPlace, create, current,
        panel_side, panel_width, parse, place_panel, place_tabs, problems, set_chosen_place,
        set_chosen_side, start, tabs_place,
    };

    /// A folder of one test, removed when the test ends.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir()
                .join(format!("cronus-interface-{}-{name}", std::process::id()));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        /// The file, in a folder that does not exist yet.
        fn file(&self) -> PathBuf {
            self.0.join("Cronus").join("interface.ron")
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn the_written_file_says_the_defaults() {
        assert_eq!(parse(TEMPLATE), Ok((Interface::DEFAULT, Vec::new())));
    }

    #[test]
    fn the_file_names_the_place_of_the_tabs() {
        for (text, place) in [
            ("(tabs: Bottom)", TabsPlace::Bottom),
            ("(tabs: left)", TabsPlace::Left),
            ("(tabs: Right)", TabsPlace::Right),
        ] {
            assert_eq!(parse(text).unwrap().0.tabs, place, "{text}");
        }
        assert!(parse("(tabs: Middle)").is_err());
    }

    #[gpui::test]
    fn the_place_chosen_last_holds(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            assert_eq!(tabs_place(cx), TabsPlace::Top);
            place_tabs(cx, TabsPlace::Left);
            assert_eq!(tabs_place(cx), TabsPlace::Left);

            // A choice made while the file named another place gives way to the file.
            set_chosen_place(
                cx,
                Some(super::ChosenPlace {
                    place: TabsPlace::Left,
                    from: TabsPlace::Bottom,
                }),
            );
            assert_eq!(tabs_place(cx), TabsPlace::Top);
        });
    }

    #[gpui::test]
    fn the_side_chosen_last_holds_for_the_panels(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            assert_eq!(panel_side(cx), Side::Left);
            place_panel(cx, Side::Right);
            assert_eq!(panel_side(cx), Side::Right);

            // A choice made while the file named another side gives way to the file.
            set_chosen_side(
                cx,
                Some(ChosenSide {
                    side: Side::Right,
                    from: Side::Right,
                }),
            );
            assert_eq!(panel_side(cx), Side::Left);
            set_chosen_side(cx, None);
            assert_eq!(panel_side(cx), Side::Left);
        });
    }

    #[test]
    fn the_values_of_the_style_table_stand_inside_their_ranges() {
        // A value in the table that the interface file would be pulled back from is a typo.
        let mut values = Interface::DEFAULT;
        assert!(values.bring_into_range().is_empty());
        assert_eq!(values, Interface::DEFAULT);
    }

    #[test]
    fn a_key_left_out_keeps_its_default() {
        let (values, notes) =
            parse("\u{feff}(corner_radius: 0, side_panel: (position: right))").unwrap();

        let mut expected = Interface::DEFAULT;
        expected.corner_radius = 0.0;
        expected.side_panel.position = Side::Right;
        assert_eq!(values, expected);
        assert!(notes.is_empty());
    }

    #[test]
    fn a_value_outside_its_range_is_brought_inside_and_reported() {
        let (values, notes) = parse(
            "(corner_radius: 25, text: (size: 3), code: (size: 40), side_panel: (width: 900, \
             min_width: 300, max_width: 200), bars: (title_height: NaN))",
        )
        .unwrap();

        assert_eq!(values.corner_radius, 10.0);
        assert_eq!(values.text.size, 11.0);
        assert_eq!(values.code.size, 20.0);
        assert_eq!(values.side_panel.min_width, 300.0);
        assert_eq!(values.side_panel.max_width, 300.0);
        assert_eq!(values.side_panel.width, 300.0);
        assert_eq!(values.bars.title_height, 32.0);
        assert_eq!(notes.len(), 6, "{notes:?}");
    }

    #[test]
    fn a_mistake_is_told_with_its_place() {
        for text in ["(corner_radus: 4)", "(corner_radius: )", "(", "nonsense"] {
            let error = parse(text).unwrap_err();
            assert!(error.contains("1:"), "{text}: {error}");
        }
    }

    #[test]
    fn the_file_is_written_once_and_never_over() {
        let folder = Folder::new("once");
        let file = folder.file();

        create(&file).unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), TEMPLATE);

        fs::write(&file, "// mine\n()").unwrap();
        create(&file).unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "// mine\n()");
    }

    #[test]
    fn a_dragged_width_holds_until_the_file_starts_from_another() {
        let mut panel = Interface::DEFAULT.side_panel;
        let start = panel.width;
        let dragged = Some(DraggedWidth {
            width: 340,
            from: start as u16,
        });

        assert_eq!(panel_width(&panel, None, 1280.0), start);
        assert_eq!(panel_width(&panel, dragged, 1280.0), 340.0);
        // A narrow window keeps room for the page.
        assert_eq!(panel_width(&panel, dragged, 640.0), 320.0);
        panel.width = 300.0;
        assert_eq!(panel_width(&panel, dragged, 1280.0), 300.0);
    }

    #[gpui::test]
    fn a_saved_change_is_taken_up_and_a_broken_one_is_not(cx: &mut TestAppContext) {
        let folder = Folder::new("watched");
        let file = folder.file();
        cx.update(|cx| start(cx, Some(file.clone())));
        cx.update(|cx| assert_eq!(current(cx), &Interface::DEFAULT));

        let save = |text: &str, cx: &mut TestAppContext| {
            fs::write(&file, text).unwrap();
            cx.executor().advance_clock(Duration::from_secs(1));
            cx.run_until_parked();
            cx.update(|cx| (current(cx).corner_radius, problems(cx).len()))
        };

        // No two texts in a row have one length: two saves in one tick of the clock of the file
        // system are told apart by it alone.
        assert_eq!(save("(corner_radius: 2)", cx), (2.0, 0));
        assert_eq!(save("(corner_radius: 2, text", cx), (2.0, 1));
        assert_eq!(save("(corner_radius: 5) // fixed", cx), (5.0, 0));
    }
}
