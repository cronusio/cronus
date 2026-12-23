//! A field over a list of what its text finds: the palette of the library, with rows of ours. What
//! the text finds is for the owner to say.

use gpui::{
    Action, App, AppContext as _, Context, Entity, FocusHandle, Focusable as _,
    InteractiveElement as _, IntoElement, ParentElement as _, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, Window, div,
    prelude::FluentBuilder as _, px, transparent_black,
};
use gpui_kit::component::command::{Command, CommandItem, CommandState};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{Icon, IconName, IndexPath, Sizable as _, Size};

use crate::language::{fitting, shown};
use crate::part::Part as _;
use crate::sheet::{self, StyledBy as _};
use crate::theme;

/// The library's unit that its spaces are parts of.
const REM_PADDING: f32 = 0.375;
/// The part of a size given to a field of the library that its text takes.
const FIELD_TEXT: f32 = 0.875;

/// One row of the list.
pub(crate) struct FinderRow {
    /// What tests find the row by.
    pub(crate) name: SharedString,
    pub(crate) label: SharedString,
    /// Why the row is there, when its label does not say it.
    pub(crate) note: Option<SharedString>,
    pub(crate) keys: Option<SharedString>,
    /// Marks the row that is in force already; what assistive technology reads of the mark.
    pub(crate) in_force: Option<SharedString>,
    /// What choosing the row asks for.
    pub(crate) action: Box<dyn Action>,
}

/// What the finder says about itself.
pub(crate) struct FinderTexts {
    pub(crate) name: SharedString,
    pub(crate) hint: SharedString,
    pub(crate) nothing: SharedString,
}

pub(crate) struct Finder {
    field: Entity<InputState>,
    list: Entity<CommandState>,
    /// The row chosen when the list appears, when that is not the first.
    start: Option<usize>,
    /// The words last written into the empty field.
    hint: SharedString,
    _typed: Subscription,
}

impl Finder {
    /// A finder with an empty field. `V` is drawn again after every change of the text.
    pub(crate) fn new<V: 'static>(window: &mut Window, cx: &mut Context<V>) -> Self {
        let field = cx.new(|cx| InputState::new(window, cx));
        let list = cx.new(|cx| CommandState::new(window, cx));
        let rows = list.clone();
        let _typed = cx.subscribe_in(&field, window, move |_, _, event, window, cx| {
            if matches!(event, InputEvent::Change) {
                // Another text is another list, so the first row is the chosen one. A list without
                // rows chooses the first by itself when they come.
                rows.update(cx, |rows, cx| {
                    if rows.matched_count() > 0 {
                        rows.set_selected_index(Some(IndexPath::new(0)), window, cx);
                    }
                });
                cx.notify();
            }
        });
        Self {
            field,
            list,
            start: None,
            hint: SharedString::default(),
            _typed,
        }
    }

    /// Makes the row at this place, not the first, the chosen one when the list appears.
    pub(crate) fn starting_at(mut self, row: Option<usize>) -> Self {
        self.start = row;
        self
    }

    pub(crate) fn text(&self, cx: &App) -> SharedString {
        self.field.read(cx).value()
    }

    /// What has the focus while the person types.
    pub(crate) fn focus(&self, cx: &App) -> FocusHandle {
        self.field.focus_handle(cx)
    }

    /// The field and, under it, the rows, in a list at most `height` high.
    pub(crate) fn element(
        &mut self,
        rows: Vec<FinderRow>,
        texts: FinderTexts,
        height: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let FinderTexts {
            name,
            hint,
            nothing,
        } = texts;
        // Writing them draws the field again, so only when they changed.
        if self.hint != hint {
            self.hint = hint.clone();
            self.field
                .update(cx, |field, cx| field.set_placeholder(hint, window, cx));
        }
        // The list knows its rows only after it has been drawn with them.
        if let Some(row) = self.start.take() {
            let list = self.list.clone();
            window.defer(cx, move |window, cx| {
                list.update(cx, |list, cx| {
                    list.set_selected_index(Some(IndexPath::new(row)), window, cx);
                });
            });
        }
        let field = self.field.clone();
        let line = sheet::command_palette(cx).row.height.unwrap_or_default();
        // The library adds its own space above and below what a row holds.
        let row_height = (line - f32::from(window.rem_size()) * REM_PADDING * 2.0).max(0.0);

        Command::new(&self.list)
            // The field is ours, since that of the list has sizes of its own.
            .searchable(false)
            .bordered(false)
            // The box around it has the colour and the corners.
            .bg(transparent_black())
            // The list takes a row for as high as a line of its own text until it has measured it.
            .line_height(px(row_height))
            .max_h(px(height))
            .header(move |_, _, cx| {
                let palette = theme::palette(cx);
                let parts = sheet::command_palette(cx);
                let height = parts.field.height.unwrap_or_default();
                let glyph = parts.glyph.text_size.unwrap_or(theme::SIDE_GLYPH);
                div()
                    .part(|| "finder-field".into())
                    .flex()
                    .flex_none()
                    .items_center()
                    .styled_by(&parts.field)
                    // The line under the field comes on top of its height.
                    .h(px(height + theme::LINE_THICKNESS))
                    .border_b(px(theme::LINE_THICKNESS))
                    .border_color(palette.line)
                    .child(
                        Input::new(&field)
                            .aria_label(name.clone())
                            .with_size(Size::Size(px(theme::text_body(cx) / FIELD_TEXT)))
                            .appearance(false)
                            .p_0()
                            .prefix(
                                Icon::new(IconName::Search)
                                    .size(px(glyph))
                                    .text_color(palette.text_secondary),
                            ),
                    )
            })
            .empty(move |_, _, cx| {
                div()
                    .id("finder-nothing")
                    .role(Role::Status)
                    .aria_label(nothing.clone())
                    .flex()
                    .items_center()
                    .styled_by(&sheet::command_palette(cx).nothing)
                    .h(px(line))
                    .text_size(px(theme::text_body(cx)))
                    .text_color(theme::palette(cx).text_secondary)
                    .child(shown(nothing.clone()))
            })
            .items(rows.into_iter().map(|row| item(row, row_height)))
    }
}

fn item(row: FinderRow, height: f32) -> CommandItem {
    let FinderRow {
        name,
        label,
        note,
        keys,
        in_force,
        action,
    } = row;
    // What assistive technology reads of the row.
    let read = [Some(&label), keys.as_ref(), in_force.as_ref()]
        .into_iter()
        .flatten()
        .map(SharedString::as_ref)
        .collect::<Vec<_>>()
        .join(", ");
    let marked = in_force.is_some();
    CommandItem::new()
        .label(read)
        .action(action)
        .child(move |_, cx| {
            let palette = theme::palette(cx);
            let parts = sheet::command_palette(cx);
            let glyph = parts.glyph.text_size.unwrap_or(theme::SIDE_GLYPH);
            let name = name.clone();
            div()
                .part(move || format!("found-{name}"))
                .flex()
                .items_center()
                .w_full()
                .min_w_0()
                .styled_by(&parts.row)
                // Inside the space of the library, which makes up the rest of the row.
                .h(px(height))
                .text_size(px(theme::text_body(cx)))
                .text_color(palette.text_primary)
                .child(fitting(label.clone()))
                .when_some(note.clone(), |row, note| {
                    row.child(fitting(note).text_color(palette.text_secondary))
                })
                .when_some(keys.clone(), |row, keys| {
                    row.child(
                        shown(keys)
                            .ml_auto()
                            .flex_none()
                            .text_size(px(theme::text_small(cx)))
                            .text_color(palette.text_secondary),
                    )
                })
                .when(marked, |row| {
                    row.child(
                        div()
                            .part(|| "found-in-force".into())
                            .ml_auto()
                            .flex_none()
                            .child(Icon::new(IconName::Check).size(px(glyph))),
                    )
                })
        })
}
