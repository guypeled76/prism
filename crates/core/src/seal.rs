//! Encryption of what goes to Drive. The key is made on the first device and
//! carried to the others by the user, as a recovery code.

use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use sha2::{Digest, Sha256};

/// Bytes of randomness in a nonce
pub const NONCE: usize = 24;

/// A new code from 16 random bytes, in groups of four to be typed
pub fn code(random: [u8; 16]) -> String {
    let hex: String = random.iter().map(|b| format!("{b:02x}")).collect();
    let groups: Vec<&str> = (0..hex.len()).step_by(4).map(|i| &hex[i..i + 4]).collect();
    groups.join("-")
}

/// The key of a code, however it was typed. `None` if it is not one.
pub fn key(code: &str) -> Option<[u8; 32]> {
    let hex: String = code.chars().filter(|c| !c.is_whitespace() && *c != '-').collect();
    let valid = hex.len() == 32 && hex.bytes().all(|b| b.is_ascii_hexdigit());
    valid.then(|| Sha256::digest(format!("prism-v1:{}", hex.to_lowercase())).into())
}

/// The nonce, then the encrypted text. `name` is bound to it, so that one file
/// cannot stand in for another.
pub fn seal(key: &[u8; 32], nonce: [u8; NONCE], name: &str, text: &str) -> Option<Vec<u8>> {
    let cipher = XChaCha20Poly1305::new(key.into());
    let payload = chacha20poly1305::aead::Payload { msg: text.as_bytes(), aad: name.as_bytes() };
    let sealed = cipher.encrypt(XNonce::from_slice(&nonce), payload).ok()?;
    Some([&nonce[..], &sealed].concat())
}

pub fn open(key: &[u8; 32], name: &str, data: &[u8]) -> Option<String> {
    if data.len() < NONCE {
        return None;
    }
    let (nonce, sealed) = data.split_at(NONCE);
    let cipher = XChaCha20Poly1305::new(key.into());
    let payload = chacha20poly1305::aead::Payload { msg: sealed, aad: name.as_bytes() };
    String::from_utf8(cipher.decrypt(XNonce::from_slice(nonce), payload).ok()?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_code_opens() {
        let code = code([7; 16]);
        assert_eq!(code.len(), 39);
        let right = key(&code.to_uppercase()).unwrap();
        let sealed = seal(&right, [1; NONCE], "a.json", "hello").unwrap();
        assert_eq!(open(&right, "a.json", &sealed).as_deref(), Some("hello"));
        assert_eq!(open(&right, "b.json", &sealed), None);
        assert_eq!(open(&key(&super::code([8; 16])).unwrap(), "a.json", &sealed), None);
        assert_eq!(key("short"), None);
    }
}
