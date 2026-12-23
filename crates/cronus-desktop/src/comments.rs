//! A tool of the development build: the person points at a part of the running window and says what
//! should change in it. The comment goes into a queue on the device, from which whoever changes the
//! interface takes it with `cargo comments`, and what was done comes back here as the answer.

use std::cell::{Cell, RefCell};
use std::io::Cursor;
use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

use cronus_commands::{Shown, Title};
use cronus_comments::{Comment, Place, Queue, State, Trouble};
use cronus_core::kept_file::Stamp;
use gpui::{
    AnyElement, App, AppContext as _, AvailableSpace, Bounds, Context, CursorStyle, Entity,
    FocusHandle, Global, InteractiveElement as _, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, ParentElement as _, Pixels, Point, Render, Role, ScrollEvent, Size,
    StatefulInteractiveElement as _, Styled as _, Subscription, Window, anchored, canvas, deferred,
    div, point, prelude::FluentBuilder as _, px,
};
use image::{ImageFormat, RgbaImage};

use crate::appearance::{self, Variant};
use crate::buttons::{button, main_button};
use crate::commands::{DEVTOOLS_COMMENT, Run};
use crate::icons::icon;
use crate::kit::{self, Words, tip};
use crate::language::{self, fitting, shown, title};
use crate::part::marks::{self, Mark};
use crate::theme;
use crate::title_strip::strip_button;

/// How often the queue is looked at for what was answered.
const LOOK_EVERY: Duration = Duration::from_millis(500);
/// Over everything else the window draws.
const ON_TOP: usize = 1_000_000;

// The sizes of the tool. They are not in the table of the style, for they are not of the product.
const FORM_WIDTH: f32 = 340.0;
/// The room beside a part that is enough for the form of a new comment.
const FORM_ROOM: f32 = 170.0;
const FORM_LINES: (usize, usize) = (3, 10);
const PIN: f32 = 18.0;
const LABEL_HEIGHT: f32 = 20.0;
/// How much of its colour the shade over the part under the pointer has.
const WASH: f32 = 0.16;

/// The name of the button in the title strip.
const BUTTON: &str = "comment-button";

const fn words(english: &'static str, russian: &'static str) -> Title<'static> {
    Title { english, russian }
}

const FIELD: Title = words("Comment", "Комментарий");
const HINT: Title = words("What should change here?", "Что здесь изменить?");
const CANCEL: Title = words("Cancel", "Отмена");
const SEND: Title = words("Send", "Отправить");
const REMOVE: Title = words("Remove", "Удалить");
const OPEN: Title = words("In the queue", "В очереди");
const TAKEN: Title = words("Being worked on", "В работе");
const DONE: Title = words("Done", "Сделано");
const FAILED: Title = words("It could not be saved", "Не удалось сохранить");
const WAITING: Title = words("waiting", "в очереди");

/// The queue of the application.
struct Kept(Queue);

impl Global for Kept {}

/// Names the queue. Without one, nothing can be sent.
pub(crate) fn start(cx: &mut App, queue: Option<Queue>) {
    match queue {
        Some(queue) => cx.set_global(Kept(queue)),
        None => tracing::warn!("no place for application data; comments cannot be kept"),
    }
}

fn queue(cx: &App) -> Option<Queue> {
    cx.try_global::<Kept>().map(|kept| kept.0.clone())
}

/// The comments of the window, and the mode in which parts are pointed at.
pub(crate) struct Comments {
    list: Vec<Comment>,
    seen: Stamp,
    mode: Option<Mode>,
    button: FocusHandle,
    /// The stops of the form after its field: remove, cancel and send.
    stops: [FocusHandle; 3],
}

/// Where each comment, by its number, was marked last.
type Pins = Rc<RefCell<Vec<(u32, Bounds<Pixels>)>>>;

/// What stands while the person points at parts.
struct Mode {
    pointer: Point<Pixels>,
    /// How many steps from the part under the pointer to those it stands in.
    out: usize,
    form: Option<Form>,
    /// Where the form and the numbers of the comments were drawn last.
    form_place: Rc<Cell<Option<Bounds<Pixels>>>>,
    pins: Pins,
    _escape: Subscription,
}

/// The form beside a part.
struct Form {
    /// The part, and after it those it stands in.
    path: Vec<Mark>,
    /// Where the part was pressed.
    at: Point<Pixels>,
    words: Words,
    /// The comment that is looked at, when it is not a new one.
    of: Option<Comment>,
    picture: Option<RgbaImage>,
    sending: bool,
    failed: bool,
    /// What had the focus before.
    before: Option<FocusHandle>,
}

impl Form {
    /// Whether there is something to send that was not sent yet.
    fn is_ready(&self, cx: &App) -> bool {
        let changed = self
            .of
            .as_ref()
            .is_none_or(|comment| comment.text != self.words.text(cx).trim());
        !self.sending && changed && !self.words.is_empty(cx)
    }
}

impl Comments {
    pub(crate) fn new(cx: &mut Context<Self>) -> Self {
        let mut comments = Self {
            list: Vec::new(),
            seen: None,
            mode: None,
            // No stop of the Tab key: the order of the product is the same in every build.
            button: cx.focus_handle(),
            stops: [cx.focus_handle(), cx.focus_handle(), cx.focus_handle()],
        };
        comments.look(cx);
        cx.spawn(async move |comments, cx| {
            loop {
                cx.background_executor().timer(LOOK_EVERY).await;
                if comments.update(cx, Self::look).is_err() {
                    return;
                }
            }
        })
        .detach();
        comments
    }

    /// Reads the queue when it was changed since.
    fn look(&mut self, cx: &mut Context<Self>) {
        let Some(queue) = queue(cx) else { return };
        let now = queue.stamp();
        if now == self.seen {
            return;
        }
        self.seen = now;
        match queue.list() {
            Ok(list) => self.list = list,
            Err(error) => tracing::warn!(%error, "the comments stay as they were read before"),
        }
        cx.notify();
    }

    /// Begins to point at parts, or ends it.
    pub(crate) fn toggle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.mode.is_some() {
            return self.leave(window, cx);
        }
        let (comments, here) = (cx.weak_entity(), window.window_handle());
        // Before anything else hears it: what lies under the tool stays as it is.
        let escape = cx.intercept_keystrokes(move |event, window, cx| {
            if event.keystroke.key == "escape" && window.window_handle() == here {
                cx.stop_propagation();
                _ = comments.update(cx, |comments, cx| comments.step_back(window, cx));
            }
        });
        self.mode = Some(Mode {
            pointer: window.mouse_position(),
            out: 0,
            form: None,
            form_place: Rc::default(),
            pins: Rc::default(),
            _escape: escape,
        });
        marks::note(cx, true);
        cx.notify();
    }

    fn leave(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_form(window, cx);
        self.mode = None;
        marks::note(cx, false);
        cx.notify();
    }

    /// Escape: leaves the form, and with none open the mode.
    fn step_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match &self.mode {
            Some(Mode { form: Some(_), .. }) => self.close_form(window, cx),
            _ => self.leave(window, cx),
        }
    }

    fn close_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mode) = &mut self.mode else { return };
        mode.form_place.set(None);
        if let Some(form) = mode.form.take() {
            if let Some(before) = form.before {
                window.focus(&before, cx);
            }
            cx.notify();
        }
    }

    /// The button that begins and ends the mode, for the title strip.
    pub(crate) fn button(&self, cx: &App) -> AnyElement {
        let name = title(cx, DEVTOOLS_COMMENT.title);
        let run = Run::new(DEVTOOLS_COMMENT.name);
        let waiting = self.list.iter().filter(|one| one.state != State::Done);
        let told = match waiting.count() {
            0 => name.to_owned(),
            count => format!("{name}, {}: {count}", title(cx, WAITING)),
        };
        let asks = run.clone();
        strip_button(
            BUTTON,
            "\u{e90a}",
            name,
            &self.button,
            self.mode.is_some(),
            cx,
        )
        .tooltip(tip(told, Some(&asks)))
        .on_click(move |_, window, cx| window.dispatch_action(Box::new(run.clone()), cx))
        .into_any_element()
    }

    /// What the window draws before its other parts. While the mode is on it hears the presses
    /// before they do, so that a press says which part is meant and does nothing else.
    pub(crate) fn listener(comments: &Entity<Self>, cx: &App) -> Option<impl IntoElement + use<>> {
        comments.read(cx).mode.as_ref()?;
        let comments = comments.clone();
        let heard = canvas(
            |_, _, cx| marks::forget(cx),
            move |_, (), window, _| {
                window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                    let taken = phase.capture()
                        && comments.update(cx, |comments, cx| comments.press(event, window, cx));
                    if taken {
                        window.prevent_default();
                        cx.stop_propagation();
                    }
                });
            },
        );
        Some(heard.absolute().size_0())
    }

    /// A press while the mode is on. Says whether it was for the tool; one in the form is for what
    /// stands there.
    fn press(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(mode) = &self.mode else { return false };
        let at = event.position;
        if mode.form_place.get().is_some_and(|form| form.contains(&at)) {
            return false;
        }
        if event.button != MouseButton::Left {
            return true;
        }
        let marks = marks::all(cx);
        let on_button = |mark: &Mark| mark.name == BUTTON && mark.bounds.contains(&at);
        if marks.iter().any(on_button) {
            self.leave(window, cx);
            return true;
        }
        // Begun words are not lost by a press beside them.
        if mode
            .form
            .as_ref()
            .is_some_and(|form| form.is_ready(cx) || form.sending)
        {
            return true;
        }
        let pinned = mode
            .pins
            .borrow()
            .iter()
            .rev()
            .find_map(|(number, pin)| pin.contains(&at).then_some(*number));
        let of = pinned.and_then(|number| self.list.iter().find(|one| one.number == number));
        let of = of.cloned();
        let path = match &of {
            Some(comment) => {
                let part = mark_of(comment, &marks);
                part.map(|part| vec![part.clone()]).unwrap_or_default()
            }
            None => self.pointed_at(at, &marks),
        };
        // Taken before the form lies over the window, and with the part still marked in it.
        let picture = window
            .render_to_image()
            .inspect_err(|error| tracing::warn!(%error, "a comment goes without a picture"))
            .ok();
        self.close_form(window, cx);
        if !path.is_empty() {
            self.open_form(path, at, of, picture, window, cx);
        }
        true
    }

    fn open_form(
        &mut self,
        path: Vec<Mark>,
        at: Point<Pixels>,
        of: Option<Comment>,
        picture: Option<RgbaImage>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let words = Words::new(FORM_LINES, window, cx, Self::send);
        if let Some(comment) = &of {
            words.set_text(comment.text.clone().into(), window, cx);
        }
        let before = window.focused(cx);
        window.focus(&words.focus(cx), cx);
        if let Some(mode) = &mut self.mode {
            mode.form = Some(Form {
                path,
                at,
                words,
                of,
                picture,
                sending: false,
                failed: false,
                before,
            });
        }
        cx.notify();
    }

    /// The part under the pointer or one of those around it, whichever the wheel came to, and after
    /// it those it stands in.
    fn pointed_at(&self, at: Point<Pixels>, marks: &[Mark]) -> Vec<Mark> {
        let out = self.mode.as_ref().map_or(0, |mode| mode.out);
        let mut path = marks::at(marks, at);
        path.drain(..out.min(path.len().saturating_sub(1)));
        path
    }

    fn move_pointer(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        let marks = marks::all(cx);
        if let Some(mode) = &mut self.mode {
            // Over another part the wheel begins anew.
            let part = |at| marks::at(&marks, at).first().map(|mark| mark.name.clone());
            if part(mode.pointer) != part(event.position) {
                mode.out = 0;
            }
            mode.pointer = event.position;
            cx.notify();
        }
    }

    fn turn_wheel(&mut self, event: &ScrollEvent, window: &mut Window, cx: &mut Context<Self>) {
        let turned = event.delta.pixel_delta(window.line_height()).y;
        let marks = marks::all(cx);
        if let Some(mode) = &mut self.mode {
            let farthest = marks::at(&marks, mode.pointer).len().saturating_sub(1);
            mode.out = if turned > px(0.0) {
                (mode.out + 1).min(farthest)
            } else {
                mode.out.min(farthest).saturating_sub(1)
            };
            cx.stop_propagation();
            cx.notify();
        }
    }

    /// Sends the words of the form: a new comment, or other words of one that is there.
    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let queue = queue(cx);
        let Some(form) = self.mode.as_mut().and_then(|mode| mode.form.as_mut()) else {
            return;
        };
        if !form.is_ready(cx) {
            return;
        }
        let Some(queue) = queue else {
            form.failed = true;
            return cx.notify();
        };
        (form.sending, form.failed) = (true, false);
        let text = form.words.text(cx).trim().to_owned();
        let picture = form.picture.clone();
        let of = form.of.as_ref().map(|comment| comment.number);
        let place = place(&form.path, window, cx);
        cx.notify();
        // A picture takes a while to be written.
        let kept = cx.background_spawn(async move {
            if let Some(number) = of {
                return queue.rewrite(number, &text);
            }
            let picture = picture.as_ref().and_then(encoded);
            queue.add(&text, place, picture.as_deref()).map(drop)
        });
        cx.spawn_in(window, async move |comments, cx| {
            let kept = kept.await;
            _ = comments.update_in(cx, |comments, window, cx| comments.sent(kept, window, cx));
        })
        .detach();
    }

    /// The end of sending: the form goes, or says that nothing was saved.
    fn sent(&mut self, kept: Result<(), Trouble>, window: &mut Window, cx: &mut Context<Self>) {
        self.look(cx);
        let form = self.mode.as_mut().and_then(|mode| mode.form.as_mut());
        // It may have been left in the meantime, and another one opened.
        let Some(form) = form.filter(|form| form.sending) else {
            if let Err(error) = kept {
                tracing::warn!(%error, "a comment was not kept");
            }
            return;
        };
        match kept {
            Ok(()) => self.close_form(window, cx),
            Err(error) => {
                tracing::warn!(%error, "a comment was not kept");
                (form.sending, form.failed) = (false, true);
                cx.notify();
            }
        }
    }

    fn remove(&mut self, number: u32, window: &mut Window, cx: &mut Context<Self>) {
        let removed = queue(cx).map(|queue| queue.remove(number));
        if let Some(Err(error)) = removed {
            tracing::warn!(%error, "a comment was not removed");
        }
        self.look(cx);
        self.close_form(window, cx);
    }
}

/// Where the part stands and how the window looks now.
fn place(path: &[Mark], window: &Window, cx: &App) -> Place {
    let Some((part, around)) = path.split_first() else {
        return Place::default();
    };
    let [left, top, width, height] = [
        part.bounds.left(),
        part.bounds.top(),
        part.bounds.size.width,
        part.bounds.size.height,
    ]
    .map(|length| f32::from(length).round());
    let whole = window.viewport_size();
    Place {
        part: part.name.to_string(),
        around: around.iter().map(|mark| mark.name.to_string()).collect(),
        file: written_in(part),
        line: part.source.line(),
        bounds: [left, top, width, height],
        window: [whole.width.into(), whole.height.into()],
        theme: appearance::theme(cx).code().into(),
        scheme: match appearance::variant(cx) {
            Variant::Dark => "dark",
            Variant::Light => "light",
        }
        .into(),
        language: match language::in_use(cx) {
            Shown::English => "en",
            Shown::Russian => "ru",
        }
        .into(),
    }
}

/// The source file of a part, from the root of the project.
fn written_in(mark: &Mark) -> String {
    mark.source.file().replace('\\', "/")
}

/// The part a comment is about, among those in sight. A text is known by what it says, so once the
/// comment on it was carried out it may say something else; then it is what the text stood in.
fn mark_of<'a>(comment: &Comment, marks: &'a [Mark]) -> Option<&'a Mark> {
    let place = &comment.place;
    let [left, top, ..] = place.bounds;
    let far = |mark: &&Mark| {
        let (across, down) = (mark.bounds.left() - px(left), mark.bounds.top() - px(top));
        f32::from(across).hypot(f32::from(down))
    };
    let nearest = |name: &str| {
        let named = marks.iter().filter(|mark| mark.name == name);
        named.min_by(|one, other| far(one).total_cmp(&far(other)))
    };
    let is_text = |name: &str| name.starts_with("text:");
    nearest(&place.part).or_else(|| {
        let around = place.around.iter().find(|name| !is_text(name))?;
        is_text(&place.part).then(|| nearest(around))?
    })
}

/// The picture as a file of the form PNG.
fn encoded(picture: &RgbaImage) -> Option<Vec<u8>> {
    let mut file = Cursor::new(Vec::new());
    picture
        .write_to(&mut file, ImageFormat::Png)
        .inspect_err(|error| tracing::warn!(%error, "a comment goes without its picture"))
        .ok()?;
    Some(file.into_inner())
}

/// What the tool draws over the window but for the form.
struct Sight {
    part: Option<Mark>,
    pins: Vec<(u32, State, Bounds<Pixels>)>,
}

impl Comments {
    /// What is drawn over the parts that stand in the window now.
    fn sight(&self, cx: &App) -> Option<Sight> {
        let mode = self.mode.as_ref()?;
        let marks = marks::all(cx);
        let part = match &mode.form {
            // It stays on the part that is commented, wherever that stands now.
            Some(form) => form.path.first().map(|part| {
                let same = |mark: &&Mark| mark.name == part.name && mark.source == part.source;
                let now = marks
                    .iter()
                    .filter(same)
                    .find(|mark| mark.bounds == part.bounds);
                now.unwrap_or(part).clone()
            }),
            None => self.pointed_at(mode.pointer, &marks).into_iter().next(),
        };
        let mut pins: Vec<(u32, State, Bounds<Pixels>)> = Vec::new();
        for comment in &self.list {
            let Some(mark) = mark_of(comment, &marks) else {
                continue;
            };
            let side = px(PIN);
            let mut pin = Bounds::new(
                point(
                    mark.bounds.right() - side / 2.0,
                    mark.bounds.top() - side / 2.0,
                ),
                gpui::size(side, side),
            );
            // Those of one part stand side by side.
            while pins.iter().any(|(.., taken)| taken.intersects(&pin)) {
                pin.origin.x -= side;
            }
            pins.push((comment.number, comment.state, pin));
        }
        Some(Sight { part, pins })
    }

    /// The form beside its part.
    fn form(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let mode = self.mode.as_ref()?;
        let form = mode.form.as_ref()?;
        let part = form.path.first()?;
        let palette = theme::palette(cx);
        let ready = form.is_ready(cx);
        let small = px(theme::text_small(cx));

        let field = form.words.element(
            "comment-words",
            title(cx, FIELD).into(),
            title(cx, HINT).into(),
            0,
            window,
            cx,
        );
        let field = div()
            .debug_selector(|| "comment-field".into())
            .flex()
            .py(px(theme::SPACE))
            .px(px(theme::SPACE + Words::side(Words::LINE, cx)))
            .rounded(px(theme::control_radius(cx)))
            .border(px(theme::LINE_THICKNESS))
            .border_color(palette.line)
            .bg(palette.control)
            .child(field);

        let [remove, cancel, send] = &self.stops;
        let number = form.of.as_ref().map(|comment| comment.number);
        let removing = number.map(|number| {
            button("comment-remove", title(cx, REMOVE), remove, cx).on_click(
                cx.listener(move |comments, _, window, cx| comments.remove(number, window, cx)),
            )
        });
        let buttons = div()
            .flex()
            .gap(px(theme::SPACE))
            .children(removing)
            .child(div().flex_1())
            .child(
                button("comment-cancel", title(cx, CANCEL), cancel, cx).on_click(
                    cx.listener(|comments, _, window, cx| comments.close_form(window, cx)),
                ),
            )
            .child(
                main_button("comment-send", title(cx, SEND), send, ready, cx).when(
                    ready,
                    |button| {
                        button.on_click(
                            cx.listener(|comments, _, window, cx| comments.send(window, cx)),
                        )
                    },
                ),
            );

        let told = form.of.as_ref().map(|comment| {
            let state = match comment.state {
                State::Open => OPEN,
                State::Taken => TAKEN,
                State::Done => DONE,
            };
            let state = format!("#{}  {}", comment.number, title(cx, state));
            let told = match &comment.answer {
                Some(answer) => format!("{state}: {answer}"),
                None => state,
            };
            shown(told).text_size(small)
        });
        let failed = form
            .failed
            .then(|| shown(title(cx, FAILED)).text_size(small));
        let mut stops = vec![form.words.focus(cx)];
        stops.extend(number.map(|_| remove.clone()));
        stops.push(cancel.clone());
        stops.extend(ready.then(|| send.clone()));

        let place = Rc::clone(&mode.form_place);
        let panel = kit::keep_keyboard(div().id("comment-form"), stops)
            .debug_selector(|| "comment-form".into())
            .role(Role::Dialog)
            .aria_label(title(cx, FIELD))
            .occlude()
            .cursor(CursorStyle::Arrow)
            .flex()
            .flex_col()
            .gap(px(theme::SPACE_WIDE))
            .w(px(FORM_WIDTH))
            .p(px(theme::SPACE_WIDE))
            .rounded(px(theme::block_radius(cx)))
            .border(px(theme::LINE_THICKNESS))
            .border_color(palette.line)
            .bg(palette.popup)
            .text_color(palette.text_primary)
            .text_size(px(theme::text_body(cx)))
            .child(
                fitting(called(part))
                    .text_size(small)
                    .text_color(palette.text_secondary),
            )
            .children(told)
            .child(field)
            .children(failed)
            .child(buttons)
            .child(
                canvas(
                    move |bounds, _, _| place.set(Some(bounds)),
                    |_, (), _, _| {},
                )
                .absolute()
                .inset_0(),
            );

        let (part, pressed, area) = (part.bounds, form.at, theme::content_area(window, cx));
        let mut panel = panel.into_any_element();
        // How high the form is, is known only once it was laid out.
        let placed = canvas(
            move |_, window, cx| {
                let size = panel.layout_as_root(AvailableSpace::min_size(), window, cx);
                panel.prepaint_at(beside(part, pressed, size, area), window, cx);
                panel
            },
            |_, mut panel, window, cx| panel.paint(window, cx),
        );
        Some(placed.absolute().size_0().into_any_element())
    }
}

/// Where a form of `size` stands: under its part when there is room for a new comment, else over
/// it, else where the part was pressed. It never leaves `area`, whose edges are those of the strips
/// of the window, also when it grows with its words.
fn beside(
    part: Bounds<Pixels>,
    pressed: Point<Pixels>,
    size: Size<Pixels>,
    area: Bounds<Pixels>,
) -> Point<Pixels> {
    let (gap, room) = (px(theme::SPACE), px(FORM_ROOM));
    let (first, last) = (
        area.origin + point(gap, gap),
        area.bottom_right() - point(gap + size.width, gap + size.height),
    );
    let (below, above) = (part.bottom() + gap, part.top() - gap);
    let at = if below + room <= area.bottom() - gap {
        point(part.left(), below)
    } else if above - room >= area.top() + gap {
        point(part.left(), above - size.height)
    } else {
        pressed + point(gap, gap)
    };
    point(at.x.min(last.x).max(first.x), at.y.min(last.y).max(first.y))
}

/// What a part is called and where it is written.
fn called(part: &Mark) -> String {
    let file = written_in(part);
    let file = Path::new(&file).file_name().unwrap_or_default();
    format!(
        "{}  ·  {}:{}",
        part.name,
        file.display(),
        part.source.line()
    )
}

/// The shade and the edge over a part, with what it is called.
fn highlight(part: &Mark, window: &Window, cx: &App) -> impl IntoElement + use<> {
    let palette = theme::palette(cx);
    let whole = window.viewport_size();
    let mut wash = palette.accent;
    wash.a = WASH;
    let Bounds { origin, size } = part.bounds;
    // Over the part, or in its top when there is no room over it; and towards the middle of the
    // window, where there is room for all of it.
    let top = origin.y - px(LABEL_HEIGHT);
    let label = div()
        .debug_selector(|| "comment-label".into())
        .absolute()
        .top(if top < px(0.0) { origin.y } else { top })
        .map(|label| {
            if origin.x < whole.width / 2.0 {
                label.left(origin.x)
            } else {
                label.right(whole.width - part.bounds.right())
            }
        })
        .max_w(whole.width / 2.0)
        .h(px(LABEL_HEIGHT))
        .flex()
        .items_center()
        .overflow_hidden()
        .whitespace_nowrap()
        .px(px(theme::SPACE))
        .rounded(px(theme::detail_radius(cx)))
        .bg(palette.popup)
        .border(px(theme::LINE_THICKNESS))
        .border_color(palette.accent)
        .text_size(px(theme::text_small(cx)))
        .text_color(palette.text_primary)
        .child(called(part));
    div()
        .child(
            div()
                .debug_selector(|| "comment-highlight".into())
                .absolute()
                .left(origin.x)
                .top(origin.y)
                .w(size.width)
                .h(size.height)
                .border(px(theme::LINE_THICKNESS))
                .border_color(palette.accent)
                .bg(wash),
        )
        .child(label)
}

/// The number of a comment at the corner of its part: filled while it waits, with an edge while it
/// is worked on, and with a tick once it is done.
fn pin(number: u32, state: State, place: Bounds<Pixels>, cx: &App) -> impl IntoElement + use<> {
    let palette = theme::palette(cx);
    let pin = div()
        .debug_selector(move || format!("comment-pin-{number}-{state}"))
        .absolute()
        .left(place.origin.x)
        .top(place.origin.y)
        .size(place.size.width)
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .border(px(theme::LINE_THICKNESS))
        .text_size(px(theme::PROJECT_NOTE));
    match state {
        State::Open => pin
            .border_color(palette.accent)
            .bg(palette.accent)
            .text_color(palette.ground)
            .child(number.to_string()),
        State::Taken => pin
            .border_color(palette.accent)
            .bg(palette.popup)
            .text_color(palette.text_primary)
            .child(number.to_string()),
        State::Done => pin
            .border_color(palette.line)
            .bg(palette.popup)
            .text_color(palette.text_primary)
            .child(icon("\u{e73e}", theme::PROJECT_NOTE, cx)),
    }
}

impl Render for Comments {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let whole = window.viewport_size();
        let layer = div().absolute();
        let Some(mode) = &self.mode else {
            return layer;
        };
        let pins = Rc::clone(&mode.pins);
        let comments = cx.entity();
        // Where the parts stand is known once all of them were laid out, and that is now, for the
        // tool comes last.
        let sight = canvas(
            move |_, window, cx| {
                let sight = comments.read(cx).sight(cx)?;
                *pins.borrow_mut() = sight.pins.iter().map(|(of, _, at)| (*of, *at)).collect();
                let part = sight.part.as_ref();
                let mut drawn = div()
                    .size_full()
                    .children(part.map(|part| highlight(part, window, cx)))
                    .children(
                        sight
                            .pins
                            .iter()
                            .map(|(of, state, at)| pin(*of, *state, *at, cx)),
                    )
                    .into_any_element();
                let room = whole.map(AvailableSpace::Definite);
                drawn.prepaint_as_root(Point::default(), room, window, cx);
                Some(drawn)
            },
            |_, drawn, window, cx| {
                if let Some(mut drawn) = drawn {
                    drawn.paint(window, cx);
                }
            },
        );
        let form = self.form(window, cx);
        layer.child(
            deferred(
                anchored().position(Point::default()).child(
                    div()
                        .id("comments")
                        .occlude()
                        .cursor(CursorStyle::Crosshair)
                        .on_mouse_move(cx.listener(Self::move_pointer))
                        .on_scroll(cx.listener(Self::turn_wheel))
                        .font_family(crate::interface::text_font(cx))
                        .w(whole.width)
                        .h(whole.height)
                        .child(sight.absolute().size_0())
                        .children(form),
                ),
            )
            .with_priority(ON_TOP),
        )
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::{fs, process};

    use cronus_comments::{Comment, Queue, State};
    use gpui::{
        Bounds, KeyUpEvent, Keystroke, Modifiers, MouseButton, Pixels, ScrollDelta, ScrollEvent,
        TestAppContext, VisualTestContext, point, px, size,
    };

    use super::LOOK_EVERY;
    use crate::commands::{self, PROJECT_CREATE, Run};
    use crate::kit;
    use crate::shading::{is_filled, point_at};
    use crate::shell::Shell;
    use crate::shortcuts;
    use crate::theme;

    /// The queue of one test, whose folder is removed when the test ends.
    struct Kept {
        folder: PathBuf,
        queue: Queue,
    }

    impl Kept {
        fn new(name: &str) -> Self {
            let folder = std::env::temp_dir().join(format!("cronus-tool-{}-{name}", process::id()));
            fs::create_dir_all(&folder).unwrap();
            Self {
                queue: Queue::at(folder.join("comments.json")),
                folder,
            }
        }

        fn only(&self) -> Comment {
            let mut list = self.queue.list().unwrap();
            assert_eq!(list.len(), 1);
            list.remove(0)
        }
    }

    impl Drop for Kept {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.folder);
        }
    }

    /// The window with the mode off.
    fn window<'a>(cx: &'a mut TestAppContext, kept: &Kept) -> &'a mut VisualTestContext {
        cx.update(|cx| {
            kit::init(cx);
            commands::start(cx);
            shortcuts::bind(cx);
            super::start(cx, Some(kept.queue.clone()));
        });
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));
        window.simulate_resize(size(px(1280.0), px(800.0)));
        window
    }

    fn bounds(window: &mut VisualTestContext, part: &'static str) -> Bounds<Pixels> {
        window
            .debug_bounds(part)
            .unwrap_or_else(|| panic!("{part}"))
    }

    fn shown(window: &mut VisualTestContext, part: &'static str) -> bool {
        window.debug_bounds(part).is_some()
    }

    fn settle(window: &mut VisualTestContext) {
        window.run_until_parked();
        window.update(|window, _| window.refresh());
        window.run_until_parked();
    }

    fn click(window: &mut VisualTestContext, part: &'static str) {
        let at = bounds(window, part).center();
        window.simulate_click(at, Modifiers::default());
        settle(window);
    }

    /// Points at a part of the window with the mode on.
    fn hover(window: &mut VisualTestContext, part: &'static str) {
        let at = bounds(window, part).center();
        point_at(window, at);
    }

    fn begin(window: &mut VisualTestContext) {
        window.simulate_keystrokes("ctrl-alt-c");
        settle(window);
    }

    fn turn(window: &mut VisualTestContext, at: Bounds<Pixels>, by: f32) {
        window.simulate_event(ScrollEvent {
            position: at.center(),
            delta: ScrollDelta::Pixels(point(px(0.0), px(by))),
            ..Default::default()
        });
        settle(window);
    }

    #[gpui::test]
    fn a_comment_on_a_part_is_sent_with_the_place_it_is_written_in(cx: &mut TestAppContext) {
        let kept = Kept::new("sent");
        let window = window(cx, &kept);
        begin(window);

        // The press says which part is meant, and the settings stay closed.
        click(window, "settings-button");
        assert!(shown(window, "comment-form") && !shown(window, "settings-page"));
        window.simulate_input("Make it bigger");
        window.simulate_keystrokes("shift-enter");
        window.simulate_input("and rounder");
        window.simulate_keystrokes("enter");
        settle(window);

        assert!(!shown(window, "comment-form"));
        let comment = kept.only();
        assert_eq!(comment.text, "Make it bigger\nand rounder");
        assert_eq!(comment.state, State::Open);
        let place = comment.place;
        assert_eq!(place.part, "settings-button");
        assert_eq!(place.around, ["title-strip"]);
        assert!(
            place.file.ends_with("cronus-desktop/src/title_strip.rs"),
            "{}",
            place.file
        );
        assert!(place.line > 0);
        assert_eq!(place.window, [1280.0, 800.0]);
        // The gear stands before the three buttons of the window.
        let (high, parts) = window.update(|_, cx| {
            (
                crate::theme::title_strip_height(cx),
                crate::sheet::title_strip(cx),
            )
        });
        let button = parts.button.width.unwrap_or(high);
        let caption = parts.window_button.width.unwrap_or(high);
        let left = 1280.0 - 3.0 * caption - button;
        assert_eq!(place.bounds, [left, 0.0, button, high]);
        assert_eq!(
            [place.theme, place.scheme, place.language],
            ["cronus", "light", "en"]
        );
        // The number of the comment stands at the part, and the mode goes on.
        assert!(shown(window, "comment-pin-1-open"));
    }

    #[gpui::test]
    fn the_part_under_the_pointer_is_marked_and_the_wheel_goes_to_those_around(
        cx: &mut TestAppContext,
    ) {
        let kept = Kept::new("wheel");
        let window = window(cx, &kept);
        let entry = bounds(window, "feature-Kanban");
        begin(window);
        // Beside the words of the entry, which are a part of their own.
        point_at(window, entry.origin + point(px(4.0), px(4.0)));
        assert_eq!(bounds(window, "comment-highlight"), entry);

        let panel = bounds(window, "project-panel");
        let entry_top = Bounds::new(entry.origin, size(px(8.0), px(8.0)));
        turn(window, entry_top, 20.0);
        let around = bounds(window, "comment-highlight");
        assert!(around != entry && around.size.height >= entry.size.height);
        for _ in 0..20 {
            turn(window, entry_top, 20.0);
        }
        // The farthest is the content of the window, and the wheel comes back from there at once.
        assert_eq!(
            bounds(window, "comment-highlight"),
            bounds(window, "content")
        );
        for _ in 0..20 {
            turn(window, entry_top, -20.0);
        }
        assert_eq!(bounds(window, "comment-highlight"), entry);
        assert!(panel.contains(&entry.center()));

        // Over another part it begins from that one.
        turn(window, entry_top, 20.0);
        hover(window, "settings-button");
        assert_eq!(
            bounds(window, "comment-highlight"),
            bounds(window, "settings-button")
        );

        // A button of the library is a part too.
        hover(window, "tab-add");
        assert_eq!(
            bounds(window, "comment-highlight"),
            bounds(window, "tab-add")
        );
    }

    #[gpui::test]
    fn escape_leaves_the_form_and_then_the_mode_and_nothing_under_them(cx: &mut TestAppContext) {
        let kept = Kept::new("escape");
        let window = window(cx, &kept);
        window.simulate_keystrokes("ctrl-,");
        let hover_shade = window.update(|_, cx| theme::palette(cx).hover);
        begin(window);
        point_at(window, point(px(640.0), px(400.0)));
        assert!(is_filled(window, "comment-button", hover_shade));

        click(window, "settings-section-Appearance");
        assert!(shown(window, "comment-form"));
        window.simulate_keystrokes("escape");
        settle(window);
        assert!(!shown(window, "comment-form") && shown(window, "comment-highlight"));

        window.simulate_keystrokes("escape");
        settle(window);
        assert!(!shown(window, "comment-highlight") && shown(window, "settings-page"));
        point_at(window, point(px(640.0), px(400.0)));
        assert!(!is_filled(window, "comment-button", hover_shade));

        // And the keys do again what they did before.
        window.simulate_keystrokes("escape");
        settle(window);
        assert!(!shown(window, "settings-page"));
    }

    #[gpui::test]
    fn the_button_begins_and_ends_the_mode(cx: &mut TestAppContext) {
        let kept = Kept::new("button");
        let window = window(cx, &kept);
        let (button, gear) = (
            bounds(window, "comment-button"),
            bounds(window, "settings-button"),
        );
        assert_eq!((button.right(), button.size), (gear.left(), gear.size));

        click(window, "comment-button");
        hover(window, "settings-button");
        assert!(shown(window, "comment-highlight"));
        click(window, "comment-button");
        assert!(!shown(window, "comment-highlight"));

        click(window, "settings-button");
        assert!(shown(window, "settings-page"));
    }

    #[gpui::test]
    fn an_open_menu_a_dialog_and_the_palette_are_commented_too(cx: &mut TestAppContext) {
        let kept = Kept::new("over");
        let window = window(cx, &kept);

        click(window, "project-help");
        begin(window);
        click(window, "entry:Documentation");
        window.simulate_input("menu");
        window.simulate_keystrokes("enter");
        settle(window);
        // The entry did nothing, and its menu stays for the next comment.
        assert_eq!(window.cx.opened_url(), None);
        assert!(shown(window, "entry:Documentation"));
        // A press beside it, which would close it otherwise, is for the tool as well.
        click(window, "feature-Kanban");
        assert!(shown(window, "comment-form") && shown(window, "entry:Documentation"));
        window.simulate_keystrokes("escape escape escape");

        window.dispatch_action(Run::new(PROJECT_CREATE.name));
        begin(window);
        click(window, "new-project-cancel");
        window.simulate_input("dialog");
        window.simulate_keystrokes("enter");
        settle(window);
        assert!(shown(window, "new-project"));
        window.simulate_keystrokes("escape escape");
        settle(window);

        window.simulate_keystrokes("ctrl-shift-p");
        begin(window);
        click(window, "found-settings.open");
        window.simulate_input("palette");
        window.simulate_keystrokes("enter");
        settle(window);

        let list = kept.queue.list().unwrap();
        let told: Vec<_> = list
            .iter()
            .map(|one| (one.text.as_str(), one.place.part.as_str()))
            .collect();
        assert_eq!(told[0], ("menu", "entry:Documentation"));
        // A press lands on the words of what is pressed.
        assert_eq!(told[1], ("dialog", "text:Cancel"));
        assert_eq!(list[1].place.around[0], "new-project-cancel");
        assert_eq!(told[2].0, "palette");
        assert!(list[2].place.around.contains(&"command-palette".to_owned()));
    }

    #[gpui::test]
    fn the_answer_comes_to_the_window_and_other_words_ask_again(cx: &mut TestAppContext) {
        let kept = Kept::new("answer");
        let window = window(cx, &kept);
        begin(window);
        click(window, "settings-button");
        window.simulate_input("Bigger");
        window.simulate_keystrokes("enter");
        settle(window);

        kept.queue.take(1).unwrap();
        window.executor().advance_clock(LOOK_EVERY);
        settle(window);
        assert!(shown(window, "comment-pin-1-taken"));
        kept.queue.finish(1, "It is 40 px now").unwrap();
        window.executor().advance_clock(LOOK_EVERY);
        settle(window);

        click(window, "comment-pin-1-done");
        assert!(shown(window, "text:#1  Done: It is 40 px now"));
        // The same words are not sent again.
        window.simulate_keystrokes("enter");
        settle(window);
        assert_eq!(kept.only().state, State::Done);
        window.simulate_keystrokes("end");
        window.simulate_input(" still");
        window.simulate_keystrokes("enter");
        settle(window);
        let comment = kept.only();
        assert_eq!(
            (comment.text.as_str(), comment.state),
            ("Bigger still", State::Open)
        );

        click(window, "comment-pin-1-open");
        click(window, "comment-remove");
        assert!(kept.queue.list().unwrap().is_empty());
        assert!(!shown(window, "comment-form") && !shown(window, "comment-pin-1-open"));
    }

    #[gpui::test]
    fn a_comment_on_a_text_is_found_after_the_text_was_changed(cx: &mut TestAppContext) {
        let kept = Kept::new("text");
        let window = window(cx, &kept);
        begin(window);
        click(window, "text:Kanban");
        window.simulate_input("Call it Board");
        window.simulate_keystrokes("enter");
        settle(window);
        assert_eq!(kept.only().place.part, "text:Kanban");

        window.update(|_, cx| {
            crate::language::choose(cx, crate::language::LanguageChoice::Russian);
        });
        settle(window);
        let (pin, entry) = (
            bounds(window, "comment-pin-1-open"),
            bounds(window, "feature-Kanban"),
        );
        assert_eq!(pin.center(), point(entry.right(), entry.top()));
    }

    #[gpui::test]
    fn begun_words_are_not_lost_by_a_press_beside_them(cx: &mut TestAppContext) {
        let kept = Kept::new("begun");
        let window = window(cx, &kept);
        begin(window);
        click(window, "settings-button");
        let first = bounds(window, "comment-form");
        // With nothing begun the press goes over to another part.
        click(window, "project-help");
        assert_ne!(bounds(window, "comment-form"), first);

        window.simulate_input("begun");
        settle(window);
        let form = bounds(window, "comment-form");
        click(window, "settings-button");
        assert_eq!(bounds(window, "comment-form"), form);
        click(window, "comment-send");
        assert_eq!(kept.only().text, "begun");
        assert_eq!(kept.only().place.part, "project-help");

        click(window, "settings-button");
        click(window, "comment-cancel");
        assert!(!shown(window, "comment-form"));
        assert_eq!(kept.queue.list().unwrap().len(), 1);
    }

    #[gpui::test]
    fn the_form_lies_between_the_strips_wherever_its_part_is(cx: &mut TestAppContext) {
        let kept = Kept::new("place");
        let window = window(cx, &kept);
        for whole in [size(px(1280.0), px(800.0)), size(px(640.0), px(400.0))] {
            window.simulate_resize(whole);
            settle(window);
            let content = bounds(window, "content");
            for part in [
                "logo",
                "Close",
                "tab-pinned",
                "project-help",
                "version-item",
                "feature-heading",
            ] {
                let part = if part == "feature-heading" {
                    "project-content"
                } else {
                    part
                };
                begin(window);
                click(window, part);
                let form = bounds(window, "comment-form");
                assert!(form.top() >= content.top(), "{part} {form:?}");
                assert!(form.bottom() <= content.bottom(), "{part} {form:?}");
                assert!(form.left() >= content.left(), "{part} {form:?}");
                assert!(form.right() <= content.right(), "{part} {form:?}");

                for _ in 0..10 {
                    window.simulate_keystrokes("shift-enter");
                }
                settle(window);
                let grown = bounds(window, "comment-form");
                assert!(grown.size.height > form.size.height, "{part}");
                assert!(grown.top() >= content.top(), "{part} {grown:?}");
                assert!(grown.bottom() <= content.bottom(), "{part} {grown:?}");
                window.simulate_keystrokes("escape escape");
                settle(window);
            }
        }
    }

    #[gpui::test]
    fn the_keyboard_stays_in_the_form(cx: &mut TestAppContext) {
        let kept = Kept::new("keys");
        let window = window(cx, &kept);
        begin(window);
        click(window, "settings-button");
        window.simulate_input("words");
        // Cancel, Send, and round to the field, where more is typed.
        window.simulate_keystrokes("tab tab tab");
        window.simulate_input(" more");
        window.simulate_keystrokes("shift-tab enter");
        window.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse("enter").unwrap(),
        });
        settle(window);
        assert_eq!(kept.only().text, "words more");
    }

    #[gpui::test]
    fn a_comment_that_cannot_be_kept_stays_in_the_form(cx: &mut TestAppContext) {
        let kept = Kept::new("failed");
        let window = window(cx, &kept);
        fs::write(kept.folder.join("comments.json"), "{\"comments\": [").unwrap();
        begin(window);
        click(window, "settings-button");
        window.simulate_input("words");
        window.simulate_keystrokes("enter");
        settle(window);
        assert!(shown(window, "comment-form"));
        assert!(shown(window, "text:It could not be saved"));

        fs::remove_file(kept.folder.join("comments.json")).unwrap();
        window.simulate_keystrokes("enter");
        settle(window);
        assert!(!shown(window, "comment-form"));
        assert_eq!(kept.only().text, "words");
    }

    #[gpui::test]
    fn the_other_buttons_of_the_mouse_do_nothing_while_the_mode_is_on(cx: &mut TestAppContext) {
        let kept = Kept::new("other");
        let window = window(cx, &kept);
        begin(window);
        let at = bounds(window, "tab-pinned").center();
        window.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
        window.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
        settle(window);
        assert!(!window.update(|_, cx| kit::is_menu_open(cx)));
        assert!(!shown(window, "comment-form"));
    }
}
