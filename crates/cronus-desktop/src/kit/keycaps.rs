//! The keys of a command drawn as keys: one outlined cap for each, small and dim, which a control
//! can keep out of sight until the pointer comes to it.

use gpui::{
    Action, App, Div, InteractiveElement as _, IntoElement, Keystroke, ParentElement as _,
    RenderOnce, SharedString, Styled as _, Window, div, px, transparent_black,
};
use gpui_kit::component::kbd::Kbd;

use crate::part::Part as _;
use crate::theme;

/// The keys that run `action`, a cap to each of them, as they are bound in the window.
#[derive(IntoElement)]
pub(crate) struct Keycaps {
    keys: Vec<SharedString>,
    /// The group whose pointer shows the caps; they are shown at once without one.
    over: Option<SharedString>,
}

impl Keycaps {
    /// The caps of the first keys bound to `action`; none when no keys are.
    pub(crate) fn of(action: &dyn Action, window: &Window) -> Option<Self> {
        let binding = window.highest_precedence_binding_for_action(action)?;
        let stroke = binding.keystrokes().first()?;
        let written = Kbd::format(&Keystroke {
            modifiers: *stroke.modifiers(),
            key: stroke.key().into(),
            key_char: None,
        });
        Some(Self {
            keys: caps(&written).into_iter().map(SharedString::from).collect(),
            over: None,
        })
    }

    /// Keeps the caps out of sight until the pointer is over the group `name`. The caps hold their
    /// place meanwhile, so that the others do not move when they appear.
    pub(crate) fn when_over(mut self, name: impl Into<SharedString>) -> Self {
        self.over = Some(name.into());
        self
    }
}

/// Splits keys as the library writes them, such as `Ctrl+Shift+F`, into what stands on each cap.
/// A key that is a plus sign ends the text, as in `Ctrl++`.
fn caps(written: &str) -> Vec<&str> {
    match written.strip_suffix('+') {
        Some("") => vec!["+"],
        Some(rest) => {
            let mut caps: Vec<&str> = rest.trim_end_matches('+').split('+').collect();
            caps.push("+");
            caps
        }
        None => written.split('+').collect(),
    }
}

impl RenderOnce for Keycaps {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let size = px(theme::text_keycap(cx));
        let row: Div = div()
            .part(|| "keycaps".into())
            .flex()
            .flex_none()
            .items_center()
            .gap(px(theme::KEYCAP_GAP))
            // A cap has no fill: what is behind it shows through, and it steps back to no shade.
            .children(self.keys.into_iter().map(|key| {
                Kbd::label(key)
                    .outline()
                    .bg(transparent_black())
                    .text_size(size)
            }));
        match self.over {
            Some(name) => row
                .invisible()
                .group_hover(name, |style| style.visible())
                .into_any_element(),
            None => row.into_any_element(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::caps;

    #[test]
    fn every_key_stands_on_a_cap_of_its_own() {
        assert_eq!(caps("Ctrl+F"), ["Ctrl", "F"]);
        assert_eq!(caps("Ctrl+Shift+P"), ["Ctrl", "Shift", "P"]);
        assert_eq!(caps("F11"), ["F11"]);
        assert_eq!(caps("Q"), ["Q"]);
    }

    #[test]
    fn a_plus_sign_is_a_key_when_it_ends_the_text() {
        assert_eq!(caps("Ctrl++"), ["Ctrl", "+"]);
        assert_eq!(caps("+"), ["+"]);
    }
}
