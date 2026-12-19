// Windows' side of platform/secrets.rs (stubbed until Plan 3).

use std::path::Path;

#[derive(Clone)]
pub struct Key;

impl Key {
    pub fn bytes(&self) -> &[u8] {
        &[]
    }
}

pub fn chromium_key(
    _service: &str,
    _account: &str,
    _data_folder: &Path,
) -> Result<Option<Key>, String> {
    Ok(None)
}

pub fn decrypt(_key: &Key, _value: &[u8]) -> Option<Vec<u8>> {
    None
}
