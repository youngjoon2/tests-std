//! Properties of `build` on generated files (proptest, `failure_persistence: None`): lines of
//! the stage-1 subset and around it, bound and unbound, at random depths, built with the
//! declarations of the fixtures.
//!
//! On every file (section 7): no panic; the same plan twice; the script's diagnostics in the
//! plan unchanged and in their order; every diagnostic in the order of its start; every
//! binding finding of a kind of section 6 with its severity, and data only on
//! `limit-exceeded`; a runnable plan exactly when no finding is an error or unresolved; every
//! part of the plan at a typed line of its kind, with that line's id, range and number, with
//! the path of its test and section; tests, the nodes of each section, and a window and its
//! judging lines in line order; and no part on a line whose own finding says it does not
//! bind.

use hbs_bench::DutProfile;
use hbs_bench::fixtures::{dut_board_a, dut_no_feeds, dut_two_roles};
use hbs_catalog::Registry;
use hbs_catalog::fixtures::{registry_std, registry_two_majors};
use hbs_plan::{
    DutInput, Invoke, ObserveMode, Observer, Plan, PlanInput, PlanKind, PlanNode, PlanNodeKind,
    PlanWindow, SourceFile, SourceMap, WindowEntry, build,
};
use hbs_schema::{DiagnosticData, Layer, ScopeSeg, Severity, StepRef};
use hbs_script::{Node, NodeKind, Script, parse};
use hbs_text::{ByteRange, LineId, TextDocument};
use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::TestRunner;

use crate::kind::{KINDS, severity};
use crate::support::{build_with, case_digest};

/// Lines a generated file is made of: forms that bind, forms with every kind of finding,
/// later forms, broken lines, comments and blank lines.
const LINES: &[&str] = &[
    "uses supply main",
    "uses supply aux",
    "uses relay main",
    "uses supply main needs protection",
    "hbt 1",
    "test Power on",
    "test Second",
    "about Text of the test",
    "setup",
    "teardown",
    "main.set voltage=12V limit=2A",
    "main.set voltage=20V limit=2A",
    "main.set voltage=5V limit=2A",
    "main.set voltage=-1V limit=2A",
    "main.set voltage=12 limit=2A",
    "main.set voltage=12V",
    "main.set 12V voltage=12V limit=2A",
    "main.set voltage=12V voltage=1V limit=2A",
    "main.set voltage=2A limit=2A",
    "main.set voltage=12Ms limit=2A",
    "main.set voltage=on limit=2A",
    "main.set voltage=12V limit=2A ramp=1V",
    "main.set voltage=12V +- 1V limit=2A",
    "aux.set voltage=6V limit=1A",
    "main.on",
    "main.off",
    "main.reset",
    "aux.on",
    "within 1 s",
    "within 1.5 ns",
    "within 100 ms .. 1 s",
    "within 1 s full",
    "within 1",
    "expect main.current in 0.1 A .. 0.5 A",
    "expect main.output == on",
    "expect main.output == maybe",
    "expect main.voltage == 12 V",
    "expect main.setpoint > 1 V",
    "expect main.setpoint.voltage > 1 V",
    "expect main.voltage.peak > 1 V",
    "expect main.temperature > 1 V",
    "expect output == on",
    "expect aux.output == on",
    "always main.voltage in 11 V .. 13 V",
    "always main.output == on",
    "wait 100 ms",
    "wait 0.5 ns",
    "wait 5 V",
    "wait -1 s",
    "wait 100",
    "main.acme.ramp rate=1",
    "repeat 3",
    "Test lower case",
    "# a comment",
    "",
];

/// The registry and the DUT profile a file is built with.
type Declarations = (fn() -> Registry, fn() -> DutProfile);

/// The declarations a file is built with.
const DECLARATIONS: &[Declarations] = &[
    (registry_std, dut_board_a),
    (registry_two_majors, dut_board_a),
    (registry_std, dut_no_feeds),
    (registry_std, dut_two_roles),
];

/// The warnings of the static checks of contract 25 (S2-N9b) that the stage-1 lines give:
/// a level held against a range in a window without `for` (`needs-hold`), `main.on` without
/// an earlier `main.set` (`energize-unset`), a window shorter than the effective period of its
/// observers (`window-too-short`). Each has its severity of section 4.12 (a warning).
const CHECKS_OF_CONTRACT_25: [PlanKind; 3] = [
    PlanKind::NeedsHold,
    PlanKind::EnergizeUnset,
    PlanKind::WindowTooShort,
];

/// The kinds of finding after which the line keeps its part (section 4.7): limit findings and
/// the warnings judge bound lines.
const KEEPS_THE_PART: [PlanKind; 7] = [
    PlanKind::LimitExceeded,
    PlanKind::LimitNegative,
    PlanKind::LimitUnbound,
    PlanKind::WindowFromSend,
    PlanKind::NeedsHold,
    PlanKind::EnergizeUnset,
    PlanKind::WindowTooShort,
];

/// Blocks of lines a generated file is also made of, each line with its depth inside the
/// block: a whole test, actions with their windows, a `setup`.
const BLOCKS: &[&[(usize, &str)]] = &[
    &[
        (0, "test Block"),
        (1, "setup"),
        (2, "main.set voltage=12V limit=2A"),
        (1, "main.on"),
        (2, "within 1 s"),
        (3, "expect main.current in 0.1 A .. 0.5 A"),
        (3, "always main.voltage in 11 V .. 13 V"),
        (1, "wait 100 ms"),
        (1, "expect main.output == on"),
        (1, "teardown"),
        (2, "main.off"),
    ],
    &[(0, "test Short"), (1, "main.on"), (1, "main.off")],
    &[
        (0, "main.on"),
        (1, "within 1 s"),
        (2, "expect main.output == on"),
    ],
    &[
        (0, "main.set voltage=20V limit=2A"),
        (1, "within 1 s"),
        (2, "expect main.output == on"),
    ],
    &[
        (0, "main.off"),
        (1, "within 1 s"),
        (2, "always main.output == off"),
        (1, "within 2 s"),
        (2, "expect main.output == off"),
    ],
    &[
        (0, "setup"),
        (1, "main.set voltage=5V limit=2A"),
        (1, "main.on"),
        (2, "within 100 ms"),
        (3, "expect main.voltage in 11 V .. 13 V"),
    ],
];

/// One line of [`LINES`] or one of [`BLOCKS`], each line with its depth in it.
fn fragment() -> impl Strategy<Value = Vec<(usize, &'static str)>> {
    prop_oneof![
        2 => (0..LINES.len()).prop_map(|line| vec![(0, LINES[line])]),
        1 => proptest::sample::select(BLOCKS).prop_map(<[(usize, &str)]>::to_vec),
    ]
}

/// A generated file: the `uses` line of `main` (three files in four) or not, then fragments
/// whose depth moves from the fragment before: one up, the same, one down, two down (a jump),
/// or back to the file.
fn file() -> impl Strategy<Value = String> {
    let uses = prop_oneof![3 => Just(true), 1 => Just(false)];
    let fragments = proptest::collection::vec((0usize..5, fragment()), 0..10);
    (uses, fragments).prop_map(|(uses, fragments)| {
        let mut text = String::new();
        if uses {
            text.push_str("uses supply main\n");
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
            .min(4);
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

/// Every node of the script, outside in, top to bottom.
fn nodes(script: &Script) -> Vec<&Node> {
    fn walk<'s>(node: &'s Node, into: &mut Vec<&'s Node>) {
        into.push(node);
        for child in &node.children {
            walk(child, into);
        }
    }
    let mut found = Vec::new();
    for node in &script.nodes {
        walk(node, &mut found);
    }
    found
}

/// A part of the plan: what it is, its step and its source.
#[derive(Debug)]
enum Part {
    Test,
    Node(&'static str),
    Window,
    Observer(ObserveMode),
}

fn node_kind(node: &PlanNode) -> &'static str {
    match &node.kind {
        PlanNodeKind::Invoke(_) => "invoke",
        PlanNodeKind::Wait { .. } => "wait",
        PlanNodeKind::Check(_) => "check",
        // The later forms of the generator that the binding of contract 25 binds (S2-N9a):
        // `repeat 3` and a `within` at block position.
        PlanNodeKind::Repeat { .. } => "repeat",
        PlanNodeKind::Window(_) => "window",
        other => panic!("the generator makes no {other:?}"),
    }
}

fn parts(plan: &Plan) -> Vec<(Part, StepRef, SourceMap, Option<ScopeSeg>)> {
    let mut found = Vec::new();
    for test in plan.tests() {
        found.push((Part::Test, test.step.clone(), test.source, None));
        let sections = [
            (&test.setup, Some(ScopeSeg::Setup)),
            (&test.body, None),
            (&test.teardown, Some(ScopeSeg::Teardown)),
        ];
        for (nodes, section) in sections {
            for node in nodes {
                found.push((
                    Part::Node(node_kind(node)),
                    node.step.clone(),
                    node.source,
                    section,
                ));
                if let PlanNodeKind::Invoke(Invoke { windows, .. }) = &node.kind
                    && let Some(window) = windows.first()
                {
                    found.push((Part::Window, window.step.clone(), window.source, section));
                    for observer in observers(window) {
                        found.push((
                            Part::Observer(observer.mode),
                            observer.step.clone(),
                            observer.source,
                            section,
                        ));
                    }
                }
            }
        }
    }
    found
}

/// Tests in file order, the nodes of each section in line order after their test line, and a
/// window after its action with its judging lines in line order. The sections are not in
/// file order with each other when the script found a line out of order (`section-order`).
fn in_line_order(plan: &Plan) {
    let increasing = |lines: &[u32]| lines.windows(2).all(|pair| pair[0] < pair[1]);
    let tests: Vec<u32> = plan.tests().iter().map(|test| test.step.line).collect();
    assert!(increasing(&tests), "tests: {tests:?}");
    for test in plan.tests() {
        for section in [&test.setup, &test.body, &test.teardown] {
            let mut lines = vec![test.step.line];
            lines.extend(section.iter().map(|node| node.step.line));
            assert!(increasing(&lines), "a section: {lines:?}");
            for node in section {
                let PlanNodeKind::Invoke(Invoke { windows, .. }) = &node.kind else {
                    continue;
                };
                let Some(window) = windows.first() else {
                    continue;
                };
                let mut lines = vec![node.step.line, window.step.line];
                lines.extend(observers(window).map(|observer| observer.step.line));
                assert!(increasing(&lines), "a window: {lines:?}");
            }
        }
    }
}

/// The judging lines of a window of the stage-1 binding: every entry is one.
fn observers(window: &PlanWindow) -> impl Iterator<Item = &Observer> {
    window.entries.iter().map(|entry| match entry {
        WindowEntry::Observer(observer) => observer,
        WindowEntry::Let(other) => panic!("the stage-1 binding makes no `let`: {other:?}"),
        WindowEntry::Ordered(other) => {
            panic!("the stage-1 binding makes no ordered expectation: {other:?}")
        }
    })
}

fn number(document: &TextDocument, id: LineId) -> u32 {
    let line = document
        .line(id)
        .unwrap_or_else(|| panic!("a part points at a line of the document"));
    u32::try_from(line.number).unwrap_or_else(|_| panic!("a short file"))
}

fn within(outer: ByteRange, inner: ByteRange) -> bool {
    outer.start <= inner.start && inner.end <= outer.end
}

fn check(text: &str, registry: &Registry, dut: &DutProfile) {
    let document = TextDocument::parse(text.as_bytes()).unwrap_or_else(|error| panic!("{error:?}"));
    let script = parse(&document);
    let file = case_digest();
    let input = PlanInput {
        files: &[SourceFile::new(&document, &script, &file)],
        pack_groups: &[],
        registry,
        dut: Some(DutInput {
            profile: dut,
            procedures: None,
        }),
        listed: &[],
    };
    let plan = build(&input);
    assert_eq!(build(&input), plan, "the same input, another plan");

    let diagnostics = plan.diagnostics();
    let starts: Vec<usize> = diagnostics.iter().map(|found| found.range.start).collect();
    assert!(
        starts.windows(2).all(|pair| pair[0] <= pair[1]),
        "{starts:?}"
    );
    let of_script: Vec<_> = diagnostics
        .iter()
        .filter(|found| found.layer != Layer::Binding)
        .cloned()
        .collect();
    assert_eq!(of_script, script.diagnostics, "the script's diagnostics");
    for found in diagnostics
        .iter()
        .filter(|found| found.layer == Layer::Binding)
    {
        let stage_one = KINDS
            .iter()
            .find(|(_, spelling)| *spelling == found.kind.0)
            .map(|(kind, _)| (*kind, severity(*kind)));
        let checked = CHECKS_OF_CONTRACT_25
            .iter()
            .find(|kind| kind.as_str() == found.kind.0)
            .map(|kind| (*kind, kind.severity()));
        let Some((kind, expected)) = stage_one.or(checked) else {
            panic!("{} is no kind of section 6 or of the checks", found.kind.0);
        };
        let kind = &kind;
        assert_eq!(found.severity, expected, "{}", found.kind.0);
        let limit = matches!(found.data, DiagnosticData::Limit(_));
        assert_eq!(limit, *kind == PlanKind::LimitExceeded, "{}", found.kind.0);
        assert!(
            document.text(found.range).is_some(),
            "{found:?} is in the document"
        );
    }

    let refusing = diagnostics
        .iter()
        .any(|found| matches!(found.severity, Severity::Error | Severity::Unresolved));
    match plan.clone().into_runnable() {
        Ok(runnable) => {
            assert!(!refusing);
            assert_eq!(runnable.plan(), &plan);
        }
        Err(back) => {
            assert!(refusing);
            assert_eq!(back, plan);
        }
    }

    let lines = nodes(&script);
    let found = parts(&plan);
    in_line_order(&plan);
    let mut test = 0;
    for (part, step, source, section) in &found {
        let node = lines
            .iter()
            .find(|node| node.line == source.line)
            .unwrap_or_else(|| panic!("{part:?} at no line of the script"));
        assert_eq!(
            source.range, node.range,
            "{part:?}: the node range of its line"
        );
        assert_eq!(
            step.line,
            number(&document, source.line),
            "{part:?}: line number"
        );
        assert_eq!(step.input, file);
        let typed = match (part, &node.kind) {
            (Part::Test, NodeKind::Test(_)) => {
                test += 1;
                true
            }
            (Part::Node("invoke"), NodeKind::Action(_))
            | (Part::Node("wait"), NodeKind::Wait(_))
            | (Part::Node("check"), NodeKind::Expect(_))
            | (Part::Node("repeat"), NodeKind::Repeat(_))
            | (Part::Node("window"), NodeKind::Within(_))
            | (Part::Window, NodeKind::Within(_))
            | (Part::Observer(ObserveMode::Expect), NodeKind::Expect(_))
            | (Part::Observer(ObserveMode::Always), NodeKind::Always(_)) => true,
            _ => false,
        };
        assert!(typed, "{part:?} at a line {:?}", node.kind);
        let mut path = vec![ScopeSeg::File, ScopeSeg::Test(test)];
        path.extend(*section);
        assert_eq!(step.path, path, "{part:?}: path");
        // A line whose own finding says it does not bind has no part.
        for finding in diagnostics
            .iter()
            .filter(|found| found.layer == Layer::Binding)
        {
            let keeps = KEEPS_THE_PART
                .iter()
                .any(|kind| kind.as_str() == finding.kind.0);
            assert!(
                keeps || !within(source.range, finding.range),
                "{part:?} at line {} with {}",
                step.line,
                finding.kind.0
            );
        }
    }
    // Test numbers count the typed `test` lines of the file, bound or not.
    let typed_tests = script
        .nodes
        .iter()
        .filter(|node| matches!(node.kind, NodeKind::Test(_)))
        .count();
    assert_eq!(plan.tests().len(), typed_tests);
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, cases: 512, ..ProptestConfig::default() })]

    #[test]
    fn every_generated_file_keeps_the_properties(
        text in file(),
        declarations in 0..DECLARATIONS.len(),
    ) {
        let (registry, dut) = DECLARATIONS[declarations];
        check(&text, &registry(), &dut());
    }
}

#[test]
fn the_scenario_files_keep_the_properties() {
    for scenario in crate::support::scenarios() {
        let document = (scenario.document)();
        for (registry, dut) in DECLARATIONS {
            check(document.as_str(), &registry(), &dut());
        }
    }
}

/// The generator reaches what the properties are about: windows with observers, plans that
/// run with nodes, nodes kept with a limit finding, and lines without a node.
#[test]
fn the_generated_files_reach_bound_windows_runnable_plans_and_refused_lines() {
    let mut runner = TestRunner::deterministic();
    let strategy = file();
    let (mut observers, mut runnable, mut kept, mut refused) = (0, 0, 0, 0);
    for _ in 0..512 {
        let text = strategy
            .new_tree(&mut runner)
            .unwrap_or_else(|reason| panic!("{reason}"))
            .current();
        let built = build_with(&text, &registry_std(), &dut_board_a());
        let found = parts(&built.plan);
        let nodes = found
            .iter()
            .filter(|(part, ..)| matches!(part, Part::Node(_)))
            .count();
        observers += found
            .iter()
            .filter(|(part, ..)| matches!(part, Part::Observer(_)))
            .count();
        let binding = built.binding();
        if nodes > 0 && built.plan.clone().into_runnable().is_ok() {
            runnable += 1;
        }
        if nodes > 0 && binding.iter().any(|found| found.kind.0 == "limit-exceeded") {
            kept += 1;
        }
        refused += binding
            .iter()
            .filter(|found| found.kind.0 == "arg-missing" || found.kind.0 == "role-unknown")
            .count();
    }
    assert!(
        observers > 0 && runnable > 0 && kept > 0 && refused > 0,
        "observers {observers}, runnable plans {runnable}, kept {kept}, refused {refused}"
    );
}
