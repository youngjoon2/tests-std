//! A run suite file (contract change P2-C, ADR 0058; `hbs_bench.md` 34): `<name>.suite.toml`
//! with its entries (a test file and its selection), an optional scope file, the stop policy
//! and an optional list of DUT profiles.
//!
//! The types are real. The decoder is a skeleton: it answers the one finding
//! `not-in-this-stage` with the range `0..0` and no value, until package SUITE-N1 fills it and
//! removes the marker.

use hbs_schema::{Decoded, Name, Spanned, StopOn, Tree};
use hbs_text::ByteRange;

use crate::kind::BenchKind;
use crate::read::Findings;

/// The suffix of a suite file's name (`nightly.suite.toml`).
pub const SUITE_SUFFIX: &str = ".suite.toml";

/// One decoded suite file. Paths are as written, relative to the suite file's folder with
/// `/`; resolving them is the caller's (`hbs_files::resolve_sibling`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suite {
    pub name: Name,
    /// `scope`: the `.hbt` file of the suite's scope. `None`: the suite has no scope.
    pub scope: Option<Spanned<String>>,
    /// `stop_on`, in file order. Empty when not written: the suite runs to the end.
    pub stop_on: Vec<StopOn>,
    /// `duts`: the DUT profile files the suite declares. `None` when not written: the run
    /// gives `--dut`.
    pub duts: Option<Vec<Spanned<String>>>,
    /// `[[entry]]`, in file order. Never empty in a decoded value.
    pub entries: Vec<SuiteEntry>,
}

/// One entry of a suite: a test file and the selection the run gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SuiteEntry {
    pub file: Spanned<String>,
    /// `tags`: the meaning of `--tag` for this file.
    pub tags: Vec<Name>,
    /// `test`: ids or titles, the meaning of `--test` for this file.
    pub tests: Vec<String>,
}

/// Decodes the tree of a `<name>.suite.toml`. `expected_name` is the file name without
/// [`SUITE_SUFFIX`], or `None` when the caller does not check the name rule (`hbs_bench.md`
/// 34.1). Skeleton: the finding `not-in-this-stage` and no value.
pub fn decode_suite(tree: &Tree, expected_name: Option<&str>) -> Decoded<Suite> {
    let _ = (tree, expected_name);
    let mut found = Findings::new();
    found.add(
        BenchKind::NotInThisStage,
        ByteRange { start: 0, end: 0 },
        "suite",
    );
    found.finish(None)
}
