//! The sign beside the name of a setting that was changed: pressing it gives the setting back the
//! value it had at first.

use gpui::{
    App, ElementId, FocusHandle, InteractiveElement as _, ParentElement as _, Role, SharedString,
    Stateful, StatefulInteractiveElement as _, Styled as _, div, px,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;

use super::tip;
use crate::part::Part as _;
use crate::sheet::{self, StyledBy as _};
use crate::theme;

/// The sign, an open circle with an arrow against the clock. Its tip, and what assistive technology
/// reads, is `name`. The style table gives its size: no higher than a line of text, so that a card
/// keeps its height when the sign comes and goes.
#[track_caller]
pub(crate) fn reset_sign(
    id: &'static str,
    name: SharedString,
    focus: &FocusHandle,
    cx: &App,
) -> Stateful<gpui::Div> {
    let palette = theme::palette(cx);
    let hover = palette.hover;

    div()
        .id(ElementId::from(id))
        .part(move || id.into())
        .track_focus(focus)
        .role(Role::Button)
        .aria_label(name.clone())
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .styled_by(&sheet::card(cx).reset)
        .rounded(px(theme::control_radius(cx)))
        .text_color(palette.text_secondary)
        .hover(move |style| style.bg(hover).text_color(palette.text_primary))
        .focus_visible(move |style| style.bg(hover).text_color(palette.text_primary))
        .tooltip(tip(name, None))
        .child(Icon::new(IconName::RotateCcw).size(px(theme::STRIP_GLYPH)))
}
