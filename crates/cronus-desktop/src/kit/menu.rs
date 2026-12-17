//! A menu of lists, drawn and steered by the library: the groups in the first list, and beside it
//! the list of the group that is pointed at.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Context, DismissEvent, Element, ElementId, Entity, FocusHandle,
    Focusable as _, GlobalElementId, InspectorElementId, InteractiveElement as _, IntoElement,
    LayoutId, ParentElement as _, Pixels, SharedString, Styled as _, Subscription, Window, div, px,
};
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};

use crate::language::shown;
use crate::theme;

/// The part of the rem the library takes for the text of its menus.
const TEXT_IN_REMS: f32 = 0.875;

/// What taking a row of a menu does.
pub(crate) type Chosen = Rc<dyn Fn(&mut Window, &mut App)>;

/// One group of a menu: its name in the first list and what its own list holds.
pub(crate) struct Group {
    pub(crate) title: &'static str,
    pub(crate) rows: Vec<Row>,
}

pub(crate) enum Row {
    Item {
        /// Tests find the row by this.
        name: String,
        label: &'static str,
        /// The keys that do the same, as they are written beside the label.
        keys: Option<&'static str>,
        chosen: Chosen,
    },
    Separator,
}

/// An open menu.
pub(crate) struct Menu {
    list: Entity<PopupMenu>,
    _dismissed: Subscription,
}

impl Menu {
    /// Builds the menu and gives it the focus, which goes back to `opener` when the menu goes.
    /// `dismissed` is told when the user leaves the menu or takes something from it.
    pub(crate) fn open<V: 'static>(
        name: &'static str,
        groups: Vec<Group>,
        opener: &FocusHandle,
        window: &mut Window,
        cx: &mut Context<V>,
        dismissed: impl Fn(&mut V, &mut Context<V>) + 'static,
    ) -> Self {
        let opener = opener.clone();
        let list = PopupMenu::build(window, cx, move |menu, window, cx| {
            let menu = menu
                .action_context(opener)
                .accessibility_label(name)
                .min_w(px(theme::MENU_WIDTH));
            groups.into_iter().fold(menu, |menu, group| {
                let rows = group.rows;
                menu.submenu(group.title, window, cx, move |list, _, _| {
                    let list = list.min_w(px(theme::SUBMENU_WIDTH));
                    rows.iter().fold(list, filled)
                })
            })
        });
        window.focus(&list.focus_handle(cx), cx);
        let _dismissed = cx.subscribe(&list, move |view, _, _: &DismissEvent, cx| {
            dismissed(view, cx);
        });

        Self { list, _dismissed }
    }

    /// The first list, to be put where the menu opens; the others stand beside it. Its text and
    /// rows come out at the sizes of the theme.
    pub(crate) fn element(&self, cx: &App) -> impl IntoElement + use<> {
        div()
            .line_height(px(theme::MENU_ENTRY_HEIGHT))
            .child(RemSize {
                rem: px(theme::text_small(cx) / TEXT_IN_REMS),
                child: self.list.clone().into_any_element(),
            })
    }
}

fn filled(list: PopupMenu, row: &Row) -> PopupMenu {
    let Row::Item {
        name,
        label,
        keys,
        chosen,
    } = row
    else {
        return list.separator();
    };
    let (name, label, keys, chosen) = (
        SharedString::from(name.clone()),
        *label,
        *keys,
        Rc::clone(chosen),
    );

    list.item(
        PopupMenuItem::element(move |_, cx| {
            let name = name.clone();
            div()
                .debug_selector(move || format!("entry-{name}"))
                .flex()
                .flex_1()
                .items_center()
                .justify_between()
                .whitespace_nowrap()
                .child(shown(label))
                .children(keys.map(|keys| {
                    shown(keys)
                        .pl(px(theme::SPACE_WIDE))
                        .text_color(theme::palette(cx).text_faint)
                }))
        })
        .accessibility_label(label)
        .on_click(move |_, window, cx| chosen(window, cx)),
    )
}

/// Draws `child` with another size of the rem. The library gives the sizes of its menus in rems.
struct RemSize {
    rem: Pixels,
    child: AnyElement,
}

impl Element for RemSize {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let layout = window.with_rem_size(Some(self.rem), |window| {
            self.child.request_layout(window, cx)
        });
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        window.with_rem_size(Some(self.rem), |window| {
            self.child.prepaint(window, cx);
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        window.with_rem_size(Some(self.rem), |window| self.child.paint(window, cx));
    }
}
