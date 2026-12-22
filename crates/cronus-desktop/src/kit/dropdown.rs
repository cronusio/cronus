//! A menu of the library that opens from a button or at a point and stays inside an area of the
//! window. The button of the library that opens a menu keeps it inside the whole window only; its popover can
//! be given an area, so the two are put together here.

use gpui::{
    Anchor, App, Bounds, Context, DismissEvent, ElementId, Entity, Focusable as _, IntoElement,
    ParentElement as _, Pixels, Point, RenderOnce, Styled as _, Window, anchored, div, px,
};
use gpui_kit::component::Selectable;
use gpui_kit::component::menu::PopupMenu;
use gpui_kit::component::popover::{Popover, PopoverState};

/// The menu `build` gives, opened by `trigger` from `anchor` and never outside `area`. `id` tells
/// this menu apart from the others around it.
pub(super) fn within(
    id: impl Into<ElementId>,
    trigger: impl Selectable + RenderOnce + IntoElement + 'static,
    anchor: Anchor,
    area: Bounds<Pixels>,
    build: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + Clone + 'static,
) -> impl IntoElement {
    let id = id.into();
    popover(id.clone(), anchor, area)
        .trigger(trigger)
        .content(move |_, window, cx| menu(id.clone(), build.clone(), window, cx))
}

/// The menu `build` gives, open from the first time it is drawn, at the point `at` of the window
/// and never outside `area`. `closed` is told when it was left. Each opening needs an `id` of its
/// own.
pub(super) fn open_at(
    id: impl Into<ElementId>,
    at: Point<Pixels>,
    anchor: Anchor,
    area: Bounds<Pixels>,
    build: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + Clone + 'static,
    closed: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let id = id.into();
    let opened = popover(id.clone(), anchor, area)
        .trigger(Spot)
        .default_open(true)
        .offset(px(0.0))
        .on_open_change(move |open, window, cx| {
            if !open {
                closed(window, cx);
            }
        })
        .content(move |_, window, cx| menu(id.clone(), build.clone(), window, cx));
    anchored().position(at).child(opened)
}

fn popover(id: ElementId, anchor: Anchor, area: Bounds<Pixels>) -> Popover {
    Popover::new(id)
        .appearance(false)
        .overlay_closable(false)
        .anchor(anchor)
        .boundary(area)
}

/// The menu inside a popover: built once each time it opens, and kept while it is open.
fn menu(
    kept: ElementId,
    build: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
    window: &mut Window,
    cx: &mut Context<PopoverState>,
) -> Entity<PopupMenu> {
    let state = window.use_keyed_state(kept, cx, |_, _| None::<Entity<PopupMenu>>);
    if let Some(menu) = state.read(cx).clone() {
        return menu;
    }
    let menu = PopupMenu::build(window, cx, build);
    menu.focus_handle(cx).focus(window, cx);
    let popover = cx.entity().downgrade();
    let left = state.downgrade();
    window
        .subscribe(&menu, cx, move |_, _: &DismissEvent, window, cx| {
            if let Some(popover) = popover.upgrade() {
                popover.update(cx, |popover, cx| popover.dismiss(window, cx));
            }
            _ = left.update(cx, |menu, _| *menu = None);
        })
        .detach();
    state.update(cx, |state, _| *state = Some(menu.clone()));
    menu
}

/// The place without a size that a menu opened at a point hangs on.
#[derive(IntoElement)]
struct Spot;

impl RenderOnce for Spot {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div().size_0()
    }
}

// It looks the same whatever happens to it.
impl Selectable for Spot {
    fn selected(self, _: bool) -> Self {
        self
    }

    fn is_selected(&self) -> bool {
        false
    }
}
