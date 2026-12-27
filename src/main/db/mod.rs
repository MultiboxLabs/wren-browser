// The app's database: what the browser keeps of its own, as opposed to what
// Chromium keeps for a profile. For now that is spaces, their pins and the
// profiles' favourites, the windows open at quit, the user's settings and
// shortcuts, which row a tab is in, what analytics keeps between runs, whether
// the user has been through onboarding, and the size the user last gave a Mini
// Wren.
// It is used on the main thread only, and its methods take `&self`. The
// sidebar's state is kept in a file beside it (sidebar.rs).

mod analytics;
mod imports;
mod migrations;
mod mini_wren;
mod onboarding;
mod pins;
mod profiles;
mod rows;
mod settings;
mod shortcuts;
mod sidebar;
mod spaces;
mod theme;
mod windows;

use std::cell::RefCell;
use std::collections::HashSet;
use std::fs;
use std::path::Path;

use rusqlite::Connection;

pub use analytics::{UsageCounts, UsageStore, record_crash};
pub use imports::{Added, ImportedPin, ImportedSpace, NamedPin};
pub use onboarding::FirstSpace;
pub use pins::{NewPin, PinId, PinKind, PinLayout, PinPage, PinPlace, PinRow};
pub use profiles::avatar;
pub use rows::TabRow;
pub use settings::{AddressBar, LayoutMode, LinksFromApps, Settings, SettingsChange};
pub use shortcuts::{ChosenKeys, Keys, Preference, ShortcutChange, ShortcutChanges};
pub use sidebar::{SidebarState, SidebarStore};
pub use spaces::{DEFAULT_ICON, NewSpace, SpaceChange, SpaceId, SpaceRow, is_valid_space_icon};
pub use theme::{Appearance, Hsb, SpaceTheme};
pub use windows::{SavedWindow, WindowFrame};

use migrations::MIGRATIONS;

// The database's file, in the app's data folder.
const FILE: &str = "wren.sqlite";

pub struct Db {
    conn: Connection,
    /// Whether `Db::open` fell back to an in-memory database after failing to
    /// open or migrate `wren.sqlite`.
    fell_back: bool,
    /// The profile IDs the last `sync_profiles` was told of.
    listed: RefCell<HashSet<String>>,
}

impl Db {
    /// Opens `wren.sqlite` in `data`, or, if it can't be opened or migrated,
    /// a database in memory, so the browser still runs.
    pub fn open(data: &Path) -> Db {
        let (conn, fell_back) = match open_file(data) {
            Ok(conn) => (conn, false),
            Err(error) => {
                eprintln!("Wren could not open its database: {error}");
                let conn = Connection::open_in_memory().expect("an in-memory database");
                prepare(&conn).expect("a migrated in-memory database");
                (conn, true)
            }
        };
        Db {
            conn,
            fell_back,
            listed: RefCell::default(),
        }
    }

    /// Whether `Db::open` fell back to an in-memory database after failing to
    /// open or migrate `wren.sqlite`.
    pub fn fell_back(&self) -> bool {
        self.fell_back
    }
}

/// A database in memory with the schema, for tests.
#[cfg(test)]
pub(crate) fn test_db() -> Db {
    let conn = Connection::open_in_memory().unwrap();
    prepare(&conn).unwrap();
    Db {
        conn,
        fell_back: false,
        listed: RefCell::default(),
    }
}

fn open_file(data: &Path) -> Result<Connection, String> {
    fs::create_dir_all(data).map_err(|error| error.to_string())?;
    let conn = Connection::open(data.join(FILE)).map_err(|error| error.to_string())?;
    prepare(&conn)?;
    Ok(conn)
}

fn prepare(conn: &Connection) -> Result<(), String> {
    // `journal_mode` answers with the mode it set, so it is read, not run.
    conn.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(()))
        .map_err(|error| error.to_string())?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")
        .map_err(|error| error.to_string())?;
    lazy_sync(conn).map_err(|error| error.to_string())?;
    migrate(conn)
}

/// Has `conn`'s writes wait for the disk only as the log is checkpointed,
/// not at every commit. The database is written on the main thread, as
/// often as a pin's title changes, so each write would wait for the disk.
/// With the log, a crash of the app loses nothing, and a crash of the
/// system at most the last writes, never the database.
pub(super) fn lazy_sync(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch("PRAGMA synchronous = NORMAL;")
}

// Runs the steps the database has not had, each in a transaction of its own.
fn migrate(conn: &Connection) -> Result<(), String> {
    let had: i64 = conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(|error| error.to_string())?;
    let Ok(had) = usize::try_from(had) else {
        return Err(format!("invalid database schema version: {had}"));
    };
    // Stable and Beta share one data folder: a newer schema version stays
    // usable when running an older channel build.
    if had > MIGRATIONS.len() {
        eprintln!(
            "Wren's database schema version ({had}) is newer than this build ({}); continuing without migrating.",
            MIGRATIONS.len()
        );
        return Ok(());
    }
    for (index, step) in MIGRATIONS.iter().enumerate().skip(had) {
        let transaction = conn
            .unchecked_transaction()
            .map_err(|error| error.to_string())?;
        transaction
            .execute_batch(step)
            .map_err(|error| error.to_string())?;
        // A pragma takes no parameters.
        transaction
            .execute_batch(&format!("PRAGMA user_version = {}", index + 1))
            .map_err(|error| error.to_string())?;
        transaction.commit().map_err(|error| error.to_string())?;
    }
    Ok(())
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
    use super::*;

    #[test]
    fn test_db_runs_migrations_and_sets_user_version() {
        let db = test_db();
        assert!(!db.fell_back());
        let version: i64 = db
            .conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, MIGRATIONS.len() as i64);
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
    fn migrate_rejects_negative_user_version() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA user_version = -1;").unwrap();
        assert!(migrate(&conn).is_err());
    }

    #[test]
    fn migrate_allows_newer_schema_version_from_beta() {
        let db = test_db();
        let newer = MIGRATIONS.len() + 3;
        db.conn
            .execute_batch(&format!("PRAGMA user_version = {newer};"))
            .unwrap();
        assert!(migrate(&db.conn).is_ok());
        let version: i64 = db
            .conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, newer as i64);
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

        let ok = Db::open(&dir.join("ok"));
        assert!(!ok.fell_back());

        let _ = fs::remove_dir_all(&dir);
    }
}
