//! A field that shows one choice out of a list and opens the list under itself: the drop-down of
//! the library, filled from a [`Choice`].

use std::fmt::Debug;

use gpui::{
    AnyElement, App, AppContext as _, Context, Entity, Focusable as _, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, SharedString, Styled as _, Window, div, px,
};
use gpui_kit::component::select::{Select as KitSelect, SelectEvent, SelectItem, SelectState};
use gpui_kit::component::{IndexPath, Sizable as _};

use crate::language::shown;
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

/// One row of the list.
#[derive(Clone)]
struct Entry<T: Choice> {
    choice: T,
    caption: &'static str,
}

impl<T: Choice> SelectItem for Entry<T> {
    type Value = T;

    fn title(&self) -> SharedString {
        self.caption.into()
    }

    fn display_title(&self) -> Option<AnyElement> {
        Some(shown(self.caption).into_any_element())
    }

    fn render(&self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let choice = self.choice;
        div()
            .debug_selector(move || format!("{}-{choice:?}", T::NAME))
            .text_size(px(theme::text_small(cx)))
            .child(shown(self.caption))
    }

    fn value(&self) -> &T {
        &self.choice
    }
}

/// What the list was last filled with: the captions change with the language.
#[derive(PartialEq)]
struct Filled<T> {
    captions: Vec<&'static str>,
    current: T,
}

pub(crate) struct Select<T: Choice> {
    state: Entity<SelectState<Vec<Entry<T>>>>,
    filled: Filled<T>,
}

impl<T: Choice> Select<T> {
    pub(crate) fn new(tab_index: isize, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let filled = Self::wanted(cx);
        let entries = Self::entries(&filled);
        let selected = Self::row_of(filled.current);
        let state = cx.new(|cx| SelectState::new(entries, selected, window, cx));
        // The library puts the field in the tab order; this is its place there.
        let _ = state.focus_handle(cx).tab_index(tab_index).tab_stop(true);

        cx.subscribe(&state, |_, _, event: &SelectEvent<Vec<Entry<T>>>, cx| {
            let SelectEvent::Confirm(chosen) = event;
            if let Some(choice) = chosen {
                choice.choose(cx);
                cx.notify();
            }
        })
        .detach();

        Self { state, filled }
    }

    fn wanted(cx: &App) -> Filled<T> {
        Filled {
            captions: T::ALL.iter().map(|choice| choice.caption(cx)).collect(),
            current: T::current(cx),
        }
    }

    fn entries(filled: &Filled<T>) -> Vec<Entry<T>> {
        T::ALL
            .iter()
            .zip(&filled.captions)
            .map(|(&choice, &caption)| Entry { choice, caption })
            .collect()
    }

    fn row_of(choice: T) -> Option<IndexPath> {
        T::ALL
            .iter()
            .position(|&one| one == choice)
            .map(|row| IndexPath::default().row(row))
    }
}

impl<T: Choice> Render for Select<T> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let wanted = Self::wanted(cx);
        if wanted != self.filled {
            let entries = Self::entries(&wanted);
            let selected = Self::row_of(wanted.current);
            self.state.update(cx, |state, cx| {
                state.set_items(entries, window, cx);
                state.set_selected_index(selected, window, cx);
            });
            self.filled = wanted;
        }

        div()
            .debug_selector(|| format!("{}-field", T::NAME))
            .flex_none()
            .w(px(theme::SELECT_WIDTH))
            .h(px(theme::MENU_ENTRY_HEIGHT))
            .child(
                KitSelect::new(&self.state)
                    .xsmall()
                    .accessibility_label(T::label(cx))
                    .w(px(theme::SELECT_WIDTH))
                    .h(px(theme::MENU_ENTRY_HEIGHT))
                    .px(px(theme::even_padding(
                        theme::MENU_ENTRY_HEIGHT,
                        theme::text_small(cx),
                    )))
                    .bg(theme::palette(cx).ground)
                    .text_size(px(theme::text_small(cx))),
            )
    }
}
