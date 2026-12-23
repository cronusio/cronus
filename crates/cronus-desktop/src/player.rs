//! The two buttons that say what a workspace is to do, as those of a player do: one that runs and
//! pauses, whose symbol is that of what the next press does, and one that stops for good. Nothing
//! runs yet, so they only say what the person asked for. They stand in the foot of the side panel;
//! the menu of a tab has the same two as entries with words.

use std::rc::Rc;

use gpui::{
    App, Div, ElementId, FocusHandle, InteractiveElement as _, ParentElement as _, Role, Stateful,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

use crate::icons::icon;
use crate::kit::tip;
use crate::language::{Text, text};
use crate::part::Part as _;
use crate::sheet::{self, StyledBy as _};
use crate::theme;
use crate::workspaces::RunState;

/// What pressing a button does.
pub(crate) type Pressed = Rc<dyn Fn(&mut Window, &mut App)>;

/// The symbol and the name of the button that runs and pauses, for the state of the workspace.
fn run_or_pause(state: RunState) -> (&'static str, Text) {
    match state {
        RunState::Stopped => ("\u{e768}", Text::RunProject),
        RunState::Running => ("\u{e769}", Text::PauseProject),
        RunState::Paused => ("\u{e768}", Text::ResumeProject),
    }
}

/// One button of the group. Tests find it by `id`. A button that is off is dimmed and does nothing.
fn button(
    id: &'static str,
    symbol: &'static str,
    name: Text,
    is_on: bool,
    focus: Option<&FocusHandle>,
    pressed: Pressed,
    cx: &App,
) -> Stateful<Div> {
    let palette = theme::palette(cx);
    let name = text(cx, name);
    let parts = sheet::panel(cx);
    let inset = theme::LINE_THICKNESS + parts.player.padding.top.unwrap_or_default();
    let rounding = theme::radius_inside(theme::control_radius(cx), inset, cx);
    let hover = palette.hover;

    let button = div()
        .id(ElementId::from(id))
        .part(move || id.into())
        .role(Role::Button)
        .aria_label(name)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .styled_by(&parts.player_button)
        .rounded(px(rounding))
        .tooltip(tip(name, None))
        .child(icon(symbol, theme::STRIP_GLYPH, cx));
    // An off button leaves the keyboard alone, and its focus handle is not asked to stand in the
    // order of the keys.
    let button = match focus {
        Some(focus) => button.track_focus(&focus.clone().tab_stop(is_on)),
        None => button,
    };
    if is_on {
        button
            .text_color(palette.text_secondary)
            .hover(move |style| style.bg(hover).text_color(palette.text_primary))
            .focus_visible(move |style| style.bg(hover))
            .on_click(move |_, window, cx| pressed(window, cx))
    } else {
        button.text_color(palette.text_faint).opacity(0.5)
    }
}

/// The group, in a frame with the shade of a control. Tests find it, and its buttons, by
/// `project-run`, `run-toggle` and `run-stop`.
pub(crate) fn player(
    state: RunState,
    run_or_pause_pressed: Pressed,
    stop_pressed: Pressed,
    focus: Option<[&FocusHandle; 2]>,
    cx: &App,
) -> Stateful<Div> {
    let palette = theme::palette(cx);
    let (symbol, name) = run_or_pause(state);
    let group = "project-run";
    let [toggle_focus, stop_focus] = match focus {
        Some([toggle, stop]) => [Some(toggle), Some(stop)],
        None => [None, None],
    };

    div()
        .id(ElementId::from(group))
        .part(move || group.into())
        .role(Role::Group)
        .aria_label(text(cx, Text::ProjectRun))
        .flex()
        .flex_none()
        .items_center()
        .styled_by(&sheet::panel(cx).player)
        .rounded(px(theme::control_radius(cx)))
        .bg(palette.control)
        .border(px(theme::LINE_THICKNESS))
        .border_color(palette.line)
        .child(button(
            "run-toggle",
            symbol,
            name,
            true,
            toggle_focus,
            run_or_pause_pressed,
            cx,
        ))
        .child(button(
            "run-stop",
            "\u{e71a}",
            Text::StopProject,
            state.can_stop(),
            stop_focus,
            stop_pressed,
            cx,
        ))
}
