//! Authenticated history file format and the per-process history key.

use chacha20poly1305::{
    KeyInit, XChaCha20Poly1305, XNonce,
    aead::{Aead, Generate, Payload},
};
use std::io;
use std::path::Path;

pub const MAGIC: &[u8; 8] = b"CWENC1\0\0";
pub type Key = chacha20poly1305::aead::Key<XChaCha20Poly1305>;
const NONCE_LEN: usize = 24;

#[cfg_attr(not(any(test, target_os = "macos", windows)), allow(dead_code))]
#[derive(Clone)]
pub enum Lookup {
    Found(Key),
    Missing,
    Error(String),
}

pub fn is_encrypted(bytes: &[u8]) -> bool {
    bytes.starts_with(MAGIC)
}

pub fn encrypt(key: &Key, bytes: &[u8]) -> io::Result<Vec<u8>> {
    let nonce = XNonce::try_generate().map_err(io::Error::other)?;
    let ciphertext = XChaCha20Poly1305::new(key)
        .encrypt(
            &nonce,
            Payload {
                msg: bytes,
                aad: MAGIC,
            },
        )
        .map_err(|_| io::Error::other("History encryption failed"))?;
    let mut file = Vec::with_capacity(MAGIC.len() + NONCE_LEN + ciphertext.len());
    file.extend_from_slice(MAGIC);
    file.extend_from_slice(&nonce);
    file.extend_from_slice(&ciphertext);
    Ok(file)
}

pub fn decrypt(key: &Key, bytes: &[u8]) -> io::Result<Vec<u8>> {
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "History authentication failed");
    let body = bytes.strip_prefix(MAGIC).ok_or_else(invalid)?;
    let (nonce, ciphertext) = body.split_at_checked(NONCE_LEN).ok_or_else(invalid)?;
    let nonce = <&XNonce>::try_from(nonce).map_err(|_| invalid())?;
    XChaCha20Poly1305::new(key)
        .decrypt(
            nonce,
            Payload {
                msg: ciphertext,
                aad: MAGIC,
            },
        )
        .map_err(|_| invalid())
}

#[cfg(all(not(test), any(target_os = "macos", windows)))]
pub fn key(dir: &Path, can_create: impl FnOnce() -> io::Result<bool>) -> Option<Lookup> {
    use std::sync::Mutex;
    static CACHE: Mutex<Option<Lookup>> = Mutex::new(None);

    let mut cache = CACHE.lock().unwrap();
    let lookup = cache.get_or_insert_with(|| match platform::fetch(dir) {
        Ok(Some(key)) => Lookup::Found(key),
        Ok(None) => Lookup::Missing,
        Err(error) => Lookup::Error(error.to_string()),
    });
    if matches!(lookup, Lookup::Missing) {
        match can_create() {
            Ok(true) => {
                *lookup = match create_key(dir) {
                    Ok(key) => Lookup::Found(key),
                    Err(error) => Lookup::Error(error.to_string()),
                };
            }
            Ok(false) => {}
            Err(error) => return Some(Lookup::Error(error.to_string())),
        }
    }
    Some(lookup.clone())
}

#[cfg(all(not(test), any(target_os = "macos", windows)))]
fn create_key(dir: &Path) -> io::Result<Key> {
    let key = Key::try_generate().map_err(io::Error::other)?;
    platform::save(dir, &key)?;
    Ok(key)
}

#[cfg(all(not(test), not(any(target_os = "macos", windows))))]
pub fn key(_dir: &Path, _can_create: impl FnOnce() -> io::Result<bool>) -> Option<Lookup> {
    // shortcut: no key store on this OS, history stays plaintext; add Secret Service when Linux ships.
    None
}

#[cfg(all(target_os = "macos", not(test)))]
mod platform {
    use super::*;
    use security_framework::passwords::{get_generic_password, set_generic_password};

    const SERVICE: &str = "local.copywheel.history";
    const ACCOUNT: &str = "history-key";
    const ERR_SEC_ITEM_NOT_FOUND: i32 = -25300;

    pub fn fetch(_dir: &Path) -> io::Result<Option<Key>> {
        match get_generic_password(SERVICE, ACCOUNT) {
            Ok(bytes) => Key::try_from(bytes.as_slice())
                .map(Some)
                .map_err(|_| io::ErrorKind::InvalidData.into()),
            Err(error) if error.code() == ERR_SEC_ITEM_NOT_FOUND => Ok(None),
            Err(error) => Err(io::Error::other(error)),
        }
    }

    pub fn save(_dir: &Path, key: &Key) -> io::Result<()> {
        set_generic_password(SERVICE, ACCOUNT, key).map_err(io::Error::other)
    }
}

#[cfg(all(windows, not(test)))]
mod platform {
    use super::*;
    use std::fs;
    use windows::Win32::Foundation::{HLOCAL, LocalFree};
    use windows::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
    };
    use windows::core::PCWSTR;

    pub fn fetch(dir: &Path) -> io::Result<Option<Key>> {
        let path = dir.join("history.key");
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.is_file() => {}
            Ok(_) => return Err(io::ErrorKind::InvalidData.into()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        }
        let bytes = transform(&fs::read(path)?, false)?;
        Key::try_from(bytes.as_slice())
            .map(Some)
            .map_err(|_| io::ErrorKind::InvalidData.into())
    }

    pub fn save(dir: &Path, key: &Key) -> io::Result<()> {
        let bytes = transform(key, true)?;
        crate::store::replace_private_file(&dir.join("history.key"), &bytes)
    }

    fn transform(bytes: &[u8], protect: bool) -> io::Result<Vec<u8>> {
        let input = CRYPT_INTEGER_BLOB {
            cbData: u32::try_from(bytes.len()).map_err(io::Error::other)?,
            pbData: bytes.as_ptr().cast_mut(),
        };
        let mut output = CRYPT_INTEGER_BLOB::default();
        // DPAPI reads the input and transfers ownership of the output to the caller.
        unsafe {
            if protect {
                CryptProtectData(
                    &input,
                    PCWSTR::null(),
                    None,
                    None,
                    None,
                    CRYPTPROTECT_UI_FORBIDDEN,
                    &mut output,
                )
            } else {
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
            .map_err(io::Error::other)?;
            if output.pbData.is_null() {
                return Err(io::ErrorKind::InvalidData.into());
            }
            let bytes = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
            let _ = LocalFree(Some(HLOCAL(output.pbData.cast())));
            Ok(bytes)
        }
    }
}

#[cfg(test)]
thread_local! {
    pub static TEST_KEY: std::cell::RefCell<Option<Lookup>> = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
pub fn key(_dir: &Path, can_create: impl FnOnce() -> io::Result<bool>) -> Option<Lookup> {
    TEST_KEY.with_borrow_mut(|lookup| {
        if matches!(lookup, Some(Lookup::Missing)) {
            match can_create() {
                Ok(true) => *lookup = Some(Lookup::Found([1; 32].into())),
                Ok(false) => {}
                Err(error) => return Some(Lookup::Error(error.to_string())),
            }
        }
        lookup.clone()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_cipher_authenticates_contents_and_key() {
        let key = [1; 32].into();
        let mut encrypted = encrypt(&key, b"clipboard").unwrap();
        assert!(is_encrypted(&encrypted));
        assert_eq!(decrypt(&key, &encrypted).unwrap(), b"clipboard");
        assert_ne!(encrypted, encrypt(&key, b"clipboard").unwrap());
        assert!(decrypt(&[2; 32].into(), &encrypted).is_err());
        *encrypted.last_mut().unwrap() ^= 1;
        assert!(decrypt(&key, &encrypted).is_err());
        assert!(decrypt(&key, MAGIC).is_err());
    }
}
