//! What Cronus takes from GPUI Kit, behind names of its own. No other module names the library, so
//! that it can be replaced, and its controls are dressed here in the colours and sizes of the
//! theme.

mod dialog;
mod drag;
mod dropdown;
mod field;
mod finder;
mod keycaps;
mod menu;
mod offer;
mod picture;
mod popup;
mod progress;
mod reset;
mod running;
mod select;
mod switch;
mod tabs;
mod tip;
mod words;

#[cfg(feature = "devtools")]
pub(crate) use dialog::keep_keyboard;
pub(crate) use dialog::{Asked, dialog};
pub(crate) use drag::{DROP_LINE, DragGhost, line_along};
pub(crate) use field::Field;
pub(crate) use finder::{Finder, FinderRow, FinderTexts};
pub(crate) use keycaps::Keycaps;
pub(crate) use menu::{Group, Menu, Row};
pub(crate) use offer::{Offer, menu_button};
pub(crate) use picture::{given_picture, home_picture, project_picture, project_picture_rounded};
pub(crate) use progress::{dot, progress};
pub(crate) use reset::reset_sign;
pub(crate) use running::running;
pub(crate) use select::{Choice, Select};
pub(crate) use switch::switch;
pub(crate) use tabs::{Adds, AskedMenu, Pinned, Pressed, Sign, TabAction, Tabs, is_menu_open};
pub(crate) use tip::{Tipped, tip};
pub(crate) use words::Words;

/// The pictures of the library, by their names. One that the library does not bring by itself is
/// named among [`OwnIcons`].
pub(crate) use gpui_kit::assets::IconName;
/// Escape, as the fields and lists of the library hear it.
pub(crate) use gpui_kit::base::actions::Cancel;

use std::borrow::Cow;

use gpui::{
    App, AssetSource, Hsla, IntoElement, ScrollHandle, SharedString, px, transparent_black,
};
use gpui_kit::assets::{Assets, icon_assets};
use gpui_kit::base::LayoutDirection;
use gpui_kit::component::scroll::{Scrollbar, ScrollbarMode};
use gpui_kit::component::{Theme, ThemeMode};

use crate::appearance::{self, Variant};
use crate::interface;
use crate::theme;

/// Sets the library up; once, before the first window opens.
pub(crate) fn init(cx: &mut App) {
    gpui_kit::component::init(cx);
    // The library mirrors itself on a system whose language reads right to left. Our own layouts
    // are drawn with physical edges and do not yet, and half a mirror is worse than none.
    LayoutDirection::Ltr.set_global(cx);
    dress(cx);
    // The library keeps a theme of its own, which follows ours.
    appearance::observe(cx, dress);
    interface::observe(cx, dress);
}

icon_assets!(OwnIcons, [Bug, RotateCcw]);

/// The pictures the controls of the library are drawn with, and those of its catalog that only we
/// use.
struct Icons;

impl AssetSource for Icons {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        match OwnIcons.load(path)? {
            Some(icon) => Ok(Some(icon)),
            None => Assets.load(path),
        }
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        let mut paths = Assets.list(path)?;
        paths.extend(OwnIcons.list(path)?);
        Ok(paths)
    }
}

/// The pictures of the interface that are not signs of a font.
pub(crate) fn icons() -> impl AssetSource {
    Icons
}

/// Gives the theme of the library the colours, roundings and fonts of ours.
fn dress(cx: &mut App) {
    let mode = match appearance::variant(cx) {
        Variant::Dark => ThemeMode::Dark,
        Variant::Light => ThemeMode::Light,
    };
    // Another mode loads the library's own colours of it, so ours are written after.
    if Theme::global(cx).mode != mode {
        Theme::change(mode, None, cx);
    }

    let palette = theme::palette(cx);
    let [ground, popup, line, hover, selected, primary, secondary] = [
        palette.ground,
        palette.popup,
        palette.line,
        palette.hover,
        palette.selected,
        palette.text_primary,
        palette.text_secondary,
    ]
    .map(Hsla::from);
    let font = interface::text_font(cx);
    let code_font = interface::code_font(cx);
    let radius = px(theme::control_radius(cx));
    let large_radius = px(theme::block_radius(cx));

    Theme::update(cx, |kit| {
        kit.background = ground;
        kit.foreground = primary;
        kit.popover = popup;
        kit.popover_foreground = primary;
        kit.border = line;
        kit.input = line;
        kit.ring = secondary;
        kit.accent = hover;
        kit.accent_foreground = primary;
        kit.muted_foreground = secondary;
        kit.secondary_foreground = secondary;
        kit.secondary_active = selected;
        kit.button_active = selected;
        kit.tab_foreground = secondary;
        kit.tab_active = selected;
        kit.tab_active_foreground = primary;
        kit.font_family = font;
        kit.mono_font_family = code_font;
        kit.radius = radius;
        kit.radius_lg = large_radius;
        // Focus is shown by the edge of a control, as on ours.
        kit.focus_ring = false;
        // A bar stays while part of its list is out of sight.
        kit.scrollbar_mode = ScrollbarMode::Always;
    });
}

/// The bar of a list scrolled through `handle`. It fills the place it is put in, as wide as the bar,
/// and stays while part of the list is out of sight. `name` tells the bars of one window apart.
pub(crate) fn scrollbar(name: &'static str, handle: &ScrollHandle, cx: &App) -> impl IntoElement {
    let faint: Hsla = theme::palette(cx).text_faint.into();
    let (resting, taken) = (faint.opacity(0.45), faint.opacity(0.8));
    let width = px(theme::SCROLLBAR_WIDTH);
    let radius = px(theme::detail_radius(cx).min(theme::SCROLLBAR_WIDTH / 2.0));
    let shortest = px(theme::SCROLLBAR_SHORTEST_THUMB);

    Scrollbar::vertical(handle)
        .id(name)
        .mode(ScrollbarMode::Always)
        .viewport_from_layout()
        .styles(|styles| {
            styles
                .track(|track| {
                    track
                        .width(width)
                        .bg(transparent_black())
                        .border_color(transparent_black())
                })
                // The states under the pointer take the sizes from here.
                .thumb(|thumb| {
                    thumb
                        .bg(resting)
                        .width(width)
                        .inset(px(0.0))
                        .radius(radius)
                        .min_length(shortest)
                })
                .thumb_hover(|thumb| thumb.bg(taken))
                .thumb_active(|thumb| thumb.bg(taken))
        })
}

#[cfg(test)]
mod tests {
    use gpui::{AssetSource as _, Hsla, TestAppContext, WindowAppearance, px};
    use gpui_kit::base::LayoutDirection;
    use gpui_kit::component::{Theme, ThemeMode};

    use super::IconName;
    use crate::appearance::{self, ColorScheme};
    use crate::theme;

    #[test]
    fn the_pictures_of_the_library_and_ours_are_in_the_program() {
        for icon in [
            IconName::BookOpen,
            IconName::Bug,
            IconName::Check,
            IconName::ChevronDown,
            IconName::ChevronRight,
            IconName::EllipsisVertical,
            IconName::FileText,
            IconName::Folder,
            IconName::FolderOpen,
            IconName::Pause,
            IconName::Play,
            IconName::Plus,
            IconName::RefreshCw,
            IconName::RotateCcw,
            IconName::Search,
            IconName::Square,
            IconName::SquareTerminal,
        ] {
            let path = icon.path();
            let picture = super::icons().load(&path).unwrap();
            assert!(
                picture.is_some_and(|picture| picture.starts_with(b"<svg")),
                "{path}"
            );
        }
        assert!(!super::icons().list("icons/rotate-ccw").unwrap().is_empty());
        assert!(super::icons().load("icons/none.svg").is_err());
    }

    #[gpui::test]
    fn the_library_reads_left_to_right_whatever_the_system_language(cx: &mut TestAppContext) {
        // What a system in Arabic or Hebrew would have set before the library started.
        cx.update(|cx| LayoutDirection::Rtl.set_global(cx));

        cx.update(super::init);

        cx.update(|cx| assert_eq!(LayoutDirection::global(cx), LayoutDirection::Ltr));
    }

    #[gpui::test]
    fn the_library_wears_the_colours_in_use(cx: &mut TestAppContext) {
        cx.update(super::init);

        for (system, mode) in [
            (WindowAppearance::Dark, ThemeMode::Dark),
            (WindowAppearance::Light, ThemeMode::Light),
        ] {
            cx.update(|cx| appearance::follow_system(cx, system));
            cx.update(|cx| {
                let palette = theme::palette(cx);
                let kit = Theme::global(cx);
                assert_eq!(kit.mode, mode);
                assert_eq!(kit.popover, Hsla::from(palette.popup));
                assert_eq!(kit.foreground, Hsla::from(palette.text_primary));
                assert_eq!(kit.input, Hsla::from(palette.line));
                assert_eq!(kit.tab_active, Hsla::from(palette.selected));
                assert_eq!(kit.radius, px(theme::control_radius(cx)));
                assert_eq!(kit.font_family.as_ref(), "Geist");
            });
        }

        cx.update(|cx| appearance::choose_color_scheme(cx, ColorScheme::Dark));
        cx.update(|cx| assert_eq!(Theme::global(cx).mode, ThemeMode::Dark));
    }
}
