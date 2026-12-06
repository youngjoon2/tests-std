//! The words of a size in bytes (ADR 0070 B.5, `ux.md` 13.2): the number of bytes as it is, in
//! one form per language, never a bare `B` or a scaled unit like `KiB`.

use crate::language::Language;

/// `n` bytes in `language`: `{n}바이트`, `{n} bytes`, and `1 byte` (`ux.md` 13.3: English is
/// singular at 1).
pub fn byte_size(language: Language, n: u64) -> String {
    match (language, n) {
        (Language::Korean, n) => format!("{n}바이트"),
        (Language::English, 1) => "1 byte".to_owned(),
        (Language::English, n) => format!("{n} bytes"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Catches `1 bytes`, a bare `B`, a space before `바이트`, or a scaled unit.
    #[test]
    fn a_size_is_its_bytes_in_each_language() {
        assert_eq!(byte_size(Language::English, 0), "0 bytes");
        assert_eq!(byte_size(Language::English, 1), "1 byte");
        assert_eq!(byte_size(Language::English, 2048), "2048 bytes");
        assert_eq!(byte_size(Language::Korean, 1), "1바이트");
        assert_eq!(byte_size(Language::Korean, 2048), "2048바이트");
    }
}
