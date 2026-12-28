use std::path::PathBuf;

use super::*;
use crate::db::migrations::SCHEMA;
use crate::db::{PendingCrash, record_crash};

const STEPS: usize = SCHEMA.steps.len();

/// A data folder of a test's own, gone with it.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let path = std::env::temp_dir().join(format!("wren-db-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Folder(path)
    }

    fn open(&self) -> Result<Opened, OpenError> {
        open(&self.0, &SCHEMA)
    }

    /// Opens the database, notes `value`, and closes it.
    fn note(&self, value: &str) {
        set(&self.open().unwrap().conn, "note", &value).unwrap();
    }

    fn damage(&self) {
        fs::write(self.0.join(FILE), b"no database at all").unwrap();
    }

    fn backups(&self, prefix: &str) -> Vec<PathBuf> {
        let Ok(entries) = fs::read_dir(self.0.join("wren-backups")) else {
            return Vec::new();
        };
        entries
            .map(|entry| entry.unwrap().path())
            .filter(|path| {
                let name = path.file_name().unwrap().to_str().unwrap();
                name.starts_with(prefix) && name.ends_with(".sqlite")
            })
            .collect()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn noted(conn: &Connection) -> Option<String> {
    get(conn, "note").unwrap()
}

fn version(conn: &Connection) -> usize {
    conn.query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
        .unwrap() as usize
}

fn cause(result: Result<Opened, OpenError>) -> Cause {
    result.err().expect("it does not open").cause
}

#[test]
fn backs_up_once_a_day_and_not_a_database_just_made() {
    let folder = Folder::new("daily");
    folder.note("kept");
    assert!(folder.backups("daily").is_empty());
    drop(folder.open().unwrap());
    assert_eq!(folder.backups("daily").len(), 1);
    drop(folder.open().unwrap());
    assert_eq!(folder.backups("daily").len(), 1);
}

#[test]
fn keeps_the_last_two_daily_backups_and_the_schema_one() {
    let folder = Folder::new("kept");
    let opened = folder.open().unwrap();
    let backups = Backups::new(&folder.0);
    backups.take(&opened.conn, Kind::Schema, 1).unwrap();
    for day in 2..6 {
        backups.take(&opened.conn, Kind::Daily, day).unwrap();
    }
    let mut daily = folder.backups("daily");
    daily.sort();
    assert!(daily[0].ends_with("daily-4.sqlite"));
    assert!(daily[1].ends_with("daily-5.sqlite"));
    assert_eq!(daily.len(), 2);
    assert_eq!(folder.backups("schema").len(), 1);
}

#[test]
fn restores_the_newest_good_backup_and_keeps_the_damaged_file() {
    let folder = Folder::new("restore");
    folder.note("first");
    let opened = folder.open().unwrap();
    let backups = Backups::new(&folder.0);
    set(&opened.conn, "note", &"second").unwrap();
    backups.take(&opened.conn, Kind::Daily, now() + 1).unwrap();
    drop(opened);
    // The newest of all is damaged too.
    let bad = folder.0.join("wren-backups/schema-99999999999.sqlite");
    fs::write(bad, b"damaged as well").unwrap();
    folder.damage();

    let opened = folder.open().unwrap();
    assert!(matches!(opened.source, Source::Restored(_)));
    assert_eq!(noted(&opened.conn).as_deref(), Some("second"));
    let damaged = folder.backups("damaged");
    assert_eq!(damaged.len(), 1);
    assert_eq!(fs::read(&damaged[0]).unwrap(), b"no database at all");
    drop(opened);
    assert!(matches!(folder.open().unwrap().source, Source::AsLeft));
}

#[test]
fn leaves_a_damaged_file_where_it_is_with_no_backup() {
    let folder = Folder::new("no-backup");
    folder.damage();
    assert_eq!(cause(folder.open()), Cause::Corrupt);
    assert_eq!(
        fs::read(folder.0.join(FILE)).unwrap(),
        b"no database at all"
    );
}

#[test]
fn a_probe_changes_nothing() {
    let folder = Folder::new("probe");
    let probed = || probe(&folder.0, &SCHEMA).map_err(|error| error.cause);
    assert_eq!(probed(), Ok(()));
    assert!(!folder.0.join(FILE).exists());
    folder.note("kept");
    drop(folder.open().unwrap());
    assert_eq!(probed(), Ok(()));
    // There is a backup, which the run that opens the file restores.
    folder.damage();
    assert_eq!(probed(), Err(Cause::Corrupt));
    let opened = folder.open().unwrap();
    assert!(matches!(opened.source, Source::Restored(_)));
}

#[test]
fn finishes_a_restore_it_went_down_in() {
    let folder = Folder::new("finish");
    folder.note("kept");
    let file = folder.0.join(FILE);
    fs::create_dir_all(folder.0.join("wren-backups")).unwrap();
    fs::rename(&file, folder.0.join("wren-backups/restoring.sqlite")).unwrap();
    assert_eq!(noted(&folder.open().unwrap().conn).as_deref(), Some("kept"));
}

#[test]
fn a_second_launch_replaces_and_backs_up_nothing() {
    let folder = Folder::new("second");
    folder.note("kept");
    let first = folder.open().unwrap();
    assert!(first.lock.is_some());
    for backup in folder.backups("daily") {
        fs::remove_file(backup).unwrap();
    }
    let second = folder.open().unwrap();
    assert!(second.lock.is_none());
    assert!(folder.backups("daily").is_empty());
    drop((first, second));
    assert!(folder.open().unwrap().lock.is_some());
}

#[test]
fn backs_up_before_the_schema_changes_and_keeps_the_step_that_worked() {
    let folder = Folder::new("migrate");
    folder.note("kept");
    let steps: Vec<&str> = SCHEMA
        .steps
        .iter()
        .copied()
        .chain(["CREATE TABLE extra (id INTEGER);", "NOT SQL;"])
        .collect();
    let next = Schema {
        steps: &steps,
        oldest: 0,
    };
    assert_eq!(cause(open(&folder.0, &next)), Cause::Failed);
    let backup = Connection::open(&folder.backups("schema")[0]).unwrap();
    assert_eq!(version(&backup), STEPS);
    // This build opens it again: the step that worked only added.
    let opened = folder.open().unwrap();
    assert_eq!(version(&opened.conn), STEPS + 1);
    assert_eq!(noted(&opened.conn).as_deref(), Some("kept"));
}

#[test]
fn a_schema_this_build_cannot_use_is_left_alone() {
    let folder = Folder::new("newer");
    folder.note("kept");
    let steps: Vec<&str> = SCHEMA
        .steps
        .iter()
        .copied()
        .chain(["DROP TABLE tab_rows;", "CREATE TABLE extra (id INTEGER);"])
        .collect();
    let next = Schema {
        steps: &steps,
        oldest: STEPS + 1,
    };
    drop(open(&folder.0, &next).unwrap());
    assert_eq!(cause(folder.open()), Cause::Newer);
    let crash = PendingCrash {
        location: "src/main/lib.rs:1".into(),
        version: None,
        channel: None,
    };
    assert!(record_crash(&folder.0, &crash).is_err());
    assert!(folder.backups("damaged").is_empty());
    // The build that made it, and one that knows the step, still open it.
    drop(open(&folder.0, &next).unwrap());
    let between = Schema {
        steps: &steps[..STEPS + 1],
        oldest: STEPS + 1,
    };
    assert_eq!(
        noted(&open(&folder.0, &between).unwrap().conn).as_deref(),
        Some("kept")
    );
}

#[test]
fn rejects_a_negative_schema_version() {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA user_version = -1;").unwrap();
    assert_eq!(check_usable(&conn, STEPS).unwrap_err().cause, Cause::Failed);
}
