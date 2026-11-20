//! The staged std pack of contract 24 (`fixtures/s2/packs/std/`, `hbs_catalog.md` 17): the
//! digest of the exact bytes of each of the seven files equals its line in
//! `fixtures/s2/digests/std.txt` and the digest fixture of `hbs_catalog`; each file is TOML that
//! `parse_toml` reads; and the files sit in the product place of the fixtures, in the folder
//! the manifest's id names.

use hbs_catalog::fixtures::{
    TEXT_DIGESTS_STD, TEXT_STD_CAN, TEXT_STD_CONSOLE, TEXT_STD_DEBUGGER, TEXT_STD_MANIFEST,
    TEXT_STD_RAW, TEXT_STD_RELAY, TEXT_STD_SUPPLY, digest_std_can, digest_std_console,
    digest_std_debugger, digest_std_manifest, digest_std_raw, digest_std_relay, digest_std_supply,
};
use hbs_files::fixtures::product_place;
use hbs_files::{digest, parse_toml};
use hbs_schema::Digest;

/// The seven files of the digest file, in its order: the path below the pack folder, the
/// embedded text, the owner's digest fixture.
fn files() -> [(&'static str, &'static str, Digest); 7] {
    [
        ("pack.toml", TEXT_STD_MANIFEST, digest_std_manifest()),
        (
            "types/supply.type.toml",
            TEXT_STD_SUPPLY,
            digest_std_supply(),
        ),
        ("types/relay.type.toml", TEXT_STD_RELAY, digest_std_relay()),
        (
            "types/debugger.type.toml",
            TEXT_STD_DEBUGGER,
            digest_std_debugger(),
        ),
        (
            "types/console.type.toml",
            TEXT_STD_CONSOLE,
            digest_std_console(),
        ),
        ("types/can.type.toml", TEXT_STD_CAN, digest_std_can()),
        ("types/raw.type.toml", TEXT_STD_RAW, digest_std_raw()),
    ]
}

#[test]
fn every_file_of_the_std_pack_has_the_digest_of_std_txt() {
    let mut lines = TEXT_DIGESTS_STD.lines();
    assert_eq!(lines.next(), Some("hbs-digests 1"));
    let listed: Vec<&str> = lines.collect();
    assert_eq!(listed.len(), 7);
    for (line, (path, text, fixture)) in listed.iter().zip(files()) {
        let Some((written, listed_path)) = line.split_once("  ") else {
            panic!("no two spaces in `{line}`");
        };
        assert_eq!(listed_path, format!("fixtures/s2/packs/std/{path}"));
        let written = Digest::new(written).unwrap_or_else(|| panic!("not a digest: `{line}`"));
        assert_eq!(digest(text.as_bytes()), written, "{path}");
        assert_eq!(fixture, written, "{path}");
    }
}

#[test]
fn every_file_of_the_std_pack_is_toml_that_parse_toml_reads() {
    for (path, text, _) in files() {
        assert!(
            parse_toml(text.as_bytes()).is_ok(),
            "{path}: {:?}",
            parse_toml(text.as_bytes())
        );
    }
}

/// The embedded texts are the bytes in the product place of the fixtures (`std` below
/// `product_place()`), read here once to compare; the folder's name is the manifest's id.
#[test]
fn the_files_sit_in_the_std_folder_of_the_product_place() {
    let folder = product_place().join("std");
    for (path, text, _) in files() {
        let on_disk = std::fs::read(folder.join(path))
            .unwrap_or_else(|error| panic!("{path} is not readable: {error}"));
        assert_eq!(on_disk, text.as_bytes(), "{path}");
    }
    assert!(TEXT_STD_MANIFEST.starts_with("id = \"std\"\n"));
}
