//! The version at the right end of the status bar and the panel it opens above itself.

use std::mem;
use std::sync::Arc;
use std::time::Duration;

use cronus_delivery::installation::Origin;
use gpui::{
    AnyElement, App, AppContext as _, Context, Div, FocusHandle, FontWeight,
    InteractiveElement as _, IntoElement, KeyDownEvent, MouseButton, ParentElement as _, Render,
    Role, SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, Window, actions,
    anchored, deferred, div, point, prelude::FluentBuilder as _, px,
};
use semver::Version;

use crate::kit;
use crate::language::{Text, shown, text};
use crate::part::Part as _;
use crate::sheet::{self, StyledBy as _};
use crate::theme;
use crate::updates::{self, Offer, Outcome, Progress, Trouble};

actions!(
    cronus,
    [
        /// Brings the version from before the last update back. No command: only the settings ask
        /// for it.
        GoBack
    ]
);

/// How often it is asked whether it is time to look without being asked.
const TURN_EVERY: Duration = Duration::from_secs(60);

/// How often the bar of a download is drawn anew.
const SHOWN_EVERY: Duration = Duration::from_millis(100);

/// Where the check for a newer release, and the getting of it, stands.
#[derive(Clone, Debug)]
enum State {
    NotChecked,
    Checking,
    Done(Outcome),
    Receiving(Offer, Arc<Progress>),
    Ready(Offer),
    /// The installer of a version is starting.
    HandingOver,
    /// Why no version was brought in, and the one that can be asked for again.
    Stopped(Text, Option<Offer>),
    /// This version was asked for before the start and does not run, with the words that say so.
    NotReplaced(Version, Text),
}

impl State {
    fn stopped(trouble: &Trouble, offer: Option<Offer>) -> Self {
        tracing::warn!(%trouble, "another version was not brought in");
        let why = match trouble {
            Trouble::Refused(_) => Text::DownloadRefused,
            Trouble::Unreachable(_) | Trouble::Cancelled => Text::DownloadLost,
            Trouble::NotKept(_) => Text::DownloadNotKept,
            Trouble::NoInstaller => Text::NoInstaller,
            Trouble::NotInstalled(_) => Text::NotInstalled,
        };
        Self::Stopped(why, offer)
    }

    /// Something is on its way that another thing cannot take the place of.
    fn is_busy(&self) -> bool {
        matches!(
            self,
            Self::Checking | Self::Receiving(..) | Self::HandingOver
        )
    }

    fn can_look(&self) -> bool {
        !self.is_busy() && !matches!(self, Self::Ready(_))
    }

    fn is_receiving(&self, this: &Arc<Progress>) -> bool {
        matches!(self, Self::Receiving(_, progress) if Arc::ptr_eq(progress, this))
    }

    /// The newer version this is about.
    fn offer(&self) -> Option<&Offer> {
        match self {
            Self::Done(Outcome::Newer(offer))
            | Self::Receiving(offer, _)
            | Self::Ready(offer)
            | Self::Stopped(_, Some(offer)) => Some(offer),
            _ => None,
        }
    }
}

/// What the button at the foot of the panel does.
enum Step {
    Look,
    Fetch(Offer),
    HandOver(Offer),
    /// Nothing until what is on its way has ended; meanwhile it keeps this name.
    Wait(Text),
}

/// Why the offered version cannot be brought in from here, in words that say who does it.
fn obstacle(offer: &Offer, cx: &App) -> Option<Text> {
    match updates::origin(cx) {
        Origin::Source => Some(Text::BuiltFromSource),
        Origin::Package => Some(Text::FromPackage),
        Origin::Installer => offer
            .release
            .installer()
            .is_none()
            .then_some(Text::NoInstaller),
    }
}

fn newer(version: &Version, cx: &App) -> String {
    format!("{} {version}", text(cx, Text::NewerAvailable))
}

pub(crate) struct VersionPanel {
    version: SharedString,
    open: bool,
    state: State,
    /// The newer version the last answer named. A check that runs or fails does not take it away.
    known: Option<Version>,
    /// Whether the person waits for the answer of the check that runs.
    asked: bool,
    item: FocusHandle,
    check: FocusHandle,
    notes: FocusHandle,
    cancel: FocusHandle,
    layer: FocusHandle,
}

impl VersionPanel {
    pub(crate) fn new(version: SharedString, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::look_by_itself(cx);
        let check = cx.focus_handle();
        // The person pressed for another version and got this one: it is told without being asked.
        let failed = updates::failed(cx).cloned();
        if failed.is_some() {
            window.focus(&check, cx);
        }
        Self {
            version,
            open: failed.is_some(),
            state: failed.map_or(State::NotChecked, |version| {
                let why = if updates::held_up(cx) {
                    Text::HeldUp
                } else {
                    Text::NotReplaced
                };
                State::NotReplaced(version, why)
            }),
            known: None,
            asked: false,
            item: cx.focus_handle().tab_index(3).tab_stop(true),
            check,
            notes: cx.focus_handle(),
            cancel: cx.focus_handle(),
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

    /// Opens the panel and brings the version from before back.
    pub(crate) fn open_and_go_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open(window, cx);
        if let Some(before) = updates::before(cx).cloned()
            && !self.state.is_busy()
        {
            self.hand_over(before, None, cx);
        }
    }

    /// Goes on looking once a day while the window is open, when the person allowed it.
    fn look_by_itself(cx: &Context<Self>) {
        cx.spawn(async move |panel, cx| {
            loop {
                let there = panel.update(cx, |panel, cx| {
                    // What is on its way or ready is not taken from the person by a look.
                    if panel.state.can_look() && updates::take_turn(cx) {
                        panel.begin(cx);
                    }
                });
                if there.is_err() {
                    return;
                }
                cx.background_executor().timer(TURN_EVERY).await;
            }
        })
        .detach();
    }

    /// Leaves the panel if it is open.
    pub(crate) fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open {
            self.open = false;
            window.focus(&self.item, cx);
            cx.notify();
        }
    }

    /// Looks for a newer release because the person asked to. One that runs already is theirs now.
    fn look(&mut self, cx: &mut Context<Self>) {
        self.asked = true;
        if self.state.can_look() {
            self.begin(cx);
        }
    }

    /// Asks for the newest release away from the interface, and shows the answer when it comes.
    fn begin(&mut self, cx: &mut Context<Self>) {
        let Some(source) = updates::source(cx) else {
            self.state = State::Done(Outcome::Failed);
            cx.notify();
            return;
        };
        let earlier = mem::replace(&mut self.state, State::Checking);
        cx.notify();

        let answer = cx.background_spawn(async move { source.look() });
        cx.spawn(async move |panel, cx| {
            let outcome = answer.await;
            // The window may be gone by now; then nobody waits for the answer.
            let _ = panel.update(cx, |panel, cx| {
                let asked = mem::take(&mut panel.asked);
                match &outcome {
                    Outcome::Newer(offer) => panel.known = Some(offer.release.version.clone()),
                    Outcome::Failed | Outcome::Refused => {}
                    Outcome::UpToDate | Outcome::Left(_) | Outcome::NoRelease => panel.known = None,
                }
                // A list that was not reached is no matter of a person who asked for nothing.
                panel.state = if outcome == Outcome::Failed && !asked {
                    earlier
                } else {
                    State::Done(outcome)
                };
                cx.notify();
            });
        })
        .detach();
    }

    /// Downloads the offered version, away from the interface, and shows how far it is.
    fn fetch(&mut self, offer: Offer, cx: &mut Context<Self>) {
        let Some(source) = updates::source(cx) else {
            return;
        };
        let progress = Arc::new(Progress::default());
        self.state = State::Receiving(offer.clone(), Arc::clone(&progress));
        cx.notify();

        let watched = Arc::clone(&progress);
        let received = {
            let (offer, progress) = (offer.clone(), Arc::clone(&progress));
            cx.background_spawn(async move { source.fetch(&offer, &progress) })
        };
        cx.spawn(async move |panel, cx| {
            let end = received.await;
            let _ = panel.update(cx, |panel, cx| {
                // One that was given up says no more; the person may have begun another since.
                if !panel.state.is_receiving(&progress) {
                    return;
                }
                panel.state = match end {
                    Ok(()) => State::Ready(offer),
                    Err(trouble) => State::stopped(&trouble, Some(offer)),
                };
                cx.notify();
            });
        })
        .detach();
        cx.spawn(async move |panel, cx| {
            loop {
                cx.background_executor().timer(SHOWN_EVERY).await;
                let goes_on = panel.update(cx, |panel, cx| {
                    cx.notify();
                    panel.state.is_receiving(&watched)
                });
                if !goes_on.unwrap_or(false) {
                    return;
                }
            }
        })
        .detach();
    }

    /// Gives the download up. The version can be asked for again.
    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let State::Receiving(offer, progress) = &self.state {
            progress.cancel();
            self.state = State::Done(Outcome::Newer(offer.clone()));
            window.focus(&self.check, cx);
            cx.notify();
        }
    }

    /// Starts the installer of a version and, once that is ready, closes the application as the
    /// person would. Until then nothing is changed, and the window stays when it does not start.
    fn hand_over(&mut self, wanted: Version, offer: Option<Offer>, cx: &mut Context<Self>) {
        let Some(source) = updates::source(cx) else {
            return;
        };
        self.state = State::HandingOver;
        cx.notify();

        let ready = cx.background_spawn(async move { source.hand_over(&wanted) });
        cx.spawn(async move |panel, cx| {
            let end = ready.await;
            let _ = panel.update(cx, |panel, cx| match end {
                Ok(()) => cx.quit(),
                Err(trouble) => {
                    panel.state = State::stopped(&trouble, offer);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// The button at the foot of the panel.
    fn press(&mut self, cx: &mut Context<Self>) {
        match self.step(cx) {
            Step::Look => self.look(cx),
            Step::Fetch(offer) => self.fetch(offer, cx),
            Step::HandOver(offer) => {
                self.hand_over(offer.release.version.clone(), Some(offer), cx);
            }
            Step::Wait(_) => {}
        }
    }

    /// What can be done next.
    fn step(&self, cx: &App) -> Step {
        match &self.state {
            State::Checking => Step::Wait(Text::CheckNow),
            State::Receiving(..) => Step::Wait(Text::Update),
            State::HandingOver => Step::Wait(Text::RestartAndUpdate),
            State::Ready(offer) => Step::HandOver(offer.clone()),
            State::Done(Outcome::Newer(offer)) | State::Stopped(_, Some(offer))
                if obstacle(offer, cx).is_none() =>
            {
                Step::Fetch(offer.clone())
            }
            _ => Step::Look,
        }
    }

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "escape" => self.close(window, cx),
            // Tab stays inside the open panel, among what it has now.
            "tab" => {
                let mut stops = Vec::new();
                if self.state.offer().is_some() {
                    stops.push(&self.notes);
                }
                if matches!(self.state, State::Receiving(..)) {
                    stops.push(&self.cancel);
                }
                stops.push(&self.check);
                let at = stops.iter().position(|stop| stop.is_focused(window));
                let next = match at {
                    Some(at) if event.keystroke.modifiers.shift => at + stops.len() - 1,
                    Some(at) => at + 1,
                    None => stops.len() - 1,
                };
                window.focus(stops[next % stops.len()], cx);
            }
            _ => {}
        }
        cx.stop_propagation();
    }

    /// The line that says where the check stands.
    fn status(&self, cx: &Context<Self>) -> String {
        let of = |version: &Version, what| {
            format!("{} {version} {}", text(cx, Text::Version), text(cx, what))
        };
        let what = match &self.state {
            State::Done(Outcome::Newer(offer)) => return newer(&offer.release.version, cx),
            State::Done(Outcome::Left(version)) => return of(version, Text::LeftVersion),
            State::Receiving(offer, _) => {
                return format!("{} {}", text(cx, Text::Downloading), offer.release.version);
            }
            State::Ready(offer) => return of(&offer.release.version, Text::Downloaded),
            State::NotReplaced(version, why) => return of(version, *why),
            State::NotChecked => Text::NotChecked,
            State::Checking => Text::Checking,
            State::Done(Outcome::UpToDate) => Text::UpToDate,
            State::Done(Outcome::NoRelease) => Text::NoRelease,
            State::Done(Outcome::Refused) => Text::ReleasesRefused,
            State::Done(Outcome::Failed) => Text::CheckFailed,
            State::HandingOver => Text::InstallerStarts,
            State::Stopped(why, _) => *why,
        };
        text(cx, what).into()
    }

    fn step_button(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (name, part, available) = match self.step(cx) {
            Step::Look => (Text::CheckNow, "check-for-updates", true),
            Step::Fetch(_) => (Text::Update, "update", true),
            Step::HandOver(_) => (Text::RestartAndUpdate, "restart-and-update", true),
            Step::Wait(name) => (name, "check-for-updates", false),
        };
        let button = panel_button(part, name, &self.check, available, cx);
        if available {
            button.on_click(cx.listener(|panel, _, _, cx| panel.press(cx)))
        } else {
            button
        }
    }

    /// How much is downloaded, and the button that gives it up.
    fn receiving(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let State::Receiving(_, progress) = &self.state else {
            return Vec::new();
        };
        let shape = sheet::status_bar(cx).progress;
        let name = text(cx, Text::Downloading);
        let bar = div()
            .part(|| "download-progress".into())
            .child(kit::progress("download", name, progress.part(), &shape, cx));
        let cancel = panel_button("cancel-update", Text::Cancel, &self.cancel, true, cx)
            .on_click(cx.listener(|panel, _, window, cx| panel.cancel(window, cx)));
        vec![bar.into_any_element(), cancel.into_any_element()]
    }

    /// How to get the newer version where it cannot be brought in from here.
    fn elsewhere(&self, cx: &App) -> Option<impl IntoElement + use<>> {
        let State::Done(Outcome::Newer(offer)) = &self.state else {
            return None;
        };
        let how = obstacle(offer, cx)?;
        Some(
            shown(text(cx, how))
                .part(|| "update-elsewhere".into())
                .text_color(theme::palette(cx).text_secondary),
        )
    }

    fn notes_link(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let offer = self.state.offer()?;
        let palette = theme::palette(cx);
        let page = offer.release.notes.clone();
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
            .children(self.elsewhere(cx))
            .children(self.receiving(cx))
            // Last, so that it stays where it is while what stands over it comes and goes.
            .child(self.step_button(cx))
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

/// A button of the panel, as wide as it.
#[track_caller]
fn panel_button(
    part: &'static str,
    name: Text,
    focus: &FocusHandle,
    available: bool,
    cx: &App,
) -> Stateful<Div> {
    let palette = theme::palette(cx);
    let hover = palette.hover;
    let name = text(cx, name);

    div()
        .id(part)
        .part(move || part.into())
        .track_focus(focus)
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
        .child(shown(name))
        .map(|button| {
            if available {
                button.hover(move |style| style.bg(hover))
            } else {
                button.text_color(palette.text_secondary)
            }
        })
}

impl Render for VersionPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let hover = theme::palette(cx).hover;
        let layer = self.open.then(|| self.layer(window, cx));
        let details = format!("{} {}", text(cx, Text::VersionDetails), self.version);
        let news = self.known.as_ref().map(|version| newer(version, cx));
        let parts = sheet::status_bar(cx);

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
                    .aria_label(match &news {
                        Some(news) => format!("{details}. {news}"),
                        None => details,
                    })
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
                    .styled_by(&parts.version)
                    // Shaded as under the pointer while its panel is open.
                    .when(self.open, |item| item.bg(hover))
                    .hover(move |style| style.bg(hover))
                    .focus_visible(move |style| style.bg(hover))
                    .on_click(cx.listener(|panel, _, window, cx| panel.open(window, cx)))
                    .children(news.map(|_| {
                        div()
                            .part(|| "version-mark".into())
                            .flex_none()
                            .child(kit::dot(&parts.mark, cx))
                    }))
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

    use cronus_delivery::installation::Origin;
    use cronus_delivery::list::Refusal;
    use gpui::{
        Entity, KeyUpEvent, Keystroke, Modifiers, TestAppContext, VisualTestContext, point, px,
        size,
    };
    use semver::Version;

    use super::{State, VersionPanel};
    use crate::shading::{is_filled, point_at};
    use crate::shell::Shell;
    use crate::theme;
    use crate::updates;
    use crate::updates::tests::{Answer, hold_up, installed};
    use crate::updates::{Outcome, Progress, Settled, Trouble};

    fn window(cx: &mut TestAppContext, answer: Answer) -> (Arc<Answer>, &mut VisualTestContext) {
        let answer = Arc::new(answer);
        let source = Arc::clone(&answer);
        cx.update(|cx| updates::start(cx, source));
        cx.update(crate::kit::init);
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));
        window.simulate_resize(size(px(640.0), px(400.0)));
        (answer, window)
    }

    /// The panel alone, in a window of its own.
    fn panel(cx: &mut TestAppContext) -> Entity<VersionPanel> {
        cx.update(crate::kit::init);
        cx.add_window_view(|window, cx| VersionPanel::new("0.1.0".into(), window, cx))
            .0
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
                Answer::of(Outcome::UpToDate),
                "status:You have the latest version",
            ),
            (Answer::newer("0.2.0"), "status:Version available: 0.2.0"),
            (
                Answer::of(Outcome::Refused),
                "status:The list of versions is not signed by Cronus and was not used",
            ),
            (Answer::failure(), "status:The check failed"),
        ] {
            let (answer, window) = window(cx, source);
            click(window, "version-item");
            click(window, "check-for-updates");

            assert!(shown(window, status), "{status}");
            assert_eq!(asked(&answer), 1);
        }
    }

    /// A file for the day of the last looking, of one test.
    fn days(name: &str) -> std::path::PathBuf {
        let file =
            std::env::temp_dir().join(format!("cronus-days-{}-{name}.json", std::process::id()));
        let _ = std::fs::remove_file(&file);
        file
    }

    fn forget(days: &std::path::Path) {
        let _ = std::fs::remove_file(days);
        let _ = std::fs::remove_file(days.with_extension("lock"));
    }

    /// Lets the window come to its next turns.
    fn wait(window: &VisualTestContext) {
        window.executor().advance_clock(super::TURN_EVERY * 5);
        window.run_until_parked();
    }

    #[gpui::test]
    fn it_looks_by_itself_once_a_day_and_only_when_allowed(cx: &mut TestAppContext) {
        let days = days("allowed");
        cx.update(|cx| updates::permit(cx, installed(false), Some(days.clone())));
        let (answer, window) = window(cx, Answer::newer("0.2.0"));
        wait(window);
        assert_eq!(asked(&answer), 0);
        assert!(!days.exists());

        // From the moment the switch is turned on.
        window.update(|_, cx| updates::set_chosen(cx, Some(true)));
        wait(window);
        assert_eq!(asked(&answer), 1);
        click(window, "version-item");
        assert!(shown(window, "status:Version available: 0.2.0"));
        wait(window);
        assert_eq!(asked(&answer), 1);

        // Another start on the same day.
        let (_, window) = window.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));
        wait(window);
        assert_eq!(asked(&answer), 1);
        forget(&days);
    }

    #[gpui::test]
    fn a_failure_is_told_only_to_who_asked(cx: &mut TestAppContext) {
        let days = days("failure");
        cx.update(|cx| updates::permit(cx, installed(true), Some(days.clone())));
        let (answer, window) = window(cx, Answer::failure());
        wait(window);
        assert_eq!(asked(&answer), 1);

        click(window, "version-item");
        assert!(shown(window, "status:Not checked yet"));
        click(window, "check-for-updates");
        assert!(shown(window, "status:The check failed"));
        forget(&days);
    }

    #[gpui::test]
    fn who_asks_while_it_looks_by_itself_hears_of_the_failure(cx: &mut TestAppContext) {
        cx.update(|cx| updates::start(cx, Arc::new(Answer::failure())));
        let panel = panel(cx);

        panel.update(cx, |panel, cx| {
            panel.begin(cx);
            panel.look(cx);
        });
        cx.run_until_parked();

        panel.read_with(cx, |panel, _| {
            assert!(matches!(panel.state, State::Done(Outcome::Failed)));
        });
    }

    #[gpui::test]
    fn while_a_check_runs_no_second_one_starts(cx: &mut TestAppContext) {
        let answer = Arc::new(Answer::none());
        let source = Arc::clone(&answer);
        cx.update(|cx| updates::start(cx, source));
        let panel = panel(cx);

        panel.update(cx, |panel, cx| {
            panel.look(cx);
            panel.look(cx);
            assert!(matches!(panel.state, State::Checking));
        });
        cx.run_until_parked();

        panel.read_with(cx, |panel, _| assert!(!panel.state.is_busy()));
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
        let (_, window) = window(cx, Answer::newer("0.2.0"));
        click(window, "version-item");
        assert!(!shown(window, "release-notes"));
        click(window, "check-for-updates");

        click(window, "release-notes");

        assert_eq!(
            window.cx.opened_url().as_deref(),
            Some("https://github.com/cronusio/cronus/releases/tag/v0.2.0")
        );
    }

    /// Makes this a copy the installer put there.
    fn installed_copy(cx: &mut TestAppContext, settled: Settled) {
        cx.update(|cx| updates::learn(cx, Origin::Installer, settled));
    }

    /// The panel with this version offered.
    fn offered<'a>(
        cx: &'a mut TestAppContext,
        version: &str,
    ) -> (Arc<Answer>, &'a mut VisualTestContext) {
        let (answer, window) = window(cx, Answer::newer(version));
        click(window, "version-item");
        click(window, "check-for-updates");
        (answer, window)
    }

    /// Presses the key on what has the keyboard.
    fn enter(window: &mut VisualTestContext) {
        window.simulate_keystrokes("enter");
        window.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse("enter").unwrap(),
        });
    }

    #[gpui::test]
    fn the_version_is_marked_while_a_newer_one_is_known(cx: &mut TestAppContext) {
        let (_, window) = window(cx, Answer::newer("0.2.0"));
        assert!(!shown(window, "version-mark"));
        let plain = window.debug_bounds("status-text").unwrap();

        click(window, "version-item");
        click(window, "check-for-updates");
        window.simulate_keystrokes("escape");

        let mark = window.debug_bounds("version-mark").unwrap();
        let text = window.debug_bounds("status-text").unwrap();
        let item = window.debug_bounds("version-item").unwrap();
        assert!(item.left() < mark.left() && mark.right() < text.left());
        // In the middle of the bar, and the number keeps its whole width in its old place.
        assert!((mark.center().y - item.center().y).abs() <= px(1.0));
        assert_eq!(text, plain);
        assert!(mark.size.width > px(0.0) && mark.size.width == mark.size.height);
    }

    #[gpui::test]
    fn no_other_answer_marks_the_version(cx: &mut TestAppContext) {
        for outcome in [
            Outcome::UpToDate,
            Outcome::NoRelease,
            Outcome::Refused,
            Outcome::Failed,
            Outcome::Left(Version::new(0, 2, 0)),
        ] {
            let (_, window) = window(cx, Answer::of(outcome.clone()));
            click(window, "version-item");
            click(window, "check-for-updates");
            assert!(!shown(window, "version-mark"), "{outcome:?}");
        }
    }

    #[gpui::test]
    fn the_mark_goes_only_when_an_answer_says_that_nothing_is_newer(cx: &mut TestAppContext) {
        for (next, marked) in [
            (Outcome::Failed, true),
            (Outcome::Refused, true),
            (Outcome::UpToDate, false),
        ] {
            cx.update(|cx| updates::start(cx, Arc::new(Answer::newer("0.2.0"))));
            let panel = panel(cx);
            panel.update(cx, VersionPanel::look);
            cx.run_until_parked();

            cx.update(|cx| updates::start(cx, Arc::new(Answer::of(next.clone()))));
            panel.update(cx, |panel, cx| {
                panel.look(cx);
                assert!(panel.known.is_some(), "while it looks");
            });
            cx.run_until_parked();
            panel.read_with(cx, |panel, _| {
                assert_eq!(panel.known.is_some(), marked, "{next:?}");
            });
        }
    }

    #[gpui::test]
    fn a_newer_version_is_received_and_then_brought_in(cx: &mut TestAppContext) {
        installed_copy(cx, Settled::default());
        let (answer, window) = offered(cx, "0.2.0");
        let wanted = vec![Version::new(0, 2, 0)];
        assert!(!shown(window, "check-for-updates"));

        click(window, "update");
        assert_eq!(*answer.fetched.lock().unwrap(), wanted);
        assert!(shown(window, "status:Version 0.2.0 is downloaded"));
        // Nothing is replaced before the person says so.
        assert!(answer.handed.lock().unwrap().is_empty());

        click(window, "restart-and-update");
        assert_eq!(*answer.handed.lock().unwrap(), wanted);
        assert!(shown(window, "status:The installer is starting..."));
    }

    #[gpui::test]
    fn the_keyboard_alone_brings_a_newer_version_in(cx: &mut TestAppContext) {
        installed_copy(cx, Settled::default());
        let (answer, window) = window(cx, Answer::newer("0.2.0"));
        window.simulate_keystrokes("shift-tab");
        for _ in 0..4 {
            enter(window);
        }
        assert_eq!(answer.fetched.lock().unwrap().len(), 1);
        assert_eq!(answer.handed.lock().unwrap().len(), 1);
    }

    #[gpui::test]
    fn a_download_that_failed_is_told_and_can_be_begun_again(cx: &mut TestAppContext) {
        installed_copy(cx, Settled::default());
        let (answer, window) = offered(cx, "0.2.0");
        for (trouble, status) in [
            (
                Trouble::Refused(Refusal::TooLong),
                "status:The downloaded file is not the one Cronus published. It was deleted",
            ),
            (
                Trouble::Unreachable("no way".into()),
                "status:The download broke off",
            ),
            (
                Trouble::NotKept(std::io::Error::other("full")),
                "status:The installer could not be saved on this computer or read from it",
            ),
        ] {
            *answer.fetching.lock().unwrap() = Some(trouble);
            click(window, "update");
            assert!(shown(window, status), "{status}");
            assert!(!shown(window, "restart-and-update"));
        }

        click(window, "update");
        assert!(shown(window, "restart-and-update"));
        assert_eq!(answer.fetched.lock().unwrap().len(), 4);
    }

    #[gpui::test]
    fn when_the_installer_does_not_start_the_window_tells_so(cx: &mut TestAppContext) {
        installed_copy(cx, Settled::default());
        let (answer, window) = offered(cx, "0.2.0");
        click(window, "update");
        *answer.handing.lock().unwrap() = Some(Trouble::NotInstalled("declined".into()));

        click(window, "restart-and-update");

        assert!(shown(
            window,
            "status:The installer did not start. Nothing was changed"
        ));
        assert!(shown(window, "update") && shown(window, "version-mark"));
    }

    #[gpui::test]
    fn a_download_shows_how_far_it_is_and_can_be_given_up(cx: &mut TestAppContext) {
        installed_copy(cx, Settled::default());
        let Outcome::Newer(offer) = Answer::newer("0.2.0").outcome() else {
            unreachable!("the answer names a newer version");
        };
        cx.update(crate::kit::init);
        let (panel, window) =
            cx.add_window_view(|window, cx| VersionPanel::new("0.1.0".into(), window, cx));
        window.simulate_resize(size(px(640.0), px(400.0)));
        let progress = Arc::new(Progress::default());
        let way = Arc::clone(&progress);
        panel.update_in(window, |panel, window, cx| {
            panel.open(window, cx);
            panel.state = State::Receiving(offer, way);
            cx.notify();
        });
        window.run_until_parked();

        assert!(shown(window, "status:Downloading 0.2.0"));
        let bar = window.debug_bounds("download-progress").unwrap();
        let cancel = window.debug_bounds("cancel-update").unwrap();
        assert!(bar.bottom() < cancel.top() && bar.size.width == cancel.size.width);
        // The button below says what goes on, and does nothing more.
        click(window, "check-for-updates");
        assert!(shown(window, "download-progress"));

        click(window, "cancel-update");
        assert!(progress.is_cancelled());
        assert!(shown(window, "status:Version available: 0.2.0"));
        assert!(!shown(window, "download-progress") && shown(window, "update"));
        // The keyboard is on the button that begins it again.
        window.simulate_keystrokes("escape");
        assert!(!shown(window, "version-panel"));
    }

    #[gpui::test]
    fn what_was_given_up_or_is_on_its_way_is_left_alone(cx: &mut TestAppContext) {
        installed_copy(cx, Settled::default());
        let answer = Arc::new(Answer::newer("0.2.0"));
        let source = Arc::clone(&answer);
        cx.update(|cx| updates::start(cx, source));
        cx.update(crate::kit::init);
        let (panel, window) =
            cx.add_window_view(|window, cx| VersionPanel::new("0.1.0".into(), window, cx));
        panel.update(window, VersionPanel::look);
        window.run_until_parked();

        // Pressed twice before the first press had an end.
        panel.update(window, |panel, cx| {
            panel.press(cx);
            panel.press(cx);
        });
        // A download that ends after it was given up brings nothing back.
        panel.update_in(window, |panel, window, cx| panel.cancel(window, cx));
        window.run_until_parked();
        assert!(answer.fetched.lock().unwrap().len() <= 1);
        panel.read_with(window, |panel, _| {
            assert!(matches!(panel.state, State::Done(Outcome::Newer(_))));
        });

        panel.update(window, VersionPanel::press);
        window.run_until_parked();
        let looked = asked(&answer);
        panel.update(window, |panel, cx| {
            // Neither the daily look nor the entry of the menu takes the downloaded version away.
            panel.look(cx);
            assert!(matches!(panel.state, State::Ready(_)));
            panel.press(cx);
            panel.press(cx);
            panel.look(cx);
        });
        window.run_until_parked();
        assert_eq!(asked(&answer), looked);
        assert_eq!(answer.handed.lock().unwrap().len(), 1);
    }

    #[gpui::test]
    fn a_copy_the_installer_did_not_put_there_only_tells_of_a_newer_version(
        cx: &mut TestAppContext,
    ) {
        for origin in [Origin::Source, Origin::Package] {
            cx.update(|cx| updates::learn(cx, origin, Settled::default()));
            let (answer, window) = offered(cx, "0.2.0");
            assert!(shown(window, "update-elsewhere") && shown(window, "release-notes"));
            assert!(!shown(window, "update"));
            // It looks again instead.
            click(window, "check-for-updates");
            assert_eq!(asked(&answer), 2);
            assert!(answer.fetched.lock().unwrap().is_empty());
        }
    }

    #[gpui::test]
    fn a_version_that_did_not_come_is_told_at_the_next_start(cx: &mut TestAppContext) {
        installed_copy(
            cx,
            Settled {
                failed: Some(Version::new(0, 2, 0)),
                before: None,
            },
        );
        let (answer, window) = window(cx, Answer::newer("0.2.0"));
        assert!(shown(
            window,
            "status:Version 0.2.0 could not be installed. Cronus runs as before"
        ));
        assert_eq!(asked(&answer), 0);

        // The keyboard is in the panel.
        window.simulate_keystrokes("escape");
        assert!(!shown(window, "version-panel"));
    }

    #[gpui::test]
    fn what_kept_it_from_coming_is_told_when_it_is_known(cx: &mut TestAppContext) {
        installed_copy(
            cx,
            Settled {
                failed: Some(Version::new(0, 2, 0)),
                before: None,
            },
        );
        cx.update(hold_up);
        let (_, window) = window(cx, Answer::none());

        assert!(shown(
            window,
            "status:Version 0.2.0 was not installed: Cronus is open somewhere else, in a window or a terminal. Close it and try again"
        ));
        let panel = window.debug_bounds("version-panel").unwrap();
        assert!(panel.top() > px(0.0) && panel.left() > px(0.0));
    }

    #[gpui::test]
    fn a_version_that_was_left_is_named_and_not_offered(cx: &mut TestAppContext) {
        installed_copy(cx, Settled::default());
        let (_, window) = window(cx, Answer::of(Outcome::Left(Version::new(0, 2, 0))));
        click(window, "version-item");
        click(window, "check-for-updates");

        assert!(shown(
            window,
            "status:Version 0.2.0 is the newest one, and you went back from it"
        ));
        assert!(!shown(window, "update"));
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
