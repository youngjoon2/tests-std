//! The random parts of a new conversation's ticket (contract 59, 6.2 and 6.3): the pipe name's
//! 128 bits and the secret's 256 bits, from the system's preferred random number generator.

use std::io;
use windows::Win32::Security::Cryptography::{BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom};

const DIGITS: &[u8; 16] = b"0123456789abcdef";

/// `digits` lowercase hex digits of new random bytes (`digits` is even).
pub(crate) fn hex(digits: usize) -> io::Result<String> {
    let mut bytes = vec![0_u8; digits / 2];
    // SAFETY: the buffer is writable for its length; no algorithm handle with the system flag.
    let status = unsafe { BCryptGenRandom(None, &mut bytes, BCRYPT_USE_SYSTEM_PREFERRED_RNG) };
    status
        .ok()
        .map_err(|error| io::Error::other(format!("BCryptGenRandom: {}", error.message())))?;
    let mut text = String::with_capacity(digits);
    for byte in bytes {
        text.push(char::from(DIGITS[usize::from(byte >> 4)]));
        text.push(char::from(DIGITS[usize::from(byte & 0x0f)]));
    }
    Ok(text)
}
