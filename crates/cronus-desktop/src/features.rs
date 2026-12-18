//! What the side panel of a workspace leads to. Nothing stands behind these yet: they show how the
//! panel looks and is used.

use crate::language::Text;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Feature {
    #[default]
    Dashboard,
    Chat,
    Kanban,
    Schedule,
}

impl Feature {
    /// Every feature, in the order of the panel.
    pub(crate) const ALL: [Self; 4] = [Self::Dashboard, Self::Chat, Self::Kanban, Self::Schedule];

    pub(crate) fn name(self) -> Text {
        match self {
            Self::Dashboard => Text::FeatureDashboard,
            Self::Chat => Text::FeatureChat,
            Self::Kanban => Text::FeatureKanban,
            Self::Schedule => Text::FeatureSchedule,
        }
    }

    /// The symbol before the name, from the icon fonts of Windows.
    pub(crate) fn glyph(self) -> &'static str {
        match self {
            Self::Dashboard => "\u{e8a1}",
            Self::Chat => "\u{e8bd}",
            Self::Kanban => "\u{f0e2}",
            Self::Schedule => "\u{e787}",
        }
    }

    /// What tests find the entry of the panel by.
    pub(crate) fn found_by(self) -> &'static str {
        match self {
            Self::Dashboard => "feature-Dashboard",
            Self::Chat => "feature-Chat",
            Self::Kanban => "feature-Kanban",
            Self::Schedule => "feature-Schedule",
        }
    }
}
