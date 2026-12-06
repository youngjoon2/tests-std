//! Cases of every kind of finding of section 6, written here as `.hbt` text: each case lists
//! the binding findings `build` must give (kind, severity, layer, range, data) in plan order,
//! the lines that keep a part of the plan (section 4.7), and whether the plan runs. The
//! script's own diagnostics come with the plan unchanged.
//!
//! A range is named by the line and the text it covers; the occurrence counts from 1 within
//! the line.

use hbs_bench::DutProfile;
use hbs_bench::fixtures::{dut_board_a, dut_no_feeds, dut_two_roles};
use hbs_catalog::fixtures::{registry_std, registry_two_majors, supply_v1};
use hbs_catalog::{DeviceType, Param, Registry, SafeDecl, Verb};
use hbs_plan::{Invoke, Plan, PlanKind, PlanNode, PlanNodeKind, PlanValue, WindowEntry};
use hbs_schema::fixtures::{amps, limit_note, name, unit, volts};
use hbs_schema::{
    Diagnostic, DiagnosticData, DiagnosticKind, Dimension, EffectClass, Layer, LimitNote, Quantity,
    TypeName, UnitTable, Value, ValueType,
};
use hbs_script::fixtures::{compare, condition, quantity};
use hbs_script::{CompareOp, NodeKind};

use crate::kind::{KINDS, severity};
use crate::support::{Built, build_with};

/// One expected binding finding.
struct Finding {
    kind: PlanKind,
    line: usize,
    text: &'static str,
    occurrence: usize,
    note: Option<LimitNote>,
}

fn at(kind: PlanKind, line: usize, text: &'static str) -> Finding {
    nth(kind, line, text, 1)
}

fn nth(kind: PlanKind, line: usize, text: &'static str, occurrence: usize) -> Finding {
    Finding {
        kind,
        line,
        text,
        occurrence,
        note: None,
    }
}

fn exceeded(line: usize, text: &'static str, note: LimitNote) -> Finding {
    Finding {
        note: Some(note),
        ..at(PlanKind::LimitExceeded, line, text)
    }
}

struct Case {
    name: &'static str,
    text: &'static str,
    registry: fn() -> Registry,
    dut: fn() -> DutProfile,
    findings: Vec<Finding>,
    /// The lines that hold a part of the plan: tests, nodes, windows, observers.
    parts: Vec<u32>,
    runs: bool,
}

/// A case with the std registry and `board_a`.
fn case(
    name: &'static str,
    text: &'static str,
    findings: Vec<Finding>,
    parts: Vec<u32>,
    runs: bool,
) -> Case {
    Case {
        name,
        text,
        registry: registry_std,
        dut: dut_board_a,
        findings,
        parts,
        runs,
    }
}

/// `board_a` whose role `main` has the type `relay`.
fn dut_main_relay() -> DutProfile {
    let mut dut = dut_board_a();
    dut.roles[0].type_name =
        TypeName::new("relay").unwrap_or_else(|| panic!("`relay` is a type name"));
    dut
}

/// A registry of one type, `supply_v1()` changed by `change`.
fn registry_of(change: fn(&mut DeviceType)) -> Registry {
    let mut supply = supply_v1();
    change(&mut supply);
    Registry::new(vec![supply], UnitTable::product())
        .unwrap_or_else(|error| panic!("one type is a registry: {error:?}"))
}

fn param(param_name: &str, value_type: ValueType, required: bool) -> Param {
    hbs_catalog::fixtures::param(name(param_name), value_type, required)
}

fn verb(verb_name: &str, params: Vec<Param>) -> Verb {
    hbs_catalog::fixtures::verb(name(verb_name), EffectClass::Setpoint, params, Vec::new())
}

/// `supply@1` with verbs whose parameters have the other value types: `config` (an `int`, a
/// `bool` and an enumeration, all required), `label` (a `text`) and `pulse` (an optional
/// duration).
fn registry_value_types() -> Registry {
    registry_of(|supply| {
        supply.verbs.push(verb(
            "config",
            vec![
                param("count", ValueType::Int, true),
                param("enable", ValueType::Bool, true),
                param(
                    "mode",
                    ValueType::Enum(vec![name("fast"), name("slow")]),
                    true,
                ),
            ],
        ));
        supply
            .verbs
            .push(verb("label", vec![param("text", ValueType::Text, true)]));
        supply.verbs.push(verb(
            "pulse",
            vec![param(
                "width",
                ValueType::Quantity(Dimension::Duration),
                false,
            )],
        ));
    })
}

/// `supply@1` whose safe state is confirmed by `voltage == 0 V`: a quantity compared without
/// a tolerance.
fn registry_safe_on_quantity() -> Registry {
    registry_of(|supply| {
        let SafeDecl::Fixed(safe) = &mut supply.safe else {
            panic!("supply@1 has one fixed safe state");
        };
        safe.confirm = condition(
            "voltage == 0 V",
            &["voltage"],
            compare(CompareOp::Eq, quantity("0 V", 0, 0, "V")),
        );
    })
}

/// `supply@1` whose safe verb is not one of its verbs.
fn registry_safe_verb_missing() -> Registry {
    registry_of(|supply| {
        let SafeDecl::Fixed(safe) = &mut supply.safe else {
            panic!("supply@1 has one fixed safe state");
        };
        safe.verb = name("standby");
    })
}

/// `supply@1` whose `on` reads a reading the type does not have.
fn registry_fresh_missing() -> Registry {
    registry_of(|supply| supply.verbs[1].requires_fresh = vec![name("readback")])
}

/// `supply@1` whose `set` holds its voltage against the limit kind `current`.
fn registry_voltage_against_current() -> Registry {
    registry_of(|supply| supply.verbs[0].params[0].limit = Some(name("current")))
}

/// S2-N9b: a `main.on` that no setting of `main` comes before is `energize-unset` on
/// `main.on` (description document, 4.13.1, plan OD-43 (a); 4.10 item 24 handed the check
/// over with the cases it changes). The cases keep their lines and take the warning; a line
/// whose verb resolved counts as the setting even without a node (4.13.7 item 2).
fn cases() -> Vec<Case> {
    use PlanKind::*;
    vec![
        case(
            "role_undeclared",
            "uses supply aux\ntest Case\n  aux.on\n  expect aux.output == on\n",
            // The lines of the role say nothing: the `uses` line's finding stands for them.
            vec![at(RoleUndeclared, 1, "aux")],
            vec![2],
            false,
        ),
        Case {
            dut: dut_main_relay,
            ..case(
                "role_type_mismatch",
                "uses supply main\ntest Case\n  main.on\n",
                vec![at(RoleTypeMismatch, 1, "supply")],
                vec![2],
                false,
            )
        },
        case(
            "role_duplicate",
            "uses supply main\nuses supply main\ntest Case\n  main.on\n",
            vec![
                at(RoleDuplicate, 2, "main"),
                at(EnergizeUnset, 4, "main.on"),
            ],
            vec![3, 4],
            false,
        ),
        case(
            "role_unknown",
            "uses supply main\ntest Case\n  aux.on\n  expect aux.output == on\n  main.on\n    within 1 s\n      expect aux.output == on\n      always aux.output == on\n",
            // An `always` that does not bind is no observer and has no warning.
            vec![
                at(RoleUnknown, 3, "aux"),
                at(RoleUnknown, 4, "aux"),
                at(EnergizeUnset, 5, "main.on"),
                at(RoleUnknown, 7, "aux"),
                at(RoleUnknown, 8, "aux"),
            ],
            vec![2, 5, 6],
            false,
        ),
        Case {
            dut: dut_main_relay,
            ..case(
                "unresolved_type",
                "uses relay main\ntest Case\n  main.on\n",
                vec![at(Unresolved, 1, "relay")],
                vec![2],
                false,
            )
        },
        case(
            "unresolved_verb_and_reading",
            "uses supply main\ntest Case\n  main.reset\n  expect main.temperature > 1 V\n  main.on\n",
            vec![
                at(Unresolved, 3, "reset"),
                at(Unresolved, 4, "temperature"),
                at(EnergizeUnset, 5, "main.on"),
            ],
            vec![2, 5],
            false,
        ),
        Case {
            registry: registry_two_majors,
            ..case(
                "type_ambiguous",
                "uses supply main\ntest Case\n  main.on\n",
                vec![at(TypeAmbiguous, 1, "supply")],
                vec![2],
                false,
            )
        },
        case(
            "group_missing",
            "uses supply main needs protection ramp\ntest Case\n  main.on\n",
            vec![
                at(GroupMissing, 1, "protection"),
                at(GroupMissing, 1, "ramp"),
            ],
            vec![2],
            false,
        ),
        case(
            "primary_undeclared",
            "uses supply main\ntest Case\n  main.set 12V voltage=12V limit=2A\n  main.on\n",
            vec![at(PrimaryUndeclared, 3, "12V")],
            vec![2, 4],
            false,
        ),
        case(
            "arg_unknown",
            "uses supply main\ntest Case\n  main.set voltage=12V limit=2A ramp=1V\n",
            vec![at(ArgUnknown, 3, "ramp")],
            vec![2],
            false,
        ),
        case(
            "arg_missing",
            "uses supply main\ntest Case\n  main.set voltage=12V\n  main.set\n",
            // One per missing parameter, on `ROLE.VERB`.
            vec![
                at(ArgMissing, 3, "main.set"),
                at(ArgMissing, 4, "main.set"),
                at(ArgMissing, 4, "main.set"),
            ],
            vec![2],
            false,
        ),
        case(
            "arg_duplicate",
            "uses supply main\ntest Case\n  main.set voltage=12V voltage=13V limit=2A\n",
            vec![nth(ArgDuplicate, 3, "voltage", 2)],
            vec![2],
            false,
        ),
        case(
            "unit_missing",
            "uses supply main\ntest Case\n  main.set voltage=12 limit=2A\n  wait 100\n  expect main.current > 1\n",
            vec![
                at(UnitMissing, 3, "12"),
                at(UnitMissing, 4, "100"),
                at(UnitMissing, 5, "1"),
            ],
            vec![2],
            false,
        ),
        case(
            "unit_unknown",
            "uses supply main\ntest Case\n  main.set voltage=12Ms limit=2A\n  wait 1 sec\n  expect main.voltage > 12 Volt\n",
            // On the unit word.
            vec![
                at(UnitUnknown, 3, "Ms"),
                at(UnitUnknown, 4, "sec"),
                at(UnitUnknown, 5, "Volt"),
            ],
            vec![2],
            false,
        ),
        case(
            "dimension_mismatch",
            "uses supply main\ntest Case\n  main.set voltage=2A limit=2A\n  wait 5 V\n  expect main.current > 1 V\n",
            vec![
                at(DimensionMismatch, 3, "2A"),
                at(DimensionMismatch, 4, "5 V"),
                at(DimensionMismatch, 5, "1 V"),
            ],
            vec![2],
            false,
        ),
        case(
            "value_type",
            "uses supply main\ntest Case\n  main.set voltage=high limit=2A\n  expect main.output == maybe\n  expect main.output == 1\n  wait soon\n  wait -1 s\n",
            vec![
                at(ValueType, 3, "high"),
                at(ValueType, 4, "maybe"),
                at(ValueType, 5, "1"),
                at(ValueType, 6, "soon"),
                // A time below zero is no duration.
                at(ValueType, 7, "-1 s"),
            ],
            vec![2],
            false,
        ),
        case(
            "limit_exceeded",
            "uses supply main\ntest Case\n  main.set voltage=12V limit=4A\n  main.set voltage=17000mV limit=2A\n",
            // The value as written: `17000mV` is held against 16 V without converting it.
            vec![
                exceeded(
                    3,
                    "4A",
                    limit_note(
                        "rail.vbat.max_current",
                        "current",
                        amps(3, 0),
                        amps(4, 0),
                        "arg:limit",
                    ),
                ),
                exceeded(
                    4,
                    "17000mV",
                    limit_note(
                        "rail.vbat.max",
                        "voltage",
                        volts(16, 0),
                        Quantity {
                            value: hbs_schema::fixtures::decimal(17000, 0),
                            unit: unit("mV"),
                        },
                        "arg:voltage",
                    ),
                ),
            ],
            vec![2, 3, 4],
            false,
        ),
        Case {
            dut: dut_two_roles,
            ..case(
                "limit_exceeded_of_the_role",
                "uses supply main\nuses supply aux\ntest Case\n  main.set voltage=6V limit=1A\n  aux.set voltage=6V limit=1A\n",
                // Each role is held against its own rail: 6 V is within `vbat`, above `vaux`.
                vec![exceeded(
                    5,
                    "6V",
                    limit_note(
                        "rail.vaux.max",
                        "voltage",
                        volts(55, 1),
                        volts(6, 0),
                        "arg:voltage",
                    ),
                )],
                vec![3, 4, 5],
                false,
            )
        },
        case(
            "limit_negative",
            "uses supply main\ntest Case\n  main.set voltage=-1V limit=2A\n",
            vec![at(LimitNegative, 3, "-1V")],
            vec![2, 3],
            false,
        ),
        case(
            "limit_incomparable",
            "uses supply main\ntest Case\n  main.set voltage=0.000000000000000000000000000001uV limit=2A\n",
            // In volts the value needs 36 decimals: the exact comparison cannot hold it, so it
            // is no value of the line (the guard would find it incomparable).
            vec![at(ValueType, 3, "0.000000000000000000000000000001uV")],
            vec![2],
            false,
        ),
        Case {
            registry: registry_voltage_against_current,
            ..case(
                "limit_of_another_dimension",
                "uses supply main\ntest Case\n  main.set voltage=12V limit=2A\n",
                vec![at(DimensionMismatch, 3, "12V")],
                vec![2],
                false,
            )
        },
        Case {
            dut: dut_no_feeds,
            ..case(
                "limit_unbound",
                "uses supply main\ntest Case\n  main.set voltage=12V limit=2A\n  main.on\n",
                vec![
                    at(LimitUnbound, 3, "main.set"),
                    at(LimitUnbound, 3, "main.set"),
                    at(LimitUnbound, 4, "main.on"),
                    at(LimitUnbound, 4, "main.on"),
                ],
                vec![2, 3, 4],
                false,
            )
        },
        case(
            "field_unknown",
            "uses supply main\ntest Case\n  expect main.voltage.peak > 1 V\n  expect main.setpoint > 1 V\n  expect main.setpoint.voltage > 1 V\n",
            // A reading of several fields named without one: on the reading.
            vec![at(FieldUnknown, 3, "peak"), at(FieldUnknown, 4, "setpoint")],
            vec![2, 5],
            false,
        ),
        case(
            "operand_not_allowed",
            "uses supply main\ntest Case\n  expect output == on\n",
            vec![at(OperandNotAllowed, 3, "output")],
            vec![2],
            false,
        ),
        case(
            "eq_needs_tolerance",
            "uses supply main\ntest Case\n  expect main.voltage == 12 V\n  expect main.current != 0 A\n  expect main.output != off\n",
            vec![at(EqNeedsTolerance, 3, "=="), at(EqNeedsTolerance, 4, "!=")],
            vec![2, 5],
            false,
        ),
        case(
            "window_from_send",
            "uses supply main\ntest Case\n  main.on\n    within 1 s\n      always main.voltage in 11 V .. 13 V\n",
            vec![
                at(EnergizeUnset, 3, "main.on"),
                at(WindowFromSend, 5, "always"),
            ],
            vec![2, 3, 4, 5],
            true,
        ),
        case(
            "always_needs_window",
            // S2-N9a: the place rule is the script's (`always-needs-window`, structure); the
            // binding adds nothing and the line has no node (description document, 4.12).
            "uses supply main\ntest Case\n  always main.voltage in 11 V .. 13 V\n",
            Vec::new(),
            vec![2],
            false,
        ),
        case(
            "empty_window",
            // The second window holds only a line the script breaks (`child-not-allowed`).
            // S2-N9a: the script's `empty-window` and `child-not-allowed` stand for them; the
            // windows stay without observers (description document, 4.12).
            "uses supply main\ntest Case\n  main.on\n    within 1 s\n  main.off\n    within 1 s\n      main.on\n",
            vec![at(EnergizeUnset, 3, "main.on")],
            vec![2, 3, 4, 5, 6],
            false,
        ),
        case(
            "duration_not_whole_ns",
            "uses supply main\ntest Case\n  wait 0.5 ns\n  main.on\n    within 1.5 ns\n      expect main.output == on\n",
            // A window without its length is no window.
            vec![
                at(DurationNotWholeNs, 3, "0.5 ns"),
                at(EnergizeUnset, 4, "main.on"),
                at(DurationNotWholeNs, 5, "1.5 ns"),
            ],
            vec![2, 4],
            false,
        ),
        case(
            "not_supported_yet",
            // A code command (stage 5): the one form the binding does not plan after S2-N9a
            // (annex A 4.6 item 9), as the source of a condition, on the line.
            "uses supply main\ntest Case\n  expect call power_up == on\n  main.on\n",
            vec![
                at(CallOutputUnavailable, 3, "expect call power_up == on"),
                at(EnergizeUnset, 4, "main.on"),
            ],
            vec![2, 4],
            false,
        ),
        case(
            "file_scope_and_windows_of_contract_25",
            // S2-N9a binds what `not_supported_yet` pinned before (plan W-2 (a)): file scope, a
            // second window, a delay, `full`, a window at block position. The file teardown's
            // `aux` is unknown.
            "uses supply main\nsetup\n  main.on\nteardown\n  aux.off\ntest Case\n  main.on\n    within 1 s\n      expect main.output == on\n    within 2 s\n      expect main.output == on\n  main.off\n    within 100 ms .. 1 s\n      expect main.output == off\n  main.off\n    within 1 s full\n      expect main.output == off\n  within 1 s\n    expect main.output == on\n",
            vec![
                at(EnergizeUnset, 3, "main.on"),
                at(RoleUnknown, 5, "aux"),
                at(EnergizeUnset, 7, "main.on"),
            ],
            vec![6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18],
            false,
        ),
        case(
            "lines_under_an_action_without_node",
            "uses supply main\ntest Case\n  main.set voltage=12V\n    within 1 s\n      expect main.output == maybe\n      expect aux.output == on\n",
            vec![at(ArgMissing, 3, "main.set")],
            vec![2],
            false,
        ),
        case(
            "later_forms_are_bound_by_contract_25",
            "uses supply main\ntest Case\n  main.acme.ramp rate=1\n  repeat 3\n    main.on\n  main.set voltage=12V +- 1V limit=2A\n  main.on\n",
            // S2-N9a binds the later forms this case pinned as `call-output-unavailable` (plan W-2
            // (a)): a vendor action names nothing the registry declares (`unresolved` on
            // `VENDOR.VERB`, plan OD-44 (c)), `repeat` is a node, and a tolerance is no value of
            // an argument (`value-type`).
            vec![
                at(Unresolved, 3, "acme.ramp"),
                at(EnergizeUnset, 5, "main.on"),
                at(ValueType, 6, "12V +- 1V"),
            ],
            vec![2, 4, 7],
            false,
        ),
        Case {
            registry: registry_value_types,
            ..case(
                "value_types",
                "uses supply main\ntest Case\n  main.config count=3 enable=true mode=fast\n  main.config count=3.0 enable=yes mode=medium\n  main.config count=3V enable=false mode=slow\n  main.label text=word\n  main.label text=\"quoted\"\n  main.pulse\n",
                // S2-N9a: a string binds to a `text` (it was a later form, plan W-2 (a)).
                vec![
                    at(ValueType, 4, "3.0"),
                    at(ValueType, 4, "yes"),
                    at(ValueType, 4, "medium"),
                    at(ValueType, 5, "3V"),
                    at(ValueType, 6, "word"),
                ],
                vec![2, 3, 7, 8],
                false,
            )
        },
        Case {
            registry: registry_safe_on_quantity,
            ..case(
                "safe_state_lowered_like_a_condition",
                "uses supply main\ntest Case\n  main.on\n",
                // The type file is not this document: on the type of the `uses` line.
                vec![at(EqNeedsTolerance, 1, "supply")],
                vec![2],
                false,
            )
        },
        Case {
            registry: registry_safe_verb_missing,
            ..case(
                "safe_verb_missing",
                "uses supply main\ntest Case\n  main.on\n",
                vec![at(Unresolved, 1, "supply")],
                vec![2],
                false,
            )
        },
        Case {
            registry: registry_fresh_missing,
            ..case(
                "precondition_reading_missing",
                "uses supply main\ntest Case\n  main.on\n  main.off\n",
                vec![at(Unresolved, 3, "main.on")],
                vec![2, 4],
                false,
            )
        },
    ]
}

/// The lines of every part of a plan, in plan order.
fn part_lines(plan: &Plan) -> Vec<u32> {
    fn node_lines(node: &PlanNode, lines: &mut Vec<u32>) {
        lines.push(node.step.line);
        if let PlanNodeKind::Invoke(Invoke { windows, .. }) = &node.kind {
            for window in windows {
                lines.push(window.step.line);
                lines.extend(window.entries.iter().map(|entry| match entry {
                    WindowEntry::Observer(observer) => observer.step.line,
                    WindowEntry::Let(other) => {
                        panic!("the stage-1 binding makes no `let`: {other:?}")
                    }
                    WindowEntry::Ordered(other) => {
                        panic!("the stage-1 binding makes no ordered expectation: {other:?}")
                    }
                }));
            }
        }
    }
    let mut lines = Vec::new();
    for test in plan.tests() {
        lines.push(test.step.line);
        for node in test.setup.iter().chain(&test.body).chain(&test.teardown) {
            node_lines(node, &mut lines);
        }
    }
    lines
}

/// A finding of a stage-1 kind takes the severity of section 6's table (`tests/kind`); the one
/// kind of contract 25 the cases take (`energize-unset`) has its own, a warning (4.12, pinned
/// by `tests/skeleton`).
fn expected(built: &Built, finding: &Finding) -> Diagnostic {
    let stage_one = KINDS.iter().any(|(kind, _)| *kind == finding.kind);
    Diagnostic::paired(
        if stage_one {
            severity(finding.kind)
        } else {
            finding.kind.severity()
        },
        Layer::Binding,
        DiagnosticKind(finding.kind.as_str()),
        built.at(finding.line, finding.text, finding.occurrence),
        hbs_schema::language::LocalizedText {
            english: String::new(),
            korean: String::new(),
        },
        match &finding.note {
            Some(note) => DiagnosticData::Limit(note.clone()),
            None => DiagnosticData::None,
        },
    )
}

#[test]
fn every_case_gives_its_findings_its_parts_and_its_verdict_on_running() {
    for case in cases() {
        let built = build_with(case.text, &(case.registry)(), &(case.dut)());
        let findings: Vec<Diagnostic> = case
            .findings
            .iter()
            .map(|finding| expected(&built, finding))
            .collect();
        assert_eq!(built.binding(), findings, "{}: findings", case.name);
        // The script's diagnostics come unchanged and in their order.
        assert_eq!(built.syntax(), built.script.diagnostics, "{}", case.name);
        assert_eq!(part_lines(&built.plan), case.parts, "{}: parts", case.name);
        assert_eq!(
            built.plan.into_runnable().is_ok(),
            case.runs,
            "{}: runs",
            case.name
        );
    }
}

#[test]
fn every_kind_of_section_6_has_a_case() {
    let cases = cases();
    for (kind, spelling) in KINDS {
        let found = cases
            .iter()
            .any(|case| case.findings.iter().any(|finding| finding.kind == kind));
        assert!(found, "no case gives {spelling}");
    }
}

#[test]
fn only_the_cases_that_break_a_rule_of_the_script_have_script_findings() {
    // The script reads the whole grammar (S2-N4a): a later form is a typed line, and the
    // script finds only what its own rules of places and windows say (`hbs_script.md` 19).
    // `empty_window` holds a window without lines and a line its window does not take,
    // `always_needs_window` an `always` outside a window, and
    // `file_scope_and_windows_of_contract_25` a window at block position right after an action
    // (`window-not-attached`).
    for case in cases() {
        let built = build_with(case.text, &(case.registry)(), &(case.dut)());
        let breaks_a_rule = matches!(
            case.name,
            "empty_window" | "always_needs_window" | "file_scope_and_windows_of_contract_25"
        );
        assert_eq!(
            !built.script.diagnostics.is_empty(),
            breaks_a_rule,
            "{}: {:?}",
            case.name,
            built.script.diagnostics
        );
    }
}

fn invoke(node: &PlanNode) -> &Invoke {
    match &node.kind {
        PlanNodeKind::Invoke(invoke) => invoke,
        other => panic!("not an action: {other:?}"),
    }
}

#[test]
fn values_of_the_other_types_are_bound_as_written() {
    let built = build_with(
        "uses supply main\ntest Case\n  main.config count=3 enable=true mode=fast\n  main.pulse\n",
        &registry_value_types(),
        &dut_board_a(),
    );
    let body = &built.plan.tests()[0].body;
    assert_eq!(
        invoke(&body[0]).args,
        [
            (name("count"), PlanValue::Literal(Value::Int(3))),
            (name("enable"), PlanValue::Literal(Value::Bool(true))),
            (name("mode"), PlanValue::Literal(Value::Word(name("fast")))),
        ]
    );
    // An optional parameter not written is not filled in.
    assert!(invoke(&body[1]).args.is_empty());
}

#[test]
fn a_negative_value_has_no_note_below_the_minimum() {
    let built = build_with(
        "uses supply main\ntest Case\n  main.set voltage=-1V limit=2A\n",
        &registry_std(),
        &dut_board_a(),
    );
    let node = &built.plan.tests()[0].body[0];
    assert!(invoke(node).below_min.is_empty());
}

#[test]
fn a_value_below_the_minimum_is_allowed_and_noted_as_written() {
    let built = build_with(
        "uses supply main\ntest Case\n  main.set voltage=5000mV limit=2A\n",
        &registry_std(),
        &dut_board_a(),
    );
    assert!(built.plan.diagnostics().is_empty());
    let five = Quantity {
        value: hbs_schema::fixtures::decimal(5000, 0),
        unit: unit("mV"),
    };
    let node = &built.plan.tests()[0].body[0];
    assert_eq!(
        invoke(node).below_min,
        [limit_note(
            "rail.vbat.min",
            "voltage",
            volts(6, 0),
            five.clone(),
            "arg:voltage"
        )]
    );
    assert_eq!(
        invoke(node).args,
        [
            (name("voltage"), PlanValue::Literal(Value::Quantity(five))),
            (
                name("limit"),
                PlanValue::Literal(Value::Quantity(amps(2, 0)))
            ),
        ]
    );
    assert!(built.plan.into_runnable().is_ok());
}

#[test]
fn on_one_start_the_script_diagnostic_comes_first() {
    // `aux.on` after `teardown` is out of order (the script, on the line) and names an
    // unknown role (the binding, on the role): both start at the same byte.
    let built = build_with(
        "uses supply main\ntest Case\n  teardown\n    main.off\n  aux.on\n",
        &registry_std(),
        &dut_board_a(),
    );
    let kinds: Vec<&str> = built
        .plan
        .diagnostics()
        .iter()
        .map(|diagnostic| diagnostic.kind.0)
        .collect();
    assert_eq!(kinds, ["section-order", "role-unknown"]);
    let starts: Vec<usize> = built
        .plan
        .diagnostics()
        .iter()
        .map(|diagnostic| diagnostic.range.start)
        .collect();
    assert_eq!(starts[0], starts[1]);
    assert!(matches!(
        built.script.nodes[1].children[1].kind,
        NodeKind::Action(_)
    ));
}

#[test]
fn a_window_and_its_judging_lines_have_the_path_of_their_action() {
    let built = build_with(
        "uses supply main\ntest Case\n  setup\n    main.on\n      within 1 s\n        expect main.output == on\n",
        &registry_std(),
        &dut_board_a(),
    );
    let setup = vec![
        hbs_schema::ScopeSeg::File,
        hbs_schema::ScopeSeg::Test(1),
        hbs_schema::ScopeSeg::Setup,
    ];
    let node = &built.plan.tests()[0].setup[0];
    assert_eq!(node.step.path, setup);
    let window = invoke(node)
        .windows
        .first()
        .unwrap_or_else(|| panic!("the action has its window"));
    assert_eq!((window.step.line, &window.step.path), (5, &setup));
    let Some(WindowEntry::Observer(observer)) = window.entries.first() else {
        panic!("the window has its judging line");
    };
    assert_eq!((observer.step.line, &observer.step.path), (6, &setup));
}
