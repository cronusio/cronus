//! Whether Cronus may look for new versions by itself, what it asks when it looks, and which versions
//! it can be replaced by. What a list of releases has to be to be believed, and how the replacing is
//! done, is the matter of `cronus-delivery`.

use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::SystemTime;

use cronus_core::places::Places;
use cronus_delivery::installation::{Installation, Origin};
use cronus_delivery::store::Store;
use cronus_delivery::{handover, look, turn};
use gpui::{App, Global};
use semver::Version;

pub(crate) use cronus_delivery::look::{Offer, Outcome};
pub(crate) use cronus_delivery::store::{Progress, Settled, Trouble};

/// What knows of the versions of the product and brings one in. Each call may take long.
pub(crate) trait ReleaseSource: Send + Sync {
    /// Whether there is a newer version than the running one.
    fn look(&self) -> Outcome;
    /// Receives and checks what is needed to install the offered version.
    fn fetch(&self, offer: &Offer, progress: &Progress) -> Result<(), Trouble>;
    /// Starts the installer of a version that was received. Once it is ready this program has to
    /// close.
    fn hand_over(&self, wanted: &Version) -> Result<(), Trouble>;
}

/// What the product published.
pub(crate) struct Product {
    running: Version,
    installation: Installation,
    /// The folder of the program.
    folder: Option<PathBuf>,
    store: Option<Store>,
}

impl Product {
    /// `running` is the version of the program, `places` where the person's files are.
    pub(crate) fn new(
        running: Version,
        installation: Installation,
        places: Option<&Places>,
    ) -> Self {
        let folder = std::env::current_exe()
            .ok()
            .and_then(|program| program.parent().map(PathBuf::from));
        Self {
            running,
            installation,
            folder,
            store: places.map(|places| Store::new(places.installers(), places.updates())),
        }
    }

    /// What came of the last replacing.
    pub(crate) fn settle(&self) -> Settled {
        self.store
            .as_ref()
            .map(|store| store.settle(&self.running))
            .unwrap_or_default()
    }

    fn store(&self) -> Result<&Store, Trouble> {
        self.store
            .as_ref()
            .ok_or_else(|| Trouble::NotKept(io::Error::other("there is no folder of the person")))
    }
}

impl ReleaseSource for Product {
    fn look(&self) -> Outcome {
        let left = self.store.as_ref().and_then(Store::left);
        look::look(&look::GitHub, &self.running, left.as_ref())
    }

    fn fetch(&self, offer: &Offer, progress: &Progress) -> Result<(), Trouble> {
        self.store()?.fetch(&look::GitHub, offer, progress)
    }

    fn hand_over(&self, wanted: &Version) -> Result<(), Trouble> {
        let folder = self.folder.as_deref().ok_or_else(|| {
            Trouble::NotInstalled("the folder of the program is not known".into())
        })?;
        handover::hand_over(
            self.store()?,
            &self.running,
            wanted,
            self.installation.audience,
            folder,
        )
    }
}

/// How this copy can be replaced, and what came of it the last time.
#[derive(Default)]
struct Replacing {
    origin: Origin,
    settled: Settled,
    held_up: bool,
}

impl Global for Replacing {}

/// Remembers who put this copy where it is, and what the start learned.
pub(crate) fn learn(cx: &mut App, origin: Origin, settled: Settled) {
    let held_up = std::env::args_os().any(|word| word == handover::STILL_RUNNING);
    cx.set_global(Replacing {
        origin,
        settled,
        held_up,
    });
}

/// Who put this copy where it is: only what the installer put there is replaced from inside.
pub(crate) fn origin(cx: &App) -> Origin {
    cx.try_global::<Replacing>()
        .map(|replacing| replacing.origin)
        .unwrap_or_default()
}

/// The version there is a way back to.
pub(crate) fn before(cx: &App) -> Option<&Version> {
    let replacing = cx.try_global::<Replacing>()?;
    (replacing.origin == Origin::Installer)
        .then_some(replacing.settled.before.as_ref())
        .flatten()
}

/// The version that was asked for before this start and did not come.
pub(crate) fn failed(cx: &App) -> Option<&Version> {
    cx.try_global::<Replacing>()?.settled.failed.as_ref()
}

/// Whether it did not come because another program from the same folder went on running.
pub(crate) fn held_up(cx: &App) -> bool {
    cx.try_global::<Replacing>()
        .is_some_and(|replacing| replacing.held_up)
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

/// What the person answered to whether Cronus may look by itself.
#[derive(Default)]
struct Permission {
    /// When it was installed.
    at_first: bool,
    /// In the settings, which counts from then on.
    chosen: Option<bool>,
    /// Where the day of the last looking is kept.
    days: Option<PathBuf>,
}

impl Global for Permission {}

/// Takes up what was answered at the installation. Where no day can be kept Cronus does not look by
/// itself: every start would.
pub(crate) fn permit(cx: &mut App, installation: Installation, days: Option<PathBuf>) {
    let permission = cx.default_global::<Permission>();
    permission.at_first = installation.look_for_versions;
    permission.days = days;
}

/// What holds until the person uses the switch.
pub(crate) fn allowed_at_first(cx: &App) -> bool {
    cx.try_global::<Permission>()
        .is_some_and(|permission| permission.at_first)
}

/// What the person chose in the settings, if they did.
pub(crate) fn chosen(cx: &App) -> Option<bool> {
    cx.try_global::<Permission>()?.chosen
}

pub(crate) fn set_chosen(cx: &mut App, allowed: Option<bool>) {
    cx.default_global::<Permission>().chosen = allowed;
}

/// Whether Cronus may look by itself.
pub(crate) fn allowed(cx: &App) -> bool {
    chosen(cx).unwrap_or_else(|| allowed_at_first(cx))
}

/// Whether Cronus is to look by itself now: it may, and nobody did today. Whoever is told so has
/// taken the turn of the day.
pub(crate) fn take_turn(cx: &App) -> bool {
    allowed(cx)
        && cx
            .try_global::<Permission>()
            .and_then(|permission| permission.days.as_deref())
            .is_some_and(|days| turn::take(days, SystemTime::now()))
}

#[cfg(test)]
pub(crate) mod tests {
    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    use cronus_delivery::installation::{Installation, Origin};
    use cronus_delivery::list::{Installer, Release};
    use cronus_delivery::look::Received;
    use gpui::{App, TestAppContext};
    use semver::Version;

    use super::{
        Offer, Outcome, Progress, ReleaseSource, Replacing, Settled, Trouble, allowed, before,
        failed, learn, permit, set_chosen, take_turn,
    };

    /// A source that answers what a test tells it to and counts how often it is asked.
    pub(crate) struct Answer {
        outcome: Outcome,
        pub(crate) asked: AtomicUsize,
        /// How the next receiving and the next handing over end; well, when nothing is said.
        pub(crate) fetching: Mutex<Option<Trouble>>,
        pub(crate) handing: Mutex<Option<Trouble>>,
        /// The versions that were received, and those whose installers were started.
        pub(crate) fetched: Mutex<Vec<Version>>,
        pub(crate) handed: Mutex<Vec<Version>>,
    }

    impl Answer {
        pub(crate) fn of(outcome: Outcome) -> Self {
            Self {
                outcome,
                asked: AtomicUsize::new(0),
                fetching: Mutex::default(),
                handing: Mutex::default(),
                fetched: Mutex::default(),
                handed: Mutex::default(),
            }
        }

        pub(crate) fn newer(version: &str) -> Self {
            let installer = Installer {
                address: String::new(),
                length: 1,
                sha256: String::new(),
            };
            Self::of(Outcome::Newer(Offer {
                release: Release {
                    version: version.parse().unwrap(),
                    notes: format!("https://github.com/cronusio/cronus/releases/tag/v{version}"),
                    installers: BTreeMap::from([("x86_64-pc-windows-msvc".into(), installer)]),
                },
                current: None,
                signed: Arc::new(Received {
                    list: Vec::new(),
                    signature: String::new(),
                }),
            }))
        }

        /// What it says when it is asked.
        pub(crate) fn outcome(&self) -> Outcome {
            self.outcome.clone()
        }

        pub(crate) fn none() -> Self {
            Self::of(Outcome::NoRelease)
        }

        pub(crate) fn failure() -> Self {
            Self::of(Outcome::Failed)
        }
    }

    impl ReleaseSource for Answer {
        fn look(&self) -> Outcome {
            self.asked.fetch_add(1, Ordering::SeqCst);
            self.outcome.clone()
        }

        fn fetch(&self, offer: &Offer, _: &Progress) -> Result<(), Trouble> {
            let version = offer.release.version.clone();
            self.fetched.lock().unwrap().push(version);
            self.fetching.lock().unwrap().take().map_or(Ok(()), Err)
        }

        fn hand_over(&self, wanted: &Version) -> Result<(), Trouble> {
            self.handed.lock().unwrap().push(wanted.clone());
            self.handing.lock().unwrap().take().map_or(Ok(()), Err)
        }
    }

    /// As the installer starts a program it could not replace because of another one.
    pub(crate) fn hold_up(cx: &mut App) {
        cx.global_mut::<Replacing>().held_up = true;
    }

    /// An installation at which the person gave this answer.
    pub(crate) fn installed(look_for_versions: bool) -> Installation {
        Installation {
            look_for_versions,
            ..Installation::default()
        }
    }

    #[gpui::test]
    fn the_answer_at_the_installation_holds_until_the_switch_is_used(cx: &mut TestAppContext) {
        cx.update(|cx| {
            assert!(!allowed(cx));
            for at_first in [true, false] {
                permit(cx, installed(at_first), None);
                assert_eq!(allowed(cx), at_first);
                for chosen in [true, false] {
                    set_chosen(cx, Some(chosen));
                    assert_eq!(allowed(cx), chosen);
                }
                set_chosen(cx, None);
                assert_eq!(allowed(cx), at_first);
            }
        });
    }

    #[gpui::test]
    fn only_what_the_installer_put_there_has_a_way_back(cx: &mut TestAppContext) {
        cx.update(|cx| {
            assert!(before(cx).is_none() && failed(cx).is_none());
            let earlier = Version::new(0, 1, 0);
            for origin in [Origin::Installer, Origin::Source, Origin::Package] {
                let settled = Settled {
                    failed: None,
                    before: Some(earlier.clone()),
                };
                learn(cx, origin, settled);
                assert_eq!(before(cx).is_some(), origin == Origin::Installer);
            }
        });
    }

    #[gpui::test]
    fn without_a_place_for_the_day_it_never_looks_by_itself(cx: &mut TestAppContext) {
        cx.update(|cx| {
            permit(cx, installed(true), None);
            assert!(!take_turn(cx));
        });
    }
}
