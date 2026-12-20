// Installed apps beside Wren, as the platform knows them: checking whether
// one is installed, drawing its icon, and (on macOS) reading its defaults.

use super::current;

/// Whether the app the platform knows as `id` (on macOS, its bundle
/// identifier) is installed.
pub fn is_app_installed(id: &str) -> bool {
    current::installed_apps::is_app_installed(id)
}

/// The icon of the app the platform knows as `id` (on macOS, its bundle
/// identifier), `size` points square at `scale` pixels per point, as a PNG;
/// None if no such app is installed.
pub fn installed_app_icon(id: &str, size: f64, scale: f64) -> Option<Vec<u8>> {
    current::installed_apps::installed_app_icon(id, size, scale)
}

/// The macOS defaults of the app with bundle identifier `id`, as JSON, from
/// its property list in the user's Preferences folder. None if it keeps none
/// Wren can read, or on other platforms.
#[cfg(target_os = "macos")]
pub fn macos_app_preferences(id: &str) -> Option<serde_json::Value> {
    super::macos::installed_apps::macos_app_preferences(id)
}
#[cfg(not(target_os = "macos"))]
pub fn macos_app_preferences(_id: &str) -> Option<serde_json::Value> {
    None
}
