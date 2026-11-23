//! The check of the product packs (contract change S3-CS, S3-C plan OD-36 (a), gate item I4,
//! `hbs_files.md` 33): the packs this build of the product ships in its product place, with
//! the id, the version and the pack digest each must have, as a code constant, and the one
//! function that gives a pack of the product place its state from it. The loader of the
//! registry calls it for every pack of the product place (`load_registry`), and both
//! executables load through that loader, so the command line and the app give one std pack one
//! state (HB-20, views R-8).

use hbs_catalog::PackState;
use hbs_schema::{Digest, TypeName};

/// One pack the product ships in its product place, as this build expects it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExpectedPack {
    /// The manifest's `id`.
    pub id: &'static str,
    /// The manifest's `version`, `major.minor.patch`.
    pub version: &'static str,
    /// The pack digest over its listed files (`hbs_files.md` 20), `sha256:<hex>`.
    pub digest: &'static str,
}

/// The product packs of this build. The digest of `std` is the pack digest of `packs/std/` as
/// `fixtures/s2/digests/registry.txt` hashes it by hand (block `pack std 0.3.0`, computed with
/// `sha256sum` and `Get-FileHash`); a change of a listed std file changes it, and this table
/// changes with the file in the same commit.
pub const PRODUCT_PACK_TABLE: &[ExpectedPack] = &[ExpectedPack {
    id: "std",
    version: "0.3.0",
    digest: "sha256:6f939e5a06bfba8cd2b2597e22902e12956425634f41dd7569624faa3c83624a",
}];

/// The state of a pack found in the product place: `Product` when an entry of
/// [`PRODUCT_PACK_TABLE`] has its id, its version and its pack digest, byte for byte;
/// `ProductUnverified` otherwise, and when its digest is not known (`None`: a listed file was
/// not read). Nothing else is looked at: not the place's path, not the file names, not a
/// signature.
pub fn product_state(id: &TypeName, version: &str, digest: Option<&Digest>) -> PackState {
    let verified = digest.is_some_and(|digest| {
        PRODUCT_PACK_TABLE.iter().any(|expected| {
            expected.id == id.as_str()
                && expected.version == version
                && expected.digest == digest.as_str()
        })
    });
    if verified {
        PackState::Product
    } else {
        PackState::ProductUnverified
    }
}
