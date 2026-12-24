//! The list of releases and what is believed of it: only what the product signed, and of a file only
//! what the list says of it.

use std::collections::BTreeMap;
use std::io::{self, Read, Write};
use std::{error, fmt};

use minisign_verify::{PublicKey, Signature};
use semver::Version;
use serde::Deserialize;
use sha2::{Digest as _, Sha256};

use crate::origin::{RELEASES, TARGET};

/// The part of the releases that holds the files.
const FILES: &str = "download/";

/// Why something that was received is not used.
#[derive(Debug)]
pub enum Refusal {
    /// This program carries no key, so it can believe no list.
    NoKey,
    /// The signature is not one of the product for this text.
    Signature(minisign_verify::Error),
    /// It is signed, and yet it is no list of releases.
    Form(serde_json::Error),
    /// It leads away from the releases of the product.
    Address(String),
    /// A file went on past the length the list says.
    TooLong,
    /// A file ended before it.
    TooShort,
    /// A file of the right length that is not the one of the list.
    Digest,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoKey => f.write_str("this program has no key to check the releases with"),
            Self::Signature(error) => write!(f, "the signature is not right: {error}"),
            Self::Form(error) => write!(f, "the list cannot be read: {error}"),
            Self::Address(address) => write!(f, "{address} is no address of the product"),
            Self::TooLong => f.write_str("the file is longer than the list says"),
            Self::TooShort => f.write_str("the file is shorter than the list says"),
            Self::Digest => f.write_str("the file is not the one of the list"),
        }
    }
}

impl error::Error for Refusal {}

/// Why a file was not received whole.
#[derive(Debug)]
pub enum Interrupted {
    Refused(Refusal),
    /// It could not be read to its end.
    Lost(io::Error),
    /// It could not be written.
    NotKept(io::Error),
}

/// One published version.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Release {
    pub version: Version,
    /// The page that says what is new in it.
    pub notes: String,
    /// Its installer for each target, by the name the compiler has for the target.
    #[serde(default)]
    pub installers: BTreeMap<String, Installer>,
}

impl Release {
    /// The installer for what this program runs on, when there is one.
    pub fn installer(&self) -> Option<&Installer> {
        self.installers.get(TARGET?)
    }
}

/// A file as the signed list describes it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Installer {
    pub address: String,
    pub length: u64,
    /// In lowercase hexadecimal digits.
    pub sha256: String,
}

/// The published versions.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct List {
    pub releases: Vec<Release>,
}

impl List {
    /// Reads the list, once its signature is seen to be right. Not a character of it is read before.
    pub fn signed(text: &[u8], signature: &str, key: &str) -> Result<Self, Refusal> {
        let key = PublicKey::from_base64(key).map_err(Refusal::Signature)?;
        let signature = Signature::decode(signature).map_err(Refusal::Signature)?;
        key.verify(text, &signature, false)
            .map_err(Refusal::Signature)?;

        let list: Self = serde_json::from_slice(text).map_err(Refusal::Form)?;
        for release in &list.releases {
            within(&release.notes, "")?;
            for installer in release.installers.values() {
                within(&installer.address, FILES)?;
            }
        }
        Ok(list)
    }

    /// What the list says of one version.
    pub fn find(&self, version: &Version) -> Option<&Release> {
        self.releases
            .iter()
            .find(|release| release.version == *version)
    }

    /// The highest version that is above the running one. An older list, sent again by somebody,
    /// offers nothing.
    pub fn newer_than(&self, running: &Version) -> Option<&Release> {
        self.releases
            .iter()
            .filter(|release| release.version > *running)
            .max_by(|one, other| one.version.cmp(&other.version))
    }
}

/// Whether an address stays under this part of the releases, however it is written.
fn within(address: &str, part: &str) -> Result<(), Refusal> {
    let refused = || Refusal::Address(address.to_owned());
    let rest = address
        .strip_prefix(RELEASES)
        .and_then(|rest| rest.strip_prefix(part))
        .ok_or_else(refused)?;
    let leaves = rest.split(['/', '\\']).any(|step| step == "..")
        || rest.contains(['%', '?', '#', '@'])
        || !rest.chars().all(|sign| sign.is_ascii_graphic());
    if leaves { Err(refused()) } else { Ok(()) }
}

impl Installer {
    /// Copies the file from `source` and says whether it is the one of the list. It is given up as
    /// soon as it goes on past its length; what was written by then is for the caller to remove.
    pub fn receive(&self, source: impl Read, into: &mut impl Write) -> Result<(), Interrupted> {
        // One byte more than there should be tells a longer file.
        let mut source = source.take(self.length.saturating_add(1));
        let mut digest = Sha256::new();
        let mut received = 0u64;
        let mut piece = vec![0; 64 * 1024];
        loop {
            let read = match source.read(&mut piece) {
                Ok(0) => break,
                Ok(read) => read,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(Interrupted::Lost(error)),
            };
            received += read as u64;
            if received > self.length {
                return Err(Interrupted::Refused(Refusal::TooLong));
            }
            digest.update(&piece[..read]);
            into.write_all(&piece[..read])
                .map_err(Interrupted::NotKept)?;
        }
        if received < self.length {
            return Err(Interrupted::Refused(Refusal::TooShort));
        }
        let digits: String = digest
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        if digits == self.sha256 {
            Ok(())
        } else {
            Err(Interrupted::Refused(Refusal::Digest))
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::io::{self, Read};

    use minisign::{KeyAlgorithm, KeyPair};
    use semver::Version;

    use super::{Installer, Interrupted, List, RELEASES, Refusal};

    /// A key made for one test.
    pub(crate) struct Signer(KeyPair);

    impl Signer {
        pub(crate) fn new() -> Self {
            Self(KeyPair::generate_unencrypted_keypair(KeyAlgorithm::Ed25519).unwrap())
        }

        pub(crate) fn key(&self) -> String {
            self.0.pk.to_base64()
        }

        pub(crate) fn sign(&self, text: &str) -> String {
            minisign::sign(None, &self.0.sk, text.as_bytes(), None, None)
                .unwrap()
                .into_string()
        }
    }

    /// A list of these versions.
    pub(crate) fn list(versions: &[&str]) -> String {
        let releases: Vec<_> = versions
            .iter()
            .map(|version| {
                serde_json::json!({
                    "version": version,
                    "notes": format!("{RELEASES}tag/v{version}"),
                    "installers": { "x86_64-pc-windows-msvc": {
                        "address": format!("{RELEASES}download/v{version}/setup.exe"),
                        "length": 5,
                        "sha256": "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824",
                    }},
                    "later": "not known yet",
                })
            })
            .collect();
        serde_json::json!({ "releases": releases }).to_string()
    }

    fn version(text: &str) -> Version {
        Version::parse(text).unwrap()
    }

    #[test]
    fn a_signed_list_offers_its_highest_version_above_the_running_one() {
        let signer = Signer::new();
        let text = list(&["0.9.0", "0.10.0", "0.2.0"]);

        let list = List::signed(text.as_bytes(), &signer.sign(&text), &signer.key()).unwrap();

        let offered = |running| list.newer_than(&version(running)).map(|one| &one.version);
        assert_eq!(offered("0.1.0"), Some(&version("0.10.0")));
        assert_eq!(offered("0.9.0"), Some(&version("0.10.0")));
        // An older one is never offered as new.
        assert_eq!(offered("0.10.0"), None);
        assert_eq!(offered("1.0.0"), None);
    }

    #[test]
    fn a_list_changed_by_one_character_is_refused() {
        let signer = Signer::new();
        let text = list(&["0.2.0"]);
        let signature = signer.sign(&text);

        for place in 0..text.len() {
            let mut changed = text.clone().into_bytes();
            changed[place] ^= 1;
            let read = List::signed(&changed, &signature, &signer.key());
            assert!(matches!(read, Err(Refusal::Signature(_))), "{place}");
        }
    }

    #[test]
    fn a_list_signed_by_somebody_else_is_refused() {
        let (signer, other) = (Signer::new(), Signer::new());
        let text = list(&["0.2.0"]);

        for signature in [other.sign(&text), String::new(), "not a signature".into()] {
            let read = List::signed(text.as_bytes(), &signature, &signer.key());
            assert!(matches!(read, Err(Refusal::Signature(_))));
        }
    }

    #[test]
    fn a_signed_list_that_leads_elsewhere_is_refused() {
        let signer = Signer::new();
        let good = list(&["0.2.0"]);
        // Written from the address the program was built with: a trial has another one.
        let beside = format!("{}-other/", RELEASES.trim_end_matches('/'));
        let scheme = match RELEASES.strip_prefix("https://") {
            Some(rest) => format!("http://{rest}"),
            None => RELEASES.replacen("http://", "https://", 1),
        };
        let pages = format!("{RELEASES}tag");
        let files = format!("{RELEASES}download");
        for (part, other) in [
            (pages.as_str(), format!("{beside}tag")),
            (&files, "https://example.com/download".into()),
            (&files, format!("{scheme}download")),
            (&files, format!("{beside}download")),
            ("download/v0.2.0", "download/../../../other".into()),
            ("download/v0.2.0", "download/%2e%2e/other".into()),
        ] {
            let text = good.replace(part, &other);
            assert_ne!(text, good, "{other}");
            let read = List::signed(text.as_bytes(), &signer.sign(&text), &signer.key());
            assert!(matches!(read, Err(Refusal::Address(_))), "{other}");
        }
    }

    #[test]
    fn a_signed_text_that_is_no_list_is_refused() {
        let signer = Signer::new();
        for text in ["", "[]", r#"{"releases": [{"version": "nightly"}]}"#] {
            let read = List::signed(text.as_bytes(), &signer.sign(text), &signer.key());
            assert!(matches!(read, Err(Refusal::Form(_))), "{text}");
        }
    }

    /// A source that never ends, and counts what was taken from it.
    struct Endless(u64);

    impl Read for &mut Endless {
        fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
            into.fill(b'a');
            self.0 += into.len() as u64;
            Ok(into.len())
        }
    }

    fn hello() -> Installer {
        let list: List = serde_json::from_str(&list(&["0.2.0"])).unwrap();
        list.releases[0].installers["x86_64-pc-windows-msvc"].clone()
    }

    #[test]
    fn a_file_is_received_when_it_is_the_one_of_the_list() {
        let mut received = Vec::new();

        hello().receive(&b"hello"[..], &mut received).unwrap();

        assert_eq!(received, b"hello");
    }

    #[test]
    fn a_file_that_is_another_one_is_refused() {
        for (file, refused) in [
            (&b"hellp"[..], "another"),
            (&b"hell"[..], "short"),
            (&b"hello!"[..], "long"),
            (&b""[..], "short"),
        ] {
            let Err(Interrupted::Refused(why)) = hello().receive(file, &mut Vec::new()) else {
                panic!("{file:?} was received");
            };
            let is_right = match refused {
                "short" => matches!(why, Refusal::TooShort),
                "long" => matches!(why, Refusal::TooLong),
                _ => matches!(why, Refusal::Digest),
            };
            assert!(is_right, "{file:?}: {why}");
        }
    }

    #[test]
    fn a_file_that_goes_on_is_given_up_and_not_read_to_its_end() {
        let mut source = Endless(0);
        let mut written = Vec::new();

        let end = hello().receive(&mut source, &mut written);

        assert!(matches!(end, Err(Interrupted::Refused(Refusal::TooLong))));
        assert!(source.0 <= 6 && written.len() <= 5);
    }
}
