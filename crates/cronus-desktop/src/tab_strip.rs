//! The strip of tabs at a side of the content area, one tab for each workspace: the home one first,
//! then the open projects, and after them the button that adds another. The tabs are those of the
//! component library.

use std::cell::Cell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use cronus_core::kept_file;
use cronus_core::kept_projects::{self, Kept};
use gpui::{
    App, ClipboardItem, Context, DragMoveEvent, ExternalPaths, FocusHandle, Global, Image,
    ImageFormat, ImageSource, InteractiveElement as _, IntoElement, ParentElement as _,
    PathPromptOptions, Pixels, Point, PromptButton, PromptLevel, Render, ScrollHandle,
    SharedString, Styled as _, WeakEntity, Window, div, prelude::FluentBuilder as _, px,
};

use crate::commands::{PROJECT_ADD, PROJECT_CREATE, Run};
use crate::found_pictures;
use crate::icons::icon;
use crate::interface::{self, TabsPlace};
use crate::kit::{self, Adds, AskedMenu, IconName, Offer, Pinned, Pressed, Sign, TabAction, Tabs};
use crate::language::{Text, text, title};
use crate::part::Part as _;
use crate::project_pictures::{self, Error as PictureError};
use crate::scroll::Scrolling;
use crate::theme;
use crate::workspaces::{RunState, Way, Workspace, Workspaces};

/// How often the file is looked at for a change made by another program.
const CHECK_EVERY: Duration = Duration::from_millis(500);

/// The file the running application keeps its open projects in.
struct ProjectsFile(PathBuf);

impl Global for ProjectsFile {}

/// Says where the open projects are kept, before the strip is made; without a place they are not.
pub(crate) fn keep_projects_in(cx: &mut App, path: Option<PathBuf>) {
    match path {
        Some(path) => cx.set_global(ProjectsFile(path)),
        None => tracing::warn!("no place for application data; open projects will not be kept"),
    }
}

/// The picture a project is shown with.
pub(crate) struct Picture {
    pub(crate) source: ImageSource,
    /// Where it lies in the folder of the project, when it was found there and not given.
    pub(crate) found: Option<PathBuf>,
}

/// A picture that was found in the folder of a project.
struct Found {
    file: PathBuf,
    image: Arc<Image>,
    lightness: Option<f32>,
}

pub(crate) struct TabStrip {
    workspaces: Workspaces,
    /// What the file holds of the open projects, as far as is known.
    kept: Kept,
    /// The picture each project was given, by its folder: the name of the copy that is kept.
    pictures: Vec<(PathBuf, String)>,
    /// The picture found in the folder of each project that has one, by that folder. It is looked
    /// for anew at every start and not kept.
    found: HashMap<PathBuf, Found>,
    /// The scrolling of the tabs in the bar, above or below.
    scrolling: ScrollHandle,
    /// The scrolling of the tabs at a side.
    column: Scrolling,
    /// Whether the tabs did not all fit when they were drawn last.
    listed: Rc<Cell<bool>>,
    /// The size of the window, the place of the tabs and whether their list was there when they
    /// were drawn last.
    drawn: Cell<((f32, f32), TabsPlace, bool)>,
    /// What was carried here last from another program, and whether there is a folder in it, once
    /// that is known.
    carried: (Vec<PathBuf>, bool),
    /// How often the open menus were closed from outside. Each time the tabs are made anew.
    closed: usize,
    /// The menu of a tab that is open at the pointer.
    asked: Option<Asked>,
    /// How often such a menu was asked for.
    asks: usize,
}

/// The menu of a tab that was asked for with the other button of the mouse.
struct Asked {
    /// Which of the menus asked for it is.
    id: usize,
    /// The tab; `None` is the home workspace.
    tab: Option<usize>,
    at: Point<Pixels>,
    /// What had the keyboard.
    before: Option<FocusHandle>,
}

impl TabStrip {
    /// The strip with the projects that were open when the application last ran, if they are kept.
    pub(crate) fn new(cx: &mut Context<Self>) -> Self {
        let kept = cx
            .try_global::<ProjectsFile>()
            .map(|file| kept_projects::load(&file.0))
            .unwrap_or_default();
        let strip = Self {
            workspaces: Workspaces::restore(
                kept.open.clone(),
                kept.shown.as_deref(),
                kept.titles.clone(),
            ),
            pictures: kept.pictures.clone(),
            found: HashMap::new(),
            kept,
            scrolling: ScrollHandle::new(),
            column: Scrolling::default(),
            listed: Rc::default(),
            drawn: Cell::default(),
            carried: Default::default(),
            closed: 0,
            asked: None,
            asks: 0,
        };
        Self::watch(cx);
        strip.look_for_folders(cx);
        strip.look_for_pictures(strip.workspaces.projects().to_vec(), cx);
        strip
    }

    /// Goes on looking, while the window is there, whether another program of Cronus changed the
    /// file of the projects.
    fn watch(cx: &mut Context<Self>) {
        let stamp = |cx: &mut Context<Self>| {
            let file = cx.try_global::<ProjectsFile>()?;
            Some(kept_file::stamp(&file.0))
        };
        let mut seen = stamp(cx);
        cx.spawn(async move |strip, cx| {
            loop {
                cx.background_executor().timer(CHECK_EVERY).await;
                let looked = strip.update(cx, |strip, cx| {
                    let now = stamp(cx);
                    if seen != now {
                        seen = now;
                        strip.take_up(true, cx);
                    }
                });
                // The window is gone.
                if looked.is_err() {
                    return;
                }
            }
        })
        .detach();
    }

    /// Opens and closes the projects that another program opened and closed in the file since it was
    /// read or written here. With `showing` the one it opened to be shown is shown.
    fn take_up(&mut self, showing: bool, cx: &mut Context<Self>) {
        let Some(ProjectsFile(path)) = cx.try_global::<ProjectsFile>() else {
            return;
        };
        let now = match kept_projects::look(path) {
            Ok(Some(now)) => now,
            // A file that was taken away does not close what is open.
            Ok(None) => return,
            Err(error) => {
                tracing::warn!(%error, "the changed projects cannot be read; the open ones stay");
                return;
            }
        };
        if now == self.kept {
            return;
        }
        let missing_in = |list: &[PathBuf], from: &[PathBuf]| -> Vec<PathBuf> {
            let left_out = from.iter().filter(|folder| !list.contains(folder));
            left_out.cloned().collect()
        };
        let closed = missing_in(&now.open, &self.kept.open);
        let opened = missing_in(&self.kept.open, &now.open);

        if self.workspaces.follow(&opened, &closed) {
            // An open menu knows its tab by its place, which may be that of another one now.
            self.close_menu(cx);
        }
        if let Some(shown) = now.shown.as_ref().filter(|shown| opened.contains(shown))
            && showing
        {
            self.workspaces.open([shown.clone()]);
            self.reveal();
        }
        if self.workspaces.titles() == self.kept.titles {
            self.workspaces.set_titles(now.titles.clone());
        }
        if self.pictures == self.kept.pictures {
            self.pictures.clone_from(&now.pictures);
        }
        self.kept = now;
        self.look_for_folders(cx);
        self.look_for_pictures(opened, cx);
        cx.notify();
    }

    /// Looks, away from the window, for the pictures that lie in these folders, one after another.
    fn look_for_pictures(&self, folders: Vec<PathBuf>, cx: &mut Context<Self>) {
        if folders.is_empty() {
            return;
        }
        cx.spawn(async move |strip, cx| {
            for folder in folders {
                let looked_in = folder.clone();
                let found = cx
                    .background_executor()
                    .spawn(async move { found_pictures::find(&looked_in) })
                    .await;
                let shown = strip.update(cx, |strip, cx| strip.set_found(folder, found, cx));
                // The window is gone.
                if shown.is_err() {
                    return;
                }
            }
        })
        .detach();
    }

    fn set_found(
        &mut self,
        folder: PathBuf,
        found: Option<found_pictures::Found>,
        cx: &mut Context<Self>,
    ) {
        match found {
            Some(found) => {
                let found = Found {
                    file: found.file,
                    image: Arc::new(Image::from_bytes(ImageFormat::Png, found.png)),
                    lightness: found.lightness,
                };
                self.found.insert(folder, found);
            }
            None if self.found.remove(&folder).is_none() => return,
            None => {}
        }
        cx.notify();
    }

    /// Looks, away from the window, for the folders of the open projects, so that a slow disk does
    /// not hold up the first picture; the tab of one that is not there is dimmed when it is known.
    fn look_for_folders(&self, cx: &mut Context<Self>) {
        let folders = self.workspaces.projects().to_vec();
        if folders.is_empty() {
            return;
        }
        cx.spawn(async move |strip, cx| {
            let missing = cx
                .background_executor()
                .spawn(async move {
                    folders
                        .into_iter()
                        .filter(|folder| !folder.is_dir())
                        .collect::<Vec<_>>()
                })
                .await;
            if missing.is_empty() {
                return;
            }
            // The window may be gone by now.
            strip
                .update(cx, |strip, cx| {
                    strip.workspaces.set_missing(missing);
                    cx.notify();
                })
                .ok();
        })
        .detach();
    }

    /// The open workspaces and the one that is shown.
    pub(crate) fn workspaces(&self) -> &Workspaces {
        &self.workspaces
    }

    /// The button that runs and pauses a workspace: a stopped or paused one runs, a running one
    /// pauses.
    pub(crate) fn run_or_pause(&mut self, workspace: Workspace, cx: &mut Context<Self>) {
        let state = self.workspaces.run_state(workspace).after_run_or_pause();
        self.change(cx, |workspaces| workspaces.set_run_state(workspace, state));
    }

    /// The button that stops a workspace for good.
    pub(crate) fn stop(&mut self, workspace: Workspace, cx: &mut Context<Self>) {
        let state = self.workspaces.run_state(workspace).after_stop();
        self.change(cx, |workspaces| workspaces.set_run_state(workspace, state));
    }

    /// Shows a workspace with its settings open in its place for content, or closes them.
    pub(crate) fn set_settings_open(
        &mut self,
        workspace: Workspace,
        open: bool,
        cx: &mut Context<Self>,
    ) {
        self.change(cx, |workspaces| {
            if open {
                workspaces.show(workspace);
            }
            workspaces.set_settings_open(workspace, open);
        });
        // The settings tell which picture was found, so they look whether it is still that one.
        if let (true, Workspace::Project(at)) = (open, workspace) {
            let folder = self.workspaces.projects().get(at).cloned();
            self.look_for_pictures(folder.into_iter().collect(), cx);
        }
    }

    /// Opens the projects of these folders and shows the last of them.
    pub(crate) fn open(&mut self, folders: Vec<PathBuf>, cx: &mut Context<Self>) {
        let opened = folders.clone();
        self.change(cx, |workspaces| workspaces.open(folders));
        self.look_for_pictures(opened, cx);
    }

    /// Finds out, away from the window, whether there is a folder in what another program carries
    /// over it, so that the strip shows a place for it only when letting go would open a project.
    fn carry(&mut self, paths: &[PathBuf], cx: &mut Context<Self>) {
        if self.carried.0 == paths {
            return;
        }
        self.carried = (paths.to_vec(), false);
        let asked = paths.to_vec();
        cx.spawn(async move |strip, cx| {
            let looked_at = asked.clone();
            let folders = cx
                .background_executor()
                .spawn(async move { folders_of(looked_at) })
                .await;
            // The window may be gone by now, or something else be carried over it.
            strip
                .update(cx, |strip, cx| {
                    if strip.carried.0 == asked {
                        strip.carried.1 = !folders.is_empty();
                        cx.notify();
                    }
                })
                .ok();
        })
        .detach();
    }

    /// Opens the projects of the folders among these paths, from the place `at` on. Files are left
    /// out: a project is a folder.
    fn drop_in(&mut self, paths: Vec<PathBuf>, at: usize, cx: &mut Context<Self>) {
        // What is carried next is looked at anew, for the disk may have changed.
        self.carried = Default::default();
        cx.spawn(async move |strip, cx| {
            let folders = cx
                .background_executor()
                .spawn(async move { folders_of(paths) })
                .await;
            if folders.is_empty() {
                return;
            }
            let opened = strip.update(cx, |strip, cx| {
                strip.change(cx, |workspaces| workspaces.open_at(folders.clone(), at));
                strip.look_for_pictures(folders, cx);
            });
            if let Err(error) = opened {
                tracing::warn!(%error, "the window closed before its project opened");
            }
        })
        .detach();
    }

    /// Shows the nearest visited workspace that way.
    pub(crate) fn go(&mut self, way: Way, cx: &mut Context<Self>) {
        self.change(cx, |workspaces| workspaces.go(way));
    }

    /// Closes the project at this place among the tabs. Its folder stays as it is.
    pub(crate) fn close(&mut self, at: usize, cx: &mut Context<Self>) {
        self.change(cx, |workspaces| workspaces.close(at));
    }

    /// Puts the project at `from` where `to` stands among the tabs of the projects.
    pub(crate) fn move_project(&mut self, from: usize, to: usize, cx: &mut Context<Self>) {
        self.change(cx, |workspaces| {
            workspaces.move_project(from, to);
        });
    }

    /// Gives the project of `folder` a name for its tab and the head of its panel, or takes the
    /// name back when the words are blank or are the name of the folder. The folder is not touched.
    pub(crate) fn set_title(&mut self, folder: &Path, title: &str, cx: &mut Context<Self>) {
        if self.workspaces.set_title(folder, title) {
            self.keep_projects(cx);
            cx.notify();
        }
    }

    /// Closes an open menu of the strip. Says whether there was one.
    pub(crate) fn close_menu(&mut self, cx: &mut Context<Self>) -> bool {
        let is_open = kit::is_menu_open(cx);
        if is_open {
            self.closed += 1;
            self.asked = None;
            cx.notify();
        }
        is_open
    }

    /// Opens the menu of a tab at a point of the window.
    fn ask_menu(
        &mut self,
        tab: Option<usize>,
        at: Point<Pixels>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        self.asks += 1;
        self.asked = Some(Asked {
            id: self.asks,
            tab,
            at,
            before: window.focused(cx),
        });
        cx.notify();
    }

    /// Lets the menu that was asked for as `id` go, and gives the keyboard back when nothing else
    /// took it. Another menu may be open at the pointer by now.
    fn leave_menu(&mut self, id: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.asked.as_ref().is_none_or(|asked| asked.id != id) {
            return;
        }
        let before = self.asked.take().and_then(|asked| asked.before);
        if let (Some(before), None) = (before, window.focused(cx)) {
            before.focus(window, cx);
        }
        cx.notify();
    }

    fn change(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut Workspaces)) {
        change(&mut self.workspaces);
        self.reveal();
        self.keep_projects(cx);
        cx.notify();
    }

    /// What is kept of the projects as they are now.
    fn to_keep(&self) -> Kept {
        Kept {
            open: self.workspaces.projects().to_vec(),
            shown: self.workspaces.shown_folder().map(PathBuf::from),
            pictures: self.pictures.clone(),
            titles: self.workspaces.titles().to_vec(),
        }
    }

    /// Writes the open projects when they are not what the file holds, those another program opened
    /// in the meantime among them. What cannot be written is tried again at the next change.
    fn keep_projects(&mut self, cx: &mut Context<Self>) {
        if self.to_keep() == self.kept {
            return;
        }
        let Some(path) = cx.try_global::<ProjectsFile>().map(|file| file.0.clone()) else {
            return;
        };
        kept_file::alone(&path, || {
            self.take_up(false, cx);
            let now = self.to_keep();
            match kept_projects::save(&path, &now) {
                Ok(()) => self.kept = now,
                Err(error) => tracing::warn!(%error, "the open projects could not be kept"),
            }
        });
    }

    /// Where the copies of the pictures are kept: beside the file of the projects. Without it
    /// nothing is kept, and the pictures are not offered.
    pub(crate) fn pictures_folder(cx: &App) -> Option<PathBuf> {
        let ProjectsFile(file) = cx.try_global::<ProjectsFile>()?;
        Some(project_pictures::folder_beside(file))
    }

    /// The picture of the workspace, if it has one: the one a person gave it, or else the one that
    /// was found in its folder. The home workspace has none.
    pub(crate) fn picture_of(&self, workspace: Workspace, cx: &App) -> Option<Picture> {
        let Workspace::Project(at) = workspace else {
            return None;
        };
        let folder = self.workspaces.projects().get(at)?;
        let given = self
            .pictures
            .iter()
            .find(|(kept, _)| kept == folder)
            .and_then(|(_, name)| Some(Self::pictures_folder(cx)?.join(name)));
        if let Some(file) = given {
            return Some(Picture {
                source: file.into(),
                found: None,
            });
        }
        let found = self.found.get(folder)?;
        // A black logo is made for a white page. Where it would not be seen the project keeps the
        // folder and the letters, until another theme shows it.
        let is_seen = found
            .lightness
            .is_none_or(|lightness| theme::is_seen_on_ground(lightness, cx));
        is_seen.then(|| Picture {
            source: Arc::clone(&found.image).into(),
            found: Some(found.file.clone()),
        })
    }

    /// Asks which picture the project of `folder` is given.
    pub(crate) fn choose_picture(
        &mut self,
        folder: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let asked = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(text(cx, Text::ChoosePicturePrompt).into()),
        });
        cx.spawn_in(window, async move |strip, cx| {
            let source = match asked.await {
                Ok(Ok(Some(files))) => files.into_iter().next(),
                // The person left the dialog, or it went with the window.
                Ok(Ok(None)) | Err(_) => None,
                Ok(Err(error)) => {
                    tracing::warn!(%error, "a picture could not be asked for");
                    None
                }
            };
            if let Some(source) = source {
                strip
                    .update_in(cx, |strip, window, cx| {
                        strip.give_picture(folder, source, window, cx);
                    })
                    .ok();
            }
        })
        .detach();
    }

    /// Reads the picture of `source` away from the window and gives it to the project of `folder`.
    /// A file that cannot be read changes nothing, and the person is told.
    pub(crate) fn give_picture(
        &mut self,
        folder: PathBuf,
        source: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(copies) = Self::pictures_folder(cx) else {
            return;
        };
        let made = cx
            .background_executor()
            .spawn(async move { project_pictures::keep(&source, &copies) });
        cx.spawn_in(window, async move |strip, cx| {
            let made = made.await;
            strip
                .update_in(cx, |strip, window, cx| match made {
                    Ok(name) => strip.set_picture(folder, Some(name), cx),
                    Err(error) => {
                        tracing::warn!(%error, "a picture was not taken");
                        let (title, detail) = match error {
                            PictureError::Unreadable => {
                                (Text::PictureNotRead, Text::PictureNotReadDetail)
                            }
                            PictureError::Store(_) => {
                                (Text::PictureNotKept, Text::PictureNotKeptDetail)
                            }
                        };
                        // The answer says nothing: the button only closes the message.
                        drop(window.prompt(
                            PromptLevel::Warning,
                            text(cx, title),
                            Some(text(cx, detail)),
                            &[PromptButton::ok(text(cx, Text::Understood))],
                            cx,
                        ));
                    }
                })
                .ok();
        })
        .detach();
    }

    /// Puts the copy `name` as the picture of the project of `folder`, or takes the picture back,
    /// and takes the copy it had out of the folder of the copies.
    pub(crate) fn set_picture(
        &mut self,
        folder: PathBuf,
        name: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let old = self
            .pictures
            .iter()
            .position(|(kept, _)| *kept == folder)
            .map(|at| self.pictures.remove(at).1);
        if let Some(name) = name {
            self.pictures.push((folder, name));
        }
        if let (Some(old), Some(copies)) = (old, Self::pictures_folder(cx)) {
            project_pictures::forget(&copies, &old);
        }
        self.keep_projects(cx);
        cx.notify();
    }

    /// Scrolls the tab of the shown project into sight.
    fn reveal(&self) {
        if let Workspace::Project(at) = self.workspaces.shown() {
            self.scrolling.scroll_to_item(at);
            self.column.handle.scroll_to_item(at);
        }
    }

    /// What the menu of a tab offers; `None` is the home workspace, which has no folder and is not
    /// closed.
    fn actions(&self, at: Option<usize>, strip: &WeakEntity<Self>, cx: &App) -> Vec<TabAction> {
        let workspace = at.map_or(Workspace::Home, Workspace::Project);
        let state = self.workspaces.run_state(workspace);
        let item = |label, icon, chosen| TabAction::Item {
            label: text(cx, label).into(),
            icon,
            chosen,
        };
        let on_strip = |act: fn(&mut TabStrip, Workspace, &mut Context<TabStrip>)| -> Pressed {
            let strip = strip.clone();
            Rc::new(move |_, cx| {
                if let Some(strip) = strip.upgrade() {
                    strip.update(cx, |strip, cx| act(strip, workspace, cx));
                }
            })
        };
        let settings = item(
            Text::ProjectSettings,
            None,
            Some(on_strip(|strip, workspace, cx| {
                strip.set_settings_open(workspace, true, cx);
            })),
        );
        // What the first button of the player does is named by the symbol and the words before it.
        let (run_icon, run_name) = match state {
            RunState::Running => (IconName::Pause, Text::PauseProject),
            RunState::Paused => (IconName::Play, Text::ResumeProject),
            RunState::Stopped => (IconName::Play, Text::RunProject),
        };
        let run = item(run_name, Some(run_icon), Some(on_strip(Self::run_or_pause)));
        let stop = item(
            Text::StopProject,
            Some(IconName::Square),
            state.can_stop().then(|| on_strip(Self::stop)),
        );

        let Some(at) = at else {
            return vec![settings, TabAction::Separator, run, stop];
        };
        let Some(folder) = self.workspaces.projects().get(at) else {
            return Vec::new();
        };
        let (shown, copied) = (folder.clone(), folder.display().to_string());
        let close = {
            let strip = strip.clone();
            Some(Rc::new(move |_: &mut _, cx: &mut App| {
                if let Some(strip) = strip.upgrade() {
                    strip.update(cx, |strip, cx| strip.close(at, cx));
                }
            }) as Pressed)
        };

        vec![
            settings,
            TabAction::Separator,
            item(
                Text::ShowInFolder,
                None,
                Some(Rc::new(move |_, cx| cx.reveal_path(&shown))),
            ),
            item(
                Text::CopyPath,
                None,
                Some(Rc::new(move |_, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(copied.clone()));
                })),
            ),
            TabAction::Separator,
            run,
            stop,
            TabAction::Separator,
            item(Text::CloseProject, None, close),
        ]
    }
}

/// What the tab of a workspace shows of what it was asked to do: nothing while it is stopped.
fn sign_of(state: RunState, cx: &App) -> Option<Sign> {
    let (symbol, name) = match state {
        RunState::Running => ("\u{e768}", Text::ProjectRunning),
        RunState::Paused => ("\u{e769}", Text::ProjectPaused),
        RunState::Stopped => return None,
    };
    Some(Sign {
        symbol,
        name: text(cx, name).into(),
    })
}

/// What the tab of a project whose folder is not there shows in place of its picture.
fn missing_sign(cx: &App) -> Sign {
    Sign {
        symbol: "\u{e7ba}",
        name: text(cx, Text::FolderNotFound).into(),
    }
}

/// The folders among these paths, in their order.
fn folders_of(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    paths.into_iter().filter(|path| path.is_dir()).collect()
}

impl Render for TabStrip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let size = window.viewport_size();
        let place = interface::tabs_place(cx);
        let drawn = (
            (f32::from(size.width), f32::from(size.height)),
            place,
            self.listed.get(),
        );
        // Another size or place, or the button of the list, may have taken the shown tab out of
        // sight.
        if self.drawn.replace(drawn) != drawn {
            self.reveal();
        }
        let names: Vec<SharedString> = (0..self.workspaces.projects().len())
            .map(|at| self.workspaces.name(at).into())
            .collect();
        let signs = (0..names.len())
            .map(|at| {
                if self.workspaces.is_missing(at) {
                    Some(missing_sign(cx))
                } else {
                    sign_of(self.workspaces.run_state(Workspace::Project(at)), cx)
                }
            })
            .collect();
        let dimmed = (0..names.len())
            .map(|at| self.workspaces.is_missing(at))
            .collect();
        let pictures = (0..names.len())
            .map(|at| Some(self.picture_of(Workspace::Project(at), cx)?.source))
            .collect();
        let (taking, asked, moving) = (cx.weak_entity(), cx.weak_entity(), cx.weak_entity());
        let (dropping, menus) = (cx.weak_entity(), cx.weak_entity());
        let closing = cx.weak_entity();
        let menu = self.asked.as_ref().map(|asked| {
            let (strip, id) = (cx.weak_entity(), asked.id);
            AskedMenu {
                id,
                tab: asked.tab,
                at: asked.at,
                left: Rc::new(move |window, cx| {
                    if let Some(strip) = strip.upgrade() {
                        strip.update(cx, |strip, cx| strip.leave_menu(id, window, cx));
                    }
                }),
            }
        });

        let tabs = Tabs {
            id: self.closed,
            pinned: Pinned {
                name: text(cx, Text::HomeWorkspace).into(),
                // In the room of a picture of a project, which a sign takes the place of.
                picture: div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(theme::SIDE_GLYPH))
                    .child(icon("\u{e80f}", theme::SIDE_GLYPH, cx))
                    .into_any_element(),
                sign: sign_of(self.workspaces.run_state(Workspace::Home), cx),
            },
            names,
            signs,
            pictures,
            dimmed,
            shown: match self.workspaces.shown() {
                Workspace::Home => None,
                Workspace::Project(at) => Some(at),
            },
            taken: Rc::new(move |at, _, cx| {
                let workspace = at.map_or(Workspace::Home, Workspace::Project);
                if let Some(strip) = taking.upgrade() {
                    strip.update(cx, |strip, cx| {
                        strip.change(cx, |workspaces| workspaces.show(workspace));
                    });
                }
            }),
            moved: Rc::new(move |from, to, _, cx| {
                if let Some(strip) = moving.upgrade() {
                    strip.update(cx, |strip, cx| strip.move_project(from, to, cx));
                }
            }),
            dropped: Rc::new(move |paths, at, _, cx| {
                if let Some(strip) = dropping.upgrade() {
                    strip.update(cx, |strip, cx| strip.drop_in(paths, at, cx));
                }
            }),
            droppable: self.carried.1,
            menu_of: text(cx, Text::ProjectActions),
            actions: Rc::new(move |at, cx| {
                asked
                    .upgrade()
                    .map(|strip| strip.read(cx).actions(at, &asked, cx))
                    .unwrap_or_default()
            }),
            asked: Rc::new(move |tab, at, window, cx| {
                if let Some(strip) = menus.upgrade() {
                    strip.update(cx, |strip, cx| strip.ask_menu(tab, at, window, cx));
                }
            }),
            menu,
            closed: Rc::new(move |at, _, cx| {
                if let Some(strip) = closing.upgrade() {
                    strip.update(cx, |strip, cx| strip.close(at, cx));
                }
            }),
            list: text(cx, Text::AllProjects),
            listed: Rc::clone(&self.listed),
            area: theme::content_area(window, cx),
            adds: Adds {
                name: text(cx, Text::AddProject).into(),
                ways: [
                    (PROJECT_ADD, IconName::FolderOpen),
                    (PROJECT_CREATE, IconName::Plus),
                ]
                .map(|(command, icon)| Offer {
                    label: title(cx, command.title).to_owned().into(),
                    icon,
                    asks: Rc::new(Run::new(command.name)),
                })
                .into(),
            },
        };

        let across = matches!(place, TabsPlace::Top | TabsPlace::Bottom);
        div()
            .part(|| "tab-strip".into())
            .on_drag_move(
                cx.listener(|strip, event: &DragMoveEvent<ExternalPaths>, _, cx| {
                    let paths = event.drag(cx).paths().to_vec();
                    strip.carry(&paths, cx);
                }),
            )
            .flex_none()
            .map(|strip| {
                if across {
                    strip.w_full().min_w(px(0.0))
                } else {
                    strip.h_full().min_h(px(0.0))
                }
            })
            .child(tabs.element(place, &self.scrolling, &self.column, cx))
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process;
    use std::time::Duration;

    use gpui::{
        Bounds, Entity, ExternalPaths, FileDropEvent, Hsla, KeyUpEvent, Keystroke, Modifiers,
        MouseButton, Pixels, Point, ScaledPixels, ScrollDelta, ScrollEvent, TestAppContext,
        VisualTestContext, point, px, size,
    };

    use super::{TabStrip, keep_projects_in};
    use crate::appearance::{self, ColorScheme};
    use crate::commands::{self, PALETTE_OPEN, PROJECT_ADD, Run, SETTINGS_OPEN};
    use crate::interface::{self, TabsPlace};
    use crate::language::LanguageChoice;
    use crate::project_pictures;
    use crate::shading::{is_filled, point_at};
    use crate::sheet;
    use crate::shell::{SMALLEST_SIZE, Shell};
    use crate::theme;
    use crate::workspaces::{RunState, Workspace};
    use crate::{kit, shortcuts};
    use cronus_core::kept_projects::{self, Kept};

    fn window(cx: &mut TestAppContext) -> &mut VisualTestContext {
        cx.update(|cx| {
            crate::kit::init(cx);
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
    }

    fn shown(window: &mut VisualTestContext, part: &'static str) -> bool {
        window.debug_bounds(part).is_some()
    }

    /// Opens the projects of these folders.
    fn add(window: &mut VisualTestContext, folders: &[&str]) {
        window.dispatch_action(Run::new(PROJECT_ADD.name));
        let folders = folders.iter().map(PathBuf::from).collect();
        window.simulate_path_prompt_response(|options| {
            assert!(options.directories && options.multiple && !options.files);
            Some(folders)
        });
        window.run_until_parked();
    }

    /// A key that is pressed and let go: Enter on a tab is taken when it is let go.
    fn press(window: &mut VisualTestContext, key: &'static str) {
        window.simulate_keystrokes(key);
        if let Ok(keystroke) = Keystroke::parse(key) {
            window.simulate_event(KeyUpEvent { keystroke });
        }
    }

    const MANY: [&str; 14] = [
        "c:/a/project-01",
        "c:/a/project-02",
        "c:/a/project-03",
        "c:/a/project-04",
        "c:/a/project-05",
        "c:/a/project-06",
        "c:/a/project-07",
        "c:/a/project-08",
        "c:/a/project-09",
        "c:/a/project-10",
        "c:/a/project-11",
        "c:/a/project-12",
        "c:/a/project-13",
        "c:/a/project-14",
    ];

    /// What the style table says of the strip. The tests take the sizes from it, so that a number
    /// is changed there and nowhere else.
    fn look(window: &mut VisualTestContext, place: TabsPlace) -> sheet::Tabs {
        window.update(|_, cx| sheet::tabs(place, cx))
    }

    /// The space the table leaves at the left edge of the strip.
    fn inset(window: &mut VisualTestContext, place: TabsPlace) -> Pixels {
        px(look(window, place).strip.padding.left.unwrap())
    }

    /// Whether the tab is whole between the home tab and the button that adds.
    fn in_sight(window: &mut VisualTestContext, tab: &'static str) -> bool {
        let home = window.debug_bounds("tab-pinned").unwrap();
        let button = window.debug_bounds("tab-add").unwrap();
        let tab = window.debug_bounds(tab).unwrap();
        let slack: Pixels = px(0.5);
        tab.left() >= home.right() - slack && tab.right() <= button.left() + slack
    }

    #[gpui::test]
    fn the_strip_stands_under_the_title_strip_with_the_home_tab(cx: &mut TestAppContext) {
        let window = window(cx);

        let strip = window.debug_bounds("tab-strip").unwrap();
        assert_eq!(strip.origin, point(px(0.0), px(32.0)));
        assert_eq!(strip.size.width, px(1280.0));
        let home = window.debug_bounds("tab-pinned").unwrap();
        // The home tab starts a little in from the left edge, and at the top of the strip.
        assert_eq!(
            home.origin,
            strip.origin + point(inset(window, TabsPlace::Top), px(0.0))
        );
        assert!(!shown(window, "tab-menu-0"));
    }

    #[gpui::test]
    fn folders_become_tabs_before_the_button(cx: &mut TestAppContext) {
        let window = window(cx);

        add(window, &["c:/work/cronus", "c:/work/a"]);

        let [home, first, second, button] = ["tab-pinned", "tab-cronus", "tab-a", "tab-add"]
            .map(|part| window.debug_bounds(part).unwrap());
        assert!(home.right() <= first.left() && first.right() <= second.left());
        // It follows the last tab and does not stand at the end of the window.
        assert!(second.right() <= button.left());
        assert!(button.right() < second.right() + px(80.0));
    }

    #[gpui::test]
    fn leaving_the_dialog_adds_nothing(cx: &mut TestAppContext) {
        let window = window(cx);

        window.simulate_keystrokes("ctrl-o");
        window.simulate_path_prompt_response(|_| None);
        window.run_until_parked();

        assert!(!shown(window, "tab-menu-0"));
    }

    #[gpui::test]
    fn a_project_added_from_the_settings_is_shown(cx: &mut TestAppContext) {
        let window = window(cx);
        window.dispatch_action(Run::new(SETTINGS_OPEN.name));
        assert!(!shown(window, "tab-strip"));

        window.simulate_keystrokes("ctrl-o");
        window.simulate_path_prompt_response(|_| Some(vec![PathBuf::from("c:/work/cronus")]));
        window.run_until_parked();

        assert!(!shown(window, "settings-page"));
        assert!(shown(window, "tab-cronus"));
    }

    #[gpui::test]
    fn the_menu_of_a_tab_copies_its_path_and_closes_it(cx: &mut TestAppContext) {
        let window = window(cx);
        add(window, &["c:/a/one", "c:/a/two", "c:/a/three"]);

        // The entries the keys take, in order: the settings, the folder, its path, the buttons of
        // the player and the closing.
        click(window, "tab-menu-1");
        window.simulate_keystrokes("down down down enter");
        let copied = window.read_from_clipboard().and_then(|item| item.text());
        assert_eq!(copied.as_deref(), Some("c:/a/two"));

        click(window, "tab-menu-0");
        window.simulate_keystrokes("down down down down down enter");
        assert!(!shown(window, "tab-one"));
        assert!(shown(window, "tab-two") && shown(window, "tab-three"));

        click(window, "tab-menu-0");
        window.simulate_keystrokes("down down down down down enter");
        assert!(!shown(window, "tab-two"));
        assert!(shown(window, "tab-three") && shown(window, "tab-pinned"));
    }

    /// Presses and lets go a button of the mouse over the middle of a part.
    fn press_with(window: &mut VisualTestContext, button: MouseButton, part: &'static str) {
        let at = bounds(window, part).center();
        window.simulate_mouse_move(at, None, Modifiers::default());
        window.simulate_mouse_down(at, button, Modifiers::default());
        window.simulate_mouse_up(at, button, Modifiers::default());
        // A menu at the pointer learns its place in one frame and is drawn in the next.
        window.update(|window, _| window.refresh());
        window.run_until_parked();
    }

    fn is_menu_open(window: &mut VisualTestContext) -> bool {
        window.update(|_, cx| kit::is_menu_open(cx))
    }

    #[gpui::test]
    fn the_middle_button_closes_the_tab_of_a_project_and_not_the_home_one(cx: &mut TestAppContext) {
        let window = window(cx);
        add(window, &["c:/a/one", "c:/a/two", "c:/a/three"]);
        click(window, "tab-one");

        press_with(window, MouseButton::Middle, "tab-two");
        assert!(!shown(window, "tab-two"));
        assert!(shown(window, "tab-one") && shown(window, "tab-three"));

        // Pressed on one tab and let go on another, it closes neither.
        let (from, to) = (bounds(window, "tab-one"), bounds(window, "tab-three"));
        window.simulate_mouse_down(from.center(), MouseButton::Middle, Modifiers::default());
        window.simulate_mouse_up(to.center(), MouseButton::Middle, Modifiers::default());
        assert!(shown(window, "tab-one") && shown(window, "tab-three"));

        press_with(window, MouseButton::Middle, "tab-pinned");
        assert!(shown(window, "tab-pinned") && shown(window, "tab-one"));
        assert!(!is_menu_open(window));
    }

    #[gpui::test]
    fn the_right_button_opens_the_menu_of_a_tab_and_does_not_show_it(cx: &mut TestAppContext) {
        cx.update(kit::init);
        let (strip, window) = cx.add_window_view(|_, cx| TabStrip::new(cx));
        let folders = ["c:/a/one", "c:/a/two", "c:/a/three"].map(PathBuf::from);
        strip.update(window, |strip, cx| strip.open(folders.to_vec(), cx));

        press_with(window, MouseButton::Right, "tab-one");
        assert!(is_menu_open(window));
        // Another tab takes the menu over.
        press_with(window, MouseButton::Right, "tab-two");
        assert!(is_menu_open(window));
        strip.read_with(window, |strip, _| {
            assert_eq!(strip.workspaces.shown(), Workspace::Project(2));
        });

        // It has the keyboard and the entries of the dots.
        window.simulate_keystrokes("down down down enter");
        let copied = window.read_from_clipboard().and_then(|item| item.text());
        assert_eq!(copied.as_deref(), Some("c:/a/two"));
        assert!(!is_menu_open(window));

        press_with(window, MouseButton::Right, "tab-pinned");
        assert!(is_menu_open(window));
        // The home one runs by its second entry and has none that closes it.
        window.simulate_keystrokes("down down enter");
        strip.read_with(window, |strip, _| {
            assert_eq!(
                strip.workspaces.run_state(Workspace::Home),
                RunState::Running
            );
        });
        assert!(shown(window, "tab-pinned"));
    }

    #[gpui::test]
    fn leaving_the_menu_of_the_right_button_gives_the_keyboard_back(cx: &mut TestAppContext) {
        let window = window(cx);
        add(window, &["c:/a/one", "c:/a/two"]);
        click(window, "tab-two");
        let had = window.update(|window, cx| window.focused(cx));
        assert!(had.is_some());

        press_with(window, MouseButton::Right, "tab-two");
        assert!(is_menu_open(window));
        assert_ne!(window.update(|window, cx| window.focused(cx)), had);
        window.simulate_keystrokes("escape");

        assert!(!is_menu_open(window));
        assert_eq!(window.update(|window, cx| window.focused(cx)), had);

        // A press elsewhere leaves it as well, and so does the palette.
        for leave in [
            |window: &mut VisualTestContext| {
                window.simulate_click(point(px(700.0), px(500.0)), Modifiers::default());
            },
            |window: &mut VisualTestContext| window.dispatch_action(Run::new(PALETTE_OPEN.name)),
        ] {
            press_with(window, MouseButton::Right, "tab-one");
            assert!(is_menu_open(window));
            leave(window);
            window.run_until_parked();
            assert!(!is_menu_open(window));
        }
    }

    #[gpui::test]
    fn the_dots_of_a_tab_and_the_list_stay_shaded_while_their_menu_is_open(
        cx: &mut TestAppContext,
    ) {
        let window = window(cx);
        window.simulate_resize(size(px(640.0), px(400.0)));
        add(window, &MANY);
        // The library button of these two shades itself with the chosen shade while its menu is open.
        let shade = window.update(|_, cx| Hsla {
            a: 0.12,
            ..Hsla::from(theme::palette(cx).text_primary)
        });
        let away = point(px(300.0), px(300.0));

        for opener in ["tab-menu-13", "tab-list"] {
            point_at(window, away);
            assert!(!is_filled(window, opener, shade), "{opener}");

            click(window, opener);
            assert!(window.update(|_, cx| kit::is_menu_open(cx)), "{opener}");
            point_at(window, away);
            assert!(is_filled(window, opener, shade), "{opener}");

            window.simulate_keystrokes("escape");
            point_at(window, away);
            assert!(!is_filled(window, opener, shade), "{opener}");
        }
    }

    #[gpui::test]
    fn the_palette_closes_the_menu_of_a_tab(cx: &mut TestAppContext) {
        let window = window(cx);
        add(window, &["c:/a/one"]);

        click(window, "tab-menu-0");
        assert!(window.update(|_, cx| kit::is_menu_open(cx)));
        window.dispatch_action(Run::new(PALETTE_OPEN.name));
        window.run_until_parked();

        assert!(!window.update(|_, cx| kit::is_menu_open(cx)));
        assert!(shown(window, "command-palette"));
    }

    #[gpui::test]
    fn the_keys_reach_every_tab_and_the_home_one(cx: &mut TestAppContext) {
        cx.update(kit::init);
        let (strip, window) = cx.add_window_view(|_, cx| TabStrip::new(cx));
        let folders = ["c:/a/one", "c:/a/two"].map(PathBuf::from).to_vec();
        strip.update(window, |strip, cx| strip.open(folders, cx));
        let shown = |window: &mut VisualTestContext| {
            strip.read_with(window, |strip, _| strip.workspaces.shown())
        };

        click(window, "tab-two");
        // Around the end to the home tab, and back over it.
        for (keys, workspace) in [
            ("right enter", Workspace::Home),
            ("right enter", Workspace::Project(0)),
            ("left enter", Workspace::Home),
            ("left enter", Workspace::Project(1)),
        ] {
            for key in keys.split(' ') {
                press(window, key);
            }
            assert_eq!(shown(window), workspace);
        }

        // Opening the menu of another tab does not show it.
        click(window, "tab-menu-0");
        assert_eq!(shown(window), Workspace::Project(1));
    }

    #[gpui::test]
    fn tabs_that_do_not_fit_scroll_between_the_home_tab_and_the_button(cx: &mut TestAppContext) {
        let window = window(cx);

        add(window, &MANY);

        // The last one is shown, so it is in sight and the first one is not.
        assert!(in_sight(window, "tab-project-14") && !in_sight(window, "tab-project-01"));
        let strip = window.debug_bounds("tab-strip").unwrap();
        let home = window.debug_bounds("tab-pinned").unwrap();
        let button = window.debug_bounds("tab-add").unwrap();
        assert_eq!(home.left(), strip.left() + inset(window, TabsPlace::Top));
        assert!(button.right() <= strip.right());

        window.simulate_event(ScrollEvent {
            position: strip.center(),
            delta: ScrollDelta::Lines(point(0.0, 500.0)),
            ..Default::default()
        });
        assert!(in_sight(window, "tab-project-01") && !in_sight(window, "tab-project-14"));

        // A smaller window brings the shown tab back into sight.
        window.simulate_resize(size(px(640.0), px(400.0)));
        assert!(in_sight(window, "tab-project-14"));
    }

    fn place(window: &mut VisualTestContext, place: TabsPlace) {
        window.update(|_, cx| interface::place_tabs(cx, place));
        window.run_until_parked();
    }

    fn bounds(window: &mut VisualTestContext, part: &'static str) -> Bounds<Pixels> {
        window.debug_bounds(part).unwrap()
    }

    #[gpui::test]
    fn the_strip_keeps_a_little_room_at_its_left_edge(cx: &mut TestAppContext) {
        let window = window(cx);
        add(window, &["c:/work/cronus"]);

        for side in TabsPlace::ALL {
            place(window, side);

            let strip = bounds(window, "tab-strip");
            let home = bounds(window, "tab-pinned");
            // The line of a column on the right stands before its tabs.
            let line = if matches!(side, TabsPlace::Right) {
                px(theme::LINE_THICKNESS)
            } else {
                px(0.0)
            };
            assert_eq!(
                home.left() - strip.left(),
                line + inset(window, side),
                "{side:?}"
            );
        }
    }

    #[gpui::test]
    fn the_tabs_stand_at_every_side_of_the_content_area(cx: &mut TestAppContext) {
        let window = window(cx);
        add(window, &["c:/work/cronus", "c:/work/a"]);
        // The line above the status bar is the last of it.
        let mut content = bounds(window, "content");
        content.size.height -= px(theme::LINE_THICKNESS);

        for side in TabsPlace::ALL {
            place(window, side);

            let strip = bounds(window, "tab-strip");
            let rest = bounds(window, "workspace");
            let [home, first, second, button] =
                ["tab-pinned", "tab-cronus", "tab-a", "tab-add"].map(|part| bounds(window, part));
            match side {
                TabsPlace::Top => assert_eq!(strip.bottom(), rest.top(), "{side:?}"),
                TabsPlace::Bottom => assert_eq!(rest.bottom(), strip.top(), "{side:?}"),
                TabsPlace::Left => assert_eq!(strip.right(), rest.left(), "{side:?}"),
                TabsPlace::Right => assert_eq!(rest.right(), strip.left(), "{side:?}"),
            }
            // The two take the whole content area between them.
            let whole = strip.union(&rest);
            assert_eq!(whole, content, "{side:?}");

            if matches!(side, TabsPlace::Top | TabsPlace::Bottom) {
                assert!(home.right() <= first.left() && first.right() <= second.left());
                assert!(second.right() <= button.left(), "{side:?}");
            } else {
                assert!(home.bottom() <= first.top() && first.bottom() <= second.top());
                assert_eq!(
                    (home.left(), home.size.width),
                    (first.left(), first.size.width)
                );
                // The button stands right under the last tab, not at the end of the column.
                assert!(second.bottom() <= button.top(), "{side:?}");
                assert!(button.top() < second.bottom() + px(16.0), "{side:?}");
            }
        }
    }

    #[gpui::test]
    fn at_a_side_the_keys_the_menu_and_the_list_work(cx: &mut TestAppContext) {
        cx.update(kit::init);
        cx.update(|cx| interface::place_tabs(cx, TabsPlace::Left));
        let (strip, window) = cx.add_window_view(|_, cx| TabStrip::new(cx));
        let folders = ["c:/a/one", "c:/a/two"].map(PathBuf::from).to_vec();
        strip.update(window, |strip, cx| strip.open(folders, cx));
        let shown = |window: &mut VisualTestContext| {
            strip.read_with(window, |strip, _| strip.workspaces.shown())
        };

        click(window, "tab-two");
        for (keys, workspace) in [
            ("up enter", Workspace::Project(0)),
            ("up enter", Workspace::Home),
            ("up enter", Workspace::Project(1)),
            ("down enter", Workspace::Home),
        ] {
            for key in keys.split(' ') {
                press(window, key);
            }
            assert_eq!(shown(window), workspace);
        }

        click(window, "tab-menu-0");
        window.simulate_keystrokes("down down down enter");
        let copied = window.read_from_clipboard().and_then(|item| item.text());
        assert_eq!(copied.as_deref(), Some("c:/a/one"));

        // The list is there once the tabs no longer fit.
        window.simulate_resize(size(px(640.0), px(100.0)));
        window.run_until_parked();
        click(window, "tab-list");
        window.simulate_keystrokes("down down enter");
        assert_eq!(shown(window), Workspace::Project(1));
    }

    fn resize(window: &mut VisualTestContext, width: f32, height: f32) {
        window.simulate_resize(size(px(width), px(height)));
        window.run_until_parked();
    }

    #[gpui::test]
    fn the_list_of_the_tabs_is_there_only_when_they_do_not_fit(cx: &mut TestAppContext) {
        let window = window(cx);
        add(window, &["c:/a/one", "c:/a/two"]);
        assert!(!shown(window, "tab-list"));

        // The narrowest window the tabs fit, to the pixel.
        let after = look(window, TabsPlace::Top).buttons.padding.right.unwrap();
        let fits = f32::from(bounds(window, "tab-add").right()) + after;
        resize(window, fits, 800.0);
        assert!(!shown(window, "tab-list"));
        resize(window, fits - 10.0, 800.0);
        assert!(shown(window, "tab-list"));
        // The room the button took does not keep it there.
        resize(window, fits, 800.0);
        assert!(!shown(window, "tab-list"));

        resize(window, 1280.0, 800.0);
        add(window, &MANY);
        // The button leaves the shown tab in sight.
        assert!(bounds(window, "tab-project-14").right() <= bounds(window, "tab-list").left());

        place(window, TabsPlace::Left);
        assert!(!shown(window, "tab-list"));
        resize(window, 1280.0, 400.0);
        assert!(shown(window, "tab-list"));
    }

    #[gpui::test]
    fn the_button_of_a_tab_is_as_far_from_its_top_as_from_its_end(cx: &mut TestAppContext) {
        let window = window(cx);
        add(window, &["c:/a/x"]);

        for side in TabsPlace::ALL {
            place(window, side);
            let (tab, dots) = (bounds(window, "tab-x"), bounds(window, "tab-menu-0"));
            let from = [
                dots.top() - tab.top(),
                tab.bottom() - dots.bottom(),
                tab.right() - dots.right(),
            ];
            assert!(from[0] > px(0.0), "{side:?}");
            assert_eq!(from, [from[0]; 3], "{side:?}");
        }
    }

    #[gpui::test]
    fn at_a_side_the_button_that_adds_is_one_more_line(cx: &mut TestAppContext) {
        let window = window(cx);
        place(window, TabsPlace::Left);
        add(window, &["c:/a/x"]);

        let (tab, button) = (bounds(window, "tab-x"), bounds(window, "tab-add"));
        assert_eq!(button.left(), tab.left());
        assert_eq!(button.size, tab.size);
        assert_eq!(button.top(), tab.bottom());
        // And it says what it does.
        assert!(bounds(window, "tab-add-name").size.width > px(0.0));
    }

    #[gpui::test]
    fn a_tab_is_no_narrower_than_the_least_and_no_wider_than_the_most(cx: &mut TestAppContext) {
        let window = window(cx);
        add(
            window,
            &[
                "c:/a/x",
                "c:/a/a-project-with-a-rather-long-name-of-its-own",
            ],
        );

        let width = |window: &mut VisualTestContext, tab| bounds(window, tab).size.width;
        let tab = look(window, TabsPlace::Top).tab;
        assert_eq!(width(window, "tab-x"), px(tab.min_width.unwrap()));
        let long = "tab-a-project-with-a-rather-long-name-of-its-own";
        assert_eq!(width(window, long), px(tab.max_width.unwrap()));
    }

    #[gpui::test]
    fn tabs_that_do_not_fit_a_side_scroll_above_the_button(cx: &mut TestAppContext) {
        let window = window(cx);
        place(window, TabsPlace::Right);
        window.simulate_resize(size(px(640.0), px(400.0)));
        add(window, &MANY);

        let in_sight = |window: &mut VisualTestContext, tab| {
            let home = bounds(window, "tab-pinned");
            let button = bounds(window, "tab-add");
            let tab = bounds(window, tab);
            let slack = px(0.5);
            tab.top() >= home.bottom() - slack && tab.bottom() <= button.top() + slack
        };
        assert!(in_sight(window, "tab-project-14") && !in_sight(window, "tab-project-01"));
        assert!(bounds(window, "tab-add").bottom() <= bounds(window, "content").bottom());
        assert!(shown(window, "tab-column-bar"));

        let column = bounds(window, "tab-scroll");
        window.simulate_event(ScrollEvent {
            position: column.center(),
            delta: ScrollDelta::Lines(point(0.0, 500.0)),
            ..Default::default()
        });
        assert!(in_sight(window, "tab-project-01") && !in_sight(window, "tab-project-14"));
    }

    #[gpui::test]
    fn the_menus_stay_inside_the_content_area(cx: &mut TestAppContext) {
        let window = window(cx);
        window.simulate_resize(size(px(640.0), px(400.0)));
        add(window, &MANY);
        let content = bounds(window, "content");

        for side in TabsPlace::ALL {
            place(window, side);
            let scale = window.update(|window, _| window.scale_factor());
            let (top, bottom) = (content.top().scale(scale), content.bottom().scale(scale));
            for (opener, button) in [
                ("tab-menu-13", MouseButton::Left),
                ("tab-list", MouseButton::Left),
                ("tab-add", MouseButton::Left),
                ("tab-project-14", MouseButton::Right),
            ] {
                let before = window.update(|window, _| window.painted_quads());
                press_with(window, button, opener);
                assert!(window.update(|_, cx| kit::is_menu_open(cx)), "{side:?}");
                let after = window.update(|window, _| window.painted_quads());

                let mut opened = 0;
                for quad in &after {
                    if before.iter().any(|drawn| drawn.bounds == quad.bounds) {
                        continue;
                    }
                    let seen = quad.bounds.intersect(&quad.content_mask.bounds);
                    assert!(
                        seen.top() >= top && seen.bottom() <= bottom,
                        "{side:?} {opener}: {seen:?} leaves {top:?} to {bottom:?}"
                    );
                    opened += 1;
                }
                assert!(opened > 0, "{side:?} {opener}");

                window.simulate_keystrokes("escape");
                assert!(!window.update(|_, cx| kit::is_menu_open(cx)), "{side:?}");
            }
        }
    }

    /// Whether the pointer at rest on the part brings up a tip beside it.
    fn tipped(window: &mut VisualTestContext, part: &'static str) -> bool {
        let settle = |window: &mut VisualTestContext| {
            window.executor().advance_clock(Duration::from_secs(1));
            window.update(|window, _| window.refresh());
            window.run_until_parked();
        };
        let (away, on) = (
            point(px(640.0), px(500.0)),
            window.debug_bounds(part).unwrap().center(),
        );
        window.simulate_mouse_move(away, None, Modifiers::default());
        settle(window);
        let before = window.update(|window, _| window.painted_quads());

        window.simulate_mouse_move(on, None, Modifiers::default());
        settle(window);
        let after = window.update(|window, _| window.painted_quads());
        let brought = after
            .iter()
            .any(|quad| !before.iter().any(|drawn| drawn.bounds == quad.bounds));

        window.simulate_mouse_move(away, None, Modifiers::default());
        settle(window);
        brought
    }

    #[gpui::test]
    fn a_button_with_no_words_shows_a_tip_at_rest(cx: &mut TestAppContext) {
        let window = window(cx);
        add(window, &MANY);

        for part in [
            "menu-button",
            "Back",
            "Forward",
            "tab-add",
            "tab-menu-13",
            "tab-list",
        ] {
            assert!(tipped(window, part), "{part}");
        }
        // The tab has words: no tip over it.
        assert!(!tipped(window, "tab-pinned"));
    }

    /// A place of one test for the file of the kept projects and for folders, removed when the
    /// test ends.
    struct Place(PathBuf);

    impl Place {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!("cronus-strip-{}-{name}", process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        /// The file, in a folder that does not exist yet.
        fn file(&self) -> PathBuf {
            self.0.join("data").join("projects.json")
        }

        /// A folder that is there.
        fn folder(&self, name: &str) -> PathBuf {
            let path = self.0.join(name);
            fs::create_dir_all(&path).unwrap();
            path
        }

        /// A folder that is not there.
        fn gone(&self, name: &str) -> PathBuf {
            self.0.join(name)
        }
    }

    impl Drop for Place {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// A strip that keeps its open projects in the file.
    fn strip_keeping<'a>(
        cx: &'a mut TestAppContext,
        file: &Path,
    ) -> (Entity<TabStrip>, &'a mut VisualTestContext) {
        cx.update(|cx| {
            kit::init(cx);
            keep_projects_in(cx, Some(file.to_path_buf()));
        });
        cx.add_window_view(|_, cx| TabStrip::new(cx))
    }

    fn kept(open: &[&PathBuf], shown: Option<&PathBuf>) -> Kept {
        Kept {
            open: open.iter().map(|folder| (*folder).clone()).collect(),
            shown: shown.cloned(),
            pictures: Vec::new(),
            titles: Vec::new(),
        }
    }

    fn shown_workspace(strip: &Entity<TabStrip>, window: &mut VisualTestContext) -> Workspace {
        strip.read_with(window, |strip, _| strip.workspaces.shown())
    }

    #[gpui::test]
    fn the_open_projects_are_written_when_they_change_and_not_when_other_things_do(
        cx: &mut TestAppContext,
    ) {
        let place = Place::new("written");
        let (file, one, two) = (place.file(), place.folder("one"), place.folder("two"));
        let (strip, window) = strip_keeping(cx, &file);
        // Nothing is written while there is nothing to keep.
        assert!(!file.exists());

        strip.update(window, |strip, cx| {
            strip.open(vec![one.clone(), two.clone()], cx)
        });
        assert_eq!(kept_projects::load(&file), kept(&[&one, &two], Some(&two)));

        // Which one is shown is kept, and the home workspace shown is kept as no folder.
        click(window, "tab-one");
        assert_eq!(kept_projects::load(&file), kept(&[&one, &two], Some(&one)));
        click(window, "tab-pinned");
        assert_eq!(kept_projects::load(&file), kept(&[&one, &two], None));

        // What a project is doing is not among what is kept: the file is not written again.
        let before = fs::read(&file).unwrap();
        fs::remove_file(&file).unwrap();
        strip.update(window, |strip, cx| {
            strip.run_or_pause(Workspace::Project(0), cx)
        });
        assert!(!file.exists(), "the file was written for a run state");
        fs::write(&file, before).unwrap();

        strip.update(window, |strip, cx| {
            strip.change(cx, |workspaces| workspaces.close(0))
        });
        assert_eq!(kept_projects::load(&file), kept(&[&two], None));
    }

    /// Lets the strip look at the file again.
    fn wait(window: &VisualTestContext) {
        window.executor().advance_clock(super::CHECK_EVERY * 2);
        window.run_until_parked();
    }

    #[gpui::test]
    fn what_another_program_opens_and_closes_is_followed(cx: &mut TestAppContext) {
        let place = Place::new("followed");
        let file = place.file();
        let [a, b, c, d] = ["a", "b", "c", "d"].map(|name| place.folder(name));
        let (strip, window) = strip_keeping(cx, &file);
        strip.update(window, |strip, cx| {
            strip.open(vec![a.clone(), b.clone()], cx)
        });

        // Opened to be shown there: shown here too.
        kept_projects::save(&file, &kept(&[&a, &b, &c], Some(&c))).unwrap();
        wait(window);
        assert!(shown(window, "tab-c"));
        assert_eq!(shown_workspace(&strip, window), Workspace::Project(2));

        // Closed there while a menu of a tab is open: the menu goes with it.
        click(window, "tab-menu-1");
        assert!(window.update(|_, cx| kit::is_menu_open(cx)));
        kept_projects::save(&file, &kept(&[&b, &c], Some(&b))).unwrap();
        wait(window);
        assert!(!shown(window, "tab-a"));
        assert!(!window.update(|_, cx| kit::is_menu_open(cx)));
        // Another one shown there is that window's own matter.
        assert_eq!(shown_workspace(&strip, window), Workspace::Project(1));

        // Opened there and closed here before the strip looked: both hold.
        kept_projects::save(&file, &kept(&[&b, &c, &d], Some(&d))).unwrap();
        strip.update(window, |strip, cx| strip.close(0, cx));
        assert_eq!(kept_projects::load(&file), kept(&[&c, &d], Some(&c)));
    }

    #[gpui::test]
    fn a_file_that_goes_or_breaks_closes_nothing(cx: &mut TestAppContext) {
        let place = Place::new("breaks");
        let (file, a) = (place.file(), place.folder("a"));
        let (strip, window) = strip_keeping(cx, &file);
        strip.update(window, |strip, cx| strip.open(vec![a.clone()], cx));

        fs::write(&file, "{\"projects\": [").unwrap();
        wait(window);
        assert!(shown(window, "tab-a"));
        fs::remove_file(&file).unwrap();
        wait(window);
        assert!(shown(window, "tab-a"));
    }

    #[gpui::test]
    fn the_projects_come_back_with_their_order_and_the_shown_one(cx: &mut TestAppContext) {
        let place = Place::new("restored");
        let file = place.file();
        let [a, b, c] = ["a", "b", "c"].map(|name| place.folder(name));
        {
            let (strip, window) = strip_keeping(cx, &file);
            strip.update(window, |strip, cx| {
                strip.open(vec![a.clone(), b.clone(), c.clone()], cx)
            });
            click(window, "tab-b");
        }

        // The application starts again.
        let (strip, window) = cx.add_window_view(|_, cx| TabStrip::new(cx));
        window.run_until_parked();

        let [first, second, third] =
            ["tab-a", "tab-b", "tab-c"].map(|part| window.debug_bounds(part).expect(part));
        assert!(first.right() <= second.left() && second.right() <= third.left());
        assert_eq!(shown_workspace(&strip, window), Workspace::Project(1));
        // All of them are there: no sign of a folder that was not found.
        assert!(!shown(window, "tab-sign-0") && !shown(window, "tab-sign-1"));
    }

    #[gpui::test]
    fn the_home_workspace_is_the_one_shown_again_when_it_was_shown(cx: &mut TestAppContext) {
        let place = Place::new("home-shown");
        let file = place.file();
        let a = place.folder("a");
        {
            let (strip, window) = strip_keeping(cx, &file);
            strip.update(window, |strip, cx| strip.open(vec![a.clone()], cx));
            click(window, "tab-pinned");
        }

        let (strip, window) = cx.add_window_view(|_, cx| TabStrip::new(cx));

        assert!(shown(window, "tab-a"));
        assert_eq!(shown_workspace(&strip, window), Workspace::Home);
    }

    #[gpui::test]
    fn a_file_that_is_damaged_gives_the_home_workspace_alone_and_is_written_over(
        cx: &mut TestAppContext,
    ) {
        let place = Place::new("damaged");
        let file = place.file();
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, "{\"projects\": [\"c:/a\"").unwrap();
        let a = place.folder("a");

        let (strip, window) = strip_keeping(cx, &file);
        assert!(!shown(window, "tab-menu-0"));
        assert_eq!(shown_workspace(&strip, window), Workspace::Home);

        strip.update(window, |strip, cx| strip.open(vec![a.clone()], cx));
        assert_eq!(kept_projects::load(&file), kept(&[&a], Some(&a)));
    }

    #[gpui::test]
    fn a_place_that_cannot_be_written_does_not_break_the_strip_and_is_tried_again(
        cx: &mut TestAppContext,
    ) {
        let place = Place::new("unwritable");
        // A file where the folder of the file should be.
        let blocked = place.folder("blocked");
        let in_the_way = blocked.join("data");
        fs::write(&in_the_way, "not a folder").unwrap();
        let (a, b) = (place.folder("a"), place.folder("b"));
        let (strip, window) = strip_keeping(cx, &blocked.join("data").join("projects.json"));

        strip.update(window, |strip, cx| strip.open(vec![a.clone()], cx));
        assert!(shown(window, "tab-a"));
        assert!(!blocked.join("data").join("projects.json").exists());

        // The place is made right, and the next change writes everything that is open.
        let right = place.file();
        window.update(|_, cx| keep_projects_in(cx, Some(right.clone())));
        strip.update(window, |strip, cx| strip.open(vec![b.clone()], cx));
        assert_eq!(kept_projects::load(&right), kept(&[&a, &b], Some(&b)));
    }

    #[gpui::test]
    fn a_folder_that_is_gone_keeps_its_tab_with_a_sign_and_can_be_closed(cx: &mut TestAppContext) {
        let place = Place::new("gone");
        let file = place.file();
        let (here, gone, also) = (
            place.folder("here"),
            place.gone("gone"),
            place.folder("also"),
        );
        kept_projects::save(&file, &kept(&[&here, &gone, &also], Some(&gone))).unwrap();

        let (strip, window) = strip_keeping(cx, &file);
        window.run_until_parked();

        // All three tabs are there, and only the one of the folder that is gone has the sign.
        assert!(
            shown(window, "tab-here") && shown(window, "tab-gone") && shown(window, "tab-also")
        );
        assert!(shown(window, "tab-sign-1"));
        assert!(!shown(window, "tab-sign-0") && !shown(window, "tab-sign-2"));
        assert_eq!(shown_workspace(&strip, window), Workspace::Project(1));

        // The others work as they do, and the one that is gone is shown too.
        click(window, "tab-also");
        assert_eq!(shown_workspace(&strip, window), Workspace::Project(2));
        click(window, "tab-gone");
        assert_eq!(shown_workspace(&strip, window), Workspace::Project(1));

        // It is closed by its menu as the others are, and the sign goes with it.
        click(window, "tab-menu-1");
        window.simulate_keystrokes("down down down down down enter");
        assert!(!shown(window, "tab-gone"));
        assert!(!shown(window, "tab-sign-1") && !shown(window, "tab-sign-0"));
        assert_eq!(kept_projects::load(&file).open, vec![here, also]);
    }

    #[gpui::test]
    fn a_project_that_is_moved_keeps_its_place_in_the_file_and_stays_shown(
        cx: &mut TestAppContext,
    ) {
        let place = Place::new("moved");
        let file = place.file();
        let [a, b, c] = ["a", "b", "c"].map(|name| place.folder(name));
        let (strip, window) = strip_keeping(cx, &file);
        strip.update(window, |strip, cx| {
            strip.open(vec![a.clone(), b.clone(), c.clone()], cx)
        });
        click(window, "tab-a");

        strip.update(window, |strip, cx| strip.move_project(0, 2, cx));

        assert_eq!(kept_projects::load(&file), kept(&[&b, &c, &a], Some(&a)));
        assert_eq!(shown_workspace(&strip, window), Workspace::Project(2));
        let [first, second, third] =
            ["tab-b", "tab-c", "tab-a"].map(|part| window.debug_bounds(part).expect(part));
        assert!(first.right() <= second.left() && second.right() <= third.left());
    }

    /// A strip alone in its window, with the projects of these folders open.
    fn bare<'a>(
        cx: &'a mut TestAppContext,
        folders: &[&str],
    ) -> (Entity<TabStrip>, &'a mut VisualTestContext) {
        cx.update(kit::init);
        let (strip, window) = cx.add_window_view(|_, cx| TabStrip::new(cx));
        let folders = folders.iter().map(PathBuf::from).collect();
        strip.update(window, |strip, cx| strip.open(folders, cx));
        (strip, window)
    }

    /// The names of the tabs of the projects, in their order.
    fn order(strip: &Entity<TabStrip>, window: &mut VisualTestContext) -> Vec<String> {
        strip.read_with(window, |strip, _| {
            (0..strip.workspaces.projects().len())
                .map(|at| strip.workspaces.name(at))
                .collect()
        })
    }

    /// Lets the window draw what the pointer has brought about.
    fn settle(window: &mut VisualTestContext) {
        window.update(|window, _| window.refresh());
        window.run_until_parked();
    }

    /// Presses the pointer on the middle of the part and moves it a little with the button down, as
    /// far as a tab is taken.
    fn grab(window: &mut VisualTestContext, part: &'static str) {
        let from = bounds(window, part).center();
        window.simulate_mouse_move(from, None, Modifiers::default());
        window.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
        window.simulate_mouse_move(
            from + point(px(6.0), px(6.0)),
            MouseButton::Left,
            Modifiers::default(),
        );
        settle(window);
    }

    /// Carries the pointer, with the button down, to a point.
    fn carry(window: &mut VisualTestContext, to: Point<Pixels>) {
        window.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
        settle(window);
    }

    fn let_go(window: &mut VisualTestContext, at: Point<Pixels>) {
        window.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
        settle(window);
    }

    /// A point in the start half of the tab, or in its end half, at its middle across.
    fn in_half(window: &mut VisualTestContext, tab: &'static str, after: bool) -> Point<Pixels> {
        let (bounds, place) = (
            bounds(window, tab),
            window.update(|_, cx| interface::tabs_place(cx)),
        );
        let part = if after { 0.75 } else { 0.25 };
        match place {
            TabsPlace::Top | TabsPlace::Bottom => {
                point(bounds.left() + bounds.size.width * part, bounds.center().y)
            }
            TabsPlace::Left | TabsPlace::Right => {
                point(bounds.center().x, bounds.top() + bounds.size.height * part)
            }
        }
    }

    /// The places of the lines of the accent colour that are drawn, and whether a tab is carried.
    fn lines(window: &mut VisualTestContext) -> Vec<Bounds<ScaledPixels>> {
        let mut lines = window.update(|window, cx| {
            let accent = Hsla::from(theme::palette(cx).accent);
            window
                .painted_quads()
                .into_iter()
                .filter(|quad| {
                    let widths = quad.border_widths;
                    let bordered = quad.border_color == accent
                        && [widths.left, widths.top, widths.right, widths.bottom]
                            .iter()
                            .any(|width| width.as_f32() > 0.0);
                    // Where no corner is rounded the border is drawn as strips of a filled quad.
                    bordered || quad.background.as_solid() == Some(accent)
                })
                .map(|quad| quad.bounds)
                .collect::<Vec<_>>()
        });
        // A quad is painted in pieces, one for each part of its clip.
        lines.dedup();
        lines
    }

    fn zone(window: &mut VisualTestContext, at: usize, after: bool) -> Bounds<ScaledPixels> {
        let part: &'static str = Box::leak(
            format!("tab-drop-{at}-{}", if after { "end" } else { "start" }).into_boxed_str(),
        );
        let scale = window.update(|window, _| window.scale_factor());
        bounds(window, part).scale(scale)
    }

    fn is_carried(window: &mut VisualTestContext) -> bool {
        window.update(|_, cx| cx.has_active_drag())
    }

    #[gpui::test]
    fn a_tab_let_go_over_the_end_of_another_stands_after_it(cx: &mut TestAppContext) {
        let (strip, window) = bare(cx, &["c:/a/one", "c:/a/two", "c:/a/three"]);

        grab(window, "tab-one");
        assert!(is_carried(window));
        // Over the start of the second the carried tab would stay where it is.
        let over = in_half(window, "tab-two", false);
        carry(window, over);
        assert!(lines(window).is_empty());
        let over = in_half(window, "tab-two", true);
        carry(window, over);
        let at_the_end = zone(window, 1, true);
        assert_eq!(lines(window), [at_the_end]);

        let_go(window, over);

        assert!(!is_carried(window));
        assert_eq!(order(&strip, window), ["two", "one", "three"]);
        assert!(lines(window).is_empty());
        let [first, second, third] =
            ["tab-two", "tab-one", "tab-three"].map(|part| bounds(window, part));
        assert!(first.right() <= second.left() && second.right() <= third.left());
    }

    #[gpui::test]
    fn a_tab_let_go_over_the_start_of_the_first_stands_first_after_the_home_tab(
        cx: &mut TestAppContext,
    ) {
        let (strip, window) = bare(cx, &["c:/a/one", "c:/a/two", "c:/a/three"]);

        grab(window, "tab-three");
        let over = in_half(window, "tab-one", false);
        carry(window, over);
        let at_the_start = zone(window, 0, false);
        assert_eq!(lines(window), [at_the_start]);
        let_go(window, over);

        assert_eq!(order(&strip, window), ["three", "one", "two"]);
        let home = bounds(window, "tab-pinned");
        let first = bounds(window, "tab-three");
        assert!(home.right() <= first.left());
    }

    #[gpui::test]
    fn where_letting_go_would_change_nothing_no_line_is_seen_and_nothing_moves(
        cx: &mut TestAppContext,
    ) {
        let (strip, window) = bare(cx, &["c:/a/one", "c:/a/two", "c:/a/three"]);

        // The second, over its own halves and over the halves next to them: each is the place it
        // already has.
        grab(window, "tab-two");
        for (tab, after) in [
            ("tab-two", false),
            ("tab-two", true),
            ("tab-one", true),
            ("tab-three", false),
        ] {
            let over = in_half(window, tab, after);
            carry(window, over);
            assert!(lines(window).is_empty(), "{tab} {after}");
        }
        let over = in_half(window, "tab-three", false);
        let_go(window, over);

        assert_eq!(order(&strip, window), ["one", "two", "three"]);
        assert!(!is_carried(window));
    }

    #[gpui::test]
    fn letting_go_over_the_home_tab_a_button_or_nothing_changes_nothing(cx: &mut TestAppContext) {
        let (strip, window) = bare(cx, &["c:/a/one", "c:/a/two", "c:/a/three"]);
        let places = [
            bounds(window, "tab-pinned").center(),
            bounds(window, "tab-add").center(),
            point(px(900.0), px(300.0)),
        ];

        for place in places {
            grab(window, "tab-three");
            let over = in_half(window, "tab-one", false);
            carry(window, over);
            assert_eq!(lines(window).len(), 1);
            carry(window, place);
            assert!(lines(window).is_empty(), "{place:?}");
            let_go(window, place);

            assert_eq!(order(&strip, window), ["one", "two", "three"], "{place:?}");
            assert!(!is_carried(window), "{place:?}");
        }
    }

    /// Carries files of the system over the window, as another program does.
    fn bring(window: &mut VisualTestContext, paths: &[&PathBuf], to: Point<Pixels>) {
        let paths = ExternalPaths(paths.iter().map(|path| (*path).clone()).collect());
        window.simulate_event(FileDropEvent::Entered {
            position: to,
            paths,
        });
        window.simulate_event(FileDropEvent::Pending { position: to });
        settle(window);
    }

    fn hover_with(window: &mut VisualTestContext, to: Point<Pixels>) {
        window.simulate_event(FileDropEvent::Pending { position: to });
        settle(window);
    }

    fn drop_at(window: &mut VisualTestContext, at: Point<Pixels>) {
        window.simulate_event(FileDropEvent::Submit { position: at });
        settle(window);
    }

    /// Whether each line that is drawn lies along the start of its part, and whether along the end.
    fn line_ends(window: &mut VisualTestContext) -> Vec<(bool, bool)> {
        window.update(|window, cx| {
            let accent = Hsla::from(theme::palette(cx).accent);
            let mut ends = window
                .painted_quads()
                .into_iter()
                .filter_map(|quad| {
                    if quad.background.as_solid() == Some(accent) {
                        // A strip of a border without rounded corners: the quad is the whole part,
                        // and the clip leaves the strip of it.
                        let strip = quad.content_mask.bounds.intersect(&quad.bounds);
                        let (from, to) = (quad.bounds.left(), quad.bounds.right());
                        return Some((strip.right() < to, strip.left() > from));
                    }
                    let widths = quad.border_widths;
                    let ends = (widths.left.as_f32() > 0.0, widths.right.as_f32() > 0.0);
                    (quad.border_color == accent && ends != (false, false)).then_some(ends)
                })
                .collect::<Vec<_>>();
            ends.dedup();
            ends
        })
    }

    /// The part as it is painted.
    fn whole(window: &mut VisualTestContext, part: &'static str) -> Bounds<ScaledPixels> {
        let scale = window.update(|window, _| window.scale_factor());
        bounds(window, part).scale(scale)
    }

    #[gpui::test]
    fn a_folder_let_go_over_the_tabs_becomes_a_project_where_the_line_is(cx: &mut TestAppContext) {
        let place = Place::new("drop-between");
        let (first, second) = (place.folder("new-one"), place.folder("new-two"));
        let (strip, window) = bare(cx, &["c:/a/one", "c:/a/two"]);

        let over = in_half(window, "tab-two", false);
        bring(window, &[&first, &second], over);
        let before_the_second = zone(window, 1, false);
        assert_eq!(lines(window), [before_the_second]);
        drop_at(window, over);

        assert_eq!(order(&strip, window), ["one", "new-one", "new-two", "two"]);
        assert_eq!(shown_workspace(&strip, window), Workspace::Project(2));
        assert!(lines(window).is_empty());
        assert!(!is_carried(window));
    }

    #[gpui::test]
    fn a_folder_let_go_beside_the_tabs_stands_last_and_over_the_home_tab_first(
        cx: &mut TestAppContext,
    ) {
        let place = Place::new("drop-beside");
        let [last, by_the_button, first] =
            ["last", "by-the-button", "first"].map(|name| place.folder(name));
        let (strip, window) = bare(cx, &["c:/a/one"]);
        window.simulate_resize(size(px(1280.0), px(800.0)));

        let empty = bounds(window, "tab-strip").top_right() + point(px(-20.0), px(10.0));
        bring(window, &[&last], empty);
        let rest = whole(window, "tab-drop-rest");
        assert_eq!(lines(window), [rest]);
        assert_eq!(line_ends(window), [(true, false)]);
        drop_at(window, empty);
        assert_eq!(order(&strip, window), ["one", "last"]);

        let button = bounds(window, "tab-add").center();
        bring(window, &[&by_the_button], button);
        drop_at(window, button);
        assert_eq!(order(&strip, window), ["one", "last", "by-the-button"]);

        let home = bounds(window, "tab-pinned").center();
        bring(window, &[&first], home);
        let pinned = whole(window, "tab-drop-pinned");
        assert_eq!(lines(window), [pinned]);
        assert_eq!(line_ends(window), [(false, true)]);
        drop_at(window, home);
        assert_eq!(
            order(&strip, window),
            ["first", "one", "last", "by-the-button"]
        );
        assert_eq!(shown_workspace(&strip, window), Workspace::Project(0));
    }

    #[gpui::test]
    fn a_folder_can_be_let_go_at_every_place_of_the_strip(cx: &mut TestAppContext) {
        let place = Place::new("drop-places");
        let (strip, window) = bare(cx, &["c:/a/one", "c:/a/two"]);
        window.simulate_resize(size(px(1280.0), px(800.0)));

        for (at, side) in [TabsPlace::Left, TabsPlace::Bottom, TabsPlace::Right]
            .into_iter()
            .enumerate()
        {
            self::place(window, side);
            settle(window);
            let folder = place.folder(&format!("at-{at}"));
            let over = in_half(window, "tab-one", true);
            bring(window, &[&folder], over);
            let after_the_first = zone(window, 0, true);
            assert_eq!(lines(window), [after_the_first], "{side:?}");
            drop_at(window, over);
            assert_eq!(order(&strip, window)[1], format!("at-{at}"), "{side:?}");
        }
        // Under the last line of a column all of the rest is the end.
        let below = bounds(window, "tab-drop-rest").bottom_right() - point(px(20.0), px(20.0));
        let folder = place.folder("below");
        bring(window, &[&folder], below);
        let rest = whole(window, "tab-drop-rest");
        assert_eq!(lines(window), [rest]);
        drop_at(window, below);
        assert_eq!(order(&strip, window).last().unwrap(), "below");
    }

    #[gpui::test]
    fn a_folder_that_is_open_is_only_shown_and_files_are_left_out(cx: &mut TestAppContext) {
        let place = Place::new("drop-open");
        let (open, new) = (place.folder("open"), place.folder("new"));
        let file = place.0.join("notes.txt");
        fs::write(&file, "words").unwrap();
        let (strip, window) = bare(cx, &[open.to_str().unwrap(), "c:/a/two"]);
        let over = in_half(window, "tab-two", true);

        // A file alone: no line, and nothing happens.
        bring(window, &[&file], over);
        assert!(lines(window).is_empty());
        drop_at(window, over);
        assert_eq!(order(&strip, window), ["open", "two"]);
        assert_eq!(shown_workspace(&strip, window), Workspace::Project(1));

        bring(window, &[&open], over);
        drop_at(window, over);
        assert_eq!(order(&strip, window), ["open", "two"]);
        assert_eq!(shown_workspace(&strip, window), Workspace::Project(0));

        bring(window, &[&file, &new], over);
        assert_eq!(lines(window).len(), 1);
        drop_at(window, over);
        assert_eq!(order(&strip, window), ["open", "two", "new"]);
    }

    #[gpui::test]
    fn a_folder_carried_away_or_let_go_outside_the_strip_opens_nothing(cx: &mut TestAppContext) {
        let place = Place::new("drop-outside");
        let folder = place.folder("new");
        let (strip, window) = bare(cx, &["c:/a/one"]);
        window.simulate_resize(size(px(1280.0), px(800.0)));
        let over = in_half(window, "tab-one", true);
        let outside = point(px(600.0), px(400.0));

        bring(window, &[&folder], over);
        assert_eq!(lines(window).len(), 1);
        hover_with(window, outside);
        assert!(lines(window).is_empty());
        drop_at(window, outside);
        assert_eq!(order(&strip, window), ["one"]);

        bring(window, &[&folder], over);
        window.simulate_event(FileDropEvent::Exited);
        settle(window);
        assert!(lines(window).is_empty());
        assert!(!is_carried(window));
        assert_eq!(order(&strip, window), ["one"]);
    }

    #[gpui::test]
    fn the_home_tab_cannot_be_taken(cx: &mut TestAppContext) {
        let (strip, window) = bare(cx, &["c:/a/one", "c:/a/two"]);

        grab(window, "tab-pinned");
        assert!(!is_carried(window));
        let over = in_half(window, "tab-two", true);
        carry(window, over);
        let_go(window, over);

        assert_eq!(order(&strip, window), ["one", "two"]);
        assert!(!is_carried(window));
    }

    #[gpui::test]
    fn the_shown_workspace_stays_shown_and_its_project_goes_with_its_tab(cx: &mut TestAppContext) {
        let (strip, window) = bare(cx, &["c:/a/one", "c:/a/two", "c:/a/three"]);
        click(window, "tab-two");
        strip.update(window, |strip, cx| {
            strip.run_or_pause(Workspace::Project(0), cx);
            strip.set_settings_open(Workspace::Project(0), true, cx);
        });
        click(window, "tab-two");
        let shown = |strip: &Entity<TabStrip>, window: &mut VisualTestContext| {
            strip.read_with(window, |strip, _| {
                strip.workspaces.shown_folder().map(PathBuf::from)
            })
        };
        assert_eq!(
            shown(&strip, window),
            Some(PathBuf::from("c:/a/two")),
            "set up"
        );

        // The shown one is not the carried one, which was before it and goes after it.
        grab(window, "tab-one");
        let over = in_half(window, "tab-three", true);
        carry(window, over);
        let_go(window, over);

        assert_eq!(order(&strip, window), ["two", "three", "one"]);
        assert_eq!(shown(&strip, window), Some(PathBuf::from("c:/a/two")));
        strip.read_with(window, |strip, _| {
            let moved = strip.workspaces.projects().len() - 1;
            assert_eq!(
                strip.workspaces.run_state(Workspace::Project(moved)),
                RunState::Running
            );
            assert!(strip.workspaces.settings_open(Workspace::Project(moved)));
            assert_eq!(
                strip.workspaces.run_state(Workspace::Project(0)),
                RunState::Stopped
            );
        });

        // The shown one is the carried one.
        grab(window, "tab-two");
        let over = in_half(window, "tab-one", true);
        carry(window, over);
        let_go(window, over);
        assert_eq!(order(&strip, window), ["three", "one", "two"]);
        assert_eq!(shown(&strip, window), Some(PathBuf::from("c:/a/two")));
        assert_eq!(shown_workspace(&strip, window), Workspace::Project(2));
    }

    #[gpui::test]
    fn at_each_place_of_the_strip_the_line_lies_along_the_end_the_pointer_is_nearer(
        cx: &mut TestAppContext,
    ) {
        let (strip, window) = bare(cx, &["c:/a/one", "c:/a/two", "c:/a/three"]);
        let tabs = ["tab-one", "tab-two", "tab-three"];
        // The tab carried, the tab it is carried over and the half of that one; each would change
        // the order.
        let carries = [
            ("tab-one", 1, true),
            ("tab-one", 2, false),
            ("tab-one", 2, true),
            ("tab-three", 0, false),
            ("tab-three", 1, false),
        ];

        for side in TabsPlace::ALL {
            place(window, side);
            for (carried, at, after) in carries {
                grab(window, carried);
                let to = in_half(window, tabs[at], after);
                carry(window, to);

                let line = zone(window, at, after);
                let context = format!("{side:?} {carried} over {at} {after}");
                assert_eq!(lines(window), [line], "{context}");
                // The line lies along the outer side of its half of the tab.
                let scale = window.update(|window, _| window.scale_factor());
                let tab = bounds(window, tabs[at]).scale(scale);
                if !after {
                    assert_eq!(line.origin, tab.origin, "{context}");
                } else if matches!(side, TabsPlace::Top | TabsPlace::Bottom) {
                    assert_eq!(line.right(), tab.right(), "{context}");
                } else {
                    assert_eq!(line.bottom(), tab.bottom(), "{context}");
                }

                // Let go over nothing: the order is as it was.
                let away = point(px(900.0), px(300.0));
                carry(window, away);
                let_go(window, away);
                assert_eq!(order(&strip, window), ["one", "two", "three"], "{context}");
            }

            // And let go over a place, and back again.
            grab(window, "tab-three");
            let over = in_half(window, "tab-one", false);
            carry(window, over);
            let_go(window, over);
            assert_eq!(order(&strip, window), ["three", "one", "two"], "{side:?}");
            grab(window, "tab-three");
            let over = in_half(window, "tab-two", true);
            carry(window, over);
            let_go(window, over);
            assert_eq!(order(&strip, window), ["one", "two", "three"], "{side:?}");
        }
    }

    #[gpui::test]
    fn a_press_that_hardly_moves_shows_the_workspace_and_carries_nothing(cx: &mut TestAppContext) {
        let (strip, window) = bare(cx, &["c:/a/one", "c:/a/two"]);

        let on = bounds(window, "tab-one").center();
        window.simulate_mouse_move(on, None, Modifiers::default());
        window.simulate_mouse_down(on, MouseButton::Left, Modifiers::default());
        window.simulate_mouse_move(
            on + point(px(1.0), px(0.0)),
            MouseButton::Left,
            Modifiers::default(),
        );
        assert!(!is_carried(window));
        window.simulate_mouse_up(on, MouseButton::Left, Modifiers::default());

        assert_eq!(shown_workspace(&strip, window), Workspace::Project(0));
        assert_eq!(order(&strip, window), ["one", "two"]);
    }

    #[gpui::test]
    fn a_tab_that_was_carried_is_kept_in_its_new_place(cx: &mut TestAppContext) {
        let place = Place::new("carried");
        let file = place.file();
        let [a, b, c] = ["a", "b", "c"].map(|name| place.folder(name));
        let (strip, window) = strip_keeping(cx, &file);
        strip.update(window, |strip, cx| {
            strip.open(vec![a.clone(), b.clone(), c.clone()], cx)
        });

        grab(window, "tab-a");
        let over = in_half(window, "tab-c", true);
        carry(window, over);
        let_go(window, over);

        assert_eq!(kept_projects::load(&file), kept(&[&b, &c, &a], Some(&c)));
    }

    /// A picture of this size in a file of the place.
    fn picture_file(place: &Place, name: &str, width: u32, height: u32) -> PathBuf {
        let file = place.0.join(name);
        image::RgbaImage::from_pixel(width, height, image::Rgba([40, 120, 200, 255]))
            .save(&file)
            .unwrap();
        file
    }

    fn copies(file: &Path) -> Vec<PathBuf> {
        fs::read_dir(project_pictures::folder_beside(file))
            .map(|entries| {
                entries
                    .map(|entry| entry.unwrap().path())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    }

    /// Gives the project of `folder` the picture of `source`, as the settings of the project do
    /// once the dialog is answered, and waits for it to be read.
    fn give(
        strip: &Entity<TabStrip>,
        window: &mut VisualTestContext,
        folder: &Path,
        source: PathBuf,
    ) {
        let folder = folder.to_path_buf();
        strip.update_in(window, |strip, window, cx| {
            strip.give_picture(folder, source, window, cx)
        });
        window.run_until_parked();
    }

    /// The whole window of the application started from what the file keeps, with the settings of
    /// the first project open and its tab shown.
    fn shell_keeping<'a>(cx: &'a mut TestAppContext, file: &Path) -> &'a mut VisualTestContext {
        cx.update(|cx| {
            kit::init(cx);
            commands::start(cx);
            keep_projects_in(cx, Some(file.to_path_buf()));
        });
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));
        window.simulate_resize(size(px(1280.0), px(800.0)));
        window.run_until_parked();
        window
    }

    /// Presses the button of the settings of the project, which asks for a file, and answers the
    /// dialog with these.
    fn choose_in_settings(window: &mut VisualTestContext, files: Vec<PathBuf>) {
        click(window, "project-picture-choose");
        window.simulate_path_prompt_response(|options| {
            assert!(options.files && !options.directories && !options.multiple);
            Some(files)
        });
        window.run_until_parked();
    }

    #[gpui::test]
    fn the_menu_of_a_tab_does_not_offer_pictures(cx: &mut TestAppContext) {
        let place = Place::new("picture-menu");
        let (file, one) = (place.file(), place.folder("one"));
        let (strip, window) = strip_keeping(cx, &file);
        strip.update(window, |strip, cx| strip.open(vec![one.clone()], cx));

        // The settings, the folder and its path, the run, and the closing: five entries that can
        // be taken, and the last of them closes the project.
        click(window, "tab-menu-0");
        window.simulate_keystrokes("down down down down down enter");

        assert!(!shown(window, "tab-one"));
    }

    #[gpui::test]
    fn a_picture_is_chosen_in_the_settings_shown_on_the_tab_and_the_head_and_taken_back(
        cx: &mut TestAppContext,
    ) {
        let place = Place::new("picture");
        let (file, one, two) = (place.file(), place.folder("one"), place.folder("two"));
        let source = picture_file(&place, "mine.png", 400, 100);
        {
            let (strip, window) = strip_keeping(cx, &file);
            strip.update(window, |strip, cx| {
                strip.open(vec![one.clone(), two.clone()], cx)
            });
        }
        let window = shell_keeping(cx, &file);
        click(window, "tab-one");
        click(window, "project-settings");
        assert!(shown(window, "project-picture-choose"));
        assert!(!shown(window, "project-picture-remove"));
        assert!(!shown(window, "tab-picture-0"));

        choose_in_settings(window, vec![source.clone()]);

        // On the tab of that project and no other, in its head and in the page, and kept as a
        // small copy of its own.
        assert!(shown(window, "tab-picture-0") && !shown(window, "tab-picture-1"));
        assert!(shown(window, "project-picture") && shown(window, "project-settings-picture"));
        assert!(shown(window, "project-picture-remove"));
        let kept_copies = copies(&file);
        assert_eq!(kept_copies.len(), 1);
        assert_eq!(image::image_dimensions(&kept_copies[0]).unwrap(), (128, 32));
        assert_eq!(
            kept_projects::load(&file).pictures,
            vec![(
                one.clone(),
                kept_copies[0]
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            )]
        );
        // The file the person chose is theirs: it may go, and the picture stays.
        fs::remove_file(&source).unwrap();
        window.run_until_parked();
        assert!(shown(window, "tab-picture-0"));

        // A new choice takes the place of the old one and its copy goes.
        let other = picture_file(&place, "other.png", 50, 50);
        choose_in_settings(window, vec![other]);
        let now = copies(&file);
        assert_eq!(now.len(), 1);
        assert_ne!(now, kept_copies);

        // Taken back, the folder and the letters are there again and nothing is left.
        click(window, "project-picture-remove");
        assert!(!shown(window, "tab-picture-0") && !shown(window, "project-picture"));
        // The page shows the letters again.
        assert!(shown(window, "project-settings-picture"));
        assert!(!shown(window, "project-picture-remove"));
        assert!(copies(&file).is_empty());
        assert!(kept_projects::load(&file).pictures.is_empty());
    }

    #[gpui::test]
    fn the_buttons_of_the_settings_stay_inside_their_cards(cx: &mut TestAppContext) {
        let place = Place::new("picture-narrow");
        let (file, one) = (place.file(), place.folder("one"));
        let source = picture_file(&place, "mine.png", 400, 100);
        {
            let (strip, window) = strip_keeping(cx, &file);
            strip.update(window, |strip, cx| strip.open(vec![one.clone()], cx));
            strip.update(window, |strip, cx| strip.set_title(&one, "other", cx));
        }
        let window = shell_keeping(cx, &file);
        click(window, "tab-other");
        click(window, "project-settings");
        choose_in_settings(window, vec![source]);

        for (language, heading, words) in [
            (
                LanguageChoice::English,
                "text:Name on the tab",
                "text:Remove picture",
            ),
            (
                LanguageChoice::Russian,
                "text:Название на табе",
                "text:Убрать картинку",
            ),
        ] {
            window.update(|_, cx| crate::language::choose(cx, language));
            // Down to the least width the window takes.
            for width in [1280.0, 1000.0, 900.0, 800.0, 720.0, SMALLEST_SIZE.0] {
                window.simulate_resize(size(px(width), px(800.0)));
                window.run_until_parked();
                let at = format!("{language:?}, {width}");
                let column = bounds(window, "project-settings-column");
                let (page, card) = window
                    .update(|_, cx| (crate::sheet::page(px(width), cx), crate::sheet::card(cx)));
                let side = page.column.padding.left.unwrap();
                let padding = card.frame.padding.left.unwrap();
                let inside = px(side + padding + theme::LINE_THICKNESS);
                let (start, end) = (column.left() + inside, column.right() - inside);
                let parts = [
                    "project-name-field",
                    "project-name-reset",
                    "project-settings-picture",
                    "project-picture-choose",
                    "project-picture-remove",
                ]
                .map(|part| (part, bounds(window, part)));
                for (part, place) in parts {
                    assert!(place.left() >= start - px(0.5), "{at}: {part}");
                    assert!(place.right() <= end + px(0.5), "{at}: {part}");
                }
                for (one, (part, place)) in parts.iter().enumerate() {
                    for (other, beside) in &parts[one + 1..] {
                        assert!(!place.intersects(beside), "{at}: {part} over {other}");
                    }
                }
                let field = parts[0].1.size.width;
                let enough = px(card.beside.width.unwrap()).min(end - start);
                assert!(field >= enough - px(0.5), "{at}: a field of {field:?}");
                assert!(
                    bounds(window, heading).right() <= end + px(0.5),
                    "{at}: the heading"
                );
                // The words of a button that is cut stay in it too.
                let words = bounds(window, words);
                assert!(words.right() <= parts[4].1.right(), "{at}: the words");
            }
        }
    }

    #[gpui::test]
    fn the_settings_of_the_home_workspace_offer_no_picture(cx: &mut TestAppContext) {
        let place = Place::new("picture-home");
        let (file, one) = (place.file(), place.folder("one"));
        {
            let (strip, window) = strip_keeping(cx, &file);
            strip.update(window, |strip, cx| strip.open(vec![one.clone()], cx));
        }
        let window = shell_keeping(cx, &file);

        click(window, "tab-one");
        click(window, "project-settings");
        assert!(shown(window, "project-picture-choose"));
        click(window, "tab-pinned");
        click(window, "project-settings");
        assert!(shown(window, "project-settings-page"));
        assert!(!shown(window, "project-picture-choose"));
    }

    /// A picture in the folder of a project: two colours, or a black mark on nothing.
    fn project_file(folder: &Path, name: &str, is_mark: bool) {
        let file = folder.join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        image::RgbaImage::from_fn(32, 32, |x, _| match (x < 16, is_mark) {
            (true, true) => image::Rgba([0, 0, 0, 255]),
            (false, true) => image::Rgba([0, 0, 0, 0]),
            (true, false) => image::Rgba([200, 60, 40, 255]),
            (false, false) => image::Rgba([40, 60, 200, 255]),
        })
        .save(file)
        .unwrap();
    }

    #[gpui::test]
    fn a_project_is_shown_with_the_picture_found_in_its_folder(cx: &mut TestAppContext) {
        let place = Place::new("found");
        let (file, one, two) = (place.file(), place.folder("one"), place.folder("two"));
        project_file(&one, "assets/logo.png", false);
        {
            let (strip, window) = strip_keeping(cx, &file);
            strip.update(window, |strip, cx| {
                strip.open(vec![one.clone(), two.clone()], cx)
            });
            window.run_until_parked();
            // As soon as the project is opened, and on its own tab only.
            assert!(shown(window, "tab-picture-0") && !shown(window, "tab-picture-1"));
        }

        // And after a restart, though nothing of it is kept.
        let window = shell_keeping(cx, &file);
        assert!(shown(window, "tab-picture-0") && !shown(window, "tab-picture-1"));
        assert!(kept_projects::load(&file).pictures.is_empty() && copies(&file).is_empty());
        click(window, "tab-one");
        assert!(shown(window, "project-picture"));

        // The settings say where it is from, and there is nothing to take back.
        click(window, "project-settings");
        assert!(shown(window, "project-picture-found"));
        assert!(!shown(window, "project-picture-remove"));
        click(window, "tab-two");
        click(window, "project-settings");
        assert!(shown(window, "project-settings-picture"));
        assert!(!shown(window, "project-picture-found"));
    }

    #[gpui::test]
    fn a_given_picture_takes_the_place_of_the_found_one_until_it_is_taken_back(
        cx: &mut TestAppContext,
    ) {
        let place = Place::new("found-given");
        let (file, one) = (place.file(), place.folder("one"));
        project_file(&one, "icon.png", false);
        let source = picture_file(&place, "mine.png", 50, 50);
        {
            let (strip, window) = strip_keeping(cx, &file);
            strip.update(window, |strip, cx| strip.open(vec![one.clone()], cx));
        }
        let window = shell_keeping(cx, &file);
        click(window, "tab-one");
        click(window, "project-settings");

        choose_in_settings(window, vec![source]);
        assert!(shown(window, "tab-picture-0") && !shown(window, "project-picture-found"));

        click(window, "project-picture-remove");
        assert!(shown(window, "tab-picture-0") && shown(window, "project-picture-found"));
        assert!(!shown(window, "project-picture-remove"));
        // The file of the project was never touched.
        assert!(one.join("icon.png").exists());
    }

    #[gpui::test]
    fn opening_the_settings_looks_for_the_picture_anew(cx: &mut TestAppContext) {
        let place = Place::new("found-anew");
        let (file, one) = (place.file(), place.folder("one"));
        {
            let (strip, window) = strip_keeping(cx, &file);
            strip.update(window, |strip, cx| strip.open(vec![one.clone()], cx));
        }
        let window = shell_keeping(cx, &file);
        click(window, "tab-one");
        assert!(!shown(window, "tab-picture-0"));

        project_file(&one, "icon.png", false);
        click(window, "project-settings");
        window.run_until_parked();
        assert!(shown(window, "tab-picture-0"));

        fs::remove_file(one.join("icon.png")).unwrap();
        click(window, "project-settings");
        click(window, "project-settings");
        window.run_until_parked();
        assert!(!shown(window, "tab-picture-0"));
    }

    #[gpui::test]
    fn a_black_mark_is_shown_only_where_it_is_seen(cx: &mut TestAppContext) {
        let place = Place::new("found-black");
        let (file, one) = (place.file(), place.folder("one"));
        project_file(&one, "logo.png", true);
        let (strip, window) = strip_keeping(cx, &file);
        strip.update(window, |strip, cx| strip.open(vec![one.clone()], cx));
        window.run_until_parked();

        for (scheme, is_seen) in [(ColorScheme::Dark, false), (ColorScheme::Light, true)] {
            window.update(|window, cx| {
                appearance::choose_color_scheme(cx, scheme);
                window.refresh();
            });
            window.run_until_parked();
            assert_eq!(shown(window, "tab-picture-0"), is_seen, "{scheme:?}");
        }
    }

    /// Writes `words` into the field of the name of the project in its settings, in place of what
    /// stands there.
    fn write_name(window: &mut VisualTestContext, words: &str) {
        click(window, "project-name-field");
        window.simulate_keystrokes("ctrl-a");
        window.simulate_input(words);
    }

    #[gpui::test]
    fn the_name_on_the_tab_is_given_in_the_settings_and_the_folder_keeps_its_own(
        cx: &mut TestAppContext,
    ) {
        let place = Place::new("name");
        let (file, one, two) = (place.file(), place.folder("one"), place.folder("two"));
        {
            let (strip, window) = strip_keeping(cx, &file);
            strip.update(window, |strip, cx| {
                strip.open(vec![one.clone(), two.clone()], cx)
            });
        }
        let window = shell_keeping(cx, &file);
        click(window, "tab-one");
        click(window, "project-settings");
        assert!(shown(window, "project-name-field"));
        assert!(!shown(window, "project-name-reset"));

        write_name(window, "Shop backend");
        window.simulate_keystrokes("enter");

        // On the tab and in the head of the panel, and nowhere else: the folder is as it was.
        assert!(shown(window, "tab-Shop backend") && !shown(window, "tab-one"));
        assert!(shown(window, "tab-two"));
        assert!(shown(window, "project-name-reset"));
        assert!(one.is_dir());
        assert_eq!(
            kept_projects::load(&file).titles,
            vec![(one.clone(), "Shop backend".to_owned())]
        );
        assert_eq!(kept_projects::load(&file).open, vec![one.clone(), two]);

        // Taken back, the name of the folder is there and nothing is left.
        click(window, "project-name-reset");
        window.run_until_parked();
        assert!(shown(window, "tab-one") && !shown(window, "tab-Shop backend"));
        assert!(!shown(window, "project-name-reset"));
        assert!(kept_projects::load(&file).titles.is_empty());
    }

    #[gpui::test]
    fn the_name_is_taken_when_the_person_leaves_the_field_and_blank_words_take_it_back(
        cx: &mut TestAppContext,
    ) {
        let place = Place::new("name-leave");
        let (file, one) = (place.file(), place.folder("one"));
        {
            let (strip, window) = strip_keeping(cx, &file);
            strip.update(window, |strip, cx| strip.open(vec![one.clone()], cx));
        }
        let window = shell_keeping(cx, &file);
        // Only an active window tells a field that it was left.
        window.update(|window, _| window.activate_window());
        click(window, "tab-one");
        click(window, "project-settings");

        // Not yet taken while it is being typed.
        write_name(window, "Site");
        assert!(shown(window, "tab-one"));
        // Leaving the field for another part of the page takes it.
        click(window, "project-settings-section");
        assert!(shown(window, "tab-Site"));

        write_name(window, "   ");
        window.simulate_keystrokes("enter");
        assert!(shown(window, "tab-one") && !shown(window, "tab-Site"));
        assert!(kept_projects::load(&file).titles.is_empty());

        // The name of the folder, written out, is no name of its own.
        write_name(window, "one");
        window.simulate_keystrokes("enter");
        assert!(kept_projects::load(&file).titles.is_empty());
    }

    #[gpui::test]
    fn the_field_follows_the_project_that_is_shown(cx: &mut TestAppContext) {
        let place = Place::new("name-follow");
        let (file, one, two) = (place.file(), place.folder("one"), place.folder("two"));
        {
            let (strip, window) = strip_keeping(cx, &file);
            strip.update(window, |strip, cx| {
                strip.open(vec![one.clone(), two.clone()], cx)
            });
        }
        let window = shell_keeping(cx, &file);
        click(window, "tab-one");
        click(window, "project-settings");
        write_name(window, "Alpha");
        window.simulate_keystrokes("enter");

        click(window, "tab-two");
        click(window, "project-settings");
        write_name(window, "Beta");
        window.simulate_keystrokes("enter");

        // Each name went to its own project.
        assert!(shown(window, "tab-Alpha") && shown(window, "tab-Beta"));
        // Back on the first, the field holds its name, so Enter on it changes nothing.
        click(window, "tab-Alpha");
        click(window, "project-name-field");
        window.simulate_keystrokes("enter");
        assert!(shown(window, "tab-Alpha") && shown(window, "tab-Beta"));
        assert_eq!(
            kept_projects::load(&file).titles,
            vec![(one, "Alpha".to_owned()), (two, "Beta".to_owned())]
        );
    }

    #[gpui::test]
    fn a_name_that_is_being_typed_goes_to_its_own_project_when_another_is_shown(
        cx: &mut TestAppContext,
    ) {
        let place = Place::new("name-switch");
        let (file, one, two) = (place.file(), place.folder("one"), place.folder("two"));
        {
            let (strip, window) = strip_keeping(cx, &file);
            strip.update(window, |strip, cx| strip.open(vec![one.clone(), two], cx));
        }
        let window = shell_keeping(cx, &file);
        window.update(|window, _| window.activate_window());
        // The settings of both are open, so the page stays and the project in it changes.
        click(window, "tab-two");
        click(window, "project-settings");
        click(window, "tab-one");
        click(window, "project-settings");
        write_name(window, "Alpha");

        click(window, "tab-two");

        assert!(shown(window, "tab-Alpha") && shown(window, "tab-two"));
        assert_eq!(
            kept_projects::load(&file).titles,
            vec![(one, "Alpha".to_owned())]
        );
    }

    #[gpui::test]
    fn a_name_left_half_written_for_another_window_is_not_taken(cx: &mut TestAppContext) {
        let place = Place::new("name-window");
        let (file, one) = (place.file(), place.folder("one"));
        {
            let (strip, window) = strip_keeping(cx, &file);
            strip.update(window, |strip, cx| strip.open(vec![one], cx));
        }
        let window = shell_keeping(cx, &file);
        window.update(|window, _| window.activate_window());
        click(window, "tab-one");
        click(window, "project-settings");
        write_name(window, "Alp");

        window.deactivate_window();
        window.run_until_parked();
        assert!(shown(window, "tab-one"));
        assert!(kept_projects::load(&file).titles.is_empty());

        // Back in the window the word is there to be finished.
        window.update(|window, _| window.activate_window());
        window.run_until_parked();
        window.simulate_input("ha");
        window.simulate_keystrokes("enter");
        assert!(shown(window, "tab-Alpha"));
    }

    #[gpui::test]
    fn closing_the_page_takes_the_name_that_stands_in_the_field(cx: &mut TestAppContext) {
        let place = Place::new("name-close");
        let (file, one) = (place.file(), place.folder("one"));
        {
            let (strip, window) = strip_keeping(cx, &file);
            strip.update(window, |strip, cx| strip.open(vec![one], cx));
        }
        // The window is not the active one, so the field is not told that it was left.
        let window = shell_keeping(cx, &file);
        click(window, "tab-one");
        click(window, "project-settings");
        write_name(window, "Alpha");

        click(window, "project-settings-back");

        assert!(shown(window, "tab-Alpha"));
    }

    #[gpui::test]
    fn escape_gives_up_what_was_typed_and_then_leaves_the_settings(cx: &mut TestAppContext) {
        let place = Place::new("name-escape");
        let (file, one) = (place.file(), place.folder("one"));
        {
            let (strip, window) = strip_keeping(cx, &file);
            strip.update(window, |strip, cx| strip.open(vec![one], cx));
        }
        let window = shell_keeping(cx, &file);
        window.update(|window, _| window.activate_window());
        click(window, "tab-one");
        click(window, "project-settings");
        write_name(window, "Alpha");

        window.simulate_keystrokes("escape");
        assert!(shown(window, "project-name-field"));
        window.simulate_keystrokes("escape");

        assert!(!shown(window, "project-settings-page"));
        assert!(shown(window, "tab-one"));
        assert!(kept_projects::load(&file).titles.is_empty());
    }

    #[gpui::test]
    fn the_tab_key_comes_to_the_field_after_the_section_and_leaves_it(cx: &mut TestAppContext) {
        let place = Place::new("name-keys");
        let (file, one) = (place.file(), place.folder("one"));
        {
            let (strip, window) = strip_keeping(cx, &file);
            strip.update(window, |strip, cx| strip.open(vec![one], cx));
        }
        let window = shell_keeping(cx, &file);
        window.update(|window, _| window.activate_window());
        click(window, "tab-one");
        click(window, "project-settings");
        click(window, "project-settings-section");

        window.simulate_keystrokes("tab ctrl-a");
        window.simulate_input("Alpha");
        // Leaving takes the name. The button that takes it back came between the field and what the
        // key went on to.
        window.simulate_keystrokes("tab");
        assert!(shown(window, "tab-Alpha"));
        window.simulate_keystrokes("shift-tab");
        press(window, "enter");

        assert!(shown(window, "tab-one") && !shown(window, "tab-Alpha"));
    }

    #[gpui::test]
    fn the_page_of_a_project_stays_in_its_place_and_scrolls_when_it_is_too_tall(
        cx: &mut TestAppContext,
    ) {
        let place = Place::new("page-place");
        let (file, one) = (place.file(), place.folder("one"));
        {
            let (strip, window) = strip_keeping(cx, &file);
            strip.update(window, |strip, cx| {
                strip.open(vec![one.clone()], cx);
                strip.set_title(&one, "A name that is long enough to fill the field", cx);
            });
        }
        let window = shell_keeping(cx, &file);
        click(window, "project-settings");

        // The field has the shade of the controls around it, a step away from the card.
        let control = window.update(|_, cx| theme::palette(cx).control);
        for part in ["project-name-field", "project-name-reset"] {
            assert!(is_filled(window, part, control), "{part}");
        }
        for (width, height) in [(1280.0, 800.0), (900.0, 600.0), (900.0, 320.0)] {
            window.simulate_resize(size(px(width), px(height)));
            window.run_until_parked();
            let page = window.debug_bounds("project-settings-page").unwrap();
            let field = window.debug_bounds("project-name-field").unwrap();
            let reset = window.debug_bounds("project-name-reset").unwrap();
            assert_eq!(page.right(), px(width));
            assert!(field.left() > page.left());
            assert!(
                reset.right() < page.right(),
                "{width}: {reset:?} in {page:?}"
            );
            // The button stands beside the field, or under it where there is no room for both.
            if width == 1280.0 {
                assert!(field.right() < reset.left());
                assert_eq!(field.top(), reset.top());
            } else {
                assert!(field.bottom() < reset.top());
                assert_eq!(field.left(), reset.left());
            }
            assert_eq!(field.size.height, reset.size.height);
        }
        assert!(shown(window, "project-settings-content-bar"));
    }

    #[gpui::test]
    fn the_given_name_is_there_after_a_restart_and_when_the_project_is_opened_again(
        cx: &mut TestAppContext,
    ) {
        let place = Place::new("name-restart");
        let (file, one) = (place.file(), place.folder("one"));
        {
            let (strip, window) = strip_keeping(cx, &file);
            strip.update(window, |strip, cx| strip.open(vec![one.clone()], cx));
            strip.update(window, |strip, cx| {
                strip.set_title(&one, "Alpha", cx);
                strip.change(cx, |workspaces| workspaces.close(0));
            });
        }
        // Closed, the name waits in the file.
        assert_eq!(
            kept_projects::load(&file).titles,
            vec![(one.clone(), "Alpha".to_owned())]
        );
        {
            let (strip, window) = strip_keeping(cx, &file);
            strip.update(window, |strip, cx| strip.open(vec![one.clone()], cx));
            assert_eq!(
                strip.read_with(window, |strip, _| strip.workspaces.name(0)),
                "Alpha"
            );
        }
        let window = shell_keeping(cx, &file);
        assert!(shown(window, "tab-Alpha"));
    }

    #[gpui::test]
    fn the_settings_of_the_home_workspace_offer_no_name(cx: &mut TestAppContext) {
        let place = Place::new("name-home");
        let (file, one) = (place.file(), place.folder("one"));
        {
            let (strip, window) = strip_keeping(cx, &file);
            strip.update(window, |strip, cx| strip.open(vec![one.clone()], cx));
        }
        let window = shell_keeping(cx, &file);

        click(window, "tab-pinned");
        click(window, "project-settings");

        assert!(shown(window, "project-settings-page"));
        assert!(!shown(window, "project-name-field"));
    }

    #[gpui::test]
    fn a_file_that_is_not_a_picture_changes_nothing_and_the_person_is_told(
        cx: &mut TestAppContext,
    ) {
        let place = Place::new("picture-bad");
        let (file, one) = (place.file(), place.folder("one"));
        let text = place.0.join("notes.png");
        fs::write(&text, "this is text, not a picture").unwrap();
        {
            let (strip, window) = strip_keeping(cx, &file);
            strip.update(window, |strip, cx| strip.open(vec![one.clone()], cx));
        }
        let before = fs::read(&file).unwrap();
        let window = shell_keeping(cx, &file);
        click(window, "tab-one");
        click(window, "project-settings");

        choose_in_settings(window, vec![text]);

        assert!(window.has_pending_prompt());
        assert!(!shown(window, "tab-picture-0") && !shown(window, "project-picture-remove"));
        assert!(copies(&file).is_empty());
        assert_eq!(fs::read(&file).unwrap(), before);
        window.simulate_prompt_answer("OK");

        // Leaving the dialog changes nothing and says nothing.
        click(window, "project-picture-choose");
        window.simulate_path_prompt_response(|_| None);
        window.run_until_parked();
        assert!(!window.has_pending_prompt());
        assert!(!shown(window, "tab-picture-0"));
    }

    #[gpui::test]
    fn the_picture_is_there_after_a_restart_and_when_the_project_is_opened_again(
        cx: &mut TestAppContext,
    ) {
        let place = Place::new("picture-restart");
        let (file, one) = (place.file(), place.folder("one"));
        let source = picture_file(&place, "mine.png", 64, 64);
        {
            let (strip, window) = strip_keeping(cx, &file);
            strip.update(window, |strip, cx| strip.open(vec![one.clone()], cx));
            give(&strip, window, &one, source);
            assert!(shown(window, "tab-picture-0"));

            // Closed, the project keeps its picture for the time it is opened again.
            strip.update(window, |strip, cx| {
                strip.change(cx, |workspaces| workspaces.close(0))
            });
            assert!(!shown(window, "tab-picture-0"));
            strip.update(window, |strip, cx| strip.open(vec![one.clone()], cx));
            assert!(shown(window, "tab-picture-0"));
        }

        // The application starts again.
        let (_, window) = cx.add_window_view(|_, cx| TabStrip::new(cx));
        window.run_until_parked();
        assert!(shown(window, "tab-picture-0"));
    }

    #[gpui::test]
    fn the_sign_of_a_running_project_takes_the_place_of_its_picture(cx: &mut TestAppContext) {
        let place = Place::new("picture-sign");
        let (file, one) = (place.file(), place.folder("one"));
        let source = picture_file(&place, "mine.png", 64, 64);
        let (strip, window) = strip_keeping(cx, &file);
        strip.update(window, |strip, cx| strip.open(vec![one.clone()], cx));
        give(&strip, window, &one, source);

        strip.update(window, |strip, cx| {
            strip.run_or_pause(Workspace::Project(0), cx)
        });
        assert!(shown(window, "tab-sign-0") && !shown(window, "tab-picture-0"));

        strip.update(window, |strip, cx| strip.stop(Workspace::Project(0), cx));
        assert!(shown(window, "tab-picture-0") && !shown(window, "tab-sign-0"));
    }

    #[gpui::test]
    fn the_tab_of_a_picture_keeps_its_width_and_its_name_in_place(cx: &mut TestAppContext) {
        let place = Place::new("picture-width");
        let (file, one) = (place.file(), place.folder("one"));
        let source = picture_file(&place, "mine.png", 300, 20);
        let (strip, window) = strip_keeping(cx, &file);
        strip.update(window, |strip, cx| strip.open(vec![one.clone()], cx));
        let (tab, name) = (
            window.debug_bounds("tab-one").unwrap(),
            window.debug_bounds("tab-name-0").unwrap(),
        );

        give(&strip, window, &one, source);

        assert_eq!(window.debug_bounds("tab-one").unwrap(), tab);
        assert_eq!(window.debug_bounds("tab-name-0").unwrap(), name);
        // As large as the symbol of the folder it replaces, whatever its proportions.
        let picture = window.debug_bounds("tab-picture-0").unwrap();
        assert_eq!(picture.size.width, px(theme::SIDE_GLYPH));
        assert_eq!(picture.size.height, px(theme::SIDE_GLYPH));
    }

    #[gpui::test]
    fn the_head_of_the_side_panel_shows_the_picture_of_its_project_only(cx: &mut TestAppContext) {
        let place = Place::new("picture-head");
        let (file, one, two) = (place.file(), place.folder("one"), place.folder("two"));
        let source = picture_file(&place, "mine.png", 90, 30);
        {
            let (strip, window) = strip_keeping(cx, &file);
            strip.update(window, |strip, cx| {
                strip.open(vec![one.clone(), two.clone()], cx)
            });
            give(&strip, window, &one, source);
        }

        // The window of the whole application, started anew from what is kept.
        let window = shell_keeping(cx, &file);
        // The shown project is the second one, which has none.
        assert!(!shown(window, "project-picture"));
        click(window, "tab-one");
        let head = window.debug_bounds("project-picture").unwrap();
        let picture = window.update(|_, cx| sheet::panel(cx).picture);
        assert_eq!(head.size.width, px(picture.width.unwrap()));
        assert_eq!(head.size.height, px(picture.height.unwrap()));
        click(window, "tab-two");
        assert!(!shown(window, "project-picture"));
        click(window, "tab-pinned");
        assert!(!shown(window, "project-picture"));
    }
}
