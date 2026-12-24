//! What the installer wrote beside the program: who put it there, for whom, and what the person
//! answered.

use std::path::Path;
use std::{env, fs, io};

use serde::Deserialize;

/// The file, in the folder of the program.
const FILE: &str = "installation.json";

/// Who put the program where it is, and therefore who replaces it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Origin {
    /// Built from the source, or put there by hand.
    #[default]
    #[serde(skip)]
    Source,
    /// The installer of the product.
    Installer,
    /// A package manager, under a name this version need not know.
    #[serde(other)]
    Package,
}

/// Whose program it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Audience {
    /// The one who installed it.
    #[default]
    Person,
    Everyone,
}

/// The default is a build from the source, which looks for nothing by itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct Installation {
    pub origin: Origin,
    #[serde(default)]
    pub audience: Audience,
    /// Whether the person let Cronus look for new versions when it was installed.
    #[serde(default)]
    pub look_for_versions: bool,
}

impl Installation {
    /// That of the running program.
    pub fn running() -> Self {
        match env::current_exe() {
            Ok(program) => program.parent().map(Self::of).unwrap_or_default(),
            Err(error) => {
                tracing::warn!(%error, "the folder of the program is not known");
                Self::default()
            }
        }
    }

    /// That of the program in this folder.
    pub fn of(folder: &Path) -> Self {
        let text = match fs::read_to_string(folder.join(FILE)) {
            Ok(text) => text,
            Err(error) => {
                if error.kind() != io::ErrorKind::NotFound {
                    tracing::warn!(%error, "what the installer wrote cannot be read");
                }
                return Self::default();
            }
        };
        serde_json::from_str(&text).unwrap_or_else(|error| {
            tracing::warn!(%error, "what the installer wrote is damaged");
            Self::default()
        })
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::{Audience, FILE, Installation, Origin};

    fn read(name: &str, text: Option<&str>) -> Installation {
        let folder =
            std::env::temp_dir().join(format!("cronus-installation-{}-{name}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        if let Some(text) = text {
            fs::write(folder.join(FILE), text).unwrap();
        }
        let installation = Installation::of(&folder);
        fs::remove_dir_all(&folder).unwrap();
        installation
    }

    #[test]
    fn what_the_installer_wrote_is_read() {
        let everyone = r#"{"version": 1, "origin": "installer", "audience": "everyone", "look_for_versions": true}"#;
        assert_eq!(
            read("everyone", Some(everyone)),
            Installation {
                origin: Origin::Installer,
                audience: Audience::Everyone,
                look_for_versions: true,
            }
        );
        let person = r#"{"origin": "installer", "audience": "person", "look_for_versions": false}"#;
        assert_eq!(
            read("person", Some(person)),
            Installation {
                origin: Origin::Installer,
                ..Installation::default()
            }
        );
    }

    #[test]
    fn a_package_brings_a_name_of_its_own() {
        let package = read("package", Some(r#"{"origin": "winget"}"#));

        assert_eq!(package.origin, Origin::Package);
        assert!(!package.look_for_versions);
    }

    #[test]
    fn a_missing_or_damaged_file_is_a_build_from_the_source_that_does_not_look() {
        for (name, text) in [
            ("missing", None),
            ("empty", Some("")),
            (
                "cut",
                Some(r#"{"origin": "installer", "look_for_versions": tr"#),
            ),
            ("nobody", Some(r#"{"look_for_versions": true}"#)),
            (
                "unclear",
                Some(r#"{"origin": "installer", "look_for_versions": "yes"}"#),
            ),
        ] {
            assert_eq!(read(name, text), Installation::default(), "{name}");
        }
    }
}
