//! A field of one line for words of the person's own: the input of the library in the shade and the
//! size of the other controls of a page. The words are the owner's only when the person is done with
//! them, by Enter or by leaving the field.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    App, AppContext as _, Context, Entity, FocusHandle, Focusable as _, InteractiveElement as _,
    IntoElement, ParentElement as _, SharedString, Styled, Subscription, Window, div, px,
};
use gpui_kit::component::input::{Escape, Input, InputEvent, InputState};

use crate::part::Part as _;
use crate::theme;

pub(crate) struct Field {
    state: Entity<InputState>,
    /// The words the owner last put in, which Escape brings back.
    given: Rc<RefCell<SharedString>>,
    _heard: Subscription,
}

impl Field {
    /// An empty field. `done` is called when the person is done with it, whether they changed the
    /// words or not. Going to another window is not the end of it: they may come back to a word
    /// they left half written.
    pub(crate) fn new<V: 'static>(
        window: &mut Window,
        cx: &mut Context<V>,
        done: impl Fn(&mut V, &mut Context<V>) + 'static,
    ) -> Self {
        let ends = |event: &InputEvent, window: &Window| match event {
            InputEvent::PressEnter { .. } => true,
            InputEvent::Blur => window.is_window_active(),
            InputEvent::Change | InputEvent::Focus => false,
        };
        Self::with(window, cx, ends, done)
    }

    /// An empty field whose words are the owner's as they are typed. `changed` is called at every
    /// change of them.
    pub(crate) fn heard<V: 'static>(
        window: &mut Window,
        cx: &mut Context<V>,
        changed: impl Fn(&mut V, &mut Context<V>) + 'static,
    ) -> Self {
        let changes = |event: &InputEvent, _: &Window| matches!(event, InputEvent::Change);
        Self::with(window, cx, changes, changed)
    }

    /// A field that calls `then` at the events that `counts`.
    fn with<V: 'static>(
        window: &mut Window,
        cx: &mut Context<V>,
        counts: impl Fn(&InputEvent, &Window) -> bool + 'static,
        then: impl Fn(&mut V, &mut Context<V>) + 'static,
    ) -> Self {
        let state = cx.new(|cx| InputState::new(window, cx));
        let _heard = cx.subscribe_in(&state, window, move |view, _, event, window, cx| {
            if counts(event, window) {
                then(view, cx);
            }
        });
        Self {
            state,
            given: Rc::default(),
            _heard,
        }
    }

    /// What has the focus while the person types.
    pub(crate) fn focus(&self, cx: &App) -> FocusHandle {
        self.state.focus_handle(cx)
    }

    /// The words as they stand, taken or not.
    pub(crate) fn text(&self, cx: &App) -> SharedString {
        self.state.read(cx).value()
    }

    /// Puts words into the field in place of what stands there.
    pub(crate) fn set_text(&self, words: SharedString, window: &mut Window, cx: &mut App) {
        self.given.replace(words.clone());
        self.state
            .update(cx, |state, cx| state.set_value(words, window, cx));
    }

    /// The field, as wide as its place. Tests find it by `id`, assistive technology reads `name`,
    /// and the Tab key comes to it by `stop`.
    #[track_caller]
    pub(crate) fn element(
        &self,
        id: &'static str,
        name: SharedString,
        stop: isize,
        cx: &App,
    ) -> impl IntoElement + use<> {
        let (state, given) = (self.state.clone(), Rc::clone(&self.given));
        let text = theme::text_body(cx);
        let input = Input::new(&self.state)
            .aria_label(name)
            // The library takes the ground for it, which on a card is a step back.
            .bg(theme::palette(cx).control)
            .px(px(theme::even_padding(theme::MENU_ENTRY_HEIGHT, text)))
            .py_0()
            .text_size(px(text));
        // Its own `h` is for fields of several lines.
        let input = Styled::h(input, px(theme::MENU_ENTRY_HEIGHT));
        div()
            .id(id)
            .part(move || id.into())
            // The input has no place of its own in the order of the Tab key, so its box gives it one.
            .tab_group()
            .tab_index(stop)
            .tab_stop(false)
            .w_full()
            .min_w_0()
            // Words that are not taken yet are given up first; only then does Escape leave the page.
            .capture_action(move |_: &Escape, window, cx| {
                let given = given.borrow().clone();
                if state.read(cx).value() != given {
                    cx.stop_propagation();
                    state.update(cx, |state, cx| state.set_value(given, window, cx));
                }
            })
            .child(input)
    }
}
