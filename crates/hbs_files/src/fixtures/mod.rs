//! Hand-made fixtures of contract 23 (S2-C plan C-2), behind the feature `fixtures`. No
//! product path calls them.
//!
//! - [`product_place`]: the product pack place of every test, in either lane (plan W-5).
//! - [`example_project`]: the folder of the example project of design 14
//!   (`fixtures/s2/example/`), the one project folder of both lanes (plan section 2 item 3).
//! - [`demo_project`]: the folder of the demo project of contract 30 (`fixtures/s2/demo/`),
//!   whose project place holds the pack `demo`.
//! - The two image files of the example project, embedded ([`ELF_ECU_A`], [`ELF_ECU_B`]),
//!   with their digests and the segments `image_segments` must give for them.
//! - [`zip`]: zip bytes made by hand for the pack archive (ADR 0060).

pub mod zip;

use std::path::{Path, PathBuf};

use hbs_schema::{AddressRange, Digest};

use crate::image::{ImageFormat, ImageSegments};

/// `fixtures/s2/example/build/ecu_a/app.elf`: 100 bytes, an ELF32 little-endian header, one
/// program header of type load and 16 bytes it loads at `0x08000000`.
pub const ELF_ECU_A: &[u8] = include_bytes!("../../../../fixtures/s2/example/build/ecu_a/app.elf");
/// `fixtures/s2/example/build/ecu_b/app.elf`: `ecu_a`'s image with another 13th data byte.
pub const ELF_ECU_B: &[u8] = include_bytes!("../../../../fixtures/s2/example/build/ecu_b/app.elf");

/// The product place of the tests: the folder that holds the std pack.
///
/// It is `packs/` of the repository, the product data the product ships (`fixtures/README.md`
/// rule 1). Until the cutover package S2-CX the stage-2 std pack was staged elsewhere (plan
/// W-5); a test that needs the product place takes it from here and never writes the path. So
/// the cutover changed this function, and in the tests of other crates only path labels: those
/// of the digest files `std.txt` and `types.txt` in `hbs_catalog`'s `tests/std_files` and
/// `tests/type_file` (`fixtures/README.md` addendum 1, S2-C decisions 24 item 3 and 52).
///
/// The repository is the folder two levels above this crate's manifest, the folder the tests
/// of `hbs_cli` find (`crates/hbs_cli/tests/support/mod.rs`): known when the crate is compiled,
/// never looked up when the test runs. Whether the folder exists is not looked at. The path is
/// absolute and has no `..` segment, so it is a path `find_project` takes.
pub fn product_place() -> PathBuf {
    repository().join("packs")
}

/// The pinned std 0.3.0 input of the frozen stage 2 and 3 records.
pub fn frozen_product_place() -> PathBuf {
    repository().join("fixtures/s4/frozen-product/packs")
}

/// The folder of the example project, `fixtures/s2/example/` of the repository, found as
/// [`product_place`] finds its folder. A test that writes copies it into a scratch folder
/// first; nothing writes into it.
pub fn example_project() -> PathBuf {
    repository().join("fixtures").join("s2").join("example")
}

/// The folder of the demo project, `fixtures/s2/demo/` of the repository (contract 30), found
/// as [`product_place`] finds its folder. Its project place holds the pack `demo`. A test that
/// writes copies it into a scratch folder first; nothing writes into it.
pub fn demo_project() -> PathBuf {
    repository().join("fixtures").join("s2").join("demo")
}

/// The digest of `ecu_a`'s image.
pub fn digest_elf_ecu_a() -> Digest {
    known("aa3fc0bce1e1f8411e9e9a187f179e272e38b49d417eef0f13d48bb9c7ea180f")
}

/// The digest of `ecu_b`'s image.
pub fn digest_elf_ecu_b() -> Digest {
    known("0fd0869db1f75d4ca9835c11e71f209bd20a1c59b7400abb9722d2fd672abc43")
}

/// The segments of either image: one ELF load segment of 16 bytes at the physical address
/// `0x08000000`.
pub fn segments_elf_ecu() -> ImageSegments {
    ImageSegments {
        format: ImageFormat::Elf,
        segments: vec![AddressRange {
            first: 0x0800_0000,
            last: 0x0800_000F,
        }],
    }
}

/// The folder two levels above this crate's manifest folder, formed by taking parents, so
/// that no `..` segment is written.
fn repository() -> PathBuf {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    match manifest.ancestors().nth(2) {
        Some(repository) => repository.to_path_buf(),
        None => panic!(
            "hbs_files::fixtures: the manifest folder {} has no folder two levels up",
            manifest.display()
        ),
    }
}

fn known(hex: &str) -> Digest {
    let text = format!("sha256:{hex}");
    match Digest::new(&text) {
        Some(digest) => digest,
        None => panic!("hbs_files::fixtures: `{text}` is not a digest"),
    }
}

/// Frozen std still supplies the same declarations. The current executable verifies only its shipped revision.
pub fn assert_archived_registry(actual: &hbs_catalog::Registry, historical: hbs_catalog::Registry) {
    let mut packs = historical.packs().to_vec();
    let Some(std) = packs.iter_mut().find(|p| p.id.as_str() == "std") else {
        panic!("frozen registry is missing std");
    };
    std.state = hbs_catalog::PackState::ProductUnverified;
    assert_eq!(actual.packs(), packs);
    assert_eq!(actual.types(), historical.types());
    assert_eq!(actual.units(), historical.units());
    assert_eq!(actual.pack_units(), historical.pack_units());
    assert_eq!(actual.pins(), historical.pins());
    assert_eq!(actual.commands(), historical.commands());
    assert_eq!(actual.problems(), historical.problems());
    assert_eq!(actual.vendors(), historical.vendors());
}
