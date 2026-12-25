//! The head of the view that fills the place for content: its name, what there is to say about it,
//! and a line under them. It stands still over what scrolls, and is as high as the head of the panel
//! of a project, so that the two lines are one beside it.

use cronus_style::PartStyle;
use gpui::{
    App, Div, ElementId, FontWeight, InteractiveElement as _, ParentElement as _, Role, Stateful,
    StatefulInteractiveElement as _, Styled as _, div, px,
};

use crate::language::{Text, fitting, shown, text};
use crate::sheet::StyledBy as _;
use crate::{side_panel, theme};

/// The head of a view named `title`, shaped by `part`, with `about` beside the name where there is
/// something to say.
pub(crate) fn view_header(
    id: impl Into<ElementId>,
    title: Text,
    about: Option<Text>,
    part: &PartStyle,
    cx: &App,
) -> Stateful<Div> {
    let palette = theme::palette(cx);
    let name = text(cx, title);

    div()
        .id(id)
        .role(Role::Heading)
        .aria_label(name)
        .flex()
        .flex_none()
        .items_center()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .h(px(side_panel::head_height(cx)))
        .styled_by(part)
        .border_b(px(theme::LINE_THICKNESS))
        .border_color(palette.line)
        .child(
            shown(name)
                .flex_none()
                .text_size(px(theme::text_large(cx)))
                .font_weight(FontWeight::SEMIBOLD),
        )
        .children(about.map(|about| {
            fitting(text(cx, about))
                .text_size(px(theme::text_small(cx)))
                .text_color(palette.text_faint)
        }))
}
