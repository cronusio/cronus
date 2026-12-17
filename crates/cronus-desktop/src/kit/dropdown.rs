//! A menu of the library that opens from a button and stays inside an area of the window. The
//! button of the library that opens a menu keeps it inside the whole window only; its popover can
//! be given an area, so the two are put together here.

use gpui::{
    Anchor, Bounds, DismissEvent, ElementId, Entity, Focusable as _, IntoElement, Pixels,
    RenderOnce, Window,
};
use gpui_kit::component::Selectable;
use gpui_kit::component::menu::PopupMenu;
use gpui_kit::component::popover::Popover;

/// The menu `build` gives, opened by `trigger` from `anchor` and never outside `area`. `id` tells
/// this menu apart from the others around it.
pub(super) fn within(
    id: impl Into<ElementId>,
    trigger: impl Selectable + RenderOnce + IntoElement + 'static,
    anchor: Anchor,
    area: Bounds<Pixels>,
    build: impl Fn(PopupMenu, &mut Window, &mut gpui::Context<PopupMenu>) -> PopupMenu + Clone + 'static,
) -> impl IntoElement {
    let id = id.into();
    let kept = id.clone();
    Popover::new(id)
        .appearance(false)
        .overlay_closable(false)
        .trigger(trigger)
        .anchor(anchor)
        .boundary(area)
        .content(move |_, window, cx| {
            // Built once each time the menu opens, and kept while it is open.
            let state = window.use_keyed_state(kept.clone(), cx, |_, _| None::<Entity<PopupMenu>>);
            if let Some(menu) = state.read(cx).clone() {
                return menu;
            }
            let menu = PopupMenu::build(window, cx, build.clone());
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
        })
}
