//! What the commands do from the command line.

use std::path::{Path, PathBuf};

use cronus_commands::Title;
use cronus_core::kept_choices::Choices;
use cronus_core::kept_projects::{self, Kept};
use cronus_core::{
    COLOR_SCHEME_CHOOSE, ColorScheme, LANGUAGE_CHOOSE, LanguageChoice, PROJECT_ADD, PROJECT_CLOSE,
    PROJECT_LIST, THEME_CHOOSE, Theme, folders, kept_file,
};

use crate::answer::{Answer, say};
use crate::line::{Asked, CarryOut, Handler};

/// What the command of this name does here.
pub(crate) fn handler(name: &str) -> Handler {
    let handlers: [(&str, CarryOut); 6] = [
        (PROJECT_ADD.name, add_project),
        (PROJECT_LIST.name, list_projects),
        (PROJECT_CLOSE.name, close_project),
        (THEME_CHOOSE.name, choose_theme),
        (COLOR_SCHEME_CHOOSE.name, choose_color_scheme),
        (LANGUAGE_CHOOSE.name, choose_language),
    ];
    handlers
        .into_iter()
        .find_map(|(here, handler)| (here == name).then_some(handler))
}

fn choose_theme(asked: &Asked) -> Answer {
    choose(
        asked,
        Theme::from_code,
        |choices| &mut choices.theme,
        |theme| Title {
            english: theme.name(),
            russian: theme.name(),
        },
    )
}

fn choose_color_scheme(asked: &Asked) -> Answer {
    choose(
        asked,
        ColorScheme::from_code,
        |choices| &mut choices.color_scheme,
        ColorScheme::title,
    )
}

fn choose_language(asked: &Asked) -> Answer {
    choose(
        asked,
        LanguageChoice::from_code,
        |choices| &mut choices.language,
        LanguageChoice::title,
    )
}

/// Keeps one of the choices of the person.
fn choose<T: Copy + PartialEq>(
    asked: &Asked,
    from_code: fn(&str) -> Option<T>,
    place: fn(&mut Choices) -> &mut T,
    title: fn(T) -> Title<'static>,
) -> Answer {
    // The line was read against the values the command declares.
    let Some(value) = asked.told.to_str().and_then(from_code) else {
        return Answer::misasked(asked.told.display().to_string());
    };
    let Some(path) = asked.places.settings.as_deref() else {
        return no_place(asked);
    };
    let changed = kept_file::alone(path, || {
        // A damaged file is left for the person to look at, not written over.
        let mut stored = match kept_file::look(path) {
            Ok(stored) => stored.unwrap_or_default(),
            Err(error) => return Err(unreadable(asked, path, &error)),
        };
        let mut choices = Choices::of(&stored);
        if *place(&mut choices) == value {
            return Ok(false);
        }
        *place(&mut choices) = value;
        choices.put_into(&mut stored);
        kept_file::write(path, stored)
            .map(|()| true)
            .map_err(|error| unwritten(asked, path, &error))
    });
    let title = title(value).shown(asked.shown);
    match changed {
        Ok(true) => {
            let now = say(asked.shown, "Now in use:", "Теперь используется:");
            Answer::done(format!("{now} {title}"))
        }
        Ok(false) => {
            let already = say(asked.shown, "Already in use:", "Уже используется:");
            Answer::done(format!("{already} {title}"))
        }
        Err(answer) => answer,
    }
}

fn list_projects(asked: &Asked) -> Answer {
    let Some(path) = asked.places.projects.as_deref() else {
        return no_place(asked);
    };
    match kept_projects::look(path) {
        Ok(kept) => {
            let open = kept.unwrap_or_default().open;
            if open.is_empty() {
                let none = "No project is open";
                return Answer::done(say(asked.shown, none, "Открытых проектов нет"));
            }
            let lines: Vec<_> = open
                .iter()
                .map(|folder| folder.display().to_string())
                .collect();
            Answer::told(lines.join("\n"))
        }
        Err(error) => unreadable(asked, path, &error),
    }
}

fn add_project(asked: &Asked) -> Answer {
    let folder = match folders::whole(Path::new(asked.told)) {
        Ok(folder) if folder.is_dir() => folder,
        _ => {
            let no = say(asked.shown, "There is no folder", "Нет папки");
            return Answer::failed(format!("{no} {}", asked.told.display()));
        }
    };
    change_projects(asked, |kept| {
        if let Some(open) = place_of(kept, &folder).and_then(|at| kept.open.get(at)) {
            let already = say(asked.shown, "Already open:", "Уже открыт:");
            return Err(Answer::done(format!("{already} {}", open.display())));
        }
        let opened = say(asked.shown, "Opened:", "Открыт:");
        let note = format!("{opened} {}", folder.display());
        kept.open.push(folder.clone());
        kept.shown = Some(folder.clone());
        Ok(note)
    })
}

fn close_project(asked: &Asked) -> Answer {
    // A folder that is gone can still be closed.
    let folder =
        folders::whole(Path::new(asked.told)).unwrap_or_else(|_| PathBuf::from(asked.told));
    change_projects(asked, |kept| {
        let Some(at) = place_of(kept, &folder) else {
            let not_open = say(asked.shown, "Not open:", "Не открыт:");
            return Err(Answer::failed(format!("{not_open} {}", folder.display())));
        };
        let closed = kept.open.remove(at);
        if kept.shown.as_ref() == Some(&closed) {
            // The neighbour takes its place, as in the window.
            kept.shown = kept.open.get(at).or(kept.open.last()).cloned();
        }
        let done = say(
            asked.shown,
            "Closed, the folder stays as it is:",
            "Закрыт, папка остаётся как есть:",
        );
        Ok(format!("{done} {}", closed.display()))
    })
}

fn place_of(kept: &Kept, folder: &Path) -> Option<usize> {
    kept.open
        .iter()
        .position(|open| folders::same(open, folder))
}

/// Changes what is kept of the open projects. An answer in place of a note leaves the file as it is.
fn change_projects(
    asked: &Asked,
    change: impl FnOnce(&mut Kept) -> Result<String, Answer>,
) -> Answer {
    let Some(path) = asked.places.projects.as_deref() else {
        return no_place(asked);
    };
    kept_file::alone(path, || {
        let mut kept = match kept_projects::look(path) {
            Ok(kept) => kept.unwrap_or_default(),
            Err(error) => return unreadable(asked, path, &error),
        };
        match change(&mut kept) {
            Ok(note) => match kept_projects::save(path, &kept) {
                Ok(()) => Answer::done(note),
                Err(error) => unwritten(asked, path, &error),
            },
            Err(answer) => answer,
        }
    })
}

fn no_place(asked: &Asked) -> Answer {
    Answer::failed(say(
        asked.shown,
        "The folder .cronus in the home folder cannot be used",
        "Папкой .cronus в домашней папке нельзя воспользоваться",
    ))
}

fn unreadable(asked: &Asked, path: &Path, error: &kept_file::Unreadable) -> Answer {
    let what = say(
        asked.shown,
        "Nothing was changed, the file cannot be read:",
        "Ничего не изменено, файл не читается:",
    );
    Answer::failed(format!("{what} {}\n{error}", path.display()))
}

fn unwritten(asked: &Asked, path: &Path, error: &std::io::Error) -> Answer {
    let what = say(
        asked.shown,
        "The file cannot be written:",
        "Файл не записывается:",
    );
    Answer::failed(format!("{what} {}\n{error}", path.display()))
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::fs;
    use std::path::{Path, PathBuf};

    use cronus_core::kept_projects::{self, Kept};
    use cronus_core::{OFFERS, folders};

    use super::handler;
    use crate::answer::{Answer, Outcome};
    use crate::line::{Places, answer};

    /// The data and the projects of one test, removed when the test ends.
    struct Place(PathBuf);

    impl Place {
        fn new(name: &str) -> Self {
            let temp = folders::whole(&std::env::temp_dir()).unwrap();
            let path = temp.join(format!("cronus-line-{}-{name}", std::process::id()));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn folder(&self, name: &str) -> PathBuf {
            let folder = self.0.join(name);
            fs::create_dir_all(&folder).unwrap();
            folder
        }

        fn settings(&self) -> PathBuf {
            self.0.join("data").join("settings.json")
        }

        fn projects(&self) -> PathBuf {
            self.0.join("data").join("projects.json")
        }

        fn ask(&self, group: &str, verb: &str, told: Option<&Path>) -> Answer {
            let mut words = vec![OsString::from(group), OsString::from(verb)];
            words.extend(told.map(OsString::from));
            let places = Places {
                settings: Some(self.settings()),
                projects: Some(self.projects()),
            };
            answer(&words, &places, Some("en-US"))
        }

        fn stored(&self) -> serde_json::Value {
            serde_json::from_str(&fs::read_to_string(self.settings()).unwrap()).unwrap()
        }
    }

    impl Drop for Place {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_command_that_takes_a_value_or_a_folder_is_carried_out_here() {
        for offered in OFFERS {
            let is_here = handler(offered.name).is_some();
            let is_told = offered.takes != cronus_commands::Takes::Nothing;
            assert_eq!(is_here, is_told || offered.name == "project.list");
        }
    }

    #[test]
    fn projects_are_opened_listed_and_closed() {
        let place = Place::new("projects");
        let (shop, blog) = (place.folder("Shop"), place.folder("Blog"));
        let none = place.ask("project", "list", None);
        assert_eq!((none.output.as_str(), none.outcome), ("", Outcome::Done));

        for folder in [&shop, &blog] {
            let added = place.ask("project", "add", Some(folder));
            assert_eq!(added.outcome, Outcome::Done);
            assert!(added.notes.starts_with("Opened: "), "{}", added.notes);
        }
        let list = place.ask("project", "list", None);
        assert_eq!(
            list.output,
            format!("{}\n{}\n", shop.display(), blog.display())
        );
        assert_eq!(
            kept_projects::load(&place.projects()).shown,
            Some(blog.clone())
        );

        // The same folder written otherwise is the same project.
        let again = place.ask("project", "add", Some(&blog.join("..").join("Shop")));
        assert!(again.notes.starts_with("Already open: "), "{}", again.notes);

        let closed = place.ask("project", "close", Some(&blog));
        assert_eq!(closed.outcome, Outcome::Done);
        assert!(blog.is_dir());
        let kept = kept_projects::load(&place.projects());
        assert_eq!((kept.open, kept.shown), (vec![shop.clone()], Some(shop)));
        let twice = place.ask("project", "close", Some(&blog));
        assert_eq!(twice.outcome, Outcome::Failed);
    }

    #[test]
    fn what_is_no_folder_is_refused_and_a_folder_that_is_gone_can_be_closed() {
        let place = Place::new("gone");
        let gone = place.0.join("gone");
        let file = place.0.join("file.txt");
        fs::write(&file, "").unwrap();
        for wrong in [&gone, &file] {
            let refused = place.ask("project", "add", Some(wrong));
            assert_eq!(refused.outcome, Outcome::Failed);
        }
        assert!(!place.projects().exists());

        let kept = Kept {
            open: vec![gone.clone()],
            titles: vec![(gone.clone(), "Old".to_owned())],
            ..Kept::default()
        };
        kept_projects::save(&place.projects(), &kept).unwrap();
        let closed = place.ask("project", "close", Some(&gone));
        assert_eq!(closed.outcome, Outcome::Done);
        // Its name stays for when it is opened again.
        let left = kept_projects::load(&place.projects());
        assert_eq!((left.open, left.titles), (Vec::new(), kept.titles));
    }

    #[test]
    fn a_choice_is_kept_and_the_rest_of_the_file_stays() {
        let place = Place::new("choice");
        fs::create_dir_all(place.0.join("data")).unwrap();
        fs::write(
            place.settings(),
            r#"{"version": 1, "language": "en", "accent": "teal", "tabs": {"place": "left", "from": "top"}}"#,
        )
        .unwrap();

        let chosen = place.ask("theme", "choose", Some(Path::new("Nord")));
        assert_eq!(chosen, Answer::done("Now in use: Nord"));
        let again = place.ask("theme", "choose", Some(Path::new("nord")));
        assert_eq!(again, Answer::done("Already in use: Nord"));
        place.ask("color-scheme", "choose", Some(Path::new("dark")));
        // The answer is in the language that was in use when it was asked for.
        let russian = place.ask("language", "choose", Some(Path::new("ru")));
        assert_eq!(russian, Answer::done("Now in use: Русский"));

        assert_eq!(
            place.stored(),
            serde_json::json!({
                "version": 1, "language": "ru", "appearance": "dark", "theme": "nord",
                "accent": "teal", "tabs": { "place": "left", "from": "top" }
            })
        );
    }

    #[test]
    fn a_damaged_file_is_left_as_it_is() {
        let place = Place::new("damaged");
        let shop = place.folder("shop");
        fs::create_dir_all(place.0.join("data")).unwrap();
        for file in [place.settings(), place.projects()] {
            fs::write(file, "{\"theme\": ").unwrap();
        }

        for answer in [
            place.ask("theme", "choose", Some(Path::new("nord"))),
            place.ask("project", "add", Some(&shop)),
            place.ask("project", "list", None),
        ] {
            assert_eq!(answer.outcome, Outcome::Failed);
            assert!(answer.notes.contains("cannot be read"), "{}", answer.notes);
        }
        for file in [place.settings(), place.projects()] {
            assert_eq!(fs::read_to_string(file).unwrap(), "{\"theme\": ");
        }
    }

    #[test]
    fn without_a_place_for_the_data_nothing_is_done() {
        let words = ["project", "list"].map(OsString::from);
        let answer = answer(&words, &Places::default(), Some("en-US"));
        assert_eq!(answer.outcome, Outcome::Failed);
    }
}
