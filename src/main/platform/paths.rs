// Where the app's files are: its data, and its own read-only resources.

use std::path::PathBuf;

use super::current;

/// The folder the platform keeps apps' data in, each in a folder of its
/// own (`Channel::data_folder`); other browsers keep theirs there too
/// (import/sources.rs). On Windows this is `%LOCALAPPDATA%`.
pub fn data_dir() -> PathBuf {
    current::paths::data_dir()
}

/// The folder the platform keeps apps' roaming data in, each in a folder of
/// its own: on macOS the same `Application Support` folder as `data_dir()`,
/// while on Windows `data_dir()` is `%LOCALAPPDATA%` and `roaming_data_dir()`
/// is `%APPDATA%` (where Firefox, Zen and Opera keep their profiles).
pub fn roaming_data_dir() -> PathBuf {
    current::paths::roaming_data_dir()
}

/// The folder of the app's own files, which it ships with and never
/// changes: uBlock Origin's package among them (`wren-app.json`).
pub fn resources_dir() -> PathBuf {
    current::paths::resources_dir()
}

/// The user's home folder, where a few apps keep their data outside
/// `data_dir` (Safari's, on macOS).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn home_dir() -> PathBuf {
    current::paths::home_dir()
}
