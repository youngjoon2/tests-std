//! The demo project of contract 30 (`fixtures/s2/demo/`, `docs/interfaces/demo-pack.md`): the
//! digest of the exact bytes of each of its eight files equals its block in
//! `fixtures/s2/digests/demo.txt` and the owner's digest fixture; the two hashed blocks are the
//! digests of their texts and of `pack_digest` and `registry_content_digest` over the
//! fixtures; the TOML files are TOML that `parse_toml` reads; the embedded texts are the bytes
//! in the demo project's folder; and the project root and project pack place of a test file
//! of the demo project hold the pack `demo`.

use hbs_bench::fixtures::{
    TEXT_DUT_RIG_A, TEXT_MANIFEST_DEMO, TEXT_PROJECT_DEMO, TEXT_SIM_RIG_A, digest_dut_rig_a,
    digest_manifest_demo, digest_project_demo, digest_sim_rig_a,
};
use hbs_catalog::fixtures::{
    TEXT_DEMO_FAN_TYPE, TEXT_DIGESTS_DEMO, demo_pack_entry, demo_snapshot, digest_demo_fan_type,
    digest_demo_pack, digest_demo_registry, digest_std_pack,
};
use hbs_files::fixtures::demo_project;
use hbs_files::{
    digest, find_project, pack_digest, parse_toml, project_pack_place, registry_content_digest,
};
use hbs_schema::Digest;
use hbs_schema::fixtures::type_name;
use hbs_script::fixtures::{
    TEXT_DEMO_FAN, TEXT_DEMO_FAN_LIMIT, TEXT_DEMO_SPIN_UP, digest_demo_fan, digest_demo_fan_limit,
    digest_demo_spin_up,
};

use crate::support::{DigestBlock, digest_blocks};

/// The eight files of `demo.txt`, in its order: the path below `fixtures/s2/demo/`, the
/// embedded text of the owner, the owner's digest fixture.
fn files() -> [(&'static str, &'static str, Digest); 8] {
    [
        ("hbstudio.toml", TEXT_PROJECT_DEMO, digest_project_demo()),
        (
            ".hbstudio/packs/demo/pack.toml",
            TEXT_MANIFEST_DEMO,
            digest_manifest_demo(),
        ),
        (
            ".hbstudio/packs/demo/types/fan.type.toml",
            TEXT_DEMO_FAN_TYPE,
            digest_demo_fan_type(),
        ),
        (
            ".hbstudio/packs/demo/commands/fan.hbt",
            TEXT_DEMO_SPIN_UP,
            digest_demo_spin_up(),
        ),
        ("duts/rig_a.dut.toml", TEXT_DUT_RIG_A, digest_dut_rig_a()),
        ("duts/rig_a.sim.toml", TEXT_SIM_RIG_A, digest_sim_rig_a()),
        ("tests/fan.hbt", TEXT_DEMO_FAN, digest_demo_fan()),
        (
            "tests/fan_limit.hbt",
            TEXT_DEMO_FAN_LIMIT,
            digest_demo_fan_limit(),
        ),
    ]
}

fn block<'b>(blocks: &'b [DigestBlock], label: &str) -> &'b DigestBlock {
    blocks
        .iter()
        .find(|block| block.label == label)
        .unwrap_or_else(|| panic!("no block `{label}`"))
}

#[test]
fn every_file_of_the_demo_project_has_the_digest_of_demo_txt() {
    assert!(!TEXT_DIGESTS_DEMO.contains('\r') && TEXT_DIGESTS_DEMO.ends_with('\n'));
    let blocks = digest_blocks(TEXT_DIGESTS_DEMO);
    assert_eq!(blocks.len(), 10);
    for (listed, (path, text, fixture)) in blocks.iter().zip(files()) {
        assert_eq!(listed.label, format!("fixtures/s2/demo/{path}"));
        assert!(listed.text.is_empty(), "{path}");
        assert_eq!(digest(text.as_bytes()), listed.digest, "{path}");
        assert_eq!(fixture, listed.digest, "{path}");
    }
}

/// The two hashed blocks: each value is the digest of its text, and the function of the block
/// gives it from the fixtures: `pack_digest` over the pack's three listed files, and
/// `registry_content_digest` over both selected packs and the project's pin.
#[test]
fn the_pack_and_registry_digests_of_the_demo_project_are_their_functions_over_the_fixtures() {
    let blocks = digest_blocks(TEXT_DIGESTS_DEMO);
    for hashed in &blocks[8..] {
        assert!(!hashed.text.is_empty(), "{}", hashed.label);
        assert_eq!(
            digest(hashed.text.as_bytes()),
            hashed.digest,
            "{}",
            hashed.label
        );
    }
    let pack = pack_digest(&[
        ("pack.toml".to_owned(), digest_manifest_demo()),
        ("types/fan.type.toml".to_owned(), digest_demo_fan_type()),
        ("commands/fan.hbt".to_owned(), digest_demo_spin_up()),
    ]);
    assert_eq!(pack, block(&blocks, "pack demo 0.1.0").digest);
    assert_eq!(pack, digest_demo_pack());
    assert_eq!(demo_pack_entry().digest, pack);
    let content = registry_content_digest(
        &[
            (type_name("demo"), "0.1.0".to_owned(), digest_demo_pack()),
            (type_name("std"), "0.2.0".to_owned(), digest_std_pack()),
        ],
        &[(type_name("demo.fan"), 1)],
    );
    assert_eq!(content, block(&blocks, "registry demo").digest);
    assert_eq!(content, digest_demo_registry());
    assert_eq!(demo_snapshot().content, content);
}

#[test]
fn every_toml_file_of_the_demo_project_is_toml_that_parse_toml_reads() {
    for (path, text, _) in files() {
        if path.ends_with(".toml") {
            let read = parse_toml(text.as_bytes());
            assert!(read.is_ok(), "{path}: {read:?}");
        }
    }
}

/// The embedded texts are the bytes in the folder of `demo_project()`, read here once to
/// compare.
#[test]
fn the_files_sit_in_the_demo_project_folder() {
    let folder = demo_project();
    for (path, text, _) in files() {
        let on_disk = std::fs::read(folder.join(path))
            .unwrap_or_else(|error| panic!("{path} is not readable: {error}"));
        assert_eq!(on_disk, text.as_bytes(), "{path}");
    }
}

/// A test file of the demo project finds the demo project as its root, and its project pack
/// place holds the pack `demo` in the folder its manifest's id names.
#[test]
fn a_test_of_the_demo_project_finds_the_project_and_its_pack_place() {
    let folder = demo_project();
    let found = find_project(&folder.join("tests").join("fan.hbt"));
    assert_eq!(found, Ok(Some(folder.clone())));
    let manifest = project_pack_place(&folder).join("demo").join("pack.toml");
    let on_disk = std::fs::read(&manifest)
        .unwrap_or_else(|error| panic!("{} is not readable: {error}", manifest.display()));
    assert_eq!(on_disk, TEXT_MANIFEST_DEMO.as_bytes());
    assert!(TEXT_MANIFEST_DEMO.starts_with("id = \"demo\"\n"));
}
