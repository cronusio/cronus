//! What a command says about itself.

/// Everything a command declares besides what it does. No field has a default, so that a declaration
/// that forgets one does not compile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Declaration<'a> {
    /// What it acts on and what it does, as in `settings.open`.
    pub name: &'a str,
    pub title: Title<'a>,
    /// What else the person may call it, in any language; often nothing.
    pub words: &'a [&'a str],
    pub takes: Takes<'a>,
    pub change: Change,
    pub reach: Reach,
    /// As in `ctrl-shift-p`, the key named as on the United States keyboard.
    pub keys: Option<&'a str>,
}

/// What the person reads, in each language of the interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Title<'a> {
    pub english: &'a str,
    pub russian: &'a str,
}

/// What a command has to be told before it can do its work. Who asks for the command without it is
/// asked for it in turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Takes<'a> {
    Nothing,
    /// One of these values, in the order they are offered.
    OneOf(&'a [Value<'a>]),
    /// A folder on the disk.
    Folder,
}

/// One of the values a command can be told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Value<'a> {
    /// What it is asked for by: the same in every language, written like half of the name of a
    /// command.
    pub code: &'a str,
    pub title: Title<'a>,
}

/// The farthest that a command changes, from the least to the most.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Change {
    /// It only tells.
    Nothing,
    /// What the window shows now.
    View,
    /// Something that stays after the command and can be set back.
    Kept,
    /// Something that cannot be taken back, or the end of work that runs.
    Final,
}

/// Whether a command sends anything off the device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    Device,
    Outside,
}

#[cfg(test)]
mod tests {
    use super::Change;

    #[test]
    fn changes_are_ordered_from_the_least_to_the_most() {
        assert!(Change::Nothing < Change::View);
        assert!(Change::View < Change::Kept);
        assert!(Change::Kept < Change::Final);
    }
}
