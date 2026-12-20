// Windows' side of platform/files.rs. None here yet: Windows draws no
// thumbnails or file icons and names no kinds until Plan 3 of
// WINDOWS_CHECKLIST.md gives it its own.

pub fn file_thumbnail(
    _path: &str,
    _size: f64,
    _scale: f64,
    done: impl FnOnce(Option<Vec<u8>>) + 'static,
) {
    done(None);
}

pub fn file_type_icon(_name: &str, _size: f64, _scale: f64) -> Option<Vec<u8>> {
    None
}

pub fn file_kind(_name: &str) -> Option<String> {
    None
}

pub const SHOW_IN_FILE_MANAGER: &str = crate::app::strings::menus::download::SHOW_IN_EXPLORER;
