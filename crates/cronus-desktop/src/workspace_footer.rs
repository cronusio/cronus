//! The foot of the side panel of a workspace: its settings, a menu of help, and the buttons that say
//! what the workspace is to do, as those of a player do. Nothing runs behind the player yet.

use std::rc::Rc;

use cronus_commands::Declaration;
use gpui::{
    Anchor, App, Div, ElementId, Entity, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Role, Stateful, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::commands::{
    HELP_CHECK_UPDATES, HELP_DOCUMENTATION, HELP_REPORT_PROBLEM, HELP_WHATS_NEW, PALETTE_OPEN, Run,
};
use crate::kit::{self, IconName, Offer, tip};
use crate::language::{Text, text, title};
use crate::part::Part as _;
use crate::player::{self, Pressed};
use crate::sheet::{self, StyledBy as _};
use crate::side_panel;
use crate::tab_strip::TabStrip;
use crate::theme;
use crate::workspaces::{RunState, Workspace};

/// The stops of the Tab key of the foot: settings, help, then the two buttons of the player.
pub(crate) const STOPS: usize = 4;

/// A button with a symbol and no words, which says what it does when the pointer rests on it.
#[track_caller]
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
        .part(move || id.into())
        .track_focus(focus)
        .role(Role::Button)
        .aria_label(name)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .styled_by(&sheet::panel(cx).button)
        .rounded(px(theme::control_radius(cx)))
        .text_color(palette.text_secondary)
        // What it opened is open: shaded and lettered as under the pointer.
        .when(active, |button| {
            button.bg(hover).text_color(palette.text_primary)
        })
        .hover(move |style| style.bg(hover).text_color(palette.text_primary))
        .focus_visible(move |style| style.bg(hover))
        // The menu of a button stands where its tip would.
        .when(!active || pressed.is_some(), |button| {
            button.tooltip(tip(name, None))
        })
        .when_some(pressed, |button, pressed| {
            button.on_click(move |_, window, cx| pressed(window, cx))
        })
        .child(side_panel::glyph(symbol, cx))
}

/// What the menu of help offers: every command with its keys, what is written about Cronus, and
/// whether there is a newer one.
const HELP: [&[(Declaration, IconName)]; 3] = [
    &[(PALETTE_OPEN, IconName::SquareTerminal)],
    &[
        (HELP_DOCUMENTATION, IconName::BookOpen),
        (HELP_WHATS_NEW, IconName::FileText),
        (HELP_REPORT_PROBLEM, IconName::Bug),
    ],
    &[(HELP_CHECK_UPDATES, IconName::RefreshCw)],
];

/// The button of help with its menu, which opens upwards.
fn help_button(focus: &FocusHandle, window: &Window, cx: &App) -> impl IntoElement + use<> {
    let groups = HELP.map(|group| {
        let offers = group.iter().map(|(command, icon)| Offer {
            label: title(cx, command.title).to_owned().into(),
            icon: *icon,
            asks: Rc::new(Run::new(command.name)),
        });
        offers.collect()
    });
    let focus = focus.clone();
    kit::menu_button(
        "project-help-menu",
        move |open, cx| {
            let (id, symbol) = ("project-help", "\u{e9ce}");
            symbol_button(id, symbol, Text::Help, &focus, None, open, cx)
                .aria_expanded(open)
                .into_any_element()
        },
        groups.into(),
        Anchor::BottomLeft,
        theme::content_area(window, cx),
    )
}

/// The foot, pinned under the features: a line over it, the settings and help at its start and the
/// player at its end. `workspace` is the one it stands for.
pub(crate) fn foot(
    workspace: Workspace,
    state: RunState,
    tabs: &Entity<TabStrip>,
    focus: &[FocusHandle],
    window: &Window,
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
        .part(|| "project-foot".into())
        .flex()
        .flex_none()
        .items_center()
        .styled_by(&sheet::panel(cx).foot)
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
        .child(help_button(help, window, cx))
        .child(div().flex_1())
        .child(player::player(
            state,
            on_tabs(TabStrip::run_or_pause),
            on_tabs(TabStrip::stop),
            Some([toggle, stop]),
            cx,
        ))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::Ordering;

    use gpui::{
        KeyUpEvent, Keystroke, Modifiers, TestAppContext, VisualTestContext, point, px, size,
    };

    use crate::commands::{self, HELP_WHATS_NEW, Run};
    use crate::interface::{self, Side};
    use crate::kit;
    use crate::language::{self, LanguageChoice};
    use crate::shading::{is_filled, point_at};
    use crate::shell::Shell;
    use crate::shortcuts;
    use crate::theme;
    use crate::updates;
    use crate::updates::tests::Answer;

    fn window(cx: &mut TestAppContext) -> &mut VisualTestContext {
        cx.update(|cx| {
            kit::init(cx);
            commands::start(cx);
            shortcuts::bind(cx);
        });
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));
        window.simulate_resize(size(px(1280.0), px(800.0)));
        window
    }

    fn click(window: &mut VisualTestContext, part: &'static str) {
        let bounds = window.debug_bounds(part).unwrap();
        window.simulate_click(bounds.center(), Modifiers::default());
        window.run_until_parked();
    }

    fn is_open(window: &mut VisualTestContext) -> bool {
        window.update(|_, cx| kit::is_menu_open(cx))
    }

    #[gpui::test]
    fn the_entries_of_help_open_the_pages_of_the_project(cx: &mut TestAppContext) {
        let window = window(cx);
        for (entry, page) in [
            ("entry:Documentation", "https://cronusio.github.io/cronus/"),
            (
                "entry:What's New",
                "https://github.com/cronusio/cronus/blob/master/CHANGELOG.md",
            ),
            (
                "entry:Report a Problem...",
                "https://github.com/cronusio/cronus/issues/new/choose",
            ),
        ] {
            click(window, "project-help");
            assert!(is_open(window));
            click(window, entry);
            assert!(!is_open(window), "{entry}");
            assert_eq!(window.cx.opened_url().as_deref(), Some(page), "{entry}");
        }
    }

    #[gpui::test]
    fn the_first_entry_of_help_opens_the_list_of_the_commands(cx: &mut TestAppContext) {
        let window = window(cx);
        click(window, "project-help");
        // The keys that open it stand in the entry, so that they are learnt here.
        click(window, "entry:Command Palette");

        assert!(!is_open(window));
        assert!(window.debug_bounds("command-palette").is_some());
    }

    #[gpui::test]
    fn the_check_for_a_newer_release_is_seen_over_the_status_bar(cx: &mut TestAppContext) {
        let answer = Arc::new(Answer::release("v0.2.0"));
        let source = Arc::clone(&answer);
        cx.update(|cx| updates::start(cx, source));
        let window = window(cx);
        click(window, "project-help");
        assert_eq!(answer.asked.load(Ordering::SeqCst), 0);

        click(window, "entry:Check for Updates");

        assert_eq!(answer.asked.load(Ordering::SeqCst), 1);
        assert!(
            window
                .debug_bounds("status:Version available: 0.2.0")
                .is_some()
        );
        // The keyboard is in the panel.
        window.simulate_keystrokes("escape");
        assert!(window.debug_bounds("version-panel").is_none());
    }

    #[gpui::test]
    fn the_menu_of_help_is_opened_and_left_by_the_keyboard(cx: &mut TestAppContext) {
        let window = window(cx);
        click(window, "project-help");
        window.simulate_keystrokes("escape");
        assert!(!is_open(window));

        // The keyboard is back on the button.
        window.simulate_keystrokes("enter");
        window.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse("enter").unwrap(),
        });
        assert!(is_open(window));
        window.simulate_keystrokes("down down enter");
        assert!(!is_open(window));
        assert_eq!(
            window.cx.opened_url().as_deref(),
            Some("https://cronusio.github.io/cronus/")
        );
    }

    #[gpui::test]
    fn the_button_of_help_stays_shaded_while_its_menu_is_open(cx: &mut TestAppContext) {
        let window = window(cx);
        let hover = window.update(|_, cx| theme::palette(cx).hover);
        let away = point(px(640.0), px(300.0));

        click(window, "project-help");
        point_at(window, away);
        assert!(is_filled(window, "project-help", hover));

        // A second press on it closes the menu.
        click(window, "project-help");
        assert!(!is_open(window));
        point_at(window, away);
        assert!(!is_filled(window, "project-help", hover));
    }

    #[gpui::test]
    fn the_menu_of_help_stays_inside_the_content_area(cx: &mut TestAppContext) {
        let window = window(cx);
        window.simulate_resize(size(px(640.0), px(400.0)));
        for side in [Side::Left, Side::Right] {
            window.update(|_, cx| interface::place_panel(cx, side));
            window.run_until_parked();
            let content = window.debug_bounds("content").unwrap();
            click(window, "project-help");
            let [first, last] = ["entry:Command Palette", "entry:Check for Updates"]
                .map(|entry| window.debug_bounds(entry).unwrap());
            let button = window.debug_bounds("project-help").unwrap();
            assert!(first.top() > content.top() && last.bottom() < button.top());
            assert!(first.left() > content.left() && first.right() < content.right());
            window.simulate_keystrokes("escape");
        }
    }

    #[gpui::test]
    fn a_command_of_help_is_asked_for_by_name_in_either_language(cx: &mut TestAppContext) {
        let window = window(cx);
        window.dispatch_action(Run::new(HELP_WHATS_NEW.name));
        assert!(window.cx.opened_url().is_some());

        window.update(|_, cx| language::choose(cx, LanguageChoice::Russian));
        click(window, "project-help");
        for entry in [
            "entry:Документация",
            "entry:Что нового",
            "entry:Проверить обновления",
        ] {
            assert!(window.debug_bounds(entry).is_some(), "{entry}");
        }
    }
}
