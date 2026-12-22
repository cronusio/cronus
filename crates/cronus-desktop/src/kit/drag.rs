//! What is seen while the pointer carries something: a copy of it, and a line where it will stand.

use gpui::{
    App, Context, Div, IntoElement, ParentElement as _, Pixels, Point, Render, SharedString,
    StyleRefinement, Styled as _, Window, div, px, rems,
};

use crate::interface;
use crate::theme;

/// The copy of a carried tab or entry, with its name.
pub(crate) struct DragGhost {
    name: SharedString,
    /// How far it stands from where the carried thing was, as the pointer has moved it.
    shift: Point<Pixels>,
}

impl DragGhost {
    pub(crate) const WIDTH: f32 = 160.0;

    /// The height in rems, that of a tab and of an entry.
    const HEIGHT: f32 = 2.0;

    pub(crate) fn new(name: SharedString, shift: Point<Pixels>) -> Self {
        Self { name, shift }
    }

    fn dressed(&self, cx: &App) -> Div {
        let palette = theme::palette(cx);
        div()
            .relative()
            .left(self.shift.x)
            .top(self.shift.y)
            .flex()
            .items_center()
            .w(px(Self::WIDTH))
            .h(rems(Self::HEIGHT))
            .px_2()
            .rounded(px(theme::control_radius(cx)))
            .border_1()
            .border_color(palette.line)
            .bg(palette.popup)
            .text_color(palette.text_primary)
            // It is drawn over the window and not inside its view, which sets the font.
            .font_family(interface::text_font(cx))
            .text_size(px(theme::text_body(cx)))
            .whitespace_nowrap()
            .overflow_hidden()
            .text_ellipsis()
            .child(self.name.clone())
    }
}

impl Render for DragGhost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.dressed(cx)
    }
}

/// How thick the line is that `line_along` draws.
pub(crate) const DROP_LINE: f32 = 2.0;

/// A line along the start of a place where something can be let go, or along its end with `after`.
/// In a `column` the start is the top.
pub(crate) fn line_along(line: StyleRefinement, column: bool, after: bool) -> StyleRefinement {
    let thick = px(DROP_LINE);
    match (column, after) {
        (false, false) => line.border_l(thick),
        (false, true) => line.border_r(thick),
        (true, false) => line.border_t(thick),
        (true, true) => line.border_b(thick),
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Styled as _, TestAppContext, point, px};

    use super::DragGhost;

    #[gpui::test]
    fn the_copy_has_the_font_of_the_window(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let ghost = DragGhost::new("tab".into(), point(px(0.0), px(0.0)));
            let family = ghost.dressed(cx).style().text.font_family.clone();
            assert_eq!(family.as_deref(), Some("Geist"));
        });
    }
}
