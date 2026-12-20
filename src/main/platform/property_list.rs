// Reading a macOS property list (Apple's settings and data files, such as
// Safari's bookmarks), as JSON: what bringing Safari's things over reads
// (import/engines/safari). Dates are milliseconds since 1970; data is left
// out. Only macOS's code reads one, so this is macOS's alone.

use std::path::Path;

/// The macOS property list at `path`, as JSON. A file the system keeps from
/// Wren fails as `PermissionDenied`, and one that is no property list as
/// `InvalidData`.
pub fn macos_read_property_list(path: &Path) -> std::io::Result<serde_json::Value> {
    super::macos::property_list::macos_read_property_list(path)
}
