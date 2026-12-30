// The app's database: what the browser keeps of its own, as opposed to what
// Chromium keeps for a profile. For now that is spaces, their pins and the
// profiles' favourites, the windows open at quit, the user's settings and
// shortcuts, which row a tab is in, what analytics keeps between runs, whether
// the user has been through onboarding, and the size the user last gave a Mini
// Wren.
// It is used on the main thread only, and its methods take `&self`. The
// sidebar's state is kept in a file beside it (sidebar.rs).

mod analytics;
mod backups;
mod imports;
mod migrations;
mod mini_wren;
mod onboarding;
mod open;
mod pins;
mod profiles;
mod rows;
mod settings;
mod shortcuts;
mod sidebar;
mod spaces;
mod theme;
mod windows;

use std::fs::File;
use std::path::{Path, PathBuf};

use rusqlite::Connection;

pub use analytics::{PendingCrash, UsageCounts, UsageReport, record_crash};
pub use imports::{Added, ImportedPin, ImportedSpace, NamedPin};
pub use onboarding::FirstSpace;
pub use open::Cause;
pub use pins::{NewPin, PinId, PinKind, PinLayout, PinPage, PinPlace, PinRow};
pub use rows::TabRow;
pub use settings::{
    AddressBar, ArchiveAfter, LayoutMode, LinksFromApps, Settings, SettingsChange, TabSwitcherMode,
    UnloadAfter,
};
pub use shortcuts::{ChosenKeys, Keys, Preference, ShortcutChange, ShortcutChanges};
pub use sidebar::{SidebarState, SidebarStore};
pub use spaces::{DEFAULT_ICON, NewSpace, SpaceChange, SpaceId, SpaceRow, is_valid_space_icon};
pub use theme::{Appearance, Hsb, SpaceTheme};
pub use windows::{SavedWindow, WindowFrame};

use migrations::SCHEMA;

// The database's file, in the app's data folder.
const FILE: &str = "wren.sqlite";

pub struct Db {
    conn: Connection,
    source: Source,
    /// What makes the file this process's (open.rs), let go with it.
    lock: Option<File>,
}

/// Where what the database holds is from.
enum Source {
    /// The file, as the last run left it.
    AsLeft,
    /// The file, just made, in the place of one there was before if `replaces`.
    Made { replaces: bool },
    /// The file, a backup taken then, in Unix seconds, in a damaged one's place.
    Restored(i64),
    /// Memory alone, as the file in `data` did not open.
    Memory { cause: Cause, data: PathBuf },
}

impl Db {
    /// Opens `wren.sqlite` in `data`, with a backup in its place if it is
    /// damaged, or, if it can't be opened or migrated, a database in memory,
    /// so the browser still runs.
    pub fn open(data: &Path) -> Db {
        match open::open(data, &SCHEMA) {
            Ok(opened) => Db {
                conn: opened.conn,
                source: opened.source,
                lock: opened.lock,
            },
            Err(error) => {
                eprintln!("Wren could not open its database: {error}");
                Db {
                    conn: in_memory(),
                    source: Source::Memory {
                        cause: error.cause,
                        data: data.to_owned(),
                    },
                    lock: None,
                }
            }
        }
    }

    /// Whether `Db::open` fell back to an in-memory database after failing to
    /// open or migrate `wren.sqlite`.
    pub fn fell_back(&self) -> bool {
        self.failure().is_some()
    }

    /// Whether the file is this process's. It is not in a second launch, which
    /// opens it while the first uses it, nor in a run without the file.
    pub fn is_ours(&self) -> bool {
        self.lock.is_some()
    }

    /// Whether it holds what the last run left in it. A backup, a database
    /// just made or one in memory may lack what that run had, such as a
    /// window whose tabs Chromium still brings back.
    pub fn is_as_left(&self) -> bool {
        matches!(self.source, Source::AsLeft)
    }

    /// Why the file did not open, in a run without it.
    pub fn failure(&self) -> Option<Cause> {
        match self.source {
            Source::Memory { cause, .. } => Some(cause),
            _ => None,
        }
    }

    /// When the backup that took a damaged file's place in this run was
    /// taken, in Unix seconds.
    pub fn restored(&self) -> Option<i64> {
        match self.source {
            Source::Restored(taken) => Some(taken),
            _ => None,
        }
    }

    /// In a run without the file, whether the next run could open it now.
    pub fn try_file(&self) -> Result<(), Cause> {
        let Source::Memory { data, .. } = &self.source else {
            return Ok(());
        };
        open::probe(data, &SCHEMA).map_err(|error| {
            eprintln!("Wren still could not open its database: {error}");
            error.cause
        })
    }

    /// In a run without the file, puts the damaged file with the backups, so
    /// the next run makes a new one.
    pub fn set_file_aside(&self) -> Result<(), String> {
        let Source::Memory { data, .. } = &self.source else {
            return Err("The database is in use.".into());
        };
        open::set_aside(data).map_err(|error| error.to_string())
    }
}

fn in_memory() -> Connection {
    let conn = Connection::open_in_memory().expect("an in-memory database");
    open::prepare(&conn, &SCHEMA).expect("a migrated in-memory database");
    conn
}

/// A database in memory with the schema, for tests.
#[cfg(test)]
pub(crate) fn test_db() -> Db {
    Db {
        conn: in_memory(),
        source: Source::AsLeft,
        lock: None,
    }
}

/// Current time in Unix seconds.
pub(super) fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs() as i64)
}

/// Ensures `profile` exists in `profiles`, returning whether it was inserted.
pub(super) fn ensure_profile(conn: &Connection, profile: &str) -> Result<bool, String> {
    conn.execute("INSERT OR IGNORE INTO profiles (id) VALUES (?1)", [profile])
        .map(|added| added > 0)
        .map_err(sql)
}

fn sql(error: rusqlite::Error) -> String {
    format!("Wren's database failed: {error}")
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn test_db_runs_migrations_and_sets_user_version() {
        let db = test_db();
        assert!(!db.fell_back());
        let version: i64 = db
            .conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, SCHEMA.steps.len() as i64);
        let indexes: Vec<String> = db
            .conn
            .prepare(
                "SELECT name FROM sqlite_master
                 WHERE type = 'index' AND name IN ('pins_by_parent', 'pins_by_space')
                 ORDER BY name",
            )
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(indexes, vec!["pins_by_parent", "pins_by_space"]);
    }

    #[test]
    fn a_damaged_file_set_aside_leaves_room_for_a_new_one() {
        let dir = std::env::temp_dir().join(format!("wren-db-aside-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(FILE), b"damaged").unwrap();
        let db = Db::open(&dir);
        assert_eq!(db.failure(), Some(Cause::Corrupt));
        db.set_file_aside().unwrap();
        // A new one, but the profiles are not, so it is no first run.
        let new = Db::open(&dir);
        assert_eq!(new.failure(), None);
        assert!(!new.is_first_run());
        assert!(new.set_file_aside().is_err());
        drop(new);
        let kept = fs::read_dir(dir.join("wren-backups"))
            .unwrap()
            .map(|entry| fs::read(entry.unwrap().path()).unwrap());
        assert_eq!(kept.collect::<Vec<_>>(), vec![b"damaged".to_vec()]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn open_reports_fallback_when_path_is_unwritable() {
        let dir = std::env::temp_dir().join(format!("wren-db-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let blocked = dir.join("not-a-dir");
        fs::write(&blocked, b"file").unwrap();

        let fallback = Db::open(&blocked);
        assert!(fallback.fell_back());
        assert!(!fallback.is_as_left());
        assert_eq!(fallback.failure(), Some(Cause::NoAccess));
        assert_eq!(fallback.try_file(), Err(Cause::NoAccess));

        let made = Db::open(&dir.join("ok"));
        assert!(!made.fell_back());
        assert!(!made.is_as_left());
        drop(made);
        assert!(Db::open(&dir.join("ok")).is_as_left());

        let _ = fs::remove_dir_all(&dir);
    }
}
