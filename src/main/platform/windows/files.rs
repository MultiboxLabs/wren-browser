// Windows' side of platform/files.rs (stubbed until Plan 3).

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
