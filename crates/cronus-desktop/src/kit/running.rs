//! A name that may not fit its place. At rest it ends with `…`; while the pointer is on it, it runs
//! along to its end and back, so that all of it can be read. The library has nothing for this.

use std::panic::Location;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, Bounds, ContentMask, DispatchPhase, Element, ElementId, GlobalElementId,
    Hitbox, HitboxBehavior, InspectorElementId, IntoElement, LayoutId, MouseMoveEvent,
    ParentElement as _, Pixels, ShapedLine, SharedString, Styled as _, TextAlign, Window, div,
    point, px,
};

/// How many seconds the name rests at either end of its way.
const REST: f32 = 0.7;

/// How many pixels of the name pass in a second.
const SPEED: f32 = 40.0;

/// The name `text`, in the look of the text around it. It takes the width it is given.
pub(crate) fn running(text: impl Into<SharedString>) -> Running {
    Running { text: text.into() }
}

pub(crate) struct Running {
    text: SharedString,
}

impl Running {
    /// The whole name in one line, as the text around it looks here.
    fn whole(&self, window: &Window) -> ShapedLine {
        let style = window.text_style();
        let size = style.font_size.to_pixels(window.rem_size());
        window.text_system().shape_line(
            self.text.clone(),
            size,
            &[style.to_run(self.text.len())],
            None,
        )
    }
}

/// How far a name that is `way` too long has run after `since`.
fn travelled(since: Duration, way: f32) -> f32 {
    let run = way / SPEED;
    let at = since.as_secs_f32() % (2.0 * (REST + run));
    if at < REST {
        0.0
    } else if at < REST + run {
        (at - REST) * SPEED
    } else if at < 2.0 * REST + run {
        way
    } else {
        way - (at - 2.0 * REST - run) * SPEED
    }
}

impl Element for Running {
    /// The name at rest.
    type RequestLayoutState = AnyElement;
    type PrepaintState = Hitbox;

    fn id(&self) -> Option<ElementId> {
        Some(ElementId::Name(self.text.clone()))
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, AnyElement) {
        let mut still = div()
            .min_w_0()
            .truncate()
            .child(self.text.clone())
            .into_any_element();
        (still.request_layout(window, cx), still)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        still: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) -> Hitbox {
        still.prepaint(window, cx);
        window.insert_hitbox(bounds, HitboxBehavior::Normal)
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        still: &mut AnyElement,
        hitbox: &mut Hitbox,
        window: &mut Window,
        cx: &mut App,
    ) {
        let view = window.current_view();
        let pointed = hitbox.is_hovered(window);
        let watched = hitbox.clone();
        window.on_mouse_event(move |_: &MouseMoveEvent, phase, window, cx| {
            if phase == DispatchPhase::Bubble && watched.is_hovered(window) != pointed {
                cx.notify(view);
            }
        });
        let now = cx.background_executor().now();
        // When the pointer came on the name.
        let since = id.and_then(|id| {
            window.with_element_state(id, |since: Option<Option<Instant>>, _| {
                let since = pointed.then(|| since.flatten().unwrap_or(now));
                (since, since)
            })
        });
        let run = since.and_then(|since| {
            let line = self.whole(window);
            let way = line.width - bounds.size.width;
            // A part of a pixel is no reason to move.
            (way > px(0.5)).then(|| (line, travelled(now - since, f32::from(way))))
        });
        let Some((line, run)) = run else {
            still.paint(window, cx);
            return;
        };
        let height = window.text_style().line_height_in_pixels(window.rem_size());
        // Whole pixels, so that the letters keep their shapes on the way.
        let from = point(bounds.left() - px(run.round()), bounds.top());
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            if let Err(error) = line.paint(from, height, TextAlign::Left, None, window, cx) {
                tracing::warn!("a running name was not drawn: {error}");
            }
        });
        window.request_animation_frame();
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use gpui::{
        Context, IntoElement, Modifiers, ParentElement as _, Pixels, Render, Styled as _,
        TestAppContext, VisualTestContext, Window, div, point, px,
    };

    use super::{REST, SPEED, running, travelled};

    #[test]
    fn a_name_rests_runs_rests_and_runs_back() {
        let way = 2.0 * SPEED;
        let after = |seconds: f32| travelled(Duration::from_secs_f32(seconds), way);

        assert_eq!(after(REST / 2.0), 0.0);
        assert!((after(REST + 1.0) - SPEED).abs() < 0.1);
        assert_eq!(after(REST + 2.0 + REST / 2.0), way);
        assert!((after(2.0 * REST + 3.0) - SPEED).abs() < 0.1);
        // And over again.
        assert_eq!(after(2.0 * (REST + 2.0) + REST / 2.0), 0.0);
    }

    /// A name in a place too narrow for it. It is underlined, so that a test can tell where it is
    /// drawn.
    struct Narrow;

    impl Render for Narrow {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .w(px(60.0))
                .underline()
                .child(running("a name that is far too long for its place"))
        }
    }

    /// Where the underline of the name begins.
    fn begins(window: &mut VisualTestContext) -> f32 {
        window
            .update(|window, _| f32::from(window.painted_underlines()[0].bounds.origin.x.0 as i16))
    }

    #[gpui::test]
    fn a_name_that_does_not_fit_runs_only_under_the_pointer(cx: &mut TestAppContext) {
        let (_, window) = cx.add_window_view(|_, _| Narrow);
        let draw = |window: &mut VisualTestContext, after: Duration| {
            window.executor().advance_clock(after);
            window.update(|window, _| window.refresh());
            window.run_until_parked();
        };
        draw(window, Duration::ZERO);
        assert_eq!(begins(window), 0.0);

        let on: gpui::Point<Pixels> = point(px(30.0), px(8.0));
        window.simulate_mouse_move(on, None, Modifiers::default());
        draw(window, Duration::from_secs_f32(REST + 1.0));
        assert!(begins(window) < 0.0);

        window.simulate_mouse_move(point(px(300.0), px(300.0)), None, Modifiers::default());
        draw(window, Duration::from_secs(1));
        assert_eq!(begins(window), 0.0);
    }
}
