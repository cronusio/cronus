//! The commands of Cronus, as they are declared. What each does is for the program that offers it to
//! say, and a program offers those it can do.

use cronus_commands::{Change, Declaration, Reach, Takes, Title};

use crate::choices::{ColorScheme, LanguageChoice, Theme};

pub const SETTINGS_OPEN: Declaration = Declaration {
    name: "settings.open",
    title: Title {
        english: "Settings",
        russian: "Настройки",
    },
    words: &["preferences", "options", "параметры", "опции"],
    takes: Takes::Nothing,
    change: Change::View,
    reach: Reach::Device,
    keys: Some("ctrl-,"),
};

pub const SETTINGS_SEARCH: Declaration = Declaration {
    name: "settings.search",
    title: Title {
        english: "Search Settings",
        russian: "Поиск настроек",
    },
    words: &["find", "preferences", "найти", "параметры"],
    takes: Takes::Nothing,
    change: Change::View,
    reach: Reach::Device,
    // Until the keys can depend on what the window shows, it answers wherever the window is.
    keys: Some("ctrl-f"),
};

pub const PROJECT_SEARCH: Declaration = Declaration {
    name: "project.search",
    title: Title {
        english: "Search Project",
        russian: "Поиск по проекту",
    },
    words: &["find", "найти", "проект"],
    takes: Takes::Nothing,
    change: Change::View,
    reach: Reach::Device,
    keys: Some("ctrl-shift-j"),
};

pub const PROJECT_SEARCH_SETTINGS: Declaration = Declaration {
    name: "project.search-settings",
    title: Title {
        english: "Search Project Settings",
        russian: "Поиск настроек проекта",
    },
    words: &["find", "preferences", "найти", "параметры", "проект"],
    takes: Takes::Nothing,
    change: Change::View,
    reach: Reach::Device,
    keys: None,
};

pub const PROJECT_ADD: Declaration = Declaration {
    name: "project.add",
    title: Title {
        english: "Open Project...",
        russian: "Открыть проект...",
    },
    words: &["add", "folder", "добавить", "папка"],
    takes: Takes::Folder,
    change: Change::Kept,
    reach: Reach::Device,
    keys: Some("ctrl-o"),
};

pub const PROJECT_CREATE: Declaration = Declaration {
    name: "project.create",
    title: Title {
        english: "Create Project...",
        russian: "Создать проект...",
    },
    words: &["new", "add", "folder", "новый", "добавить", "папка"],
    takes: Takes::Nothing,
    change: Change::Kept,
    reach: Reach::Device,
    keys: Some("ctrl-shift-n"),
};

pub const PROJECT_LIST: Declaration = Declaration {
    name: "project.list",
    title: Title {
        english: "List Open Projects",
        russian: "Показать открытые проекты",
    },
    words: &["folders", "tabs", "папки", "вкладки"],
    takes: Takes::Nothing,
    change: Change::Nothing,
    reach: Reach::Device,
    keys: None,
};

pub const PROJECT_CLOSE: Declaration = Declaration {
    name: "project.close",
    title: Title {
        english: "Close Project",
        russian: "Закрыть проект",
    },
    words: &["remove", "folder", "tab", "убрать", "папка", "вкладка"],
    takes: Takes::Folder,
    change: Change::Kept,
    reach: Reach::Device,
    keys: None,
};

pub const WORKSPACE_BACK: Declaration = Declaration {
    name: "workspace.back",
    title: Title {
        english: "Back",
        russian: "Назад",
    },
    words: &["previous", "history", "tab", "предыдущая", "вкладка", "таб"],
    takes: Takes::Nothing,
    change: Change::View,
    reach: Reach::Device,
    keys: Some("alt-left"),
};

pub const WORKSPACE_FORWARD: Declaration = Declaration {
    name: "workspace.forward",
    title: Title {
        english: "Forward",
        russian: "Вперёд",
    },
    words: &["next", "history", "tab", "следующая", "вкладка", "таб"],
    takes: Takes::Nothing,
    change: Change::View,
    reach: Reach::Device,
    keys: Some("alt-right"),
};

pub const THEME_CHOOSE: Declaration = Declaration {
    name: "theme.choose",
    title: Title {
        english: "Choose Theme...",
        russian: "Выбрать тему...",
    },
    words: &[
        "colors",
        "colours",
        "palette",
        "appearance",
        "цвета",
        "палитра",
        "оформление",
        "внешний вид",
    ],
    takes: Takes::OneOf(&[
        Theme::Cronus.value(),
        Theme::Nord.value(),
        Theme::Catppuccin.value(),
        Theme::Gruvbox.value(),
    ]),
    change: Change::Kept,
    reach: Reach::Device,
    keys: None,
};

pub const COLOR_SCHEME_CHOOSE: Declaration = Declaration {
    name: "color-scheme.choose",
    title: Title {
        english: "Choose Color Scheme...",
        russian: "Выбрать цветовую схему...",
    },
    words: &[
        "colour",
        "mode",
        "night",
        "appearance",
        "режим",
        "ночной",
        "внешний вид",
    ],
    takes: Takes::OneOf(&[
        ColorScheme::System.value(),
        ColorScheme::Dark.value(),
        ColorScheme::Light.value(),
    ]),
    change: Change::Kept,
    reach: Reach::Device,
    keys: None,
};

pub const LANGUAGE_CHOOSE: Declaration = Declaration {
    name: "language.choose",
    title: Title {
        english: "Choose Language...",
        russian: "Выбрать язык...",
    },
    words: &["locale", "translation", "локаль", "перевод"],
    takes: Takes::OneOf(&[
        LanguageChoice::System.value(),
        LanguageChoice::English.value(),
        LanguageChoice::Russian.value(),
    ]),
    change: Change::Kept,
    reach: Reach::Device,
    keys: None,
};

pub const APP_EXIT: Declaration = Declaration {
    name: "app.exit",
    title: Title {
        english: "Exit",
        russian: "Выход",
    },
    words: &["quit", "close", "закрыть", "завершить"],
    takes: Takes::Nothing,
    change: Change::Final,
    reach: Reach::Device,
    keys: Some("ctrl-q"),
};

pub const PALETTE_OPEN: Declaration = Declaration {
    name: "palette.open",
    title: Title {
        english: "Command Palette",
        russian: "Палитра команд",
    },
    words: &[],
    takes: Takes::Nothing,
    change: Change::View,
    reach: Reach::Device,
    keys: Some("ctrl-shift-p"),
};

pub const WINDOW_TOGGLE_FULL_SCREEN: Declaration = Declaration {
    name: "window.toggle-full-screen",
    title: Title {
        english: "Toggle Full Screen",
        russian: "Во весь экран",
    },
    words: &[
        "fullscreen",
        "maximize",
        "полный экран",
        "полноэкранный",
        "развернуть",
    ],
    takes: Takes::Nothing,
    change: Change::View,
    reach: Reach::Device,
    keys: Some("f11"),
};

pub const HELP_DOCUMENTATION: Declaration = Declaration {
    name: "help.documentation",
    title: Title {
        english: "Documentation",
        russian: "Документация",
    },
    words: &[
        "help",
        "docs",
        "manual",
        "site",
        "справка",
        "помощь",
        "сайт",
    ],
    takes: Takes::Nothing,
    change: Change::View,
    reach: Reach::Outside,
    keys: None,
};

pub const HELP_WHATS_NEW: Declaration = Declaration {
    name: "help.whats-new",
    title: Title {
        english: "What's New",
        russian: "Что нового",
    },
    words: &[
        "help",
        "changelog",
        "release notes",
        "changes",
        "изменения",
        "история",
    ],
    takes: Takes::Nothing,
    change: Change::View,
    reach: Reach::Outside,
    keys: None,
};

pub const HELP_REPORT_PROBLEM: Declaration = Declaration {
    name: "help.report-problem",
    title: Title {
        english: "Report a Problem...",
        russian: "Сообщить о проблеме...",
    },
    words: &[
        "help",
        "bug",
        "issue",
        "feedback",
        "ошибка",
        "отзыв",
        "предложение",
    ],
    takes: Takes::Nothing,
    change: Change::View,
    reach: Reach::Outside,
    keys: None,
};

pub const HELP_CHECK_UPDATES: Declaration = Declaration {
    name: "help.check-updates",
    title: Title {
        english: "Check for Updates",
        russian: "Проверить обновления",
    },
    words: &["help", "version", "release", "upgrade", "версия", "выпуск"],
    takes: Takes::Nothing,
    change: Change::View,
    reach: Reach::Outside,
    keys: None,
};

/// Every command of Cronus, in the order they are offered.
pub const OFFERS: [Declaration; 20] = [
    SETTINGS_OPEN,
    SETTINGS_SEARCH,
    PROJECT_SEARCH,
    PROJECT_SEARCH_SETTINGS,
    PROJECT_ADD,
    PROJECT_CREATE,
    PROJECT_LIST,
    PROJECT_CLOSE,
    WORKSPACE_BACK,
    WORKSPACE_FORWARD,
    THEME_CHOOSE,
    COLOR_SCHEME_CHOOSE,
    LANGUAGE_CHOOSE,
    HELP_DOCUMENTATION,
    HELP_WHATS_NEW,
    HELP_REPORT_PROBLEM,
    HELP_CHECK_UPDATES,
    APP_EXIT,
    PALETTE_OPEN,
    WINDOW_TOGGLE_FULL_SCREEN,
];

#[cfg(test)]
mod tests {
    use cronus_commands::{Registry, Value};

    use super::OFFERS;
    use crate::choices::{ColorScheme, LanguageChoice, Theme};

    #[test]
    fn each_command_offers_every_choice_in_its_order() {
        let mut registry = Registry::default();
        // All of them join, and none loses its combination.
        assert_eq!(
            registry.register("cronus", OFFERS.map(|one| (one, ()))),
            Ok(Vec::new())
        );
        let offered = |name: &str| -> Vec<Value<'_>> {
            let command = registry.get(name).unwrap();
            command.values().collect()
        };

        assert_eq!(offered("theme.choose"), Theme::ALL.map(Theme::value));
        assert_eq!(
            offered("color-scheme.choose"),
            ColorScheme::ALL.map(ColorScheme::value)
        );
        assert_eq!(
            offered("language.choose"),
            LanguageChoice::ALL.map(LanguageChoice::value)
        );
    }
}
