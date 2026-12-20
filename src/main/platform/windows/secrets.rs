// Windows' side of platform/secrets.rs: a Chromium-based browser stores its
// AES-256 master key base64-encoded in `Local State` under
// `os_crypt.encrypted_key`, prefixed with "DPAPI" and wrapped with the
// current user's DPAPI key (CryptUnprotectData). Each `v10` cookie value is
// "v10" || 12-byte nonce || AES-256-GCM ciphertext + 16-byte tag. `v20`
// (App-Bound Encryption) values cannot be decrypted by unprivileged apps and
// return None cleanly so import left-out counts report accurately.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

use aes_gcm::Aes256Gcm;
use aes_gcm::aead::{Aead, KeyInit};
use windows::Win32::Foundation::{HLOCAL, LocalFree};
use windows::Win32::Security::Cryptography::{
    CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptUnprotectData,
};

const DPAPI_PREFIX: &[u8] = b"DPAPI";
const V10_PREFIX: &[u8] = b"v10";
const NONCE_LEN: usize = 12;
const TAG_LEN: usize = 16;

#[derive(Clone)]
pub struct BrowserKey(Vec<u8>);

impl BrowserKey {
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

// Unwrapped keys cached by data folder so multi-profile imports unwrap once.
static GIVEN: LazyLock<Mutex<HashMap<PathBuf, BrowserKey>>> = LazyLock::new(Mutex::default);

pub fn chromium_key(
    _service: &str,
    _account: &str,
    data_folder: &Path,
) -> Result<Option<BrowserKey>, String> {
    let folder = data_folder.to_path_buf();
    let mut given = GIVEN
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(key) = given.get(&folder) {
        return Ok(Some(key.clone()));
    }
    let text = match fs::read_to_string(data_folder.join("Local State")) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Err("Local State is missing.".into());
        }
        Err(error) => return Err(error.to_string()),
    };
    let state: serde_json::Value =
        serde_json::from_str(&text).map_err(|error| error.to_string())?;
    let Some(encoded) = state["os_crypt"]["encrypted_key"].as_str() else {
        return Err("its cookie key is missing from Local State.".into());
    };
    let Some(decoded) = decode_base64(encoded) else {
        return Err("its cookie key is malformed.".into());
    };
    let Some(protected) = decoded.strip_prefix(DPAPI_PREFIX) else {
        return Err("its cookie key uses an unsupported format.".into());
    };
    let Some(plain) = dpapi_unprotect(protected) else {
        return Err("its cookie key could not be unwrapped.".into());
    };
    let key = BrowserKey(plain);
    given.insert(folder, key.clone());
    Ok(Some(key))
}

pub fn decrypt(key: &BrowserKey, value: &[u8]) -> Option<Vec<u8>> {
    let rest = value.strip_prefix(V10_PREFIX)?;
    if rest.len() < NONCE_LEN + TAG_LEN {
        return None;
    }
    let cipher = Aes256Gcm::new_from_slice(&key.0).ok()?;
    let (nonce, ciphertext) = rest.split_at(NONCE_LEN);
    let nonce: &[u8; NONCE_LEN] = nonce.try_into().ok()?;
    cipher.decrypt(nonce.into(), ciphertext).ok()
}

fn dpapi_unprotect(protected: &[u8]) -> Option<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: u32::try_from(protected.len()).ok()?,
        pbData: protected.as_ptr().cast_mut(),
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptUnprotectData(
            &input,
            None,
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )
    }
    .ok()?;
    if output.pbData.is_null() {
        return None;
    }
    let bytes =
        unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize) }.to_vec();
    let _ = unsafe { LocalFree(Some(HLOCAL(output.pbData.cast()))) };
    Some(bytes)
}

fn decode_base64(input: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut buf = 0u32;
    let mut bits = 0u8;
    let mut padding = 0u8;
    for byte in input.bytes() {
        if byte.is_ascii_whitespace() {
            continue;
        }
        if byte == b'=' {
            padding += 1;
            if padding > 2 {
                return None;
            }
            continue;
        }
        if padding > 0 {
            return None;
        }
        let val = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        buf = (buf << 6) | u32::from(val);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
            buf &= (1 << bits) - 1;
        }
    }
    (bits < 6 && buf == 0).then_some(out)
}

#[cfg(test)]
mod tests {
    use windows::Win32::Security::Cryptography::CryptProtectData;

    use super::*;

    fn dpapi_protect(plain: &[u8]) -> Vec<u8> {
        let input = CRYPT_INTEGER_BLOB {
            cbData: plain.len() as u32,
            pbData: plain.as_ptr().cast_mut(),
        };
        let mut output = CRYPT_INTEGER_BLOB::default();
        unsafe {
            CryptProtectData(
                &input,
                None,
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        }
        .unwrap();
        let bytes =
            unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize) }.to_vec();
        let _ = unsafe { LocalFree(Some(HLOCAL(output.pbData.cast()))) };
        bytes
    }

    fn encode_base64(bytes: &[u8]) -> String {
        const TABLE: &[u8; 64] =
            b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut out = String::new();
        for chunk in bytes.chunks(3) {
            let b0 = u32::from(chunk[0]);
            let b1 = u32::from(*chunk.get(1).unwrap_or(&0));
            let b2 = u32::from(*chunk.get(2).unwrap_or(&0));
            let triple = (b0 << 16) | (b1 << 8) | b2;
            out.push(TABLE[((triple >> 18) & 0x3f) as usize] as char);
            out.push(TABLE[((triple >> 12) & 0x3f) as usize] as char);
            out.push(if chunk.len() > 1 {
                TABLE[((triple >> 6) & 0x3f) as usize] as char
            } else {
                '='
            });
            out.push(if chunk.len() > 2 {
                TABLE[(triple & 0x3f) as usize] as char
            } else {
                '='
            });
        }
        out
    }

    #[test]
    fn decodes_standard_base64() {
        assert_eq!(decode_base64("RFBBUEk=").as_deref(), Some(&b"DPAPI"[..]));
        assert_eq!(decode_base64("Zm9v\nYmFy").as_deref(), Some(&b"foobar"[..]));
        assert_eq!(decode_base64("not!valid"), None);
        assert_eq!(decode_base64("AA==="), None);
        assert_eq!(decode_base64("AB=="), None);
    }

    #[test]
    fn decrypts_v10_and_skips_v20_or_tampered() {
        let raw_key = [0x42u8; 32];
        let key = BrowserKey(raw_key.to_vec());
        let cipher = Aes256Gcm::new_from_slice(&raw_key).unwrap();
        let nonce = [7u8; NONCE_LEN];
        let plain = b"session=abc123";
        let sealed = cipher.encrypt((&nonce).into(), &plain[..]).unwrap();

        let mut v10 = V10_PREFIX.to_vec();
        v10.extend_from_slice(&nonce);
        v10.extend_from_slice(&sealed);
        assert_eq!(decrypt(&key, &v10).as_deref(), Some(&plain[..]));

        let mut v20 = b"v20".to_vec();
        v20.extend_from_slice(&nonce);
        v20.extend_from_slice(&sealed);
        assert_eq!(decrypt(&key, &v20), None);

        let mut tampered = v10.clone();
        *tampered.last_mut().unwrap() ^= 1;
        assert_eq!(decrypt(&key, &tampered), None);
        assert_eq!(decrypt(&key, b"v10short"), None);
    }

    #[test]
    fn unwraps_dpapi_key_from_local_state() {
        let raw_key = [0x19u8; 32];
        let mut blob = DPAPI_PREFIX.to_vec();
        blob.extend_from_slice(&dpapi_protect(&raw_key));
        let encoded = encode_base64(&blob);

        let mut nonce = [0u8; 8];
        getrandom::fill(&mut nonce).unwrap();
        let hex: String = nonce.iter().map(|b| format!("{b:02x}")).collect();
        let dir = std::env::temp_dir().join(format!("wren-secrets-test-{hex}"));
        fs::create_dir(&dir).unwrap();
        fs::write(
            dir.join("Local State"),
            serde_json::json!({ "os_crypt": { "encrypted_key": encoded } }).to_string(),
        )
        .unwrap();

        let key = chromium_key("", "", &dir).unwrap().unwrap();
        let _ = fs::remove_dir_all(&dir);
        assert_eq!(key.bytes(), &raw_key);
    }

    #[test]
    fn reports_missing_local_state_as_error_not_refusal() {
        let missing = std::env::temp_dir().join("wren-secrets-missing-dir-9999");
        assert!(chromium_key("", "", &missing).is_err());
    }
}
