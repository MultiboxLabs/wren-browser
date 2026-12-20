// Windows' side of platform/installed_apps.rs. None here yet: Windows finds
// no installed app until Plan 3 of WINDOWS_CHECKLIST.md gives it its own.

pub fn is_app_installed(_id: &str) -> bool {
    false
}

pub fn installed_app_icon(_id: &str, _size: f64, _scale: f64) -> Option<Vec<u8>> {
    None
}

// macOS's alone: Windows apps keep no property lists.
pub fn macos_app_preferences(_id: &str) -> Option<serde_json::Value> {
    None
}
