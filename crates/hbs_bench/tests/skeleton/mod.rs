//! The functions that were stage stubs of contract 23 (`hbs_bench.md` 15.1) answer by their
//! behaviour now (S2-N7): each decoder decodes, the empty chain is `chain-empty`, the
//! resolution, the intersection and the fingerprint give their answers. And the profile
//! decoder's answer for a file with `extends` (16.7), which replaced its stage-1 answer
//! `not-supported-yet`. The full tables of each function are in their own modules.

use hbs_bench::fixtures::{bench_desk3, dut_board_a, dut_ecu_a, limit_binding, opened_desk3};
use hbs_bench::{
    Bench, BoundSource, EffectiveLimit, RatingCheck, RoleType, decode_bench, decode_dut_layer,
    decode_dut_profile, decode_manifest, decode_project, intersect, resolve_profile,
    resolve_wiring, safety_fingerprint_text,
};
use hbs_schema::fixtures::{TreeBuilder, TreeItem, name, type_id, volts};
use hbs_schema::{Layer, Rating, Severity, Tree, UnitTable};

use crate::support::{assert_findings, error, finding, only, range, whole};

fn small_tree(text: &str) -> Tree {
    TreeBuilder::new("small", text)
        .pair("schema", TreeItem::integer(1))
        .pair("name", TreeItem::text("x"))
        .finish()
}

/// The decoders of contract 23 read the same small file by their own schemas: a bench, a
/// layer, a project file without `name`, a manifest without its required keys.
#[test]
fn the_decoders_of_contract_23_decode() {
    let text = "schema = 1\nname = \"x\"\n";
    let tree = small_tree(text);

    let bench = decode_bench(&tree, Some("x"));
    assert!(bench.diagnostics.is_empty(), "{:?}", bench.diagnostics);
    assert_eq!(
        bench.value,
        Some(Bench {
            name: name("x"),
            devices: Vec::new(),
            wiring: Vec::new(),
            dut_wiring: Vec::new(),
        })
    );

    // A layer waits for its chain before it warns about the model.
    let layer = decode_dut_layer(&tree, &UnitTable::product(), None);
    assert!(layer.diagnostics.is_empty(), "{:?}", layer.diagnostics);
    let layer = layer.value.expect("a layer");
    assert_eq!(layer.name(), &name("x"));
    assert_eq!(layer.extends(), None);

    let project = decode_project(&tree);
    assert_eq!(project.value, None);
    assert_findings(
        &project.diagnostics,
        &[error("key-unknown", Layer::Structure, only(text, "name"))],
    );

    // The manifest has no `schema` and no `name` (29, item 15).
    let manifest = decode_manifest(&tree, None);
    assert_eq!(manifest.value, None);
    let missing = error("key-missing", Layer::Structure, whole(text));
    assert_findings(
        &manifest.diagnostics,
        &[
            error("key-unknown", Layer::Structure, only(text, "schema")),
            error("key-unknown", Layer::Structure, only(text, "name")),
            missing.clone(),
            missing.clone(),
            missing.clone(),
            missing.clone(),
            missing,
        ],
    );
}

/// The empty chain has no file: no value, and `chain-empty` at `0..0` (17, 29 item 18).
#[test]
fn the_empty_chain_is_chain_empty() {
    let resolved = resolve_profile(&[]);
    assert_eq!(resolved.value, None);
    assert_findings(
        &resolved.diagnostics,
        &[error("chain-empty", Layer::Structure, range(0, 0))],
    );
}

/// The resolution, the intersection and the fingerprint answer: `main` of `ecu_a` resolves on
/// `desk3`, 16 V under a 30 V rating stays the limit's, and the text starts with its header.
#[test]
fn wiring_intersection_and_fingerprint_answer() {
    let types = vec![RoleType {
        role: name("main"),
        type_id: type_id("supply", 1),
    }];
    let wiring = resolve_wiring(&bench_desk3(), &dut_ecu_a(), &types, &opened_desk3());
    assert_eq!(
        wiring
            .roles
            .iter()
            .map(|role| &role.role)
            .collect::<Vec<_>>(),
        vec![&name("main")]
    );
    let binding = limit_binding(name("voltage"), volts(16, 0), "rail.vbat.max".to_owned());
    let rating = Rating {
        kind: name("voltage"),
        min: None,
        max: volts(30, 0),
    };
    assert_eq!(
        intersect(&binding, Some(&volts(12, 0)), &rating),
        Ok(RatingCheck::Covered(EffectiveLimit {
            kind: name("voltage"),
            min: None,
            max: volts(16, 0),
            max_from: BoundSource::Limit,
            origin: "rail.vbat.max".to_owned(),
            min_origin: None,
            min_from: None,
            rating_min: None,
        }))
    );
    let text = safety_fingerprint_text(&dut_ecu_a(), &wiring.roles, &[]).expect("a text");
    assert!(text.starts_with("hbs-safety 1\n"), "{text}");
}

/// A file with `extends` given to the decoder of one file has `extends-needs-chain` on the
/// key and no value: its chain is read by `hbs_files` and resolved by `resolve_profile`
/// (16.7). This replaced the stage-1 answer `not-supported-yet` (S2-C decisions 23, handed
/// over to S2-N7).
#[test]
fn the_profile_decoder_needs_the_chain_for_a_file_with_extends() {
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
            "extends-needs-chain",
            Severity::Error,
            Layer::Binding,
            only(text, "extends"),
        )],
    );
    // A profile without `extends` keeps every member of contract 23 "nothing declared".
    assert_eq!(dut_board_a().extends, None);
}

/// Contract change P2-C (`hbs_bench.md` 33.3 and 34.1): the decoder of a bench's local layer,
/// the layering of two layers and the decoder of a suite file are skeletons. Each answers the
/// one finding `not-in-this-stage` (error, structure, `0..0`) and no value. Catches a skeleton
/// that gives a value, that gives no finding (a value-less answer must say why), or that uses
/// another kind; packages LB-N and SUITE-N1 replace this test with the tables of behaviour.
#[test]
fn the_local_layer_and_the_suite_decoders_are_skeletons() {
    let text = "schema = 1\nname = \"x\"\n";
    let tree = small_tree(text);
    let skeleton = [error("not-in-this-stage", Layer::Structure, range(0, 0))];

    let local = hbs_bench::local::decode_bench_local(&tree, Some("x"));
    assert_eq!(local.value, None);
    assert_findings(&local.diagnostics, &skeleton);

    let Some(shared) = decode_bench(&tree, Some("x")).value else {
        panic!("the small file is a bench");
    };
    let layered = hbs_bench::local::layer_bench(&shared, None);
    assert_eq!(layered.value, None);
    assert_findings(&layered.diagnostics, &skeleton);

    let suite = hbs_bench::suite::decode_suite(&tree, Some("x"));
    assert_eq!(suite.value, None);
    assert_findings(&suite.diagnostics, &skeleton);
}
