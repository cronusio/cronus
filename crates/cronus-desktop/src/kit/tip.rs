//! The tip that stands by a button with no words on it: what it does and, when a command asks for
//! it by keys, the keys.

use std::panic::Location;
use std::rc::Rc;

use gpui::{
    Action, AnyView, App, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window,
    prelude::FluentBuilder as _, px,
};
use gpui_kit::component::Selectable;
use gpui_kit::component::tooltip::Tooltip;

use crate::part::named;
use crate::theme;

/// What builds a tip.
type Build = Rc<dyn Fn(&mut Window, &mut App) -> AnyView>;

/// The tip with `name`. `keys_of` is what the keys that the tip shows ask for.
///
/// The library's own tips of a button need a root that the window does not have, so the tip is the
/// one GPUI shows after the pointer rests, in the library's look.
pub(crate) fn tip(
    name: impl Into<SharedString>,
    keys_of: Option<&dyn Action>,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let name = name.into();
    let action = keys_of.map(Action::boxed_clone);
    move |window, cx| {
        Tooltip::new(name.clone())
            .when_some(action.as_ref(), |tip, action| {
                tip.action(action.as_ref(), None)
            })
            .text_size(px(theme::text_small(cx)))
            .build(window, cx)
    }
}

/// A button of the library with a tip over it. The tip is not shown while the menu of the button is
/// open.
#[derive(IntoElement)]
pub(crate) struct Tipped<T: Selectable + IntoElement + 'static> {
    name: SharedString,
    source: &'static Location<'static>,
    button: T,
    build: Build,
}

impl<T: Selectable + IntoElement + 'static> Tipped<T> {
    /// The button as the part `name` of the interface.
    #[track_caller]
    pub(crate) fn new(
        name: impl Into<SharedString>,
        button: T,
        tip: impl Fn(&mut Window, &mut App) -> AnyView + 'static,
    ) -> Self {
        Self {
            name: name.into(),
            source: Location::caller(),
            button,
            build: Rc::new(tip),
        }
    }
}

impl<T: Selectable + IntoElement + 'static> RenderOnce for Tipped<T> {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let open = self.button.is_open();
        let build = self.build;
        let wrapper = gpui::div().id(self.name.clone());
        named(wrapper, || self.name.into(), self.source)
            .flex_none()
            .child(self.button)
            .when(!open, |wrapper| {
                wrapper.tooltip(move |window, cx| build(window, cx))
            })
    }
}

// What the popover of a menu needs of its button; all of it goes to the button inside.
impl<T: Selectable + IntoElement + 'static> Selectable for Tipped<T> {
    fn selected(mut self, selected: bool) -> Self {
        self.button = self.button.selected(selected);
        self
    }

    fn is_selected(&self) -> bool {
        self.button.is_selected()
    }

    fn open(mut self, open: bool) -> Self {
        self.button = self.button.open(open);
        self
    }

    fn is_open(&self) -> bool {
        self.button.is_open()
    }
}
