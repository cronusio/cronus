//! The picture of a project: the first letters of its name in a colour that goes with them. It is
//! the avatar of the library, which also takes a picture from a file.

use std::path::PathBuf;

use gpui::{
    AnyElement, App, Div, IntoElement, ObjectFit, ParentElement as _, Styled as _,
    StyledImage as _, div, img, px,
};
use gpui_kit::component::Sizable as _;
use gpui_kit::component::avatar::Avatar;

use crate::icons::icon;
use crate::theme;

/// The picture of the project `name`, `size` wide and high.
pub(crate) fn project_picture(name: &str, size: f32, cx: &App) -> impl IntoElement + use<> {
    project_picture_rounded(name, size, theme::control_radius(cx))
}

/// The same, for a place that has no `App` at hand: the rounding is given.
pub(crate) fn project_picture_rounded(
    name: &str,
    size: f32,
    radius: f32,
) -> impl IntoElement + use<> {
    Avatar::new()
        .name(words(name))
        .with_size(px(size))
        .rounded(px(radius))
}

/// A picture a person gave a project, kept in `file`: `size` wide and high, rounded by `radius`,
/// whole and with its proportions, as wide or as high as it can be. `missing` stands in its place
/// when the file cannot be read.
pub(crate) fn given_picture(
    file: PathBuf,
    size: f32,
    radius: f32,
    missing: impl Fn() -> AnyElement + 'static,
) -> Div {
    div()
        .flex_none()
        .size(px(size))
        .rounded(px(radius))
        .overflow_hidden()
        .child(
            img(file)
                .size_full()
                .object_fit(ObjectFit::Contain)
                .with_fallback(missing),
        )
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
