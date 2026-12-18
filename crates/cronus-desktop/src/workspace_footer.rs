//! The foot of the side panel of a workspace: its settings, help, and the buttons that say what the
//! workspace is to do, as those of a player do. Nothing happens behind them yet.

use gpui::{
    App, Div, ElementId, Entity, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Role, Stateful, StatefulInteractiveElement as _, Styled as _, Toggled, div,
    px,
};

use crate::icons::icon;
use crate::kit::tip;
use crate::language::{Text, text};
use crate::tab_strip::TabStrip;
use crate::theme;
use crate::workspaces::RunState;

/// The stops of the Tab key of the foot: settings, help, then the three buttons of the player.
pub(crate) const STOPS: usize = 5;

/// The three buttons of the player, in their order.
const PLAYER: [(RunState, &str, &str, Text); 3] = [
    (RunState::Running, "\u{e768}", "run-play", Text::RunProject),
    (
        RunState::Paused,
        "\u{e769}",
        "run-pause",
        Text::PauseProject,
    ),
    (RunState::Stopped, "\u{e71a}", "run-stop", Text::StopProject),
];

/// A button with a symbol and no words, which says what it does when the pointer rests on it.
fn symbol_button(
    id: &'static str,
    symbol: &'static str,
    name: Text,
    focus: &FocusHandle,
    cx: &App,
) -> Stateful<Div> {
    let palette = theme::palette(cx);
    let name = text(cx, name);
    let hover = palette.hover;

    div()
        .id(ElementId::from(id))
        .debug_selector(move || id.into())
        .track_focus(focus)
        .role(Role::Button)
        .aria_label(name)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(theme::FOOT_BUTTON))
        .rounded(px(theme::control_radius(cx)))
        .text_color(palette.text_secondary)
        .hover(move |style| style.bg(hover))
        .focus_visible(move |style| style.bg(hover))
        .tooltip(tip(name, None))
        .child(icon(symbol, theme::SIDE_GLYPH, cx))
}

/// The three buttons that say what the workspace is to do, the one that says what it does marked.
fn player(
    state: RunState,
    tabs: &Entity<TabStrip>,
    focus: &[FocusHandle],
    cx: &App,
) -> impl IntoElement + use<> {
    let palette = theme::palette(cx);
    let gap = theme::LINE_THICKNESS + theme::PLAYER_PADDING;
    let rounding = theme::radius_inside(theme::control_radius(cx), gap, cx);

    let mut group = div()
        .id("project-run")
        .debug_selector(|| "project-run".into())
        .role(Role::RadioGroup)
        .aria_label(text(cx, Text::ProjectRun))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(theme::LIST_GAP))
        .p(px(theme::PLAYER_PADDING))
        .rounded(px(theme::control_radius(cx)))
        .bg(palette.control)
        .border(px(theme::LINE_THICKNESS))
        .border_color(palette.line);
    for ((asked, symbol, id, name), focus) in PLAYER.into_iter().zip(focus) {
        let is_chosen = asked == state;
        let name = text(cx, name);
        let tabs = tabs.clone();
        let button = div()
            .id(ElementId::from(id))
            .debug_selector(move || id.into())
            .track_focus(focus)
            .role(Role::RadioButton)
            .aria_label(name)
            .aria_toggled(if is_chosen {
                Toggled::True
            } else {
                Toggled::False
            })
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .w(px(theme::PLAYER_BUTTON_WIDTH))
            .h(px(theme::PLAYER_BUTTON_HEIGHT))
            .rounded(px(rounding))
            .on_click(move |_, _, cx| {
                tabs.update(cx, |tabs, cx| tabs.set_run_state(asked, cx));
            })
            .tooltip(tip(name, None))
            .child(icon(symbol, theme::STRIP_GLYPH, cx));
        group = group.child(if is_chosen {
            button
                .bg(palette.selected)
                .text_color(palette.text_primary)
                .focus_visible(move |style| style.bg(palette.selected_focus))
        } else {
            button
                .text_color(palette.text_secondary)
                .hover(move |style| style.bg(palette.hover))
                .focus_visible(move |style| style.bg(palette.hover))
        });
    }
    group
}

/// The foot, pinned under the features: a line over it, the settings and help at its left and the
/// player at its right.
pub(crate) fn foot(
    state: RunState,
    tabs: &Entity<TabStrip>,
    focus: &[FocusHandle],
    cx: &App,
) -> impl IntoElement + use<> {
    let palette = theme::palette(cx);
    let [settings, help, rest @ ..] = focus else {
        return div();
    };

    div()
        .debug_selector(|| "project-foot".into())
        .flex()
        .flex_none()
        .items_center()
        .gap(px(theme::LIST_GAP))
        .p(px(theme::SPACE_WIDE))
        .border_t(px(theme::LINE_THICKNESS))
        .border_color(palette.line)
        .child(symbol_button(
            "project-settings",
            "\u{e713}",
            Text::ProjectSettings,
            settings,
            cx,
        ))
        .child(symbol_button(
            "project-help",
            "\u{e897}",
            Text::Help,
            help,
            cx,
        ))
        .child(div().flex_1())
        .child(player(state, tabs, rest, cx))
}
