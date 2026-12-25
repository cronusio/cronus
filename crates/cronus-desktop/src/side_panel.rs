//! A panel at the side of a page: the sections of the settings, or what a project offers. It stands
//! where the interface file says, and its edge is dragged to a width that holds for every such
//! panel.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, AppContext as _, Bounds, Div, DragMoveEvent, ElementId, Empty, FocusHandle,
    InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, Pixels, Role, Stateful,
    StatefulInteractiveElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};

use crate::commands::Run;
use crate::icons::icon;
use crate::interface::{self, Side};
use crate::kit::Keycaps;
use crate::language::{Text, shown, text};
use crate::part::Part as _;
use crate::settings::keep_panel_width;
use crate::sheet::{self, StyledBy as _};
use crate::theme;

/// What is dragged while the edge of a side panel is moved: the name of the panel it belongs to,
/// for when one panel stands inside the place of another.
struct PanelEdge(&'static str);

pub(crate) struct SidePanel {
    /// What tests find the panel by; its edge is found by the name with `-edge` after it.
    name: &'static str,
    /// Whether the edge is being dragged.
    resizing: Rc<Cell<bool>>,
    /// The width of a panel that stands inside the place of another, which is not that of the
    /// others: dragging its edge would move the edge of the one it stands beside, and so itself.
    /// It is kept while the window is open and starts as the width of the others.
    own: Option<Rc<Cell<Option<f32>>>>,
    /// Whether the side is the one chosen in the settings for the panels of a project, and not the
    /// one of the interface file.
    of_project: bool,
}

impl SidePanel {
    pub(crate) fn new(name: &'static str) -> Self {
        Self {
            name,
            resizing: Rc::default(),
            own: None,
            of_project: false,
        }
    }

    /// A panel of a project, which stands at the side chosen for those.
    pub(crate) fn project(name: &'static str) -> Self {
        Self {
            of_project: true,
            ..Self::new(name)
        }
    }

    /// A panel inside the place of another side panel, with a width of its own. It stands at the
    /// side of the interface file, as the panels of the settings do, whatever side the panel it
    /// lies beside was put at.
    pub(crate) fn nested(name: &'static str) -> Self {
        Self {
            own: Some(Rc::default()),
            ..Self::new(name)
        }
    }

    /// The width a side panel with the shared width takes in a place `room` wide.
    pub(crate) fn width(room: f32, cx: &App) -> f32 {
        let settings = &interface::current(cx).side_panel;
        interface::panel_width(settings, interface::dragged(cx), room)
    }

    /// The width this panel takes in a place `room` wide.
    fn width_here(&self, room: f32, cx: &App) -> f32 {
        match self.own.as_ref().and_then(|own| own.get()) {
            Some(own) => interface::keep_in_room(&interface::current(cx).side_panel, own, room),
            None => Self::width(room, cx),
        }
    }
    /// `panel`, a column, beside `page`, in a row that fills its place, which is `room` wide.
    pub(crate) fn beside(&self, room: f32, panel: Div, page: impl IntoElement, cx: &App) -> Div {
        let name = self.name;
        let settings = &interface::current(cx).side_panel;
        let side = if self.of_project {
            interface::panel_side(cx)
        } else {
            settings.position
        };
        let width = self.width_here(room, cx);

        let panel = panel
            .flex()
            .flex_col()
            .size_full()
            .border_color(theme::palette(cx).line)
            .text_size(px(theme::text_body(cx)));
        // The line stands on the edge that faces the page.
        let panel = match side {
            Side::Left => panel.border_r(px(theme::LINE_THICKNESS)),
            Side::Right => panel.border_l(px(theme::LINE_THICKNESS)),
        };
        let panel = div()
            .part(move || name.into())
            .relative()
            .flex_none()
            .w(px(width))
            .h_full()
            .child(panel)
            .child(edge(name, side, self.own.clone(), cx));

        let (dragged, released, released_out) = (
            Rc::clone(&self.resizing),
            Rc::clone(&self.resizing),
            Rc::clone(&self.resizing),
        );
        let (own, limits) = (self.own.clone(), (settings.min_width, settings.max_width));
        let row = div()
            .flex()
            .size_full()
            .min_h_0()
            .on_drag_move(move |event: &DragMoveEvent<PanelEdge>, _, cx| {
                // Only the row of the panel whose edge was taken sets the width.
                if event.drag(cx).0 != name {
                    return;
                }
                let width = width_at(side, event.event.position.x, event.bounds);
                match &own {
                    Some(own) => {
                        own.set(Some(width.clamp(limits.0, limits.1)));
                        cx.refresh_windows();
                    }
                    None => {
                        dragged.set(true);
                        interface::drag_panel(cx, width);
                    }
                }
            })
            .on_mouse_up(MouseButton::Left, move |_, _, cx| release(&released, cx))
            .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                release(&released_out, cx);
            });
        match side {
            Side::Left => row.child(panel).child(page),
            Side::Right => row.child(page).child(panel),
        }
    }
}

/// The height of a line of the head of the panel of a project, as a part of the size of its letters.
pub(crate) const HEAD_LINE: f32 = 1.25;

/// How high the head of the panel of a project is, its line included: its picture, or its two lines
/// of words where those are higher, with the room around them. The head of a view takes the same.
pub(crate) fn head_height(cx: &App) -> f32 {
    let parts = sheet::panel(cx);
    let picture = parts.picture.height.unwrap_or(theme::PROJECT_PICTURE);
    let note = parts.note.text_size.unwrap_or(theme::PROJECT_NOTE);
    let words = ((theme::text_body(cx) + note) * HEAD_LINE).ceil();
    let around = parts.identity.padding;
    picture.max(words)
        + around.top.unwrap_or_default()
        + around.bottom.unwrap_or_default()
        + theme::LINE_THICKNESS
}

/// The shape of an entry of a side panel: the way back, a section, a search.
pub(crate) fn entry(id: impl Into<ElementId>, cx: &App) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .styled_by(&sheet::panel(cx).entry)
        .rounded(px(theme::control_radius(cx)))
}

/// A symbol of the Windows icon fonts in front of a name.
pub(crate) fn glyph(symbol: &'static str, cx: &App) -> Div {
    icon(symbol, glyph_size(cx), cx)
}

/// The size of the symbol beside an entry.
pub(crate) fn glyph_size(cx: &App) -> f32 {
    sheet::panel(cx)
        .glyph
        .text_size
        .unwrap_or(theme::SIDE_GLYPH)
}

/// The width of the strip along the edge of a panel, which the scroll bar of its list keeps clear
/// of.
pub(crate) fn grip_width(cx: &App) -> f32 {
    sheet::panel(cx).grip.width.unwrap_or_default()
}

/// The button that opens a search: a field to look at, which the palette of the search stands for.
/// The keys of the command `command` show on caps at its end while the pointer is over it. Tests
/// find it, and the group the caps wait for, by `id`. It says `label`, which is short where the
/// keys leave little room; assistive technology reads `described`.
#[track_caller]
pub(crate) fn search_button(
    id: &'static str,
    label: Text,
    described: Text,
    command: &'static str,
    focus: &FocusHandle,
    window: &Window,
    cx: &App,
) -> Stateful<Div> {
    let palette = theme::palette(cx);
    let (label, described) = (text(cx, label), text(cx, described));
    let (hover, over) = (palette.hover, palette.text_secondary);
    let keys = Keycaps::of(&Run::new(command), window).map(|keys| keys.when_over(id));

    entry(id, cx)
        .part(move || id.into())
        .group(id)
        .track_focus(focus)
        .role(Role::Button)
        .aria_label(described)
        .bg(palette.control)
        .border(px(theme::LINE_THICKNESS))
        .border_color(palette.line)
        .text_color(palette.text_faint)
        .hover(move |style| style.bg(hover).text_color(over))
        .focus_visible(move |style| style.bg(hover).text_color(over))
        .on_click(move |_, window, cx| {
            window.dispatch_action(Box::new(Run::new(command)), cx);
        })
        .child(glyph("\u{e721}", cx))
        .child(
            shown(label)
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis(),
        )
        .when_some(keys, |button, keys| {
            button.child(div().flex().flex_1().justify_end().child(keys))
        })
}

/// How wide a panel at `side` of `row` is with its edge at `pointer`.
fn width_at(side: Side, pointer: Pixels, row: Bounds<Pixels>) -> f32 {
    match side {
        Side::Left => pointer - row.left(),
        Side::Right => row.right() - pointer,
    }
    .into()
}

/// Keeps the dragged width once the button is let go.
fn release(resizing: &Cell<bool>, cx: &mut App) {
    if resizing.take() {
        keep_panel_width(cx);
    }
}

/// The edge of the panel: dragging it sets the width, a double click takes the width back to that
/// of the interface file.
fn edge(
    name: &'static str,
    side: Side,
    own: Option<Rc<Cell<Option<f32>>>>,
    cx: &App,
) -> impl IntoElement + use<> {
    let hover = theme::palette(cx).hover;
    let edge = div()
        .id((name, 0_usize))
        .part(move || format!("{name}-edge"))
        .absolute()
        .top_0()
        .h_full()
        .w(px(grip_width(cx)))
        .occlude()
        .cursor_col_resize()
        .hover(move |style| style.bg(hover))
        .on_drag(PanelEdge(name), |_, _, _, cx| cx.new(|_| Empty))
        .on_click(move |event, _, cx| {
            if event.click_count() == 2 {
                match &own {
                    Some(own) => {
                        own.set(None);
                        cx.refresh_windows();
                    }
                    None => {
                        interface::set_dragged(cx, None);
                        keep_panel_width(cx);
                    }
                }
            }
        });
    match side {
        Side::Left => edge.right_0(),
        Side::Right => edge.left_0(),
    }
}
