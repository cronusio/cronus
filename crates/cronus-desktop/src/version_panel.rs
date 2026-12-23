//! The version at the right end of the status bar and the panel it opens above itself.

use gpui::{
    AppContext as _, Context, FocusHandle, FontWeight, InteractiveElement as _, IntoElement,
    KeyDownEvent, MouseButton, ParentElement as _, Render, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, anchored, deferred, div, point,
    prelude::FluentBuilder as _, px,
};

use crate::kit;
use crate::language::{Text, shown, text};
use crate::part::Part as _;
use crate::sheet::{self, StyledBy as _};
use crate::theme;
use crate::updates::{self, Outcome};

/// Where the check for a newer release stands.
#[derive(Clone, Debug, PartialEq, Eq)]
enum State {
    NotChecked,
    Checking,
    Done(Outcome),
}

pub(crate) struct VersionPanel {
    version: SharedString,
    open: bool,
    state: State,
    item: FocusHandle,
    check: FocusHandle,
    notes: FocusHandle,
    layer: FocusHandle,
}

impl VersionPanel {
    pub(crate) fn new(version: SharedString, cx: &mut Context<Self>) -> Self {
        Self {
            version,
            open: false,
            state: State::NotChecked,
            item: cx.focus_handle().tab_index(3).tab_stop(true),
            check: cx.focus_handle(),
            notes: cx.focus_handle(),
            layer: cx.focus_handle(),
        }
    }

    fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open = true;
        window.focus(&self.check, cx);
        cx.notify();
    }

    /// Opens the panel and looks for a newer release.
    pub(crate) fn open_and_look(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open(window, cx);
        self.look(cx);
    }

    /// Leaves the panel if it is open.
    pub(crate) fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open {
            self.open = false;
            window.focus(&self.item, cx);
            cx.notify();
        }
    }

    /// Asks for the newest release away from the interface, and shows the answer when it comes.
    fn look(&mut self, cx: &mut Context<Self>) {
        if self.state == State::Checking {
            return;
        }
        let Some(source) = updates::source(cx) else {
            self.state = State::Done(Outcome::Failed);
            cx.notify();
            return;
        };
        self.state = State::Checking;
        cx.notify();

        let running = self.version.clone();
        let answer = cx.background_spawn(async move { updates::check(&*source, &running) });
        cx.spawn(async move |panel, cx| {
            let outcome = answer.await;
            // The window may be gone by now; then nobody waits for the answer.
            let _ = panel.update(cx, |panel, cx| {
                panel.state = State::Done(outcome);
                cx.notify();
            });
        })
        .detach();
    }

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "escape" => self.close(window, cx),
            // Tab stays inside the open panel: between the button and the link, when there is one.
            "tab" => {
                let link = matches!(self.state, State::Done(Outcome::Newer { .. }));
                let next = if link && self.check.is_focused(window) {
                    &self.notes
                } else {
                    &self.check
                };
                window.focus(next, cx);
            }
            _ => {}
        }
        cx.stop_propagation();
    }

    /// The line that says where the check stands.
    fn status(&self, cx: &Context<Self>) -> String {
        match &self.state {
            State::NotChecked => text(cx, Text::NotChecked).into(),
            State::Checking => text(cx, Text::Checking).into(),
            State::Done(Outcome::UpToDate) => text(cx, Text::UpToDate).into(),
            State::Done(Outcome::Newer { version, .. }) => {
                format!("{} {version}", text(cx, Text::NewerAvailable))
            }
            State::Done(Outcome::NoRelease) => text(cx, Text::NoRelease).into(),
            State::Done(Outcome::Failed) => text(cx, Text::CheckFailed).into(),
        }
    }

    fn check_button(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let palette = theme::palette(cx);
        let hover = palette.hover;
        let available = self.state != State::Checking;
        let name = text(cx, Text::CheckNow);

        let button = div()
            .id("check-for-updates")
            .part(|| "check-for-updates".into())
            .track_focus(&self.check)
            .role(Role::Button)
            .aria_label(name)
            .flex()
            .justify_center()
            .items_center()
            .h(px(theme::MENU_ENTRY_HEIGHT))
            .styled_by(&sheet::status_bar(cx).check)
            .rounded(px(theme::control_radius(cx)))
            .bg(palette.control)
            .border(px(theme::LINE_THICKNESS))
            .border_color(palette.line)
            .focus_visible(move |style| style.border_color(palette.text_secondary))
            .child(shown(name));
        if available {
            button
                .hover(move |style| style.bg(hover))
                .on_click(cx.listener(|panel, _, _, cx| panel.look(cx)))
        } else {
            button.text_color(palette.text_secondary)
        }
    }

    fn notes_link(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let State::Done(Outcome::Newer { page, .. }) = &self.state else {
            return None;
        };
        let palette = theme::palette(cx);
        let page = page.clone();
        let name = text(cx, Text::ReleaseNotes);

        Some(
            div()
                .id("release-notes")
                .part(|| "release-notes".into())
                .track_focus(&self.notes)
                .role(Role::Link)
                .aria_label(name)
                .flex()
                .underline()
                .border(px(theme::LINE_THICKNESS))
                .border_color(gpui::transparent_black())
                .focus_visible(move |style| style.border_color(palette.text_secondary))
                .on_click(move |_, _, cx| cx.open_url(&page))
                .child(shown(name)),
        )
    }

    fn panel(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let palette = theme::palette(cx);
        let parts = sheet::status_bar(cx);

        div()
            .id("version-panel")
            .part(|| "version-panel".into())
            .role(Role::Dialog)
            .aria_label(text(cx, Text::VersionDetails))
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .absolute()
            .right_0()
            .bottom(px(theme::status_bar_height(cx)))
            .flex()
            .flex_col()
            .styled_by(&parts.panel)
            .rounded(px(theme::block_radius(cx)))
            .border(px(theme::LINE_THICKNESS))
            .border_color(palette.line)
            .bg(palette.popup)
            .text_size(px(theme::text_small(cx)))
            .text_color(palette.text_primary)
            .child(div().font_weight(FontWeight::SEMIBOLD).child("Cronus"))
            .child(div().text_color(palette.text_secondary).child(format!(
                "{} {}",
                text(cx, Text::Version),
                self.version
            )))
            .child({
                let status = self.status(cx);
                let named = status.clone();
                div()
                    .id("check-status")
                    .part(move || format!("status:{named}"))
                    .role(Role::Status)
                    .aria_label(status.clone())
                    .styled_by(&parts.state)
                    .child(status)
            })
            .children(self.notes_link(cx))
            .child(self.check_button(cx))
    }

    /// The panel and, under it, a layer over the whole window that closes it on a press elsewhere.
    fn layer(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let size = window.viewport_size();

        deferred(
            anchored().position(point(px(0.0), px(0.0))).child(
                div()
                    .track_focus(&self.layer)
                    .on_key_down(cx.listener(Self::key_down))
                    .occlude()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|panel, _, window, cx| panel.close(window, cx)),
                    )
                    .w(size.width)
                    .h(size.height)
                    .child(self.panel(cx)),
            ),
        )
        .with_priority(1)
    }
}

impl Render for VersionPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let hover = theme::palette(cx).hover;
        let layer = self.open.then(|| self.layer(window, cx));

        div()
            .flex()
            .min_w_0()
            .h_full()
            .child(
                div()
                    .id("version-item")
                    .part(|| "version-item".into())
                    .track_focus(&self.item)
                    .role(Role::Button)
                    .aria_label(format!(
                        "{} {}",
                        text(cx, Text::VersionDetails),
                        self.version
                    ))
                    .aria_expanded(self.open)
                    .flex()
                    .items_center()
                    .min_w_0()
                    .h_full()
                    // The text stands as far from the sides of the item as from its top and bottom.
                    .px(px(theme::even_padding(
                        theme::status_bar_height(cx),
                        theme::text_status(cx),
                    )))
                    .styled_by(&sheet::status_bar(cx).version)
                    // Shaded as under the pointer while its panel is open.
                    .when(self.open, |item| item.bg(hover))
                    .hover(move |style| style.bg(hover))
                    .focus_visible(move |style| style.bg(hover))
                    .on_click(cx.listener(|panel, _, window, cx| panel.open(window, cx)))
                    .child(
                        div()
                            .part(|| "status-text".into())
                            .min_w_0()
                            .whitespace_nowrap()
                            .child(kit::running(self.version.clone())),
                    ),
            )
            .children(layer)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::Ordering;

    use gpui::{
        AppContext as _, KeyUpEvent, Keystroke, Modifiers, TestAppContext, VisualTestContext,
        point, px, size,
    };

    use super::{State, VersionPanel};
    use crate::shading::{is_filled, point_at};
    use crate::shell::Shell;
    use crate::theme;
    use crate::updates;
    use crate::updates::tests::Answer;

    fn window(cx: &mut TestAppContext, answer: Answer) -> (Arc<Answer>, &mut VisualTestContext) {
        let answer = Arc::new(answer);
        let source = Arc::clone(&answer);
        cx.update(|cx| updates::start(cx, source));
        cx.update(crate::kit::init);
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));
        window.simulate_resize(size(px(640.0), px(400.0)));
        (answer, window)
    }

    fn click(window: &mut VisualTestContext, part: &'static str) {
        let bounds = window.debug_bounds(part).unwrap();
        window.simulate_click(bounds.center(), Modifiers::default());
    }

    fn shown(window: &mut VisualTestContext, part: &'static str) -> bool {
        window.debug_bounds(part).is_some()
    }

    fn asked(answer: &Answer) -> usize {
        answer.asked.load(Ordering::SeqCst)
    }

    #[gpui::test]
    fn the_panel_opens_above_the_version_and_nothing_is_asked(cx: &mut TestAppContext) {
        let (answer, window) = window(cx, Answer::none());
        assert!(!shown(window, "version-panel"));

        click(window, "version-item");

        let panel = window.debug_bounds("version-panel").unwrap();
        let bar = window.debug_bounds("status-bar").unwrap();
        assert!(panel.bottom() <= bar.top());
        assert!(panel.right() <= bar.right() && panel.top() >= px(0.0));
        assert!(shown(window, "status:Not checked yet"));
        assert_eq!(asked(&answer), 0);
    }

    #[gpui::test]
    fn each_answer_is_shown_as_it_is(cx: &mut TestAppContext) {
        for (source, status) in [
            (Answer::none(), "status:No release has been published yet"),
            (
                Answer::release("v0.1.0"),
                "status:You have the latest version",
            ),
            (Answer::release("v0.2.0"), "status:Version available: 0.2.0"),
            (Answer::failure(), "status:The check failed"),
        ] {
            let (answer, window) = window(cx, source);
            click(window, "version-item");
            click(window, "check-for-updates");

            assert!(shown(window, status), "{status}");
            assert_eq!(asked(&answer), 1);
        }
    }

    #[gpui::test]
    fn while_a_check_runs_no_second_one_starts(cx: &mut TestAppContext) {
        let answer = Arc::new(Answer::none());
        let source = Arc::clone(&answer);
        cx.update(|cx| updates::start(cx, source));
        let panel = cx.new(|cx| VersionPanel::new("0.1.0".into(), cx));

        panel.update(cx, |panel, cx| {
            panel.look(cx);
            panel.look(cx);
            assert_eq!(panel.state, State::Checking);
        });
        cx.run_until_parked();

        panel.read_with(cx, |panel, _| assert_ne!(panel.state, State::Checking));
        assert_eq!(asked(&answer), 1);
    }

    #[gpui::test]
    fn a_failed_check_can_be_made_again(cx: &mut TestAppContext) {
        let (answer, window) = window(cx, Answer::failure());
        click(window, "version-item");
        click(window, "check-for-updates");
        click(window, "check-for-updates");

        assert_eq!(asked(&answer), 2);
    }

    #[gpui::test]
    fn the_notes_of_a_newer_release_open_in_the_browser(cx: &mut TestAppContext) {
        let (_, window) = window(cx, Answer::release("v0.2.0"));
        click(window, "version-item");
        assert!(!shown(window, "release-notes"));
        click(window, "check-for-updates");

        click(window, "release-notes");

        assert_eq!(
            window.cx.opened_url().as_deref(),
            Some("https://github.com/cronusio/cronus/releases/tag/v0.2.0")
        );
    }

    #[gpui::test]
    fn escape_a_press_outside_and_a_second_press_close_it(cx: &mut TestAppContext) {
        let (answer, window) = window(cx, Answer::none());

        click(window, "version-item");
        window.simulate_keystrokes("escape");
        assert!(!shown(window, "version-panel"));

        click(window, "version-item");
        // The far corner of the content, which the panel does not reach whatever its size.
        let corner = window.debug_bounds("content").unwrap().origin;
        window.simulate_click(corner + point(px(10.0), px(10.0)), Modifiers::default());
        assert!(!shown(window, "version-panel"));

        click(window, "version-item");
        click(window, "version-item");
        assert!(!shown(window, "version-panel"));
        assert_eq!(asked(&answer), 0);
    }

    #[gpui::test]
    fn the_version_stays_shaded_while_its_panel_is_open(cx: &mut TestAppContext) {
        let (_, window) = window(cx, Answer::none());
        let hover = window.update(|_, cx| theme::palette(cx).hover);
        let away = point(px(300.0), px(200.0));

        point_at(window, away);
        assert!(!is_filled(window, "version-item", hover));

        click(window, "version-item");
        point_at(window, away);
        assert!(shown(window, "version-panel"));
        assert!(is_filled(window, "version-item", hover));

        window.simulate_keystrokes("escape");
        point_at(window, away);
        assert!(!shown(window, "version-panel"));
        assert!(!is_filled(window, "version-item", hover));
    }

    #[gpui::test]
    fn the_keyboard_opens_it_and_checks(cx: &mut TestAppContext) {
        let (answer, window) = window(cx, Answer::none());
        let press = |window: &mut VisualTestContext| {
            window.simulate_keystrokes("enter");
            window.simulate_event(KeyUpEvent {
                keystroke: Keystroke::parse("enter").unwrap(),
            });
        };

        // Back from the start of the window is its last stop, the version.
        window.simulate_keystrokes("shift-tab");
        press(window);
        assert!(shown(window, "version-panel"));
        press(window);

        assert_eq!(asked(&answer), 1);
    }
}
