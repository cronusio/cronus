//! Looking for a newer version than the running one.

use std::error::Error;
use std::io::Read;
use std::sync::Arc;
use std::time::Duration;

use semver::Version;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

use crate::list::{List, Refusal, Release};
use crate::origin::{HTTPS_ONLY, KEY, RELEASES};

/// The part of the releases that holds the files of the newest one.
const NEWEST: &str = "latest/download/";
const LIST: &str = "releases.json";
const SIGNATURE: &str = "releases.json.minisig";
/// More than any list will ever be. What is longer is not read to its end.
const LONGEST: u64 = 1024 * 1024;
/// How long the list may take before it is given up, and how long an installer, which takes as long
/// as it takes, may send nothing.
const PATIENCE: Duration = Duration::from_secs(15);

pub type Failure = Box<dyn Error + Send + Sync>;

/// The list as it was received, not believed yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Received {
    pub list: Vec<u8>,
    pub signature: String,
}

/// Where the releases come from.
pub trait Source {
    /// The newest list, or nothing when none has been published.
    fn newest(&self) -> Result<Option<Received>, Failure>;
    /// A file of a release, by the address the list has for it.
    fn file(&self, address: &str) -> Result<Box<dyn Read>, Failure>;
}

/// A newer version, with what is needed to get it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    pub release: Release,
    /// The running version, when the list names it: the way back needs its installer.
    pub current: Option<Release>,
    /// The list it stands in.
    pub signed: Arc<Received>,
}

/// How looking ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    UpToDate,
    Newer(Offer),
    /// The newest one is this, from which the person went back.
    Left(Version),
    NoRelease,
    /// Something was there that the product did not publish.
    Refused,
    /// The list could not be reached.
    Failed,
}

/// Looks for a version above the running one, and above the one the person `left`. Why it was
/// refused or failed stands in the log.
pub fn look(source: &dyn Source, running: &Version, left: Option<&Version>) -> Outcome {
    look_with(source, KEY, running, left)
}

fn look_with(
    source: &dyn Source,
    key: Option<&str>,
    running: &Version,
    left: Option<&Version>,
) -> Outcome {
    let received = match source.newest() {
        Ok(Some(received)) => received,
        Ok(None) => return Outcome::NoRelease,
        Err(error) => {
            tracing::warn!(%error, "the list of releases could not be reached");
            return Outcome::Failed;
        }
    };
    let list = key
        .ok_or(Refusal::NoKey)
        .and_then(|key| List::signed(&received.list, &received.signature, key));
    match list {
        Ok(list) => match list.newer_than(running) {
            None => Outcome::UpToDate,
            Some(release) if left.is_some_and(|left| release.version <= *left) => {
                Outcome::Left(release.version.clone())
            }
            Some(release) => Outcome::Newer(Offer {
                release: release.clone(),
                current: list.find(running).cloned(),
                signed: Arc::new(received),
            }),
        },
        Err(refusal) => {
            tracing::warn!(%refusal, "the list of releases is not used");
            Outcome::Refused
        }
    }
}

/// The releases of the repository. A request names the program and nothing about the person.
pub struct GitHub;

impl Source for GitHub {
    fn newest(&self) -> Result<Option<Received>, Failure> {
        let agent = agent(Some(PATIENCE));
        let Some(list) = read(&agent, LIST)? else {
            return Ok(None);
        };
        let signature = read(&agent, SIGNATURE)?.ok_or("the list has no signature")?;
        Ok(Some(Received {
            list,
            signature: String::from_utf8(signature)?,
        }))
    }

    fn file(&self, address: &str) -> Result<Box<dyn Read>, Failure> {
        let response = agent(None).get(address).call()?;
        match response.status().as_u16() {
            200 => Ok(Box::new(response.into_body().into_reader())),
            status => Err(format!("the server answered {status}").into()),
        }
    }
}

/// What asks, for as long as `whole` in all. Without it each step has its own time.
fn agent(whole: Option<Duration>) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(whole)
        .timeout_resolve(Some(PATIENCE))
        .timeout_connect(Some(PATIENCE))
        .timeout_recv_response(Some(PATIENCE))
        .timeout_per_read(Some(PATIENCE))
        .https_only(HTTPS_ONLY)
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .user_agent("Cronus")
        .http_status_as_error(false)
        .build()
        .into()
}

/// One file of the newest release, or nothing when it is not there.
fn read(agent: &ureq::Agent, file: &str) -> Result<Option<Vec<u8>>, Failure> {
    let mut response = agent.get(format!("{RELEASES}{NEWEST}{file}")).call()?;
    match response.status().as_u16() {
        200 => Ok(Some(
            response
                .body_mut()
                .with_config()
                .limit(LONGEST)
                .read_to_vec()?,
        )),
        // The answer of a repository that has published no release.
        404 => Ok(None),
        status => Err(format!("the server answered {status}").into()),
    }
}

#[cfg(test)]
mod tests {
    use std::io::Read;

    use semver::Version;

    use super::{Failure, Outcome, Received, Source, look, look_with};
    use crate::list::tests::{Signer, list};

    enum Answer {
        Nothing,
        Failure,
        List(String, String),
    }

    impl Source for Answer {
        fn newest(&self) -> Result<Option<Received>, Failure> {
            match self {
                Self::Nothing => Ok(None),
                Self::Failure => Err("no network".into()),
                Self::List(list, signature) => Ok(Some(Received {
                    list: list.clone().into_bytes(),
                    signature: signature.clone(),
                })),
            }
        }

        fn file(&self, _: &str) -> Result<Box<dyn Read>, Failure> {
            Err("no file".into())
        }
    }

    fn version(text: &str) -> Version {
        Version::parse(text).unwrap()
    }

    #[test]
    fn each_answer_ends_the_looking_in_its_own_way() {
        let signer = Signer::new();
        let key = signer.key();
        let look = |source: &Answer| look_with(source, Some(&key), &version("0.2.0"), None);
        let signed = |versions: &[&str]| {
            let text = list(versions);
            let signature = signer.sign(&text);
            Answer::List(text, signature)
        };

        assert_eq!(look(&Answer::Nothing), Outcome::NoRelease);
        assert_eq!(look(&Answer::Failure), Outcome::Failed);
        assert_eq!(look(&signed(&["0.1.0", "0.2.0"])), Outcome::UpToDate);
        let Outcome::Newer(offer) = look(&signed(&["0.2.0", "0.3.0"])) else {
            panic!("the newer version was not seen");
        };
        assert_eq!(offer.release.version, version("0.3.0"));
        assert_eq!(offer.current.unwrap().version, version("0.2.0"));
        let forged = Answer::List(list(&["9.0.0"]), Signer::new().sign(&list(&["9.0.0"])));
        assert_eq!(look(&forged), Outcome::Refused);
    }

    #[test]
    fn without_a_key_of_the_product_no_list_is_believed() {
        let signer = Signer::new();
        let text = list(&["9.0.0"]);
        let answer = Answer::List(text.clone(), signer.sign(&text));

        let running = version("0.1.0");
        assert_eq!(look_with(&answer, None, &running, None), Outcome::Refused);
        assert_eq!(look(&Answer::Nothing, &running, None), Outcome::NoRelease);
    }

    #[test]
    fn a_version_the_person_left_is_not_offered_until_a_newer_one_is_there() {
        let signer = Signer::new();
        let look = |versions: &[&str]| {
            let text = list(versions);
            let answer = Answer::List(text.clone(), signer.sign(&text));
            let left = version("0.3.0");
            look_with(&answer, Some(&signer.key()), &version("0.2.0"), Some(&left))
        };

        assert_eq!(look(&["0.2.0", "0.3.0"]), Outcome::Left(version("0.3.0")));
        assert_eq!(look(&["0.2.0"]), Outcome::UpToDate);
        let Outcome::Newer(offer) = look(&["0.2.0", "0.3.0", "0.3.1"]) else {
            panic!("the newer version was not seen");
        };
        assert_eq!(offer.release.version, version("0.3.1"));
    }
}
