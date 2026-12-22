//! Where the main window stood when it was left, kept on the device so that it opens there again:
//! its size, its place, its display and whether it filled the display.
//!
//! What is kept of a window that fills the display is the size and the place it goes back to. A
//! window that is minimised or in full screen says nothing about either, so what was known before
//! stays.

use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use cronus_core::kept_file;
use gpui::{
    App, AppContext as _, Bounds, Context, DisplayId, Global, Pixels, PlatformDisplay, Size, Task,
    Window, WindowBounds, point, px, size,
};
use serde_json::{Map, Value, json};

use crate::shell::SMALLEST_SIZE;

/// What the file holds, for the log.
const HOLDS: &str = "the place of the window";

/// How long the window has to stand still before its place is written. While it is dragged it
/// changes with every move of the pointer.
const SETTLED_AFTER: Duration = Duration::from_millis(500);

/// How the window was left.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Place {
    /// The display it was on, when the system names it.
    display: Option<String>,
    /// Its bounds, or those it goes back to when it no longer fills the display.
    bounds: Bounds<Pixels>,
    maximized: bool,
}

/// Where the file lives, or nothing when the system names no place for application data.
pub(crate) fn default_path() -> Option<PathBuf> {
    kept_file::place("window.json")
}

/// Reads the place. What is not whole gives nothing and a line in the log.
fn load(path: &Path) -> Option<Place> {
    let stored = kept_file::read(path, HOLDS);
    if stored.is_empty() {
        return None;
    }
    let place = place(&stored);
    if place.is_none() {
        tracing::warn!("the kept place of the window cannot be read; it opens as at first");
    }
    place
}

fn place(stored: &Map<String, Value>) -> Option<Place> {
    let number = |key| {
        #[expect(clippy::cast_possible_truncation, reason = "a length on a display")]
        let number = stored.get(key)?.as_f64()? as f32;
        number.is_finite().then_some(px(number))
    };
    let extent = size(number("width")?, number("height")?);
    Some(Place {
        display: stored
            .get("display")
            .and_then(Value::as_str)
            .map(str::to_owned),
        bounds: Bounds::new(point(number("x")?, number("y")?), extent),
        maximized: stored.get("maximized")?.as_bool()?,
    })
}

fn save(path: &Path, place: &Place) -> io::Result<()> {
    let mut stored = kept_file::read(path, HOLDS);
    let Bounds { origin, size } = place.bounds;
    for (key, length) in [
        ("x", origin.x),
        ("y", origin.y),
        ("width", size.width),
        ("height", size.height),
    ] {
        stored.insert(key.into(), json!(length.as_f32()));
    }
    stored.insert("maximized".into(), place.maximized.into());
    match &place.display {
        Some(display) => stored.insert("display".into(), display.as_str().into()),
        None => stored.remove("display"),
    };
    kept_file::write(path, stored)
}

/// Whether a window that stood at `bounds` can stand there again on a display that covers
/// `display`: it is no larger, its middle is on the display, and so is its top edge, by which it is
/// moved.
fn fits(bounds: Bounds<Pixels>, display: Bounds<Pixels>) -> bool {
    bounds.size.width <= display.size.width
        && bounds.size.height <= display.size.height
        && display.contains(&bounds.center())
        && bounds.top() >= display.top()
}

fn no_smaller_than_allowed(extent: Size<Pixels>) -> Size<Pixels> {
    let (width, height) = SMALLEST_SIZE;
    extent.max(&size(px(width), px(height)))
}

/// The place that was kept, and where this is written.
struct Store {
    path: PathBuf,
    known: Option<Place>,
}

impl Global for Store {}

/// Reads how the window was left and remembers where to keep how it is left next.
pub(crate) fn start(cx: &mut App, path: Option<PathBuf>) {
    match path {
        Some(path) => {
            let known = load(&path);
            cx.set_global(Store { path, known });
        }
        None => tracing::warn!("no place for application data; the window will not be kept"),
    }
}

/// The display and the bounds to open the window with, when a place was kept. A place that no
/// longer fits its display, or whose display is gone, gives way to the middle of the display there
/// is; the size stays as far as there is room.
pub(crate) fn kept(cx: &App) -> Option<(Option<DisplayId>, WindowBounds)> {
    let place = cx.try_global::<Store>()?.known.as_ref()?;
    let extent = no_smaller_than_allowed(place.bounds.size);
    let bounds = Bounds::new(place.bounds.origin, extent);
    let display = cx
        .displays()
        .into_iter()
        .find(|display| place.display.is_some() && name(display.as_ref()) == place.display);
    let id = display.as_ref().map(|display| display.id());
    let bounds = match display {
        Some(display) if fits(bounds, display.bounds()) => bounds,
        _ => Bounds::centered(id, extent, cx),
    };
    let bounds = if place.maximized {
        WindowBounds::Maximized(bounds)
    } else {
        WindowBounds::Windowed(bounds)
    };
    Some((id, bounds))
}

/// The name of a display that is the same at the next start.
fn name(display: &dyn PlatformDisplay) -> Option<String> {
    display.uuid().ok().map(|name| name.to_string())
}

/// Waits for the window to stand still.
struct Watch(Option<Task<()>>);

/// Keeps the place of the window from now on: a moment after each change, and at the end, whether
/// the window is closed or the program is.
pub(crate) fn watch(window: &mut Window, cx: &mut App) {
    let watch = cx.new(|cx: &mut Context<Watch>| {
        cx.observe_window_bounds(window, |watch: &mut Watch, window, cx| {
            watch.0 = Some(cx.spawn_in(window, async move |_, cx| {
                cx.background_executor().timer(SETTLED_AFTER).await;
                // Fails only when the window is closed, and then it was kept already.
                let _ = cx.update(keep);
            }));
        })
        .detach();
        Watch(None)
    });
    // The window holds this as long as it lives, and with it the watch.
    window.on_window_should_close(cx, move |window, cx| {
        let _ = &watch;
        keep(window, cx);
        true
    });
    let handle = window.window_handle();
    cx.on_app_quit(move |cx| {
        // As above.
        let _ = handle.update(cx, |_, window, cx| keep(window, cx));
        std::future::ready(())
    })
    .detach();
}

/// Writes the place of the window, when it has one and it is not the one that is written.
fn keep(window: &mut Window, cx: &mut App) {
    if !window.is_visible() || window.is_fullscreen() {
        return;
    }
    let (bounds, maximized) = match window.window_bounds() {
        WindowBounds::Windowed(bounds) => (bounds, false),
        WindowBounds::Maximized(bounds) => (bounds, true),
        WindowBounds::Fullscreen(_) => return,
    };
    let place = Place {
        display: window.display(cx).and_then(|on| name(on.as_ref())),
        bounds,
        maximized,
    };
    if !cx.has_global::<Store>() {
        return;
    }
    let store = cx.global_mut::<Store>();
    if store.known.as_ref() == Some(&place) {
        return;
    }
    if let Err(error) = save(&store.path, &place) {
        tracing::warn!(%error, "the place of the window could not be kept");
        return;
    }
    store.known = Some(place);
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use gpui::{
        Bounds, Empty, Pixels, TestAppContext, VisualTestContext, WindowBounds, WindowVisibility,
        point, px, size,
    };

    use super::{Place, SETTLED_AFTER, fits, kept, load, name, save, start, watch};

    /// A folder of one test, removed when the test ends.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("cronus-window-{}-{name}", std::process::id()));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        /// The file, in a folder that does not exist yet.
        fn file(&self) -> PathBuf {
            self.0.join("Cronus").join("window.json")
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

    fn bounds(x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(width), px(height)))
    }

    fn placed(bounds: Bounds<Pixels>) -> Place {
        Place {
            display: Some("left".to_owned()),
            bounds,
            maximized: false,
        }
    }

    /// The one display of the tests, 1920 by 1080.
    fn display(cx: &mut TestAppContext) -> Option<String> {
        cx.update(|cx| name(cx.displays()[0].as_ref()))
    }

    #[test]
    fn a_place_is_read_back_as_it_was_and_no_draft_stays() {
        let folder = Folder::new("round-trip");
        let file = folder.file();

        for place in [
            placed(bounds(-1200.8, 33.6, 900.4, 700.0)),
            Place {
                display: None,
                maximized: true,
                ..placed(bounds(0.0, 0.0, 1280.0, 800.0))
            },
        ] {
            save(&file, &place).unwrap();
            assert_eq!(load(&file), Some(place));
        }
        assert_eq!(fs::read_dir(file.parent().unwrap()).unwrap().count(), 1);
    }

    #[test]
    fn a_file_that_is_missing_damaged_or_not_whole_gives_no_place() {
        let folder = Folder::new("damaged");
        assert_eq!(load(&folder.file()), None);

        for text in [
            "",
            "[]",
            "{\"x\": 1, ",
            r#"{"x": 1, "y": 2, "width": 700, "height": 500}"#,
            r#"{"x": 1, "y": 2, "width": 700, "maximized": false}"#,
            r#"{"x": "1", "y": 2, "width": 700, "height": 500, "maximized": false}"#,
            r#"{"x": 1e300, "y": 2, "width": 700, "height": 500, "maximized": false}"#,
        ] {
            assert_eq!(load(&folder.holding(text)), None, "{text}");
        }
    }

    #[test]
    fn what_a_later_form_holds_is_left_alone() {
        let folder = Folder::new("later");
        let file = folder.holding(r#"{"version": 3, "zoom": 2}"#);

        save(&file, &placed(bounds(1.0, 2.0, 700.0, 500.0))).unwrap();

        let stored: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!(stored["version"], 3);
        assert_eq!(stored["zoom"], 2);
        assert_eq!(stored["width"], 700.0);
    }

    #[test]
    fn a_window_fits_where_its_top_and_its_middle_are_on_the_display() {
        // A display to the left of the main one.
        let display = bounds(-1920.0, 0.0, 1920.0, 1080.0);

        for (window, expected) in [
            (bounds(-1500.0, 100.0, 1280.0, 800.0), true),
            (bounds(-1920.0, 0.0, 1920.0, 1080.0), true),
            // Partly outside at the side or below, as a person may leave it.
            (bounds(-2400.0, 100.0, 1280.0, 800.0), true),
            (bounds(-1500.0, 600.0, 1280.0, 800.0), true),
            // Most of it is outside.
            (bounds(-2700.0, 100.0, 1280.0, 800.0), false),
            (bounds(100.0, 100.0, 1280.0, 800.0), false),
            // The strip it is moved by is above the display.
            (bounds(-1500.0, -40.0, 1280.0, 800.0), false),
            (bounds(-1910.0, 10.0, 1921.0, 800.0), false),
            (bounds(-1500.0, 0.0, 1280.0, 1081.0), false),
        ] {
            assert_eq!(fits(window, display), expected, "{window:?}");
        }
    }

    #[gpui::test]
    fn the_window_opens_as_it_was_left(cx: &mut TestAppContext) {
        let folder = Folder::new("opens");
        let file = folder.file();
        let left = bounds(300.0, 40.0, 900.0, 700.0);
        for maximized in [false, true] {
            let place = Place {
                display: display(cx),
                maximized,
                bounds: left,
            };
            save(&file, &place).unwrap();

            let (on, opening) = cx.update(|cx| {
                start(cx, Some(file.clone()));
                kept(cx).unwrap()
            });

            assert_eq!(on, cx.update(|cx| Some(cx.displays()[0].id())));
            let expected = if maximized {
                WindowBounds::Maximized(left)
            } else {
                WindowBounds::Windowed(left)
            };
            assert_eq!(opening, expected);
        }
    }

    #[gpui::test]
    fn a_place_that_no_longer_fits_gives_way_to_the_middle(cx: &mut TestAppContext) {
        let folder = Folder::new("middle");
        let file = folder.file();
        let here = display(cx);
        for (display, left, expected) in [
            // Its display is gone, or was never named.
            (
                Some("gone".to_owned()),
                bounds(300.0, 40.0, 900.0, 700.0),
                bounds(510.0, 190.0, 900.0, 700.0),
            ),
            (
                None,
                bounds(300.0, 40.0, 900.0, 700.0),
                bounds(510.0, 190.0, 900.0, 700.0),
            ),
            // Its display is smaller now.
            (
                here.clone(),
                bounds(300.0, 40.0, 2500.0, 1400.0),
                bounds(0.0, 0.0, 1920.0, 1080.0),
            ),
            // The file asks for less than a window may be.
            (
                here,
                bounds(300.0, 40.0, 10.0, -5.0),
                bounds(300.0, 40.0, 640.0, 400.0),
            ),
        ] {
            let place = Place {
                display,
                maximized: true,
                bounds: left,
            };
            save(&file, &place).unwrap();

            let opening = cx.update(|cx| {
                start(cx, Some(file.clone()));
                kept(cx).unwrap().1
            });

            // Whether it fills the display is kept all the same.
            assert_eq!(opening, WindowBounds::Maximized(expected), "{place:?}");
        }
    }

    #[gpui::test]
    fn with_nothing_kept_there_is_no_place(cx: &mut TestAppContext) {
        assert!(cx.update(|cx| kept(cx)).is_none());
        let folder = Folder::new("nothing");
        cx.update(|cx| start(cx, Some(folder.file())));
        assert!(cx.update(|cx| kept(cx)).is_none());
    }

    /// A window whose place is kept in the file.
    fn watched<'a>(file: &Path, cx: &'a mut TestAppContext) -> &'a mut VisualTestContext {
        cx.update(|cx| start(cx, Some(file.to_path_buf())));
        let (_, window) = cx.add_window_view(|window, cx| {
            watch(window, cx);
            Empty
        });
        window
    }

    fn kept_size(file: &Path) -> Option<(f32, f32)> {
        load(file).map(|place| {
            let size = place.bounds.size;
            (size.width.as_f32(), size.height.as_f32())
        })
    }

    #[gpui::test]
    fn a_change_is_written_once_the_window_stands_still(cx: &mut TestAppContext) {
        let folder = Folder::new("settles");
        let file = folder.file();
        let display = display(cx);
        let window = watched(&file, cx);
        let pass = |window: &mut VisualTestContext, time| {
            window.executor().advance_clock(time);
            window.run_until_parked();
        };

        // Two changes, the second before the first has settled.
        window.simulate_resize(size(px(900.0), px(700.0)));
        pass(window, SETTLED_AFTER * 3 / 4);
        window.simulate_resize(size(px(901.0), px(700.0)));
        pass(window, SETTLED_AFTER * 3 / 4);
        assert_eq!(kept_size(&file), None);

        pass(window, SETTLED_AFTER / 2);
        assert_eq!(kept_size(&file), Some((901.0, 700.0)));
        assert_eq!(load(&file).unwrap().display, display);

        // The same place again is not written again.
        fs::remove_file(&file).unwrap();
        window.simulate_resize(size(px(901.0), px(700.0)));
        pass(window, SETTLED_AFTER * 2);
        assert_eq!(kept_size(&file), None);
    }

    #[gpui::test]
    fn closing_the_window_writes_at_once(cx: &mut TestAppContext) {
        let folder = Folder::new("closing");
        let file = folder.file();
        let window = watched(&file, cx);
        window.simulate_resize(size(px(900.0), px(700.0)));

        assert!(window.simulate_close());

        assert_eq!(kept_size(&file), Some((900.0, 700.0)));
    }

    #[gpui::test]
    fn leaving_the_program_writes_at_once(cx: &mut TestAppContext) {
        let folder = Folder::new("leaving");
        let file = folder.file();
        let window = watched(&file, cx);
        window.simulate_resize(size(px(900.0), px(700.0)));

        window.update(|_, cx| cx.quit());
        window.cx.quit();

        assert_eq!(kept_size(&file), Some((900.0, 700.0)));
    }

    #[gpui::test]
    fn a_window_that_is_minimised_or_in_full_screen_keeps_what_was_known(cx: &mut TestAppContext) {
        let folder = Folder::new("hidden");
        let file = folder.file();
        let window = watched(&file, cx);
        window.simulate_resize(size(px(900.0), px(700.0)));
        window.simulate_close();
        let known = Some((900.0, 700.0));

        window.simulate_visibility_change(WindowVisibility::Hidden);
        window.simulate_resize(size(px(160.0), px(28.0)));
        window.simulate_close();
        assert_eq!(kept_size(&file), known);

        window.simulate_visibility_change(WindowVisibility::Visible);
        window.update(|window, _| window.toggle_fullscreen());
        window.simulate_resize(size(px(1920.0), px(1080.0)));
        window.simulate_close();
        assert_eq!(kept_size(&file), known);

        // Back from full screen it is kept again.
        window.update(|window, _| window.toggle_fullscreen());
        window.simulate_resize(size(px(950.0), px(700.0)));
        window.simulate_close();
        assert_eq!(kept_size(&file), Some((950.0, 700.0)));
    }
}
