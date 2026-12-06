//! The English noun after a count (`ux.md` 13.3): singular at 1, plural otherwise (`1 file`,
//! `0 files`, `2 files`). Korean counts take no plural (`파일 {n}개`), so only the English half
//! of a pair calls it.

/// `one` when `n` is 1, else `many`.
pub const fn english_noun(n: usize, one: &'static str, many: &'static str) -> &'static str {
    if n == 1 { one } else { many }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Catches `1 files` (the plural at 1) and `0 file`.
    #[test]
    fn the_noun_is_singular_at_one_only() {
        let shown: Vec<String> = [0, 1, 2]
            .map(|n| format!("{n} {}", english_noun(n, "file", "files")))
            .to_vec();
        assert_eq!(shown, ["0 files", "1 file", "2 files"]);
    }
}
