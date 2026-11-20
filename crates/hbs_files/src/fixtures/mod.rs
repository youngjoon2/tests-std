//! Hand-made fixtures of contract 23 (S2-C plan C-2), behind the feature `fixtures`. No
//! product path calls them.
//!
//! - [`product_place`]: the product pack place of every test, in either lane (plan W-5).

use std::path::{Path, PathBuf};

/// The product place of the tests: the folder that holds the std pack.
///
/// Until the cutover package S2-CX it is `fixtures/s2/packs/` of the repository, where the
/// stage-2 std pack is staged (plan W-5, `fixtures/README.md`); S2-CX makes it `packs/`. A
/// test that needs the product place takes it from here and never writes the staged path, so
/// the cutover changes this function and no test.
///
/// The repository is the folder two levels above this crate's manifest, the way the tests of
/// `hbs_cli` find it (`crates/hbs_cli/tests/support/mod.rs`): known when the crate is
/// compiled, never looked up when the test runs. Whether the folder exists is not looked at.
pub fn product_place() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("fixtures")
        .join("s2")
        .join("packs")
}
