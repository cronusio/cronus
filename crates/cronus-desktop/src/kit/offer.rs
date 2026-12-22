//! Menus whose entries ask for commands, and what their buttons and entries look like.

use std::rc::Rc;

use gpui::{
    Action, Anchor, AnyElement, App, Bounds, IntoElement, ParentElement as _, Pixels, RenderOnce,
    SharedString, Styled as _, Window, div, px,
};
use gpui_kit::component::Selectable;
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};

use super::{IconName, dropdown, running};
use crate::part::Part as _;
use crate::theme;

/// The longest entry of a menu.
const LONGEST_ENTRY: f32 = 280.0;

/// One entry of a menu, which asks for a command.
#[derive(Clone)]
pub(crate) struct Offer {
    pub(crate) label: SharedString,
    pub(crate) icon: IconName,
    /// What the entry asks for. The entry shows the keys that ask for the same.
    pub(crate) asks: Rc<dyn Action>,
}

/// An entry of a menu of the library, with the text every menu of the product has.
pub(super) fn entry(label: SharedString) -> PopupMenuItem {
    let read = label.clone();
    PopupMenuItem::element(move |_, cx| {
        let found_by = label.clone();
        div()
            .part(move || format!("entry:{found_by}"))
            .min_w_0()
            .max_w(px(LONGEST_ENTRY))
            .text_size(px(theme::text_small(cx)))
            .child(running(label.clone()))
    })
    .accessibility_label(read)
}

/// The menu with the entries of `groups`, a line between each two of them.
pub(super) fn offered(menu: PopupMenu, groups: &[Vec<Offer>]) -> PopupMenu {
    groups.iter().enumerate().fold(menu, |menu, (at, group)| {
        let menu = if at > 0 { menu.separator() } else { menu };
        group.iter().fold(menu, |menu, offer| {
            menu.item(
                entry(offer.label.clone())
                    .icon(offer.icon)
                    .action(offer.asks.boxed_clone()),
            )
        })
    })
}

/// A button of our own that opens a menu from `anchor`, which stays inside `area`. `draw` makes the
/// button, and is told whether its menu is open; it needs a stop of the keyboard.
pub(crate) fn menu_button(
    id: &'static str,
    draw: impl FnOnce(bool, &App) -> AnyElement + 'static,
    groups: Vec<Vec<Offer>>,
    anchor: Anchor,
    area: Bounds<Pixels>,
) -> impl IntoElement {
    let button = Drawn {
        draw: Box::new(draw),
        open: false,
    };
    dropdown::within(id, button, anchor, area, move |menu, _, _| {
        offered(menu, &groups)
    })
}

/// What makes a button that is told whether its menu is open.
type Draw = Box<dyn FnOnce(bool, &App) -> AnyElement>;

/// A button that is drawn by its owner.
#[derive(IntoElement)]
struct Drawn {
    draw: Draw,
    open: bool,
}

impl RenderOnce for Drawn {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        (self.draw)(self.open, cx)
    }
}

// What the popover of a menu needs of its button. Only whether the menu is open matters here.
impl Selectable for Drawn {
    fn selected(self, _: bool) -> Self {
        self
    }

    fn is_selected(&self) -> bool {
        false
    }

    fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    fn is_open(&self) -> bool {
        self.open
    }
}
