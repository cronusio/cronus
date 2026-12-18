//! The picture of a project: the first letters of its name in a colour that goes with them. It is
//! the avatar of the library, which also takes a picture from a file.

use gpui::{App, Div, IntoElement, ParentElement as _, Styled as _, div, px};
use gpui_kit::component::Sizable as _;
use gpui_kit::component::avatar::Avatar;

use crate::icons::icon;
use crate::theme;

/// The picture of the project `name`, `size` wide and high.
pub(crate) fn project_picture(name: &str, size: f32, cx: &App) -> impl IntoElement + use<> {
    Avatar::new()
        .name(words(name))
        .with_size(px(size))
        .rounded(px(theme::control_radius(cx)))
}

/// The picture of the home workspace: a house on the shade of a control, as high and wide as that
/// of a project.
pub(crate) fn home_picture(size: f32, cx: &App) -> Div {
    let palette = theme::palette(cx);
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(size))
        .rounded(px(theme::control_radius(cx)))
        .bg(palette.control)
        .border(px(theme::LINE_THICKNESS))
        .border_color(palette.line)
        .text_color(palette.text_secondary)
        .child(icon("\u{e80f}", theme::SIDE_GLYPH + 2.0, cx))
}

/// `name` with a space between its words: the library takes a letter from each, and folders are
/// rarely named with spaces.
fn words(name: &str) -> String {
    name.split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::words;

    #[test]
    fn the_words_of_a_folder_are_told_apart() {
        assert_eq!(words("cronus-core"), "cronus core");
        assert_eq!(words(".my_site.com"), "my site com");
        assert_eq!(words("Мой проект"), "Мой проект");
        assert_eq!(words("cronus"), "cronus");
    }
}
