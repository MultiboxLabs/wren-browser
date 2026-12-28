// What analytics (features/analytics/) keeps between runs, in rows of
// `settings` that the page never sees: the install's ID, a crash not reported
// yet, when the last of Crashpad's reports counted was written, the usage
// report being counted, and the events PostHog has not
// accepted yet.

use std::collections::BTreeMap;
use std::path::Path;

use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::migrations::SCHEMA;
use super::open::check_usable;
use super::settings::set;
use super::{Db, FILE, sql};

const ID: &str = "analyticsId";
const PENDING_CRASH: &str = "pendingCrash";
const LAST_CRASH_REPORT: &str = "lastCrashReport";
const REPORT: &str = "usageReport";
/// The counts of versions before `UsageReport`, which are dropped.
const OLD_COUNTS: &str = "usage";
const UNSENT: &str = "unsentEvents";

/// Each count's name, and what it has come to.
pub type UsageCounts = BTreeMap<String, u64>;

/// What was counted in a day of use of one run
/// (features/analytics/report.rs). Times are in milliseconds since the epoch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UsageReport {
    /// The run's version and platform.
    pub base: Map<String, Value>,
    pub opened: u64,
    /// The last minute Wren was in front, if it was.
    pub last_active: Option<u64>,
    pub active_minutes: u64,
    pub minutes_used: u64,
    pub counts: UsageCounts,
    /// How Wren was set up when last in front (features/analytics/setup.rs).
    /// Empty in a run too short to have read it.
    #[serde(default)]
    pub setup: Map<String, Value>,
}

/// A panic of the app, and the run it was in.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "SavedCrash")]
pub struct PendingCrash {
    pub location: String,
    /// The run's version and channel; none in a crash kept by a version that
    /// noted the location alone.
    pub version: Option<String>,
    pub channel: Option<String>,
}

// As a row has it: versions before `PendingCrash` kept only the location.
#[derive(Deserialize)]
#[serde(untagged)]
enum SavedCrash {
    Location(String),
    Whole {
        location: String,
        version: Option<String>,
        channel: Option<String>,
    },
}

impl From<SavedCrash> for PendingCrash {
    fn from(saved: SavedCrash) -> PendingCrash {
        match saved {
            SavedCrash::Location(location) => PendingCrash {
                location,
                version: None,
                channel: None,
            },
            SavedCrash::Whole {
                location,
                version,
                channel,
            } => PendingCrash {
                location,
                version,
                channel,
            },
        }
    }
}

/// Keeps a crash of the app for the next run to send. It opens the database itself: the panic hook that calls it has no
/// `Db`, and may run on any thread. One there is none of, or that this build
/// can't use, is left as it is.
pub fn record_crash(data: &Path, crash: &PendingCrash) -> Result<(), String> {
    let conn = Connection::open_with_flags(data.join(FILE), OpenFlags::SQLITE_OPEN_READ_WRITE)
        .map_err(sql)?;
    check_usable(&conn, SCHEMA.steps.len()).map_err(|error| error.to_string())?;
    set(&conn, PENDING_CRASH, crash)
}

impl Db {
    /// The install's ID, or `make`'s, kept from now on if there was none.
    pub fn analytics_id(&self, make: impl FnOnce() -> String) -> Result<String, String> {
        if let Some(id) = self.setting(ID)? {
            return Ok(id);
        }
        let id = make();
        set(&self.conn, ID, &id)?;
        Ok(id)
    }

    /// The report of a run that did not quit, or of this one.
    pub fn usage_report(&self) -> Result<Option<UsageReport>, String> {
        self.setting(REPORT)
    }

    /// Saves the report through `Db`'s single main-thread connection so a
    /// crash or forced quit loses little.
    pub fn save_usage_report(&self, report: &UsageReport) -> Result<(), String> {
        set(&self.conn, REPORT, report)
    }

    pub fn forget_usage_report(&self) -> Result<(), String> {
        self.forget(REPORT)
    }

    pub fn forget_old_counts(&self) -> Result<(), String> {
        self.forget(OLD_COUNTS)
    }

    /// The events PostHog has not accepted yet, the oldest first.
    pub fn unsent_events(&self) -> Result<Vec<Value>, String> {
        Ok(self.setting(UNSENT)?.unwrap_or_default())
    }

    pub fn save_unsent_events(&self, events: &[Value]) -> Result<(), String> {
        set(&self.conn, UNSENT, &events)
    }

    /// When the last of Crashpad's reports counted was written, in
    /// milliseconds since the epoch; none before the first count.
    pub fn last_crash_report(&self) -> Result<Option<u64>, String> {
        self.setting(LAST_CRASH_REPORT)
    }

    pub fn set_last_crash_report(&self, millis: u64) -> Result<(), String> {
        set(&self.conn, LAST_CRASH_REPORT, &millis)
    }

    /// The crash `record_crash` kept, if there is one, which is forgotten.
    pub fn take_crash(&self) -> Result<Option<PendingCrash>, String> {
        let crash = self.setting(PENDING_CRASH)?;
        if crash.is_some() {
            self.forget(PENDING_CRASH)?;
        }
        Ok(crash)
    }
}

#[cfg(test)]
mod tests {
    use crate::db::test_db as db;

    #[test]
    fn keeps_the_id_it_makes() {
        let db = db();
        assert_eq!(db.analytics_id(|| "a".into()).unwrap(), "a");
        assert_eq!(db.analytics_id(|| "b".into()).unwrap(), "a");
    }

    #[test]
    fn keeps_the_report_until_it_is_forgotten() {
        let db = db();
        assert_eq!(db.usage_report().unwrap(), None);
        let report = super::UsageReport {
            base: Default::default(),
            opened: 1,
            last_active: Some(2),
            active_minutes: 3,
            minutes_used: 4,
            counts: super::UsageCounts::from([("space_created".to_owned(), 3)]),
            setup: Default::default(),
        };
        db.save_usage_report(&report).unwrap();
        assert_eq!(db.usage_report().unwrap(), Some(report));
        db.forget_usage_report().unwrap();
        assert_eq!(db.usage_report().unwrap(), None);
    }

    #[test]
    fn takes_a_crash_once() {
        let db = db();
        assert_eq!(db.take_crash().unwrap(), None);
        let crash = super::PendingCrash {
            location: "src/main/app.rs:10".into(),
            version: Some("1.2.3".into()),
            channel: Some("beta".into()),
        };
        super::set(&db.conn, super::PENDING_CRASH, &crash).unwrap();
        assert_eq!(db.take_crash().unwrap(), Some(crash));
        assert_eq!(db.take_crash().unwrap(), None);
    }

    #[test]
    fn reads_a_crash_an_older_version_kept() {
        let db = db();
        super::set(&db.conn, super::PENDING_CRASH, &"src/main/app.rs:10").unwrap();
        let crash = db.take_crash().unwrap().unwrap();
        assert_eq!(crash.location, "src/main/app.rs:10");
        assert_eq!(crash.version, None);
    }

    #[test]
    fn keeps_the_events_not_sent() {
        let db = db();
        assert!(db.unsent_events().unwrap().is_empty());
        let events = [serde_json::json!({ "event": "app_opened" })];
        db.save_unsent_events(&events).unwrap();
        assert_eq!(db.unsent_events().unwrap(), events);
    }
}
