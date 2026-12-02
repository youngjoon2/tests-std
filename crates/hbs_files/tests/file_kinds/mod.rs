//! `kind_of` (`hbs_files.md`, file kinds): the table of file names, matched exactly on the
//! last path component; nothing is read from the disk.

use std::path::Path;

use hbs_files::{FileKind, kind_of};

#[test]
fn every_name_of_the_table_has_its_kind() {
    let table = [
        ("tests/boot.hbt", FileKind::Test),
        ("duts/ecu_a.dut.toml", FileKind::DutProfile),
        ("duts/ecu_a.sim.toml", FileKind::SimModel),
        ("benches/desk3.bench.toml", FileKind::Bench),
        // ADR 0057 (package LB-N): the local layer, before the shared layer's suffix.
        ("benches/desk3.bench.local.toml", FileKind::BenchLocal),
        ("desk 한글.bench.local.toml", FileKind::BenchLocal),
        ("x.bench.local.bench.toml", FileKind::Bench),
        // ADR 0058 (package SUITE-N2): a run suite.
        ("suites/nightly.suite.toml", FileKind::Suite),
        ("야간 회귀.suite.toml", FileKind::Suite),
        ("hbstudio.toml", FileKind::Project),
        ("a/b/hbstudio.toml", FileKind::Project),
        (
            ".hbstudio/packs/acme.relay8/pack.toml",
            FileKind::PackManifest,
        ),
        ("types/supply.type.toml", FileKind::TypeFile),
        ("drivers/relay8.driver.toml", FileKind::DriverDescriptor),
        ("시험 폴더/전원 켜기.hbt", FileKind::Test),
    ];
    for (path, kind) in table {
        assert_eq!(kind_of(Path::new(path)), kind, "{path}");
    }
}

/// Other names, other letter case, a suffix without a name in front, and a path without a
/// file name are `Other`: no kind is guessed.
#[test]
fn every_other_name_is_other() {
    for path in [
        "relay8.DRIVER.toml",
        ".driver.toml",
        "relay8.driver.toml.bak",
        "board.toml",
        "notes.txt",
        "boot.HBT",
        "ecu_a.DUT.toml",
        "Hbstudio.toml",
        "PACK.toml",
        "x.hbstudio.toml",
        "my.pack.toml",
        ".hbt",
        ".dut.toml",
        ".type.toml",
        ".bench.local.toml",
        "desk3.BENCH.local.toml",
        "desk3.bench.local.toml.bak",
        ".suite.toml",
        "nightly.SUITE.toml",
        "nightly.suite.toml.bak",
        "nightly.suite",
        "boot.hbt.bak",
        "",
        "..",
    ] {
        assert_eq!(kind_of(Path::new(path)), FileKind::Other, "{path:?}");
    }
}

/// Only the file name counts: a folder named like a kind does not give its kind.
#[test]
fn only_the_last_component_counts() {
    assert_eq!(kind_of(Path::new("pack.toml/notes.txt")), FileKind::Other);
    assert_eq!(kind_of(Path::new("a.hbt/b.dut.toml")), FileKind::DutProfile);
}
