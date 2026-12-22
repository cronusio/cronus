//! What the search of the settings of a project finds: the sections of their page, by name in
//! either language.

use cronus_commands::{Change, Declaration, Reach, Registry, Takes, Title};
use gpui::{Action, SharedString};

use crate::language::{Language, Text};

/// Asks to go to what the search of the settings of a project found. Like the commands, one action
/// stands for every place.
#[derive(Clone, Debug, PartialEq, Action)]
#[action(namespace = cronus, no_json)]
pub(crate) struct GoToProjectSection {
    pub(crate) name: SharedString,
}

impl GoToProjectSection {
    pub(crate) fn new(section: ProjectSection) -> Self {
        Self {
            name: section.id().into(),
        }
    }
}

/// A section of the settings of a project.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ProjectSection {
    General,
}

impl ProjectSection {
    /// Every section, in the order the panel shows them.
    pub(crate) const ALL: [Self; 1] = [Self::General];

    /// What the search calls the section.
    pub(crate) fn id(self) -> &'static str {
        match self {
            Self::General => "section.general",
        }
    }

    /// What the name of the section says.
    pub(crate) fn name(self) -> Text {
        match self {
            Self::General => Text::General,
        }
    }

    fn declaration(self) -> Declaration<'static> {
        let title = self.name();
        Declaration {
            name: self.id(),
            title: Title {
                english: title.in_language(Language::English),
                russian: title.in_language(Language::Russian),
            },
            words: &[],
            takes: Takes::Nothing,
            change: Change::View,
            reach: Reach::Device,
            keys: None,
        }
    }
}

/// The list the search looks in. Each entry holds where it leads.
pub(crate) fn index() -> Registry<ProjectSection> {
    let mut index = Registry::default();
    let set = ProjectSection::ALL
        .into_iter()
        .map(|section| (section.declaration(), section));
    if let Err(refusal) = index.register("project-settings", set) {
        tracing::warn!(%refusal, "the list of the search of the settings of a project was refused");
    }
    index
}

#[cfg(test)]
mod tests {
    use cronus_commands::Shown;

    use super::{ProjectSection, index};

    fn found(text: &str, shown: Shown) -> Vec<&'static str> {
        index()
            .find(text, shown)
            .into_iter()
            .map(|found| found.command.handler().id())
            .collect()
    }

    #[test]
    fn every_section_is_in_the_list_once() {
        assert_eq!(index().iter().count(), ProjectSection::ALL.len());
    }

    #[test]
    fn a_section_is_found_by_its_name_in_either_language() {
        assert_eq!(found("gen", Shown::English), ["section.general"]);
        assert_eq!(found("основ", Shown::Russian), ["section.general"]);
        assert!(found("zzzz", Shown::English).is_empty());
    }
}
