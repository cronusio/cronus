//! What the side panel of a workspace leads to. Only the chat has a page so far, and nobody answers
//! in it yet; the others show how the panel looks and is used.

use gpui::{App, Global};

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
    /// Every feature, in the order the panel starts with.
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

    /// Whether the entry is fastened to its place in the panel, so that the person cannot move it
    /// and no other takes the place.
    pub(crate) fn is_pinned(self) -> bool {
        matches!(self, Self::Dashboard | Self::Chat)
    }

    /// How the kept order names the feature.
    fn code(self) -> &'static str {
        match self {
            Self::Dashboard => "dashboard",
            Self::Chat => "chat",
            Self::Kanban => "kanban",
            Self::Schedule => "schedule",
        }
    }

    fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|feature| feature.code() == code)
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

/// The features in the order of the panel. A pinned one always has the place it has in
/// [`Feature::ALL`]; the others stand in the places between in the order the person gave them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FeatureOrder([Feature; Feature::ALL.len()]);

impl Default for FeatureOrder {
    fn default() -> Self {
        Self::STARTING
    }
}

impl FeatureOrder {
    pub(crate) const STARTING: Self = Self(Feature::ALL);

    pub(crate) fn features(self) -> [Feature; Feature::ALL.len()] {
        self.0
    }

    pub(crate) fn codes(self) -> [&'static str; Feature::ALL.len()] {
        self.0.map(Feature::code)
    }

    /// The order that was kept. A name that is not known or comes twice is passed over, and a
    /// feature that is not named stands after those that are.
    pub(crate) fn from_codes<'a>(codes: impl IntoIterator<Item = &'a str>) -> Self {
        let mut movable = Vec::new();
        for feature in codes
            .into_iter()
            .filter_map(Feature::from_code)
            .chain(Feature::ALL)
        {
            if !feature.is_pinned() && !movable.contains(&feature) {
                movable.push(feature);
            }
        }
        Self::around_the_pinned(movable)
    }

    /// The order after `feature` is let go before the entry that stands at `slot` now, or after the
    /// last one. It is the same order when the feature is pinned or already stands there.
    pub(crate) fn moved(self, feature: Feature, slot: usize) -> Self {
        if feature.is_pinned() {
            return self;
        }
        let is_other = |other: &Feature| !other.is_pinned() && *other != feature;
        let before = self.0.iter().take(slot).filter(|other| is_other(other));
        let place = before.count();
        let mut movable: Vec<_> = self.0.into_iter().filter(is_other).collect();
        movable.insert(place, feature);
        Self::around_the_pinned(movable)
    }

    /// Puts the features that can be moved, in their order, into the places the pinned ones leave.
    fn around_the_pinned(movable: Vec<Feature>) -> Self {
        let mut movable = movable.into_iter();
        Self(Feature::ALL.map(|feature| {
            if feature.is_pinned() {
                feature
            } else {
                movable.next().unwrap_or(feature)
            }
        }))
    }
}

#[derive(Default)]
struct InForce(FeatureOrder);

impl Global for InForce {}

/// The order of the entries of the side panel, one for all workspaces.
pub(crate) fn order(cx: &App) -> FeatureOrder {
    cx.try_global::<InForce>()
        .map(|order| order.0)
        .unwrap_or_default()
}

pub(crate) fn set_order(cx: &mut App, order: FeatureOrder) {
    cx.set_global(InForce(order));
    cx.refresh_windows();
}

#[cfg(test)]
mod tests {
    use super::Feature::{Chat, Dashboard, Kanban, Schedule};
    use super::{Feature, FeatureOrder};

    #[test]
    fn the_features_that_are_not_pinned_change_places() {
        let start = FeatureOrder::default();
        assert_eq!(start.features(), [Dashboard, Chat, Kanban, Schedule]);

        let changed = [Dashboard, Chat, Schedule, Kanban];
        assert_eq!(start.moved(Kanban, 4).features(), changed);
        assert_eq!(start.moved(Schedule, 2).features(), changed);
        assert_eq!(start.moved(Kanban, 4).moved(Kanban, 2), start);
    }

    #[test]
    fn a_feature_let_go_where_it_stands_stays() {
        let start = FeatureOrder::default();
        for (feature, slot) in [(Kanban, 2), (Kanban, 3), (Schedule, 3), (Schedule, 4)] {
            assert_eq!(start.moved(feature, slot), start, "{feature:?} {slot}");
        }
    }

    #[test]
    fn a_pinned_feature_neither_moves_nor_gives_its_place() {
        let start = FeatureOrder::default();
        for feature in [Dashboard, Chat] {
            for slot in 0..=4 {
                assert_eq!(start.moved(feature, slot), start, "{feature:?} {slot}");
            }
        }
        // Before the pinned ones is the first place that is free.
        let changed = start.moved(Schedule, 0).features();
        assert_eq!(changed, [Dashboard, Chat, Schedule, Kanban]);
    }

    #[test]
    fn an_order_is_read_back_and_what_is_wrong_in_it_is_passed_over() {
        let changed = FeatureOrder::default().moved(Kanban, 4);
        assert_eq!(FeatureOrder::from_codes(changed.codes()), changed);

        for codes in [
            &["schedule"][..],
            &["schedule", "schedule", "kanban"],
            &["schedule", "of-a-later-form", "kanban", "chat", "dashboard"],
        ] {
            let read = FeatureOrder::from_codes(codes.iter().copied());
            assert_eq!(read, changed, "{codes:?}");
        }
        assert_eq!(FeatureOrder::from_codes([]), FeatureOrder::default());
        assert_eq!(FeatureOrder::default().features(), Feature::ALL);
    }
}
