// Windows' side of platform/installed_apps.rs (stubbed until Plan 3).

pub fn is_app_installed(_id: &str) -> bool {
    false
}

pub fn installed_app_icon(_id: &str, _size: f64, _scale: f64) -> Option<Vec<u8>> {
    None
}
