//! The functions that were the stage stubs of contract 23 (`hbs_files.md` 14.1) and of contract
//! 26 (29) answer with their behaviour on the inputs the stub tests gave them: the chain of
//! `ecu_b`, the two places of the example project, the four patches of one small document, the
//! example image and a raw binary, the import of `boot.hbt`, and the std pack in the product
//! place. The cases of each function are in its own module (`chains`, `discovery`, `patches`,
//! `locality`, `images`, `imports`, `registry_load`).

use std::path::{Path, PathBuf};

use hbs_bench::fixtures::{TEXT_DUT_ECU_A, TEXT_DUT_ECU_B, digest_dut_ecu_a, digest_dut_ecu_b};
use hbs_catalog::fixtures::{TEXT_STD_MANIFEST, digest_std_registry};
use hbs_catalog::{PackPlace, Registry};
use hbs_files::fixtures::{ELF_ECU_A, example_project, frozen_product_place, segments_elf_ecu};
use hbs_files::{
    FoundPack, ImageFormat, ImageSegments, ImportRead, PackPlaces, TomlScalar, discover_packs,
    image_segments, load_registry, parse_toml, patch_append_table, patch_insert_key,
    patch_remove_key, patch_set_value, read_import, read_profile_chain, registry_content_digest,
};
use hbs_schema::{AddressRange, UnitTable};
use hbs_script::fixtures::{TEXT_POWER, digest_power};
use hbs_text::{ByteRange, Patch};

#[test]
fn the_chain_reader_reads_ecu_b_and_then_ecu_a() {
    let duts = example_project().join("duts");
    let chain = read_profile_chain(&duts.join("ecu_b.dut.toml"), &[]).unwrap();
    let read: Vec<(PathBuf, &[u8], _)> = chain
        .files
        .iter()
        .map(|file| {
            (
                file.path.clone(),
                file.bytes.as_slice(),
                file.digest.clone(),
            )
        })
        .collect();
    assert_eq!(
        read,
        [
            (
                duts.join("ecu_b.dut.toml"),
                TEXT_DUT_ECU_B.as_bytes(),
                digest_dut_ecu_b()
            ),
            (
                duts.join("ecu_a.dut.toml"),
                TEXT_DUT_ECU_A.as_bytes(),
                digest_dut_ecu_a()
            ),
        ]
    );
}

#[test]
fn discovery_finds_the_std_pack_and_the_example_s_project_pack() {
    let places = PackPlaces {
        product: Some(frozen_product_place()),
        user: None,
        project: Some(example_project().join(".hbstudio").join("packs")),
    };
    let found = discover_packs(&places, &[]);
    assert_eq!(found.problems, []);
    let folders = |packs: &[FoundPack]| -> Vec<PathBuf> {
        packs.iter().map(|pack| pack.folder.clone()).collect()
    };
    assert_eq!(
        folders(&found.product),
        [frozen_product_place().join("std")]
    );
    assert_eq!(
        folders(&found.project),
        [example_project()
            .join(".hbstudio")
            .join("packs")
            .join("acme.relay8")]
    );
    assert_eq!(
        found.product[0].manifest.bytes,
        TEXT_STD_MANIFEST.as_bytes()
    );
}

#[test]
fn the_four_patches_patch() {
    let source = b"a = 1\n[t]\nb = 2\n";
    let tree = parse_toml(source).unwrap();
    let value = TomlScalar::Integer(3);
    let patch = |start: usize, end: usize, text: &str| Patch {
        range: ByteRange { start, end },
        text: text.to_owned(),
    };
    assert_eq!(
        patch_set_value(source, &tree, &["a"], &value),
        Ok(patch(4, 5, "3"))
    );
    assert_eq!(
        patch_insert_key(source, &tree, &["t"], "c", &value),
        Ok(patch(15, 15, "\nc = 3"))
    );
    assert_eq!(
        patch_remove_key(source, &tree, &["t", "b"]),
        Ok(patch(10, 16, ""))
    );
    assert_eq!(
        patch_append_table(source, &tree, &["u"], &[("d".to_owned(), value)]),
        Ok(patch(16, 16, "[u]\nd = 3\n"))
    );
}

#[test]
fn the_image_reader_reads_the_example_elf_and_a_raw_binary() {
    assert_eq!(
        image_segments(ELF_ECU_A, None, None),
        Ok(segments_elf_ecu())
    );
    assert_eq!(
        image_segments(
            b"\x00\x01",
            Some(hbs_bench::ImageFormat::Binary),
            Some(0x0800_0000)
        ),
        Ok(ImageSegments {
            format: ImageFormat::Binary,
            segments: vec![AddressRange {
                first: 0x0800_0000,
                last: 0x0800_0001,
            }],
        })
    );
}

#[test]
fn the_import_reader_reads_the_command_file_of_boot() {
    let boot = example_project().join("tests").join("boot.hbt");
    let ImportRead::File { path, file } = read_import(&boot, "../commands/power.hbt") else {
        panic!("not read");
    };
    let formed = example_project()
        .join("tests")
        .join("..")
        .join("commands")
        .join("power.hbt");
    assert_eq!(path, formed);
    assert_eq!(file.path, formed);
    assert_eq!(file.bytes, TEXT_POWER.as_bytes());
    assert_eq!(file.digest, digest_power());
    // A file name without a folder: the import is relative to the current folder, where no
    // such file is.
    assert_eq!(
        read_import(Path::new("x.hbt"), "no such file of the tests.hbt"),
        ImportRead::Missing
    );
}

#[test]
fn the_loader_loads_the_std_pack_into_the_std_registry() {
    let parts = load_registry(
        &PackPlaces {
            product: Some(frozen_product_place()),
            user: None,
            project: None,
        },
        None,
        &[],
    );
    assert_eq!(parts.not_read, [PackPlace::User]);
    assert_eq!(parts.problems, []);
    let registry = Registry::build(parts, UnitTable::product());
    let packs: Vec<_> = registry
        .packs()
        .iter()
        .filter(|pack| pack.selected)
        .map(|pack| (pack.id.clone(), pack.version.clone(), pack.digest.clone()))
        .collect();
    assert_eq!(
        registry_content_digest(&packs, registry.pins()),
        digest_std_registry()
    );
}
