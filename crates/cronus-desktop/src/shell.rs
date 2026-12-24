//! The main window: how it opens and what fills it.

use std::path::PathBuf;
use std::sync::Arc;

use cronus_core::places::{self, Places};
use cronus_delivery::installation::Installation;
use gpui::{
    App, AppContext as _, Context, DismissEvent, Entity, FocusHandle, InteractiveElement as _,
    IntoElement, KeyDownEvent, MouseButton, NavigationDirection, ParentElement as _, Render,
    SharedString, Styled as _, Subscription, Task, TitlebarOptions, Window, WindowBounds,
    WindowHandle, WindowOptions, div, px, size,
};
use semver::Version;

use crate::appearance;
use crate::ask_folder::ask;
use crate::commands::{self, Run, WORKSPACE_BACK, WORKSPACE_FORWARD};
#[cfg(feature = "devtools")]
use crate::comments::Comments;
use crate::fonts;
use crate::interface::{self, TabsPlace};
use crate::kit;
use crate::language::Text;
use crate::main_menu::MainMenu;
use crate::palette::{CommandPalette, Scope};
use crate::part::Part as _;
use crate::project_dialog::{Answer, ProjectDialog};
use crate::project_settings_index::GoToProjectSection;
use crate::projects_folder;
use crate::settings;
use crate::settings_index::{GoTo, Target};
use crate::settings_page::{CloseSettings, SettingsPage};
use crate::shortcuts;
use crate::status_bar::StatusBar;
use crate::tab_strip::{self, TabStrip};
use crate::theme;
use crate::title_strip::{Step, TitleStrip};
use crate::updates;
use crate::version_panel::{GoBack, VersionPanel};
use crate::window_place;
use crate::workspace_view::WorkspaceView;
use crate::workspaces::Way;

/// The version of the running program, from the one place where it is declared.
const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Title of the main window.
pub(crate) const WINDOW_TITLE: &str = "Cronus";

/// Width and height the window opens with, where the display has the room.
const OPENING_SIZE: (f32, f32) = (1280.0, 800.0);
/// Width and height the window cannot be made smaller than.
pub(crate) const SMALLEST_SIZE: (f32, f32) = (640.0, 400.0);

/// What the main window shows: the title strip, the content area, which holds the tabs of the
/// workspaces or the settings, and the status bar.
pub(crate) struct Shell {
    version: SharedString,
    version_panel: Entity<VersionPanel>,
    focus: FocusHandle,
    /// The focus of the gear of the title strip.
    settings_button: FocusHandle,
    /// The focus of the buttons back and forward.
    steps: [FocusHandle; 2],
    menu: Entity<MainMenu>,
    tabs: Entity<TabStrip>,
    workspace: Entity<WorkspaceView>,
    /// The settings while they are open; without them the main view shows.
    settings: Option<Entity<SettingsPage>>,
    /// The command palette while it is open.
    palette: Option<(Entity<CommandPalette>, Subscription)>,
    /// The dialog that creates a project while it is open.
    dialog: Option<(Entity<ProjectDialog>, Subscription)>,
    #[cfg(feature = "devtools")]
    comments: Entity<Comments>,
}

impl Shell {
    pub(crate) fn new(version: &str, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);

        appearance::follow_system(cx, window.appearance());
        window
            .observe_window_appearance(|window, cx| {
                appearance::follow_system(cx, window.appearance());
            })
            .detach();

        let version = SharedString::from(version.to_owned());
        let tabs = cx.new(TabStrip::new);

        Self {
            version_panel: cx.new(|cx| VersionPanel::new(version.clone(), window, cx)),
            version,
            focus,
            settings_button: cx.focus_handle().tab_index(0).tab_stop(true),
            steps: [cx.focus_handle(), cx.focus_handle()],
            menu: cx.new(MainMenu::new),
            workspace: cx.new(|cx| WorkspaceView::new(tabs.clone(), window, cx)),
            tabs,
            settings: None,
            palette: None,
            dialog: None,
            #[cfg(feature = "devtools")]
            comments: {
                let comments = cx.new(Comments::new);
                cx.observe(&comments, |_, _, cx| cx.notify()).detach();
                comments
            },
        }
    }

    /// What the shown workspace is doing.
    #[cfg(test)]
    pub(crate) fn run_state(&self, cx: &App) -> crate::workspaces::RunState {
        let workspaces = self.tabs.read(cx).workspaces();
        workspaces.run_state(workspaces.shown())
    }

    /// Opens the palette of the commands.
    pub(crate) fn open_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.show_palette(Scope::Commands, window, cx);
    }

    /// Opens the settings, if they are not open, and the palette that finds in them.
    pub(crate) fn search_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_settings(window, cx);
        self.show_palette(Scope::Settings, window, cx);
    }

    /// Opens the search of the shown project, over the main view; the settings are left for it.
    pub(crate) fn search_project(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.leave_settings(window, cx);
        self.show_palette(Scope::Project, window, cx);
    }

    /// Opens the settings of the shown project, if they are not open, and the palette that finds in
    /// them. The settings of the application are left for it.
    pub(crate) fn search_project_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.leave_settings(window, cx);
        self.tabs.update(cx, |tabs, cx| {
            let shown = tabs.workspaces().shown();
            tabs.set_settings_open(shown, true, cx);
        });
        self.show_palette(Scope::ProjectSettings, window, cx);
    }

    /// Opens the palette with the values of a command, one of which it is told.
    pub(crate) fn choose_value(
        &mut self,
        command: SharedString,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.show_palette(Scope::Values(command), window, cx);
    }

    /// Opens the palette over whatever the window shows, in place of an open menu, list or panel.
    fn show_palette(&mut self, scope: Scope, window: &mut Window, cx: &mut Context<Self>) {
        self.close_lists(window, cx);
        let palette = cx.new(|cx| CommandPalette::open(scope, window, cx));
        let dismissed = cx.subscribe_in(
            &palette,
            window,
            |shell, _, _: &DismissEvent, window, cx| {
                shell.close_palette(window, cx);
            },
        );
        self.palette = Some((palette, dismissed));
        cx.notify();
    }

    /// Closes an open menu, list or panel before something is laid over the window.
    fn close_lists(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Each gives the focus back to what opened it, and what is laid over remembers that.
        self.menu.update(cx, |menu, cx| menu.close(window, cx));
        self.version_panel
            .update(cx, |panel, cx| panel.close(window, cx));
        if self.tabs.update(cx, |tabs, cx| tabs.close_menu(cx)) {
            // What had the focus goes with the menu.
            window.focus(&self.focus, cx);
        }
        if let Some(page) = &self.settings {
            page.update(cx, |page, cx| page.close_list(window, cx));
        }
    }

    /// Closes the palette and gives the focus back. Says what it looked in, when it was open.
    pub(crate) fn close_palette(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Scope> {
        let (palette, _) = self.palette.take()?;
        let before = palette.read(cx).before().unwrap_or(&self.focus).clone();
        window.focus(&before, cx);
        cx.notify();
        Some(palette.read(cx).scope().clone())
    }

    /// Goes to what the search of the settings found: the page of it, and the card.
    fn go_to(&mut self, asked: &GoTo, window: &mut Window, cx: &mut Context<Self>) {
        self.close_palette(window, cx);
        let Some(target) = Target::find(&asked.name) else {
            tracing::warn!(name = %asked.name, "there is no such place in the settings");
            return;
        };
        self.open_settings(window, cx);
        if let Some(page) = &self.settings {
            page.update(cx, |page, cx| page.go_to(target, cx));
        }
    }

    /// Goes to what the search of the settings of a project found. The page has one section, so it
    /// is enough that the settings are open.
    fn go_to_project_section(
        &mut self,
        _: &GoToProjectSection,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_palette(window, cx);
        self.tabs.update(cx, |tabs, cx| {
            let shown = tabs.workspaces().shown();
            tabs.set_settings_open(shown, true, cx);
        });
    }

    /// Asks for the folders of projects and opens a tab for each.
    pub(crate) fn add_project(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // The keys reach here with the menu still open.
        self.menu.update(cx, |menu, cx| menu.dismiss(cx));
        let start = projects_folder::start(cx);
        let asked = ask(Text::OpenProjectPrompt, start, true, window, cx);
        cx.spawn_in(window, async move |shell, cx| {
            let folders = asked.await;
            if folders.is_empty() {
                // The person left the dialog, or it went with the window.
                return;
            }
            let opened = shell.update_in(cx, |shell, window, cx| {
                shell.open_projects(folders, window, cx);
            });
            if let Err(error) = opened {
                tracing::warn!(%error, "the window closed before its project opened");
            }
        })
        .detach();
    }

    /// Opens a tab for each folder and shows the last one.
    fn open_projects(
        &mut self,
        folders: Vec<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The tabs are in the main view.
        self.leave_settings(window, cx);
        self.tabs.update(cx, |tabs, cx| tabs.open(folders, cx));
    }

    /// Opens the dialog that creates a project; one that is open stays as it is.
    pub(crate) fn create_project(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog.is_some() {
            return;
        }
        self.close_lists(window, cx);
        let dialog = cx.new(|cx| ProjectDialog::open(window, cx));
        let answered = cx.subscribe_in(&dialog, window, |shell, _, answer, window, cx| {
            shell.close_dialog(window, cx);
            if let Answer::Created(folder) = answer {
                shell.open_projects(vec![folder.clone()], window, cx);
            }
        });
        self.dialog = Some((dialog, answered));
        cx.notify();
    }

    /// Closes the dialog, if there is one, and gives the focus back.
    pub(crate) fn close_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((dialog, _)) = self.dialog.take() {
            let before = dialog.read(cx).before().unwrap_or(&self.focus).clone();
            window.focus(&before, cx);
            cx.notify();
        }
    }

    /// Begins to comment on the parts of the window, or ends it.
    #[cfg(feature = "devtools")]
    pub(crate) fn comment(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.comments
            .update(cx, |comments, cx| comments.toggle(window, cx));
    }

    /// Looks for a newer release and shows the answer in the panel over the status bar.
    pub(crate) fn check_for_updates(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // The keys and the menu of the foot reach here with a menu still open.
        self.close_lists(window, cx);
        self.version_panel
            .update(cx, |panel, cx| panel.open_and_look(window, cx));
    }

    /// Brings the version from before back, which the panel over the status bar tells of.
    fn go_back_a_version(&mut self, _: &GoBack, window: &mut Window, cx: &mut Context<Self>) {
        self.close_lists(window, cx);
        self.version_panel
            .update(cx, |panel, cx| panel.open_and_go_back(window, cx));
    }

    pub(crate) fn open_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // The keys reach here with the menu still open.
        self.menu.update(cx, |menu, cx| menu.dismiss(cx));
        if self.settings.is_none() {
            let page = cx.new(SettingsPage::new);
            window.focus(&page.read(cx).focus.clone(), cx);
            self.settings = Some(page);
            cx.notify();
        }
    }

    fn close_settings(&mut self, _: &CloseSettings, window: &mut Window, cx: &mut Context<Self>) {
        self.leave_settings(window, cx);
    }

    fn leave_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.settings.take().is_some() {
            window.focus(&self.focus, cx);
            cx.notify();
        }
    }

    /// Whether there is anywhere to go that way. The settings of the application lie over the tabs,
    /// so the way back from them is to the shown one, and there is none forward.
    fn can_go(&self, way: Way, cx: &App) -> bool {
        match way {
            _ if self.settings.is_none() => self.tabs.read(cx).workspaces().can_go(way),
            Way::Back => true,
            Way::Forward => false,
        }
    }

    pub(crate) fn go_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.go(Way::Back, window, cx);
    }

    pub(crate) fn go_forward(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.go(Way::Forward, window, cx);
    }

    fn go(&mut self, way: Way, window: &mut Window, cx: &mut Context<Self>) {
        // The keys reach here with a menu still open.
        self.menu.update(cx, |menu, cx| menu.dismiss(cx));
        if self.tabs.update(cx, |tabs, cx| tabs.close_menu(cx)) {
            window.focus(&self.focus, cx);
        }
        if !self.can_go(way, cx) {
            return;
        }
        if self.settings.is_some() {
            self.leave_settings(window, cx);
        } else {
            self.tabs.update(cx, |tabs, cx| tabs.go(way, cx));
        }
    }

    /// Closes the settings of the shown workspace, which lie in its place for content.
    fn leave_project_settings(&mut self, cx: &mut Context<Self>) {
        self.tabs.update(cx, |tabs, cx| {
            let shown = tabs.workspaces().shown();
            if tabs.workspaces().settings_open(shown) {
                tabs.set_settings_open(shown, false, cx);
            }
        });
    }

    /// Keys that no control took: Tab moves the focus, Escape leaves the open page.
    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "tab" if event.keystroke.modifiers.shift => window.focus_prev(cx),
            "tab" => window.focus_next(cx),
            "escape" if self.settings.is_some() => self.leave_settings(window, cx),
            "escape" => self.leave_project_settings(cx),
            _ => {}
        }
    }
}

impl Render for Shell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut window = div()
            .track_focus(&self.focus)
            .on_action(cx.listener(commands::run))
            .on_action(cx.listener(Self::go_to))
            .on_action(cx.listener(Self::go_to_project_section))
            .on_action(cx.listener(Self::close_settings))
            .on_action(cx.listener(Self::go_back_a_version))
            .on_key_down(cx.listener(Self::key_down))
            // The buttons at the side of a mouse, as in a browser.
            .on_mouse_down(
                MouseButton::Navigate(NavigationDirection::Back),
                |_, window, cx| {
                    window.dispatch_action(Box::new(Run::new(WORKSPACE_BACK.name)), cx);
                },
            )
            .on_mouse_down(
                MouseButton::Navigate(NavigationDirection::Forward),
                |_, window, cx| {
                    window.dispatch_action(Box::new(Run::new(WORKSPACE_FORWARD.name)), cx);
                },
            )
            .flex()
            .flex_col()
            .size_full()
            // One colour from the top edge to the bottom.
            .bg(theme::palette(cx).ground);
        window = window.font_family(interface::text_font(cx));

        // The strips stand around whatever the content area holds. Whatever is laid over the window
        // belongs in here, so that the strips stay in sight.
        let mut content = div()
            .part(|| "content".into())
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0();
        // A view that takes the content area over the main view is set off from both strips; the
        // main view only from the status bar, whatever stands above it: the second level or the
        // tabs of the projects.
        if let Some(page) = self.settings.clone() {
            content = content
                .child(separator("line-top", cx))
                .child(div().flex_1().min_h_0().child(page))
                .child(separator("line-bottom", cx));
        } else {
            content = content
                .child(main_view(
                    self.tabs.clone(),
                    self.workspace.clone(),
                    interface::tabs_place(cx),
                ))
                .child(separator("line-bottom", cx));
        }
        if let Some((palette, _)) = &self.palette {
            content = content.child(palette.clone());
        }
        if let Some((dialog, _)) = &self.dialog {
            content = content.child(dialog.clone());
        }
        // The tools of a development build stand before the gear.
        #[cfg(not(feature = "devtools"))]
        let tools = Vec::new();
        #[cfg(feature = "devtools")]
        let tools = vec![self.comments.read(cx).button(cx)];
        // Before all others, so that it hears of a press before they do.
        #[cfg(feature = "devtools")]
        let window = window.children(Comments::listener(&self.comments, cx));
        let window = window
            .child(TitleStrip::new(
                self.menu.clone(),
                [Way::Back, Way::Forward]
                    .into_iter()
                    .zip(&self.steps)
                    .map(|(way, focus)| Step {
                        way,
                        focus: focus.clone(),
                        leads: self.can_go(way, cx),
                    })
                    .collect(),
                tools,
                self.settings_button.clone(),
                self.settings.is_some(),
            ))
            .child(content)
            .child(StatusBar::new(
                self.version.clone(),
                self.version_panel.clone(),
            ));
        #[cfg(feature = "devtools")]
        let window = window.child(self.comments.clone());
        window
    }
}

/// The tabs of the projects at their side of the content area, and the shown workspace in the rest
/// of it.
fn main_view(
    tabs: Entity<TabStrip>,
    workspace: Entity<WorkspaceView>,
    place: TabsPlace,
) -> impl IntoElement {
    let workspace = div().flex_1().min_w_0().min_h_0().child(workspace);
    let view = div().flex().flex_1().min_h_0();
    match place {
        TabsPlace::Top => view.flex_col().child(tabs).child(workspace),
        TabsPlace::Bottom => view.flex_col().child(workspace).child(tabs),
        TabsPlace::Left => view.child(tabs).child(workspace),
        TabsPlace::Right => view.child(workspace).child(tabs),
    }
}

/// A line across the window. Tests find it by `name`.
fn separator(name: &'static str, cx: &App) -> impl IntoElement + use<> {
    div()
        .part(move || name.into())
        .flex_none()
        .h(px(theme::LINE_THICKNESS))
        .bg(theme::palette(cx).line)
}

/// How the main window opens: without the system's title bar, as it was left the last time, or in
/// the middle of the main display.
pub(crate) fn window_options(cx: &App) -> WindowOptions {
    let (width, height) = OPENING_SIZE;
    let (min_width, min_height) = SMALLEST_SIZE;
    let (display_id, window_bounds) = window_place::kept(cx).unwrap_or_else(|| {
        let opening = size(px(width), px(height));
        (None, WindowBounds::centered(None, opening, cx))
    });
    WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some(WINDOW_TITLE.into()),
            // Removes the system's title bar; the edges and resizing stay.
            appears_transparent: true,
            ..Default::default()
        }),
        window_bounds: Some(window_bounds),
        display_id,
        window_min_size: Some(size(px(min_width), px(min_height))),
        ..Default::default()
    }
}

/// Opens the main window and brings the application to the front.
pub(crate) fn open_main_window(cx: &mut App) -> Task<gpui::Result<WindowHandle<Shell>>> {
    kit::init(cx);
    // After the library, which brings an inspector of its own.
    #[cfg(feature = "devtools")]
    {
        crate::devtools::init(cx);
        let project = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        crate::sheet::follow(cx, project.join("src").join("style.ron"));
    }
    // Before the interface file, which may name a font.
    fonts::load(cx);
    commands::start(cx);
    shortcuts::bind(cx);
    // Before anything that is kept is read.
    let places = places::ready();
    let place = |file: fn(&Places) -> PathBuf| places.as_ref().map(file);
    let installation = Installation::running();
    updates::permit(cx, installation, place(Places::updates));
    settings::start(cx, place(Places::settings));
    tab_strip::keep_projects_in(cx, place(Places::projects));
    interface::start(cx, place(Places::interface));
    match Version::parse(VERSION) {
        Ok(running) => {
            let product = updates::Product::new(running, installation, places.as_ref());
            updates::learn(cx, installation.origin, product.settle());
            updates::start(cx, Arc::new(product));
        }
        Err(error) => tracing::error!(%error, "the running version is not understood"),
    }
    #[cfg(feature = "devtools")]
    crate::comments::start(cx, place(Places::comments).map(cronus_comments::Queue::at));
    window_place::start(cx, place(Places::window));
    let opening = cx.open_window(window_options(cx), |window, cx| {
        window_place::watch(window, cx);
        cx.new(|cx| Shell::new(VERSION, window, cx))
    });
    cx.spawn(async move |cx| {
        let window = opening.await?;
        cx.update(|cx| cx.activate(true));
        Ok(window)
    })
}

#[cfg(test)]
mod tests {
    use gpui::{Bounds, TestAppContext, WindowBounds, point, px, size};

    use super::{Shell, WINDOW_TITLE, window_options};
    use crate::commands::{self, Run, SETTINGS_OPEN};
    use crate::shortcuts;

    #[gpui::test]
    fn the_content_lies_between_the_two_strips_at_every_size(cx: &mut TestAppContext) {
        cx.update(crate::kit::init);
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));

        for (width, height) in [(640.0, 400.0), (1280.0, 800.0)] {
            window.simulate_resize(size(px(width), px(height)));

            assert_eq!(
                window.debug_bounds("status-bar"),
                Some(Bounds::new(
                    point(px(0.0), px(height - 26.0)),
                    size(px(width), px(26.0))
                ))
            );
            assert_eq!(
                window.debug_bounds("content"),
                Some(Bounds::new(
                    point(px(0.0), px(32.0)),
                    size(px(width), px(height - 32.0 - 26.0))
                ))
            );
        }
    }

    #[gpui::test]
    fn the_keys_open_the_settings_and_fill_the_screen(cx: &mut TestAppContext) {
        cx.update(|cx| {
            crate::kit::init(cx);
            commands::start(cx);
            shortcuts::bind(cx);
        });
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));

        window.simulate_keystrokes("f11");
        window.update(|window, _| assert!(window.is_fullscreen()));
        window.simulate_keystrokes("f11");
        window.update(|window, _| assert!(!window.is_fullscreen()));

        window.simulate_keystrokes("ctrl-,");
        assert!(window.debug_bounds("settings-page").is_some());
        window.simulate_keystrokes("escape");

        // With the menu open the keys still reach the settings, and the menu goes.
        let menu = window.debug_bounds("menu-button").unwrap();
        window.simulate_click(menu.center(), gpui::Modifiers::default());
        window.dispatch_action(Run::new(SETTINGS_OPEN.name));
        assert!(window.debug_bounds("menu-panel").is_none());
        assert!(window.debug_bounds("settings-page").is_some());
    }

    #[gpui::test]
    fn lines_set_the_status_bar_off_and_the_title_strip_only_from_a_view_over_the_main_one(
        cx: &mut TestAppContext,
    ) {
        cx.update(|cx| {
            crate::kit::init(cx);
            commands::start(cx);
            shortcuts::bind(cx);
        });
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));
        let lines = |window: &mut gpui::VisualTestContext| {
            ["line-top", "line-bottom"].map(|line| window.debug_bounds(line).is_some())
        };
        assert_eq!(lines(window), [false, true]);

        window.dispatch_action(Run::new(SETTINGS_OPEN.name));
        assert_eq!(lines(window), [true, true]);

        window.simulate_keystrokes("escape");
        assert_eq!(lines(window), [false, true]);
    }

    #[gpui::test]
    fn the_line_above_the_status_bar_lies_on_it_at_every_place_of_the_tabs(
        cx: &mut TestAppContext,
    ) {
        cx.update(|cx| {
            crate::kit::init(cx);
            commands::start(cx);
            shortcuts::bind(cx);
        });
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));
        for place in crate::interface::TabsPlace::ALL {
            window.update(|_, cx| crate::interface::place_tabs(cx, place));
            let line = window.debug_bounds("line-bottom").unwrap();
            let bar = window.debug_bounds("status-bar").unwrap();
            assert_eq!(line.bottom(), bar.top(), "{place:?}");
            assert_eq!(line.size.width, bar.size.width, "{place:?}");
            // Nothing of the main view stands between the line and the bar, or below the line.
            let tabs = window.debug_bounds("tab-pinned").unwrap();
            let workspace = window.debug_bounds("workspace").unwrap();
            assert!(tabs.bottom() <= line.top() && workspace.bottom() <= line.top());
        }
    }

    #[gpui::test]
    fn a_text_too_long_for_the_window_stays_inside_the_bar(cx: &mut TestAppContext) {
        cx.update(crate::kit::init);
        let (_, window) = cx.add_window_view(|window, cx| Shell::new(&"9".repeat(200), window, cx));
        window.simulate_resize(size(px(640.0), px(400.0)));

        let bar = window.debug_bounds("status-bar").unwrap();
        let text = window.debug_bounds("status-text").unwrap();

        assert_eq!(bar.size, size(px(640.0), px(26.0)));
        assert!(text.left() >= bar.left() + px(9.0));
        assert!(text.right() <= bar.right() - px(9.0));
        assert!(text.top() >= bar.top() && text.bottom() <= bar.bottom());
        // The item, and so its shade under the pointer, fills the bar to both edges.
        let item = window.debug_bounds("version-item").unwrap();
        assert_eq!((item.left(), item.right()), (bar.left(), bar.right()));
    }

    #[gpui::test]
    fn the_version_item_reaches_the_edge_of_the_window(cx: &mut TestAppContext) {
        cx.update(crate::kit::init);
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));
        window.simulate_resize(size(px(640.0), px(400.0)));

        let bar = window.debug_bounds("status-bar").unwrap();
        let item = window.debug_bounds("version-item").unwrap();
        let text = window.debug_bounds("status-text").unwrap();

        assert_eq!((item.right(), item.top()), (bar.right(), bar.top()));
        assert_eq!(item.bottom(), bar.bottom());
        // As far from the sides as the capitals are from the top and bottom of the bar, unless the
        // style table says otherwise.
        let sides = window.update(|_, cx| crate::sheet::status_bar(cx).version.padding);
        assert_eq!(text.right(), item.right() - px(sides.right.unwrap_or(9.0)));
        assert_eq!(text.left(), item.left() + px(sides.left.unwrap_or(9.0)));
    }

    #[gpui::test]
    fn the_window_opens_titled_without_the_system_title_bar(cx: &mut TestAppContext) {
        let options = cx.update(|cx| window_options(cx));

        let titlebar = options.titlebar.unwrap();
        assert!(titlebar.appears_transparent);
        assert_eq!(titlebar.title.as_deref(), Some(WINDOW_TITLE));
        assert_eq!(WINDOW_TITLE, "Cronus");
        assert_eq!(
            options.window_bounds.map(|bounds| bounds.get_bounds().size),
            Some(size(px(1280.0), px(800.0)))
        );
        assert_eq!(options.window_min_size, Some(size(px(640.0), px(400.0))));
    }

    #[gpui::test]
    fn the_window_opens_where_it_was_left(cx: &mut TestAppContext) {
        let file = std::env::temp_dir().join(format!("cronus-shell-{}.json", std::process::id()));
        let (display, name) = cx.update(|cx| {
            let display = &cx.displays()[0];
            (display.id(), display.uuid().unwrap())
        });
        let text = format!(
            r#"{{"x": 10, "y": 20, "width": 900, "height": 700, "maximized": true, "display": "{name}"}}"#
        );
        std::fs::write(&file, text).unwrap();

        let options = cx.update(|cx| {
            crate::window_place::start(cx, Some(file.clone()));
            window_options(cx)
        });
        std::fs::remove_file(&file).unwrap();

        let left = Bounds::new(point(px(10.0), px(20.0)), size(px(900.0), px(700.0)));
        assert_eq!(options.window_bounds, Some(WindowBounds::Maximized(left)));
        assert_eq!(options.display_id, Some(display));
        assert_eq!(options.window_min_size, Some(size(px(640.0), px(400.0))));
    }
}
