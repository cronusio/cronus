//! What a line that was typed comes to.

use std::process::ExitCode;

use cronus_commands::{Shown, Title};

/// How it went, as another program reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    Done,
    /// It was understood and could not be done.
    Failed,
    /// It cannot be asked for like this; nothing was tried.
    Misasked,
}

impl From<Outcome> for ExitCode {
    fn from(outcome: Outcome) -> Self {
        Self::from(match outcome {
            Outcome::Done => 0,
            Outcome::Failed => 1,
            Outcome::Misasked => 2,
        })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Answer {
    /// What was asked for, on the standard output.
    pub(crate) output: String,
    /// What there is to say about it besides, on the standard error.
    pub(crate) notes: String,
    pub(crate) outcome: Outcome,
}

impl Answer {
    /// The lines that were asked for.
    pub(crate) fn told(output: impl Into<String>) -> Self {
        Self {
            output: whole_lines(output.into()),
            notes: String::new(),
            outcome: Outcome::Done,
        }
    }

    /// It is done, and there is nothing to give but a word about it.
    pub(crate) fn done(notes: impl Into<String>) -> Self {
        Self::noted(notes, Outcome::Done)
    }

    pub(crate) fn failed(notes: impl Into<String>) -> Self {
        Self::noted(notes, Outcome::Failed)
    }

    pub(crate) fn misasked(notes: impl Into<String>) -> Self {
        Self::noted(notes, Outcome::Misasked)
    }

    fn noted(notes: impl Into<String>, outcome: Outcome) -> Self {
        Self {
            output: String::new(),
            notes: whole_lines(notes.into()),
            outcome,
        }
    }
}

/// The text with its last line ended.
fn whole_lines(mut text: String) -> String {
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text
}

/// The words in the language of the person.
pub(crate) fn say<'a>(shown: Shown, english: &'a str, russian: &'a str) -> &'a str {
    Title { english, russian }.shown(shown)
}
