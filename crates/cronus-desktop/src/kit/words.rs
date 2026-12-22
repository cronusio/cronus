//! A field of several lines for words of the person's own: it grows with them to a number of lines
//! and scrolls after that. Enter says that they are done and Shift+Enter begins a new line. It has
//! no shade and no edge, for it stands in a box of its owner together with the buttons.

use gpui::{
    AnyElement, App, AppContext as _, Context, Entity, FocusHandle, Focusable as _,
    InteractiveElement as _, IntoElement as _, ParentElement as _, SharedString, Styled as _,
    Subscription, Window, div, px,
};
use gpui_kit::component::Sizable as _;
use gpui_kit::component::input::{
    IndentInline, InputEvent, OutdentInline, Textarea, TextareaState,
};

use crate::part::Part as _;
use crate::theme;

/// The room the library keeps at the sides of the words even in its smallest size. Over and under
/// them it keeps none there.
const INSET: f32 = 4.0;

pub(crate) struct Words {
    state: Entity<TextareaState>,
    _heard: Subscription,
}

impl Words {
    /// The height of a line of words.
    pub(crate) const LINE: f32 = 20.0;

    /// The space to leave beside the field, so that the words stand as far from the side as the
    /// capitals of a line from the top of a place `height` high, in whose middle the line is.
    pub(crate) fn side(height: f32, cx: &App) -> f32 {
        theme::even_padding(height, theme::text_body(cx)) - INSET
    }

    /// An empty field, from `least` lines high to `most`. The owner is drawn again after every
    /// change of the words, and `done` is called at Enter.
    pub(crate) fn new<V: 'static>(
        (least, most): (usize, usize),
        window: &mut Window,
        cx: &mut Context<V>,
        done: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
    ) -> Self {
        let state = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(least, most)
                .submit_on_enter(true)
        });
        let _heard = cx.subscribe_in(
            &state,
            window,
            move |view, _, event, window, cx| match event {
                InputEvent::PressEnter { shift: false, .. } => done(view, window, cx),
                InputEvent::Change => cx.notify(),
                InputEvent::PressEnter { .. } | InputEvent::Focus | InputEvent::Blur => {}
            },
        );
        Self { state, _heard }
    }

    /// What has the focus while the person types.
    pub(crate) fn focus(&self, cx: &App) -> FocusHandle {
        self.state.focus_handle(cx)
    }

    pub(crate) fn text(&self, cx: &App) -> SharedString {
        self.state.read(cx).value()
    }

    /// Whether there is anything but spaces in the field.
    pub(crate) fn is_empty(&self, cx: &App) -> bool {
        self.text(cx).trim().is_empty()
    }

    /// Puts words into the field in place of what stands there.
    pub(crate) fn set_text(&self, words: SharedString, window: &mut Window, cx: &mut App) {
        self.state
            .update(cx, |state, cx| state.set_value(words, window, cx));
    }

    /// The field, as wide as its place. Tests find it by `id`, assistive technology reads `name`,
    /// `hint` stands in it while it is empty, and the Tab key comes to it by `stop`.
    #[track_caller]
    pub(crate) fn element(
        &self,
        id: &'static str,
        name: SharedString,
        hint: SharedString,
        stop: isize,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        if *self.state.read(cx).presentation().placeholder() != hint {
            self.state
                .update(cx, |state, cx| state.set_placeholder(hint, window, cx));
        }
        let field = Textarea::new(&self.state)
            .aria_label(name)
            .appearance(false)
            .xsmall()
            .text_size(px(theme::text_body(cx)));
        div()
            .id(id)
            .part(move || id.into())
            // The field has no place of its own in the order of the Tab key, so its box gives it
            // one.
            .tab_group()
            .tab_index(stop)
            .tab_stop(false)
            // The Tab key leaves the field, as it leaves every other control; the library would put
            // a tab into the words.
            .capture_action(|_: &IndentInline, window, cx| {
                cx.stop_propagation();
                window.focus_next(cx);
            })
            .capture_action(|_: &OutdentInline, window, cx| {
                cx.stop_propagation();
                window.focus_prev(cx);
            })
            .flex_1()
            .min_w_0()
            .child(field)
            .into_any_element()
    }
}
