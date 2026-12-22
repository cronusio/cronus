//! The dialog of the system that chooses folders. That of GPUI cannot be told where to start, so
//! this one is asked for beside it.

use std::path::PathBuf;

use gpui::{App, Window};

use crate::language::{Text, text};

/// Asks for folders, one or several, starting at `start`; without it the system starts where the
/// person was last. Nothing comes back when they leave the dialog.
#[cfg(not(test))]
pub(crate) fn ask(
    title: Text,
    start: Option<PathBuf>,
    several: bool,
    window: &Window,
    cx: &App,
) -> impl Future<Output = Vec<PathBuf>> + use<> {
    let mut dialog = rfd::AsyncFileDialog::new()
        .set_title(text(cx, title))
        .set_parent(window);
    if let Some(start) = start {
        dialog = dialog.set_directory(start);
    }
    async move {
        let folders = if several {
            dialog.pick_folders().await.unwrap_or_default()
        } else {
            dialog.pick_folder().await.into_iter().collect()
        };
        folders
            .into_iter()
            .map(|folder| folder.path().to_path_buf())
            .collect()
    }
}

/// Where the dialog was last told to start.
#[cfg(test)]
pub(crate) struct Started(pub(crate) Option<PathBuf>);

#[cfg(test)]
impl gpui::Global for Started {}

/// A test answers through the dialog of GPUI, which it can.
#[cfg(test)]
pub(crate) fn ask(
    title: Text,
    start: Option<PathBuf>,
    several: bool,
    _: &Window,
    cx: &mut App,
) -> impl Future<Output = Vec<PathBuf>> + use<> {
    cx.set_global(Started(start));
    let asked = cx.prompt_for_paths(gpui::PathPromptOptions {
        files: false,
        directories: true,
        multiple: several,
        prompt: Some(text(cx, title).into()),
    });
    async move {
        match asked.await {
            Ok(Ok(Some(folders))) => folders,
            _ => Vec::new(),
        }
    }
}
