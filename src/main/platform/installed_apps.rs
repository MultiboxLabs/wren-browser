// Installed apps beside Wren, as the platform knows them: checking whether
// one is installed, drawing its icon, and (on macOS) reading its defaults.
//
// `id` is a platform app locator:
// - macOS: a bundle identifier (e.g. `"com.google.Chrome"`).
// - Windows: one or more `;`-separated locators tried in order:
//   - `<name>.exe` (checked in App Paths, StartMenuInternet, and Uninstall)
//   - `local:<relative path>` (relative to `%LOCALAPPDATA%`)
//   - `package:<prefix>` (MSIX package full-name prefix in AppModel repository)

use super::current;

/// Whether the app identified by platform locator `id` is installed.
pub fn is_app_installed(id: &str) -> bool {
    current::installed_apps::is_app_installed(id)
}

/// The icon of the app identified by platform locator `id`, `size` points
/// square at `scale` pixels per point, as a PNG; None if no such app is
/// installed.
pub fn installed_app_icon(id: &str, size: f64, scale: f64) -> Option<Vec<u8>> {
    current::installed_apps::installed_app_icon(id, size, scale)
}

/// The macOS defaults of the app with bundle identifier `id`, as JSON, from
/// its property list in the user's Preferences folder. None if it keeps none
/// Wren can read, or on other platforms.
pub fn macos_app_preferences(id: &str) -> Option<serde_json::Value> {
    current::installed_apps::macos_app_preferences(id)
}
