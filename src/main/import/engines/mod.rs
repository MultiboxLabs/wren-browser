// The engines a browser is built on, each reading what every browser on it
// keeps: Chromium's, Gecko's, and Safari's (the one on WebKit).

pub mod chromium;
pub mod gecko;
#[cfg(target_os = "macos")]
pub mod safari;

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use wren::CookieSameSite;

use crate::platform;

/// Which platform data folder a browser keeps its files under:
/// `platform::data_dir()` (`Local`, e.g. `%LOCALAPPDATA%` on Windows) or
/// `platform::roaming_data_dir()` (`Roaming`, e.g. `%APPDATA%` on Windows).
/// On macOS both resolve to `~/Library/Application Support`.
#[derive(Clone, Copy)]
pub enum DataDir {
    Local,
    Roaming,
}

impl DataDir {
    pub fn path(self) -> PathBuf {
        match self {
            DataDir::Local => platform::data_dir(),
            DataDir::Roaming => platform::roaming_data_dir(),
        }
    }
}

/// A cookie's `SameSite`, as Chromium and Gecko both number it: 0 none,
/// 1 lax, 2 strict, and anything else (Chromium's -1) unspecified.
fn same_site(value: i64) -> CookieSameSite {
    match value {
        0 => CookieSameSite::None,
        1 => CookieSameSite::Lax,
        2 => CookieSameSite::Strict,
        _ => CookieSameSite::Unspecified,
    }
}

/// `time` in microseconds since 1970.
fn unix_micros(time: SystemTime) -> i64 {
    time.duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_micros() as i64)
}
