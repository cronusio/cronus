//! What the person can ask of Cronus, as one list.
//!
//! A command is declared once, with its name, its title in every language, its keys, what it has to
//! be told, what it changes and what it does. The menu, the keyboard, the palette and the command
//! line read the list, and nothing about a command is written down a second time. The list knows no
//! interface: the program that owns it chooses what a handler is.

mod declaration;
mod find;
mod keys;
mod name;
mod registry;

pub use declaration::{Change, Declaration, Reach, Takes, Title, Value};
pub use find::{Found, Shown};
pub use keys::Keys;
pub use name::CommandName;
pub use registry::{Command, DroppedKeys, Refusal, Registry};
