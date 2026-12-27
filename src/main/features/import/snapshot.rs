// A source's SQLite file, to read while the source may have it open: copied,
// with its write-ahead log and journal, to a folder of its own in the
// system's temporary folder, and opened read-write on that copy so SQLite
// can replay its log without touching the source. The folder goes when the
// snapshot does.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use rusqlite::{Connection, OpenFlags, Params, Row};

use super::source::{CookieCount, ReadError};
use crate::platform;

const TEMP_DIR_PREFIX: &str = "wren-import-";
const STALE_TEMP_DIR_AGE: Duration = Duration::from_secs(60 * 60);

/// Removes leftover temporary snapshot folders in the system temp directory
/// older than `STALE_TEMP_DIR_AGE` from earlier runs that crashed before
/// dropping their `Snapshot`, leaving any active import from another Wren
/// process untouched.
pub fn sweep_stale_temp_dirs() {
    sweep_stale_temp_dirs_in(&std::env::temp_dir(), STALE_TEMP_DIR_AGE);
}

fn sweep_stale_temp_dirs_in(base: &Path, max_age: Duration) {
    let Ok(entries) = fs::read_dir(base) else {
        return;
    };
    let now = SystemTime::now();
    for entry in entries.flatten() {
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if !name.starts_with(TEMP_DIR_PREFIX) {
            continue;
        }
        // Check `file_type()` (which does not follow symlinks) and age before
        // removing so an active import in another process is never deleted.
        if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        let is_stale = max_age.is_zero()
            || entry
                .metadata()
                .and_then(|meta| meta.modified())
                .ok()
                .and_then(|modified| now.duration_since(modified).ok())
                .is_some_and(|age| age >= max_age);
        if is_stale {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

pub struct Snapshot {
    // Declared before `_folder` so SQLite closes its file handle before
    // `_folder`'s drop removes the temporary directory (otherwise Windows
    // fails with ERROR_SHARING_VIOLATION and leaks the copied folder).
    pub db: Connection,
    _folder: TempFolder,
}

struct TempFolder(PathBuf);

impl Drop for TempFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl Snapshot {
    pub fn of(path: &Path) -> Result<Snapshot, ReadError> {
        existing(path)?;
        let mut name = [0u8; 8];
        getrandom::fill(&mut name).map_err(|error| ReadError::Unreadable(error.to_string()))?;
        let hex: String = name.iter().map(|byte| format!("{byte:02x}")).collect();
        let folder = std::env::temp_dir().join(format!("{TEMP_DIR_PREFIX}{hex}"));
        fs::create_dir(&folder)?;
        let temp = TempFolder(folder);
        let copy = temp.0.join("db");
        fs::copy(path, &copy)?;
        for suffix in ["-wal", "-journal"] {
            let beside = PathBuf::from(format!("{}{suffix}", path.display()));
            if beside.is_file() {
                fs::copy(&beside, temp.0.join(format!("db{suffix}")))?;
            }
        }
        // Not read-only: SQLite brings the copied log into the copy as it
        // opens it, which is a write, of the copy alone.
        let db = Connection::open_with_flags(&copy, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        Ok(Snapshot { db, _folder: temp })
    }

    /// Each row `sql` selects, as `each` makes it (none for a row it leaves
    /// out), handed to `batch` `size` at a time.
    pub fn read_in_batches<T>(
        &self,
        sql: &str,
        size: usize,
        batch: &mut dyn FnMut(Vec<T>),
        mut each: impl FnMut(&Row) -> rusqlite::Result<Option<T>>,
    ) -> Result<(), ReadError> {
        let mut query = self.db.prepare(sql)?;
        let mut rows = query.query([])?;
        let mut items = Vec::with_capacity(size);
        while let Some(row) = rows.next()? {
            items.extend(each(row)?);
            if items.len() == size {
                batch(std::mem::replace(&mut items, Vec::with_capacity(size)));
            }
        }
        if !items.is_empty() {
            batch(items);
        }
        Ok(())
    }
}

/// `path` opened as it is, for a count: never written, and with no lock
/// taken, so what the source is writing now may be left out of it.
pub fn glance(path: &Path) -> Result<Connection, ReadError> {
    existing(path)?;
    match Connection::open_with_flags(
        immutable_uri(&path.to_string_lossy()),
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI,
    ) {
        Ok(db) => Ok(db),
        // SQLite reports an exclusively locked file as SQLITE_CANTOPEN;
        // probing with File::open distinguishes an open browser (`InUse`)
        // while preserving macOS's `CannotOpen -> NoAccess` mapping.
        Err(error)
            if matches!(
                &error,
                rusqlite::Error::SqliteFailure(failure, _)
                    if failure.code == rusqlite::ErrorCode::CannotOpen
            ) =>
        {
            if let Err(io_error) = fs::File::open(path)
                && platform::is_file_in_use(&io_error)
            {
                return Err(ReadError::InUse);
            }
            Err(error.into())
        }
        Err(error) => Err(error.into()),
    }
}

// A SQLite `file:` URI for `path` with `immutable=1`, stripping Windows
// extended-length prefixes (`\\?\` and `\\?\UNC\`), normalizing backslashes,
// percent-encoding characters significant in SQLite URIs, emitting `file:///`
// before a Windows drive prefix (`C:/...`), and emitting `file:////` before a
// Windows UNC path (`//server/share/...`) so SQLite treats the authority as
// empty rather than rejecting the server name as an invalid URI authority.
fn immutable_uri(path: &str) -> String {
    let normalized = if let Some(rest) = strip_extended_unc(path) {
        format!("//{}", rest.replace('\\', "/"))
    } else if let Some(rest) = path.strip_prefix(r"\\?\") {
        rest.replace('\\', "/")
    } else {
        path.replace('\\', "/")
    };
    let has_drive_prefix = matches!(
        normalized.as_bytes(),
        [drive, b':', b'/', ..] if drive.is_ascii_alphabetic()
    );
    let is_unc = normalized.starts_with("//");
    let mut encoded = String::with_capacity(normalized.len());
    for ch in normalized.chars() {
        match ch {
            '%' => encoded.push_str("%25"),
            '?' => encoded.push_str("%3f"),
            '#' => encoded.push_str("%23"),
            ' ' => encoded.push_str("%20"),
            _ => encoded.push(ch),
        }
    }
    if has_drive_prefix {
        format!("file:///{encoded}?immutable=1")
    } else if is_unc {
        format!("file://{encoded}?immutable=1")
    } else {
        format!("file:{encoded}?immutable=1")
    }
}

fn strip_extended_unc(path: &str) -> Option<&str> {
    let rest = path.strip_prefix(r"\\?\")?;
    let head = rest.get(..4)?;
    head.eq_ignore_ascii_case(r"UNC\").then(|| &rest[4..])
}

/// The cookies and the sites `sql` counts, in its first two columns.
pub fn count_cookies(db: &Connection, sql: &str) -> Result<CookieCount, ReadError> {
    let (cookies, sites): (i64, i64) =
        db.query_row(sql, [], |row| Ok((row.get(0)?, row.get(1)?)))?;
    Ok(CookieCount {
        cookies: cookies.max(0) as usize,
        sites: sites.max(0) as usize,
    })
}

/// The count `sql` selects, of its first column.
pub fn count(db: &Connection, sql: &str, params: impl Params) -> Result<usize, ReadError> {
    let count: i64 = db.query_row(sql, params, |row| row.get(0))?;
    Ok(count.max(0) as usize)
}

// That the file at `path` is there to read. A file macOS keeps from Wren
// reads as missing to `is_file`, but fails to open as denied: try it, to
// tell the two apart.
fn existing(path: &Path) -> Result<(), ReadError> {
    if path.is_file() {
        return Ok(());
    }
    fs::File::open(path)?;
    Err(ReadError::Missing)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_unix_absolute_paths() {
        assert_eq!(
            immutable_uri("/Users/alice/Application Support/History"),
            "file:/Users/alice/Application%20Support/History?immutable=1"
        );
        assert_eq!(
            immutable_uri("/tmp/a #1 100%?b/History"),
            "file:/tmp/a%20%231%20100%25%3fb/History?immutable=1"
        );
    }

    #[test]
    fn encodes_windows_drive_paths() {
        assert_eq!(
            immutable_uri(
                r"C:\Users\Alice Smith\AppData\Local\Google\Chrome\User Data\Default\History"
            ),
            "file:///C:/Users/Alice%20Smith/AppData/Local/Google/Chrome/User%20Data/Default/History?immutable=1"
        );
        assert_eq!(
            immutable_uri(r"d:\Work #1\100%?\History"),
            "file:///d:/Work%20%231/100%25%3f/History?immutable=1"
        );
    }

    #[test]
    fn encodes_windows_unc_paths() {
        assert_eq!(
            immutable_uri(r"\\server\share\dir\History"),
            "file:////server/share/dir/History?immutable=1"
        );
        assert_eq!(
            immutable_uri(r"\\server\my share\a #1 50%?\History"),
            "file:////server/my%20share/a%20%231%2050%25%3f/History?immutable=1"
        );
        // SQLite accepts `file:////server/...` as an empty authority (unlike
        // `file://server/...`, which fails with an invalid URI authority error).
        let err = Connection::open_with_flags(
            "file://server/share/History?immutable=1",
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI,
        )
        .unwrap_err()
        .to_string();
        assert!(err.contains("authority"), "unexpected error: {err}");
    }

    #[test]
    fn encodes_windows_extended_length_paths() {
        assert_eq!(
            immutable_uri(
                r"\\?\C:\Users\Alice Smith\AppData\Local\Google\Chrome\User Data\Default\History"
            ),
            "file:///C:/Users/Alice%20Smith/AppData/Local/Google/Chrome/User%20Data/Default/History?immutable=1"
        );
        assert_eq!(
            immutable_uri(r"\\?\UNC\server\my share\dir\History"),
            "file:////server/my%20share/dir/History?immutable=1"
        );
    }

    #[test]
    fn sweeps_only_stale_import_temp_directories() {
        let mut nonce = [0u8; 8];
        getrandom::fill(&mut nonce).unwrap();
        let hex: String = nonce.iter().map(|byte| format!("{byte:02x}")).collect();
        let root = std::env::temp_dir().join(format!("wren-sweep-test-{hex}"));
        fs::create_dir(&root).unwrap();

        let stale = root.join("wren-import-deadbeef");
        fs::create_dir(&stale).unwrap();
        fs::write(stale.join("db"), b"stale").unwrap();

        let other_dir = root.join("other-folder");
        fs::create_dir(&other_dir).unwrap();

        let matching_file = root.join("wren-import-not-a-dir");
        fs::write(&matching_file, b"keep").unwrap();

        // A freshly created temp dir is left alone under a non-zero max_age so
        // an active import in another process is never deleted.
        sweep_stale_temp_dirs_in(&root, STALE_TEMP_DIR_AGE);
        assert!(stale.is_dir());

        sweep_stale_temp_dirs_in(&root, Duration::ZERO);

        assert!(!stale.exists());
        assert!(other_dir.is_dir());
        assert!(matching_file.is_file());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn glances_sqlite_db_with_uri_special_characters_in_filename() {
        let mut nonce = [0u8; 8];
        getrandom::fill(&mut nonce).unwrap();
        let hex: String = nonce.iter().map(|byte| format!("{byte:02x}")).collect();
        let folder = std::env::temp_dir().join(format!("wren-snapshot-test-{hex}"));
        fs::create_dir(&folder).unwrap();
        let db_path = folder.join("history #1 100%.sqlite");

        {
            let db = Connection::open(&db_path).unwrap();
            db.execute("CREATE TABLE visits (id INTEGER PRIMARY KEY)", [])
                .unwrap();
            db.execute("INSERT INTO visits (id) VALUES (1), (2), (3)", [])
                .unwrap();
        }

        let result = glance(&db_path).and_then(|db| count(&db, "SELECT COUNT(*) FROM visits", []));
        let _ = fs::remove_dir_all(&folder);
        assert_eq!(result.unwrap(), 3);
    }

    #[test]
    fn removes_temp_folder_after_closing_connection_on_drop() {
        let mut nonce = [0u8; 8];
        getrandom::fill(&mut nonce).unwrap();
        let hex: String = nonce.iter().map(|byte| format!("{byte:02x}")).collect();
        let folder = std::env::temp_dir().join(format!("wren-snapshot-drop-{hex}"));
        fs::create_dir(&folder).unwrap();
        let db_path = folder.join("History");
        {
            let db = Connection::open(&db_path).unwrap();
            db.execute("CREATE TABLE urls (id INTEGER PRIMARY KEY)", [])
                .unwrap();
        }

        let snapshot = Snapshot::of(&db_path).unwrap();
        let copy_folder = snapshot._folder.0.clone();
        assert!(copy_folder.is_dir());
        drop(snapshot);
        assert!(!copy_folder.exists());
        let _ = fs::remove_dir_all(&folder);
    }
}
