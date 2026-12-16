//! Looking for a newer release of the product, only when the person asks.

use std::error::Error;
use std::sync::Arc;
use std::time::Duration;

use gpui::{App, Global};
use semver::Version;
use serde_json::Value;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

/// Where the newest published release of the product is read from.
const NEWEST_RELEASE: &str = "https://api.github.com/repos/cronusio/cronus/releases/latest";
/// Only pages under this address are offered to the browser.
const PAGES: &str = "https://github.com/cronusio/cronus/";
/// How long a check may take before it is given up.
const PATIENCE: Duration = Duration::from_secs(15);

type Failure = Box<dyn Error + Send + Sync>;

/// A release as it was published.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Published {
    /// The tag of the release, such as `v0.2.0`.
    pub(crate) tag: String,
    /// The page that says what is new in it.
    pub(crate) page: String,
}

/// What can tell the newest release.
pub(crate) trait ReleaseSource: Send + Sync {
    /// The newest published release, or nothing when none has been published.
    fn newest(&self) -> Result<Option<Published>, Failure>;
}

/// How a check ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    UpToDate,
    Newer { version: String, page: String },
    NoRelease,
    Failed,
}

/// Compares the newest release with the running version. A failure is logged and reported.
pub(crate) fn check(source: &dyn ReleaseSource, running: &str) -> Outcome {
    let published = match source.newest() {
        Ok(Some(published)) => published,
        Ok(None) => return Outcome::NoRelease,
        Err(error) => {
            tracing::warn!(%error, "the newest release could not be read");
            return Outcome::Failed;
        }
    };
    let tag = published.tag.trim_start_matches('v');
    match (Version::parse(tag), Version::parse(running)) {
        (Ok(newest), Ok(running)) if newest > running => Outcome::Newer {
            version: newest.to_string(),
            page: published.page,
        },
        (Ok(_), Ok(_)) => Outcome::UpToDate,
        _ => {
            tracing::warn!("a version number could not be understood");
            Outcome::Failed
        }
    }
}

/// The releases of the repository. A request names the program and nothing about the person.
pub(crate) struct GitHub;

impl ReleaseSource for GitHub {
    fn newest(&self) -> Result<Option<Published>, Failure> {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(PATIENCE))
            .tls_config(
                TlsConfig::builder()
                    .provider(TlsProvider::NativeTls)
                    .root_certs(RootCerts::PlatformVerifier)
                    .build(),
            )
            .user_agent("Cronus")
            .http_status_as_error(false)
            .build()
            .into();
        let mut response = agent
            .get(NEWEST_RELEASE)
            .header("Accept", "application/vnd.github+json")
            .call()?;
        match response.status().as_u16() {
            200 => Ok(Some(published(&response.body_mut().read_to_string()?)?)),
            // The answer of a repository that has published no release.
            404 => Ok(None),
            status => Err(format!("the server answered {status}").into()),
        }
    }
}

/// Reads a release out of the answer of the server.
fn published(answer: &str) -> Result<Published, Failure> {
    let answer: Value = serde_json::from_str(answer)?;
    let field = |name: &str| {
        answer
            .get(name)
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| Failure::from(format!("the answer has no {name}")))
    };
    let page = field("html_url")?;
    if !page.starts_with(PAGES) {
        return Err("the page of the release is not one of the product".into());
    }
    Ok(Published {
        tag: field("tag_name")?,
        page,
    })
}

/// The source the running application asks.
struct Releases(Arc<dyn ReleaseSource>);

impl Global for Releases {}

/// Names the source to ask. Without one a check fails, and nothing is sent anywhere.
pub(crate) fn start(cx: &mut App, source: Arc<dyn ReleaseSource>) {
    cx.set_global(Releases(source));
}

pub(crate) fn source(cx: &App) -> Option<Arc<dyn ReleaseSource>> {
    cx.try_global::<Releases>()
        .map(|releases| Arc::clone(&releases.0))
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::{Failure, Outcome, Published, ReleaseSource, check, published};

    /// A source that answers what a test tells it to and counts how often it is asked.
    pub(crate) struct Answer {
        tag: Option<Result<&'static str, &'static str>>,
        pub(crate) asked: AtomicUsize,
    }

    impl Answer {
        fn of(tag: Option<Result<&'static str, &'static str>>) -> Self {
            Self {
                tag,
                asked: AtomicUsize::new(0),
            }
        }

        pub(crate) fn release(tag: &'static str) -> Self {
            Self::of(Some(Ok(tag)))
        }

        pub(crate) fn none() -> Self {
            Self::of(None)
        }

        pub(crate) fn failure() -> Self {
            Self::of(Some(Err("no network")))
        }
    }

    impl ReleaseSource for Answer {
        fn newest(&self) -> Result<Option<Published>, Failure> {
            self.asked.fetch_add(1, Ordering::SeqCst);
            match self.tag {
                None => Ok(None),
                Some(Ok(tag)) => Ok(Some(Published {
                    tag: tag.into(),
                    page: format!("https://github.com/cronusio/cronus/releases/tag/{tag}"),
                })),
                Some(Err(reason)) => Err(reason.into()),
            }
        }
    }

    #[test]
    fn a_release_is_newer_when_its_number_is_higher() {
        for tag in ["v0.2.0", "0.10.0", "v1.0.0"] {
            let outcome = check(&Answer::release(tag), "0.9.0");
            let newer = tag != "v0.2.0";

            assert_eq!(matches!(outcome, Outcome::Newer { .. }), newer, "{tag}");
        }
        assert_eq!(
            check(&Answer::release("v0.1.0"), "0.1.0"),
            Outcome::UpToDate
        );
        assert_eq!(check(&Answer::none(), "0.1.0"), Outcome::NoRelease);
    }

    #[test]
    fn what_cannot_be_read_is_a_failed_check() {
        assert_eq!(check(&Answer::failure(), "0.1.0"), Outcome::Failed);
        assert_eq!(check(&Answer::release("nightly"), "0.1.0"), Outcome::Failed);
    }

    #[test]
    fn a_release_is_read_from_the_answer() {
        let answer = r#"{"tag_name": "v0.2.0",
            "html_url": "https://github.com/cronusio/cronus/releases/tag/v0.2.0"}"#;

        let release = published(answer).unwrap();

        assert_eq!(release.tag, "v0.2.0");
    }

    #[test]
    fn a_foreign_page_or_a_broken_answer_is_refused() {
        for answer in [
            r#"{"tag_name": "v9.0.0", "html_url": "https://example.com/get"}"#,
            r#"{"tag_name": "v9.0.0",
                "html_url": "https://github.com/cronusio/cronus-other/releases"}"#,
            r#"{"html_url": "https://github.com/cronusio/cronus/releases"}"#,
            "not an answer",
        ] {
            assert!(published(answer).is_err(), "{answer}");
        }
    }
}
