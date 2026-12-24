//! The texts of the interface in each language, and which language is in use.

use cronus_commands::Title;
use gpui::{
    App, BorrowAppContext as _, Global, ParentElement as _, SharedString, Styled as _, div,
};

use crate::kit;
use crate::part::Part as _;

/// A language the interface speaks.
pub(crate) use cronus_commands::Shown as Language;
pub(crate) use cronus_core::LanguageChoice;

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

/// The language in use.
pub(crate) fn in_use(cx: &App) -> Language {
    cx.try_global::<LanguageSetting>()
        .map_or(Language::English, |setting| {
            setting.choice.resolve(setting.system.as_deref())
        })
}

/// The text in the language in use.
pub(crate) fn text(cx: &App, text: Text) -> &'static str {
    text.in_language(in_use(cx))
}

/// The title of a command in the language in use.
pub(crate) fn title<'a>(cx: &App, title: Title<'a>) -> &'a str {
    title.shown(in_use(cx))
}

/// A text as it is drawn. In a debug build a test can find it by what it says.
#[track_caller]
pub(crate) fn shown(text: impl Into<SharedString>) -> gpui::Div {
    let text = text.into();
    let found_by = text.clone();
    div().part(move || format!("text:{found_by}")).child(text)
}

/// As [`shown`], for a name that may not fit its place: it is cut there, and runs along while the
/// pointer is on it.
#[track_caller]
pub(crate) fn fitting(text: impl Into<SharedString>) -> gpui::Div {
    let text = text.into();
    let found_by = text.clone();
    div()
        .part(move || format!("text:{found_by}"))
        .min_w_0()
        .whitespace_nowrap()
        .child(kit::running(text))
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
    NowhereToGo => "Unavailable: there is nowhere to go", "Недоступно: идти некуда";

    // The tabs of the workspaces.
    HomeWorkspace => "Home", "Домашняя";
    FeatureDashboard => "Dashboard", "Дашборд";
    FeatureChat => "Chat", "Чат";
    FeatureKanban => "Kanban", "Канбан";
    FeatureSchedule => "Schedule", "Расписание";
    RunProject => "Run", "Запустить";
    PauseProject => "Pause", "Приостановить";
    StopProject => "Stop", "Остановить";
    ResumeProject => "Resume", "Продолжить";
    BackToProject => "Back to project", "Назад к проекту";
    ProjectRunning => "Running", "Работает";
    ProjectPaused => "Paused", "На паузе";
    ProjectRun => "Project run", "Работа проекта";
    SystemProject => "System project", "Системный проект";
    CloseProject => "Close", "Закрыть";
    ProjectSettings => "Project settings", "Настройки проекта";
    CopyPath => "Copy path", "Скопировать путь";
    ProjectActions => "Actions of", "Действия проекта";
    AddProject => "Add project", "Добавить проект";
    OpenProjectPrompt => "Open project", "Открыть проект";

    // The dialog that creates a project.
    CreateProject => "Create project", "Создать проект";
    NewProjectName => "Name", "Название";
    NewProjectFolder => "Where", "Где создать";
    ChooseFolder => "Choose folder...", "Выбрать папку...";
    ChooseFolderPrompt => "Choose folder", "Выбор папки";
    Create => "Create", "Создать";
    Cancel => "Cancel", "Отмена";
    ProjectWillBeAt => "A folder will be created:", "Будет создана папка:";
    ProjectNeedsName => "Type a name. The folder of the project gets the same one.", "Введите название. Так же будет называться папка проекта.";
    ProjectNeedsFolder => "Choose a folder to create the project in.", "Выберите папку, в которой создать проект.";
    ProjectNameSign => "A name cannot hold any of these signs: < > : \" / \\ | ? *", "В названии не может быть знаков < > : \" / \\ | ? *";
    ProjectNameDot => "A name cannot end with a dot.", "Название не может заканчиваться точкой.";
    ProjectNameDevice => "Windows keeps this name for itself. Choose another one.", "Это имя Windows оставляет за собой. Выберите другое.";
    ProjectNameLong => "This name is too long.", "Это название слишком длинное.";
    ProjectNameTaken => "This name is already taken in the folder. If the project is there, open it.", "В этой папке такое имя уже занято. Если проект уже есть, откройте его.";
    ProjectNotCreated => "The folder could not be created. Check that this place can be written to.", "Не удалось создать папку. Проверьте, что в это место можно записывать.";

    // The tabs again.
    ProjectPicture => "Picture", "Картинка";
    ProjectPictureNote => "Shown on the tab of the project and in the head of its side panel. Without one you choose, the icon or the logo in the folder of the project is taken. The folder is not touched.", "Показывается на табе проекта и в шапке его боковой панели. Если свою не выбрать, берётся значок или логотип из папки проекта. Сама папка не затрагивается.";
    PictureFromFolder => "From the folder of the project:", "Из папки проекта:";
    ProjectName => "Name on the tab", "Название на табе";
    ProjectNameNote => "Shown on the tab of the project and in the head of its side panel, and only there. The project and its folder keep their names.", "Показывается на табе проекта и в шапке его боковой панели, и только там. Проект и его папка сохраняют свои имена.";
    ProjectNameField => "Name of the project on its tab", "Название проекта на табе";
    ResetTo => "Reset to:", "Вернуть:";
    ResetName => "Use the name of the folder", "Вернуть имя папки";
    ChoosePicture => "Choose picture...", "Выбрать картинку...";
    ChoosePicturePrompt => "Choose", "Выбрать";
    RemovePicture => "Remove picture", "Убрать картинку";
    PictureNotRead => "The picture could not be read", "Не удалось прочитать картинку";
    PictureNotReadDetail => "Choose an image file: PNG, JPEG, GIF, WebP, BMP, ICO or SVG. Nothing was changed.", "Выберите файл с изображением: PNG, JPEG, GIF, WebP, BMP, ICO или SVG. Ничего не изменилось.";
    PictureNotKept => "The picture could not be kept", "Не удалось сохранить картинку";
    PictureNotKeptDetail => "Cronus could not write its copy of the picture. Nothing was changed.", "Cronus не смог записать свою копию картинки. Ничего не изменилось.";
    Understood => "OK", "OK";

    // The chat.
    ChatBegin => "Start a conversation", "Начните разговор";
    ChatField => "Message", "Сообщение";
    ChatHint => "Write a message", "Напишите сообщение";
    Send => "Send", "Отправить";
    ChatAlone => "No assistant is connected yet: messages stay in this window until it is closed.", "ИИ пока не подключён: сообщения остаются в этом окне, пока оно открыто.";

    // The groups of the main menu.
    File => "File", "Файл";
    Edit => "Edit", "Правка";
    View => "View", "Вид";
    Window => "Window", "Окно";
    Help => "Help", "Справка";

    // Their entries for features that are not built yet; the others have the title of their command.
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
    GettingStarted => "Getting Started", "С чего начать";
    About => "About Cronus", "О программе Cronus";

    // The command palette.
    CommandPalette => "Command palette", "Палитра команд";
    TypeCommand => "Type a command", "Введите команду";
    InForce => "in use", "используется";
    NothingFound => "Nothing found", "Ничего не найдено";
    Search => "Search", "Поиск";
    SearchProject => "Search project", "Поиск по проекту";
    TypeProject => "Type what to find in the project", "Введите, что найти в проекте";

    // The settings: the side panel.
    BackToApp => "Back to app", "Назад в приложение";
    SearchSettings => "Search settings", "Поиск настроек";
    SearchProjectSettings => "Search project settings", "Поиск настроек проекта";
    TypeSetting => "Type a setting", "Введите настройку";
    GroupAgents => "AGENTS", "АГЕНТЫ";
    GroupSetUp => "SET UP", "НАСТРОЙКА";
    GroupWorkflows => "WORKFLOWS", "РАБОЧИЕ ПРОЦЕССЫ";
    GroupInterface => "INTERFACE", "ИНТЕРФЕЙС";
    Onboarding => "Onboarding checklist", "Первые шаги";
    AgentRoster => "Agent roster", "Список агентов";
    Providers => "Providers / ACP", "Провайдеры / ACP";
    Orchestration => "Orchestration", "Оркестрация";
    ComputerUse => "Computer use", "Управление компьютером";
    Voice => "Voice", "Голос";
    General => "General", "Основные";
    Integrations => "Integrations", "Интеграции";
    ProcessMonitor => "Process monitor", "Монитор процессов";
    SourceControl => "Git & source control", "Git и контроль версий";
    TaskSources => "Task sources", "Источники задач";
    Terminal => "Terminal", "Терминал";
    QuickCommands => "Quick commands", "Быстрые команды";
    Scheduler => "Scheduler", "Планировщик";
    Appearance => "Appearance", "Внешний вид";
    InputEditing => "Input & editing", "Ввод и редактирование";
    Notifications => "Notifications", "Уведомления";

    // Their pages.
    GeneralAbout => "Settings of the whole application.", "Настройки всего приложения.";
    NotBuilt => "This section is not built yet.", "Этот раздел пока не сделан.";
    AppearanceAbout => "How the application looks.", "Как выглядит приложение.";
    ColorScheme => "Color scheme", "Цветовая схема";
    SchemeFollows => "System follows the appearance of Windows.", "«Системная» — как в Windows.";
    Themes => "Themes", "Темы";
    ProjectTabs => "Project tabs", "Вкладки проектов";
    TabsPlace => "Where the tabs stand", "Где стоят вкладки";
    TabsAbout => "At a side they stand one under another.", "Сбоку они стоят одна под другой.";
    TabsTop => "Top", "Сверху";
    TabsBottom => "Bottom", "Снизу";
    TabsLeft => "Left", "Слева";
    TabsRight => "Right", "Справа";
    ProjectPanel => "Project panel", "Панель проекта";
    PanelSide => "Where the panel stands", "Где стоит панель";
    PanelAbout => "The panel with the features of a project, at its left or right edge.", "Панель с возможностями проекта — у левого или у правого края.";
    PanelLeft => "Left", "Слева";
    PanelRight => "Right", "Справа";
    AllProjects => "All projects", "Все проекты";
    ThemesAbout => "Each theme has a dark and a light variant.", "У каждой темы есть тёмный и светлый вариант.";
    ShowInFolder => "Show in folder", "Показать в папке";
    FolderNotFound => "Folder not found", "Папка не найдена";
    Language => "Language", "Язык";
    InterfaceLanguage => "Interface language", "Язык интерфейса";
    SystemFollows => "System follows the language of Windows.", "«Системный» — как в Windows.";
    ProjectsFolder => "Projects folder", "Папка проектов";
    ProjectsFolderNote => "New projects are offered to be created here, and choosing a project to open starts here. If the folder is missing, it appears with the first project.", "Здесь предлагается создать новый проект, и отсюда начинается выбор проекта, который нужно открыть. Если папки ещё нет, она появится вместе с первым проектом.";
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
    ReleasesRefused => "The list of versions is not signed by Cronus and was not used", "Список версий не подписан Cronus, поэтому он не использован";
    LeftVersion => "is the newest one, and you went back from it", "самая новая, но вы от неё вернулись";
    Update => "Update", "Обновить";
    RestartAndUpdate => "Restart and update", "Перезапустить и обновить";
    Downloading => "Downloading", "Загружается";
    Downloaded => "is downloaded", "загружена";
    InstallerStarts => "The installer is starting...", "Запускаю установщик...";
    DownloadRefused => "The downloaded file is not the one Cronus published. It was deleted", "Загруженный файл — не тот, что выпустил Cronus. Он удалён";
    DownloadLost => "The download broke off", "Загрузка прервалась";
    DownloadNotKept => "The installer could not be saved on this computer or read from it", "Установщик не удалось сохранить на этом компьютере или прочитать";
    NoInstaller => "It has no installer for this computer", "Для этого компьютера в ней нет установщика";
    NotInstalled => "The installer did not start. Nothing was changed", "Установщик не запустился. Ничего не изменено";
    NotReplaced => "could not be installed. Cronus runs as before", "не установилась. Cronus работает как раньше";
    HeldUp => "was not installed: Cronus is open somewhere else, in a window or a terminal. Close it and try again", "не установлена: Cronus открыт где-то ещё, в окне или в терминале. Закройте его и попробуйте снова";
    BuiltFromSource => "This copy is built from the source. Update the source and build it again.", "Эта копия собрана из исходников. Обновите их и соберите её заново.";
    FromPackage => "This copy is updated by the package manager that installed it.", "Эту копию обновляет менеджер пакетов, который её установил.";
    // The card of the updates in the settings.
    PreviousVersion => "Previous version", "Прежняя версия";
    GoBack => "Go back", "Вернуться";
    Updates => "Updates", "Обновления";
    LookForVersions => "Look for new versions", "Искать новые версии";
    LookForVersionsNote => "Once a day at most, while Cronus is open. The request says nothing about you, your files or this computer.", "Не чаще раза в день, пока Cronus открыт. В запросе нет сведений о вас, ваших файлах и этом компьютере.";
    SwitchedOn => "on", "включено";
    SwitchedOff => "off", "выключено";
}

#[cfg(test)]
mod tests {
    use cronus_commands::Title;
    use gpui::TestAppContext;

    use super::{Language, LanguageChoice, Text, choose, title};

    #[test]
    fn every_text_is_there_in_each_language() {
        for &text in Text::ALL {
            for language in [Language::English, Language::Russian] {
                assert!(!text.in_language(language).is_empty(), "{text:?}");
            }
        }
    }

    #[gpui::test]
    fn a_command_has_its_title_in_the_language_in_use(cx: &mut TestAppContext) {
        let exit = Title {
            english: "Exit",
            russian: "Выход",
        };
        cx.update(|cx| {
            for (choice, expected) in [
                (LanguageChoice::English, "Exit"),
                (LanguageChoice::Russian, "Выход"),
            ] {
                choose(cx, choice);
                assert_eq!(title(cx, exit), expected);
            }
        });
    }
}
