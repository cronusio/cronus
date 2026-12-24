//! What Cronus knows without a window: what can be chosen, the commands that its programs offer the
//! same way, and what is kept on the device. The window and the command line are bindings over it.

mod choices;
pub mod folders;
pub mod kept_choices;
pub mod kept_file;
pub mod kept_projects;
mod offers;
pub mod places;

pub use choices::{ColorScheme, LanguageChoice, Theme};
pub use offers::*;
