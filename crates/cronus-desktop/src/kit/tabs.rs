//! The tabs and the menu of each: side by side when they stand above or below a place, one under
//! another when they stand at its side. The library gives each tab its keys and what assistive
//! technology reads; the look is put together here, as its own tabs have square corners, lines at
//! their sides and a bar that always draws a line under itself.

use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

use gpui::{
    Action, Anchor, AnyElement, App, AppContext as _, Axis, Bounds, BoxShadow, Div, ElementId,
    ExternalPaths, ImageSource, InteractiveElement as _, IntoElement, ParentElement as _, Pixels,
    Point, RenderOnce, Rgba, ScrollHandle, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, canvas, div, point, prelude::FluentBuilder as _, px, relative, rems,
};
use gpui_kit::base::{self, GlobalState};
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants as _};
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::component::{Icon, IconName, Selectable, Sizable as _};

use super::drag::{DragGhost, line_along};
use super::{Tipped, dropdown, given_picture, running, tip};
use crate::icons;
use crate::interface::TabsPlace;
use crate::scroll::Scrolling;
use crate::theme;

/// A shorter name makes its tab no narrower.
const NARROWEST: f32 = 120.0;

/// A longer name makes its tab no wider, and ends with `…`. At a side the tabs are this wide.
pub(crate) const WIDEST: f32 = 200.0;

/// The height of a tab in rems, as the tabs of the library have it.
const HEIGHT: f32 = 2.0;

/// The side in rems of the button with three dots, as the smallest buttons of the library have it.
const DOTS: f32 = 1.25;

/// The longest entry of the list of all the tabs.
const LONGEST_ENTRY: f32 = 280.0;

/// How much of its colours a dimmed tab keeps.
const DIMMED: f32 = 0.5;

/// The room in rems the button of the list takes in the row, with the space after it.
const LIST_ROOM: f32 = 1.75;

/// The room in rems between the strip and the copy of a tab that is carried.
const GHOST_GAP: f32 = 0.5;

/// What taking a button or an entry does.
pub(crate) type Pressed = Rc<dyn Fn(&mut Window, &mut App)>;

/// What a press on a tab does; `None` is the pinned one.
pub(crate) type Taken = Rc<dyn Fn(Option<usize>, &mut Window, &mut App)>;

/// What letting go of a carried tab does: the place it came from and the place it takes.
pub(crate) type Moved = Rc<dyn Fn(usize, usize, &mut Window, &mut App)>;

/// What letting go of files and folders of the system over the tabs does: their paths, and the place
/// among the tabs of the names where the first of them stands.
pub(crate) type Dropped = Rc<dyn Fn(Vec<PathBuf>, usize, &mut Window, &mut App)>;

/// What the menu of the tab at this position holds; `None` is the pinned one. It is asked each time
/// the menu opens.
pub(crate) type Actions = Rc<dyn Fn(Option<usize>, &App) -> Vec<TabAction>>;

/// What asking for the menu of a tab with the other button of the mouse does; `None` is the pinned
/// one, and the point is where in the window the menu opens.
pub(crate) type Asked = Rc<dyn Fn(Option<usize>, Point<Pixels>, &mut Window, &mut App)>;

/// What a press of the middle button on a tab does.
pub(crate) type Closed = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// The menu of a tab that was asked for with the other button of the mouse.
pub(crate) struct AskedMenu {
    /// Tells this opening apart from the others.
    pub(crate) id: usize,
    /// The tab; `None` is the pinned one.
    pub(crate) tab: Option<usize>,
    pub(crate) at: Point<Pixels>,
    /// What leaving the menu does.
    pub(crate) left: Pressed,
}

/// One entry of the menu of a tab.
pub(crate) enum TabAction {
    Item {
        label: SharedString,
        /// A symbol before the name.
        icon: Option<IconName>,
        /// Without it the entry is dimmed and cannot be taken.
        chosen: Option<Pressed>,
    },
    Separator,
}

/// A symbol that takes the place of the picture of a tab while something goes on in its project,
/// with the words that say it when the pointer rests on it.
pub(crate) struct Sign {
    pub(crate) symbol: &'static str,
    pub(crate) name: SharedString,
}

/// The tab before the others, which neither scrolls away nor has a menu.
pub(crate) struct Pinned {
    pub(crate) name: SharedString,
    pub(crate) picture: AnyElement,
    pub(crate) sign: Option<Sign>,
}

/// The button after the last tab, which opens a menu with the ways to add one.
pub(crate) struct Adds {
    pub(crate) name: SharedString,
    pub(crate) ways: Vec<Adding>,
}

/// One way to add a tab.
#[derive(Clone)]
pub(crate) struct Adding {
    pub(crate) label: SharedString,
    pub(crate) icon: IconName,
    /// What the entry asks for. The entry shows the keys that ask for the same.
    pub(crate) asks: Rc<dyn Action>,
}

pub(crate) struct Tabs {
    /// Another one makes the tabs anew, with none of their menus open.
    pub(crate) id: usize,
    pub(crate) pinned: Pinned,
    pub(crate) names: Vec<SharedString>,
    /// The sign of each tab of the names, if it has one.
    pub(crate) signs: Vec<Option<Sign>>,
    /// The picture of each tab of the names, if it has one. A sign takes its place
    /// while it shows.
    pub(crate) pictures: Vec<Option<ImageSource>>,
    /// Whether each tab of the names is dimmed.
    pub(crate) dimmed: Vec<bool>,
    /// The shown tab; `None` is the pinned one.
    pub(crate) shown: Option<usize>,
    pub(crate) taken: Taken,
    /// What letting go of a tab that was carried over another does.
    pub(crate) moved: Moved,
    /// What letting go of files and folders that were carried here from another program does.
    pub(crate) dropped: Dropped,
    /// Whether what is carried here from another program would become tabs. A line shows where they
    /// will stand only then.
    pub(crate) droppable: bool,
    /// What assistive technology reads before the name of a tab on the button of its menu.
    pub(crate) menu_of: &'static str,
    pub(crate) actions: Actions,
    /// What asking for the menu of a tab at the pointer does.
    pub(crate) asked: Asked,
    /// The menu that is open at the pointer.
    pub(crate) menu: Option<AskedMenu>,
    pub(crate) closed: Closed,
    /// What assistive technology reads on the button of the list of all the tabs.
    pub(crate) list: &'static str,
    /// Whether the tabs did not all fit when they were drawn last. The button of the list of them
    /// is there only then.
    pub(crate) listed: Rc<Cell<bool>>,
    pub(crate) adds: Adds,
    /// The part of the window the menus stay inside.
    pub(crate) area: Bounds<Pixels>,
}

/// Whether a menu of the library is open.
pub(crate) fn is_menu_open(cx: &App) -> bool {
    GlobalState::is_in_deferred_context(cx)
}

impl Tabs {
    /// The tabs at `place`. Those of the names scroll when they do not fit, through `across` above
    /// and below and through `down` at a side, and a list of them all opens beside the button that
    /// adds.
    pub(crate) fn element(
        self,
        place: TabsPlace,
        across: &ScrollHandle,
        down: &Scrolling,
        cx: &App,
    ) -> AnyElement {
        let (line, accent) = (theme::palette(cx).line, theme::palette(cx).accent);
        let radius = px(theme::control_radius(cx));
        let ends = Ends {
            place,
            accent,
            radius,
            moved: self.moved,
            dropped: self.dropped,
            droppable: self.droppable,
        };
        let text = theme::text_body(cx);
        let column = matches!(place, TabsPlace::Left | TabsPlace::Right);
        // Every menu opens towards the inside of the content area.
        let menus = Menus {
            actions: self.actions,
            anchor: match place {
                TabsPlace::Top | TabsPlace::Left => Anchor::TopLeft,
                TabsPlace::Bottom => Anchor::BottomLeft,
                TabsPlace::Right => Anchor::TopRight,
            },
            area: self.area,
        };

        let Pinned {
            name,
            picture,
            sign: pinned_sign,
        } = self.pinned;
        let taken = Rc::clone(&self.taken);
        let asked = Rc::clone(&self.asked);
        // The sign takes the place of the house, as it takes that of the folder.
        let pinned_menu = format!("{} {name}", self.menu_of);
        let pinned_group = SharedString::from("tab-pinned-group");
        let pinned_dots = dots(
            None,
            pinned_menu,
            pinned_group.clone(),
            self.shown.is_none(),
            &menus,
        );
        let pinned = tab("tab-pinned", self.shown.is_none(), place, cx)
            .debug_selector(|| "tab-pinned".into())
            .group(pinned_group)
            .when(column, |tab| tab.w_full())
            .accessibility_label(name.clone())
            .child(div().flex_none().child(match pinned_sign {
                Some(sign) => sign_of("tab-sign-pinned".into(), sign, cx).into_any_element(),
                None => picture.into_any_element(),
            }))
            .child(named(name, text).debug_selector(|| "tab-name-pinned".into()))
            // As far from the edge at the end as from the top and the bottom.
            .child(
                div()
                    .flex_none()
                    .pr(rems((HEIGHT - DOTS) / 2.0))
                    .child(pinned_dots),
            )
            .on_click(move |_, window, cx| taken(None, window, cx))
            .on_aux_click(move |click, window, cx| {
                if click.is_right_click() {
                    asked(None, click.position(), window, cx);
                }
            })
            // Nothing stands before this tab, so the whole of it is the place after it.
            .child(
                ends.takes_files(ends.side(true).inset_0(), 0, true)
                    .debug_selector(|| "tab-drop-pinned".into()),
            );

        let mut signs = self.signs;
        signs.resize_with(self.names.len(), || None);
        let mut dimmed = self.dimmed;
        dimmed.resize(self.names.len(), false);
        let mut pictures = self.pictures;
        pictures.resize(self.names.len(), None);
        let tabs = self
            .names
            .iter()
            .zip(signs)
            .zip(dimmed)
            .zip(pictures)
            .enumerate()
            .map(|(at, (((name, sign), dimmed), picture))| {
                let shown = self.shown == Some(at);
                let taken = Rc::clone(&self.taken);
                let (asked, closed) = (Rc::clone(&self.asked), Rc::clone(&self.closed));
                let menu = format!("{} {name}", self.menu_of);
                let found_by = name.clone();
                let group = SharedString::from(format!("tab-{at}"));
                // One stop for the keyboard, whatever the number of tabs.
                let dots = dots(Some(at), menu, group.clone(), shown, &menus);
                let zones = [false, true].map(|after| ends.zone(at, after));
                tab(("tab", at), shown, place, cx)
                    .debug_selector(move || format!("tab-{found_by}"))
                    .group(group)
                    .when(column, |tab| tab.w_full())
                    .when(dimmed, |tab| tab.opacity(DIMMED))
                    .on_drag(
                        DraggedTab {
                            from: at,
                            name: name.clone(),
                        },
                        move |dragged, offset, window, cx| {
                            let shift = off_the_strip(place, offset.x, window);
                            let name = dragged.name.clone();
                            cx.new(|_| DragGhost::new(name, shift))
                        },
                    )
                    .accessibility_label(name.clone())
                    .child(
                        div().flex_none().child(match (sign, picture) {
                            (Some(sign), _) => sign_of(format!("tab-sign-{at}").into(), sign, cx)
                                .into_any_element(),
                            // Inside a control, so rounded less than it.
                            (None, Some(picture)) => given_picture(
                                picture,
                                theme::SIDE_GLYPH,
                                theme::detail_radius(cx),
                                || Icon::new(IconName::Folder).small().into_any_element(),
                            )
                            .debug_selector(move || format!("tab-picture-{at}"))
                            .into_any_element(),
                            (None, None) => Icon::new(IconName::Folder).small().into_any_element(),
                        }),
                    )
                    .child(
                        named(name.clone(), text).debug_selector(move || format!("tab-name-{at}")),
                    )
                    // As far from the edge at the end as from the top and the bottom.
                    .child(
                        div()
                            .flex_none()
                            .pr(rems((HEIGHT - DOTS) / 2.0))
                            .child(dots),
                    )
                    .on_click(move |_, window, cx| taken(Some(at), window, cx))
                    .on_aux_click(move |click, window, cx| {
                        if click.is_right_click() {
                            asked(Some(at), click.position(), window, cx);
                        } else if click.is_middle_click() {
                            closed(at, window, cx);
                        }
                    })
                    // After the rest, so that they lie over it.
                    .children(zones)
            });
        let list = div()
            .id("tab-scroll")
            .debug_selector(|| "tab-scroll".into())
            .flex()
            .children(tabs);
        let list = if column {
            down.fitted("tab-column-bar", list.flex_col(), 0.0, cx)
                .into_any_element()
        } else {
            list.min_w_0()
                .overflow_x_scroll()
                .track_scroll(across)
                .into_any_element()
        };

        // The library moves the keyboard along the tabs with the arrows of the axis.
        let tabs = base::Tabs::new(("tabs", self.id))
            .axis(if column {
                Axis::Vertical
            } else {
                Axis::Horizontal
            })
            .flex()
            .when(column, |tabs| tabs.flex_col().min_h_0())
            .when(!column, |tabs| tabs.min_w_0())
            .child(pinned)
            .child(list);

        let listed = self.listed;
        let shows = listed.get() && !self.names.is_empty();
        // After the tabs, so that it sees how far what they take goes past their place.
        let measure = {
            let (across, down) = (across.clone(), down.handle.clone());
            canvas(
                move |_, window, cx| {
                    let past = if column {
                        down.max_offset().y
                    } else {
                        across.max_offset().x
                    };
                    // In a row the button itself takes room: with it there, the tabs would fit
                    // without it when they go past by no more than that.
                    let room = if shows && !column {
                        rems(LIST_ROOM).to_pixels(window.rem_size())
                    } else {
                        px(0.0)
                    };
                    let needed = past > room + px(0.5);
                    if listed.replace(needed) != needed {
                        let view = window.current_view();
                        cx.defer(move |cx| cx.notify(view));
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .size_0()
        };
        let list = shows.then(|| {
            let anchor = match place {
                TabsPlace::Bottom => Anchor::BottomRight,
                _ => menus.anchor,
            };
            all(
                self.list,
                self.names.clone(),
                self.shown,
                Rc::clone(&self.taken),
                anchor,
                menus.area,
            )
        });
        let buttons = div().flex().flex_none().items_center();
        // At a side the button that adds is one more line of the column, with its name.
        let buttons = if column {
            buttons
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(adds_line(self.adds, text, place, menus.area)),
                )
                .children(list.map(|list| div().flex_none().px_1().child(list)))
        } else {
            buttons
                .gap_1()
                .px_1()
                .children(list)
                .child(adds(self.adds, place, menus.area))
        };

        // What is left of the strip after the tabs, for what is let go beside them.
        let rest = div()
            .relative()
            .flex_grow(1.0)
            .flex_shrink_0()
            .child(buttons)
            .child(
                ends.takes_files(div().absolute().inset_0(), self.names.len(), false)
                    .debug_selector(|| "tab-drop-rest".into()),
            );
        let rest = if column {
            rest
        } else {
            rest.flex().items_center().h(rems(HEIGHT))
        };

        let menu = self.menu.map(|menu| {
            let AskedMenu { id, tab, at, left } = menu;
            let actions = Rc::clone(&menus.actions);
            dropdown::open_at(
                ("tab-asked", id),
                at,
                menus.anchor,
                menus.area,
                move |menu, _, cx| filled(menu, actions(tab, cx)),
                move |window, cx| left(window, cx),
            )
        });

        // The space at the left edge is the strip's own, so the line under a row still runs to it.
        let whole = div().flex().pl(px(theme::TABS_INSET)).children(menu);
        if column {
            whole
                .flex_col()
                .flex_none()
                .w(px(WIDEST))
                .h_full()
                .min_h_0()
                // The line stands between the column and the rest of the place.
                .map(|column| match place {
                    TabsPlace::Right => column.border_l_1(),
                    _ => column.border_r_1(),
                })
                .border_color(line)
                .child(tabs)
                .child(rest)
                .child(measure)
        } else {
            // One line, between the row and the rest of the place. It lies under the tabs, so the
            // shown one breaks it and runs into what it shows.
            let between = div()
                .absolute()
                .left_0()
                .right_0()
                .h(px(theme::LINE_THICKNESS))
                .bg(line)
                .map(|between| match place {
                    TabsPlace::Bottom => between.top_0(),
                    _ => between.bottom_0(),
                });
            whole
                .relative()
                .w_full()
                .items_center()
                .child(between)
                .child(tabs)
                .child(rest)
                .child(measure)
        }
        .into_any_element()
    }
}

/// What is carried while a tab is moved: the place it comes from, and its name for the copy that
/// follows the pointer.
struct DraggedTab {
    from: usize,
    name: SharedString,
}

/// How far the copy of a carried tab stands from where the tab was, with the pointer over its
/// middle: off the strip, towards the content, so that the strip and the line on it stay in sight.
/// The pointer took the tab `grabbed` from its start.
fn off_the_strip(place: TabsPlace, grabbed: Pixels, window: &Window) -> Point<Pixels> {
    let across = grabbed - px(DragGhost::WIDTH / 2.0);
    let off = rems(HEIGHT + GHOST_GAP).to_pixels(window.rem_size());
    let aside = px(WIDEST + GHOST_GAP * 16.0);
    match place {
        TabsPlace::Top => point(across, off),
        TabsPlace::Bottom => point(across, -off),
        TabsPlace::Left => point(across + aside, px(0.0)),
        TabsPlace::Right => point(across - aside, px(0.0)),
    }
}

/// The place a project takes when a carried tab is let go where the place `slot` is, counted
/// before the tab that is carried is taken out: a place after it is one less once it is out.
fn lands_at(from: usize, slot: usize) -> usize {
    if slot > from { slot - 1 } else { slot }
}

/// The places over the tabs where something carried can be let go.
struct Ends {
    place: TabsPlace,
    accent: Rgba,
    radius: Pixels,
    moved: Moved,
    dropped: Dropped,
    droppable: bool,
}

impl Ends {
    fn is_column(&self) -> bool {
        matches!(self.place, TabsPlace::Left | TabsPlace::Right)
    }

    /// Something laid over a tab, with the roundings the tab has at this end of it.
    fn side(&self, after: bool) -> Div {
        div().absolute().map(|zone| match (self.place, after) {
            (TabsPlace::Top, false) => zone.rounded_tl(self.radius),
            (TabsPlace::Top, true) => zone.rounded_tr(self.radius),
            (TabsPlace::Bottom, false) => zone.rounded_bl(self.radius),
            (TabsPlace::Bottom, true) => zone.rounded_br(self.radius),
            _ => zone,
        })
    }

    /// One end of a tab, laid over its half, that takes what is let go over it. A carried tab, or
    /// the first of the folders from another program, will stand before this tab, or after it with
    /// `after`. While something is carried over the zone, and letting go would change the tabs, a
    /// line of the accent colour lies along its outer side, with the roundings of the tab at its
    /// corner.
    fn zone(&self, at: usize, after: bool) -> Div {
        let column = self.is_column();
        let slot = if after { at + 1 } else { at };
        let moved = Rc::clone(&self.moved);
        let zone = self.side(after).map(|zone| match (column, after) {
            (false, false) => zone.top_0().bottom_0().left_0().w(relative(0.5)),
            (false, true) => zone.top_0().bottom_0().right_0().w(relative(0.5)),
            (true, false) => zone.left_0().right_0().top_0().h(relative(0.5)),
            (true, true) => zone.left_0().right_0().bottom_0().h(relative(0.5)),
        });
        self.takes_files(zone, slot, after)
            .debug_selector(move || {
                format!("tab-drop-{at}-{}", if after { "end" } else { "start" })
            })
            .on_drop(move |dragged: &DraggedTab, window, cx| {
                moved(dragged.from, lands_at(dragged.from, slot), window, cx);
            })
            .drag_over::<DraggedTab>(move |line, dragged, _, _| {
                if lands_at(dragged.from, slot) == dragged.from {
                    return line;
                }
                line_along(line, column, after)
            })
    }

    /// Lets `zone` take files and folders of the system, which will stand from the place `slot` on.
    /// The line that says so lies along its start, or along its end with `after`.
    fn takes_files(&self, zone: Div, slot: usize, after: bool) -> Div {
        let (column, droppable) = (self.is_column(), self.droppable);
        let dropped = Rc::clone(&self.dropped);
        zone.border_color(self.accent)
            .on_drop(move |files: &ExternalPaths, window, cx| {
                dropped(files.paths().to_vec(), slot, window, cx);
            })
            .drag_over::<ExternalPaths>(move |line, _, _, _| {
                if droppable {
                    line_along(line, column, after)
                } else {
                    line
                }
            })
    }
}

/// How the menus of the tabs open.
struct Menus {
    actions: Actions,
    anchor: Anchor,
    area: Bounds<Pixels>,
}

/// A tab without what stands in it. The corners away from the line are rounded as those of a
/// control, where the tabs stand side by side.
fn tab(id: impl Into<ElementId>, selected: bool, place: TabsPlace, cx: &App) -> base::Tab {
    let palette = theme::palette(cx);
    let (at_rest, taken, shade) = (
        palette.text_secondary,
        palette.text_primary,
        palette.selected,
    );
    let radius = px(theme::control_radius(cx));
    base::Tab::new(id)
        .selected(selected)
        .flex_none()
        .h(rems(HEIGHT))
        .min_w(px(NARROWEST))
        .max_w(px(WIDEST))
        .pl_2()
        .gap_2()
        .line_height(relative(1.25))
        .map(|tab| match place {
            TabsPlace::Top => tab.rounded_tl(radius).rounded_tr(radius),
            TabsPlace::Bottom => tab.rounded_bl(radius).rounded_br(radius),
            TabsPlace::Left | TabsPlace::Right => tab,
        })
        .map(|tab| {
            if selected {
                tab.bg(shade).text_color(taken)
            } else {
                tab.text_color(at_rest)
                    .hover(move |tab| tab.text_color(taken))
            }
        })
        .focus_visible(move |tab| {
            tab.shadow(vec![BoxShadow {
                color: at_rest.into(),
                offset: point(px(0.0), px(0.0)),
                blur_radius: px(0.0),
                spread_radius: px(2.0),
                inset: true,
            }])
        })
}

/// The sign of a tab: its symbol in the room of the picture it replaces, which says what it means
/// in a tip.
fn sign_of(id: SharedString, sign: Sign, cx: &App) -> impl IntoElement + use<> {
    let found_by = id.clone();
    div()
        .id(ElementId::from(id))
        .debug_selector(move || found_by.to_string())
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(theme::SIDE_GLYPH))
        .aria_label(sign.name.clone())
        .tooltip(tip(sign.name, None))
        .child(icons::icon(sign.symbol, theme::SIDE_GLYPH, cx))
}

/// The name of a tab, at the size of the text of a side panel. It takes what is left of the tab, so
/// that it starts right after the picture.
fn named(name: SharedString, size: f32) -> Div {
    div()
        .flex_auto()
        .min_w_0()
        .mr_2()
        .whitespace_nowrap()
        .text_size(px(size))
        .child(running(name))
}

/// An entry of a menu of the tabs, with the text every menu of the product has.
fn entry(label: SharedString) -> PopupMenuItem {
    let read = label.clone();
    PopupMenuItem::element(move |_, cx| {
        div()
            .min_w_0()
            .max_w(px(LONGEST_ENTRY))
            .text_size(px(theme::text_small(cx)))
            .child(running(label.clone()))
    })
    .accessibility_label(read)
}

/// The button after the last tab.
fn adds(adds: Adds, place: TabsPlace, area: Bounds<Pixels>) -> impl IntoElement {
    let Adds { name, ways } = adds;
    let button = Button::new("tab-add")
        .debug_selector(|| "tab-add".into())
        .ghost()
        .small()
        .icon(IconName::Plus)
        .accessibility_label(name.clone());
    ways_menu(
        Tipped::new("tab-add-tip", button, tip(name, None)),
        ways,
        place,
        area,
    )
}

/// The button after the last tab of a column: its picture and its name stand where those of a tab
/// do, and it is as high as a tab and as square.
fn adds_line(adds: Adds, size: f32, place: TabsPlace, area: Bounds<Pixels>) -> impl IntoElement {
    let Adds { name, ways } = adds;
    let button = Button::new("tab-add")
        .debug_selector(|| "tab-add".into())
        .ghost()
        .small()
        .rounded(ButtonRounded::None)
        .w_full()
        .h(rems(HEIGHT))
        .px_0()
        .pl_2()
        .accessibility_label(name.clone())
        .child(
            div()
                .flex()
                .w_full()
                .items_center()
                .gap_2()
                .child(Icon::new(IconName::Plus).small())
                .child(named(name, size).debug_selector(|| "tab-add-name".into())),
        );
    ways_menu(button, ways, place, area)
}

/// The menu with the ways to add a tab, opened by `button` away from the edge the tabs stand at.
fn ways_menu(
    button: impl Selectable + RenderOnce + IntoElement + 'static,
    ways: Vec<Adding>,
    place: TabsPlace,
    area: Bounds<Pixels>,
) -> impl IntoElement {
    let anchor = match place {
        TabsPlace::Top | TabsPlace::Left => Anchor::TopLeft,
        TabsPlace::Bottom => Anchor::BottomLeft,
        TabsPlace::Right => Anchor::TopRight,
    };
    dropdown::within("tab-add-menu", button, anchor, area, move |menu, _, _| {
        ways.iter().fold(menu, |menu, way| {
            menu.item(
                entry(way.label.clone())
                    .icon(way.icon.clone())
                    .action(way.asks.boxed_clone()),
            )
        })
    })
}

/// The button that opens the list of all the tabs.
fn all(
    label: &'static str,
    names: Vec<SharedString>,
    shown: Option<usize>,
    taken: Taken,
    anchor: Anchor,
    area: Bounds<Pixels>,
) -> impl IntoElement {
    let button = Button::new("tab-list")
        .debug_selector(|| "tab-list".into())
        .ghost()
        .small()
        .icon(IconName::ChevronDown)
        .accessibility_label(label);
    let button = Tipped::new("tab-list-tip", button, tip(label, None));
    dropdown::within("tab-list-menu", button, anchor, area, move |menu, _, _| {
        names
            .iter()
            .enumerate()
            .fold(menu.scrollable(true), |menu, (at, name)| {
                let taken = Rc::clone(&taken);
                menu.item(
                    entry(name.clone())
                        .checked(shown == Some(at))
                        .on_click(move |_, window, cx| taken(Some(at), window, cx)),
                )
            })
    })
}

/// The button with three dots that opens the menu of a tab.
fn dots(
    at: Option<usize>,
    name: String,
    group: SharedString,
    tab_stop: bool,
    menus: &Menus,
) -> impl IntoElement {
    // The pinned tab has the last of the numbers, which no other tab comes to.
    let (found_by, id) = (
        at.map_or("pinned".to_owned(), |at| at.to_string()),
        at.unwrap_or(usize::MAX),
    );
    let button = Button::new(("tab-menu", id))
        .debug_selector(move || format!("tab-menu-{found_by}"))
        .ghost()
        .xsmall()
        // A circle, whatever the roundings of the product.
        .rounded(ButtonRounded::Size(px(f32::MAX)))
        .icon(IconName::EllipsisVertical)
        .accessibility_label(name.clone())
        .tab_stop(tab_stop);
    let actions = Rc::clone(&menus.actions);
    let dots = Tipped::new(
        ("tab-menu-tip", id),
        Dots { button, group },
        tip(name, None),
    );
    dropdown::within(
        ("tab-actions", id),
        dots,
        menus.anchor,
        menus.area,
        move |menu, _, cx| filled(menu, actions(at, cx)),
    )
}

/// The menu of a tab with what it offers.
fn filled(menu: PopupMenu, actions: Vec<TabAction>) -> PopupMenu {
    actions.into_iter().fold(menu, |menu, action| match action {
        TabAction::Separator => menu.separator(),
        TabAction::Item {
            label,
            icon,
            chosen,
        } => menu.item(
            entry(label)
                .when_some(icon, |item, icon| item.icon(icon))
                .disabled(chosen.is_none())
                .when_some(chosen, |item, chosen| {
                    item.on_click(move |_, window, cx| chosen(window, cx))
                }),
        ),
    })
}

/// A button that is seen only while the pointer is over the group it belongs to, while the keyboard
/// is on it and while its menu is open. It keeps its place when it is not seen.
#[derive(IntoElement)]
struct Dots {
    button: Button,
    group: SharedString,
}

impl Dots {
    fn dressed(self) -> Button {
        if self.button.is_open() {
            return self.button;
        }
        self.button
            .opacity(0.0)
            .group_hover(self.group, |button| button.opacity(1.0))
            .focus_visible(|button| button.opacity(1.0))
    }
}

impl RenderOnce for Dots {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.dressed()
    }
}

// What the popover of a menu needs of its button; all of it goes to the button inside.
impl Selectable for Dots {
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

#[cfg(test)]
mod tests {
    use gpui::Styled as _;
    use gpui_kit::component::Selectable as _;
    use gpui_kit::component::button::Button;

    use super::Dots;

    #[test]
    fn the_dots_are_unseen_until_the_menu_is_open() {
        let dots = || Dots {
            button: Button::new("dots"),
            group: "tab".into(),
        };

        assert_eq!(dots().dressed().style().opacity, Some(0.0));
        assert_eq!(dots().open(true).dressed().style().opacity, None);
    }
}
