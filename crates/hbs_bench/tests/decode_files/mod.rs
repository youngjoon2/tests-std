//! The stage-2 files decode into their fixtures (`hbs_bench.md` 28, first item; 5.2; contract
//! 30): the example project's project file, two profiles, bench, manifest and model, and the
//! demo project's project file, manifest, profile and model. `ecu_b` resolves over `ecu_a`
//! from the two hand-built layers. Every decode gives no finding.

use hbs_bench::fixtures::{
    TEXT_DUT_ECU_B, TEXT_DUT_RIG_A, bench_desk3, dut_ecu_a, dut_ecu_b, dut_rig_a, manifest_demo,
    manifest_relay8, project_demo, project_example, sim_ecu_a, sim_rig_a,
};
use hbs_bench::{
    DutLayer, decode_bench, decode_dut_layer, decode_dut_profile, decode_manifest, decode_project,
    decode_sim_model, resolve_profile,
};
use hbs_schema::fixtures::name;
use hbs_schema::{Decoded, Layer, Spanned, Tree, UnitTable};

use crate::example_trees::{
    tree_bench_desk3, tree_dut_ecu_a, tree_dut_ecu_b, tree_dut_rig_a, tree_manifest_demo,
    tree_manifest_relay8, tree_project_demo, tree_project_example, tree_sim_ecu_a, tree_sim_rig_a,
    units_with_rpm,
};
use crate::support::{assert_findings, error, only};

/// The value of a decode that gives no finding.
fn clean<T: std::fmt::Debug>(decoded: Decoded<T>) -> T {
    assert!(
        decoded.diagnostics.is_empty(),
        "findings: {:#?}",
        decoded.diagnostics
    );
    decoded.value.unwrap_or_else(|| panic!("no value"))
}

fn layer(tree: &Tree, expected: &str) -> DutLayer {
    clean(decode_dut_layer(
        tree,
        &UnitTable::product(),
        Some(expected),
    ))
}

#[test]
fn the_project_files_decode_into_their_pins() {
    assert_eq!(
        clean(decode_project(&tree_project_example())),
        project_example()
    );
    assert_eq!(clean(decode_project(&tree_project_demo())), project_demo());
}

#[test]
fn ecu_a_decodes_as_one_file_and_as_a_chain_of_one_layer() {
    let tree = tree_dut_ecu_a();
    let units = UnitTable::product();
    assert_eq!(
        clean(decode_dut_profile(&tree, &units, Some("ecu_a"))),
        dut_ecu_a()
    );
    let ecu_a = layer(&tree, "ecu_a");
    assert_eq!(ecu_a.name(), &name("ecu_a"));
    assert_eq!(ecu_a.extends(), None);
    assert_eq!(clean(resolve_profile(&[ecu_a])), dut_ecu_a());
}

/// `ecu_b` writes `[rail.vbat]`, `[image]` and `[var]` and inherits everything else from
/// `ecu_a`, with the ranges of `ecu_a.dut.toml` (17, 27.2).
#[test]
fn ecu_b_resolves_over_ecu_a_into_its_fixture() {
    let ecu_b = layer(&tree_dut_ecu_b(), "ecu_b");
    assert_eq!(ecu_b.name(), &name("ecu_b"));
    assert_eq!(
        ecu_b.extends(),
        Some(&Spanned {
            value: name("ecu_a"),
            range: only(TEXT_DUT_ECU_B, "\"ecu_a\""),
        })
    );
    let ecu_a = layer(&tree_dut_ecu_a(), "ecu_a");
    assert_eq!(clean(resolve_profile(&[ecu_b, ecu_a])), dut_ecu_b());
}

/// The decoder of one file does not resolve `ecu_b`: it asks for the chain (16.7).
#[test]
fn ecu_b_alone_needs_its_chain() {
    let decoded = decode_dut_profile(&tree_dut_ecu_b(), &UnitTable::product(), Some("ecu_b"));
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[error(
            "extends-needs-chain",
            Layer::Binding,
            only(TEXT_DUT_ECU_B, "extends"),
        )],
    );
}

#[test]
fn desk3_decodes_into_its_bench() {
    assert_eq!(
        clean(decode_bench(&tree_bench_desk3(), Some("desk3"))),
        bench_desk3()
    );
}

#[test]
fn the_manifests_decode_into_their_declarations() {
    assert_eq!(
        clean(decode_manifest(
            &tree_manifest_relay8(),
            Some("acme.relay8")
        )),
        manifest_relay8()
    );
    assert_eq!(
        clean(decode_manifest(&tree_manifest_demo(), Some("demo"))),
        manifest_demo()
    );
}

/// The model of the example project, with `emit`, `put`, `draw` and the texts' ranges (5.2:
/// "S2-N7이 닫을 것").
#[test]
fn the_model_of_ecu_a_decodes_into_its_fixture() {
    assert_eq!(
        clean(decode_sim_model(&tree_sim_ecu_a(), &UnitTable::product())),
        sim_ecu_a()
    );
}

/// The demo profile and model read their quantities in `rpm` with the unit table that holds
/// the pack's unit (27.2, `demo-pack.md`).
#[test]
fn the_demo_profile_and_model_decode_with_the_pack_unit() {
    let units = units_with_rpm();
    assert_eq!(
        clean(decode_dut_profile(&tree_dut_rig_a(), &units, Some("rig_a"))),
        dut_rig_a()
    );
    assert_eq!(
        clean(decode_sim_model(&tree_sim_rig_a(), &units)),
        sim_rig_a()
    );
    // Without the pack's unit, `3000 rpm` is a unit the table does not have.
    let decoded = decode_dut_profile(&tree_dut_rig_a(), &UnitTable::product(), Some("rig_a"));
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[error(
            "unit-unknown",
            Layer::Syntax,
            only(TEXT_DUT_RIG_A, "\"3000 rpm\""),
        )],
    );
}
