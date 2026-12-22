//! The folder a person keeps their projects in: a new one is offered there, and choosing one to open
//! starts there.

use std::path::PathBuf;

use gpui::{App, Global};

/// What the folder is called in that of the person until they choose another.
const NAME: &str = "Projects";

/// The folder the person chose.
#[derive(Default)]
struct Chosen(Option<PathBuf>);

impl Global for Chosen {}

/// The folder the person chose, if they did.
pub(crate) fn chosen(cx: &App) -> Option<PathBuf> {
    cx.try_global::<Chosen>()?.0.clone()
}

pub(crate) fn set_chosen(cx: &mut App, folder: Option<PathBuf>) {
    cx.set_global(Chosen(folder));
}

/// The folder in force: the chosen one, or `Projects` in that of the person. It may not be there
/// yet. A system that names no folder of the person gives an empty path.
pub(crate) fn current(cx: &App) -> PathBuf {
    chosen(cx).unwrap_or_else(first)
}

/// The folder in force until the person chooses one.
pub(crate) fn first() -> PathBuf {
    std::env::home_dir()
        .map(|home| home.join(NAME))
        .unwrap_or_default()
}

/// Where choosing a project starts: the folder in force, once it is there.
pub(crate) fn start(cx: &App) -> Option<PathBuf> {
    Some(current(cx)).filter(|folder| folder.is_dir())
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::{chosen, current, set_chosen, start};

    #[gpui::test]
    fn the_chosen_folder_is_in_force_and_starts_the_choice_once_it_is_there(
        cx: &mut TestAppContext,
    ) {
        cx.update(|cx| {
            let own = current(cx);
            assert_eq!(chosen(cx), None);
            assert!(own.is_absolute() && own.ends_with("Projects"), "{own:?}");

            let there = std::env::temp_dir();
            set_chosen(cx, Some(there.clone()));
            assert_eq!(current(cx), there);
            assert_eq!(start(cx), Some(there.clone()));

            set_chosen(cx, Some(there.join("cronus-is-not-there")));
            assert_eq!(current(cx), there.join("cronus-is-not-there"));
            assert_eq!(start(cx), None);

            set_chosen(cx, None);
            assert_eq!(current(cx), own);
        });
    }
}
