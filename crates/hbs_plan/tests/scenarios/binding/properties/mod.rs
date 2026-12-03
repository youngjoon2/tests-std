//! Properties of `build` on generated files of the full grammar of contract 22 (annex A 4.6
//! items 6 and 8; proptest, `failure_persistence: None`): lines and blocks of every form, bound
//! and unbound, at random depths, built with `std_registry()`, `ecu_a` and the listed `ecu_b`.
//!
//! On every file: no panic; the same plan twice and from the bytes read again; the script's
//! diagnostics in the plan unchanged and in their order; every diagnostic in the order of its
//! start; every binding finding of a kind of the crate with its severity; a runnable plan
//! exactly when no finding is an error or unresolved; every part of the plan (node, window,
//! judging line, `let` line, test, slot) at a line of its file with that line's number; and no
//! part on a line whose own finding says it does not bind.

use hbs_plan::{Plan, PlanKind, PlanNode, PlanNodeKind, PlanWindow, SourceMap, WindowEntry};
use hbs_schema::{Layer, Severity, StepRef};
use hbs_script::parse;
use hbs_text::{ByteRange, TextDocument};
use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::TestRunner;

use super::support::{Declarations, FileOf, every_node};

/// Every kind of the crate, written out here. A spelling of the binding layer that is not here
/// fails the test; `the_list_of_kinds_holds_every_kind_of_the_crate` holds the list to
/// `PlanKind::ALL`.
const KINDS: [PlanKind; 97] = [
    PlanKind::RoleUndeclared,
    PlanKind::RoleTypeMismatch,
    PlanKind::RoleDuplicate,
    PlanKind::RoleUnknown,
    PlanKind::Unresolved,
    PlanKind::TypeAmbiguous,
    PlanKind::GroupMissing,
    PlanKind::PrimaryUndeclared,
    PlanKind::ArgUnknown,
    PlanKind::ArgMissing,
    PlanKind::ArgDuplicate,
    PlanKind::UnitMissing,
    PlanKind::UnitUnknown,
    PlanKind::DimensionMismatch,
    PlanKind::ValueType,
    PlanKind::LimitExceeded,
    PlanKind::LimitNegative,
    PlanKind::LimitUnbound,
    PlanKind::FieldUnknown,
    PlanKind::OperandNotAllowed,
    PlanKind::EqNeedsTolerance,
    PlanKind::WindowFromSend,
    PlanKind::DurationNotWholeNs,
    PlanKind::CallOutputUnavailable,
    PlanKind::NeedsWindow,
    PlanKind::OccursNeedsEvent,
    PlanKind::WaitUntilEvent,
    PlanKind::HoldOnEvent,
    PlanKind::AlwaysOnEvent,
    PlanKind::NeedsHold,
    PlanKind::OrderOnWord,
    PlanKind::LetDuplicate,
    PlanKind::RefUnknown,
    PlanKind::RefType,
    PlanKind::RangeExceeded,
    PlanKind::PathNeedsRaw,
    PlanKind::DutValueMissing,
    PlanKind::DutProfileUnknown,
    PlanKind::DutProfileUnreadable,
    PlanKind::FeatureMissing,
    PlanKind::ImportMissing,
    PlanKind::ImportCase,
    PlanKind::ImportPath,
    PlanKind::ImportUnreadable,
    PlanKind::ImportCycle,
    PlanKind::GroupDuplicate,
    PlanKind::GroupRecursion,
    PlanKind::ExpansionLimit,
    PlanKind::CallHasErrors,
    PlanKind::StepInStep,
    PlanKind::RepeatLimit,
    PlanKind::RoleConflict,
    PlanKind::EnergizeUnset,
    PlanKind::WindowTooShort,
    PlanKind::LeftHeld,
    PlanKind::StopWithoutStart,
    PlanKind::StartDuplicate,
    PlanKind::UnguardedNotAllowed,
    PlanKind::VendorAction,
    PlanKind::StimulusUnconfirmed,
    PlanKind::SafeWordUnknown,
    PlanKind::SafeWordMissing,
    PlanKind::SafeOrderUnknown,
    PlanKind::SafeOrderIncomplete,
    PlanKind::SourceMismatch,
    PlanKind::TemperatureScales,
    PlanKind::RatioOfTemperature,
    PlanKind::ToleranceBelowZero,
    PlanKind::TestNameAmbiguous,
    PlanKind::WindowReversed,
    PlanKind::RecordLinesExceeded,
    PlanKind::SourceNotSampled,
    PlanKind::PatternInvalid,
    PlanKind::AskWhileWatching,
    PlanKind::OperatorWhileWatching,
    PlanKind::UnconvertedLine,
    // ADR 0058 (package SUITE-N1): a run suite's plan only; no generated file makes them.
    PlanKind::SuiteScopeTest,
    PlanKind::SuiteEntryEmpty,
    // ADR 0067 (package SLOT-N1): the slot forms.
    PlanKind::SlotLength,
    PlanKind::SlotOverrun,
    PlanKind::ThenOtherSource,
    PlanKind::ThenNeedsEvent,
    PlanKind::AtEndNeedsLevel,
    PlanKind::AskInSlot,
    PlanKind::OperatorInSlot,
    // Contract change P3-C1 (package P3-N1): sessions, handle reads, secrets, table files and
    // the stage refusal.
    PlanKind::HandleIsRole,
    PlanKind::HandleNotSession,
    PlanKind::UpdateNotAllowed,
    PlanKind::SessionNeverFinishes,
    PlanKind::SessionMaxLive,
    PlanKind::AttachNoArtifact,
    PlanKind::CaptureLinesExceeded,
    PlanKind::SecretLiteral,
    PlanKind::SecretFlow,
    PlanKind::TableFileMissing,
    PlanKind::TableFileInvalid,
    PlanKind::NotInThisStage,
];

/// The kinds after which a line keeps its part: judgments of bound values (limits, a declared
/// range), the warning, and the call whose expanded lines have errors (the expansion stays to
/// be seen).
const KEEPS_THE_PART: [PlanKind; 16] = [
    PlanKind::LimitExceeded,
    PlanKind::LimitNegative,
    PlanKind::LimitUnbound,
    PlanKind::RangeExceeded,
    PlanKind::WindowFromSend,
    PlanKind::CallHasErrors,
    // The static checks of S2-N9b that judge bound lines (4.13.1, the column "노드").
    PlanKind::EnergizeUnset,
    PlanKind::WindowTooShort,
    PlanKind::LeftHeld,
    PlanKind::UnguardedNotAllowed,
    PlanKind::VendorAction,
    PlanKind::StimulusUnconfirmed,
    PlanKind::SafeOrderIncomplete,
    PlanKind::NeedsHold,
    // Contract change P3-C1: the warning on an `attach`, and the stage refusal, which stands on
    // the line of a part the binding made.
    PlanKind::AttachNoArtifact,
    PlanKind::NotInThisStage,
];

/// Lines a generated file is made of: every form of the grammar, with values and names that
/// bind and that do not, broken lines, comments and blank lines.
const LINES: &[&str] = &[
    "uses supply main",
    "uses relay ign",
    "uses console uart",
    "uses can bus",
    "uses debugger probe",
    "uses supply aux",
    "uses acme.chamber box",
    "import 'common.hbt'",
    "hbt 1",
    "test Power on",
    "test Second",
    "about Text",
    "id case_1",
    "tags smoke",
    "duts ecu_a ecu_b",
    "duts ecu_b",
    "needs sleep_mode",
    "needs deep_sleep",
    "on fail continue",
    "watch never uart.line contains \"PANIC\"",
    "watch always main.voltage in 11 V .. 13 V",
    "watch always uart.line contains \"OK\"",
    "setup",
    "teardown",
    "step Steps",
    "main.set voltage=12V limit=2A",
    "main.set voltage=20V limit=2A",
    "main.set voltage=$dut.rail.vbat.nominal limit=2A",
    "main.set voltage=$v limit=2A",
    "main.set voltage=12V +- 1V limit=2A",
    "main.set voltage=12V",
    "main.set_ovp voltage=15V",
    "main.arm period=1s",
    "main.on",
    "main.off",
    "main.acme.ramp rate=1",
    "ign.close",
    "uart.send_line text=\"status\"",
    "probe.load image='app.elf'",
    "probe.load image=\"app.elf\"",
    "voltage=12V",
    "call g psu=main",
    "call g",
    "call missing",
    "call dut.reset",
    "call std.nothing",
    "start bus.log as trace",
    "start bus.log as bus",
    "stop trace",
    "attach trace",
    // Contract change P3-C1 (package P3-N1): an update and a handle read of a stream's handle,
    // of no handle and without an argument, and secrets where no secret argument stands.
    "update trace data=hex\"01\"",
    "update gone data=hex\"01\"",
    "update trace",
    "expect trace.state == running",
    "main.set voltage=$secret.v limit=2A",
    "expect $secret.k == 1",
    "wait 100 ms",
    "wait $t",
    "wait 0.5 ns",
    "wait until main.current > 0.1 A timeout 1 s",
    "wait until uart.line contains \"OK\" timeout 1 s",
    "expect main.output == on",
    "expect main.output",
    "expect uart.line contains \"OK\"",
    "expect main.voltage == 12 V +- 1 V",
    "expect main.voltage == 12 V",
    "expect $v > 1 V",
    "expect probe.read32 addr=0x20000000 == 7",
    "expect call g == on",
    "expect main.current in 0.1 A .. 0.5 A for 200 ms",
    "expect uart.line contains \"OK\" for 200 ms",
    "let v = main.voltage",
    "let w = uart.line",
    "repeat 3",
    "repeat 2000000",
    "for each v in 9 V, 12 V",
    "for each t in 1 s, 2 s",
    "in 10 V",
    "within 1 s",
    "within 100 ms .. 1 s full",
    "within $t",
    "always main.voltage in 11 V .. 13 V",
    "always uart.line contains \"OK\"",
    "never uart.line contains \"PANIC\"",
    "never main.output == tripped",
    "Test lower case",
    "main.set=3",
    "# a comment",
    "",
];

/// Blocks of lines, each line with its depth inside the block: a group with a role parameter,
/// a test with sections, an action with windows, a loop with a call, a window that reads an
/// event and a level with `always` and `never`.
const BLOCKS: &[&[(usize, &str)]] = &[
    &[
        (0, "group g"),
        (1, "param psu supply"),
        (1, "param limit current in 0.1 A .. 3 A = 2 A"),
        (1, "psu.set voltage=$dut.rail.vbat.nominal limit=$limit"),
        (1, "psu.on"),
    ],
    &[(0, "group h"), (1, "call h")],
    &[
        (0, "test Block"),
        (1, "tags block"),
        (1, "setup"),
        (2, "main.set voltage=12V limit=2A"),
        (1, "step One"),
        (2, "main.on"),
        (3, "within 1 s"),
        (4, "expect main.current in 0.1 A .. 0.5 A for 200 ms"),
        (4, "never main.output == tripped"),
        (4, "let seen = main.voltage"),
        (1, "teardown"),
        (2, "main.off"),
    ],
    &[
        (0, "for each v in 9 V, 12 V"),
        (1, "call g psu=main limit=1A"),
        (2, "within 500 ms"),
        (3, "expect main.output == on"),
    ],
    &[
        (0, "main.on"),
        (1, "within 1 s"),
        (2, "always main.output == on"),
        (1, "within 0 s .. 2 s"),
        (2, "expect main.output == off"),
    ],
    &[
        (0, "uart.send_line text=\"x\""),
        (1, "within 0 s .. 1 s"),
        (2, "always uart.line contains \"OK\""),
        (2, "never uart.line contains \"PANIC\""),
        (2, "always main.voltage in 11 V .. 13 V"),
    ],
    &[
        (0, "group k"),
        (1, "param psu supply"),
        (1, "psu.off"),
        (0, "test Calls"),
        (1, "call k psu=main"),
        (1, "repeat 2"),
        (2, "call k psu=main"),
        (1, "for each v in 9 V, 12 V"),
        (2, "main.set voltage=$v limit=2A"),
    ],
];

fn fragment() -> impl Strategy<Value = Vec<(usize, &'static str)>> {
    prop_oneof![
        3 => (0..LINES.len()).prop_map(|line| vec![(0, LINES[line])]),
        1 => proptest::sample::select(BLOCKS).prop_map(<[(usize, &str)]>::to_vec),
    ]
}

/// A generated file: the `uses` lines of `main` and `uart` (three files in four), then fragments
/// whose depth moves from the fragment before.
fn file() -> impl Strategy<Value = String> {
    let uses = prop_oneof![3 => Just(true), 1 => Just(false)];
    let fragments = proptest::collection::vec((0usize..5, fragment()), 0..14);
    (uses, fragments).prop_map(|(uses, fragments)| {
        let mut text = String::new();
        if uses {
            text.push_str("uses supply main\nuses console uart\n");
        }
        let mut depth: usize = 0;
        for (step, lines) in fragments {
            depth = match step {
                0 => depth.saturating_sub(1),
                1 => depth,
                2 => depth + 1,
                3 => depth + 2,
                _ => 0,
            }
            .min(5);
            for (inner, content) in lines {
                if !content.is_empty() {
                    text.push_str(&"  ".repeat(depth + inner));
                }
                text.push_str(content);
                text.push('\n');
            }
        }
        text
    })
}

/// A part of a plan: its step and its source.
fn parts(plan: &Plan) -> Vec<(StepRef, SourceMap)> {
    let mut found = Vec::new();
    let window = |window: &PlanWindow, found: &mut Vec<(StepRef, SourceMap)>| {
        found.push((window.step.clone(), window.source));
        for entry in &window.entries {
            match entry {
                WindowEntry::Observer(observer) => {
                    found.push((observer.step.clone(), observer.source));
                }
                WindowEntry::Let(named) => found.push((named.step.clone(), named.source)),
                WindowEntry::Ordered(ordered) => {
                    for line in &ordered.lines {
                        found.push((line.step.clone(), line.source));
                    }
                }
            }
        }
    };
    let node_parts = |nodes: Vec<&PlanNode>, found: &mut Vec<(StepRef, SourceMap)>| {
        for node in nodes {
            found.push((node.step.clone(), node.source));
            let windows: Vec<&PlanWindow> = match &node.kind {
                PlanNodeKind::Invoke(invoke) => invoke.windows.iter().collect(),
                PlanNodeKind::Call(call) => call.windows.iter().collect(),
                PlanNodeKind::Start(start) => start.windows.iter().collect(),
                PlanNodeKind::Window(own) => vec![own],
                _ => Vec::new(),
            };
            for each in windows {
                window(each, found);
            }
        }
    };
    for scope in plan.scopes() {
        node_parts(every_node(&scope.setup), &mut found);
        node_parts(every_node(&scope.teardown), &mut found);
    }
    for test in plan.tests() {
        found.push((test.step.clone(), test.source));
        for watch in &test.watches {
            found.push((watch.step.clone(), watch.source));
        }
        for section in [&test.setup, &test.body, &test.teardown] {
            node_parts(every_node(section), &mut found);
        }
    }
    for slot in plan.slots() {
        found.push((slot.step.clone(), slot.source));
    }
    found
}

fn within(outer: ByteRange, inner: ByteRange) -> bool {
    outer.start <= inner.start && inner.end <= outer.end
}

fn check(text: &str) {
    let declarations = Declarations::ecu_a_with_b();
    let file = super::support::written(text, 'd');
    let plan = declarations.build(&[file.source()], &[]);
    assert_eq!(declarations.build(&[file.source()], &[]), plan, "twice");
    // The same bytes read again and parsed again.
    let again =
        TextDocument::parse(file.document.as_bytes()).unwrap_or_else(|error| panic!("{error:?}"));
    let reread = FileOf::parsed(again, file.digest.clone());
    assert_eq!(
        declarations.build(&[reread.source()], &[]),
        plan,
        "from the bytes read again"
    );

    let diagnostics = plan.diagnostics();
    assert!(
        diagnostics
            .windows(2)
            .all(|pair| pair[0].range.start <= pair[1].range.start),
        "in the order of their start"
    );
    let of_script: Vec<_> = diagnostics
        .iter()
        .filter(|found| found.layer != Layer::Binding)
        .cloned()
        .collect();
    assert_eq!(of_script, parse(&file.document).diagnostics, "the script's");
    let binding: Vec<_> = diagnostics
        .iter()
        .filter(|found| found.layer == Layer::Binding)
        .collect();
    for found in &binding {
        let Some(kind) = KINDS.iter().find(|kind| kind.as_str() == found.kind.0) else {
            panic!("{} is no kind of the crate", found.kind.0);
        };
        assert_eq!(found.severity, kind.severity(), "{}", found.kind.0);
        assert!(file.document.text(found.range).is_some(), "{found:?}");
    }
    let refusing = diagnostics
        .iter()
        .any(|found| matches!(found.severity, Severity::Error | Severity::Unresolved));
    assert_eq!(plan.clone().into_runnable().is_ok(), !refusing);

    for (step, source) in parts(&plan) {
        assert_eq!(source.file, 0);
        let line = file
            .document
            .line(source.line)
            .unwrap_or_else(|| panic!("a part at no line of the document: {step:?}"));
        assert_eq!(step.line as usize, line.number, "the number of its line");
        assert_eq!(step.input, file.digest);
        assert!(within(line.content, source.range), "inside its line");
        for found in &binding {
            let keeps = KEEPS_THE_PART
                .iter()
                .any(|kind| kind.as_str() == found.kind.0);
            assert!(
                keeps || !within(source.range, found.range),
                "a part at line {} with {}",
                step.line,
                found.kind.0
            );
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, cases: 384, ..ProptestConfig::default() })]

    #[test]
    fn every_generated_file_of_the_full_grammar_keeps_the_properties(text in file()) {
        check(&text);
    }
}

/// `KINDS` holds every kind of the crate, each once. A kind the crate adds and the list leaves
/// out fails here, not only when a generated file happens to make it (J108: the list missed
/// `source-not-sampled`, and the gate failed on some random files). Catches a kind of
/// `PlanKind::ALL` that is not in the list, and a kind the list holds twice in place of one.
#[test]
fn the_list_of_kinds_holds_every_kind_of_the_crate() {
    let missing: Vec<&str> = PlanKind::ALL
        .iter()
        .filter(|kind| !KINDS.contains(*kind))
        .map(PlanKind::as_str)
        .collect();
    assert!(
        missing.is_empty(),
        "kinds of the crate the list leaves out: {missing:?}"
    );
    assert_eq!(
        KINDS.len(),
        PlanKind::ALL.len(),
        "a kind the list holds twice"
    );
}

/// The smallest generated file the gate of package VENDOR failed on (J108), as proptest gave
/// it: `expect $v` in a window under the loop is `source-not-sampled` on `$v`.
const SMALLEST_FAILED: &str = concat!(
    "uses supply main\n",
    "uses console uart\n",
    "group k\n",
    "  param psu supply\n",
    "  psu.off\n",
    "test Calls\n",
    "  call k psu=main\n",
    "  repeat 2\n",
    "    call k psu=main\n",
    "  for each v in 9 V, 12 V\n",
    "    main.set voltage=$v limit=2A\n",
    "    within 1 s\n",
    "      expect $v > 1 V\n",
);

/// The file keeps the properties. It still makes `source-not-sampled`, so the case keeps its
/// point. Catches a list of kinds without `source-not-sampled` ("is no kind of the crate").
#[test]
fn the_smallest_file_the_vendor_gate_failed_on_keeps_the_properties() {
    let declarations = Declarations::ecu_a_with_b();
    let file = super::support::written(SMALLEST_FAILED, 'd');
    let plan = declarations.build(&[file.source()], &[]);
    let binding = super::support::binding_of(&plan, &file.document);
    assert!(
        binding.contains(&super::support::at(13, "$v", "source-not-sampled")),
        "{binding:?}"
    );
    check(SMALLEST_FAILED);
}

#[test]
fn every_form_of_the_lines_keeps_the_properties_alone_and_in_a_test() {
    for line in LINES {
        check(&format!("{line}\n"));
        check(&format!(
            "uses supply main\nuses console uart\ntest T\n  {line}\n"
        ));
    }
}

/// The slot forms (ADR 0067, package SLOT-N1), bound and refused, alone and in a step: kept
/// apart from `LINES`, whose lines a generated file is made of, so that the generated files
/// still reach plans that run.
const SLOT_LINES: &[&str] = &[
    "slot 10 ms",
    "slot 0 ms",
    "slot $t",
    "expect main.output == on at end",
    "expect uart.line contains \"OK\" at end",
    "then uart.line contains \"OK\"",
    "then main.output == on",
    "ask \"Is it on?\"",
];

#[test]
fn every_slot_form_keeps_the_properties_alone_and_in_a_slot_step() {
    for line in SLOT_LINES {
        check(&format!("{line}\n"));
        check(&format!(
            "uses supply main\nuses console uart\ntest T\n  step S\n    slot 20 ms\n      expect uart.line contains \"A\"\n        {line}\n      {line}\n    {line}\n"
        ));
    }
    // Two slot steps on the grid, an ordered expectation and an end read.
    check(
        "uses supply main\nuses console uart\ntest Slots\n  step First\n    slot 20 ms\n      expect uart.line contains \"A\"\n        then uart.line contains \"B\"\n      expect main.output == on at end\n    main.on\n  step Second\n    slot 10 ms\n    wait 5 ms\n",
    );
}

/// The generator reaches what the properties are about: calls, loops, windows with entries,
/// slots, plans that run with nodes, and lines without a node.
#[test]
fn the_generated_files_reach_calls_loops_windows_slots_and_refused_lines() {
    let mut runner = TestRunner::deterministic();
    let strategy = file();
    let (mut calls, mut loops, mut entries, mut slots, mut runnable, mut refused) =
        (0, 0, 0, 0, 0, 0);
    let declarations = Declarations::ecu_a_with_b();
    for _ in 0..384 {
        let text = strategy
            .new_tree(&mut runner)
            .unwrap_or_else(|reason| panic!("{reason}"))
            .current();
        let file = super::support::written(&text, 'd');
        let plan = declarations.build(&[file.source()], &[]);
        let nodes: Vec<&PlanNode> = plan
            .tests()
            .iter()
            .flat_map(|test| every_node(&test.body))
            .collect();
        calls += nodes
            .iter()
            .filter(|node| matches!(node.kind, PlanNodeKind::Call(_)))
            .count();
        loops += nodes
            .iter()
            .filter(|node| {
                matches!(
                    node.kind,
                    PlanNodeKind::ForEach { .. } | PlanNodeKind::Repeat { .. }
                )
            })
            .count();
        entries += parts(&plan).len();
        slots += plan.slots().len();
        if !nodes.is_empty() && plan.clone().into_runnable().is_ok() {
            runnable += 1;
        }
        refused += plan
            .diagnostics()
            .iter()
            .filter(|found| found.layer == Layer::Binding && found.severity == Severity::Error)
            .count();
    }
    assert!(
        calls > 0 && loops > 0 && entries > 0 && slots > 0 && runnable > 0 && refused > 0,
        "calls {calls}, loops {loops}, parts {entries}, slots {slots}, runnable {runnable}, refused {refused}"
    );
}
