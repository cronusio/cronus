//! The picture of a project: the first letters of its name in a colour that goes with them. It is
//! the avatar of the library, which also takes a picture from a file.

use gpui::{
    AnyElement, App, Div, ImageSource, Img, IntoElement, ObjectFit, ParentElement as _,
    Styled as _, StyledImage as _, div, img, px,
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

/// The picture a project has, read from `source`: a square `size` wide and high, rounded by
/// `radius`. `missing` stands in its place when it cannot be read.
pub(crate) fn given_picture(
    source: ImageSource,
    size: f32,
    radius: f32,
    missing: impl Fn() -> AnyElement + 'static,
) -> Div {
    div()
        .flex_none()
        .size(px(size))
        .child(covering(source, radius).with_fallback(missing))
}

/// The picture from `source` over the whole of its place, with its proportions: what is longer than
/// the place is cut equally at both ends. The rounding is its own, for a rounded box around it does
/// not cut its corners.
fn covering(source: ImageSource, radius: f32) -> Img {
    img(source)
        .size_full()
        .rounded(px(radius))
        .object_fit(ObjectFit::Cover)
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
    use gpui::{Styled as _, px};

    use super::{covering, words};

    #[test]
    fn a_picture_is_rounded_itself() {
        let mut picture = covering("a.png".into(), 3.0);
        let corners = &picture.style().corner_radii;
        for corner in [
            corners.top_left,
            corners.top_right,
            corners.bottom_left,
            corners.bottom_right,
        ] {
            assert_eq!(corner, Some(px(3.0).into()));
        }
    }

    #[test]
    fn the_words_of_a_folder_are_told_apart() {
        assert_eq!(words("cronus-core"), "cronus core");
        assert_eq!(words(".my_site.com"), "my site com");
        assert_eq!(words("Мой проект"), "Мой проект");
        assert_eq!(words("cronus"), "cronus");
    }
}
