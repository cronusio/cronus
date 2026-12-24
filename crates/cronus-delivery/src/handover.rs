//! Giving the place of the running program to another version. The installer of that version does the
//! replacing, whether it is newer or older, so there is one way of it and not two.

use std::ffi::OsString;
use std::fs::File;
use std::path::Path;
use std::process::{Command, ExitStatus};
use std::time::Duration;
use std::{io, thread};

use semver::Version;

use crate::installation::Audience;
use crate::store::{Store, Trouble};

/// The file the installer takes for itself once it is ready. Until then the program goes on running,
/// so somebody who does not let the installer change the computer loses nothing.
const SIGN: &str = "installer.lock";
/// With this the installer starts the program again when nothing was replaced, because a program from
/// the same folder went on running.
pub const STILL_RUNNING: &str = "--still-running";
const ASK_EVERY: Duration = Duration::from_millis(100);

/// Starts the kept installer of `wanted` and waits until it is ready to replace the program in
/// `folder`. With that the program has to close; the installer starts the one that is there then.
pub fn hand_over(
    store: &Store,
    running: &Version,
    wanted: &Version,
    audience: Audience,
    folder: &Path,
) -> Result<(), Trouble> {
    // Held until the installer has it open itself.
    let installer = store.open(wanted)?;
    let sign = store.folder().join(SIGN);
    File::create(&sign).map_err(Trouble::NotKept)?;
    store.ask(running, wanted).map_err(Trouble::NotKept)?;

    let begun = Command::new(&installer.path)
        .args(arguments(audience, folder, &sign))
        .spawn()
        .and_then(|mut installer| wait(&sign, || installer.try_wait()));
    let why = match begun {
        Ok(None) => return Ok(()),
        Ok(Some(ended)) => ended.to_string(),
        Err(error) => error.to_string(),
    };
    if let Err(error) = store.ask_no_more() {
        tracing::warn!(%error, "the next start will take the replacing for a failed one");
    }
    Err(Trouble::NotInstalled(why))
}

/// Waits until the sign is taken, or until the installer has ended without taking it.
fn wait(
    sign: &Path,
    mut ended: impl FnMut() -> io::Result<Option<ExitStatus>>,
) -> io::Result<Option<ExitStatus>> {
    loop {
        if is_taken(sign) {
            return Ok(None);
        }
        if let Some(ended) = ended()? {
            return Ok(Some(ended));
        }
        thread::sleep(ASK_EVERY);
    }
}

/// Whether somebody has the file open for themselves alone.
fn is_taken(sign: &Path) -> bool {
    const SHARING_VIOLATION: i32 = 32;
    File::open(sign).is_err_and(|error| error.raw_os_error() == Some(SHARING_VIOLATION))
}

fn arguments(audience: Audience, folder: &Path, sign: &Path) -> Vec<OsString> {
    let with = |name: &str, path: &Path| {
        let mut argument = OsString::from(name);
        argument.push(path);
        argument
    };
    vec![
        "/VERYSILENT".into(),
        "/SUPPRESSMSGBOXES".into(),
        "/NORESTART".into(),
        match audience {
            Audience::Person => "/CURRENTUSER".into(),
            Audience::Everyone => "/ALLUSERS".into(),
        },
        with("/DIR=", folder),
        with("/UPDATE=", sign),
    ]
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::{fs, io};

    use super::{arguments, wait};
    use crate::installation::Audience;

    #[test]
    fn the_installer_is_told_where_and_for_whom() {
        let told = |audience| {
            arguments(
                audience,
                Path::new("C:/My programs/Cronus"),
                Path::new("sign"),
            )
            .into_iter()
            .map(|argument| argument.into_string().unwrap())
            .collect::<Vec<_>>()
        };

        let person = told(Audience::Person);
        assert!(person.contains(&"/VERYSILENT".into()));
        assert!(person.contains(&"/DIR=C:/My programs/Cronus".into()));
        assert!(person.contains(&"/UPDATE=sign".into()));
        assert!(person.contains(&"/CURRENTUSER".into()) && !person.contains(&"/ALLUSERS".into()));
        let everyone = told(Audience::Everyone);
        assert!(everyone.contains(&"/ALLUSERS".into()));
        assert!(!everyone.contains(&"/CURRENTUSER".into()));
    }

    #[cfg(windows)]
    #[test]
    fn it_waits_for_the_sign_or_for_the_end_of_the_installer() {
        use std::os::windows::fs::OpenOptionsExt as _;
        use std::os::windows::process::ExitStatusExt as _;
        use std::process::ExitStatus;

        let sign = std::env::temp_dir().join(format!("cronus-sign-{}", std::process::id()));
        fs::write(&sign, "").unwrap();

        // The installer takes the sign after a while.
        let mut taken = None;
        let mut asked = 0;
        let end = wait(&sign, || {
            asked += 1;
            if asked == 3 {
                taken = Some(fs::File::options().read(true).share_mode(0).open(&sign)?);
            }
            Ok(None)
        });
        assert!(matches!(end, Ok(None)));
        assert_eq!(asked, 3);
        drop(taken);

        // It ends without having taken it.
        let end = wait(&sign, || Ok(Some(ExitStatus::from_raw(5))));
        assert_eq!(end.unwrap().unwrap().code(), Some(5));
        let end = wait(&sign, || Err(io::ErrorKind::NotFound.into()));
        assert!(end.is_err());
        fs::remove_file(&sign).unwrap();
    }
}
