//! The dialog that creates a project: its name, the folder it is made in, and what will be made or
//! why it cannot be.

use std::path::PathBuf;

use gpui::{
    Context, EventEmitter, FocusHandle, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Role, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::ask_folder::ask;
use crate::buttons::{button, main_button};
use crate::icons::icon;
use crate::kit::{self, Asked, Field};
use crate::language::{Text, fitting, shown, text};
use crate::new_project::{self, Refusal};
use crate::part::Part as _;
use crate::projects_folder;
use crate::sheet::{self, StyledBy as _};
use crate::theme;

/// How the dialog ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Answer {
    Left,
    /// The folder of the project that was made.
    Created(PathBuf),
}

/// The open dialog. It is made anew at every opening and asks to be let go by its answer.
pub(crate) struct ProjectDialog {
    focus: FocusHandle,
    name: Field,
    choose: FocusHandle,
    cancel: FocusHandle,
    create: FocusHandle,
    /// The folder the project is made in.
    folder: PathBuf,
    /// The folder of the project itself, or why there can be none.
    place: Result<PathBuf, Refusal>,
    /// The system did not make the folder that stands in `place`.
    failed: bool,
    /// What had the focus when the dialog opened.
    before: Option<FocusHandle>,
}

impl EventEmitter<Answer> for ProjectDialog {}

impl ProjectDialog {
    /// Opens with an empty name, which takes the focus, and the folder where projects are kept.
    pub(crate) fn open(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let before = window.focused(cx);
        let name = Field::heard(window, cx, Self::look);
        window.focus(&name.focus(cx), cx);
        let folder = projects_folder::current(cx);
        Self {
            focus: cx.focus_handle(),
            name,
            choose: cx.focus_handle(),
            cancel: cx.focus_handle(),
            create: cx.focus_handle(),
            place: new_project::place(&folder, ""),
            folder,
            failed: false,
            before,
        }
    }

    /// What the focus goes back to.
    pub(crate) fn before(&self) -> Option<&FocusHandle> {
        self.before.as_ref()
    }

    /// Looks at the name and the folder anew.
    fn look(&mut self, cx: &mut Context<Self>) {
        self.place = new_project::place(&self.folder, &self.name.text(cx));
        self.failed = false;
        cx.notify();
    }

    fn choose_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let start = Some(self.folder.clone()).filter(|folder| folder.is_dir());
        let asked = ask(Text::ChooseFolderPrompt, start, false, window, cx);
        cx.spawn_in(window, async move |dialog, cx| {
            let Some(folder) = asked.await.pop() else {
                return;
            };
            // The dialog may have been left in the meantime.
            _ = dialog.update_in(cx, |dialog, window, cx| {
                dialog.folder = folder;
                dialog.look(cx);
                window.focus(&dialog.name.focus(cx), cx);
            });
        })
        .detach();
    }

    /// Makes the project, when there can be one. What was free when the name was typed may be taken
    /// by now, so that is looked at once more.
    fn create(&mut self, cx: &mut Context<Self>) {
        self.look(cx);
        let Ok(place) = self.place.clone() else {
            return;
        };
        match new_project::create(&place) {
            Ok(()) => cx.emit(Answer::Created(place)),
            Err(error) => {
                tracing::warn!(%error, "the folder of a new project could not be made");
                self.failed = true;
            }
        }
    }

    /// Enter: what the keyboard is on, and in the field the making of the project.
    fn confirm(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.choose.is_focused(window) {
            self.choose_folder(window, cx);
        } else if self.cancel.is_focused(window) {
            cx.emit(Answer::Left);
        } else {
            self.create(cx);
        }
    }

    /// What will be made, or why nothing can be.
    fn outcome(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let (words, place) = match &self.place {
            Ok(_) if self.failed => (Text::ProjectNotCreated, None),
            Ok(place) => (Text::ProjectWillBeAt, Some(place.display().to_string())),
            Err(refusal) => {
                let words = match refusal {
                    Refusal::Folder => Text::ProjectNeedsFolder,
                    Refusal::Blank => Text::ProjectNeedsName,
                    Refusal::Sign => Text::ProjectNameSign,
                    Refusal::Dot => Text::ProjectNameDot,
                    Refusal::Device => Text::ProjectNameDevice,
                    Refusal::Long => Text::ProjectNameLong,
                    Refusal::Taken => Text::ProjectNameTaken,
                };
                (words, None)
            }
        };
        let is_trouble = place.is_none() && self.place != Err(Refusal::Blank);
        let words = text(cx, words);
        let read = match &place {
            Some(place) => format!("{words} {place}"),
            None => words.to_owned(),
        };
        let palette = theme::palette(cx);
        let parts = sheet::dialog(cx);
        let sign = parts.trouble.text_size.unwrap_or(theme::SIDE_GLYPH);
        div()
            .id("new-project-outcome")
            .part(|| "new-project-outcome".into())
            .role(Role::Status)
            .aria_label(read)
            .flex()
            .items_center()
            .styled_by(&parts.outcome)
            .text_size(px(theme::text_small(cx)))
            .text_color(palette.text_secondary)
            .when(is_trouble, |line| {
                line.text_color(palette.text_primary).child(
                    div()
                        .part(|| "new-project-trouble".into())
                        .flex_none()
                        .child(icon("\u{e7ba}", sign, cx)),
                )
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(shown(words))
                    // A path of one line, however long, so that the dialog fits the smallest window.
                    .children(place.map(fitting)),
            )
    }
}

impl Render for ProjectDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        let title = text(cx, Text::CreateProject);
        let is_ready = self.place.is_ok();
        let parts = sheet::dialog(cx);
        let label = |words: Text| {
            shown(text(cx, words))
                .text_size(px(theme::text_small(cx)))
                .text_color(palette.text_secondary)
        };
        let block = || div().flex().flex_col().styled_by(&parts.field);

        let content = div()
            .flex()
            .flex_col()
            .styled_by(&parts.body)
            .child(
                shown(title)
                    .text_size(px(theme::text_card_heading(cx)))
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(
                block()
                    .child(label(Text::NewProjectName))
                    .child(self.name.element(
                        "new-project-name",
                        text(cx, Text::NewProjectName).into(),
                        0,
                        cx,
                    )),
            )
            .child(
                block().child(label(Text::NewProjectFolder)).child(
                    div()
                        .flex()
                        .items_center()
                        .styled_by(&parts.row)
                        .child(
                            fitting(self.folder.display().to_string())
                                .part(|| "new-project-folder".into())
                                .flex_1(),
                        )
                        .child(
                            button(
                                "new-project-choose",
                                text(cx, Text::ChooseFolder),
                                &self.choose,
                                cx,
                            )
                            .on_click(cx.listener(
                                |dialog, _, window, cx| {
                                    dialog.choose_folder(window, cx);
                                },
                            )),
                        ),
                ),
            )
            .child(self.outcome(cx))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .styled_by(&parts.buttons)
                    .child(
                        button(
                            "new-project-cancel",
                            text(cx, Text::Cancel),
                            &self.cancel,
                            cx,
                        )
                        .on_click(cx.listener(|_, _, _, cx| cx.emit(Answer::Left))),
                    )
                    .child(
                        main_button(
                            "new-project-create",
                            text(cx, Text::Create),
                            &self.create,
                            is_ready,
                            cx,
                        )
                        .when(is_ready, |button| {
                            button.on_click(cx.listener(|dialog, _, _, cx| dialog.create(cx)))
                        }),
                    ),
            );

        let mut stops = vec![
            self.name.focus(cx),
            self.choose.clone(),
            self.cancel.clone(),
        ];
        if is_ready {
            stops.push(self.create.clone());
        }
        let (confirming, leaving) = (cx.weak_entity(), cx.weak_entity());
        let asked = Asked {
            id: "new-project",
            name: title.into(),
            area: theme::content_area(window, cx),
            stops,
            confirmed: move |window: &mut Window, cx: &mut gpui::App| {
                _ = confirming.update(cx, |dialog, cx| dialog.confirm(window, cx));
            },
            left: move |_: &mut Window, cx: &mut gpui::App| {
                _ = leaving.update(cx, |_, cx| cx.emit(Answer::Left));
            },
        };
        kit::dialog(asked, &self.focus, content, window, cx)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use gpui::{
        Entity, KeyUpEvent, Keystroke, Modifiers, TestAppContext, VisualTestContext, px, size,
    };

    use crate::ask_folder::Started;
    use crate::commands::{self, PROJECT_CREATE, Run, SETTINGS_OPEN};
    use crate::interface::{self, TabsPlace};
    use crate::projects_folder;
    use crate::shading::{is_filled, point_at};
    use crate::shell::Shell;
    use crate::shortcuts;
    use crate::theme;

    /// A folder of one test, removed when the test ends.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("cronus-dialog-{}-{name}", std::process::id()));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// The window of an application whose projects are kept in `folder`.
    fn window<'a>(
        cx: &'a mut TestAppContext,
        folder: &Path,
    ) -> (Entity<Shell>, &'a mut VisualTestContext) {
        cx.update(|cx| {
            crate::kit::init(cx);
            commands::start(cx);
            shortcuts::bind(cx);
            projects_folder::set_chosen(cx, Some(folder.to_path_buf()));
        });
        let (shell, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));
        window.simulate_resize(size(px(1280.0), px(800.0)));
        (shell, window)
    }

    fn shown(window: &mut VisualTestContext, part: &'static str) -> bool {
        window.debug_bounds(part).is_some()
    }

    fn click(window: &mut VisualTestContext, part: &'static str) {
        let bounds = window.debug_bounds(part).unwrap();
        window.simulate_click(bounds.center(), Modifiers::default());
        window.run_until_parked();
    }

    /// A key that is pressed and let go.
    fn press(window: &mut VisualTestContext, key: &'static str) {
        window.simulate_keystrokes(key);
        if let Ok(keystroke) = Keystroke::parse(key) {
            window.simulate_event(KeyUpEvent { keystroke });
        }
        window.run_until_parked();
    }

    fn is_empty(folder: &Path) -> bool {
        fs::read_dir(folder).unwrap().next().is_none()
    }

    #[gpui::test]
    fn a_name_and_enter_make_the_folder_and_show_the_project(cx: &mut TestAppContext) {
        let folder = Folder::new("enter");
        let (_, window) = window(cx, &folder.0);
        // The tabs are in the main view, so the settings are left for the new project.
        window.dispatch_action(Run::new(SETTINGS_OPEN.name));

        window.simulate_keystrokes("ctrl-shift-n");
        assert!(shown(window, "new-project"));
        window.simulate_input(" orion ");
        assert!(is_empty(&folder.0));
        press(window, "enter");

        assert!(folder.0.join("orion").is_dir());
        assert!(!shown(window, "new-project") && !shown(window, "settings-page"));
        assert!(shown(window, "tab-orion"));
        assert!(shown(window, "text:orion"));
    }

    #[gpui::test]
    fn the_button_makes_the_project_only_when_there_can_be_one(cx: &mut TestAppContext) {
        let folder = Folder::new("button");
        fs::create_dir(folder.0.join("taken")).unwrap();
        fs::write(folder.0.join("taken").join("kept.txt"), "words").unwrap();
        let (_, window) = window(cx, &folder.0);
        window.dispatch_action(Run::new(PROJECT_CREATE.name));

        // Without a name nothing is wrong yet, but there is nothing to make either.
        assert!(!shown(window, "new-project-trouble"));
        click(window, "new-project-create");
        press(window, "enter");
        assert!(shown(window, "new-project"));

        window.simulate_input("taken");
        assert!(shown(window, "new-project-trouble"));
        click(window, "new-project-create");
        press(window, "enter");
        assert!(shown(window, "new-project") && !shown(window, "tab-taken"));
        assert_eq!(fs::read_dir(&folder.0).unwrap().count(), 1);
        let kept = folder.0.join("taken").join("kept.txt");
        assert_eq!(fs::read_to_string(kept).unwrap(), "words");

        window.simulate_input("-not");
        assert!(!shown(window, "new-project-trouble"));
        click(window, "new-project-create");
        assert!(folder.0.join("taken-not").is_dir());
        assert!(shown(window, "tab-taken-not") && !shown(window, "new-project"));
    }

    #[gpui::test]
    fn a_name_taken_while_the_dialog_is_open_is_not_touched(cx: &mut TestAppContext) {
        let folder = Folder::new("meantime");
        let (_, window) = window(cx, &folder.0);
        window.simulate_keystrokes("ctrl-shift-n");
        window.simulate_input("orion");
        assert!(!shown(window, "new-project-trouble"));

        fs::create_dir(folder.0.join("orion")).unwrap();
        press(window, "enter");

        assert!(shown(window, "new-project-trouble") && !shown(window, "tab-orion"));
    }

    #[gpui::test]
    fn a_folder_that_cannot_be_made_is_said_and_the_dialog_stays(cx: &mut TestAppContext) {
        let folder = Folder::new("fails");
        // A file stands where the folder of the projects should be.
        fs::write(folder.0.join("file"), "").unwrap();
        let (_, window) = window(cx, &folder.0.join("file"));
        window.simulate_keystrokes("ctrl-shift-n");
        window.simulate_input("orion");
        assert!(!shown(window, "new-project-trouble"));

        press(window, "enter");

        assert!(shown(window, "new-project-trouble") && !shown(window, "tab-orion"));
        // Another name is looked at anew.
        window.simulate_input("s");
        assert!(!shown(window, "new-project-trouble"));
    }

    #[gpui::test]
    fn another_folder_is_for_this_project_only(cx: &mut TestAppContext) {
        let folder = Folder::new("other");
        let other = folder.0.join("other");
        fs::create_dir(&other).unwrap();
        let (_, window) = window(cx, &folder.0);
        window.simulate_keystrokes("ctrl-shift-n");
        window.simulate_input("orion");

        // Leaving the choice changes nothing.
        click(window, "new-project-choose");
        window.simulate_path_prompt_response(|_| None);
        window.run_until_parked();
        click(window, "new-project-choose");
        window.update(|_, cx| {
            assert_eq!(cx.global::<Started>().0.as_ref(), Some(&folder.0));
        });
        window.simulate_path_prompt_response(|options| {
            assert!(options.directories && !options.multiple && !options.files);
            Some(vec![other.clone()])
        });
        window.run_until_parked();
        // The keyboard is back on the name, which stays.
        press(window, "enter");

        assert!(other.join("orion").is_dir() && !folder.0.join("orion").exists());
        window.update(|_, cx| assert_eq!(projects_folder::current(cx), folder.0));
    }

    #[gpui::test]
    fn leaving_the_dialog_makes_nothing_and_gives_the_keyboard_back(cx: &mut TestAppContext) {
        let folder = Folder::new("left");
        let (_, window) = window(cx, &folder.0);
        let leave: [fn(&mut VisualTestContext); 4] = [
            |window| press(window, "escape"),
            |window| click(window, "new-project-cancel"),
            // From the name over the choice of the folder to the button that leaves.
            |window| {
                press(window, "tab");
                press(window, "tab");
                press(window, "enter");
            },
            |window| {
                let shade = window.debug_bounds("dialog-shade").unwrap();
                let beside = shade.bottom_left() + gpui::point(px(20.0), px(-20.0));
                window.simulate_click(beside, Modifiers::default());
            },
        ];

        for (at, leave) in leave.into_iter().enumerate() {
            let before = window.update(|window, cx| window.focused(cx));
            window.simulate_keystrokes("ctrl-shift-n");
            window.simulate_input("orion");
            leave(window);

            assert!(!shown(window, "new-project"), "{at}");
            assert!(is_empty(&folder.0), "{at}");
            assert_eq!(window.update(|window, cx| window.focused(cx)), before);
        }
    }

    #[gpui::test]
    fn the_keyboard_goes_round_inside_the_dialog(cx: &mut TestAppContext) {
        let folder = Folder::new("round");
        let (_, window) = window(cx, &folder.0);
        window.simulate_keystrokes("ctrl-shift-n");
        let focused = |window: &mut VisualTestContext| {
            window.update(|window, cx| window.focused(cx)).unwrap()
        };
        let name = focused(window);

        // The name, the folder and the way out; the button joins them once there is a name.
        for (words, stops) in [("", 3), ("orion", 4)] {
            window.simulate_input(words);
            let mut seen = vec![name.clone()];
            for _ in 1..stops {
                press(window, "tab");
                let now = focused(window);
                assert!(!seen.contains(&now), "{words}: {}", seen.len());
                seen.push(now);
            }
            press(window, "tab");
            assert_eq!(focused(window), name);
            press(window, "shift-tab");
            assert_eq!(Some(&focused(window)), seen.last());
            press(window, "tab");
        }
        assert!(shown(window, "new-project"));
    }

    #[gpui::test]
    fn what_lies_under_the_dialog_does_not_feel_the_pointer(cx: &mut TestAppContext) {
        let folder = Folder::new("under");
        let (_, window) = window(cx, &folder.0);
        let hover = window.update(|_, cx| theme::palette(cx).hover);
        // The panel of the workspace is in the content area, the gear in the title strip.
        for part in ["feature-Kanban", "settings-button"] {
            let at = window.debug_bounds(part).unwrap().center();
            point_at(window, at);
            assert!(is_filled(window, part, hover), "{part}");

            window.simulate_keystrokes("ctrl-shift-n");
            point_at(window, at);
            assert!(!is_filled(window, part, hover), "{part}");
            press(window, "escape");
        }
    }

    #[gpui::test]
    fn another_command_takes_the_place_of_the_dialog(cx: &mut TestAppContext) {
        let folder = Folder::new("command");
        let (_, window) = window(cx, &folder.0);
        window.simulate_keystrokes("ctrl-shift-n");
        window.simulate_input("orion");

        // The same command and the size of the window leave it with the name it has.
        window.simulate_keystrokes("ctrl-shift-n f11 f11");
        assert!(shown(window, "new-project"));
        assert!(!shown(window, "new-project-trouble"));

        window.simulate_keystrokes("ctrl-,");
        assert!(shown(window, "settings-page") && !shown(window, "new-project"));
        window.simulate_keystrokes("ctrl-shift-n ctrl-shift-p");
        assert!(shown(window, "command-palette") && !shown(window, "new-project"));
        window.simulate_keystrokes("ctrl-shift-n");
        assert!(shown(window, "new-project") && !shown(window, "command-palette"));
        assert!(is_empty(&folder.0));
    }

    #[gpui::test]
    fn the_dialog_lies_between_the_strips_at_every_size(cx: &mut TestAppContext) {
        let folder = Folder::new("sizes");
        fs::create_dir(folder.0.join("taken")).unwrap();
        let (_, window) = window(cx, &folder.0);
        window.simulate_keystrokes("ctrl-shift-n");
        // The longest it says of a name, and the longest path.
        let longest = "-orion".repeat(40);
        for (words, width, height) in [
            ("taken", 640.0, 400.0),
            ("", 1280.0, 800.0),
            (longest.as_str(), 640.0, 400.0),
        ] {
            window.simulate_input(words);
            window.simulate_resize(size(px(width), px(height)));
            window.run_until_parked();
            let content = window.debug_bounds("content").unwrap();
            assert_eq!(window.debug_bounds("dialog-shade"), Some(content));

            let panel = window.debug_bounds("new-project").unwrap();
            let frame = window.update(|_, cx| crate::sheet::dialog(cx).frame);
            assert_eq!(panel.size.width, px(frame.width.unwrap()));
            assert_eq!(
                panel.left() - content.left(),
                content.right() - panel.right()
            );
            assert!(panel.top() > content.top() && panel.bottom() < content.bottom());
            // What it holds stands equally far from its sides.
            let inset = px(frame.padding.left.unwrap() + theme::LINE_THICKNESS);
            let button = window.debug_bounds("new-project-create").unwrap();
            assert_eq!(panel.right() - button.right(), inset);
            assert_eq!(panel.bottom() - button.bottom(), inset);
            for part in [
                "new-project-name",
                "new-project-folder",
                "new-project-outcome",
            ] {
                let part = window.debug_bounds(part).unwrap();
                assert_eq!(part.left() - panel.left(), inset);
                assert!(part.right() <= panel.right() - inset);
            }
        }
    }

    #[gpui::test]
    fn the_button_of_the_strip_offers_to_open_and_to_create(cx: &mut TestAppContext) {
        let folder = Folder::new("strip");
        let (_, window) = window(cx, &folder.0);

        for (at, place) in TabsPlace::ALL.into_iter().enumerate() {
            window.update(|_, cx| interface::place_tabs(cx, place));
            window.run_until_parked();

            click(window, "tab-add");
            press(window, "down");
            press(window, "enter");
            window.update(|_, cx| {
                assert_eq!(cx.global::<Started>().0.as_ref(), Some(&folder.0));
            });
            window.simulate_path_prompt_response(|options| {
                assert!(options.directories && options.multiple);
                None
            });
            window.run_until_parked();

            click(window, "tab-add");
            press(window, "down");
            press(window, "down");
            press(window, "enter");
            assert!(shown(window, "new-project"), "{place:?}");
            // The keyboard is in the name at once.
            let name = format!("p{at}");
            window.simulate_input(&name);
            press(window, "enter");
            assert!(folder.0.join(&name).is_dir(), "{place:?}");
        }
    }
}
