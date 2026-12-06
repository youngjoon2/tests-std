//! `build` on the scenario test files (section 11): the plan of each scenario is its hand-made
//! fixture (the stage-2 twin where the static checks of contract 25 change it, 4.13.4), from
//! the parsed script and from the hand-built one; the same input gives the same
//! plan; `limit_static` is refused with its note on `20V`; two majors of `supply` make the
//! `uses` line ambiguous; a profile without `feeds` leaves the limits of `set` and the
//! precondition of `on` unbound. The binding of contract 25 on the stage-2 scenarios and the
//! rest of S2-N9a's tests are in the submodule `binding`.

mod binding;

use hbs_bench::DutProfile;
use hbs_bench::fixtures::{dut_board_a, dut_no_feeds};
use hbs_catalog::Registry;
use hbs_catalog::fixtures::{registry_std, registry_two_majors};
use hbs_plan::fixtures::{plan_limit_static, plan_pass, plan_pass_s2};
use hbs_plan::{
    DutInput, Invoke, Plan, PlanInput, PlanKind, PlanNodeKind, SourceFile, WindowEntry, build,
};
use hbs_schema::fixtures::{limit_note, volts};
use hbs_schema::{Diagnostic, DiagnosticData, DiagnosticKind, Layer, Severity};
use hbs_script::fixtures::{
    digest_limit_static, digest_pass, document_limit_static, document_pass,
};
use hbs_script::{Script, parse};
use hbs_text::{ByteRange, LineId, Patch, TextBuffer, TextDocument};

use crate::support::{Scenario, scenarios};

fn built(
    document: &TextDocument,
    script: &Script,
    scenario: &Scenario,
    registry: &Registry,
    dut: &DutProfile,
) -> Plan {
    build(&PlanInput {
        files: &[SourceFile::new(document, script, &(scenario.test)())],
        pack_groups: &[],
        registry,
        dut: Some(DutInput {
            profile: dut,
            procedures: None,
        }),
        listed: &[],
    })
}

#[test]
fn every_scenario_builds_its_plan_fixture_from_the_parsed_script() {
    let registry = registry_std();
    for scenario in scenarios() {
        let document = (scenario.document)();
        let script = parse(&document);
        let plan = built(&document, &script, &scenario, &registry, &(scenario.dut)());
        assert_eq!(plan, (scenario.built)(), "{}", scenario.id);
    }
}

#[test]
fn the_hand_built_script_of_each_scenario_gives_the_same_plan() {
    let registry = registry_std();
    for scenario in scenarios() {
        let document = (scenario.document)();
        let plan = built(
            &document,
            &(scenario.script)(),
            &scenario,
            &registry,
            &(scenario.dut)(),
        );
        assert_eq!(plan, (scenario.built)(), "{}", scenario.id);
    }
}

#[test]
fn the_same_input_gives_the_same_plan() {
    let registry = registry_std();
    for scenario in scenarios() {
        let dut = (scenario.dut)();
        let document = (scenario.document)();
        let script = parse(&document);
        let first = built(&document, &script, &scenario, &registry, &dut);
        let second = built(&document, &script, &scenario, &registry, &dut);
        assert_eq!(first, second, "{}: twice from one input", scenario.id);
        // The same bytes read again, parsed again, with the declarations built again.
        let again = match TextDocument::parse(document.as_bytes()) {
            Ok(again) => again,
            Err(error) => panic!("{}: {error:?}", scenario.id),
        };
        let rebuilt = built(
            &again,
            &parse(&again),
            &scenario,
            &registry_std(),
            &(scenario.dut)(),
        );
        assert_eq!(
            first, rebuilt,
            "{}: from the input built again",
            scenario.id
        );
    }
}

#[test]
fn limit_static_has_its_note_on_20v_keeps_the_set_and_does_not_run() {
    let document = document_limit_static();
    let file = digest_limit_static();
    let plan = build(&PlanInput {
        files: &[SourceFile::new(&document, &parse(&document), &file)],
        pack_groups: &[],
        registry: &registry_std(),
        dut: Some(DutInput {
            profile: &dut_board_a(),
            procedures: None,
        }),
        listed: &[],
    });
    // Contract 15: the token `20V` is bytes 95..98 of line 5.
    let range = ByteRange { start: 95, end: 98 };
    assert_eq!(document.text(range), Some("20V"));
    let expected = Diagnostic::paired(
        Severity::Error,
        Layer::Binding,
        DiagnosticKind("limit-exceeded"),
        range,
        hbs_schema::language::LocalizedText {
            english: String::new(),
            korean: String::new(),
        },
        DiagnosticData::Limit(limit_note(
            "rail.vbat.max",
            "voltage",
            volts(16, 0),
            volts(20, 0),
            "arg:voltage",
        )),
    );
    assert_eq!(plan.diagnostics(), [expected]);
    // The `set` keeps its node (section 4.7): a refused plan still shows what it meant.
    assert_eq!(plan.tests()[0].setup.len(), 1);
    assert!(matches!(
        plan.tests()[0].setup[0].kind,
        PlanNodeKind::Invoke(_)
    ));
    assert_eq!(plan.clone().into_runnable(), Err(plan_limit_static()));
}

/// `pass.hbt` built with these declarations.
fn pass_with(registry: &Registry, dut: &DutProfile) -> (TextDocument, Plan) {
    let document = document_pass();
    let file = digest_pass();
    let plan = build(&PlanInput {
        files: &[SourceFile::new(&document, &parse(&document), &file)],
        pack_groups: &[],
        registry,
        dut: Some(DutInput {
            profile: dut,
            procedures: None,
        }),
        listed: &[],
    });
    (document, plan)
}

fn token(document: &TextDocument, line: usize, text: &str) -> ByteRange {
    hbs_script::fixtures::token("pass", document, line, text, 1)
}

fn binding(kind: PlanKind, severity: Severity, range: ByteRange) -> Diagnostic {
    Diagnostic::paired(
        severity,
        Layer::Binding,
        DiagnosticKind(kind.as_str()),
        range,
        hbs_schema::language::LocalizedText {
            english: String::new(),
            korean: String::new(),
        },
        DiagnosticData::None,
    )
}

#[test]
fn two_majors_of_supply_make_the_uses_line_ambiguous() {
    let (document, plan) = pass_with(&registry_two_majors(), &dut_board_a());
    let ambiguous = binding(
        PlanKind::TypeAmbiguous,
        Severity::Unresolved,
        token(&document, 1, "supply"),
    );
    // The `uses` line's finding stands for every line of the role: none has a node or a
    // finding of its own. The `wait` names no role and keeps its node.
    assert_eq!(plan.diagnostics(), [ambiguous]);
    assert!(plan.roles().is_empty());
    let test = &plan.tests()[0];
    assert!(test.setup.is_empty() && test.teardown.is_empty());
    let body: Vec<u32> = test.body.iter().map(|node| node.step.line).collect();
    assert_eq!(body, [11]);
    assert!(matches!(test.body[0].kind, PlanNodeKind::Wait { .. }));
    assert!(plan.into_runnable().is_err());
}

#[test]
fn a_profile_without_feeds_leaves_the_limits_of_set_and_the_precondition_of_on_unbound() {
    let (document, plan) = pass_with(&registry_std(), &dut_no_feeds());
    let unbound = |line, text| {
        binding(
            PlanKind::LimitUnbound,
            Severity::Error,
            token(&document, line, text),
        )
    };
    let expected = [
        // `set`: the arguments `voltage` and `limit`, kinds `voltage` and `current`.
        unbound(6, "main.set"),
        unbound(6, "main.set"),
        // `on` reads `setpoint` first: its fields `voltage` and `limit`.
        unbound(7, "main.on"),
        unbound(7, "main.on"),
        // S2-N9b: the level held against a range in the window without `for` (4.13.4).
        binding(
            PlanKind::NeedsHold,
            Severity::Warning,
            token(&document, 9, "expect main.current in 0.1 A .. 0.5 A"),
        ),
        binding(
            PlanKind::WindowFromSend,
            Severity::Warning,
            token(&document, 10, "always"),
        ),
    ];
    assert_eq!(plan.diagnostics(), expected);
    // The findings judge bound lines: the nodes stay.
    let test = &plan.tests()[0];
    assert_eq!(test.setup.len(), 1);
    assert_eq!(test.body.len(), 3);
    let PlanNodeKind::Invoke(on) = &test.body[0].kind else {
        panic!("the first body node of pass is `main.on`");
    };
    assert!(on.windows.len() == 1 && on.below_min.is_empty());
    assert!(plan.into_runnable().is_err());
}

/// The step line, the line id and the range of every part of a plan, in plan order.
fn places(plan: &Plan) -> Vec<(u32, LineId, ByteRange)> {
    let mut found = Vec::new();
    for test in plan.tests() {
        found.push((test.step.line, test.source.line, test.source.range));
        for node in test.setup.iter().chain(&test.body).chain(&test.teardown) {
            found.push((node.step.line, node.source.line, node.source.range));
            if let PlanNodeKind::Invoke(Invoke { windows, .. }) = &node.kind {
                for window in windows {
                    found.push((window.step.line, window.source.line, window.source.range));
                    for entry in &window.entries {
                        let WindowEntry::Observer(observer) = entry else {
                            panic!("the stage-1 binding makes no `let`: {entry:?}");
                        };
                        found.push((
                            observer.step.line,
                            observer.source.line,
                            observer.source.range,
                        ));
                    }
                }
            }
        }
    }
    found
}

#[test]
fn steps_number_the_lines_of_the_snapshot_and_sources_keep_its_line_ids() {
    // An edit puts a line before `pass.hbt`: every line keeps its id and moves down one line
    // and six bytes, and the new line has a new id.
    let original = document_pass();
    let mut buffer = TextBuffer::new(original.clone());
    let edit = Patch {
        range: ByteRange { start: 0, end: 0 },
        text: "hbt 1\n".to_owned(),
    };
    if let Err(error) = buffer.apply(&[edit]) {
        panic!("the edit applies: {error:?}");
    }
    let snapshot = buffer.snapshot();
    assert_eq!(snapshot.lines()[1].id, original.lines()[0].id);
    assert_ne!(snapshot.lines()[0].id, original.lines()[0].id);
    let file = digest_pass();
    let plan = build(&PlanInput {
        files: &[SourceFile::new(&snapshot, &parse(&snapshot), &file)],
        pack_groups: &[],
        registry: &registry_std(),
        dut: Some(DutInput {
            profile: &dut_board_a(),
            procedures: None,
        }),
        listed: &[],
    });
    let moved = |range: ByteRange| ByteRange {
        start: range.start + 6,
        end: range.end + 6,
    };
    let expected: Vec<(u32, LineId, ByteRange)> = places(&plan_pass())
        .into_iter()
        .map(|(line, id, range)| (line + 1, id, moved(range)))
        .collect();
    assert_eq!(places(&plan), expected);
    let warnings: Vec<ByteRange> = plan.diagnostics().iter().map(|found| found.range).collect();
    let fixture: Vec<ByteRange> = plan_pass_s2()
        .diagnostics()
        .iter()
        .map(|found| moved(found.range))
        .collect();
    assert_eq!(warnings, fixture);
}

#[test]
fn limit_static_with_a_profile_that_allows_20v_is_runnable() {
    // Decision 9, 52 (a): the engine package builds the runnable plan of `limit_runtime` with
    // a hand-made profile whose limits allow the call. The plan holds the value as written
    // and no limit of the profile.
    let mut wide = dut_board_a();
    wide.rails[0].max = volts(24, 0);
    let document = document_limit_static();
    let file = digest_limit_static();
    let plan = build(&PlanInput {
        files: &[SourceFile::new(&document, &parse(&document), &file)],
        pack_groups: &[],
        registry: &registry_std(),
        dut: Some(DutInput {
            profile: &wide,
            procedures: None,
        }),
        listed: &[],
    });
    assert!(plan.diagnostics().is_empty());
    // The same roles and nodes as with `board_a`, where the same `set` is refused.
    let refused = plan_limit_static();
    assert_eq!(plan.tests(), refused.tests());
    assert_eq!(plan.roles(), refused.roles());
    assert!(plan.into_runnable().is_ok());
}
