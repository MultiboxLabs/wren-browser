// Reading a macOS property list (Apple's settings and data files, such as
// Safari's bookmarks), as JSON: what bringing Safari's things over reads
// (import/engines/safari). Dates are milliseconds since 1970; data is left
// out. Other platforms return `ErrorKind::Unsupported`.

use std::path::Path;

/// The macOS property list at `path`, as JSON. A file the system keeps from
/// Wren fails as `PermissionDenied`, one that is no property list as
/// `InvalidData`, and other platforms as `Unsupported`.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn macos_read_property_list(path: &Path) -> std::io::Result<serde_json::Value> {
    #[cfg(target_os = "macos")]
    {
        super::macos::property_list::macos_read_property_list(path)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "property lists are macOS-only",
        ))
    }
}
