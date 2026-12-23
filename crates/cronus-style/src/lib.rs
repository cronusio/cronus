//! A style table for a native interface: how large its parts are and how far apart they stand,
//! written by hand in RON and read into plain numbers. The crate draws nothing and knows no
//! library that does; the program puts the numbers on its own elements.
//!
//! ```ron
//! (
//!     // Named values, used below as "$name".
//!     values: (space: 8, column: 200),
//!     tabs: (
//!         // One number is for every side, two are top and bottom, then left and right, four go
//!         // clockwise from the top.
//!         strip: (padding: [0, "$space"]),
//!         tab: (height: 32, padding_left: "$space"),
//!         // A variant says only what differs.
//!         vertical: (strip: (width: "$column")),
//!     ),
//! )
//! ```
//!
//! The program says which parts and variants it has, so a slip of the pen is told with its line
//! instead of doing nothing.

mod part;
mod read;

use std::collections::BTreeMap;
use std::{error, fmt};

pub use part::{PartStyle, Sides};

/// The parts and the variants a program has. Each is written with the blocks it stands in, joined
/// by dots.
#[derive(Clone, Copy, Debug)]
pub struct Names {
    /// The parts that take properties, such as `tabs.strip`. The blocks around them need no names
    /// of their own.
    pub parts: &'static [&'static str],
    /// The variants, each inside the block it varies, such as `tabs.vertical`.
    pub variants: &'static [&'static str],
}

/// A table that was read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sheet {
    values: BTreeMap<String, f32>,
    parts: BTreeMap<String, Written>,
}

/// What a table says of one part.
#[derive(Clone, Debug, Default, PartialEq)]
struct Written {
    always: PartStyle,
    variants: BTreeMap<String, PartStyle>,
}

impl Sheet {
    /// Reads the text of a table for a program with these names.
    pub fn read(text: &str, names: Names) -> Result<Self, Error> {
        read::sheet(text, names)
    }

    /// What the table says of the part at `path`, with what each of the variants says instead laid
    /// over it in their order. A part the table does not mention has no property set.
    pub fn part(&self, path: &str, variants: &[&str]) -> PartStyle {
        let Some(written) = self.parts.get(path) else {
            return PartStyle::default();
        };
        variants
            .iter()
            .filter_map(|variant| written.variants.get(*variant))
            .fold(written.always, PartStyle::varied)
    }

    /// The named values, by their names.
    pub fn values(&self) -> impl Iterator<Item = (&str, f32)> {
        self.values
            .iter()
            .map(|(name, value)| (name.as_str(), *value))
    }
}

/// What is wrong with a table, and where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    /// The line, the first one being 1.
    pub line: usize,
    /// The character in that line, the first one being 1.
    pub column: usize,
    pub reason: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}: {}", self.line, self.column, self.reason)
    }
}

impl error::Error for Error {}
