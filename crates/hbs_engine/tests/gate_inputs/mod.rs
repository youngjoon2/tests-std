//! Row h validates hand input shapes, never claims to have passed the safety gate.

mod data;

use hbs_bench::{decode_bench, decode_dut_profile, decode_sim_model};
use hbs_catalog::fixtures::registry_std;
use hbs_schema::fixtures::{TreeBuilder, TreeItem};
use hbs_schema::{TreeKind, UnitTable};

use crate::harness::Twin;
use crate::lines::plan_of;

fn file_bytes(file: &str, text: &str) {
    assert!(!text.is_empty(), "{file}");
    assert!(text.ends_with('\n'), "{file}: final LF");
    assert!(!text.contains('\r'), "{file}: CR");
    assert!(!text.starts_with('\u{feff}'), "{file}: BOM");
}

#[test]
fn the_hand_profile_model_and_scripts_form_runnable_inputs_except_the_named_limit_case() {
    let units = UnitTable::product();
    for (file, text) in [
        ("gate.dut.toml", data::PROFILE),
        ("gate.sim.toml", data::MODEL),
    ] {
        file_bytes(file, text);
        assert_eq!(text.lines().next(), Some("schema = 1"));
    }
    let decoded = decode_dut_profile(&data::profile_tree(), &units, Some("gate"));
    assert!(decoded.diagnostics.is_empty(), "{:?}", decoded.diagnostics);
    let profile = decoded.value.unwrap();
    assert_eq!(profile.roles.len(), 2);
    assert_eq!(profile.rails.len(), 2);
    let decoded = decode_sim_model(&data::model_tree(), &units);
    assert!(decoded.diagnostics.is_empty(), "{:?}", decoded.diagnostics);
    let model = decoded.value.unwrap();
    assert_eq!(model.rules.len(), 2);
    let registry = registry_std();
    let _world = Twin::new(&registry, &profile, Some(&model));
    for (file, text) in [("power.hbt", data::POWER), ("parallel.hbt", data::PARALLEL)] {
        file_bytes(file, text);
        let plan = plan_of(text, &registry, &profile);
        let result = plan.into_runnable();
        assert!(result.is_ok(), "{file}: {result:?}");
    }
    file_bytes("limit.hbt", data::LIMIT);
    let limit = plan_of(data::LIMIT, &registry, &profile);
    assert!(
        limit
            .diagnostics()
            .iter()
            .any(|d| d.kind.0 == "limit-exceeded")
    );
    assert!(limit.into_runnable().is_err());
}

#[test]
fn the_hand_bench_has_only_document_addresses_and_exact_distinct_channel_bindings() {
    file_bytes("gate.bench.toml", data::BENCH);
    assert_eq!(data::BENCH.lines().next(), Some("schema = 1"));
    let decoded = decode_bench(&data::bench_tree(), Some("gate"));
    assert!(decoded.diagnostics.is_empty(), "{:?}", decoded.diagnostics);
    let bench = decoded.value.unwrap();
    assert_eq!(bench.devices.len(), 2);
    assert_eq!(bench.wiring.len(), 2);
    let addresses: Vec<_> = bench
        .devices
        .iter()
        .map(|device| {
            hbs_bench::TransportAddress::read(&device.address.as_ref().unwrap().value)
                .unwrap()
                .normal_form()
        })
        .collect();
    assert_eq!(addresses, ["tcp:192.0.2.1:1234", "serial:COM99"]);
    assert_eq!(bench.devices[0].expect[0].1, "EXAMPLE0001");
    assert_eq!(bench.devices[1].expect[0].1, "EXAMPLE0002");
    assert_eq!(bench.devices[1].unit, Some(2));
}

#[test]
fn every_fault_plan_matches_the_separate_hand_tokens_and_the_declared_kind_shape() {
    file_bytes("empty.faults.toml", data::EMPTY_FAULTS);
    let empty = TreeBuilder::new("empty.faults.toml", data::EMPTY_FAULTS)
        .pair("schema", TreeItem::integer(1))
        .finish();
    assert_eq!(empty.root.entries.len(), 1);
    let mut kinds = Vec::new();
    for fault in data::FAULTS {
        file_bytes(fault.file, fault.text);
        assert_eq!(fault.text.lines().next(), Some("schema = 1"));
        let tree = data::fault_tree(*fault);
        assert_eq!(tree.root.entries.len(), 2);
        let TreeKind::Array(items) = &tree.root.get("fault").unwrap().value.kind else {
            panic!("fault array")
        };
        assert_eq!(items.len(), 1);
        match (fault.kind, fault.extra) {
            ("reject", data::FaultValue::Detail(text)) => assert!(!text.is_empty()),
            ("out_of_limit", data::FaultValue::Reading { field, value }) => {
                assert_eq!(field, "voltage");
                assert_eq!(value, "20 V");
                assert!(matches!(fault.member, "voltage" | "setpoint"));
            }
            ("exit", data::FaultValue::Exit(code)) => assert!((0..=255).contains(&code)),
            ("no_reply" | "late_reply", data::FaultValue::None) => {}
            _ => panic!("wrong fields for {}", fault.file),
        }
        if !kinds.contains(&fault.kind) {
            kinds.push(fault.kind);
        }
    }
    assert_eq!(
        kinds,
        ["reject", "no_reply", "late_reply", "exit", "out_of_limit"]
    );
    // This is a shape test, not the simhost decoder or fault behavior (S3-F1).
}

#[test]
fn replay_fragments_have_the_declared_header_blocks_and_directive_positions() {
    for (file, script) in data::SCRIPTS {
        file_bytes(file, script);
        let mut lines = script.lines();
        assert!(lines.next().unwrap().starts_with("hbs-transcript 1 gate "));
        let mut request = false;
        let mut response = false;
        let mut grip = false;
        let mut ended = false;
        for line in lines {
            assert!(!ended, "{file}: after end directive");
            if line.starts_with("! grip ") {
                assert!(!request && !grip, "{file}: misplaced grip");
                assert!(matches!(
                    line,
                    "! grip port" | "! grip file example_port.lock"
                ));
                grip = true;
            } else if let Some(raw) = line.strip_prefix("> ") {
                assert!(!request, "{file}: unexpected second request");
                assert!(raw.starts_with('{') && raw.ends_with('}'));
                request = true;
            } else if let Some(raw) = line.strip_prefix("< ") {
                assert!(request && !response, "{file}: reply without request");
                assert!(raw.starts_with('{') && raw.ends_with('}'));
                response = true;
            } else {
                assert!(request && response, "{file}: end before exchange");
                assert!(matches!(line, "! hold" | "! stall" | "! linger"));
                ended = true;
            }
        }
        assert!(request && response && ended, "{file}");
        assert_eq!(grip, file.starts_with("orphan_"));
    }
    // The pure crate cannot link wire/testkit. JSON codec and directive execution are
    // explicitly left to S3-N4w/S3-F1 and the consuming gate tests, not counted as passed.
}
