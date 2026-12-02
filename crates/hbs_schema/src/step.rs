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

/// One scope of a step path.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ScopeSeg {
    File,
    /// The scope of a run suite (ADR 0058): the first segment of the lines of the suite's
    /// `setup` and `teardown`, `suite`, `setup` and `suite`, `teardown`.
    Suite,
    /// The 1-based ordinal of the test in its file.
    Test(u32),
    Setup,
    Teardown,
    /// The 1-based ordinal of the `step` in its test, in file order.
    Step(u32),
    /// The 1-based physical line of a `call` line in the file that holds it. The lines of
    /// the group that call expands sit inside it.
    Call(u32),
    /// The 1-based round of the enclosing `repeat` or `for each`.
    Iter(u32),
}

const SEG_FILE: &str = "file";
const SEG_SUITE: &str = "suite";
const SEG_SETUP: &str = "setup";
const SEG_TEARDOWN: &str = "teardown";
const SEG_TEST: &str = "test";
const SEG_STEP: &str = "step";
const SEG_CALL: &str = "call";
const SEG_ITER: &str = "iter";

impl ScopeSeg {
    /// The text form: `file`, `suite`, `test:<k>`, `setup`, `teardown`, `step:<k>`, `call:<line>`,
    /// `iter:<i>`.
    pub fn as_text(&self) -> String {
        match self {
            ScopeSeg::File => SEG_FILE.to_owned(),
            ScopeSeg::Suite => SEG_SUITE.to_owned(),
            ScopeSeg::Test(ordinal) => format!("{SEG_TEST}:{ordinal}"),
            ScopeSeg::Setup => SEG_SETUP.to_owned(),
            ScopeSeg::Teardown => SEG_TEARDOWN.to_owned(),
            ScopeSeg::Step(ordinal) => format!("{SEG_STEP}:{ordinal}"),
            ScopeSeg::Call(line) => format!("{SEG_CALL}:{line}"),
            ScopeSeg::Iter(round) => format!("{SEG_ITER}:{round}"),
        }
    }

    /// The segment with exactly this text form: the inverse of [`ScopeSeg::as_text`]. The
    /// number is a decimal number without sign and without a leading zero. Only the shape is
    /// checked, not whether a test, step, line or round with that number exists.
    pub fn parse(text: &str) -> Option<ScopeSeg> {
        match text {
            SEG_FILE => return Some(ScopeSeg::File),
            SEG_SUITE => return Some(ScopeSeg::Suite),
            SEG_SETUP => return Some(ScopeSeg::Setup),
            SEG_TEARDOWN => return Some(ScopeSeg::Teardown),
            _ => {}
        }
        let (kind, number) = text.split_once(':')?;
        let number = plain_u32(number)?;
        match kind {
            SEG_TEST => Some(ScopeSeg::Test(number)),
            SEG_STEP => Some(ScopeSeg::Step(number)),
            SEG_CALL => Some(ScopeSeg::Call(number)),
            SEG_ITER => Some(ScopeSeg::Iter(number)),
            _ => None,
        }
    }
}
