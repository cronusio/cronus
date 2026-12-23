//! The list a popup holds, shared by the menu and the drop-down. Its surface is the library's; its
//! rows are drawn here, so that the shade of a row is rounded by what is left of the popup's
//! rounding at its distance from the edge. Their sizes are in the style table, the block `menu`.

use gpui::{App, Div, InteractiveElement as _, Styled as _, div, prelude::FluentBuilder as _, px};
use gpui_kit::component::ThemeStyled as _;

use crate::sheet::{self, StyledBy as _};
use crate::theme;

/// Between the edge of a list and its rows.
pub(super) fn padding(cx: &App) -> f32 {
    sheet::menu(cx).frame.padding.left.unwrap_or_default()
}

/// Between two rows.
pub(super) fn gap(cx: &App) -> f32 {
    sheet::menu(cx).frame.gap.unwrap_or_default()
}

/// The height of a row.
pub(super) fn row_height(cx: &App) -> f32 {
    let row = sheet::menu(cx).row;
    row.height.unwrap_or(theme::MENU_ENTRY_HEIGHT)
}

/// The rounding of the shade of a row: that of the popup, less the distance of the row from its
/// edge.
fn row_radius(cx: &App) -> f32 {
    theme::radius_inside(theme::control_radius(cx), padding(cx), cx)
}

/// The popup a list stands in. A press inside it goes no farther.
pub(super) fn list(cx: &App) -> Div {
    div()
        .popover_style(cx)
        .occlude()
        .on_any_mouse_down(|_, _, cx| cx.stop_propagation())
        .flex()
        .flex_col()
        .styled_by(&sheet::menu(cx).frame)
        .text_size(px(theme::text_small(cx)))
        .line_height(px(row_height(cx)))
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
        .styled_by(&sheet::menu(cx).row)
        .rounded(px(row_radius(cx)))
        .when(highlighted, |row| row.bg(hover))
}

/// The height of a list of `rows` rows and nothing else.
pub(super) fn height(rows: usize, cx: &App) -> f32 {
    let gaps = rows.saturating_sub(1);
    let ends = sheet::menu(cx).frame.padding;
    rows as f32 * row_height(cx)
        + gaps as f32 * gap(cx)
        + ends.top.unwrap_or_default()
        + ends.bottom.unwrap_or_default()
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

    use super::{around, height, padding, row_radius};
    use crate::{sheet, theme};

    #[gpui::test]
    fn the_shade_of_a_row_shares_a_centre_with_the_popup(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let (outer, inner) = (theme::control_radius(cx), row_radius(cx));
            assert!(inner < outer);
            // Near the edge the two curves share a centre; farther in it is the next level.
            assert_eq!(inner, (outer - padding(cx)).max(theme::detail_radius(cx)));
        });
    }

    #[gpui::test]
    fn a_list_is_as_high_as_its_rows_gaps_and_padding(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let menu = sheet::menu(cx);
            let (ends, gap) = (menu.frame.padding, menu.frame.gap.unwrap());
            let rows = 3.0 * menu.row.height.unwrap() + 2.0 * gap;
            assert_eq!(
                height(3, cx),
                rows + ends.top.unwrap() + ends.bottom.unwrap()
            );
        });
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
