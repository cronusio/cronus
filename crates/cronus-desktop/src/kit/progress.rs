//! A bar that fills as something goes on, and a dot that points something out.

use cronus_style::PartStyle;
use gpui::{App, IntoElement, ParentElement as _, div};
use gpui_kit::component::badge::Badge;
use gpui_kit::component::progress::Progress;

use crate::sheet::StyledBy as _;
use crate::theme;

/// The bar of the library in the colour of ours, filled to `part` of 1. `name` is what a screen
/// reader calls it.
pub(crate) fn progress(
    id: &'static str,
    name: &'static str,
    part: f32,
    shape: &PartStyle,
    cx: &App,
) -> impl IntoElement + use<> {
    Progress::new(id)
        .accessibility_label(name)
        .value(part * 100.0)
        .color(theme::palette(cx).accent)
        .styled_by(shape)
}

/// The dot of the library in the same colour, on a place of its own.
pub(crate) fn dot(shape: &PartStyle, cx: &App) -> impl IntoElement + use<> {
    Badge::new()
        .dot()
        .color(theme::palette(cx).accent)
        .child(div().styled_by(shape))
}
