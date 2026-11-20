//! The stage stubs of contract 23 (`hbs_files.md`, the skeleton table): each answers its
//! `NotInThisStage` and touches nothing. The wave package of `hbs_files` (S2-N8) replaces
//! these tests with the behaviour of each function.

use std::path::{Path, PathBuf};

use hbs_files::fixtures::{ELF_ECU_A, example_project, product_place};
use hbs_files::{
    ChainError, Discovery, DiscoveryProblem, ImageError, ImportRead, PackPlaces, PatchError,
    TomlScalar, discover_packs, image_segments, parse_toml, patch_append_table, patch_insert_key,
    patch_remove_key, patch_set_value, read_import, read_profile_chain,
};

#[test]
fn the_chain_reader_is_the_stage_stub() {
    let leaf = example_project().join("duts").join("ecu_b.dut.toml");
    assert_eq!(
        read_profile_chain(&leaf, &[]),
        Err(ChainError::NotInThisStage)
    );
}

#[test]
fn discovery_is_the_stage_stub() {
    let places = PackPlaces {
        product: Some(product_place()),
        project: Some(example_project().join(".hbstudio").join("packs")),
    };
    assert_eq!(
        discover_packs(&places),
        Discovery {
            product: Vec::new(),
            project: Vec::new(),
            problems: vec![DiscoveryProblem::NotInThisStage],
        }
    );
}

#[test]
fn the_four_patches_are_the_stage_stub() {
    let source = b"a = 1\n[t]\nb = 2\n";
    let tree = parse_toml(source).unwrap();
    let value = TomlScalar::Integer(3);
    assert_eq!(
        patch_set_value(source, &tree, &["a"], &value),
        Err(PatchError::NotInThisStage)
    );
    assert_eq!(
        patch_insert_key(source, &tree, &["t"], "c", &value),
        Err(PatchError::NotInThisStage)
    );
    assert_eq!(
        patch_remove_key(source, &tree, &["t", "b"]),
        Err(PatchError::NotInThisStage)
    );
    assert_eq!(
        patch_append_table(source, &tree, &["u"], &[("d".to_owned(), value)]),
        Err(PatchError::NotInThisStage)
    );
}

#[test]
fn the_image_reader_is_the_stage_stub() {
    assert_eq!(
        image_segments(ELF_ECU_A, None),
        Err(ImageError::NotInThisStage)
    );
    assert_eq!(
        image_segments(b"\x00\x01", Some(0x0800_0000)),
        Err(ImageError::NotInThisStage)
    );
}

#[test]
fn the_import_reader_is_the_stage_stub() {
    let boot = example_project().join("tests").join("boot.hbt");
    assert_eq!(
        read_import(&boot, "../commands/power.hbt"),
        ImportRead::NotInThisStage
    );
    assert_eq!(
        read_import(Path::new(&PathBuf::from("x.hbt")), "y.hbt"),
        ImportRead::NotInThisStage
    );
}
