// Opening the database's file: bringing its schema up to date, backing it up,
// and putting a backup in its place if it is damaged (backups.rs).
//
// The app opens the database before Wren Runtime knows whether the app runs
// already, so a second launch comes here too, while the first uses the file.
// A lock on a file beside it, held as long as the database, says whose it is,
// and only its owner backs it up or replaces it.

use std::fmt;
use std::fs::{self, File};
use std::io;
use std::path::Path;

use rusqlite::{Connection, ErrorCode, OpenFlags};

use super::backups::{Backups, Kind, check};
use super::migrations::Schema;
use super::settings::{get, set};
use super::{FILE, Source, now};

const LOCK: &str = "wren.lock";
/// The setting that says how many schema steps a build must know to use the
/// database (`Schema::oldest`). The page never sees it.
const OLDEST_SCHEMA: &str = "oldestSchema";

/// Why the database did not open.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cause {
    /// Another process kept it locked for as long as SQLite waits.
    Busy,
    /// The file is damaged, or is no database.
    Corrupt,
    DiskFull,
    /// The file or its folder can't be read or written.
    NoAccess,
    /// A newer version of Wren changed it in a way this one can't use.
    Newer,
    /// Anything else, such as a schema step that failed.
    Failed,
}

#[derive(Debug)]
pub struct OpenError {
    pub cause: Cause,
    detail: String,
}

impl OpenError {
    pub(super) fn new(cause: Cause, detail: impl Into<String>) -> OpenError {
        OpenError {
            cause,
            detail: detail.into(),
        }
    }
}

impl fmt::Display for OpenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.cause, self.detail)
    }
}

impl From<rusqlite::Error> for OpenError {
    fn from(error: rusqlite::Error) -> OpenError {
        let cause = match error.sqlite_error_code() {
            Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => Cause::Busy,
            Some(ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase) => Cause::Corrupt,
            Some(ErrorCode::DiskFull) => Cause::DiskFull,
            Some(
                ErrorCode::CannotOpen
                | ErrorCode::ReadOnly
                | ErrorCode::PermissionDenied
                | ErrorCode::SystemIoFailure,
            ) => Cause::NoAccess,
            _ => Cause::Failed,
        };
        OpenError::new(cause, error.to_string())
    }
}

impl From<io::Error> for OpenError {
    fn from(error: io::Error) -> OpenError {
        let cause = match error.kind() {
            io::ErrorKind::StorageFull => Cause::DiskFull,
            _ => Cause::NoAccess,
        };
        OpenError::new(cause, error.to_string())
    }
}

/// The database's file, open.
pub(super) struct Opened {
    pub conn: Connection,
    /// Held for as long as `conn`; none in a second launch.
    pub lock: Option<File>,
    pub source: Source,
}

/// Opens the database in `data`, making it if there is none.
pub(super) fn open(data: &Path, schema: &Schema) -> Result<Opened, OpenError> {
    fs::create_dir_all(data)?;
    let file = data.join(FILE);
    let lock = lock(data);
    let backups = lock.as_ref().map(|_| Backups::new(data));
    if let Some(backups) = &backups {
        backups.finish_restore(&file)?;
    }
    let source = if file.exists() {
        Source::AsLeft
    } else {
        Source::Made {
            replaces: backups.as_ref().is_some_and(Backups::exist),
        }
    };
    let (conn, source) = match (open_file(&file, schema, backups.as_ref()), &backups) {
        (Ok(conn), _) => (conn, source),
        (Err(error), Some(backups)) if error.cause == Cause::Corrupt => {
            eprintln!("Wren's database is damaged: {error}");
            let Some(taken) = backups.restore(&file, schema.steps.len(), now())? else {
                return Err(error);
            };
            eprintln!("Wren restored its database from a backup taken at {taken}.");
            let conn = open_file(&file, schema, Some(backups))?;
            (conn, Source::Restored(taken))
        }
        (Err(error), _) => return Err(error),
    };
    Ok(Opened { conn, lock, source })
}

/// Whether the file could open now, or there is none and one could be made. It
/// changes nothing: the run that opens the file has to know if it was restored
/// or made (`Source`).
pub(super) fn probe(data: &Path, schema: &Schema) -> Result<(), OpenError> {
    fs::create_dir_all(data)?;
    let file = data.join(FILE);
    if !file.exists() {
        return Ok(());
    }
    let conn = Connection::open_with_flags(&file, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    check_usable(&conn, schema.steps.len())?;
    check(&conn)?;
    // Fails if the file can't be written, or another process is writing.
    conn.execute_batch("BEGIN IMMEDIATE; ROLLBACK;")?;
    Ok(())
}

/// Puts the damaged file with the backups, which leaves none.
pub(super) fn set_aside(data: &Path) -> Result<(), OpenError> {
    let Some(_lock) = lock(data) else {
        return Err(OpenError::new(Cause::Busy, "another process has it"));
    };
    Backups::new(data).set_aside(&data.join(FILE), now())?;
    Ok(())
}

// The lock, if no other process has it. It goes with the process, however
// that ends.
fn lock(data: &Path) -> Option<File> {
    let file = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(data.join(LOCK))
        .ok()?;
    file.try_lock().ok()?;
    Some(file)
}

fn open_file(
    file: &Path,
    schema: &Schema,
    backups: Option<&Backups>,
) -> Result<Connection, OpenError> {
    let conn = Connection::open(file)?;
    // Before anything writes to it.
    let had = check_usable(&conn, schema.steps.len())?;
    configure(&conn)?;
    // A database just made has nothing to back up.
    if let Some(backups) = backups.filter(|_| had > 0) {
        back_up(backups, &conn, had < schema.steps.len())?;
    }
    migrate(&conn, schema, had)?;
    Ok(conn)
}

// Wren still opens if a backup can't be made, but not a database found
// damaged as one was.
fn back_up(backups: &Backups, conn: &Connection, migrates: bool) -> Result<(), OpenError> {
    let now = now();
    let kind = if migrates {
        Kind::Schema
    } else if backups.is_due(now) {
        Kind::Daily
    } else {
        return Ok(());
    };
    match backups.take(conn, kind, now) {
        Err(error) if error.cause != Cause::Corrupt => {
            eprintln!("Wren could not back up its database: {error}");
            Ok(())
        }
        result => result,
    }
}

/// Prepares a new database in memory, for a run without the file and for tests.
pub(super) fn prepare(conn: &Connection, schema: &Schema) -> Result<(), OpenError> {
    configure(conn)?;
    migrate(conn, schema, 0)
}

fn configure(conn: &Connection) -> Result<(), OpenError> {
    // `journal_mode` answers with the mode it set, so it is read, not run.
    conn.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(()))?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    // Writes wait for the disk only as the log is checkpointed, not at every
    // commit. The database is written on the main thread, as often as a pin's
    // title changes, so each write would wait for the disk. With the log, a
    // crash of the app loses nothing, and a crash of the system at most the
    // last writes, never the database.
    conn.execute_batch("PRAGMA synchronous = NORMAL;")?;
    Ok(())
}

/// How many schema steps the database has had, if a build that knows `steps`
/// of them can use it. Stable and Beta share one data folder, so an older
/// build often meets a newer schema, and uses it unless a step since took away
/// or changed what it reads.
pub(super) fn check_usable(conn: &Connection, steps: usize) -> Result<usize, OpenError> {
    let had: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    let had = usize::try_from(had)
        .map_err(|_| OpenError::new(Cause::Failed, format!("invalid schema version {had}")))?;
    if had > steps {
        let oldest: Option<usize> =
            get(conn, OLDEST_SCHEMA).map_err(|error| OpenError::new(Cause::Failed, error))?;
        if let Some(oldest) = oldest.filter(|oldest| *oldest > steps) {
            return Err(OpenError::new(
                Cause::Newer,
                format!("its schema needs a build with {oldest} steps, and this has {steps}"),
            ));
        }
        eprintln!(
            "Wren's database schema version ({had}) is newer than this build ({steps}); continuing without migrating."
        );
    }
    Ok(had)
}

// Runs the steps past the `had` the database has had, each in a transaction of
// its own.
fn migrate(conn: &Connection, schema: &Schema, had: usize) -> Result<(), OpenError> {
    for (index, step) in schema.steps.iter().enumerate().skip(had) {
        let version = index + 1;
        let transaction = conn.unchecked_transaction()?;
        transaction.execute_batch(step)?;
        // With the step older builds can't use, so neither is there alone.
        if version == schema.oldest {
            set(&transaction, OLDEST_SCHEMA, &version)
                .map_err(|error| OpenError::new(Cause::Failed, error))?;
        }
        // A pragma takes no parameters.
        transaction.execute_batch(&format!("PRAGMA user_version = {version}"))?;
        transaction.commit()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
