//! A dialog of the library over the content area: what lies under it is dimmed, the keyboard stays
//! in it, Enter confirms it, and Escape or a press outside leaves it. The library's dressed one
//! needs a root that the window does not have, so its bare one is dressed here.

use std::rc::Rc;

use gpui::{
    App, Bounds, Div, FocusHandle, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, Pixels, SharedString, Stateful, Styled as _, Window, anchored, deferred,
    div, point, px,
};
use gpui_kit::base::Dialog;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::input::{Escape, IndentInline, OutdentInline};

use crate::part::Part as _;
use crate::theme;

/// What a dialog says of itself and what it does.
pub(crate) struct Asked<C, D> {
    /// What tests find it by.
    pub(crate) id: &'static str,
    /// What assistive technology reads.
    pub(crate) name: SharedString,
    /// The place it stands in; the rest of the window is not dimmed.
    pub(crate) area: Bounds<Pixels>,
    /// What the Tab key goes through, in its order.
    pub(crate) stops: Vec<FocusHandle>,
    pub(crate) confirmed: C,
    pub(crate) left: D,
}

/// The panel with the Tab key kept in it: it goes around `stops`, in their order.
pub(crate) fn keep_keyboard(panel: Stateful<Div>, stops: Vec<FocusHandle>) -> Stateful<Div> {
    let go = Rc::new(move |back: bool, window: &mut Window, cx: &mut App| {
        cx.stop_propagation();
        let step = if back {
            stops.len().saturating_sub(1)
        } else {
            1
        };
        let at = stops.iter().position(|stop| stop.is_focused(window));
        let next = at.map_or(0, |at| (at + step) % stops.len().max(1));
        if let Some(stop) = stops.get(next) {
            window.focus(stop, cx);
        }
    });
    let (forward, back) = (Rc::clone(&go), Rc::clone(&go));
    panel
        // A field of several lines has these for the Tab key, and they come before its press.
        .capture_action(move |_: &IndentInline, window, cx| forward(false, window, cx))
        .capture_action(move |_: &OutdentInline, window, cx| back(true, window, cx))
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            if event.keystroke.key == "tab" {
                go(event.keystroke.modifiers.shift, window, cx);
            }
        })
}

/// The dialog with `content` in its panel. `focus` is that of the dialog itself.
#[track_caller]
pub(crate) fn dialog<C, D, E>(
    asked: Asked<C, D>,
    focus: &FocusHandle,
    content: E,
    window: &Window,
    cx: &mut App,
) -> impl IntoElement + use<C, D, E>
where
    E: IntoElement,
    C: Fn(&mut Window, &mut App) + 'static,
    D: Fn(&mut Window, &mut App) + Clone + 'static,
{
    let Asked {
        id,
        name,
        area,
        stops,
        confirmed,
        left,
    } = asked;
    let palette = theme::palette(cx);
    let whole = window.viewport_size();
    // As far under the title strip as the palette of the commands.
    let drop = (f32::from(area.size.height) * theme::PALETTE_DROP).round();
    let escaped = left.clone();

    let panel = keep_keyboard(div().id(id), stops)
        .part(move || id.into())
        .occlude()
        .on_any_mouse_down(|_, _, cx| cx.stop_propagation())
        // Before a field sees it, which would take its words back first.
        .capture_action(move |_: &Escape, window, cx| {
            cx.stop_propagation();
            escaped(window, cx);
        })
        .flex()
        .flex_col()
        .w(px(theme::DIALOG_WIDTH))
        .p(px(theme::CARD_PADDING))
        .gap(px(theme::SPACE_WIDE))
        .rounded(px(theme::block_radius(cx)))
        .border(px(theme::LINE_THICKNESS))
        .border_color(palette.line)
        .bg(palette.popup)
        .text_color(palette.text_primary)
        .text_size(px(theme::text_body(cx)))
        .child(content);

    let dialog = Dialog::new(cx)
        .focus_handle(focus.clone())
        .accessibility_label(name)
        .on_ok(move |_, window, cx| {
            confirmed(window, cx);
            // Whether it goes is for the owner to say.
            false
        })
        .on_cancel(move |_, window, cx| {
            left(window, cx);
            false
        })
        .backdrop(
            div().size_full().child(
                div()
                    .debug_selector(|| "dialog-shade".into())
                    .absolute()
                    .left(area.left())
                    .top(area.top())
                    .w(area.size.width)
                    .h(area.size.height)
                    .bg(cx.theme().overlay),
            ),
        )
        .popup(panel)
        .w(whole.width)
        .items_start()
        .pt(area.top() + px(drop));

    // Nothing under the dialog feels the pointer. The layer that does it lies under all of the
    // dialog, whose own parts have to feel it.
    div()
        .absolute()
        .child(
            deferred(
                anchored()
                    .position(point(px(0.0), px(0.0)))
                    .child(div().occlude().w(whole.width).h(whole.height)),
            )
            .with_priority(1),
        )
        .child(dialog)
}
