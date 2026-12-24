//! What the search of the settings finds: every section and every card of their pages, by its
//! name in either language and by the words people use for it.

use cronus_commands::{Change, Declaration, Reach, Registry, Takes, Title};
use gpui::{Action, SharedString};

use crate::language::{Language, Text};
use crate::settings_sections::{Section, sections};

/// Asks to go to what the search found. Like the commands, one action stands for every place.
#[derive(Clone, Debug, PartialEq, Action)]
#[action(namespace = cronus, no_json)]
pub(crate) struct GoTo {
    pub(crate) name: SharedString,
}

impl GoTo {
    pub(crate) fn new(target: Target) -> Self {
        Self {
            name: target.name().into(),
        }
    }
}

/// A block of a page of the settings, under its heading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Card {
    Language,
    ProjectsFolder,
    Updates,
    ColorScheme,
    Themes,
    TabsPlace,
    PanelSide,
}

impl Card {
    /// Every card, the cards of one page together and in the order the page shows them.
    pub(crate) const ALL: [Self; 7] = [
        Self::Language,
        Self::ProjectsFolder,
        Self::Updates,
        Self::ColorScheme,
        Self::Themes,
        Self::TabsPlace,
        Self::PanelSide,
    ];

    /// The page the card stands on.
    pub(crate) fn section(self) -> Section {
        match self {
            Self::Language | Self::ProjectsFolder | Self::Updates => Section::General,
            Self::ColorScheme | Self::Themes | Self::TabsPlace | Self::PanelSide => {
                Section::Appearance
            }
        }
    }

    /// How many cards of its page come before it.
    pub(crate) fn position(self) -> usize {
        Self::ALL
            .iter()
            .take_while(|card| **card != self)
            .filter(|card| card.section() == self.section())
            .count()
    }

    fn id(self) -> &'static str {
        match self {
            Self::Language => "card.language",
            Self::ProjectsFolder => "card.projects-folder",
            Self::Updates => "card.updates",
            Self::ColorScheme => "card.color-scheme",
            Self::Themes => "card.themes",
            Self::TabsPlace => "card.project-tabs",
            Self::PanelSide => "card.project-panel",
        }
    }

    /// What the heading of the card says.
    fn title(self) -> Text {
        match self {
            Self::Language => Text::Language,
            Self::ProjectsFolder => Text::ProjectsFolder,
            Self::Updates => Text::Updates,
            Self::ColorScheme => Text::ColorScheme,
            Self::Themes => Text::Themes,
            Self::TabsPlace => Text::ProjectTabs,
            Self::PanelSide => Text::ProjectPanel,
        }
    }

    /// What else people call it, in either language.
    fn words(self) -> &'static [&'static str] {
        match self {
            Self::Language => &[
                "interface language",
                "locale",
                "translation",
                "english",
                "russian",
                "язык интерфейса",
                "перевод",
                "локаль",
                "английский",
                "русский",
            ],
            Self::ProjectsFolder => &[
                "directory",
                "path",
                "location",
                "workspace",
                "create",
                "new project",
                "каталог",
                "путь",
                "расположение",
                "место",
                "создать",
                "новый проект",
            ],
            Self::Updates => &[
                "new version",
                "upgrade",
                "release",
                "check",
                "automatic",
                "previous version",
                "go back",
                "новая версия",
                "выпуск",
                "проверка",
                "проверять",
                "автоматически",
                "прежняя версия",
                "вернуться",
            ],
            Self::ColorScheme => &[
                "dark",
                "light",
                "system",
                "mode",
                "night",
                "тёмная",
                "светлая",
                "системная",
                "режим",
                "ночной",
            ],
            Self::Themes => &[
                "theme",
                "colors",
                "colours",
                "palette",
                "тема",
                "цвета",
                "палитра",
                "оформление",
            ],
            Self::TabsPlace => &[
                "tabs",
                "position",
                "place",
                "top",
                "bottom",
                "left",
                "right",
                "вкладки",
                "положение",
                "место",
                "сверху",
                "снизу",
                "слева",
                "справа",
            ],
            Self::PanelSide => &[
                "panel",
                "side panel",
                "sidebar",
                "features",
                "left",
                "right",
                "панель",
                "боковая панель",
                "сайдбар",
                "возможности",
                "слева",
                "справа",
            ],
        }
    }
}

/// Where a result of the search leads: a page, or a card on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    Section(Section),
    Card(Card),
}

impl Target {
    /// What a result is called, by the search and by what asks to go to it.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Section(section) => section.id(),
            Self::Card(card) => card.id(),
        }
    }

    /// The page the target is on.
    pub(crate) fn section(self) -> Section {
        match self {
            Self::Section(section) => section,
            Self::Card(card) => card.section(),
        }
    }

    /// The target of this name.
    pub(crate) fn find(name: &str) -> Option<Self> {
        targets().find(|target| target.name() == name)
    }

    fn title(self) -> Text {
        match self {
            Self::Section(section) => section.name(),
            Self::Card(card) => card.title(),
        }
    }

    fn declaration(self) -> Declaration<'static> {
        let (english, russian) = (self.title().in_language(Language::English), {
            self.title().in_language(Language::Russian)
        });
        Declaration {
            name: self.name(),
            title: Title { english, russian },
            words: match self {
                Self::Section(_) => &[],
                Self::Card(card) => card.words(),
            },
            takes: Takes::Nothing,
            change: Change::View,
            reach: Reach::Device,
            keys: None,
        }
    }
}

/// Every target, as the settings show them: a page, then the cards on it.
fn targets() -> impl Iterator<Item = Target> {
    sections().flat_map(|section| {
        std::iter::once(Target::Section(section)).chain(
            Card::ALL
                .into_iter()
                .filter(move |card| card.section() == section)
                .map(Target::Card),
        )
    })
}

/// The list the search looks in. Each entry holds where it leads.
pub(crate) fn index() -> Registry<Target> {
    let mut index = Registry::default();
    let set = targets().map(|target| (target.declaration(), target));
    if let Err(refusal) = index.register("settings", set) {
        tracing::warn!(%refusal, "the list of the settings search was refused");
    }
    index
}

#[cfg(test)]
mod tests {
    use cronus_commands::Shown;

    use super::{Card, Target, index, targets};
    use crate::settings_sections::Section;

    fn found(text: &str, shown: Shown) -> Vec<&'static str> {
        index()
            .find(text, shown)
            .into_iter()
            .map(|found| found.command.handler().name())
            .collect()
    }

    #[test]
    fn every_page_and_card_is_in_the_list_once() {
        let index = index();

        assert_eq!(index.iter().count(), targets().count());
        assert_eq!(index.iter().count(), 17 + Card::ALL.len());
        for target in targets() {
            assert_eq!(Target::find(target.name()), Some(target));
        }
    }

    #[test]
    fn a_card_is_found_by_its_title_and_by_what_people_call_it() {
        assert_eq!(found("lang", Shown::English)[0], "card.language");
        assert_eq!(found("язык", Shown::Russian)[0], "card.language");
        // By a word of the other language, and by a word that is not in the title at all.
        assert_eq!(found("язык", Shown::English)[0], "card.language");
        assert!(found("dark", Shown::English).contains(&"card.color-scheme"));
        assert!(found("тёмная", Shown::Russian).contains(&"card.color-scheme"));
        assert_eq!(found("upgrade", Shown::English), ["card.updates"]);
        assert_eq!(found("обновления", Shown::Russian)[0], "card.updates");
        assert_eq!(found("bottom", Shown::English), ["card.project-tabs"]);
        assert_eq!(found("sidebar", Shown::English), ["card.project-panel"]);
        assert!(found("панель", Shown::Russian).contains(&"card.project-panel"));
    }

    #[test]
    fn a_text_typed_in_the_other_layout_still_finds_it() {
        // "тема" typed on the Latin layout, as the same keys give it.
        assert!(found("ntvf", Shown::Russian).contains(&"card.themes"));
    }

    #[test]
    fn a_page_is_found_by_its_name() {
        assert_eq!(found("appear", Shown::English)[0], Section::Appearance.id());
        assert!(found("zzzz", Shown::English).is_empty());
    }

    #[test]
    fn the_cards_of_a_page_are_counted_in_the_order_it_shows_them() {
        let positions: Vec<_> = Card::ALL.into_iter().map(Card::position).collect();

        assert_eq!(positions, [0, 1, 2, 0, 1, 2, 3]);
    }
}
