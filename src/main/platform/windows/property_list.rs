// Windows' side of platform/property_list.rs: macOS's alone.

use std::path::Path;

pub fn macos_read_property_list(_path: &Path) -> std::io::Result<serde_json::Value> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "property lists are macOS's",
    ))
}
