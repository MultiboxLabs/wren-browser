// Copies of the database, for when its file is damaged: one a day, and one
// before the schema changes, which the daily ones never push out. They are in
// a folder beside it, each named for its kind and when it was taken, with the
// damaged files that a copy took the place of, as nothing of the user's is
// deleted. Only the process that owns the database (open.rs) comes here.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use rusqlite::backup::{Backup, StepResult};

use super::open::{Cause, OpenError, check_usable};

const FOLDER: &str = "wren-backups";
const DAY: u64 = 24 * 60 * 60;
/// What SQLite keeps beside a database's file, whose names it goes by.
const SIDE_FILES: [&str; 2] = ["-wal", "-shm"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Kind {
    Daily,
    /// Before the schema changed.
    Schema,
}

impl Kind {
    const ALL: [Kind; 2] = [Kind::Daily, Kind::Schema];

    fn name(self) -> &'static str {
        match self {
            Kind::Daily => "daily",
            Kind::Schema => "schema",
        }
    }

    /// How many are kept.
    fn kept(self) -> usize {
        match self {
            Kind::Daily => 2,
            Kind::Schema => 1,
        }
    }
}

pub(super) struct Backups {
    folder: PathBuf,
}

impl Backups {
    pub fn new(data: &Path) -> Backups {
        Backups {
            folder: data.join(FOLDER),
        }
    }

    /// Whether there was a database before, of which something is kept here.
    pub fn exist(&self) -> bool {
        fs::read_dir(&self.folder).is_ok_and(|mut kept| kept.next().is_some())
    }

    /// Whether a day has passed since the last daily copy, or the clock has
    /// moved by as much.
    pub fn is_due(&self, now: i64) -> bool {
        self.taken(Kind::Daily)
            .first()
            .is_none_or(|(taken, _)| now.abs_diff(*taken) >= DAY)
    }

    /// Copies the database, then lets the oldest copies of `kind` go. A
    /// database found damaged is not copied, so it pushes no good copy out.
    pub fn take(&self, conn: &Connection, kind: Kind, now: i64) -> Result<(), OpenError> {
        check(conn)?;
        fs::create_dir_all(&self.folder)?;
        let partial = self.folder.join("taking.tmp");
        remove(&partial)?;
        copy(conn, &partial)?;
        fs::rename(&partial, self.file(kind, now))?;
        for (_, old) in self.taken(kind).into_iter().skip(kind.kept()) {
            fs::remove_file(old)?;
        }
        Ok(())
    }

    /// Puts the newest good copy in the place of the damaged `file`, which is
    /// kept, and answers when the copy was taken; none if there is no good
    /// copy, with `file` left as it was. `steps` is how many schema steps this
    /// build knows.
    pub fn restore(&self, file: &Path, steps: usize, now: i64) -> Result<Option<i64>, OpenError> {
        let mut copies: Vec<(i64, PathBuf)> = Kind::ALL
            .into_iter()
            .flat_map(|kind| self.taken(kind))
            .collect();
        copies.sort_unstable_by(|a, b| b.cmp(a));
        for (taken, backup) in copies {
            let partial = self.folder.join("restoring.tmp");
            remove(&partial)?;
            // Copied, not moved, so the backup is still there if this fails.
            let copied = Connection::open(&backup)
                .map_err(OpenError::from)
                .and_then(|conn| {
                    check(&conn)?;
                    check_usable(&conn, steps)?;
                    copy(&conn, &partial)
                });
            if let Err(error) = copied {
                eprintln!("Wren could not use a backup of its database: {error}");
                continue;
            }
            fs::rename(&partial, self.restoring())?;
            self.set_aside(file, now)?;
            fs::rename(self.restoring(), file)?;
            return Ok(Some(taken));
        }
        Ok(None)
    }

    /// Ends a `restore` the app went down in, after it set the damaged file
    /// aside: without it, a new, empty database would take its place.
    pub fn finish_restore(&self, file: &Path) -> io::Result<()> {
        if !file.exists() && self.restoring().exists() {
            fs::rename(self.restoring(), file)?;
        }
        Ok(())
    }

    /// Moves the database's files here, all or none: a log left behind would
    /// be taken for the next database's.
    pub fn set_aside(&self, file: &Path, now: i64) -> io::Result<()> {
        fs::create_dir_all(&self.folder)?;
        let kept = self.folder.join(format!("damaged-{now}.sqlite"));
        let mut moved: Vec<(PathBuf, PathBuf)> = Vec::new();
        for suffix in SIDE_FILES.into_iter().chain([""]) {
            let (from, to) = (beside(file, suffix), beside(&kept, suffix));
            match fs::rename(&from, &to) {
                Ok(()) => moved.push((from, to)),
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => {
                    for (from, to) in moved {
                        fs::rename(to, from)?;
                    }
                    return Err(error);
                }
            }
        }
        Ok(())
    }

    fn restoring(&self) -> PathBuf {
        self.folder.join("restoring.sqlite")
    }

    fn file(&self, kind: Kind, taken: i64) -> PathBuf {
        self.folder.join(format!("{}-{taken}.sqlite", kind.name()))
    }

    // The copies of `kind`, each with when it was taken, the newest first.
    fn taken(&self, kind: Kind) -> Vec<(i64, PathBuf)> {
        let Ok(entries) = fs::read_dir(&self.folder) else {
            return Vec::new();
        };
        let mut taken: Vec<(i64, PathBuf)> = entries
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name();
                let when = name
                    .to_str()?
                    .strip_prefix(kind.name())?
                    .strip_prefix('-')?
                    .strip_suffix(".sqlite")?;
                Some((when.parse().ok()?, entry.path()))
            })
            .collect();
        taken.sort_unstable_by(|a, b| b.cmp(a));
        taken
    }
}

fn beside(file: &Path, suffix: &str) -> PathBuf {
    let mut name = file.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

fn remove(file: &Path) -> io::Result<()> {
    match fs::remove_file(file) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

// Copies what `conn` reads, its log included, to a file that needs no other
// beside it, and reads the copy back.
fn copy(conn: &Connection, to: &Path) -> Result<(), OpenError> {
    let mut copy = Connection::open(to)?;
    if Backup::new(conn, &mut copy)?.step(-1)? != StepResult::Done {
        return Err(OpenError::new(Cause::Busy, "the copy did not finish"));
    }
    copy.query_row("PRAGMA journal_mode = DELETE", [], |_| Ok(()))?;
    check(&copy).map_err(|error| OpenError::new(Cause::Failed, format!("a bad copy: {error}")))
}

/// Reads the whole database for damage, which opening it can miss.
pub(super) fn check(conn: &Connection) -> Result<(), OpenError> {
    let found: String = conn.query_row("PRAGMA quick_check(1)", [], |row| row.get(0))?;
    match found.as_str() {
        "ok" => Ok(()),
        _ => Err(OpenError::new(Cause::Corrupt, found)),
    }
}
