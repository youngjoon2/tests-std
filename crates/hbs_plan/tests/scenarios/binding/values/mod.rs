//! Values (description document, sections 3.3, 3.4 and 4.10 items 3 and 4): `$dut.` values of
//! the run's and of the listed profiles, the names of a file (`param`, loop variables, `let`),
//! declared defaults, paths, ranges, the values of a `for each` against the limits, the bounds
//! of loops, tolerances and units, and the temperature rule of a limit.

use hbs_bench::fixtures::{dut_ecu_a, dut_ecu_b, dut_rig_a};
use hbs_catalog::Registry;
use hbs_catalog::fixtures::demo_fan_v1;
use hbs_plan::{
    MAX_EACH_VALUES, MAX_REPEAT, ObservedSource, PlanNodeKind, PlanTestExpr, PlanValue, SlotKind,
    WindowEntry,
};
use hbs_schema::fixtures::{decimal, name, unit, volts};
use hbs_schema::{DiagnosticData, Dimension, Quantity, UnitTable, Value, ValueType};
use hbs_script::fixtures::TEXT_ERRORS_CYCLE;

use super::support::{Declarations, at, binding_of, written};

#[test]
fn a_dut_value_the_run_profile_does_not_hold_is_dut_value_missing_with_the_profile() {
    let file = written(
        "uses supply main\ntest T\n  main.set voltage=$dut.rail.aux.nominal limit=2A\n",
        'a',
    );
    let plan = Declarations::ecu_a().build(&[file.source()], &[]);
    assert_eq!(
        binding_of(&plan, &file.document),
        [at(3, "$dut.rail.aux.nominal", "dut-value-missing")]
    );
    assert_eq!(
        plan.diagnostics()[0].data,
        DiagnosticData::Profile {
            profile: name("ecu_a"),
            limit: None
        }
    );
    assert!(plan.tests()[0].body.is_empty());
}

#[test]
fn the_cycle_file_of_the_error_corpus_names_ecu_b_for_its_alive_id() {
    // Annex A 4.6 item 5, design 6.9: `ecu_a` holds `var.alive_id`, the listed `ecu_b` does not.
    let file = written(TEXT_ERRORS_CYCLE, 'c');
    let declarations = Declarations::example(dut_ecu_a(), vec![dut_ecu_b()]);
    let plan = declarations.build(&[file.source()], &[]);
    let missing: Vec<_> = plan
        .diagnostics()
        .iter()
        .filter(|diagnostic| diagnostic.kind.0 == "dut-value-missing")
        .collect();
    assert_eq!(missing.len(), 1);
    assert_eq!(
        file.document.text(missing[0].range),
        Some("$dut.var.alive_id")
    );
    assert_eq!(
        missing[0].data,
        DiagnosticData::Profile {
            profile: name("ecu_b"),
            limit: None
        }
    );
    // The value of the run's profile is bound: the frame's filter is the alive id of `ecu_a`.
    let body = &plan.tests()[0].body;
    let PlanNodeKind::Invoke(on) = &body[1].kind else {
        panic!("`main.on` binds");
    };
    let Some(WindowEntry::Observer(frame)) = on.windows[0].entries.first() else {
        panic!("the window holds the frame");
    };
    let ObservedSource::Reading(reading) = &frame.observation.source else {
        panic!("a reading");
    };
    assert_eq!(
        reading.args,
        [(
            name("id"),
            PlanValue::Dut {
                path: "var.alive_id".to_owned(),
                value: Value::Int(0x123)
            }
        )]
    );
}

#[test]
fn a_name_of_the_file_is_a_param_a_loop_variable_or_an_earlier_let_of_its_type() {
    let file = written(
        "uses supply main\ntest T\n  main.set voltage=$volts limit=2A\n  let state = main.output\n  main.set voltage=$state limit=2A\n  let state = main.voltage\n  let level = main.voltage\n  main.set voltage=$level limit=2A\n",
        'a',
    );
    let plan = Declarations::ecu_a().build(&[file.source()], &[]);
    assert_eq!(
        binding_of(&plan, &file.document),
        [
            at(3, "$volts", "ref-unknown"),
            at(5, "$state", "ref-type"),
            at(6, "state", "let-duplicate"),
        ]
    );
    // The `let` of a voltage feeds the `set`: a slot, known at run time, without a static
    // limit check.
    let body = &plan.tests()[0].body;
    let lines: Vec<u32> = body.iter().map(|node| node.step.line).collect();
    assert_eq!(lines, [4, 7, 8]);
    let PlanNodeKind::Invoke(set) = &body[2].kind else {
        panic!("the set binds");
    };
    assert!(matches!(set.args[0].1, PlanValue::Slot(_)));
    let slots: Vec<(&str, SlotKind, Option<ValueType>)> = plan
        .slots()
        .iter()
        .map(|slot| (slot.name.as_str(), slot.kind, slot.value_type.clone()))
        .collect();
    assert_eq!(
        slots,
        [
            (
                "state",
                SlotKind::Let,
                Some(ValueType::Enum(
                    ["on", "off", "tripped", "unknown"]
                        .into_iter()
                        .map(name)
                        .collect()
                ))
            ),
            (
                "level",
                SlotKind::Let,
                Some(ValueType::Quantity(Dimension::Voltage))
            ),
        ]
    );
}

#[test]
fn the_declared_defaults_follow_the_written_arguments_with_their_origin() {
    let file = written(
        "uses debugger probe\ntest T\n  expect probe.read32 addr=0x20000000 == 7\n  expect probe.read32 mask=0xFF addr=0x20000000 == 7\n",
        'a',
    );
    let plan = Declarations::ecu_a().build(&[file.source()], &[]);
    assert!(plan.diagnostics().is_empty(), "{:?}", plan.diagnostics());
    let args = |k: usize| {
        let PlanNodeKind::Check(observation) = &plan.tests()[0].body[k].kind else {
            panic!("a check");
        };
        let ObservedSource::Reading(reading) = &observation.source else {
            panic!("a reading");
        };
        reading.args.clone()
    };
    assert_eq!(
        args(0),
        [
            (
                name("addr"),
                PlanValue::Literal(Value::Address(0x2000_0000))
            ),
            (name("mask"), PlanValue::Default(Value::Int(0xFFFF_FFFF))),
        ]
    );
    // A written argument is not a default, in the order written.
    assert_eq!(
        args(1),
        [
            (name("mask"), PlanValue::Literal(Value::Int(0xFF))),
            (
                name("addr"),
                PlanValue::Literal(Value::Address(0x2000_0000))
            ),
        ]
    );
}

#[test]
fn a_path_written_as_text_is_path_needs_raw() {
    let file = written(
        "uses debugger probe\ntest T\n  probe.load image=\"build/app.elf\"\n  probe.load image='build/app.elf'\n",
        'a',
    );
    let plan = Declarations::ecu_a().build(&[file.source()], &[]);
    assert_eq!(
        binding_of(&plan, &file.document),
        [at(3, "\"build/app.elf\"", "path-needs-raw")]
    );
    let PlanNodeKind::Invoke(load) = &plan.tests()[0].body[0].kind else {
        panic!("the raw path binds");
    };
    assert_eq!(
        load.args,
        [
            (
                name("image"),
                PlanValue::Literal(Value::Path("build/app.elf".to_owned()))
            ),
            (name("verify"), PlanValue::Default(Value::Bool(true))),
        ]
    );
}

#[test]
fn every_value_of_a_for_each_is_held_against_the_limit_and_the_duration() {
    let file = written(
        "uses supply main\ntest T\n  for each v in 9 V, 20 V, 12 V\n    main.set voltage=$v limit=2A\n  for each t in 1 s, 0.5 ns\n    wait $t\n",
        'a',
    );
    let plan = Declarations::ecu_a().build(&[file.source()], &[]);
    assert_eq!(
        binding_of(&plan, &file.document),
        [
            at(3, "20 V", "limit-exceeded"),
            at(5, "0.5 ns", "duration-not-whole-ns"),
        ]
    );
    let note = &plan.diagnostics()[0].data;
    let DiagnosticData::Limit(note) = note else {
        panic!("the note of the limit");
    };
    assert_eq!(
        (note.got.clone(), note.from.as_str()),
        (volts(20, 0), "arg:voltage")
    );
    // The limit keeps the `set` (a node in the loop); the wait of a value that is no duration
    // has none.
    let body = &plan.tests()[0].body;
    let nodes = |k: usize| match &body[k].kind {
        PlanNodeKind::ForEach { nodes, .. } => nodes.len(),
        other => panic!("a loop: {other:?}"),
    };
    assert_eq!((nodes(0), nodes(1)), (1, 0));
}

#[test]
fn the_values_of_one_for_each_have_one_type() {
    let file = written(
        "uses supply main\ntest T\n  for each v in 9 V, 2 A\n    main.off\n  for each mode in fast, slow\n    main.off\n",
        'a',
    );
    let plan = Declarations::ecu_a().build(&[file.source()], &[]);
    assert_eq!(
        binding_of(&plan, &file.document),
        [at(3, "2 A", "value-type")]
    );
    let slots: Vec<Option<ValueType>> = plan
        .slots()
        .iter()
        .map(|slot| slot.value_type.clone())
        .collect();
    assert_eq!(
        slots,
        [Some(ValueType::Enum(vec![name("fast"), name("slow")]))]
    );
}

#[test]
fn loops_are_bounded_by_their_count_and_their_values() {
    let count = MAX_REPEAT + 1;
    let values: Vec<String> = (0..=MAX_EACH_VALUES).map(|k| k.to_string()).collect();
    let text = format!(
        "uses supply main\ntest T\n  repeat {MAX_REPEAT}\n    main.off\n  repeat {count}\n    main.off\n  repeat -1\n    main.off\n  for each k in {}\n    main.off\n",
        values.join(", ")
    );
    let file = written(&text, 'a');
    let plan = Declarations::ecu_a().build(&[file.source()], &[]);
    let found = binding_of(&plan, &file.document);
    let kinds: Vec<(usize, &str)> = found
        .iter()
        .map(|(line, _, kind)| (*line, kind.as_str()))
        .collect();
    assert_eq!(
        kinds,
        [
            (5, "repeat-limit"),
            (7, "repeat-limit"),
            (9, "repeat-limit")
        ]
    );
    assert_eq!(found[0].1, count.to_string());
    assert_eq!(found[1].1, "-1");
    let lines: Vec<u32> = plan.tests()[0]
        .body
        .iter()
        .map(|node| node.step.line)
        .collect();
    assert_eq!(lines, [3]);
}

#[test]
fn a_tolerance_binds_as_near_and_its_errors_are_named() {
    let file = written(
        "uses supply main\ntest T\n  expect main.voltage == 12 V +- 5 %\n  expect main.voltage != 12 V +- -1 V\n  expect main.voltage == 12 V +- 1 A\n  expect main.voltage < 12 V +- 1 V\n",
        'a',
    );
    let plan = Declarations::ecu_a().build(&[file.source()], &[]);
    assert_eq!(
        binding_of(&plan, &file.document),
        [
            at(4, "-1 V", "tolerance-below-zero"),
            at(5, "1 A", "dimension-mismatch"),
            at(6, "12 V +- 1 V", "value-type"),
        ]
    );
    let PlanNodeKind::Check(near) = &plan.tests()[0].body[0].kind else {
        panic!("a check");
    };
    assert!(matches!(near.test, PlanTestExpr::Near { .. }));
}

#[test]
fn a_unit_argument_binds_to_a_unit_of_the_table_and_types_the_derived_reading() {
    let file = written(
        "uses console uart\nuses supply main\ntest T\n  uart.send_line text=\"adc?\"\n    within 1 s\n      let v_fw = uart.number pattern=\"V={} mV\" unit=mV\n  expect main.voltage == $v_fw +- 100 mV\n  uart.send_line text=\"adc?\"\n    within 1 s\n      let bad = uart.number pattern=\"V={}\" unit=Volt\n",
        'a',
    );
    let plan = Declarations::ecu_a().build(&[file.source()], &[]);
    assert_eq!(
        binding_of(&plan, &file.document),
        [at(10, "Volt", "unit-unknown")]
    );
    let slot = &plan.slots()[0];
    assert_eq!(
        (slot.name.as_str(), slot.value_type.clone()),
        ("v_fw", Some(ValueType::Quantity(Dimension::Voltage)))
    );
}

/// `demo.fan@1` whose `set_speed` takes a temperature, still bound to the limit kind `speed`,
/// in a registry of that one type: a hand-made type for the temperature rule of a limit.
fn registry_heated_fan() -> Registry {
    let mut fan = demo_fan_v1();
    let Some(set_speed) = fan
        .verbs
        .iter_mut()
        .find(|verb| verb.name.as_str() == "set_speed")
    else {
        panic!("demo.fan@1 has `set_speed`");
    };
    let Some(speed) = set_speed.params.first_mut() else {
        panic!("`set_speed` has a parameter");
    };
    speed.value_type = ValueType::Quantity(Dimension::Temperature);
    Registry::new(vec![fan], UnitTable::product())
        .unwrap_or_else(|error| panic!("one type is a registry: {error:?}"))
}

#[test]
fn a_temperature_held_against_a_limit_of_another_scale_is_temperature_scales() {
    // `rig_a`'s limit `fan_speed`, which binds `cooler`'s `speed`, set in kelvin.
    let mut rig = dut_rig_a();
    let Some(limit) = rig
        .limits
        .iter_mut()
        .find(|limit| limit.name.as_str() == "fan_speed")
    else {
        panic!("rig_a has the limit fan_speed");
    };
    limit.max = Quantity {
        value: decimal(350, 0),
        unit: unit("K"),
    };
    let declarations = Declarations {
        registry: registry_heated_fan(),
        run: rig,
        listed: Vec::new(),
    };
    let file = written(
        "uses demo.fan cooler\ntest T\n  cooler.set_speed speed=20degC\n  cooler.set_speed speed=300K\n  cooler.set_speed speed=400K\n",
        'a',
    );
    let plan = declarations.build(&[file.source()], &[]);
    // `degC` against `K`: the two scales meet in no comparison (S2-C decisions 14 and 15), so
    // the value is `temperature-scales` and its line has no node. One scale is compared.
    assert_eq!(
        binding_of(&plan, &file.document),
        [
            at(3, "20degC", "temperature-scales"),
            at(5, "400K", "limit-exceeded"),
        ]
    );
    let lines: Vec<u32> = plan.tests()[0]
        .body
        .iter()
        .map(|node| node.step.line)
        .collect();
    assert_eq!(lines, [4, 5]);
}
