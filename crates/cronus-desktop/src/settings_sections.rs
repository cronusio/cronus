//! The sections of the settings and the groups the side panel lists them in.

use crate::language::Text;

/// One page of the settings. Only the general one holds anything yet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Section {
    Onboarding,
    AgentRoster,
    Providers,
    Orchestration,
    ComputerUse,
    Voice,
    #[default]
    General,
    Integrations,
    ProcessMonitor,
    SourceControl,
    TaskSources,
    Terminal,
    QuickCommands,
    Scheduler,
    Appearance,
    InputEditing,
    Notifications,
}

impl Section {
    /// What the section is called in the side panel and at the head of its page.
    pub(crate) fn name(self) -> Text {
        match self {
            Self::Onboarding => Text::Onboarding,
            Self::AgentRoster => Text::AgentRoster,
            Self::Providers => Text::Providers,
            Self::Orchestration => Text::Orchestration,
            Self::ComputerUse => Text::ComputerUse,
            Self::Voice => Text::Voice,
            Self::General => Text::General,
            Self::Integrations => Text::Integrations,
            Self::ProcessMonitor => Text::ProcessMonitor,
            Self::SourceControl => Text::SourceControl,
            Self::TaskSources => Text::TaskSources,
            Self::Terminal => Text::Terminal,
            Self::QuickCommands => Text::QuickCommands,
            Self::Scheduler => Text::Scheduler,
            Self::Appearance => Text::Appearance,
            Self::InputEditing => Text::InputEditing,
            Self::Notifications => Text::Notifications,
        }
    }

    /// What the settings search calls the section.
    pub(crate) fn id(self) -> &'static str {
        match self {
            Self::Onboarding => "section.onboarding",
            Self::AgentRoster => "section.agent-roster",
            Self::Providers => "section.providers",
            Self::Orchestration => "section.orchestration",
            Self::ComputerUse => "section.computer-use",
            Self::Voice => "section.voice",
            Self::General => "section.general",
            Self::Integrations => "section.integrations",
            Self::ProcessMonitor => "section.process-monitor",
            Self::SourceControl => "section.source-control",
            Self::TaskSources => "section.task-sources",
            Self::Terminal => "section.terminal",
            Self::QuickCommands => "section.quick-commands",
            Self::Scheduler => "section.scheduler",
            Self::Appearance => "section.appearance",
            Self::InputEditing => "section.input-editing",
            Self::Notifications => "section.notifications",
        }
    }

    /// The symbol of the section in the Windows icon fonts.
    pub(crate) fn glyph(self) -> &'static str {
        match self {
            Self::Onboarding => "\u{e9d5}",
            Self::AgentRoster => "\u{e716}",
            Self::Providers => "\u{e71b}",
            Self::Orchestration => "\u{f003}",
            Self::ComputerUse => "\u{e7f4}",
            Self::Voice => "\u{e720}",
            Self::General => "\u{e9e9}",
            Self::Integrations => "\u{f0e2}",
            Self::ProcessMonitor => "\u{e9d9}",
            Self::SourceControl => "\u{e943}",
            Self::TaskSources => "\u{e8fd}",
            Self::Terminal => "\u{e756}",
            Self::QuickCommands => "\u{e768}",
            Self::Scheduler => "\u{e823}",
            Self::Appearance => "\u{e790}",
            Self::InputEditing => "\u{e765}",
            Self::Notifications => "\u{ea8f}",
        }
    }
}

/// The groups from the top of the side panel down, each with its heading. The first has none.
pub(crate) const GROUPS: [(Option<Text>, &[Section]); 5] = [
    (None, &[Section::Onboarding]),
    (
        Some(Text::GroupAgents),
        &[
            Section::AgentRoster,
            Section::Providers,
            Section::Orchestration,
            Section::ComputerUse,
            Section::Voice,
        ],
    ),
    (
        Some(Text::GroupSetUp),
        &[
            Section::General,
            Section::Integrations,
            Section::ProcessMonitor,
        ],
    ),
    (
        Some(Text::GroupWorkflows),
        &[
            Section::SourceControl,
            Section::TaskSources,
            Section::Terminal,
            Section::QuickCommands,
            Section::Scheduler,
        ],
    ),
    (
        Some(Text::GroupInterface),
        &[
            Section::Appearance,
            Section::InputEditing,
            Section::Notifications,
        ],
    ),
];

/// Every section in the order the side panel shows them.
pub(crate) fn sections() -> impl Iterator<Item = Section> {
    GROUPS
        .iter()
        .flat_map(|(_, sections)| sections.iter().copied())
}
