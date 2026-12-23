//! A menu of lists: the groups in the first list, and beside it the list of the group that is
//! pointed at.

use std::rc::Rc;

use gpui::{
    App, AppContext as _, Context, DismissEvent, Entity, EventEmitter, FocusHandle,
    InteractiveElement as _, IntoElement, KeyDownEvent, MouseDownEvent, ParentElement as _, Render,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, Window,
    anchored, div, px,
};
use gpui_kit::component::{Icon, IconName};

use super::popup::{self, around, list, row};
use crate::language::shown;
use crate::part::Part as _;
use crate::sheet::{self, StyledBy as _};
use crate::theme;

/// A list that would leave the window stops this far from its edge.
const WINDOW_MARGIN: f32 = 4.0;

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
        name: SharedString,
        label: SharedString,
        /// The keys that do the same, as they are written beside the label.
        keys: Option<SharedString>,
        chosen: Chosen,
    },
    Separator,
}

/// An open menu.
pub(crate) struct Menu {
    lists: Entity<Lists>,
    _dismissed: Subscription,
}

impl Menu {
    /// Builds the menu and gives it the focus, which goes back to `opener` when the user leaves the
    /// menu. `dismissed` is told when the user leaves it or takes something from it.
    pub(crate) fn open<V: 'static>(
        name: &'static str,
        groups: Vec<Group>,
        opener: &FocusHandle,
        window: &mut Window,
        cx: &mut Context<V>,
        dismissed: impl Fn(&mut V, &mut Context<V>) + 'static,
    ) -> Self {
        let lists = cx.new(|cx| Lists {
            name,
            groups,
            opener: opener.clone(),
            focus: cx.focus_handle(),
            group: None,
            row: None,
        });
        window.focus(&lists.read(cx).focus.clone(), cx);
        let _dismissed = cx.subscribe(&lists, move |view, _, _: &DismissEvent, cx| {
            dismissed(view, cx);
        });

        Self { lists, _dismissed }
    }

    /// The first list, to be put where the menu opens; the other stands beside it.
    pub(crate) fn element(&self) -> impl IntoElement + use<> {
        self.lists.clone()
    }

    /// What a press beside the lists does: it leaves the menu.
    pub(crate) fn leave(&self) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
        let lists = self.lists.clone();
        move |_, window, cx| {
            cx.stop_propagation();
            lists.update(cx, |lists, cx| lists.close(window, cx));
        }
    }
}

struct Lists {
    name: &'static str,
    groups: Vec<Group>,
    opener: FocusHandle,
    focus: FocusHandle,
    /// The group that is highlighted; its list is shown.
    group: Option<usize>,
    /// The highlighted row of that list; while there is one, the arrows move in that list.
    row: Option<usize>,
}

impl EventEmitter<DismissEvent> for Lists {}

impl Lists {
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.opener, cx);
        cx.emit(DismissEvent);
    }

    fn highlight(&mut self, group: usize, row: Option<usize>, cx: &mut Context<Self>) {
        if self.group != Some(group) || self.row != row {
            self.group = Some(group);
            self.row = row;
            cx.notify();
        }
    }

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        // While the menu is open the other keys stay in it.
        cx.stop_propagation();
        let rows = self
            .group
            .and_then(|group| self.groups.get(group))
            .map(|group| group.rows.as_slice());

        match (event.keystroke.key.as_str(), rows, self.row) {
            ("escape", _, _) => return self.close(window, cx),
            (key @ ("up" | "down"), Some(rows), Some(row)) => {
                self.row = step(rows, Some(row), key == "down");
            }
            (key @ ("up" | "down"), _, _) => {
                self.group = around(self.group, self.groups.len(), key == "down");
            }
            ("left", _, Some(_)) => self.row = None,
            ("right" | "enter", Some(rows), None) => self.row = step(rows, None, true),
            ("enter", Some(rows), Some(row)) => {
                if let Some(Row::Item { chosen, .. }) = rows.get(row) {
                    let chosen = Rc::clone(chosen);
                    self.close(window, cx);
                    chosen(window, cx);
                }
                return;
            }
            _ => return,
        }
        cx.notify();
    }

    fn groups(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let parts = sheet::menu(cx);
        let arrow = parts.arrow.text_size.unwrap_or(theme::STRIP_GLYPH);
        list(cx)
            .styled_by(&parts.main)
            .id("menu-groups")
            .role(Role::Menu)
            .aria_label(self.name)
            .children(self.groups.iter().enumerate().map(|(index, group)| {
                let highlighted = self.group == Some(index);
                row(highlighted, cx)
                    .id(("menu-group", index))
                    .role(Role::MenuItem)
                    .aria_label(group.title)
                    .aria_selected(highlighted)
                    .aria_position_in_set(index + 1)
                    .aria_size_of_set(self.groups.len())
                    .on_hover(cx.listener(move |lists, hovered, _, cx| {
                        if *hovered {
                            lists.highlight(index, None, cx);
                        }
                    }))
                    .on_click(cx.listener(move |lists, _, _, cx| {
                        lists.highlight(index, None, cx);
                    }))
                    .child(shown(group.title))
                    .child(
                        Icon::new(IconName::ChevronRight)
                            .size(px(arrow))
                            .flex_none()
                            .text_color(theme::palette(cx).text_secondary),
                    )
            }))
    }

    fn rows(
        &self,
        index: usize,
        group: &Group,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        // The lines between the rows are not counted.
        let items = |rows: &[Row]| {
            rows.iter()
                .filter(|row| matches!(row, Row::Item { .. }))
                .count()
        };
        let parts = sheet::menu(cx);
        list(cx)
            .styled_by(&parts.submenu)
            .id("menu-rows")
            .role(Role::Menu)
            .aria_label(group.title)
            .children(group.rows.iter().enumerate().map(|(at, entry)| {
                let Row::Item {
                    name,
                    label,
                    keys,
                    chosen,
                } = entry
                else {
                    // The line reaches the edges of the list.
                    let edges = parts.frame.padding;
                    return div()
                        .flex_none()
                        .styled_by(&parts.separator)
                        .ml(px(-edges.left.unwrap_or_default()))
                        .mr(px(-edges.right.unwrap_or_default()))
                        .border_b(px(theme::LINE_THICKNESS))
                        .border_color(theme::palette(cx).line)
                        .into_any_element();
                };
                let highlighted = self.row == Some(at);
                let (name, label, chosen) = (name.clone(), label.clone(), Rc::clone(chosen));

                row(highlighted, cx)
                    .id(("menu-row", at))
                    .part(move || format!("entry-{name}"))
                    .role(Role::MenuItem)
                    .aria_label(label.clone())
                    .aria_selected(highlighted)
                    .aria_position_in_set(items(&group.rows[..at]) + 1)
                    .aria_size_of_set(items(&group.rows))
                    .on_hover(cx.listener(move |lists, hovered, window, cx| {
                        if *hovered {
                            lists.highlight(index, Some(at), cx);
                        } else if lists.row == Some(at) && !window.last_input_was_keyboard() {
                            // A key press ends hover under a still pointer; the highlight then
                            // stays, so that the next arrow moves on from this row.
                            lists.row = None;
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(move |lists, _, window, cx| {
                        lists.close(window, cx);
                        chosen(window, cx);
                    }))
                    .child(shown(label))
                    .children(keys.clone().map(|keys| {
                        shown(keys)
                            .styled_by(&parts.keys)
                            .text_color(theme::palette(cx).text_faint)
                    }))
                    .into_any_element()
            }))
    }
}

impl Render for Lists {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The menu opens under the title strip, and its lists end above the status bar.
        let room = f32::from(window.viewport_size().height)
            - theme::title_strip_height(cx)
            - theme::status_bar_height(cx)
            - WINDOW_MARGIN;
        let beside = self
            .group
            .and_then(|index| Some((index, self.groups.get(index)?)))
            .map(|(index, group)| {
                // Its first row is level with the row of its group, unless it would end too low.
                let level = index as f32 * (popup::row_height(cx) + popup::gap(cx));
                let top = level.min(room - group.height(cx)).max(0.0);
                let beside = sheet::menu(cx).beside;
                div().styled_by(&beside).mt(px(top)).child(
                    anchored()
                        .snap_to_window_with_margin(px(WINDOW_MARGIN))
                        .child(self.rows(index, group, cx)),
                )
            });

        div()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .flex()
            .items_start()
            .child(self.groups(cx))
            .children(beside)
    }
}

impl Group {
    /// The height of its list.
    fn height(&self, cx: &App) -> f32 {
        let lines = self
            .rows
            .iter()
            .filter(|row| matches!(row, Row::Separator))
            .count();
        // A line takes its own room and one more gap between rows.
        let separator = sheet::menu(cx).separator;
        let line = [
            separator.margin.top,
            separator.height,
            separator.margin.bottom,
        ]
        .into_iter()
        .flatten()
        .sum::<f32>()
            + popup::gap(cx);
        popup::height(self.rows.len() - lines, cx)
            + lines as f32 * line
            + 2.0 * theme::LINE_THICKNESS
    }
}

/// The next row of a list that can be taken, going `down` or up and around the ends.
fn step(rows: &[Row], from: Option<usize>, down: bool) -> Option<usize> {
    let items: Vec<usize> = rows
        .iter()
        .enumerate()
        .filter(|(_, row)| matches!(row, Row::Item { .. }))
        .map(|(index, _)| index)
        .collect();
    let at = from.and_then(|from| items.iter().position(|&index| index == from));
    around(at, items.len(), down).and_then(|at| items.get(at).copied())
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use gpui::SharedString;

    use super::{Row, step};

    #[test]
    fn the_arrows_go_around_and_past_lines() {
        let item = || Row::Item {
            name: SharedString::default(),
            label: SharedString::default(),
            keys: None,
            chosen: Rc::new(|_, _| {}),
        };
        let rows = [item(), Row::Separator, item()];

        assert_eq!(step(&rows, None, true), Some(0));
        assert_eq!(step(&rows, None, false), Some(2));
        assert_eq!(step(&rows, Some(0), true), Some(2));
        assert_eq!(step(&rows, Some(2), true), Some(0));
        assert_eq!(step(&rows, Some(0), false), Some(2));
        assert_eq!(step(&[], None, true), None);
    }
}
