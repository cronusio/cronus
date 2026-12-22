//! The named parts of the interface. Tests find a part by its name, and in a development build the
//! person points at it to leave a comment, which then says where in the source the part is written.

use std::panic::Location;

use gpui::{Div, InteractiveElement, ParentElement, Stateful};

/// An element that can be given a name.
pub(crate) trait Part: Sized {
    /// Names the part. Called before the element is given what it holds, so that a part inside
    /// another one is told from the one around it. A list whose rows are counted keeps to the name
    /// for tests alone: what marks the part would count among the rows and scroll with them.
    #[track_caller]
    fn part(self, name: impl FnOnce() -> String) -> Self;
}

impl Part for Div {
    #[track_caller]
    fn part(self, name: impl FnOnce() -> String) -> Self {
        named(self, name, Location::caller())
    }
}

impl Part for Stateful<Div> {
    #[track_caller]
    fn part(self, name: impl FnOnce() -> String) -> Self {
        named(self, name, Location::caller())
    }
}

/// The element with its name, written at `source`.
#[cfg(not(feature = "devtools"))]
pub(crate) fn named<E: InteractiveElement + ParentElement>(
    element: E,
    name: impl FnOnce() -> String,
    _source: &'static Location<'static>,
) -> E {
    element.debug_selector(name)
}

/// The element with its name, written at `source`. It tells where it stands each time it is drawn.
#[cfg(feature = "devtools")]
pub(crate) fn named<E: InteractiveElement + ParentElement>(
    element: E,
    name: impl FnOnce() -> String,
    source: &'static Location<'static>,
) -> E {
    use gpui::{Styled as _, canvas};

    let name = gpui::SharedString::from(name());
    let found_by = name.clone();
    element.debug_selector(move || found_by.into()).child(
        canvas(
            move |bounds, window, cx| marks::record(name, source, bounds, window, cx),
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0(),
    )
}

/// Where the parts stood when the window was drawn last.
#[cfg(feature = "devtools")]
pub(crate) mod marks {
    use std::cell::RefCell;
    use std::panic::Location;

    use gpui::{App, Bounds, Global, Pixels, Point, SharedString, Window, px};

    /// A part in sight.
    #[derive(Clone, Debug, PartialEq)]
    pub(crate) struct Mark {
        pub(crate) name: SharedString,
        pub(crate) source: &'static Location<'static>,
        /// What is seen of it.
        pub(crate) bounds: Bounds<Pixels>,
    }

    /// The parts in the order they are drawn, while somebody asks for them.
    #[derive(Default)]
    struct Marks(RefCell<Option<Vec<Mark>>>);

    impl Global for Marks {}

    /// Begins to note where the parts stand, or stops with `false`.
    pub(crate) fn note(cx: &mut App, noted: bool) {
        cx.set_global(Marks(RefCell::new(noted.then(Vec::new))));
        cx.refresh_windows();
    }

    /// Forgets where the parts stood, as they are drawn anew.
    pub(crate) fn forget(cx: &App) {
        if let Some(marks) = cx.try_global::<Marks>()
            && let Some(marks) = marks.0.borrow_mut().as_mut()
        {
            marks.clear();
        }
    }

    pub(super) fn record(
        name: SharedString,
        source: &'static Location<'static>,
        bounds: Bounds<Pixels>,
        window: &Window,
        cx: &App,
    ) {
        let Some(marks) = cx.try_global::<Marks>() else {
            return;
        };
        let bounds = bounds.intersect(&window.content_mask().bounds);
        if bounds.size.width <= px(0.0) || bounds.size.height <= px(0.0) {
            return;
        }
        if let Some(marks) = marks.0.borrow_mut().as_mut() {
            marks.push(Mark {
                name,
                source,
                bounds,
            });
        }
    }

    pub(crate) fn all(cx: &App) -> Vec<Mark> {
        cx.try_global::<Marks>()
            .and_then(|marks| marks.0.borrow().clone())
            .unwrap_or_default()
    }

    /// The part on top at `point`, and after it those it stands in, each inside the next.
    pub(crate) fn at(marks: &[Mark], point: Point<Pixels>) -> Vec<Mark> {
        let mut path: Vec<Mark> = Vec::new();
        // What is drawn later lies above, so it is looked through from the end.
        for mark in marks.iter().rev() {
            let around = path.last().is_none_or(|inner| holds(mark, inner));
            if mark.bounds.contains(&point) && around {
                path.push(mark.clone());
            }
        }
        path
    }

    /// Whether `outer` reaches to every edge of `inner`, but for the width of a line.
    fn holds(outer: &Mark, inner: &Mark) -> bool {
        let line = px(1.0);
        let (outer, inner) = (outer.bounds, inner.bounds);
        outer.left() <= inner.left() + line
            && outer.top() <= inner.top() + line
            && outer.right() + line >= inner.right()
            && outer.bottom() + line >= inner.bottom()
    }

    #[cfg(test)]
    mod tests {
        use std::panic::Location;

        use gpui::{Bounds, point, px, size};

        use super::{Mark, at};

        fn mark(name: &'static str, left: f32, top: f32, width: f32, height: f32) -> Mark {
            Mark {
                name: name.into(),
                source: Location::caller(),
                bounds: Bounds::new(point(px(left), px(top)), size(px(width), px(height))),
            }
        }

        #[test]
        fn the_part_on_top_comes_first_and_then_those_around_it() {
            let marks = [
                mark("content", 0.0, 0.0, 100.0, 100.0),
                mark("page", 20.0, 0.0, 80.0, 100.0),
                mark("row", 25.0, 40.0, 40.0, 20.0),
                // Drawn over the row, and not a part of it.
                mark("list", 30.0, 30.0, 60.0, 60.0),
                mark("entry", 32.0, 45.0, 50.0, 10.0),
            ];
            let names = |left: f32, top: f32| -> Vec<String> {
                let path = at(&marks, point(px(left), px(top)));
                path.iter().map(|mark| mark.name.to_string()).collect()
            };

            assert_eq!(names(40.0, 50.0), ["entry", "list", "page", "content"]);
            assert_eq!(names(26.0, 50.0), ["row", "page", "content"]);
            assert_eq!(names(5.0, 5.0), ["content"]);
            assert!(names(200.0, 5.0).is_empty());
        }
    }
}
