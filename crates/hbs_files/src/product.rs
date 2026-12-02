//! The check of the product packs (contract change S3-CS, S3-C plan OD-36 (a), gate item I4,
//! `hbs_files.md` 33): the packs this build of the product ships in its product place, with
//! the id, the version and the digest each must have, as code constants, and the functions
//! that give a pack of the product place its state from them. The loader of the registry calls
//! them for every pack of the product place (`load_registry`), and both executables load
//! through that loader, so the command line and the app give one std pack one state (HB-20,
//! views R-8).
//!
//! Two tables (package CALC-N2, ADR 0059 3): [`PRODUCT_PACK_TABLE`] holds the packs whose
//! every listed file this build fixes (std: type files, a CSV map), with their pack digest;
//! [`PRODUCT_PROGRAM_PACKS`] holds the packs that list a program this build makes (calc:
//! `bin/hbs-cmd-calc.exe`), whose bytes differ from build to build and cannot be written in a
//! table, with the digest of their other listed files (the declarations). The program of such a
//! pack must be among its listed files, read as they are; its bytes are in the pack digest the
//! registry and the record name, not in the check.

use hbs_catalog::PackState;
use hbs_schema::{Digest, TypeName};

use crate::digests::pack_digest;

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

/// This build ships std 0.7.1 (the license `MIT OR Apache-2.0`, ADR 0048). Its independent file
/// and pack digests are listed in `fixtures/s7/csv/std.digests`. Older installations require
/// their own build.
pub const PRODUCT_PACK_TABLE: &[ExpectedPack] = &[ExpectedPack {
    id: "std",
    version: "0.7.1",
    digest: "sha256:4d08d5426d064f5d497cb3749b68f7192f614f799fcc9224b451243c317939e9",
}];

/// One pack the product ships in its product place with a program this build makes, as this
/// build expects it (package CALC-N2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExpectedProgramPack {
    /// The manifest's `id`.
    pub id: &'static str,
    /// The manifest's `version`, `major.minor.patch`.
    pub version: &'static str,
    /// The listed files this build makes, as the manifest lists them. Each must be listed and
    /// read; its bytes are not compared.
    pub programs: &'static [&'static str],
    /// The pack digest (`hbs_files.md` 20) over the other listed files, `sha256:<hex>`: the
    /// manifest (which names the files and the programs) and every other file it lists.
    pub declarations: &'static str,
}

/// This build ships calc 1.0.0 (ADR 0059 3): its manifest and its hand computation vectors are
/// `fixtures/s11/calc/` byte for byte; their independent file digests and the digest of the
/// declarations are listed in `fixtures/s11/calc/calc.digests`. Its program is the
/// `hbs-cmd-calc.exe` of this build (crate `hbs_cmd_calc`) at `bin/` in the pack's folder.
pub const PRODUCT_PROGRAM_PACKS: &[ExpectedProgramPack] = &[ExpectedProgramPack {
    id: "calc",
    version: "1.0.0",
    programs: &["bin/hbs-cmd-calc.exe"],
    declarations: "sha256:8677d0e1586b55377e9a25aab3c4761ca66532a277a80a36712c31175d0ba986",
}];

/// The digest the check compares for the pack `id` with these listed files (each path as the
/// manifest lists it, with its file digest): for an id of [`PRODUCT_PROGRAM_PACKS`] the pack
/// digest over the files that are not its programs, `None` when one of its programs is not
/// among the files; for any other id the pack digest over all of them.
pub fn product_digest(id: &TypeName, files: &[(String, Digest)]) -> Option<Digest> {
    let Some(expected) = PRODUCT_PROGRAM_PACKS
        .iter()
        .find(|expected| expected.id == id.as_str())
    else {
        return Some(pack_digest(files));
    };
    let listed = |program: &&str| files.iter().any(|(path, _)| path == program);
    if !expected.programs.iter().all(listed) {
        return None;
    }
    let declarations: Vec<(String, Digest)> = files
        .iter()
        .filter(|(path, _)| !expected.programs.contains(&path.as_str()))
        .cloned()
        .collect();
    Some(pack_digest(&declarations))
}

/// The state of a pack found in the product place: `Product` when an entry of
/// [`PRODUCT_PACK_TABLE`] has its id, its version and its pack digest, or an entry of
/// [`PRODUCT_PROGRAM_PACKS`] its id, its version and the digest of its declarations, byte for
/// byte; `ProductUnverified` otherwise, and when its digest is not known (`None`: a listed file
/// was not read). `digest` is the pack's [`product_digest`]. Nothing else is looked at: not the
/// place's path, not the file names, not a signature.
pub fn product_state(id: &TypeName, version: &str, digest: Option<&Digest>) -> PackState {
    let verified = digest.is_some_and(|digest| {
        PRODUCT_PACK_TABLE.iter().any(|expected| {
            expected.id == id.as_str()
                && expected.version == version
                && expected.digest == digest.as_str()
        }) || PRODUCT_PROGRAM_PACKS.iter().any(|expected| {
            expected.id == id.as_str()
                && expected.version == version
                && expected.declarations == digest.as_str()
        })
    });
    if verified {
        PackState::Product
    } else {
        PackState::ProductUnverified
    }
}
