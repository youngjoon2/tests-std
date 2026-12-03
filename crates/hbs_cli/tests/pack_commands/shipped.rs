#![cfg(test)]
//! The shipped templates and the demo pack pass `hbs pack test` against the product driver
//! `hbs-driver-std.exe` and the independent simulator `hbs-sim.exe`, one case per pack (package
//! LOAD-7, judgment J183; `hbs_cli.md`, "꾸러미 LOAD-7").
//!
//! Each case is supervised alone (`support::supervised_alone`, package FU3-CONF): its verdict
//! rests on the product's deadlines. Before LOAD-7 one case ran all nine packs one after another
//! within one case limit, about 36 s on a quiet PC; under the load of other worktrees' tests and
//! builds a single pack took up to five times as long, and the nine together passed the case
//! limit. A case now holds one pack's session: the case limit bounds a broken session of one
//! pack, and the product's deadlines and constants are as before.
use super::support;
use hbs_cli::Install;
use hbs_machine_store::read::StoreRoot;
use std::fs;

/// The case of `test_name` (its full libtest name): `hbs pack test` of a copy of `source` (a
/// `/`-separated folder of the repository) passes, every capability matches its own simulation,
/// and nothing claims a test on real equipment. The verdict of each vector is the product
/// session's; the failure names the failed vectors.
fn passes(test_name: &str, source: &str) {
    if support::supervised_alone(test_name) {
        return;
    }
    let root = support::case_folder();
    // The install layout without `hbs.exe`: `pack test` runs in this worker, and starts only the
    // product driver and the simulator beside it, with the product pack place.
    let installed = root.join("installed");
    support::product_packs(&installed);
    for program in ["hbs-sim.exe", "hbs-driver-std.exe"] {
        fs::copy(support::built(program), installed.join(program)).unwrap();
    }
    let install = Install::beside(&installed.join("hbs.exe"));
    let store = StoreRoot::new(root.join("machine")).unwrap();
    let label = source.rsplit('/').next().unwrap();
    let folder = root.join(label);
    support::copy_tree(&support::in_repository(source), &folder);
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let result = hbs_cli::pack_test(
        &hbs_cli::PackTestRequest { folder },
        &install,
        &store,
        &mut out,
        &mut err,
    );
    fs::write(root.join(format!("{label}.out.txt")), &out).unwrap();
    fs::write(root.join(format!("{label}.err.txt")), &err).unwrap();
    let output = String::from_utf8(out).unwrap();
    let failures = output
        .lines()
        .filter(|line| line.contains("conformance_failed") || line.contains("선언됨"))
        .collect::<Vec<_>>();
    assert_eq!(
        result,
        Ok(hbs_cli::PackTestCode::Passed),
        "{source}: {failures:?}; {}",
        String::from_utf8_lossy(&err)
    );
    assert!(
        output.contains("자기 시뮬레이션과 일치"),
        "{source}: {output}"
    );
    assert!(!output.contains("실장비 검증"), "{source}: {output}");
}

// Each test catches its pack failing a vector of its conformance against the product driver or
// the independent simulator (a template, the driver or the twin changed apart), and a pack whose
// capabilities stay declared.

#[test]
fn scpi_supply_passes_against_the_product_driver_and_independent_simulator() {
    passes(
        "pack_commands::shipped::scpi_supply_passes_against_the_product_driver_and_independent_simulator",
        "templates/scpi_supply",
    );
}

#[test]
fn modbus_relay_passes_against_the_product_driver_and_independent_simulator() {
    passes(
        "pack_commands::shipped::modbus_relay_passes_against_the_product_driver_and_independent_simulator",
        "templates/modbus_relay",
    );
}

#[test]
fn ascii_relay_passes_against_the_product_driver_and_independent_simulator() {
    passes(
        "pack_commands::shipped::ascii_relay_passes_against_the_product_driver_and_independent_simulator",
        "templates/ascii_relay",
    );
}

#[test]
fn hex_relay_passes_against_the_product_driver_and_independent_simulator() {
    passes(
        "pack_commands::shipped::hex_relay_passes_against_the_product_driver_and_independent_simulator",
        "templates/hex_relay",
    );
}

#[test]
fn slcan_can_passes_against_the_product_driver_and_independent_simulator() {
    passes(
        "pack_commands::shipped::slcan_can_passes_against_the_product_driver_and_independent_simulator",
        "templates/slcan_can",
    );
}

#[test]
fn scpi_serial_supply_passes_against_the_product_driver_and_independent_simulator() {
    passes(
        "pack_commands::shipped::scpi_serial_supply_passes_against_the_product_driver_and_independent_simulator",
        "templates/scpi_serial_supply",
    );
}

#[test]
fn hid_relay_passes_against_the_product_driver_and_independent_simulator() {
    passes(
        "pack_commands::shipped::hid_relay_passes_against_the_product_driver_and_independent_simulator",
        "templates/hid_relay",
    );
}

#[test]
fn asymmetric_hid_passes_against_the_product_driver_and_independent_simulator() {
    passes(
        "pack_commands::shipped::asymmetric_hid_passes_against_the_product_driver_and_independent_simulator",
        "fixtures/s4/transport/asymmetric_hid",
    );
}

#[test]
fn demo_passes_against_the_product_driver_and_independent_simulator() {
    passes(
        "pack_commands::shipped::demo_passes_against_the_product_driver_and_independent_simulator",
        "fixtures/s3/demo/.hbstudio/packs/demo",
    );
}
