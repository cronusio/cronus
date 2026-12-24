//! What a setting is when nobody has chosen anything, and the way back to it.

use gpui::{App, SharedString};

use crate::appearance::{self, ColorScheme, Theme};
use crate::interface;
use crate::kit::Choice as _;
use crate::language::{self, LanguageChoice, Text, text, title};
use crate::projects_folder;
use crate::settings;
use crate::settings_index::Card;
use crate::updates;

/// What the setting of a card was at first, as a person reads it, when it is something else now.
pub(crate) fn first_value(card: Card, cx: &App) -> Option<SharedString> {
    /// The name of `first` when it is not `now`.
    fn changed<T: PartialEq>(
        now: &T,
        first: &T,
        name: impl FnOnce(&T) -> SharedString,
    ) -> Option<SharedString> {
        (now != first).then(|| name(first))
    }

    match card {
        Card::Language => changed(
            &language::choice(cx),
            &LanguageChoice::default(),
            |language| language.caption(cx).into(),
        ),
        Card::ProjectsFolder => changed(
            &projects_folder::current(cx),
            &projects_folder::first(),
            |folder| folder.display().to_string().into(),
        ),
        Card::Updates => changed(
            &updates::allowed(cx),
            &updates::allowed_at_first(cx),
            |allowed| {
                let state = if *allowed {
                    Text::SwitchedOn
                } else {
                    Text::SwitchedOff
                };
                text(cx, state).into()
            },
        ),
        Card::ColorScheme => changed(
            &appearance::color_scheme(cx),
            &ColorScheme::default(),
            |scheme| title(cx, scheme.title()).into(),
        ),
        Card::Themes => changed(&appearance::theme(cx), &Theme::default(), |theme| {
            theme.name().into()
        }),
        // These two start as the interface file says.
        Card::TabsPlace => changed(
            &interface::tabs_place(cx),
            &interface::current(cx).tabs,
            |place| place.caption(cx).into(),
        ),
        Card::PanelSide => changed(
            &interface::panel_side(cx),
            &interface::current(cx).side_panel.position,
            |side| side.caption(cx).into(),
        ),
    }
}

/// Gives the setting of a card back what it was at first, and keeps that.
pub(crate) fn reset(card: Card, cx: &mut App) {
    match card {
        Card::Language => settings::choose_language(cx, LanguageChoice::default()),
        Card::ProjectsFolder => settings::forget_projects_folder(cx),
        Card::Updates => settings::forget_looking(cx),
        Card::ColorScheme => settings::choose_color_scheme(cx, ColorScheme::default()),
        Card::Themes => settings::choose_theme(cx, Theme::default()),
        Card::TabsPlace => settings::forget_tabs_place(cx),
        Card::PanelSide => settings::forget_panel_side(cx),
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use gpui::{Modifiers, TestAppContext, VisualTestContext, px, size};

    use super::first_value;
    use crate::appearance::{ColorScheme, Theme};
    use crate::commands::{self, Run, SETTINGS_OPEN};
    use crate::interface::{self, Side, TabsPlace};
    use crate::language::LanguageChoice;
    use crate::projects_folder;
    use crate::settings;
    use crate::settings_index::Card;
    use crate::shell::Shell;

    /// The sign of each card, the section it is in, and what tests find the choice by that has the
    /// keyboard afterwards.
    const SIGNS: [(Card, &str, &str); 7] = [
        (Card::Language, "reset-language", "settings-section-General"),
        (
            Card::ProjectsFolder,
            "reset-folder",
            "settings-section-General",
        ),
        (Card::Updates, "reset-updates", "settings-section-General"),
        (
            Card::ColorScheme,
            "reset-scheme",
            "settings-section-Appearance",
        ),
        (Card::Themes, "reset-theme", "settings-section-Appearance"),
        (Card::TabsPlace, "reset-tabs", "settings-section-Appearance"),
        (
            Card::PanelSide,
            "reset-panel",
            "settings-section-Appearance",
        ),
    ];

    /// The window with its settings open, keeping its choices in `file`.
    fn open<'a>(file: &Path, cx: &'a mut TestAppContext) -> &'a mut VisualTestContext {
        cx.update(|cx| {
            crate::kit::init(cx);
            commands::start(cx);
            crate::shortcuts::bind(cx);
            settings::start(cx, Some(file.to_path_buf()));
            settings::choose_language(cx, LanguageChoice::English);
        });
        let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));
        window.simulate_resize(size(px(1280.0), px(1200.0)));
        window.dispatch_action(Run::new(SETTINGS_OPEN.name));
        window
    }

    fn file(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("cronus-reset-{}-{name}.json", std::process::id()))
    }

    fn click(window: &mut VisualTestContext, part: &'static str) {
        let place = window.debug_bounds(part).unwrap().center();
        window.simulate_click(place, Modifiers::default());
    }

    fn change_all(window: &mut VisualTestContext) {
        window.update(|_, cx| {
            settings::choose_language(cx, LanguageChoice::English);
            settings::choose_projects_folder(cx, std::env::temp_dir());
            settings::choose_looking(cx, true);
            settings::choose_color_scheme(cx, ColorScheme::Light);
            settings::choose_theme(cx, Theme::Nord);
            settings::choose_tabs_place(cx, TabsPlace::Left);
            settings::choose_panel_side(cx, Side::Right);
        });
        window.run_until_parked();
    }

    #[gpui::test]
    fn a_changed_setting_has_a_sign_that_gives_it_back_its_first_value(cx: &mut TestAppContext) {
        let file = file("all");
        let window = open(&file, cx);
        let first = projects_folder::first().display().to_string();
        change_all(window);
        let expected = ["System", &first, "off", "System", "Cronus", "Top", "Left"];

        for ((card, sign, section), expected) in SIGNS.into_iter().zip(expected) {
            click(window, section);
            window.update(|_, cx| {
                assert_eq!(first_value(card, cx).as_deref(), Some(expected), "{card:?}");
            });
            assert!(window.debug_bounds(sign).is_some(), "{sign}");

            click(window, sign);

            window.update(|_, cx| assert_eq!(first_value(card, cx), None, "{card:?}"));
            assert!(window.debug_bounds(sign).is_none(), "{sign}");
            // It is kept, so the next run starts with the first value too.
            if card == Card::Language {
                assert_eq!(settings::load(&file).language, LanguageChoice::System);
                // The names below are read in one language on every system.
                window.update(|_, cx| settings::choose_language(cx, LanguageChoice::English));
            }
        }

        let kept = settings::Settings {
            language: LanguageChoice::English,
            ..settings::Settings::default()
        };
        assert_eq!(settings::load(&file), kept);
        std::fs::remove_file(&file).unwrap();
    }

    #[gpui::test]
    fn a_setting_nobody_changed_has_no_sign(cx: &mut TestAppContext) {
        let file = file("none");
        let window = open(&file, cx);
        window.update(|_, cx| {
            settings::choose_language(cx, LanguageChoice::System);
            // Chosen, and yet what they were.
            settings::choose_projects_folder(cx, projects_folder::first());
            settings::choose_looking(cx, false);
            settings::choose_tabs_place(cx, TabsPlace::Top);
            settings::choose_theme(cx, Theme::Cronus);
        });

        for (card, sign, section) in SIGNS {
            click(window, section);
            window.update(|_, cx| assert_eq!(first_value(card, cx), None, "{card:?}"));
            assert!(window.debug_bounds(sign).is_none(), "{sign}");
        }
        std::fs::remove_file(&file).unwrap();
    }

    #[gpui::test]
    fn the_first_place_of_the_tabs_is_the_one_the_interface_file_names(cx: &mut TestAppContext) {
        let folder = std::env::temp_dir().join(format!("cronus-reset-{}-ron", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let shape = folder.join("interface.ron");
        std::fs::write(&shape, "(tabs: Left, side_panel: (position: Right))").unwrap();
        cx.update(|cx| {
            interface::start(cx, Some(shape));
            assert_eq!(first_value(Card::TabsPlace, cx), None);
            assert_eq!(first_value(Card::PanelSide, cx), None);

            settings::choose_tabs_place(cx, TabsPlace::Top);
            settings::choose_panel_side(cx, Side::Left);
            assert_eq!(first_value(Card::TabsPlace, cx).as_deref(), Some("Left"));
            assert_eq!(first_value(Card::PanelSide, cx).as_deref(), Some("Right"));

            super::reset(Card::TabsPlace, cx);
            super::reset(Card::PanelSide, cx);
            assert_eq!(interface::tabs_place(cx), TabsPlace::Left);
            assert_eq!(interface::panel_side(cx), Side::Right);
        });
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[gpui::test]
    fn the_sign_comes_and_goes_without_moving_the_cards(cx: &mut TestAppContext) {
        let file = file("still");
        let window = open(&file, cx);
        click(window, "settings-section-Appearance");
        let cards = [
            "settings-card",
            "themes-card",
            "settings-tabs-card",
            "settings-panel-card",
        ];
        let place = |window: &mut VisualTestContext| cards.map(|card| window.debug_bounds(card));
        // With the tabs at the top both times, the page has the same room.
        window.update(|_, cx| settings::choose_panel_side(cx, Side::Left));
        let before = place(window);

        window.update(|_, cx| {
            settings::choose_color_scheme(cx, ColorScheme::Light);
            settings::choose_theme(cx, Theme::Nord);
            settings::choose_tabs_place(cx, TabsPlace::Bottom);
            settings::choose_panel_side(cx, Side::Right);
        });

        assert!(window.debug_bounds("reset-panel").is_some());
        assert_eq!(place(window), before);
        // It stands right after the name, on its line.
        let card = window.debug_bounds("settings-tabs-card").unwrap();
        let sign = window.debug_bounds("reset-tabs").unwrap();
        let field = window.debug_bounds("tabs-field").unwrap();
        assert!(sign.left() > card.left() && sign.right() < field.left());
        let side = window.update(|_, cx| crate::sheet::card(cx).reset.width.unwrap());
        assert_eq!(sign.size, size(px(side), px(side)));
        std::fs::remove_file(&file).unwrap();
    }

    #[gpui::test]
    fn the_keyboard_presses_the_sign_and_goes_on_from_the_choice(cx: &mut TestAppContext) {
        let file = file("keys");
        let window = open(&file, cx);
        // The way back, the search, every section, and then the sign before the field it is for.
        let stops = 2 + crate::settings_sections::sections().count() + 1;
        window.simulate_keystrokes(&"tab ".repeat(stops));

        window.simulate_keystrokes("enter");
        window.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
        });
        assert!(window.debug_bounds("reset-language").is_none());

        // The field has the keyboard: an arrow opens its list.
        window.simulate_keystrokes("down");
        assert!(window.debug_bounds("language-English").is_some());
        std::fs::remove_file(&file).unwrap();
    }
}
