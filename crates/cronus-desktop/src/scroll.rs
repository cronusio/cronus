//! A list that may outgrow its place: it scrolls, and a thin bar at its right says how far.
//!
//! What leads out of such a list or narrows it belongs outside it, so that it stays in sight.

use gpui::{
    App, Div, InteractiveElement as _, ParentElement as _, ScrollHandle, Stateful,
    StatefulInteractiveElement as _, Styled as _, div, point, px,
};

use crate::{kit, theme};

/// The scrolling of one list: how far it is scrolled.
#[derive(Clone, Default)]
pub(crate) struct Scrolling {
    pub(crate) handle: ScrollHandle,
}

impl Scrolling {
    /// Goes back to the beginning of the list.
    pub(crate) fn to_top(&self) {
        self.handle.set_offset(point(px(0.0), px(0.0)));
    }

    /// `list`, scrolling in a box that takes what is left of its place, with the bar `inset` from
    /// the right edge. Tests find the track of the bar by `name`.
    pub(crate) fn area(
        &self,
        name: &'static str,
        list: Stateful<Div>,
        inset: f32,
        cx: &App,
    ) -> Div {
        self.fitted(name, list.flex_1(), inset, cx).flex_1()
    }

    /// As [`Self::area`], but the box is no taller than the list: what follows it stands right
    /// under the list until that no longer fits.
    pub(crate) fn fitted(
        &self,
        name: &'static str,
        list: Stateful<Div>,
        inset: f32,
        cx: &App,
    ) -> Div {
        div()
            .relative()
            .flex()
            .flex_col()
            .min_w_0()
            .min_h_0()
            .child(
                list.min_h_0()
                    .w_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.handle),
            )
            // After the list, so that the bar is drawn with what the list measured this time.
            .child(
                div()
                    .debug_selector(move || name.into())
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .right(px(inset))
                    .w(px(theme::SCROLLBAR_WIDTH))
                    .child(kit::scrollbar(name, &self.handle, cx)),
            )
    }
}
