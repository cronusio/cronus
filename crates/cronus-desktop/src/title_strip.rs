//! The title strip the window draws for itself in place of the system's.
//!
//! Windows is told which parts are the minimize, maximize and close buttons and which part drags
//! the window, so they behave as the system's own do, snapping included.

use gpui::{
    AnyElement, App, Div, Entity, FocusHandle, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, Stateful, StatefulInteractiveElement as _, Styled as _,
    Window, WindowControlArea, div, prelude::FluentBuilder as _, px,
};

use crate::commands::{Run, SETTINGS_OPEN, WORKSPACE_BACK, WORKSPACE_FORWARD};
use crate::icons::icon;
use crate::kit::tip;
use crate::language::{Text, text, title};
use crate::main_menu::MainMenu;
use crate::part::Part as _;
use crate::settings_page::CloseSettings;
use crate::sheet::{self, StyledBy as _};
use crate::theme;
use crate::workspaces::Way;

#[derive(Clone, Copy)]
enum WindowButton {
    Minimize,
    Maximize,
    Restore,
    Close,
}

impl WindowButton {
    /// The name of the element, the same in every language; tests find the button by it.
    fn name(self) -> &'static str {
        match self {
            Self::Minimize => "Minimize",
            Self::Maximize => "Maximize",
            Self::Restore => "Restore",
            Self::Close => "Close",
        }
    }

    /// What assistive technology reads.
    fn label(self) -> Text {
        match self {
            Self::Minimize => Text::Minimize,
            Self::Maximize => Text::Maximize,
            Self::Restore => Text::Restore,
            Self::Close => Text::Close,
        }
    }

    /// The symbol of the button in the Windows icon fonts.
    fn glyph(self) -> &'static str {
        match self {
            Self::Minimize => "\u{e921}",
            Self::Maximize => "\u{e922}",
            Self::Restore => "\u{e923}",
            Self::Close => "\u{e8bb}",
        }
    }

    fn area(self) -> WindowControlArea {
        match self {
            Self::Minimize => WindowControlArea::Min,
            Self::Maximize | Self::Restore => WindowControlArea::Max,
            Self::Close => WindowControlArea::Close,
        }
    }

    fn element(self, cx: &App) -> impl IntoElement {
        let palette = theme::palette(cx);
        let part = sheet::title_strip(cx).window_button;
        let (under_pointer, glyph_over) = match self {
            Self::Close => (palette.danger, palette.on_danger),
            _ => (palette.hover, palette.text_primary),
        };

        div()
            .id(self.name())
            .part(move || self.name().into())
            .role(Role::Button)
            .aria_label(text(cx, self.label()))
            .tooltip(tip(text(cx, self.label()), None))
            .window_control_area(self.area())
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .w(px(theme::title_strip_height(cx)))
            .h_full()
            .styled_by(&part)
            .text_color(palette.text_primary)
            .hover(move |style| style.bg(under_pointer).text_color(glyph_over))
            .child(icon(
                self.glyph(),
                part.text_size.unwrap_or(theme::STRIP_GLYPH),
                cx,
            ))
    }
}

/// The mark of the product: a light letter on a dark rounded square, as far from the edges of the
/// window as from the bottom of the strip. It drags the window like the empty part of the strip.
fn logo(cx: &App) -> impl IntoElement {
    div()
        .part(|| "logo".into())
        .window_control_area(WindowControlArea::Drag)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .w(px(theme::title_strip_height(cx)))
        .h_full()
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(theme::control_radius(cx)))
                .bg(theme::logo_ground())
                .text_size(px(theme::text_small(cx)))
                .styled_by(&sheet::title_strip(cx).logo)
                .font_weight(FontWeight::BOLD)
                .text_color(theme::logo_letter())
                .child("C"),
        )
}

/// One of the two buttons that go through the visited workspaces.
pub(crate) struct Step {
    pub(crate) way: Way,
    pub(crate) focus: FocusHandle,
    /// Whether there is anywhere to go. Without it the button is dimmed and does nothing.
    pub(crate) leads: bool,
}

impl Step {
    fn element(self, cx: &App) -> impl IntoElement + use<> {
        let (found_by, command, glyph) = match self.way {
            Way::Back => ("Back", WORKSPACE_BACK, "\u{e72b}"),
            Way::Forward => ("Forward", WORKSPACE_FORWARD, "\u{e72a}"),
        };
        let (name, run) = (title(cx, command.title), Run::new(command.name));
        let palette = theme::palette(cx);
        let part = sheet::title_strip(cx).button;
        let hover = palette.hover;
        let mut dimmed = palette.text_secondary;
        dimmed.a = 0.4;

        div()
            .id(found_by)
            .part(move || found_by.into())
            // It keeps the keyboard when the last step is made, so that the next Tab goes on from
            // here, and is no stop of its own then.
            .track_focus(&self.focus.tab_index(0).tab_stop(self.leads))
            .role(Role::Button)
            .aria_label(name)
            .tooltip(tip(name, Some(&run)))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .w(px(theme::title_strip_height(cx)))
            .h_full()
            .styled_by(&part)
            .map(|button| {
                if self.leads {
                    button
                        .text_color(palette.text_primary)
                        .hover(move |style| style.bg(hover))
                        .focus_visible(move |style| style.bg(hover))
                        .on_click(move |_, window, cx| {
                            window.dispatch_action(Box::new(run.clone()), cx);
                        })
                } else {
                    button
                        .text_color(dimmed)
                        .aria_description(text(cx, Text::NowhereToGo))
                }
            })
            .child(icon(
                glyph,
                part.text_size.unwrap_or(theme::STRIP_GLYPH),
                cx,
            ))
    }
}

/// A button of the strip with a symbol, shaded as under the pointer while what it opened is `open`.
#[track_caller]
pub(crate) fn strip_button(
    id: &'static str,
    symbol: &'static str,
    name: &'static str,
    focus: &FocusHandle,
    open: bool,
    cx: &App,
) -> Stateful<Div> {
    let palette = theme::palette(cx);
    let part = sheet::title_strip(cx).button;
    let hover = palette.hover;

    div()
        .id(id)
        .part(move || id.into())
        .track_focus(focus)
        .role(Role::Button)
        .aria_label(name)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .w(px(theme::title_strip_height(cx)))
        .h_full()
        .styled_by(&part)
        .text_color(palette.text_primary)
        .aria_expanded(open)
        .when(open, |button| button.bg(hover))
        .hover(move |style| style.bg(hover))
        .focus_visible(move |style| style.bg(hover))
        .child(icon(
            symbol,
            part.text_size.unwrap_or(theme::STRIP_GLYPH),
            cx,
        ))
}

/// The button of the settings, a gear: pressing it asks for the command that opens them, as the
/// entry of the main menu does, and pressing it with them open takes them away.
fn settings_button(focus: &FocusHandle, open: bool, cx: &App) -> impl IntoElement {
    let name = title(cx, SETTINGS_OPEN.title);
    strip_button("settings-button", "\u{e713}", name, focus, open, cx)
        .tooltip(tip(name, None))
        .on_click(move |_, window, cx| {
            if open {
                window.dispatch_action(Box::new(CloseSettings), cx);
            } else {
                window.dispatch_action(Box::new(Run::new(SETTINGS_OPEN.name)), cx);
            }
        })
}

/// The strip along the top edge of the window, the same in every state of it.
#[derive(IntoElement)]
pub(crate) struct TitleStrip {
    menu: Entity<MainMenu>,
    steps: Vec<Step>,
    tools: Vec<AnyElement>,
    settings: FocusHandle,
    settings_open: bool,
}

impl TitleStrip {
    /// `steps` are the buttons after the menu and `tools` those before the gear, `settings` is the
    /// focus of the gear, which the window keeps, and `settings_open` whether the settings of the
    /// application are open.
    pub(crate) fn new(
        menu: Entity<MainMenu>,
        steps: Vec<Step>,
        tools: Vec<AnyElement>,
        settings: FocusHandle,
        settings_open: bool,
    ) -> Self {
        Self {
            menu,
            steps,
            tools,
            settings,
            settings_open,
        }
    }
}

impl RenderOnce for TitleStrip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let middle = if window.is_maximized() {
            WindowButton::Restore
        } else {
            WindowButton::Maximize
        };

        div()
            .part(|| "title-strip".into())
            .flex()
            .flex_none()
            .w_full()
            .h(px(theme::title_strip_height(cx)))
            .child(logo(cx))
            .child(self.menu)
            .children(self.steps.into_iter().map(|step| step.element(cx)))
            .child(
                div()
                    .part(|| "title-drag".into())
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            .children(self.tools)
            .child(settings_button(&self.settings, self.settings_open, cx))
            .child(WindowButton::Minimize.element(cx))
            .child(middle.element(cx))
            .child(WindowButton::Close.element(cx))
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        Bounds, KeyUpEvent, Keystroke, Modifiers, MouseButton, NavigationDirection, TestAppContext,
        VisualTestContext, point, px, size,
    };

    use crate::commands::{self, Run, SETTINGS_OPEN};
    use crate::shading::{is_filled, point_at};
    use crate::shell::Shell;
    use crate::shortcuts;
    use crate::{sheet, theme};

    fn window(cx: &mut TestAppContext) -> &mut VisualTestContext {
        cx.update(|cx| {
            crate::kit::init(cx);
            commands::start(cx);
        });
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));
        window.simulate_resize(size(px(640.0), px(400.0)));
        window
    }

    fn shown(window: &mut VisualTestContext, part: &'static str) -> bool {
        window.debug_bounds(part).is_some()
    }

    #[gpui::test]
    fn the_strip_holds_its_parts_in_order_and_the_rest_drags(cx: &mut TestAppContext) {
        let window = window(cx);

        let (high, parts) =
            window.update(|_, cx| (theme::title_strip_height(cx), sheet::title_strip(cx)));
        let button = parts.button.width.unwrap_or(high);
        let caption = parts.window_button.width.unwrap_or(high);
        let at = |left: f32, width: f32| {
            Some(Bounds::new(
                point(px(left), px(0.0)),
                size(px(width), px(high)),
            ))
        };

        assert_eq!(window.debug_bounds("title-strip"), at(0.0, 640.0));
        // The place of the logo is square, as high as the strip; the buttons after it follow.
        assert_eq!(window.debug_bounds("logo"), at(0.0, high));
        assert_eq!(window.debug_bounds("menu-button"), at(high, button));
        assert_eq!(window.debug_bounds("Back"), at(high + button, button));
        assert_eq!(
            window.debug_bounds("Forward"),
            at(high + 2.0 * button, button)
        );
        // The gear stands before the three buttons of the window.
        let gear = 640.0 - 3.0 * caption - button;
        // A development build has one tool of its own before the gear.
        let tools = if cfg!(feature = "devtools") {
            button
        } else {
            0.0
        };
        let drag = high + 3.0 * button;
        assert_eq!(
            window.debug_bounds("title-drag"),
            at(drag, gear - tools - drag)
        );
        assert_eq!(window.debug_bounds("settings-button"), at(gear, button));
        for (name, from_the_end) in [("Minimize", 3.0), ("Maximize", 2.0), ("Close", 1.0)] {
            assert_eq!(
                window.debug_bounds(name),
                at(640.0 - from_the_end * caption, caption),
                "{name}"
            );
        }
    }

    /// The window with two projects opened one after the other, the second shown.
    fn window_with_projects(cx: &mut TestAppContext) -> &mut VisualTestContext {
        let window = window(cx);
        window.update(|_, cx| shortcuts::bind(cx));
        for folder in ["c:/work/one", "c:/work/two"] {
            window.simulate_keystrokes("ctrl-o");
            window.simulate_path_prompt_response(|_| Some(vec![folder.into()]));
            window.run_until_parked();
        }
        window
    }

    /// Whether the workspace of this name is the shown one: the head of its panel says so.
    fn at(window: &mut VisualTestContext, workspace: &str) -> bool {
        let line = match workspace {
            "one" => "text:c:/work/one",
            "two" => "text:c:/work/two",
            _ => "text:System project",
        };
        shown(window, line)
    }

    fn click(window: &mut VisualTestContext, part: &'static str) {
        let part = window.debug_bounds(part).unwrap().center();
        window.simulate_click(part, Modifiers::default());
        window.run_until_parked();
    }

    /// Whether a button is shaded under the pointer, as one that does something is.
    fn answers(window: &mut VisualTestContext, part: &'static str) -> bool {
        let hover = window.update(|_, cx| theme::palette(cx).hover);
        let over = window.debug_bounds(part).unwrap().center();
        point_at(window, over);
        let answers = is_filled(window, part, hover);
        point_at(window, point(px(300.0), px(200.0)));
        answers
    }

    #[gpui::test]
    fn the_buttons_go_through_the_visited_tabs_and_are_dimmed_at_the_ends(cx: &mut TestAppContext) {
        let window = window_with_projects(cx);
        assert!(at(window, "two"));
        assert!(answers(window, "Back") && !answers(window, "Forward"));

        click(window, "Back");
        assert!(at(window, "one"));
        assert!(answers(window, "Back") && answers(window, "Forward"));
        click(window, "Back");
        assert!(at(window, "home"));
        assert!(!answers(window, "Back") && answers(window, "Forward"));
        // At the end a press changes nothing.
        click(window, "Back");
        assert!(at(window, "home"));

        click(window, "Forward");
        click(window, "Forward");
        assert!(at(window, "two"));
        assert!(!answers(window, "Forward"));

        // A press on a tab ends the way forward.
        click(window, "Back");
        click(window, "tab-pinned");
        assert!(answers(window, "Back") && !answers(window, "Forward"));
    }

    #[gpui::test]
    fn the_keys_and_the_side_buttons_of_a_mouse_go_the_same_way(cx: &mut TestAppContext) {
        let window = window_with_projects(cx);

        window.simulate_keystrokes("alt-left");
        assert!(at(window, "one"));
        window.simulate_keystrokes("alt-right");
        assert!(at(window, "two"));

        let anywhere = point(px(400.0), px(250.0));
        for (way, workspace) in [
            (NavigationDirection::Back, "one"),
            (NavigationDirection::Forward, "two"),
        ] {
            window.simulate_mouse_down(anywhere, MouseButton::Navigate(way), Modifiers::default());
            window.simulate_mouse_up(anywhere, MouseButton::Navigate(way), Modifiers::default());
            window.run_until_parked();
            assert!(at(window, workspace), "{way:?}");
        }
    }

    #[gpui::test]
    fn back_leaves_the_settings_for_the_tab_they_lie_over(cx: &mut TestAppContext) {
        let window = window_with_projects(cx);
        click(window, "Back");
        window.dispatch_action(Run::new(SETTINGS_OPEN.name));
        assert!(shown(window, "settings-page"));
        assert!(answers(window, "Back") && !answers(window, "Forward"));

        // There is no way forward from here.
        window.simulate_keystrokes("alt-right");
        assert!(shown(window, "settings-page"));
        window.simulate_keystrokes("alt-left");
        assert!(!shown(window, "settings-page"));
        assert!(at(window, "one"));
        assert!(answers(window, "Forward"));
    }

    #[gpui::test]
    fn the_keys_close_an_open_menu_on_the_way(cx: &mut TestAppContext) {
        let window = window_with_projects(cx);

        click(window, "menu-button");
        assert!(shown(window, "menu-panel"));
        window.simulate_keystrokes("alt-left");
        assert!(!shown(window, "menu-panel"));
        assert!(at(window, "one"));
    }

    #[gpui::test]
    fn the_tab_key_stops_on_the_buttons_only_while_they_lead_somewhere(cx: &mut TestAppContext) {
        let window = window_with_projects(cx);
        let press = |window: &mut VisualTestContext| {
            window.simulate_keystrokes("enter");
            window.simulate_event(KeyUpEvent {
                keystroke: Keystroke::parse("enter").unwrap(),
            });
            window.run_until_parked();
        };

        // After the menu comes back; two steps lead home, where it is dimmed.
        window.simulate_keystrokes("tab tab");
        press(window);
        press(window);
        assert!(at(window, "home"));
        press(window);
        assert!(at(window, "home"));
        // The keyboard was not lost: the next stop is forward.
        window.simulate_keystrokes("tab");
        press(window);
        assert!(at(window, "one"));
    }

    #[gpui::test]
    fn the_gear_opens_the_settings_and_pressing_it_again_closes_them(cx: &mut TestAppContext) {
        let window = window(cx);
        assert!(!shown(window, "settings-page"));

        let gear = window.debug_bounds("settings-button").unwrap().center();
        window.simulate_click(gear, Modifiers::default());
        assert!(shown(window, "settings-page"));
        // The strip stays in sight over the settings, the gear with it.
        assert!(shown(window, "settings-button"));

        window.simulate_click(gear, Modifiers::default());
        assert!(!shown(window, "settings-page"));
        assert!(shown(window, "settings-button"));

        // And it opens them once more.
        window.simulate_click(gear, Modifiers::default());
        assert!(shown(window, "settings-page"));
    }

    #[gpui::test]
    fn the_gear_stays_shaded_while_the_settings_are_open(cx: &mut TestAppContext) {
        let window = window(cx);
        let hover = window.update(|_, cx| theme::palette(cx).hover);
        let away = point(px(300.0), px(200.0));

        point_at(window, away);
        assert!(!is_filled(window, "settings-button", hover));

        let gear = window.debug_bounds("settings-button").unwrap().center();
        window.simulate_click(gear, Modifiers::default());
        point_at(window, away);
        assert!(shown(window, "settings-page"));
        assert!(is_filled(window, "settings-button", hover));

        // Leaving the settings by any way takes the shade away.
        window.simulate_keystrokes("escape");
        point_at(window, away);
        assert!(!shown(window, "settings-page"));
        assert!(!is_filled(window, "settings-button", hover));
    }

    #[gpui::test]
    fn the_gear_is_reached_by_the_tab_key_after_the_menu_and_opens_the_settings(
        cx: &mut TestAppContext,
    ) {
        let window = window(cx);

        // The first stop is the button of the menu, the second the gear.
        window.simulate_keystrokes("tab tab");
        window.simulate_keystrokes("enter");
        // A focused button is pressed when the key comes back up.
        window.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse("enter").unwrap(),
        });

        assert!(shown(window, "settings-page"));
        assert!(!shown(window, "menu-panel"));
    }
}
