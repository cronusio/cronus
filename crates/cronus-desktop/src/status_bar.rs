//! The status bar along the bottom edge of the main window.

use gpui::{
    App, Entity, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

use crate::part::Part as _;
use crate::sheet::{self, StyledBy as _};
use crate::theme;
use crate::version_panel::VersionPanel;

/// The status bar with one item at its right end: the version.
#[derive(IntoElement)]
pub(crate) struct StatusBar {
    version: SharedString,
    panel: Entity<VersionPanel>,
}

impl StatusBar {
    pub(crate) fn new(version: SharedString, panel: Entity<VersionPanel>) -> Self {
        Self { version, panel }
    }
}

impl RenderOnce for StatusBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .id("status-bar")
            .part(|| "status-bar".into())
            // Assistive technology announces the bar by the text it shows.
            .role(Role::Status)
            .aria_label(self.version)
            .flex()
            .flex_none()
            .justify_end()
            .w_full()
            .h(px(theme::status_bar_height(cx)))
            .styled_by(&sheet::status_bar(cx).bar)
            // The item reaches the edges of the window and pads its own text.
            .text_size(px(theme::text_status(cx)))
            .text_color(theme::palette(cx).text_secondary)
            .child(self.panel)
    }
}
