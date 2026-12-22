//! A field that shows one choice out of a list and opens the list under itself, or over itself
//! where there is no room under it. The surface of the list and the symbols are the library's.

use std::cell::Cell;
use std::fmt::Debug;
use std::marker::PhantomData;
use std::rc::Rc;

use gpui::{
    App, Bounds, Context, FocusHandle, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, Pixels, Render, Role, StatefulInteractiveElement as _, Styled as _, Window,
    anchored, deferred, div, point, prelude::FluentBuilder as _, px,
};
use gpui_kit::component::{Icon, IconName};

use super::popup;
use crate::language::{fitting, shown};
use crate::part::Part as _;
use crate::theme;

/// What a field of this kind chooses among.
pub(crate) trait Choice: Copy + PartialEq + Debug + 'static {
    /// The start of the names tests find the parts by.
    const NAME: &'static str;
    /// Every choice, in the order of the list.
    const ALL: &'static [Self];
    /// What the field is called.
    fn label(cx: &App) -> &'static str;
    /// What one choice is called.
    fn caption(self, cx: &App) -> &'static str;
    /// The choice in force.
    fn current(cx: &App) -> Self;
    /// Puts a choice in force.
    fn choose(self, cx: &mut App);
}

pub(crate) struct Select<T: Choice> {
    field: FocusHandle,
    list: FocusHandle,
    /// Where the field was drawn last; the list is placed by it.
    place: Rc<Cell<Bounds<Pixels>>>,
    /// While the list is open, its highlighted row.
    open: Option<usize>,
    choices: PhantomData<T>,
}

impl<T: Choice> Select<T> {
    pub(crate) fn new(tab_index: isize, cx: &mut Context<Self>) -> Self {
        Self {
            field: cx.focus_handle().tab_index(tab_index).tab_stop(true),
            list: cx.focus_handle(),
            place: Rc::default(),
            open: None,
            choices: PhantomData,
        }
    }

    /// What gives the field the keyboard.
    pub(crate) fn field(&self) -> &FocusHandle {
        &self.field
    }

    fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let current = T::current(cx);
        self.open = Some(
            T::ALL
                .iter()
                .position(|&choice| choice == current)
                .unwrap_or(0),
        );
        window.focus(&self.list, cx);
        cx.notify();
    }

    /// Leaves the list if it is open.
    pub(crate) fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open.take().is_some() {
            window.focus(&self.field, cx);
            cx.notify();
        }
    }

    fn choose(&mut self, row: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.close(window, cx);
        if let Some(choice) = T::ALL.get(row) {
            choice.choose(cx);
        }
    }

    fn highlight(&mut self, row: usize, cx: &mut Context<Self>) {
        if self.open != Some(row) {
            self.open = Some(row);
            cx.notify();
        }
    }

    /// The arrows open the list from the field, as Enter and Space do by pressing it.
    fn field_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(event.keystroke.key.as_str(), "up" | "down") {
            cx.stop_propagation();
            self.open(window, cx);
        }
    }

    fn list_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        // While the list is open the other keys stay in it.
        cx.stop_propagation();
        match (event.keystroke.key.as_str(), self.open) {
            ("escape", _) => self.close(window, cx),
            (key @ ("up" | "down"), at) => {
                self.open = popup::around(at, T::ALL.len(), key == "down");
                cx.notify();
            }
            ("enter", Some(row)) => self.choose(row, window, cx),
            _ => {}
        }
    }

    /// The list and, under it, a layer over the whole window that closes it on a press elsewhere.
    fn layer(
        &self,
        highlighted: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<T> {
        let size = window.viewport_size();
        let field = self.place.get();
        // Under the field, unless the status bar is in the way.
        let height = popup::height(T::ALL.len(), cx);
        let under = f32::from(field.bottom()) + theme::SPACE;
        let floor = f32::from(size.height) - theme::status_bar_height(cx) - theme::SPACE;
        let top = if under + height <= floor {
            under
        } else {
            f32::from(field.top()) - theme::SPACE - height
        };
        // The text of a row stands under the text of the field.
        let inset =
            theme::LINE_THICKNESS + field_padding(cx) - popup::part(cx, popup::LIST_PADDING);
        let current = T::current(cx);

        let list = popup::list(theme::SELECT_WIDTH, cx)
            .id("choices")
            .role(Role::ListBox)
            .aria_label(T::label(cx))
            .absolute()
            .left(field.left())
            .top(px(top))
            .children(T::ALL.iter().enumerate().map(|(row, &choice)| {
                popup::row(row == highlighted, cx)
                    .id(("choice", row))
                    .part(move || format!("{}-{choice:?}", T::NAME))
                    .role(Role::ListBoxOption)
                    .aria_label(choice.caption(cx))
                    .aria_selected(row == highlighted)
                    .aria_position_in_set(row + 1)
                    .aria_size_of_set(T::ALL.len())
                    .px(px(inset))
                    .on_hover(cx.listener(move |select, hovered, _, cx| {
                        if *hovered {
                            select.highlight(row, cx);
                        }
                    }))
                    .on_click(cx.listener(move |select, _, window, cx| {
                        select.choose(row, window, cx);
                    }))
                    .child(shown(choice.caption(cx)))
                    .when(choice == current, |row| {
                        row.child(
                            Icon::new(IconName::Check)
                                .size(px(theme::STRIP_GLYPH))
                                .flex_none(),
                        )
                    })
            }));

        deferred(
            anchored().position(point(px(0.0), px(0.0))).child(
                div()
                    .track_focus(&self.list)
                    .on_key_down(cx.listener(Self::list_key))
                    .occlude()
                    .on_any_mouse_down(cx.listener(|select, _, window, cx| {
                        cx.stop_propagation();
                        select.close(window, cx);
                    }))
                    .w(size.width)
                    .h(size.height)
                    .child(list),
            ),
        )
        .with_priority(1)
    }
}

/// Space between the line of the field and its text.
fn field_padding(cx: &App) -> f32 {
    theme::even_padding(theme::MENU_ENTRY_HEIGHT, theme::text_small(cx))
}

impl<T: Choice> Render for Select<T> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        let caption = T::current(cx).caption(cx);
        let layer = self.open.map(|row| self.layer(row, window, cx));
        let place = Rc::clone(&self.place);
        let open = self.open.is_some();

        div()
            .part(|| format!("{}-field", T::NAME))
            .flex_none()
            .w(px(theme::SELECT_WIDTH))
            .h(px(theme::MENU_ENTRY_HEIGHT))
            .on_children_prepainted(move |parts, _, _| {
                if let Some(&field) = parts.first() {
                    place.set(field);
                }
            })
            .child(
                div()
                    .id("select-field")
                    .track_focus(&self.field)
                    .role(Role::ComboBox)
                    .aria_label(T::label(cx))
                    .aria_value(caption)
                    .aria_expanded(open)
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(theme::SPACE))
                    .size_full()
                    .px(px(field_padding(cx)))
                    .rounded(px(theme::control_radius(cx)))
                    .border(px(theme::LINE_THICKNESS))
                    .border_color(if open {
                        palette.text_secondary
                    } else {
                        palette.line
                    })
                    .focus(move |style| style.border_color(palette.text_secondary))
                    .bg(palette.control)
                    .hover(move |style| style.bg(palette.hover))
                    .text_size(px(theme::text_small(cx)))
                    .text_color(palette.text_primary)
                    .on_key_down(cx.listener(Self::field_key))
                    .on_click(cx.listener(|select, _, window, cx| select.open(window, cx)))
                    .child(fitting(caption))
                    .child(
                        Icon::new(IconName::ChevronDown)
                            .size(px(theme::STRIP_GLYPH))
                            .flex_none()
                            .text_color(palette.text_secondary),
                    ),
            )
            .children(layer)
    }
}
