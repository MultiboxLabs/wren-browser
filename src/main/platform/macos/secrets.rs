// macOS's side of platform/secrets.rs. A Chromium-based browser keeps a
// password in the Keychain ("Chrome Safe Storage"), and encrypts each value
// with a key made from it: PBKDF2 with HMAC-SHA1, salt "saltysalt", 1003
// rounds, 16 bytes; then AES-128-CBC, its IV sixteen spaces, after a "v10".
// The Keychain is the Security framework's, and the key derivation and
// AES-128-CBC decryption use RustCrypto.

use std::collections::HashMap;
use std::ffi::c_void;
use std::path::Path;
use std::sync::{LazyLock, Mutex};

use aes::Aes128;
use cbc::cipher::{BlockModeDecrypt, KeyIvInit, block_padding::Pkcs7};
use sha1::Sha1;

#[derive(Clone)]
pub struct BrowserKey([u8; 16]);

impl BrowserKey {
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

#[link(name = "Security", kind = "framework")]
unsafe extern "C" {
    // Deprecated for `SecItemCopyMatching`, but what Chromium still reads
    // its own key with.
    fn SecKeychainFindGenericPassword(
        keychains: *const c_void,
        service_length: u32,
        service: *const std::ffi::c_char,
        account_length: u32,
        account: *const std::ffi::c_char,
        password_length: *mut u32,
        password: *mut *mut c_void,
        item: *mut *mut c_void,
    ) -> i32;
    fn SecKeychainItemFreeContent(attributes: *const c_void, data: *mut c_void) -> i32;
}

const ERR_SEC_ITEM_NOT_FOUND: i32 = -25300;
const ERR_SEC_USER_CANCELED: i32 = -128;
const ERR_SEC_AUTH_FAILED: i32 = -25293;
const ERR_SEC_INTERACTION_NOT_ALLOWED: i32 = -25308;

/// How Chromium makes its key from the Keychain's password, on macOS.
const SALT: &[u8] = b"saltysalt";
const ROUNDS: u32 = 1003;
/// What a value it encrypted starts with, before its ciphertext.
const VERSION: &[u8] = b"v10";
const IV: [u8; 16] = [b' '; 16];

/// The keys given from Keychain, by their item's service and account. Kept
/// while Wren runs so the user is asked once per browser, not per profile.
static GIVEN: LazyLock<Mutex<HashMap<(String, String), BrowserKey>>> =
    LazyLock::new(Mutex::default);

pub fn chromium_key(
    service: &str,
    account: &str,
    _data_folder: &Path,
) -> Result<Option<BrowserKey>, String> {
    let item = (service.to_owned(), account.to_owned());
    // Held while macOS asks, so that two reads ask once between them.
    let mut given = GIVEN
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(key) = given.get(&item) {
        return Ok(Some(key.clone()));
    }
    let Some(password) = keychain_password(service, account)? else {
        return Ok(None);
    };
    let key = derive(&password);
    given.insert(item, key.clone());
    Ok(Some(key))
}

// The key Chromium makes from `password`.
fn derive(password: &[u8]) -> BrowserKey {
    BrowserKey(pbkdf2::pbkdf2_hmac_array::<Sha1, 16>(
        password, SALT, ROUNDS,
    ))
}

pub fn decrypt(key: &BrowserKey, value: &[u8]) -> Option<Vec<u8>> {
    let mut buf = value.strip_prefix(VERSION)?.to_vec();
    let len = cbc::Decryptor::<Aes128>::new(&key.0.into(), &IV.into())
        .decrypt_padded::<Pkcs7>(&mut buf)
        .ok()?
        .len();
    buf.truncate(len);
    Some(buf)
}

// The password of the Keychain's generic password item `service` /
// `account`, which macOS asks the user to let Wren read. None if there is no
// such item, or the user said no. It is read as Chromium reads its own:
// `SecItemCopyMatching` had macOS ask twice for one item.
fn keychain_password(service: &str, account: &str) -> Result<Option<Vec<u8>>, String> {
    let length = |text: &str| u32::try_from(text.len()).map_err(|_| "The name is too long.");
    let mut password_length = 0u32;
    let mut password: *mut c_void = std::ptr::null_mut();
    let status = unsafe {
        SecKeychainFindGenericPassword(
            std::ptr::null(),
            length(service)?,
            service.as_ptr().cast(),
            length(account)?,
            account.as_ptr().cast(),
            &mut password_length,
            &mut password,
            std::ptr::null_mut(),
        )
    };
    match status {
        0 => {
            // `slice::from_raw_parts` requires a non-null pointer even for length 0.
            let bytes = if password.is_null() {
                Vec::new()
            } else {
                let bytes = unsafe {
                    std::slice::from_raw_parts(password.cast::<u8>(), password_length as usize)
                }
                .to_vec();
                unsafe { SecKeychainItemFreeContent(std::ptr::null(), password) };
                bytes
            };
            Ok(Some(bytes))
        }
        ERR_SEC_ITEM_NOT_FOUND
        | ERR_SEC_USER_CANCELED
        | ERR_SEC_AUTH_FAILED
        | ERR_SEC_INTERACTION_NOT_ALLOWED => Ok(None),
        status => Err(format!("The Keychain refused ({status}).")),
    }
}

#[cfg(test)]
mod tests {
    use cbc::cipher::BlockModeEncrypt;

    use super::*;

    // A value encrypted as Chromium does (AES-128-CBC with PKCS #7 padding
    // and a key made from a password as Chromium makes it) decrypts; one of
    // another version does not.
    #[test]
    fn decrypts_what_chromium_encrypts() {
        let key = derive(b"peanuts");
        let plain = b"a cookie's value";
        let mut buf = vec![0u8; plain.len() + 16];
        buf[..plain.len()].copy_from_slice(plain);
        let sealed = cbc::Encryptor::<Aes128>::new(&key.0.into(), &IV.into())
            .encrypt_padded::<Pkcs7>(&mut buf, plain.len())
            .unwrap();
        let mut value = VERSION.to_vec();
        value.extend_from_slice(sealed);
        assert_eq!(decrypt(&key, &value).as_deref(), Some(&plain[..]));
        assert_eq!(decrypt(&key, b"v11whatever"), None);
    }
}
