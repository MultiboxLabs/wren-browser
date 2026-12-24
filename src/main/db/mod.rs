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
pub use spaces::{DEFAULT_ICON, NewSpace, SpaceChange, SpaceId, SpaceRow};
pub use theme::{Appearance, Hsb, SpaceTheme};
pub use windows::{SavedWindow, WindowFrame};

use migrations::MIGRATIONS;

// The database's file, in the app's data folder.
const FILE: &str = "wren.sqlite";

pub struct Db {
    conn: Connection,
    /// The profile IDs the last `sync_profiles` was told of.
    listed: RefCell<HashSet<String>>,
}

impl Db {
    /// Opens `wren.sqlite` in `data`, or, if it can't be opened or migrated,
    /// a database in memory, so the browser still runs.
    pub fn open(data: &Path) -> Db {
        let conn = open_file(data).unwrap_or_else(|error| {
            eprintln!("Wren could not open its database: {error}");
            let conn = Connection::open_in_memory().expect("an in-memory database");
            prepare(&conn).expect("a migrated in-memory database");
            conn
        });
        Db {
            conn,
            listed: RefCell::default(),
        }
    }
}

/// A database in memory with the schema, for tests.
#[cfg(test)]
pub(crate) fn test_db() -> Db {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    for step in MIGRATIONS {
        conn.execute_batch(step).unwrap();
    }
    Db {
        conn,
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
    migrate(conn).map_err(|error| error.to_string())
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
fn migrate(conn: &Connection) -> rusqlite::Result<()> {
    let had: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    for (index, step) in MIGRATIONS.iter().enumerate().skip(had as usize) {
        let transaction = conn.unchecked_transaction()?;
        transaction.execute_batch(step)?;
        // A pragma takes no parameters.
        transaction.execute_batch(&format!("PRAGMA user_version = {}", index + 1))?;
        transaction.commit()?;
    }
    Ok(())
}

fn sql(error: rusqlite::Error) -> String {
    format!("Wren's database failed: {error}")
}
