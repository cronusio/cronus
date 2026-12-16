//! The main window: how it opens and what fills it.

use std::sync::Arc;

use gpui::{
    App, AppContext as _, Context, Entity, FocusHandle, InteractiveElement as _, IntoElement,
    KeyDownEvent, ParentElement as _, Render, SharedString, Styled as _, Task, TitlebarOptions,
    Window, WindowBounds, WindowHandle, WindowOptions, div, px, size,
};

use crate::actions::{CloseSettings, OpenSettings, Quit};
use crate::main_menu::MainMenu;
use crate::settings;
use crate::settings_page::SettingsPage;
use crate::status_bar::StatusBar;
use crate::theme;
use crate::title_strip::TitleStrip;
use crate::updates;
use crate::version_panel::VersionPanel;

/// Title of the main window.
pub(crate) const WINDOW_TITLE: &str = "Cronus";

/// Width and height the window opens with, where the display has the room.
const OPENING_SIZE: (f32, f32) = (1280.0, 800.0);
/// Width and height the window cannot be made smaller than.
const SMALLEST_SIZE: (f32, f32) = (640.0, 400.0);

/// What the main window shows: the title strip, the content area and the status bar.
pub(crate) struct Shell {
    version: SharedString,
    version_panel: Entity<VersionPanel>,
    focus: FocusHandle,
    menu: Entity<MainMenu>,
    /// The page open in the content area; without one the area is empty.
    settings: Option<Entity<SettingsPage>>,
}

impl Shell {
    pub(crate) fn new(version: &str, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);

        let version = SharedString::from(version.to_owned());

        Self {
            version_panel: cx.new(|cx| VersionPanel::new(version.clone(), cx)),
            version,
            focus,
            menu: cx.new(MainMenu::new),
            settings: None,
        }
    }

    fn open_settings(&mut self, _: &OpenSettings, window: &mut Window, cx: &mut Context<Self>) {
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

    /// Keys that no control took: Tab moves the focus, Escape leaves the open page.
    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "tab" if event.keystroke.modifiers.shift => window.focus_prev(cx),
            "tab" => window.focus_next(cx),
            "escape" => self.leave_settings(window, cx),
            _ => {}
        }
    }
}

impl Render for Shell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::open_settings))
            .on_action(cx.listener(Self::close_settings))
            .on_action(cx.listener(|_, _: &Quit, _, cx| cx.quit()))
            .on_key_down(cx.listener(Self::key_down))
            .flex()
            .flex_col()
            .size_full()
            // One colour from the top edge to the bottom: the three areas draw none of their own.
            .bg(theme::palette().ground)
            .child(TitleStrip::new(self.menu.clone()))
            .child(
                div()
                    .debug_selector(|| "content".into())
                    .flex_1()
                    .min_h_0()
                    .children(self.settings.clone()),
            )
            .child(StatusBar::new(
                self.version.clone(),
                self.version_panel.clone(),
            ))
    }
}

/// How the main window opens: without the system's title bar, in the middle of the display.
pub(crate) fn window_options(cx: &App) -> WindowOptions {
    let (width, height) = OPENING_SIZE;
    let (min_width, min_height) = SMALLEST_SIZE;
    WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some(WINDOW_TITLE.into()),
            // Removes the system's title bar; the edges and resizing stay.
            appears_transparent: true,
            ..Default::default()
        }),
        window_bounds: Some(WindowBounds::centered(
            None,
            size(px(width), px(height)),
            cx,
        )),
        window_min_size: Some(size(px(min_width), px(min_height))),
        ..Default::default()
    }
}

/// Opens the main window and brings the application to the front.
pub(crate) fn open_main_window(cx: &mut App) -> Task<gpui::Result<WindowHandle<Shell>>> {
    settings::start(cx, settings::default_path());
    updates::start(cx, Arc::new(updates::GitHub));
    let opening = cx.open_window(window_options(cx), |window, cx| {
        cx.new(|cx| Shell::new(env!("CARGO_PKG_VERSION"), window, cx))
    });
    cx.spawn(async move |cx| {
        let window = opening.await?;
        cx.update(|cx| cx.activate(true));
        Ok(window)
    })
}

#[cfg(test)]
mod tests {
    use gpui::{Bounds, TestAppContext, point, px, size};

    use super::{Shell, WINDOW_TITLE, window_options};

    #[gpui::test]
    fn the_content_lies_between_the_two_strips_at_every_size(cx: &mut TestAppContext) {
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
    fn a_text_too_long_for_the_window_stays_inside_the_bar(cx: &mut TestAppContext) {
        let (_, window) = cx.add_window_view(|window, cx| Shell::new(&"9".repeat(200), window, cx));
        window.simulate_resize(size(px(640.0), px(400.0)));

        let bar = window.debug_bounds("status-bar").unwrap();
        let text = window.debug_bounds("status-text").unwrap();

        assert_eq!(bar.size, size(px(640.0), px(26.0)));
        assert!(text.left() >= bar.left() + px(12.0));
        assert!(text.right() <= bar.right() - px(12.0));
        assert!(text.top() >= bar.top() && text.bottom() <= bar.bottom());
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
}
