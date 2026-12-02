//! The regular expressions of `calc.matches`, `calc.capture_number` and `calc.capture_int`
//! (`hbs_catalog.md`, "계산 코드 명령 팩 `calc`", 정규식; ADR 0059 5). The crate is `regex`:
//! linear time in the text, no backreferences and no look-around; its syntax is the syntax of
//! that crate's version, with the features `Cargo.toml` names. This crate alone names it (the
//! gate's policy `regex-only-in-calc`).

use regex::{Regex, RegexBuilder};

use crate::calc::Failure;

/// The most bytes the compiled form of one pattern may take (a code constant, no setting). A
/// pattern beyond it is [`Failure::PatternInvalid`], as one that does not compile. A device line
/// pattern is a few dozen bytes; the crate's own default is ten times this.
pub const PATTERN_SIZE_MAX: usize = 1 << 20;

/// `pattern` compiled within [`PATTERN_SIZE_MAX`], or [`Failure::PatternInvalid`].
pub fn compile(pattern: &str) -> Result<Regex, Failure> {
    RegexBuilder::new(pattern)
        .size_limit(PATTERN_SIZE_MAX)
        .build()
        .map_err(|_| Failure::PatternInvalid)
}

/// Whether `pattern` matches anywhere in `text` (not anchored at either end: the language's
/// `matches` is another grammar).
pub fn matches(text: &str, pattern: &str) -> Result<bool, Failure> {
    Ok(compile(pattern)?.is_match(text))
}

/// The text of the one capture group of `pattern` in its first match in `text`. A pattern with
/// another number of capture groups is [`Failure::PatternInvalid`]; no match, or a match the
/// group takes no part in, is [`Failure::NoCapture`].
pub fn captured<'t>(text: &'t str, pattern: &str) -> Result<&'t str, Failure> {
    let compiled = compile(pattern)?;
    // The count includes the implicit group of the whole match.
    if compiled.captures_len() != 2 {
        return Err(Failure::PatternInvalid);
    }
    compiled
        .captures(text)
        .and_then(|groups| groups.get(1))
        .map(|group| group.as_str())
        .ok_or(Failure::NoCapture)
}

#[cfg(test)]
mod tests {
    //! The patterns by hand. Each case names the slip it catches.
    use super::*;

    /// A match anywhere is true, none is false; a pattern that does not compile is its own
    /// failure. Slips: the pattern anchored at both ends (the language's `matches`), a broken
    /// pattern taken as "no match" (false).
    #[test]
    fn a_match_anywhere_is_true_and_a_broken_pattern_is_its_own_failure() {
        assert_eq!(matches("STAT VBAT=11900 mV", r"VBAT=\d+"), Ok(true));
        assert_eq!(matches("STAT", "VBAT"), Ok(false));
        assert_eq!(matches("STAT", "("), Err(Failure::PatternInvalid));
        assert_eq!(matches("stat", "(?i)STAT"), Ok(true), "unicode-case");
        assert_eq!(matches("a b", r"\w\s\w"), Ok(true), "unicode-perl");
    }

    /// The first match's one group; a pattern with no group or two groups is invalid; no match
    /// and an optional group outside the match are no capture. Slips: the whole match taken for
    /// the group, the second group taken, the last match taken, an empty text for a group that
    /// took no part.
    #[test]
    fn the_one_group_of_the_first_match_is_captured() {
        assert_eq!(captured("V=1 V=2", r"V=(\d)"), Ok("1"));
        assert_eq!(captured("ID=0042", r"ID=(\d+)"), Ok("0042"));
        assert_eq!(captured("ID=1", r"ID=\d+"), Err(Failure::PatternInvalid));
        assert_eq!(captured("ID=1", r"(I)D=(\d)"), Err(Failure::PatternInvalid));
        assert_eq!(captured("ID=1", r"(?:I)D=(\d)"), Ok("1"));
        assert_eq!(captured("STAT", r"VBAT=(\d+)"), Err(Failure::NoCapture));
        assert_eq!(captured("X", r"X(\d)?"), Err(Failure::NoCapture));
        assert_eq!(captured("X", "(["), Err(Failure::PatternInvalid));
    }

    /// The compiled size is bounded by the code constant: a pattern whose program is beyond it is
    /// refused as invalid, not compiled at any size. Slip: no limit, or the crate's default.
    #[test]
    fn a_pattern_beyond_the_size_limit_is_invalid() {
        assert_eq!(matches("a", r"\w{1000}"), Err(Failure::PatternInvalid));
        assert_eq!(matches("a", r"a{1000}"), Ok(false));
    }
}
