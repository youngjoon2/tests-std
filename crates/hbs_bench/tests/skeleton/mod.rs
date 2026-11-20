//! The stage stubs of contract 23 (`hbs_bench.md`, the skeleton table): each decoder answers
//! one finding `not-in-this-stage` (error, structure) on the root table and no value; the
//! resolution, the intersection and the fingerprint answer their own stub. The stage-1
//! decoder keeps its stage-1 answer for the keys of contract 23 (S2-C plan W-1). The wave
//! package of `hbs_bench` (S2-N7) replaces these tests with the behaviour.

use hbs_bench::fixtures::{
    TEXT_BENCH_DESK3, bench_desk3, dut_board_a, dut_ecu_a, limit_binding, opened_desk3,
};
use hbs_bench::{
    BenchKind, FingerprintError, IntersectError, RoleType, Wiring, WiringProblem, decode_bench,
    decode_dut_layer, decode_dut_profile, decode_manifest, decode_project, intersect,
    resolve_profile, resolve_wiring, safety_fingerprint_text,
};
use hbs_schema::fixtures::{TreeBuilder, TreeItem, name, type_id, volts};
use hbs_schema::{Decoded, Layer, Rating, Severity, Tree, UnitTable};
use hbs_text::ByteRange;

use crate::support::{assert_findings, finding, only, whole};

/// The one finding of a stub decoder.
fn assert_stub<T: std::fmt::Debug>(decoded: &Decoded<T>, range: ByteRange) {
    assert!(decoded.value.is_none(), "{:?}", decoded.value);
    assert_findings(
        &decoded.diagnostics,
        &[finding(
            "not-in-this-stage",
            Severity::Error,
            Layer::Structure,
            range,
        )],
    );
}

fn small_tree(text: &str) -> Tree {
    TreeBuilder::new("small", text)
        .pair("schema", TreeItem::integer(1))
        .pair("name", TreeItem::text("x"))
        .finish()
}

#[test]
fn the_decoders_of_contract_23_answer_the_stage_stub_on_the_root() {
    let text = "schema = 1\nname = \"x\"\n";
    let tree = small_tree(text);
    assert_stub(&decode_bench(&tree, Some("x")), whole(text));
    assert_stub(&decode_project(&tree), whole(text));
    assert_stub(&decode_manifest(&tree, Some("x")), whole(text));
    assert_stub(
        &decode_dut_layer(&tree, &UnitTable::product(), None),
        whole(text),
    );
    assert_eq!(BenchKind::NotInThisStage.as_str(), "not-in-this-stage");
}

/// No layer exists before the wave package, so the chain is the empty one here.
#[test]
fn resolving_a_chain_answers_the_stage_stub() {
    assert_stub(&resolve_profile(&[]), ByteRange { start: 0, end: 0 });
}

#[test]
fn wiring_intersection_and_fingerprint_answer_their_stubs() {
    let types = vec![RoleType {
        role: name("main"),
        type_id: type_id("supply", 1),
    }];
    assert_eq!(
        resolve_wiring(&bench_desk3(), &dut_ecu_a(), &types, &opened_desk3()),
        Wiring {
            roles: Vec::new(),
            problems: vec![WiringProblem::NotInThisStage],
        }
    );
    let binding = limit_binding(name("voltage"), volts(16, 0), "rail.vbat.max".to_owned());
    let rating = Rating {
        kind: name("voltage"),
        min: None,
        max: volts(30, 0),
    };
    assert_eq!(
        intersect(&binding, Some(&volts(12, 0)), &rating),
        Err(IntersectError::NotInThisStage)
    );
    assert_eq!(
        safety_fingerprint_text(&dut_ecu_a(), &[], &[]),
        Err(FingerprintError::NotInThisStage)
    );
}

/// The stage-1 decoder keeps its answer `not-supported-yet` for a key that contract 23 adds
/// (W-1: the answer of every stage-1 input stays until the wave package).
#[test]
fn the_stage_1_profile_decoder_keeps_its_answer_for_the_keys_of_contract_23() {
    let text = "schema = 1\nname = \"x\"\nsim = \"x.sim.toml\"\nextends = \"ecu_a\"\n";
    let tree = TreeBuilder::new("extends", text)
        .pair("schema", TreeItem::integer(1))
        .pair("name", TreeItem::text("x"))
        .pair("sim", TreeItem::text("x.sim.toml"))
        .pair("extends", TreeItem::text("ecu_a"))
        .finish();
    let decoded = decode_dut_profile(&tree, &UnitTable::product(), None);
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[finding(
            "not-supported-yet",
            Severity::Error,
            Layer::Structure,
            only(text, "extends"),
        )],
    );
    // A stage-1 profile decodes with every member of contract 23 "nothing declared".
    assert_eq!(dut_board_a().extends, None);
    assert!(TEXT_BENCH_DESK3.starts_with("schema = 1\n"));
}
