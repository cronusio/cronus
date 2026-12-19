//! What tests need to see of the colours a window paints.

use gpui::{Hsla, VisualTestContext};

/// Whether a quad of exactly the place of `part` is painted solid in `colour`. A part under the
/// pointer is shaded too, so a test that asks about the resting look moves the pointer away first.
pub(crate) fn is_filled(
    window: &mut VisualTestContext,
    part: &'static str,
    colour: impl Into<Hsla>,
) -> bool {
    let colour = colour.into();
    let Some(bounds) = window.debug_bounds(part) else {
        return false;
    };
    window.update(|window, _| {
        let place = bounds.scale(window.scale_factor());
        window
            .painted_quads()
            .iter()
            .any(|quad| quad.bounds == place && quad.background.as_solid() == Some(colour))
    })
}

/// Puts the pointer at `at` and lets the window draw what it shows there: a part is shaded for the
/// pointer only after it is drawn again.
pub(crate) fn point_at(window: &mut VisualTestContext, at: gpui::Point<gpui::Pixels>) {
    window.simulate_mouse_move(at, None, gpui::Modifiers::default());
    window.update(|window, _| window.refresh());
    window.run_until_parked();
}
