//! Content digests and step references.

use crate::name::plain_u32;

/// An opaque content digest. The text form is `sha256:` followed by 64 lowercase hex digits.
///
/// The pure layer compares, stores and prints digests. It never computes one, and holding
/// one says nothing about whether anyone checked it against bytes.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Digest(String);

const DIGEST_PREFIX: &str = "sha256:";
const DIGEST_HEX_LEN: usize = 64;

impl Digest {
    /// The digest with exactly this text form. `None` when the text does not have the shape;
    /// only the shape is checked.
    pub fn new(text: &str) -> Option<Digest> {
        let hex = text.strip_prefix(DIGEST_PREFIX)?;
        let shaped = hex.len() == DIGEST_HEX_LEN
            && hex
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
        shaped.then(|| Digest(text.to_owned()))
    }

    /// The whole text form.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The 64 hex digits, without the algorithm prefix.
    pub fn hex(&self) -> &str {
        &self.0[DIGEST_PREFIX.len()..]
    }
}

/// Names one plan node across processes and in the record.
///
/// `input` is the digest of the file that holds the line, `line` the 1-based physical line,
/// `path` the scopes around the node from the outside in. A step reference is a name: it
/// is not resolved here, and nothing says that it resolves in a document at hand.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct StepRef {
    pub input: Digest,
    pub line: u32,
    pub path: Vec<ScopeSeg>,
}

/// One scope of a step path. Step, group and repeat segments arrive with a later contract.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ScopeSeg {
    File,
    /// The 1-based ordinal of the test in its file.
    Test(u32),
    Setup,
    Teardown,
}

const SEG_FILE: &str = "file";
const SEG_SETUP: &str = "setup";
const SEG_TEARDOWN: &str = "teardown";
const SEG_TEST_PREFIX: &str = "test:";

impl ScopeSeg {
    /// The text form: `file`, `test:<k>`, `setup`, `teardown`.
    pub fn as_text(&self) -> String {
        match self {
            ScopeSeg::File => SEG_FILE.to_owned(),
            ScopeSeg::Test(ordinal) => format!("{SEG_TEST_PREFIX}{ordinal}"),
            ScopeSeg::Setup => SEG_SETUP.to_owned(),
            ScopeSeg::Teardown => SEG_TEARDOWN.to_owned(),
        }
    }

    /// The segment with exactly this text form: the inverse of [`ScopeSeg::as_text`]. The
    /// ordinal is a decimal number without sign and without a leading zero. Only the shape is
    /// checked, not whether a test with that ordinal exists.
    pub fn parse(text: &str) -> Option<ScopeSeg> {
        match text {
            SEG_FILE => Some(ScopeSeg::File),
            SEG_SETUP => Some(ScopeSeg::Setup),
            SEG_TEARDOWN => Some(ScopeSeg::Teardown),
            _ => text
                .strip_prefix(SEG_TEST_PREFIX)
                .and_then(plain_u32)
                .map(ScopeSeg::Test),
        }
    }
}
