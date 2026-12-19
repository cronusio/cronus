//! The foot of the side panel of a workspace: its settings, help, and the buttons that say what the
//! workspace is to do, as those of a player do. Nothing runs behind the player yet.

use std::rc::Rc;

use gpui::{
    App, Div, ElementId, Entity, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Role, Stateful, StatefulInteractiveElement as _, Styled as _, div,
    prelude::FluentBuilder as _, px,
};

use crate::icons::icon;
use crate::kit::tip;
use crate::language::{Text, text};
use crate::player::{self, Pressed};
use crate::tab_strip::TabStrip;
use crate::theme;
use crate::workspaces::{RunState, Workspace};

/// The stops of the Tab key of the foot: settings, help, then the two buttons of the player.
pub(crate) const STOPS: usize = 4;

/// A button with a symbol and no words, which says what it does when the pointer rests on it.
fn symbol_button(
    id: &'static str,
    symbol: &'static str,
    name: Text,
    focus: &FocusHandle,
    pressed: Option<Pressed>,
    active: bool,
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
        // What it opened is open: shaded and lettered as under the pointer.
        .when(active, |button| {
            button.bg(hover).text_color(palette.text_primary)
        })
        .hover(move |style| style.bg(hover).text_color(palette.text_primary))
        .focus_visible(move |style| style.bg(hover))
        .tooltip(tip(name, None))
        .when_some(pressed, |button, pressed| {
            button.on_click(move |_, window, cx| pressed(window, cx))
        })
        .child(icon(symbol, theme::SIDE_GLYPH, cx))
}

/// The foot, pinned under the features: a line over it, the settings and help at its start and the
/// player at its end. `workspace` is the one it stands for.
pub(crate) fn foot(
    workspace: Workspace,
    state: RunState,
    tabs: &Entity<TabStrip>,
    focus: &[FocusHandle],
    cx: &App,
) -> impl IntoElement + use<> {
    let palette = theme::palette(cx);
    let settings_open = tabs.read(cx).workspaces().settings_open(workspace);
    let [settings, help, toggle, stop] = focus else {
        return div();
    };
    let on_tabs = |act: fn(&mut TabStrip, Workspace, &mut gpui::Context<TabStrip>)| -> Pressed {
        let tabs = tabs.clone();
        Rc::new(move |_, cx| {
            tabs.update(cx, |tabs, cx| act(tabs, workspace, cx));
        })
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
            // With them open the same button takes them away.
            Some(on_tabs(|tabs, workspace, cx| {
                let open = tabs.workspaces().settings_open(workspace);
                tabs.set_settings_open(workspace, !open, cx);
            })),
            settings_open,
            cx,
        ))
        .child(symbol_button(
            "project-help",
            "\u{e9ce}",
            Text::Help,
            help,
            None,
            false,
            cx,
        ))
        .child(div().flex_1())
        .child(player::player(
            state,
            on_tabs(TabStrip::run_or_pause),
            on_tabs(TabStrip::stop),
            Some([toggle, stop]),
            cx,
        ))
}
