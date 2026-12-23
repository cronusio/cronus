//! A button with words of a page or a dialog.

use gpui::{
    App, Div, ElementId, FocusHandle, InteractiveElement as _, ParentElement as _, Role, Stateful,
    StatefulInteractiveElement as _, Styled as _, div, px,
};

use crate::language::fitting;
use crate::part::Part as _;
use crate::theme;

/// The button: the shade of a control and a line, a stop of the keyboard.
#[track_caller]
pub(crate) fn button(
    id: &'static str,
    name: &'static str,
    focus: &FocusHandle,
    cx: &App,
) -> Stateful<Div> {
    let palette = theme::palette(cx);
    let hover = palette.hover;

    base(id, name, cx)
        .track_focus(focus)
        .bg(palette.control)
        .hover(move |style| style.bg(hover))
        .focus_visible(move |style| style.border_color(palette.text_secondary))
}

/// The button that does what a dialog is for: a step farther than the others beside it. While it
/// is not `ready` it is faint, and neither the pointer nor the keyboard takes it.
#[track_caller]
pub(crate) fn main_button(
    id: &'static str,
    name: &'static str,
    focus: &FocusHandle,
    ready: bool,
    cx: &App,
) -> Stateful<Div> {
    let palette = theme::palette(cx);
    let button = base(id, name, cx);
    if !ready {
        return button.text_color(palette.text_faint);
    }
    button
        .track_focus(focus)
        .bg(palette.selected)
        .hover(move |style| style.bg(palette.selected_focus))
        .focus_visible(move |style| style.border_color(palette.text_secondary))
}

#[track_caller]
fn base(id: &'static str, name: &'static str, cx: &App) -> Stateful<Div> {
    div()
        .id(ElementId::from(id))
        .part(move || id.into())
        .role(Role::Button)
        .aria_label(name)
        .flex()
        .flex_none()
        // In a place narrower than its words it is cut to it.
        .max_w_full()
        .items_center()
        .justify_center()
        .h(px(theme::MENU_ENTRY_HEIGHT))
        .px(px(theme::SPACE_WIDE))
        .rounded(px(theme::control_radius(cx)))
        .border(px(theme::LINE_THICKNESS))
        .border_color(theme::palette(cx).line)
        .child(fitting(name))
}
