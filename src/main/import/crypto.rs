// Pure-Rust hashes and ciphers for opening what another browser keeps on disk
// (import/).

use aes::{Aes128, Aes192, Aes256};
use cbc::cipher::{
    BlockCipherDecrypt, BlockModeDecrypt, KeyIvInit,
    block_padding::{NoPadding, Pkcs7},
};
use hmac::{EagerHash, Hmac, KeyInit, Mac};
use sha2::{Sha256, Sha512};

/// A hash, for HMAC, PBKDF2 and HKDF.
#[derive(Clone, Copy, Debug)]
pub enum Hash {
    Sha256,
    Sha512,
}

fn hmac_with<D: EagerHash>(key: &[u8], parts: &[&[u8]]) -> Vec<u8> {
    let mut mac = Hmac::<D>::new_from_slice(key).expect("HMAC accepts keys of any length");
    for part in parts {
        mac.update(part);
    }
    mac.finalize().into_bytes().to_vec()
}

/// The HMAC of `parts`, one after another, with `key`.
pub fn hmac(hash: Hash, key: &[u8], parts: &[&[u8]]) -> Vec<u8> {
    match hash {
        Hash::Sha256 => hmac_with::<Sha256>(key, parts),
        Hash::Sha512 => hmac_with::<Sha512>(key, parts),
    }
}

/// `length` bytes of PBKDF2 of `password` with `salt`; None if `rounds` is 0.
pub fn pbkdf2(
    hash: Hash,
    password: &[u8],
    salt: &[u8],
    rounds: u32,
    length: usize,
) -> Option<Vec<u8>> {
    if rounds == 0 {
        return None;
    }
    let mut derived = vec![0u8; length];
    match hash {
        Hash::Sha256 => pbkdf2::pbkdf2_hmac::<Sha256>(password, salt, rounds, &mut derived),
        Hash::Sha512 => pbkdf2::pbkdf2_hmac::<Sha512>(password, salt, rounds, &mut derived),
    }
    Some(derived)
}

/// `length` bytes of HKDF (RFC 5869) of `input`, with `salt` and `info`.
pub fn hkdf(hash: Hash, input: &[u8], salt: &[u8], info: &[u8], length: usize) -> Vec<u8> {
    let key = hmac(hash, salt, &[input]);
    let mut out = Vec::with_capacity(length);
    let mut block = Vec::new();
    let mut counter = 1u8;
    while out.len() < length {
        block = hmac(hash, &key, &[&block, info, &[counter]]);
        out.extend_from_slice(&block);
        counter = counter.wrapping_add(1);
    }
    out.truncate(length);
    out
}

fn decrypt_with<C>(key: &[u8], iv: &[u8; 16], data: &[u8], padded: bool) -> Option<Vec<u8>>
where
    C: BlockCipherDecrypt,
    cbc::Decryptor<C>: KeyIvInit + BlockModeDecrypt,
{
    let decryptor = cbc::Decryptor::<C>::new_from_slices(key, iv).ok()?;
    let mut buf = data.to_vec();
    let len = if padded {
        decryptor.decrypt_padded::<Pkcs7>(&mut buf).ok()?.len()
    } else {
        decryptor.decrypt_padded::<NoPadding>(&mut buf).ok()?.len()
    };
    buf.truncate(len);
    Some(buf)
}

/// `data` decrypted with AES in CBC mode, its key 16, 24 or 32 bytes, and
/// its PKCS #7 padding taken off if `padded`; None if `key` does not open
/// it.
pub fn decrypt_aes_cbc(key: &[u8], iv: &[u8; 16], data: &[u8], padded: bool) -> Option<Vec<u8>> {
    match key.len() {
        16 => decrypt_with::<Aes128>(key, iv, data, padded),
        24 => decrypt_with::<Aes192>(key, iv, data, padded),
        32 => decrypt_with::<Aes256>(key, iv, data, padded),
        _ => None,
    }
}

#[cfg(test)]
fn encrypt_with<C>(key: &[u8], iv: &[u8; 16], data: &[u8], padded: bool) -> Option<Vec<u8>>
where
    C: cbc::cipher::BlockCipherEncrypt,
    cbc::Encryptor<C>: KeyIvInit + cbc::cipher::BlockModeEncrypt,
{
    use cbc::cipher::BlockModeEncrypt;
    let encryptor = cbc::Encryptor::<C>::new_from_slices(key, iv).ok()?;
    let mut buf = vec![0u8; data.len() + if padded { 16 } else { 0 }];
    buf[..data.len()].copy_from_slice(data);
    let len = if padded {
        encryptor
            .encrypt_padded::<Pkcs7>(&mut buf, data.len())
            .ok()?
            .len()
    } else {
        encryptor
            .encrypt_padded::<NoPadding>(&mut buf, data.len())
            .ok()?
            .len()
    };
    buf.truncate(len);
    Some(buf)
}

/// `data` encrypted as `decrypt_aes_cbc` decrypts it, to test what reads it.
#[cfg(test)]
pub fn encrypt_aes_cbc(key: &[u8], iv: &[u8; 16], data: &[u8], padded: bool) -> Option<Vec<u8>> {
    match key.len() {
        16 => encrypt_with::<Aes128>(key, iv, data, padded),
        24 => encrypt_with::<Aes192>(key, iv, data, padded),
        32 => encrypt_with::<Aes256>(key, iv, data, padded),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(text: &str) -> Vec<u8> {
        (0..text.len())
            .step_by(2)
            .map(|at| u8::from_str_radix(&text[at..at + 2], 16).unwrap())
            .collect()
    }

    // RFC 5869's first test case.
    #[test]
    fn hkdf_is_rfc_5869s() {
        let okm = hkdf(
            Hash::Sha256,
            &[0x0b; 22],
            &hex("000102030405060708090a0b0c"),
            &hex("f0f1f2f3f4f5f6f7f8f9"),
            42,
        );
        assert_eq!(
            okm,
            hex(
                "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865"
            )
        );
    }

    // RFC 4231's second test case, its message given in two parts.
    #[test]
    fn hmac_takes_its_parts_in_order() {
        let mac = hmac(
            Hash::Sha256,
            b"Jefe",
            &[b"what do ya want ", b"for nothing?"],
        );
        assert_eq!(
            mac,
            hex("5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843")
        );
    }
}
