//! A switch for something that is on or off.

use gpui::{App, IntoElement, Window};
use gpui_kit::component::switch::Switch;

use crate::theme;

/// The switch of the library in the colour of ours, a stop of the keyboard at `tab_index`. `name` is
/// what a screen reader calls it.
pub(crate) fn switch<Change: Fn(bool, &mut Window, &mut App) + 'static>(
    id: &'static str,
    name: &'static str,
    is_on: bool,
    tab_index: isize,
    cx: &App,
    change: Change,
) -> impl IntoElement + use<Change> {
    Switch::new(id)
        .checked(is_on)
        .accessibility_label(name)
        .tab_index(tab_index)
        .color(theme::palette(cx).accent)
        .on_change(move |is_on, window, cx| change(*is_on, window, cx))
}
