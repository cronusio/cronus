//! When it is time to look for a new version again without being asked: once a day at most, however
//! many windows and starts the day has.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use cronus_core::kept_file;

/// The day of the last looking, counted from the first of 1970.
const LOOKED: &str = "looked_on_day";
/// What the file holds, for the log.
const HOLDS: &str = "the day of the last look for a new version";
const DAY: u64 = 24 * 60 * 60;

/// Takes the turn of this day, once: whoever gets it looks. A turn that cannot be kept is not given,
/// since every start would then look.
pub fn take(file: &Path, now: SystemTime) -> bool {
    let Ok(since) = now.duration_since(UNIX_EPOCH) else {
        return false;
    };
    let today = since.as_secs() / DAY;
    kept_file::alone(file, || {
        let mut kept = kept_file::read(file, HOLDS);
        // Another day, also an earlier one: a clock that was wrong must not end the looking.
        if kept.get(LOOKED).and_then(serde_json::Value::as_u64) == Some(today) {
            return false;
        }
        kept.insert(LOOKED.into(), today.into());
        match kept_file::write(file, kept) {
            Ok(()) => true,
            Err(error) => {
                tracing::warn!(%error, "the day of the looking could not be kept");
                false
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    use super::{DAY, take};

    fn folder(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("cronus-turn-{}-{name}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn at(day: u64, hour: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(day * DAY + hour * 3600)
    }

    #[test]
    fn each_day_has_one_turn() {
        let folder = folder("days");
        let file = folder.join("local").join("updates.json");

        assert!(take(&file, at(100, 9)));
        assert!(!take(&file, at(100, 9)));
        assert!(!take(&file, at(100, 23)));
        assert!(take(&file, at(101, 1)));
        // The clock was wrong and is put right.
        assert!(take(&file, at(100, 12)));
        assert!(!take(&file, at(100, 13)));
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_damaged_file_costs_one_look_and_what_else_it_holds_stays() {
        let folder = folder("damaged");
        let file = folder.join("updates.json");
        fs::write(&file, "{\"looked").unwrap();
        assert!(take(&file, at(100, 9)));
        assert!(!take(&file, at(100, 10)));

        fs::write(&file, r#"{"later": "kept"}"#).unwrap();
        assert!(take(&file, at(100, 11)));
        assert!(fs::read_to_string(&file).unwrap().contains("kept"));
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_turn_that_cannot_be_kept_is_not_given() {
        let folder = folder("closed");
        // A folder stands where the file should be.
        let file = folder.join("updates.json");
        fs::create_dir_all(file.join("in the way")).unwrap();

        assert!(!take(&file, at(100, 9)));
        fs::remove_dir_all(&folder).unwrap();
    }
}
