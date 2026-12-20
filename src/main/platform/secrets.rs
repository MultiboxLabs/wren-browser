// How another browser on this platform locks what it keeps on disk, for
// bringing it over (import/): the key a Chromium-based browser encrypts its
// cookies with, and decrypting with it. A browser that locks more with the
// key, as Dia does its databases, makes its own keys from its bytes, with
// the ciphers in import/crypto.rs. On macOS the key is a password in the
// user's Keychain, which macOS asks the user before handing over (cached in
// macos/secrets.rs while Wren runs so they are asked once per browser).

use std::path::Path;

use super::current;

/// A browser's key, as the platform opens it.
#[derive(Clone)]
pub struct BrowserKey(current::secrets::BrowserKey);

impl BrowserKey {
    /// The key itself, as Chromium keeps it in memory (OSCrypt's), which a
    /// browser built on it may derive other keys from.
    pub fn bytes(&self) -> &[u8] {
        self.0.bytes()
    }
}

/// The key a Chromium-based browser keeps its cookies under: on macOS, its
/// Keychain item `service` / `account` ("Chrome Safe Storage" / "Chrome");
/// on Windows, `os_crypt.encrypted_key` from `Local State` in `data_folder`.
/// `Ok(None)` means the user refused access (or the platform has no key
/// store); `Err(why)` means the key was missing or could not be read.
pub fn chromium_key(
    service: &str,
    account: &str,
    data_folder: &Path,
) -> Result<Option<BrowserKey>, String> {
    Ok(current::secrets::chromium_key(service, account, data_folder)?.map(BrowserKey))
}

/// One value the browser encrypted, decrypted; None if this key does not
/// open it.
pub fn decrypt(key: &BrowserKey, value: &[u8]) -> Option<Vec<u8>> {
    current::secrets::decrypt(&key.0, value)
}
