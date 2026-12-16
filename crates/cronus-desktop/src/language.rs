//! The texts of the interface in each language, and which language is in use.

use gpui::{App, BorrowAppContext as _, Global, InteractiveElement as _, ParentElement as _, div};

/// A language the interface speaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Language {
    English,
    Russian,
}

/// What the person chose on the settings page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum LanguageChoice {
    /// The language of the operating system, or English when the interface does not speak it.
    #[default]
    System,
    English,
    Russian,
}

impl LanguageChoice {
    pub(crate) const ALL: [Self; 3] = [Self::System, Self::English, Self::Russian];

    /// How the choice is written in the settings file.
    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::English => "en",
            Self::Russian => "ru",
        }
    }

    pub(crate) fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|choice| choice.code() == code)
    }

    /// What the choice is called on the settings page.
    pub(crate) fn name(self) -> Text {
        match self {
            Self::System => Text::SystemLanguage,
            Self::English => Text::EnglishName,
            Self::Russian => Text::RussianName,
        }
    }

    /// The language this choice gives on a system whose locale has the name `system`.
    fn resolve(self, system: Option<&str>) -> Language {
        match self {
            Self::English => Language::English,
            Self::Russian => Language::Russian,
            Self::System => {
                let code = system.and_then(|name| name.split(['-', '_']).next());
                if code.is_some_and(|code| code.eq_ignore_ascii_case("ru")) {
                    Language::Russian
                } else {
                    Language::English
                }
            }
        }
    }
}

/// The language of the running application.
#[derive(Default)]
pub(crate) struct LanguageSetting {
    choice: LanguageChoice,
    /// Locale name of the operating system, as it was at the start.
    system: Option<String>,
}

impl LanguageSetting {
    /// The setting of an application that starts with `choice` on this system.
    pub(crate) fn from_system(choice: LanguageChoice) -> Self {
        Self {
            choice,
            system: sys_locale::get_locale(),
        }
    }
}

impl Global for LanguageSetting {}

/// The choice in force.
pub(crate) fn choice(cx: &App) -> LanguageChoice {
    cx.try_global::<LanguageSetting>()
        .map_or_else(LanguageChoice::default, |setting| setting.choice)
}

/// Puts a choice in force and draws every window again in its language.
pub(crate) fn choose(cx: &mut App, choice: LanguageChoice) {
    cx.default_global::<LanguageSetting>();
    cx.update_global::<LanguageSetting, _>(|setting, _| setting.choice = choice);
    cx.refresh_windows();
}

/// The text in the language in use.
pub(crate) fn text(cx: &App, text: Text) -> &'static str {
    let language = cx
        .try_global::<LanguageSetting>()
        .map_or(Language::English, |setting| {
            setting.choice.resolve(setting.system.as_deref())
        });
    text.in_language(language)
}

/// A text as it is drawn. In a debug build a test can find it by what it says.
pub(crate) fn shown(text: &'static str) -> gpui::Div {
    div()
        .debug_selector(move || format!("text:{text}"))
        .child(text)
}

/// Declares every text with its form in each language, so that one cannot be left out.
macro_rules! texts {
    ($($name:ident => $english:literal, $russian:literal;)*) => {
        /// One text of the interface.
        #[derive(Clone, Copy, Debug)]
        pub(crate) enum Text {
            $($name,)*
        }

        impl Text {
            #[cfg(test)]
            const ALL: &[Self] = &[$(Self::$name,)*];

            pub(crate) fn in_language(self, language: Language) -> &'static str {
                match (self, language) {
                    $(
                        (Self::$name, Language::English) => $english,
                        (Self::$name, Language::Russian) => $russian,
                    )*
                }
            }
        }
    };
}

texts! {
    // The title strip.
    Minimize => "Minimize", "Свернуть";
    Maximize => "Maximize", "Развернуть";
    Restore => "Restore", "Восстановить";
    Close => "Close", "Закрыть";
    MainMenu => "Main menu", "Главное меню";
    Back => "Back", "Назад";
    Forward => "Forward", "Вперёд";
    NowhereToGo => "Unavailable: nowhere to go yet", "Недоступно: переходить пока некуда";

    // The groups of the main menu.
    File => "File", "Файл";
    Edit => "Edit", "Правка";
    View => "View", "Вид";
    Window => "Window", "Окно";
    Help => "Help", "Справка";

    // Their entries.
    Settings => "Settings", "Настройки";
    Exit => "Exit", "Выход";
    Undo => "Undo", "Отменить";
    Redo => "Redo", "Повторить";
    Cut => "Cut", "Вырезать";
    Copy => "Copy", "Копировать";
    Paste => "Paste", "Вставить";
    SelectAll => "Select All", "Выделить всё";
    Reload => "Reload", "Перезагрузить";
    ResetSize => "Reset Size", "Сбросить масштаб";
    ZoomIn => "Zoom In", "Увеличить";
    ZoomOut => "Zoom Out", "Уменьшить";
    ToggleLeftSidebar => "Toggle Left Sidebar", "Левая боковая панель";
    ToggleRightSidebar => "Toggle Right Sidebar", "Правая боковая панель";
    ShowStatusBar => "Show Status Bar", "Строка состояния";
    ToggleFullScreen => "Toggle Full Screen", "Во весь экран";
    ReportProblem => "Report a Problem...", "Сообщить о проблеме...";
    GettingStarted => "Getting Started", "С чего начать";
    About => "About Cronus", "О программе Cronus";
    CheckForUpdates => "Check for Updates...", "Проверить обновления...";

    // The settings page.
    CloseSettings => "Close settings", "Закрыть настройки";
    Language => "Language", "Язык";
    SystemLanguage => "System", "Системный";
    // The version in the status bar and its panel.
    VersionDetails => "About version", "О версии";
    Version => "Version", "Версия";
    CheckNow => "Check for updates", "Проверить обновления";
    NotChecked => "Not checked yet", "Проверка ещё не выполнялась";
    Checking => "Checking...", "Проверяю...";
    UpToDate => "You have the latest version", "У вас последняя версия";
    NewerAvailable => "Version available:", "Доступна версия";
    ReleaseNotes => "What is new", "Что нового";
    NoRelease => "No release has been published yet", "Выпусков пока не было";
    CheckFailed => "The check failed", "Проверить не удалось";

    // Each language is named in itself, so that a person finds their own whatever is in use.
    EnglishName => "English", "English";
    RussianName => "Русский", "Русский";
}

#[cfg(test)]
mod tests {
    use super::{Language, LanguageChoice, Text};

    #[test]
    fn every_text_is_there_in_each_language() {
        for &text in Text::ALL {
            for language in [Language::English, Language::Russian] {
                assert!(!text.in_language(language).is_empty(), "{text:?}");
            }
        }
    }

    #[test]
    fn a_named_language_ignores_the_system() {
        for system in [Some("ru-RU"), Some("de-DE"), None] {
            assert_eq!(LanguageChoice::English.resolve(system), Language::English);
            assert_eq!(LanguageChoice::Russian.resolve(system), Language::Russian);
        }
    }

    #[test]
    fn the_system_choice_follows_the_system_and_falls_back_to_english() {
        let system = |name| LanguageChoice::System.resolve(name);

        assert_eq!(system(Some("ru-RU")), Language::Russian);
        assert_eq!(system(Some("ru")), Language::Russian);
        assert_eq!(system(Some("RU_ru.UTF-8")), Language::Russian);
        assert_eq!(system(Some("en-US")), Language::English);
        assert_eq!(system(Some("de-DE")), Language::English);
        assert_eq!(system(Some("rue-UA")), Language::English);
        assert_eq!(system(None), Language::English);
    }
}
