//! The list a popup holds, shared by the menu and the drop-down. Its surface is the library's; its
//! rows are drawn here, so that the shade of a row is rounded by what is left of the popup's
//! rounding at its distance from the edge.

use gpui::{App, Div, InteractiveElement as _, Styled as _, div, prelude::FluentBuilder as _, px};
use gpui_kit::component::ThemeStyled as _;

use crate::theme;

// The sizes of a list, in parts of a unit that grows with its text. Each is taken to a whole
// number, so that lists that stand side by side have their rows level.

/// Between the edge of a list and its rows.
pub(super) const LIST_PADDING: f32 = 0.25;
/// Between two rows.
pub(super) const ROW_GAP: f32 = 0.125;
/// Between the edge of a row and what it holds.
const ROW_PADDING: f32 = 0.5;
/// The part of the unit the text takes.
const TEXT: f32 = 0.875;

/// A size of a list, given as a part of its unit.
pub(super) fn part(cx: &App, of_unit: f32) -> f32 {
    (theme::text_small(cx) / TEXT * of_unit).round()
}

/// The rounding of the shade of a row: that of the popup, less the distance of the row from its
/// edge.
fn row_radius(cx: &App) -> f32 {
    theme::radius_inside(theme::control_radius(cx), part(cx, LIST_PADDING), cx)
}

/// The popup a list stands in, at least `width` wide. A press inside it goes no farther.
pub(super) fn list(width: f32, cx: &App) -> Div {
    div()
        .popover_style(cx)
        .occlude()
        .on_any_mouse_down(|_, _, cx| cx.stop_propagation())
        .flex()
        .flex_col()
        .p(px(part(cx, LIST_PADDING)))
        .gap(px(part(cx, ROW_GAP)))
        .min_w(px(width))
        .text_size(px(theme::text_small(cx)))
        .line_height(px(theme::MENU_ENTRY_HEIGHT))
}

/// One row of a list, shaded while it is the highlighted one.
pub(super) fn row(highlighted: bool, cx: &App) -> Div {
    let hover = theme::palette(cx).hover;
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .whitespace_nowrap()
        .h(px(theme::MENU_ENTRY_HEIGHT))
        .px(px(part(cx, ROW_PADDING)))
        .rounded(px(row_radius(cx)))
        .when(highlighted, |row| row.bg(hover))
}

/// The height of a list of `rows` rows and nothing else.
pub(super) fn height(rows: usize, cx: &App) -> f32 {
    let gaps = rows.saturating_sub(1);
    rows as f32 * theme::MENU_ENTRY_HEIGHT
        + gaps as f32 * part(cx, ROW_GAP)
        + 2.0 * part(cx, LIST_PADDING)
}

/// The position after or before `at` in a list of `count`, going around the ends.
pub(super) fn around(at: Option<usize>, count: usize, down: bool) -> Option<usize> {
    let last = count.checked_sub(1)?;
    Some(match (at, down) {
        (Some(at), true) if at < last => at + 1,
        (Some(_), true) | (None, true) => 0,
        (Some(at), false) if at > 0 => at - 1,
        (Some(_), false) | (None, false) => last,
    })
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::{LIST_PADDING, around, height, part, row_radius};
    use crate::theme;

    #[gpui::test]
    fn the_shade_of_a_row_shares_a_centre_with_the_popup(cx: &mut TestAppContext) {
        cx.update(|cx| {
            assert_eq!(part(cx, LIST_PADDING), 3.0);
            assert_eq!(theme::control_radius(cx), 6.0);
            assert_eq!(row_radius(cx), 3.0);
        });
    }

    #[gpui::test]
    fn a_list_is_as_high_as_its_rows_gaps_and_padding(cx: &mut TestAppContext) {
        cx.update(|cx| assert_eq!(height(3, cx), 94.0));
    }

    #[test]
    fn a_position_goes_around_the_ends() {
        assert_eq!(around(None, 3, true), Some(0));
        assert_eq!(around(None, 3, false), Some(2));
        assert_eq!(around(Some(2), 3, true), Some(0));
        assert_eq!(around(Some(0), 3, false), Some(2));
        assert_eq!(around(None, 0, true), None);
    }
}
