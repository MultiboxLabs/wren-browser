// Reading a macOS property list (Apple's settings and data files, such as
// Safari's bookmarks), as JSON: what bringing Safari's things over reads
// (import/engines/safari). Dates are milliseconds since 1970; data is left
// out.

use std::path::Path;

use super::current;

/// The macOS property list at `path`, as JSON. A file the system keeps from
/// Wren fails as `PermissionDenied`, one that is no property list as
/// `InvalidData`, and every one on another platform as `Unsupported`.
pub fn macos_read_property_list(path: &Path) -> std::io::Result<serde_json::Value> {
    current::property_list::macos_read_property_list(path)
}
