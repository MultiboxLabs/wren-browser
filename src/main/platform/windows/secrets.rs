// Windows' side of platform/secrets.rs. None here yet: Windows reads no
// browser's cookie key, so an import leaves cookies out, until Plan 3 of
// WINDOWS_CHECKLIST.md gives it its own.

use std::path::Path;

#[derive(Clone)]
pub struct BrowserKey;

impl BrowserKey {
    pub fn bytes(&self) -> &[u8] {
        &[]
    }
}

pub fn chromium_key(
    _service: &str,
    _account: &str,
    _data_folder: &Path,
) -> Result<Option<BrowserKey>, String> {
    Ok(None)
}

pub fn decrypt(_key: &BrowserKey, _value: &[u8]) -> Option<Vec<u8>> {
    None
}
