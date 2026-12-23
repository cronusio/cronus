//! The chat of a workspace: what was said and, under it, the field to say more in. No assistant is
//! connected yet, so nobody answers, and the page says so. What is said stays in the window and goes
//! with it; how chats are kept is decided together with the assistant.

use std::path::{Path, PathBuf};

use gpui::{
    Context, Entity, FocusHandle, FontWeight, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, Render, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window, div, prelude::FluentBuilder as _, px, relative,
};

use crate::icons::icon;
use crate::interface;
use crate::kit::{Words, tip};
use crate::language::{Text, shown, text};
use crate::part::Part as _;
use crate::scroll::Scrolling;
use crate::sheet::{self, StyledBy as _};
use crate::tab_strip::TabStrip;
use crate::theme;

/// The lines of the field, from an empty one to the most in sight at once.
const LINES: (usize, usize) = (1, 8);

/// What was said in one workspace, and what was begun to be said.
#[derive(Debug, Default, PartialEq, Eq)]
struct Talk {
    said: Vec<SharedString>,
    begun: SharedString,
}

/// The talks of the open workspaces, each known by the folder of its project; the home workspace
/// has none.
#[derive(Default)]
struct Talks(Vec<(Option<PathBuf>, Talk)>);

impl Talks {
    fn of(&self, folder: Option<&Path>) -> Option<&Talk> {
        let mut talks = self.0.iter();
        talks.find_map(|(of, talk)| (of.as_deref() == folder).then_some(talk))
    }

    fn of_mut(&mut self, folder: Option<&Path>) -> &mut Talk {
        let at = self.0.iter().position(|(of, _)| of.as_deref() == folder);
        let at = at.unwrap_or_else(|| {
            self.0.push((folder.map(PathBuf::from), Talk::default()));
            self.0.len() - 1
        });
        &mut self.0[at].1
    }

    /// Lets go of the talks of the projects that are not among the open ones.
    fn keep_only(&mut self, open: &[PathBuf]) {
        self.0
            .retain(|(of, _)| of.as_ref().is_none_or(|folder| open.contains(folder)));
    }
}

/// The page, one for all workspaces, which shows the talk of the shown one.
pub(crate) struct Chat {
    tabs: Entity<TabStrip>,
    talks: Talks,
    /// The folder of the workspace whose words stand in the field.
    folder: Option<PathBuf>,
    words: Words,
    send: FocusHandle,
    feed: Scrolling,
}

impl Chat {
    pub(crate) fn new(tabs: Entity<TabStrip>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_in(&tabs, window, |chat, _, window, cx| chat.follow(window, cx))
            .detach();
        Self {
            folder: tabs.read(cx).workspaces().shown_folder().map(PathBuf::from),
            tabs,
            talks: Talks::default(),
            words: Words::new(LINES, window, cx, Self::say),
            send: cx.focus_handle().tab_index(1).tab_stop(true),
            feed: Scrolling::default(),
        }
    }

    /// What has the focus while the person types.
    pub(crate) fn focus(&self, cx: &gpui::App) -> FocusHandle {
        self.words.focus(cx)
    }

    /// Goes to the talk of the workspace that is shown now, leaving the words begun in the other
    /// one there.
    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let workspaces = self.tabs.read(cx).workspaces();
        let shown = workspaces.shown_folder().map(PathBuf::from);
        let open = workspaces.projects().to_vec();
        if shown != self.folder {
            self.talks.of_mut(self.folder.as_deref()).begun = self.words.text(cx);
            let begun = self.talks.of_mut(shown.as_deref()).begun.clone();
            self.words.set_text(begun, window, cx);
            self.folder = shown;
            self.feed.handle.scroll_to_bottom();
        }
        self.talks.keep_only(&open);
        cx.notify();
    }

    /// Puts the words of the field into the talk. Nothing but spaces is not said.
    fn say(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.words.is_empty(cx) {
            return;
        }
        let words = SharedString::from(self.words.text(cx).trim().to_owned());
        self.talks.of_mut(self.folder.as_deref()).said.push(words);
        self.words.set_text(SharedString::default(), window, cx);
        self.feed.handle.scroll_to_bottom();
        cx.notify();
    }

    /// What stands in place of the messages while there are none.
    fn beginning(cx: &Context<Self>) -> impl IntoElement + use<> {
        let heading = text(cx, Text::ChatBegin);
        div()
            .flex()
            .flex_col()
            .flex_1()
            .items_center()
            .justify_center()
            .child(
                div()
                    .id("chat-begin")
                    .part(|| "heading-feature-Chat".into())
                    .role(Role::Heading)
                    .aria_label(heading)
                    .text_center()
                    .text_size(px(theme::text_heading(cx)))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(shown(heading)),
            )
    }

    /// One message of the person, at the right as in a letter one has sent.
    fn message(at: usize, words: &SharedString, cx: &Context<Self>) -> impl IntoElement + use<> {
        let palette = theme::palette(cx);
        div().flex().flex_none().justify_end().child(
            div()
                .id(("chat-message", at))
                .part(move || format!("chat-message-{at}"))
                .role(Role::Article)
                .aria_label(words.clone())
                .max_w(relative(theme::MESSAGE_PART))
                .styled_by(&sheet::chat(cx).message)
                .rounded(px(theme::block_radius(cx)))
                .border(px(theme::LINE_THICKNESS))
                .border_color(palette.line)
                .bg(palette.card)
                .child(shown(words.clone())),
        )
    }

    /// The field with the button that sends, in one box, and under it the line that says that
    /// nobody answers yet.
    fn composer(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let palette = theme::palette(cx);
        let ready = !self.words.is_empty(cx);
        let radius = theme::control_radius(cx);
        let parts = sheet::chat(cx);
        // A line of words stands level with the button, and follows its height.
        let high = parts.send.height.unwrap_or(theme::FOOT_BUTTON);
        let inset = parts.field.padding.left.unwrap_or_default();
        let send = text(cx, Text::Send);
        let button = div()
            .id("chat-send")
            .part(|| "chat-send".into())
            .track_focus(&self.send.clone().tab_stop(ready))
            .role(Role::Button)
            .aria_label(send)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .styled_by(&parts.send)
            .rounded(px(theme::radius_inside(radius, inset, cx)))
            .tooltip(tip(format!("{send} (Enter)"), None))
            .child(icon(
                "\u{e74a}",
                parts.send.text_size.unwrap_or(theme::SIDE_GLYPH),
                cx,
            ))
            .map(|button| {
                if ready {
                    button
                        .bg(palette.selected)
                        .text_color(palette.text_primary)
                        .hover(move |style| style.bg(palette.selected_focus))
                        .focus_visible(move |style| style.bg(palette.selected_focus))
                        .on_click(cx.listener(|chat, _, window, cx| {
                            window.focus(&chat.words.focus(cx), cx);
                            chat.say(window, cx);
                        }))
                } else {
                    button.text_color(palette.text_faint)
                }
            });
        let field = self.words.element(
            "chat-words",
            text(cx, Text::ChatField).into(),
            text(cx, Text::ChatHint).into(),
            0,
            window,
            cx,
        );

        div()
            .flex()
            .flex_col()
            .flex_none()
            .styled_by(&parts.composer)
            .child(
                div()
                    .id("chat-box")
                    .part(|| "chat-box".into())
                    // The Tab key comes to the words first and then to the button.
                    .tab_group()
                    .tab_index(4)
                    .tab_stop(false)
                    // The whole box is the field for the pointer.
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|chat, _, window, cx| {
                            window.focus(&chat.words.focus(cx), cx);
                            window.prevent_default();
                        }),
                    )
                    .flex()
                    .items_end()
                    .styled_by(&parts.field)
                    .rounded(px(radius))
                    .border(px(theme::LINE_THICKNESS))
                    .border_color(palette.line)
                    .bg(palette.control)
                    .in_focus(move |style| style.border_color(palette.text_secondary))
                    // One line of words stands level with the button and as far from the side as
                    // from the top.
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .pl(px(Words::side(high, cx)))
                            .py(px(((high - Words::LINE) / 2.0).max(0.0)))
                            .child(field),
                    )
                    .child(button),
            )
            .child(
                shown(text(cx, Text::ChatAlone))
                    .text_center()
                    .text_size(px(theme::text_status(cx)))
                    .text_color(palette.text_faint),
            )
    }
}

impl Render for Chat {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Who reads the last message goes on seeing it when the place for it changes.
        if self.feed.is_at_end() {
            self.feed.handle.scroll_to_bottom();
        }
        // The messages and the field stand as far from the sides as the column of a page.
        let sides = sheet::page(window.viewport_size().width, cx).column.padding;
        let column = || {
            div()
                .flex()
                .flex_col()
                .w_full()
                .max_w(px(interface::current(cx).page.max_width))
                .pl(px(sides.left.unwrap_or_default()))
                .pr(px(sides.right.unwrap_or_default()))
        };
        let said = self.talks.of(self.folder.as_deref());
        let messages: Vec<_> = said
            .iter()
            .flat_map(|talk| talk.said.iter().enumerate())
            .map(|(at, words)| Self::message(at, words, cx).into_any_element())
            .collect();
        let feed = if messages.is_empty() {
            Self::beginning(cx).into_any_element()
        } else {
            let list = div()
                .id("chat-feed")
                .role(Role::Log)
                .flex()
                .flex_col()
                .items_center()
                .child(
                    column()
                        .flex_none()
                        .styled_by(&sheet::chat(cx).feed)
                        .children(messages),
                );
            self.feed
                .area("chat-feed-bar", list, theme::LIST_GAP, cx)
                .into_any_element()
        };
        let composer = column().child(self.composer(window, cx));

        div()
            .part(|| "chat".into())
            .flex()
            .flex_col()
            .size_full()
            .items_center()
            .text_size(px(theme::text_body(cx)))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(feed),
            )
            .child(composer)
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use gpui::{Bounds, Modifiers, Pixels, TestAppContext, VisualTestContext, px, size};

    use super::Talks;
    use crate::kit::Words;
    use crate::shell::Shell;
    use crate::{commands, kit, sheet, shortcuts, theme};

    /// The window with the chat of the home workspace open.
    fn window(cx: &mut TestAppContext) -> &mut VisualTestContext {
        cx.update(|cx| {
            kit::init(cx);
            commands::start(cx);
            shortcuts::bind(cx);
        });
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));
        window.simulate_resize(size(px(1280.0), px(800.0)));
        click(window, "feature-Chat");
        window
    }

    fn bounds(window: &mut VisualTestContext, part: &'static str) -> Bounds<Pixels> {
        window.debug_bounds(part).unwrap()
    }

    fn click(window: &mut VisualTestContext, part: &'static str) {
        let at = bounds(window, part).center();
        window.simulate_click(at, Modifiers::default());
        window.run_until_parked();
    }

    fn shown(window: &mut VisualTestContext, part: &'static str) -> bool {
        window.debug_bounds(part).is_some()
    }

    #[test]
    fn a_talk_goes_when_its_project_is_closed_and_that_of_home_stays() {
        let mut talks = Talks::default();
        let (one, two) = (Path::new("c:/one"), Path::new("c:/two"));
        for folder in [None, Some(one), Some(two)] {
            talks.of_mut(folder).said.push("hello".into());
        }

        talks.keep_only(&[PathBuf::from("c:/two")]);

        assert!(talks.of(None).is_some() && talks.of(Some(two)).is_some());
        assert_eq!(talks.of(Some(one)), None);
    }

    #[gpui::test]
    fn what_is_typed_is_said_by_enter_and_stands_over_the_field(cx: &mut TestAppContext) {
        let window = window(cx);
        // The field is ready to be typed in once the chat was opened by the pointer.
        assert!(shown(window, "heading-feature-Chat"));
        assert!(shown(
            window,
            "text:No assistant is connected yet: messages stay in this window until it is closed."
        ));

        window.simulate_input("  first ");
        window.simulate_keystrokes("enter");
        window.run_until_parked();
        assert!(shown(window, "text:first") && !shown(window, "heading-feature-Chat"));

        window.simulate_input("second");
        click(window, "chat-send");
        assert!(shown(window, "text:second"));
        let (first, second) = (
            bounds(window, "chat-message-0"),
            bounds(window, "chat-message-1"),
        );
        assert!(first.bottom() < second.top());
        assert_eq!(first.right(), second.right());
        assert!(second.bottom() < bounds(window, "chat-box").top());

        // The button gave the keyboard back to the field.
        window.simulate_input("third");
        window.simulate_keystrokes("enter");
        window.run_until_parked();
        assert!(shown(window, "text:third"));
    }

    #[gpui::test]
    fn nothing_but_spaces_is_not_said(cx: &mut TestAppContext) {
        let window = window(cx);
        window.simulate_input("   ");
        window.simulate_keystrokes("enter");
        click(window, "chat-send");
        assert!(shown(window, "heading-feature-Chat") && !shown(window, "chat-message-0"));
    }

    #[gpui::test]
    fn shift_and_enter_begin_a_line_and_the_field_grows_and_then_scrolls(cx: &mut TestAppContext) {
        let window = window(cx);
        let one = bounds(window, "chat-box");
        // One line is level with the button, and nothing but their padding is around them.
        let (words, button) = (bounds(window, "chat-words"), bounds(window, "chat-send"));
        assert_eq!(words.size.height, px(Words::LINE));
        assert_eq!(words.center().y, button.center().y);
        let parts = window.update(|_, cx| sheet::chat(cx));
        let padding = parts.field.padding;
        let around = padding.top.unwrap() + padding.bottom.unwrap() + theme::LINE_THICKNESS * 2.0;
        assert_eq!(one.size.height, px(parts.send.height.unwrap() + around));
        window.simulate_input("a");
        window.simulate_keystrokes("shift-enter");
        window.simulate_input("b");
        window.run_until_parked();
        let two = bounds(window, "chat-box");
        assert!(!shown(window, "chat-message-0"));
        assert!(two.size.height > one.size.height);
        // It grows upwards.
        assert_eq!(two.bottom(), one.bottom());

        for _ in 0..10 {
            window.simulate_keystrokes("shift-enter");
        }
        window.run_until_parked();
        let many = bounds(window, "chat-box");
        window.simulate_keystrokes("shift-enter");
        window.run_until_parked();
        assert_eq!(bounds(window, "chat-box"), many);

        window.simulate_keystrokes("enter");
        window.run_until_parked();
        assert!(shown(window, "chat-message-0"));
        assert_eq!(bounds(window, "chat-box"), one);
    }

    #[gpui::test]
    fn each_workspace_has_a_talk_and_begun_words_of_its_own(cx: &mut TestAppContext) {
        let window = window(cx);
        window.simulate_input("of home");
        window.simulate_keystrokes("enter");
        window.simulate_input("begun at home");

        window.simulate_keystrokes("ctrl-o");
        window.simulate_path_prompt_response(|_| Some(vec!["c:/work/one".into()]));
        window.run_until_parked();
        assert!(shown(window, "chat-box") && !shown(window, "chat-message-0"));
        click(window, "chat-words");
        window.simulate_input("of one");
        window.simulate_keystrokes("enter");
        window.run_until_parked();
        assert!(shown(window, "text:of one"));

        click(window, "tab-pinned");
        assert!(shown(window, "text:of home") && !shown(window, "text:of one"));
        click(window, "chat-words");
        window.simulate_keystrokes("end enter");
        window.run_until_parked();
        assert!(shown(window, "text:begun at home"));
    }

    #[gpui::test]
    fn the_field_stays_in_sight_at_every_size_and_the_last_message_too(cx: &mut TestAppContext) {
        let window = window(cx);
        for at in 0..30 {
            window.simulate_input(&format!("message {at}"));
            window.simulate_keystrokes("enter");
        }
        for (width, height) in [(1280.0, 800.0), (640.0, 400.0)] {
            window.simulate_resize(size(px(width), px(height)));
            window.run_until_parked();
            window.update(|window, _| window.refresh());
            window.run_until_parked();
            let (place, field) = (bounds(window, "chat"), bounds(window, "chat-box"));
            assert!(field.bottom() < place.bottom(), "{width}");
            let sides = window.update(|_, cx| sheet::page(px(width), cx).column.padding);
            assert!(field.left() >= place.left() + px(sides.left.unwrap()));
            assert!(field.right() <= place.right() - px(sides.right.unwrap()));
        }
        assert!(bounds(window, "chat-message-29").bottom() <= bounds(window, "chat-box").top());

        // Who went back to read is not taken to the end by the next drawing.
        // Over the messages, however tall the field under them is.
        let place = bounds(window, "chat");
        let over = gpui::point(place.center().x, place.top() + px(20.0));
        window.simulate_event(gpui::ScrollEvent {
            position: over,
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.0), px(200.0))),
            ..Default::default()
        });
        window.run_until_parked();
        let read = bounds(window, "chat-message-20");
        window.update(|window, _| window.refresh());
        window.run_until_parked();
        assert_eq!(bounds(window, "chat-message-20"), read);
        assert!(bounds(window, "chat-message-29").bottom() > bounds(window, "chat-box").top());
    }

    #[gpui::test]
    fn the_keyboard_goes_from_the_field_to_the_button_when_there_is_something_to_send(
        cx: &mut TestAppContext,
    ) {
        let window = window(cx);
        window.simulate_input("words");
        window.simulate_keystrokes("shift-tab tab tab");
        window.simulate_keystrokes("enter");
        window.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
        });
        window.run_until_parked();
        assert!(shown(window, "text:words") && shown(window, "chat-message-0"));
    }

    #[gpui::test]
    fn a_press_anywhere_in_the_box_takes_the_keyboard_to_the_field(cx: &mut TestAppContext) {
        let window = window(cx);
        click(window, "feature-Dashboard");
        click(window, "feature-Chat");
        let corner = bounds(window, "chat-box").origin + gpui::point(px(3.0), px(3.0));
        window.update(|window, cx| window.blur(cx));
        window.simulate_click(corner, Modifiers::default());
        window.simulate_input("typed");
        window.simulate_keystrokes("enter");
        window.run_until_parked();
        assert!(shown(window, "text:typed"));
    }
}
