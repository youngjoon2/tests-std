//! Every TOML data file of contracts 23, 24 and 30 read from its exact bytes decodes to its
//! owner's fixture with no finding (`hbs_bench.md` 27.2, annex B D-2.5): `decode(parse_toml(
//! bytes)) == fixture`. The profiles of a chain are read with `read_profile_chain` and
//! resolved layer by layer (`chains`); here each file alone. The demo files are read with the
//! unit table that has the pack unit `rpm`.

use hbs_bench::fixtures::{
    TEXT_BENCH_DESK3, TEXT_DUT_ECU_A, TEXT_DUT_RIG_A, TEXT_MANIFEST_DEMO, TEXT_MANIFEST_RELAY8,
    TEXT_PROJECT_DEMO, TEXT_PROJECT_EXAMPLE, TEXT_SIM_ECU_A, TEXT_SIM_RIG_A, bench_desk3,
    dut_ecu_a, dut_rig_a, manifest_demo, manifest_relay8, project_demo, project_example, sim_ecu_a,
    sim_rig_a,
};
use hbs_bench::{
    decode_bench, decode_dut_layer, decode_dut_profile, decode_manifest, decode_project,
    decode_sim_model, resolve_profile,
};
use hbs_catalog::decode_type;
use hbs_catalog::fixtures::{
    TEXT_DEMO_FAN_TYPE, TEXT_STD_CAN, TEXT_STD_CONSOLE, TEXT_STD_DEBUGGER, TEXT_STD_MANIFEST,
    TEXT_STD_RAW, TEXT_STD_RELAY, TEXT_STD_SUPPLY, demo_fan_v1, std_can_v1, std_console_v1,
    std_debugger_v1, std_raw_v1, std_relay_v1, std_supply_v1, units_demo,
};

use hbs_schema::{Decoded, Tree, UnitTable};

fn tree(text: &str) -> Tree {
    crate::support::toml(text.as_bytes())
}

/// A decoded value with no finding.
fn clean<T>(value: T) -> Decoded<T> {
    Decoded {
        value: Some(value),
        diagnostics: Vec::new(),
    }
}

#[test]
fn the_files_of_the_example_decode_to_their_fixtures() {
    let units = UnitTable::product();
    assert_eq!(
        decode_project(&tree(TEXT_PROJECT_EXAMPLE)),
        clean(project_example())
    );
    assert_eq!(
        decode_dut_profile(&tree(TEXT_DUT_ECU_A), &units, Some("ecu_a")),
        clean(dut_ecu_a())
    );
    let layer = decode_dut_layer(&tree(TEXT_DUT_ECU_A), &units, Some("ecu_a"));
    assert_eq!(layer.diagnostics, []);
    assert_eq!(resolve_profile(&[layer.value.unwrap()]), clean(dut_ecu_a()));
    assert_eq!(
        decode_bench(&tree(TEXT_BENCH_DESK3), Some("desk3")),
        clean(bench_desk3())
    );
    assert_eq!(
        decode_manifest(&tree(TEXT_MANIFEST_RELAY8), Some("acme.relay8")),
        clean(manifest_relay8())
    );
    assert_eq!(
        decode_sim_model(&tree(TEXT_SIM_ECU_A), &units),
        clean(sim_ecu_a())
    );
}

#[test]
fn the_files_of_the_demo_decode_to_their_fixtures_with_the_pack_unit() {
    let units = units_demo();
    assert_eq!(
        decode_project(&tree(TEXT_PROJECT_DEMO)),
        clean(project_demo())
    );
    assert_eq!(
        decode_manifest(&tree(TEXT_MANIFEST_DEMO), Some("demo")),
        clean(manifest_demo())
    );
    assert_eq!(
        decode_dut_profile(&tree(TEXT_DUT_RIG_A), &units, Some("rig_a")),
        clean(dut_rig_a())
    );
    assert_eq!(
        decode_sim_model(&tree(TEXT_SIM_RIG_A), &units),
        clean(sim_rig_a())
    );
    assert_eq!(
        decode_type(&tree(TEXT_DEMO_FAN_TYPE), &units),
        clean(demo_fan_v1())
    );
    // Without the pack unit the profile does not read: `3000 rpm` has no unit of the product.
    let product = decode_dut_profile(&tree(TEXT_DUT_RIG_A), &UnitTable::product(), Some("rig_a"));
    assert_eq!(product.value, None);
}

#[test]
fn the_files_of_the_std_pack_decode_to_their_fixtures() {
    let units = UnitTable::product();
    for (text, expected) in [
        (TEXT_STD_SUPPLY, std_supply_v1()),
        (TEXT_STD_RELAY, std_relay_v1()),
        (TEXT_STD_DEBUGGER, std_debugger_v1()),
        (TEXT_STD_CONSOLE, std_console_v1()),
        (TEXT_STD_CAN, std_can_v1()),
        (TEXT_STD_RAW, std_raw_v1()),
    ] {
        assert_eq!(decode_type(&tree(text), &units), clean(expected));
    }
    // The std manifest has no value fixture: its declarations are those of `std_pack_entry()`.
    let manifest = decode_manifest(&tree(TEXT_STD_MANIFEST), Some("std"));
    assert_eq!(manifest.diagnostics, []);
    let manifest = manifest.value.unwrap();
    assert_eq!(manifest.id.as_str(), "std");
    assert_eq!(
        (
            manifest.version.major,
            manifest.version.minor,
            manifest.version.patch
        ),
        (0, 3, 0)
    );
    assert_eq!(manifest.license, "LicenseRef-hbstudio");
    assert_eq!((manifest.files.len(), manifest.types.len()), (7, 6));
    assert_eq!((manifest.drivers.len(), manifest.commands.len()), (0, 0));
}
