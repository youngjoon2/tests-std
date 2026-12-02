//! The check of the product packs (contract change S3-CS, S3-C plan OD-36 (a), gate item I4,
//! `hbs_files.md` 33): the table's own test against the digest computed by hand in
//! `registry.txt` and the std manifest, the function's answer for each field that differs, and
//! the loader over the repository's product place and over scratch copies of it (folders with
//! Hangul and a space, WU-4), one listed byte, the version or the id changed.

use std::fs;
use std::path::Path;

use hbs_catalog::fixtures::digest_std_pack;
use hbs_catalog::{PackPlace, PackState, PartProblem};
use hbs_files::fixtures::product_place;
use hbs_files::{
    PRODUCT_PACK_TABLE, PRODUCT_PROGRAM_PACKS, PackPlaces, load_registry, product_digest,
    product_state,
};
use hbs_schema::Digest;
use hbs_schema::fixtures::type_name;

use crate::support::{make, remove, scratch, write};

/// The table holds the std pack once, with the version of `packs/std/pack.toml` and the pack
/// digest computed by hand (`fixtures/s7/csv/std.digests`, the line `pack|std|…` of std 0.7.1,
/// `sha256sum` and `Get-FileHash`, package LIC). Slips: a table digest of other bytes (std would
/// be unverified), a version left behind by a revision of the manifest.
#[test]
fn the_table_holds_the_std_pack_with_the_hand_computed_digest() {
    let [std] = PRODUCT_PACK_TABLE else {
        panic!("one product pack: {PRODUCT_PACK_TABLE:?}");
    };
    assert_eq!(std.id, "std");
    assert_eq!(std.version, "0.7.1");
    let manifest = std::fs::read_to_string(product_place().join("std/pack.toml")).unwrap();
    assert!(
        manifest
            .lines()
            .any(|line| line == format!("version = \"{}\"", std.version))
    );
    let golden = include_str!("../../../../fixtures/s7/csv/std.digests");
    let mut lines = golden.lines();
    assert_eq!(lines.next(), Some("hbs-conformance-digests 1"));
    let mut files = 0;
    for row in lines {
        let fields = row.split('|').collect::<Vec<_>>();
        match fields.as_slice() {
            ["file", path, hash] => {
                let path = path.strip_prefix("packs/").unwrap();
                assert_eq!(
                    hbs_files::digest(&std::fs::read(product_place().join(path)).unwrap()).as_str(),
                    *hash
                );
                files += 1;
            }
            ["pack", "std", hash] => assert_eq!(std.digest, *hash),
            other => panic!("{other:?}"),
        }
    }
    assert_eq!(files, 8);
    assert_eq!(
        product_state(&type_name("std"), "0.3.0", Some(&digest_std_pack())),
        PackState::ProductUnverified
    );
}

/// `Product` only for the id, the version and the digest of an entry, byte for byte; any one of
/// them other, or no digest, is `ProductUnverified`. The previous product stds (0.6.0, FX-D26;
/// 0.7.0, FX-STD7, whose manifest held the license placeholder) with their own pack digests are
/// no product of this build either. Mutations caught: a field left out of the comparison (the
/// version, the id, the digest), a pack without a digest taken as verified, the 0.6.0 or the
/// 0.7.0 entry kept in the table beside 0.7.1.
#[test]
fn only_the_id_the_version_and_the_digest_of_an_entry_are_product() {
    let digest = Digest::new(PRODUCT_PACK_TABLE[0].digest).unwrap();
    let Some(other) = Digest::new(&format!("sha256:{}", "0".repeat(64))) else {
        panic!("a digest of 64 zeros has the shape");
    };
    let Some(older) =
        Digest::new("sha256:25be8f8819a9fdb28a6353e2c2caf60123dfba9d762d951f2ce087594145e8b9")
    else {
        panic!("the pack digest of std 0.6.0 has the shape");
    };
    let Some(previous) =
        Digest::new("sha256:0fce93037d0403fa2f7841f364c8eced2e959ab29f053cff26233bd87af5f8e7")
    else {
        panic!("the pack digest of std 0.7.0 has the shape");
    };
    let std = type_name("std");
    assert_eq!(
        product_state(&std, "0.7.1", Some(&digest)),
        PackState::Product
    );
    for (id, version, digest, why) in [
        ("std", "0.3.1", Some(&digest), "version"),
        ("std", "0.2.0", Some(&digest), "old version"),
        ("std", "0.6.0", Some(&older), "older product"),
        ("std", "0.6.0", Some(&digest), "older version"),
        ("std", "0.7.0", Some(&previous), "previous product"),
        ("std", "0.7.0", Some(&digest), "previous version"),
        ("std2", "0.7.1", Some(&digest), "id"),
        ("std", "0.7.1", Some(&other), "digest"),
        ("std", "0.7.1", Some(&older), "older digest"),
        ("std", "0.7.1", Some(&previous), "previous digest"),
        ("std", "0.7.1", None, "no digest"),
    ] {
        assert_eq!(
            product_state(&type_name(id), version, digest),
            PackState::ProductUnverified,
            "{why}"
        );
    }
}

/// The repository's product place: the std pack is `Product`, and the loader reads the version
/// and the license its manifest declares (0.7.1, `MIT OR Apache-2.0`, ADR 0048). The calc pack
/// beside it (package CALC-N2) lists its program, which a build makes and the repository does not
/// hold: there it is `ProductUnverified` with that one file missing, never `Product` without its
/// program. Slips: the manifest left at the placeholder `LicenseRef-hbstudio` or at the version
/// before the revision, a license the loader does not carry from the manifest, a pack with a
/// missing program taken as verified.
#[test]
fn the_repository_s_std_pack_is_product() {
    let parts = load_registry(&product_only(&product_place()), None, &[]);
    let states: Vec<(String, PackState)> = parts
        .packs
        .iter()
        .map(|part| (part.folder.clone(), part.state))
        .collect();
    assert_eq!(
        states,
        [
            ("calc".to_owned(), PackState::ProductUnverified),
            ("std".to_owned(), PackState::Product)
        ]
    );
    assert_eq!(
        parts.packs[0].problems,
        [PartProblem::Missing {
            file: "bin/hbs-cmd-calc.exe".to_owned()
        }]
    );
    let Some(manifest) = &parts.packs[1].manifest else {
        panic!("the std manifest was not read: {parts:?}");
    };
    assert_eq!(
        (manifest.version.as_str(), manifest.license.as_str()),
        ("0.7.1", "MIT OR Apache-2.0")
    );
}

fn product_only(place: &Path) -> PackPlaces {
    PackPlaces {
        product: Some(place.to_path_buf()),
        user: None,
        project: None,
    }
}

/// Copies the std pack of the repository into `<place>\<folder>`.
fn copy_std(place: &Path, folder: &str) {
    let from = product_place().join("std");
    let to = place.join(folder);
    for relative in [
        "pack.toml",
        "types/supply.type.toml",
        "types/relay.type.toml",
        "types/debugger.type.toml",
        "types/console.type.toml",
        "types/can.type.toml",
        "types/raw.type.toml",
        "csv-map.toml",
    ] {
        write(&to.join(relative), read(&from.join(relative)));
    }
}

/// The bytes of the file at `path`; a failure stops the test with the path.
fn read(path: &Path) -> Vec<u8> {
    match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => panic!("reading {} failed: {error}", path.display()),
    }
}

/// The text of the file at `path`, with `from` written once in it replaced by `to`.
fn replace_once(path: &Path, from: &str, to: &str) {
    let text = String::from_utf8_lossy(&read(path)).into_owned();
    assert_eq!(text.matches(from).count(), 1, "{from}");
    write(path, text.replace(from, to));
}

/// The state of the one pack of the product place `place`.
fn state_in(place: &Path) -> PackState {
    let parts = load_registry(&product_only(place), None, &[]);
    assert_eq!(parts.packs.len(), 1, "{parts:?}");
    assert!(
        parts
            .packs
            .iter()
            .all(|part| part.place == PackPlace::Product)
    );
    parts.packs[0].state
}

/// A scratch copy of the std pack is `Product`; one byte of one listed file changed, the
/// manifest's version changed, or the pack copied under another id is `ProductUnverified`.
/// Slips: a check of the folder or the path instead of the bytes, a check of the manifest only,
/// a table matched by id alone.
#[test]
fn a_copy_of_the_std_pack_is_product_until_a_listed_byte_the_version_or_the_id_differs() {
    let (root, folder) = scratch("files-product-check");
    let place = folder.join("제품 자리");
    copy_std(&place, "std");
    assert_eq!(state_in(&place), PackState::Product);

    let raw = place.join("std").join("types").join("raw.type.toml");
    let mut bytes = read(&raw);
    bytes.push(b'\n');
    write(&raw, &bytes);
    assert_eq!(state_in(&place), PackState::ProductUnverified);
    remove_tree(&place);

    copy_std(&place, "std");
    replace_once(
        &place.join("std").join("pack.toml"),
        "version = \"0.7.1\"",
        "version = \"0.7.0\"",
    );
    assert_eq!(state_in(&place), PackState::ProductUnverified);
    remove_tree(&place);

    copy_std(&place, "std2");
    replace_once(
        &place.join("std2").join("pack.toml"),
        "id = \"std\"",
        "id = \"std2\"",
    );
    assert_eq!(state_in(&place), PackState::ProductUnverified);
    remove(&root);
}

/// The check is the product place's only answer (contract change S3-CS, fix round, review F1,
/// S3-C decisions 20, fail-closed): a copy of std with one listed byte changed is
/// `ProductUnverified` even when the states (a trust record) name `std` as `Product` or as
/// `Enabled`, and the unchanged copy is `Product` even when they name it `NotEnabled`. Slips: a
/// state of the trust record standing in for the check (a changed std armed as verified or as
/// admitted, hbs_plan's preflight takes both), the check run only when the states are silent.
#[test]
fn no_state_given_stands_in_for_the_check_of_a_product_pack() {
    let (root, folder) = scratch("files-product-states");
    let place = folder.join("제품 자리");
    copy_std(&place, "std");
    let state_with = |states: &[(hbs_schema::TypeName, PackState)]| {
        let parts = load_registry(&product_only(&place), None, states);
        assert_eq!(parts.packs.len(), 1, "{parts:?}");
        parts.packs[0].state
    };
    assert_eq!(
        state_with(&[(type_name("std"), PackState::NotEnabled)]),
        PackState::Product
    );
    let raw = place.join("std").join("types").join("raw.type.toml");
    let mut bytes = read(&raw);
    bytes.push(b'\n');
    write(&raw, &bytes);
    for named in [
        PackState::Product,
        PackState::Enabled,
        PackState::Changed,
        PackState::Development,
    ] {
        assert_eq!(
            state_with(&[(type_name("std"), named)]),
            PackState::ProductUnverified,
            "{named:?}"
        );
    }
    remove(&root);
}

/// Empties `place`: the scratch place of the next copy.
fn remove_tree(place: &Path) {
    if let Err(error) = fs::remove_dir_all(place) {
        panic!("removing {} failed: {error}", place.display());
    }
    make(place);
}

/// The program table holds calc once (package CALC-N2): the version of `packs/calc/pack.toml`,
/// the program and the digest of the declarations computed by hand
/// (`fixtures/s11/calc/calc.digests`, `sha256sum` and `Get-FileHash`), each declaration file of
/// the repository with its hand digest and the bytes of the contract's hand fixture
/// (`fixtures/s11/calc/`). Slips: a declarations digest of other bytes (calc would be
/// unverified), the program's bytes put in the digest (no build would be verified), a manifest
/// in the product place that is not the contract's.
#[test]
fn the_program_table_holds_calc_with_the_hand_computed_digest_of_its_declarations() {
    let [calc] = PRODUCT_PROGRAM_PACKS else {
        panic!("one product pack with a program: {PRODUCT_PROGRAM_PACKS:?}");
    };
    assert_eq!((calc.id, calc.version), ("calc", "1.0.0"));
    let place = product_place();
    let manifest = std::fs::read(place.join("calc/pack.toml")).unwrap();
    assert_eq!(
        manifest,
        include_bytes!("../../../../fixtures/s11/calc/pack.toml")
    );
    assert_eq!(
        std::fs::read(place.join("calc/vectors/calc.vectors.toml")).unwrap(),
        include_bytes!("../../../../fixtures/s11/calc/calc.vectors.toml")
    );
    assert!(
        String::from_utf8_lossy(&manifest)
            .lines()
            .any(|line| line == format!("version = \"{}\"", calc.version))
    );
    let golden = include_str!("../../../../fixtures/s11/calc/calc.digests");
    let mut lines = golden.lines();
    assert_eq!(lines.next(), Some("hbs-conformance-digests 1"));
    let mut files = 0;
    for row in lines {
        let fields = row.split('|').collect::<Vec<_>>();
        match fields.as_slice() {
            ["file", path, hash] => {
                let path = path.strip_prefix("packs/").unwrap();
                assert_eq!(
                    hbs_files::digest(&std::fs::read(place.join(path)).unwrap()).as_str(),
                    *hash
                );
                files += 1;
            }
            ["program", path] => {
                assert_eq!(
                    calc.programs.to_vec(),
                    [path.strip_prefix("packs/calc/").unwrap()]
                );
            }
            ["declarations", "calc", hash] => assert_eq!(calc.declarations, *hash),
            other => panic!("{other:?}"),
        }
    }
    assert_eq!(files, 2);
}

/// Copies the calc pack of the repository into `<place>\calc` with `program` as the bytes of its
/// program.
fn copy_calc(place: &Path, program: &[u8]) {
    let from = product_place().join("calc");
    let to = place.join("calc");
    for relative in ["pack.toml", "vectors/calc.vectors.toml"] {
        write(&to.join(relative), read(&from.join(relative)));
    }
    write(&to.join("bin").join("hbs-cmd-calc.exe"), program);
}

/// A scratch product place with the calc pack: `Product` with one program and with another (the
/// check does not look at the program's bytes, which differ from build to build, while the pack
/// digest of the registry does); `ProductUnverified` when the program is missing (with that
/// problem), when one byte of a declaration changed, and when the manifest's version changed.
/// Slips: the program's bytes compared (no build verified), a pack without its program taken as
/// verified, a check of the program alone, a version left out.
#[test]
fn a_copy_of_the_calc_pack_is_product_with_any_program_until_a_declaration_differs() {
    let (root, folder) = scratch("files-product-calc");
    let place = folder.join("제품 자리");
    let state_and_digest = || {
        let parts = load_registry(&product_only(&place), None, &[]);
        assert_eq!(parts.packs.len(), 1, "{parts:?}");
        (parts.packs[0].state, parts.packs[0].digest.clone())
    };
    copy_calc(&place, b"EXAMPLE program of one build");
    let (state, first) = state_and_digest();
    assert_eq!(state, PackState::Product);
    copy_calc(&place, b"EXAMPLE program of another build");
    let (state, second) = state_and_digest();
    assert_eq!(state, PackState::Product);
    assert!(first.is_some() && second.is_some() && first != second);

    std::fs::remove_file(place.join("calc").join("bin").join("hbs-cmd-calc.exe")).unwrap();
    let parts = load_registry(&product_only(&place), None, &[]);
    assert_eq!(parts.packs[0].state, PackState::ProductUnverified);
    assert_eq!(
        parts.packs[0].problems,
        [PartProblem::Missing {
            file: "bin/hbs-cmd-calc.exe".to_owned()
        }]
    );
    remove_tree(&place);

    copy_calc(&place, b"EXAMPLE program");
    let vectors = place.join("calc").join("vectors").join("calc.vectors.toml");
    let mut bytes = read(&vectors);
    bytes.push(b'\n');
    write(&vectors, &bytes);
    assert_eq!(state_and_digest().0, PackState::ProductUnverified);
    remove_tree(&place);

    copy_calc(&place, b"EXAMPLE program");
    replace_once(
        &place.join("calc").join("pack.toml"),
        "version = \"1.0.0\"",
        "version = \"1.0.1\"",
    );
    assert_eq!(state_and_digest().0, PackState::ProductUnverified);
    remove(&root);
}

/// The digest the check compares: a pack of the program table by its declarations alone, `None`
/// without its program; any other pack by all its listed files. And the declarations digest is
/// `Product` for calc alone: not under another id or version, not for std, and calc's whole pack
/// digest is not. Slips: the program table applied to every id (std's digest would leave out a
/// file), the declarations digest taken for any pack, a pack digest with the program accepted.
#[test]
fn the_product_digest_leaves_out_only_the_programs_of_the_program_table() {
    let file = |path: &str, fill: char| (path.to_owned(), hbs_schema::fixtures::digest(fill));
    let declared = [
        file("pack.toml", 'a'),
        file("vectors/calc.vectors.toml", 'b'),
    ];
    let mut whole = declared.to_vec();
    whole.push(file("bin/hbs-cmd-calc.exe", 'c'));
    let calc = type_name("calc");
    assert_eq!(
        product_digest(&calc, &whole),
        Some(hbs_files::pack_digest(&declared))
    );
    assert_eq!(product_digest(&calc, &declared), None);
    assert_eq!(
        product_digest(&type_name("std"), &whole),
        Some(hbs_files::pack_digest(&whole))
    );
    let declarations = Digest::new(PRODUCT_PROGRAM_PACKS[0].declarations).unwrap();
    assert_eq!(
        product_state(&calc, "1.0.0", Some(&declarations)),
        PackState::Product
    );
    for (id, version, why) in [
        ("calc", "1.0.1", "version"),
        ("calc2", "1.0.0", "id"),
        ("std", "0.7.1", "another table's id"),
    ] {
        assert_eq!(
            product_state(&type_name(id), version, Some(&declarations)),
            PackState::ProductUnverified,
            "{why}"
        );
    }
    assert_eq!(
        product_state(&calc, "1.0.0", Some(&hbs_files::pack_digest(&whole))),
        PackState::ProductUnverified
    );
    assert_eq!(
        product_state(&calc, "1.0.0", None),
        PackState::ProductUnverified
    );
}
