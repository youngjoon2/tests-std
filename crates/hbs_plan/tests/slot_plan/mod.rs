//! Package SLOT-N1 (ADR 0067; `hbs_plan.md`, "SLOT-C"): the key an ordered expectation watches,
//! the seven binding findings of the slot forms against the hand table
//! `fixtures/s13/slot/syntax/plan-refused.diag`, the slots of the plan of the hand file
//! `syntax/slot.hbt` against the hand timeline `plan/slot.timeline` (fixtures rule 8: two hand
//! forms of one thing are compared), and the planned anchors.

use hbs_bench::DutProfile;
use hbs_bench::fixtures::{dut_profile, role};
use hbs_catalog::ReadingClass;
use hbs_catalog::fixtures::std_registry;
use hbs_plan::step_slot::{ObservedKey, PlannedAnchor, SlotEntry, observed_key};
use hbs_plan::{
    CandidateKind, CompletionInput, DutInput, Length, MarkMode, ObservedReading, Plan, PlanInput,
    PlanNode, PlanNodeKind, PlanValue, ProcedureLayers, ProjectedKind, SlotId, SourceFile, build,
    complete,
};
use hbs_schema::fixtures::name;
use hbs_schema::{Layer, Severity, TypeName, Value};
use hbs_script::parse;
use hbs_text::TextDocument;

use crate::support::case_digest;

const SLOT_HBT: &str = include_str!("../../../../fixtures/s13/slot/syntax/slot.hbt");
const PLAN_REFUSED_HBT: &str =
    include_str!("../../../../fixtures/s13/slot/syntax/plan-refused.hbt");
const PLAN_REFUSED_DIAG: &str =
    include_str!("../../../../fixtures/s13/slot/syntax/plan-refused.diag");
const SLOT_PLAN: &str = include_str!("../../../../fixtures/s13/slot/plan/slot.timeline");

/// The kind of the stage refusal of judgment J177 (`hbs_plan.md` "SLOT-C").
const NOT_IN_THIS_STAGE: &str = "not-in-this-stage";

/// The profile of `fixtures/s13/slot/project/duts/gw.dut.toml`, written here: the roles
/// `BUS_A`, `BUS_B` and `BUS_C` of the std type `can`.
fn gw() -> DutProfile {
    let can = || TypeName::new("can").unwrap_or_else(|| panic!("`can` is a type name"));
    dut_profile(
        name("gw"),
        Vec::new(),
        vec![
            role(name("BUS_A"), can(), Vec::new()),
            role(name("BUS_B"), can(), Vec::new()),
            role(name("BUS_C"), can(), Vec::new()),
        ],
    )
}

struct Built {
    document: TextDocument,
    plan: Plan,
}

/// The plan of `text` with the std registry and `dut` (none: the plan binds roles to the types
/// their `uses` lines name).
fn built(text: &str, dut: Option<&DutProfile>) -> Built {
    let document = TextDocument::parse(text.as_bytes())
        .unwrap_or_else(|error| panic!("a case text is UTF-8: {error:?}"));
    let script = parse(&document);
    let registry = std_registry();
    let file = case_digest();
    let plan = build(&PlanInput {
        files: &[SourceFile::new(&document, &script, &file)],
        pack_groups: &[],
        registry: &registry,
        dut: dut.map(|profile| DutInput {
            profile,
            procedures: None,
        }),
        listed: &[],
    });
    Built { document, plan }
}

/// The diagnostics of the binding layer in the `hbs-diag 1` form of `hbs_script.md` 12.1.
fn binding_diag(built: &Built) -> String {
    let mut text = String::from("hbs-diag 1\n");
    for diagnostic in built.plan.diagnostics() {
        // The stage refusal of judgment J177 is not of the hand table of SLOT-C: it is checked
        // by `a_plan_with_a_slot_or_an_ordered_expectation_is_not_in_this_stage`.
        if diagnostic.layer != Layer::Binding || diagnostic.kind.0 == NOT_IN_THIS_STAGE {
            continue;
        }
        let Some(position) = built.document.position(diagnostic.range.start) else {
            panic!("{:?} starts off a character", diagnostic.range);
        };
        text.push_str(&format!(
            "{}:{} {} {} {} {}..{}\n",
            position.line,
            position.column,
            diagnostic.severity.as_str(),
            diagnostic.layer.as_str(),
            diagnostic.kind.0,
            diagnostic.range.start,
            diagnostic.range.end,
        ));
    }
    text
}

fn frame(args: Vec<(&str, PlanValue)>) -> ObservedReading {
    ObservedReading {
        role: name("BUS_B"),
        reading: name("frame"),
        field: name("data"),
        args: args
            .into_iter()
            .map(|(argument, value)| (name(argument), value))
            .collect(),
        class: ReadingClass::Event,
        poll_period: None,
        effective_period: None,
    }
}

fn int(value: i128) -> PlanValue {
    PlanValue::Literal(Value::Int(value))
}

/// The key rule (`hbs_plan.md` "SLOT-C"): the role, the reading and the values of the
/// arguments, compared as values. Each pair names what it catches.
#[test]
fn the_key_is_the_role_the_reading_and_the_values_of_the_arguments() {
    let key = observed_key(&frame(vec![("id", int(256))]));
    assert_eq!(
        key,
        ObservedKey {
            role: name("BUS_B"),
            reading: name("frame"),
            filters: vec![(name("id"), int(256))],
        }
    );
    // A `$dut.` value and a declared default are compared as the value they are: catches a key
    // that holds where the value came from.
    let read = PlanValue::Dut {
        path: "var.id".to_owned(),
        value: Value::Int(256),
    };
    assert_eq!(observed_key(&frame(vec![("id", read)])), key);
    let default = PlanValue::Default(Value::Int(256));
    assert_eq!(observed_key(&frame(vec![("id", default)])), key);
    // Another value is another key: catches a key without its values.
    assert_ne!(observed_key(&frame(vec![("id", int(257))])), key);
    // Another role or reading is another key.
    let mut other_role = frame(vec![("id", int(256))]);
    other_role.role = name("BUS_C");
    assert_ne!(observed_key(&other_role), key);
    let mut other_reading = frame(vec![("id", int(256))]);
    other_reading.reading = name("extended_frame");
    assert_ne!(observed_key(&other_reading), key);
    // The order the arguments are written in does not count: catches a key in written order.
    let two = vec![("id", int(1)), ("bus", int(2))];
    let swapped = vec![("bus", int(2)), ("id", int(1))];
    assert_eq!(observed_key(&frame(two)), observed_key(&frame(swapped)));
    // A name the run fills in is the same only as itself.
    let slot = |id: u32| frame(vec![("id", PlanValue::Slot(SlotId(id)))]);
    assert_eq!(observed_key(&slot(1)), observed_key(&slot(1)));
    assert_ne!(observed_key(&slot(1)), observed_key(&slot(2)));
    assert_ne!(observed_key(&slot(1)), key);
}

/// Acceptance 3: the binding findings of the hand file with the profile `gw` and the std
/// registry are exactly `plan-refused.diag`, and the script has none. Catches a missing kind, a
/// finding on another range (the source with its arguments, the length value, the line), and
/// a finding of another kind for the same fault.
#[test]
fn the_binding_findings_of_the_slot_forms_are_the_hand_table() {
    let profile = gw();
    let built = built(PLAN_REFUSED_HBT, Some(&profile));
    let script: Vec<_> = built
        .plan
        .diagnostics()
        .iter()
        .filter(|diagnostic| diagnostic.layer != Layer::Binding)
        .collect();
    assert_eq!(script, Vec::<&hbs_schema::Diagnostic>::new());
    assert_eq!(binding_diag(&built), PLAN_REFUSED_DIAG);
    assert!(built.plan.into_runnable().is_err());
}

/// Every node of a plan, parents first.
fn every(nodes: &[PlanNode]) -> Vec<&PlanNode> {
    let mut all = Vec::new();
    for node in nodes {
        all.push(node);
        let inner: &[PlanNode] = match &node.kind {
            PlanNodeKind::Step(step) => &step.nodes,
            PlanNodeKind::Repeat { nodes, .. } | PlanNodeKind::ForEach { nodes, .. } => nodes,
            PlanNodeKind::Call(call) => &call.nodes,
            _ => &[],
        };
        all.extend(every(inner));
    }
    all
}

/// One slot of a plan as the hand timeline writes it: test line, slot line, length in ns,
/// anchor.
fn slots_of(built: &Built) -> Vec<(usize, usize, u64, &'static str)> {
    let line = |id| built.document.line(id).map_or(0, |line| line.number);
    let mut found = Vec::new();
    for test in built.plan.tests() {
        for node in every(&test.body) {
            let PlanNodeKind::Step(step) = &node.kind else {
                continue;
            };
            let Some(slot) = &step.slot else {
                continue;
            };
            let PlanValue::Literal(Value::Quantity(length)) = &slot.length else {
                panic!("a written length: {:?}", slot.length);
            };
            let ns = length
                .to_nanos()
                .unwrap_or_else(|error| panic!("{error:?}"))
                .0;
            let anchor = match slot.anchor {
                PlannedAnchor::Start => "start",
                PlannedAnchor::Grid => "grid",
            };
            found.push((line(test.source.line), line(slot.source.line), ns, anchor));
        }
    }
    found
}

/// The rows of the hand timeline: test line, slot line, length, anchor, from, to.
fn timeline() -> Vec<(usize, usize, u64, String, u64, u64)> {
    let mut lines = SLOT_PLAN.lines();
    assert_eq!(lines.next(), Some("hbs-slot-plan 1"));
    lines
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let cells: Vec<&str> = line.split(' ').collect();
            let [test, slot, length, anchor, span] = cells.as_slice() else {
                panic!("five cells: {line}");
            };
            let Some((from, to)) = span.split_once("..") else {
                panic!("an interval: {line}");
            };
            let number = |text: &str| -> u64 {
                text.parse()
                    .unwrap_or_else(|error| panic!("{text}: {error}"))
            };
            (
                number(test) as usize,
                number(slot) as usize,
                number(length),
                (*anchor).to_owned(),
                number(from),
                number(to),
            )
        })
        .collect()
}

/// Acceptance 4, on the plan's slots: the plan of the hand file has one slot per row of the
/// hand timeline, under its test, of its length and anchor; a chain starts at 0 and a grid
/// slot at the end of the slot before it (the rule the rows stand for, checked against the
/// lengths of the plan). The plan has no error. Catches a slot the binder drops, a grid slot
/// planned as a start (and back), and a length bound otherwise than written.
#[test]
fn the_slots_of_the_plan_are_the_hand_timeline() {
    let built = built(SLOT_HBT, None);
    let errors: Vec<_> = built
        .plan
        .diagnostics()
        .iter()
        .filter(|diagnostic| matches!(diagnostic.severity, Severity::Error | Severity::Unresolved))
        .filter(|diagnostic| diagnostic.kind.0 != NOT_IN_THIS_STAGE)
        .collect();
    assert_eq!(errors, Vec::<&hbs_schema::Diagnostic>::new());
    let rows = timeline();
    let found = slots_of(&built);
    let expected: Vec<(usize, usize, u64, &str)> = rows
        .iter()
        .map(|(test, slot, length, anchor, _, _)| (*test, *slot, *length, anchor.as_str()))
        .collect();
    assert_eq!(found, expected);
    let mut end = 0;
    for ((_, _, length, anchor), (.., from, to)) in found.iter().zip(&rows) {
        let start = if *anchor == "grid" { end } else { 0 };
        assert_eq!((start, start + length), (*from, *to));
        end = start + length;
    }
}

/// The ordered expectation under the slot of the hand file: the key of `0x100` and of `256` is
/// one (no `then-other-source`), and the head line and the two `then` lines are its lines in
/// line order. The end read, the `never` and the `let` of the slot are entries of their kinds.
/// Catches keys compared as written, and a slot line put under another entry kind.
#[test]
fn the_slot_of_the_hand_file_holds_its_lines() {
    let built = built(SLOT_HBT, None);
    let step = every(&built.plan.tests()[1].body)
        .into_iter()
        .find_map(|node| match &node.kind {
            PlanNodeKind::Step(step) if step.slot.is_some() => Some(step),
            _ => None,
        })
        .unwrap_or_else(|| panic!("the second test has a slot step"));
    let Some(slot) = &step.slot else {
        panic!("a slot");
    };
    let kinds: Vec<&str> = slot
        .entries
        .iter()
        .map(|entry| match entry {
            SlotEntry::Observer(_) => "observer",
            SlotEntry::Ordered(_) => "ordered",
            SlotEntry::EndRead(_) => "end read",
            SlotEntry::Let(_) => "let",
        })
        .collect();
    assert_eq!(kinds, ["ordered", "observer", "let", "end read"]);
    let SlotEntry::Ordered(ordered) = &slot.entries[0] else {
        panic!("an ordered expectation");
    };
    assert_eq!(
        ordered.key,
        ObservedKey {
            role: name("BUS_B"),
            reading: name("frame"),
            filters: vec![(name("id"), int(256))],
        }
    );
    let lines: Vec<u32> = ordered.lines.iter().map(|line| line.step.line).collect();
    assert_eq!(lines, [26, 27, 28]);
}

/// The planned anchor (`hbs_plan.md` "SLOT-C"): a slot step right after a slot step in the same
/// list is on the grid; the first step of a test, of a loop body (every round starts again) and
/// a slot step after a line that is not one start the chain. Catches a grid across a loop's
/// rounds, and a grid after another line.
#[test]
fn a_slot_after_a_slot_step_of_the_same_list_is_on_the_grid() {
    let text = "hbt 1\nuses can bus\ntest t\n  step a\n    slot 10 ms\n    bus.send id=1 data=hex\"01\"\n  \
                repeat 2\n    step b\n      slot 10 ms\n      bus.send id=1 data=hex\"01\"\n    step c\n      \
                slot 5 ms\n      bus.send id=1 data=hex\"01\"\n  step d\n    slot 10 ms\n    bus.send id=1 data=hex\"01\"\n  \
                wait 1 ms\n  step e\n    slot 10 ms\n    bus.send id=1 data=hex\"01\"\n";
    let built = built(text, None);
    let anchors: Vec<(usize, u64, &str)> = slots_of(&built)
        .into_iter()
        .map(|(_, slot, length, anchor)| (slot, length, anchor))
        .collect();
    assert_eq!(
        anchors,
        [
            (5, 10_000_000, "start"),
            (9, 10_000_000, "start"),
            (12, 5_000_000, "grid"),
            (15, 10_000_000, "start"),
            (19, 10_000_000, "start"),
        ]
    );
}

/// `slot-overrun` needs every wait at the top of the step known: a wait of a loop variable
/// says nothing, a known sum below the length says nothing, a wait in a `repeat` is not at the
/// top. Catches an overrun from an unknown value and from a wait that is not at the top.
#[test]
fn an_overrun_is_said_only_of_known_waits_at_the_top() {
    let text = "hbt 1\nuses can bus\ntest t\n  for each d in 6 ms, 7 ms\n    step a\n      \
                slot 10 ms\n      wait $d\n      wait 4 ms\n  step b\n    slot 10 ms\n    \
                wait 9 ms\n  step c\n    slot 10 ms\n    repeat 2\n      wait 6 ms\n";
    let built = built(text, None);
    let kinds: Vec<&str> = built
        .plan
        .diagnostics()
        .iter()
        .map(|diagnostic| diagnostic.kind.0)
        .collect();
    assert!(!kinds.contains(&"slot-overrun"), "{kinds:?}");
}

/// The keyword candidates at the end of `text` (a line head being typed), with the std
/// registry and no profile.
fn keywords_at_end(text: &str) -> Vec<String> {
    let document = TextDocument::parse(text.as_bytes())
        .unwrap_or_else(|error| panic!("a case text is UTF-8: {error:?}"));
    let script = parse(&document);
    let registry = std_registry();
    let file = case_digest();
    let completion = complete(&CompletionInput {
        files: &[SourceFile::new(&document, &script, &file)],
        file: 0,
        offset: text.len(),
        pack_groups: &[],
        registry: &registry,
        dut: None,
        layers: ProcedureLayers::default(),
    });
    completion
        .candidates
        .into_iter()
        .filter(|candidate| candidate.kind == CandidateKind::Keyword)
        .map(|candidate| candidate.label)
        .collect()
}

/// Acceptance 5 (`hbs_script.md` 32.5): the completion offers `slot` at the first line of a
/// step only, and `then` under an event `expect` of a window or a slot only, not under a level
/// `expect` nor under one with a hold. Catches `slot` offered on any line of a step (it would be
/// `slot-not-first`) and `then` offered under any `expect` (`then-needs-event`).
#[test]
fn the_completion_offers_slot_and_then_at_their_places() {
    let head = "hbt 1\nuses can bus\nuses supply main\ntest t\n  step a\n";
    let first = format!("{head}    s");
    assert!(keywords_at_end(&first).contains(&"slot".to_owned()));
    let second = format!("{head}    bus.send id=1 data=hex\"01\"\n    s");
    let offered = keywords_at_end(&second);
    assert!(!offered.contains(&"slot".to_owned()), "{offered:?}");
    assert!(offered.contains(&"step".to_owned()) || offered.contains(&"stop".to_owned()));
    let in_slot = format!("{head}    slot 10 ms\n      expect bus.frame id=1\n        t");
    assert_eq!(keywords_at_end(&in_slot), ["then"]);
    let in_window = format!(
        "{head}    bus.send id=1 data=hex\"01\"\n      within 5 ms\n        \
         expect bus.frame id=1\n          t"
    );
    assert_eq!(keywords_at_end(&in_window), ["then"]);
    let level = format!("{head}    slot 10 ms\n      expect bus.state == on\n        t");
    assert_eq!(keywords_at_end(&level), Vec::<String>::new());
    let held = format!("{head}    slot 10 ms\n      expect main.current < 1 A for 5 ms\n        t");
    assert_eq!(keywords_at_end(&held), Vec::<String>::new());
    let outside = format!("{head}    expect bus.frame id=1\n      t");
    assert_eq!(keywords_at_end(&outside), Vec::<String>::new());
}

/// The plan text (`hbs_plan.md` 5 and "SLOT-C"): a step with a slot has the line
/// `step_slot <length> (start | grid)` first under it, the slot's lines under that, a `then`
/// line under its head line and the end read with `at end` after its observation. Catches a
/// slot left out of the text, its anchor written otherwise, and a `then` line written as an
/// `expect` of its own.
#[test]
fn the_plan_text_shows_the_slot_and_its_lines() {
    let text = "hbt 1\nuses can bus\nuses supply main\ntest t\n  step a\n    slot 10 ms\n      \
                expect bus.frame id=1\n        then bus.frame id=1 == hex\"02\"\n      \
                expect main.output == on at end\n    bus.send id=1 data=hex\"01\"\n  step b\n    \
                slot 5 ms\n    bus.send id=1 data=hex\"01\"\n";
    let built = built(text, None);
    let rendered = hbs_plan::render(&built.plan);
    let lines: Vec<&str> = rendered.lines().collect();
    let at = |prefix: &str| {
        lines
            .iter()
            .position(|line| line.trim_start().starts_with(prefix))
            .unwrap_or_else(|| panic!("no line `{prefix}…` in\n{rendered}"))
    };
    let depth = |index: usize| lines[index].len() - lines[index].trim_start().len();
    let step = at("step \"a\" at ");
    let slot = at("step_slot 10 ms start");
    let head = at("expect bus.frame:data id=1 event occurs at ");
    let then = at("then bus.frame:data id=1 event == hex\"02\" at ");
    let end = at("expect main.output:");
    let grid = at("step_slot 5 ms grid");
    assert_eq!(
        (slot, head, then, end),
        (step + 1, step + 2, step + 3, step + 4)
    );
    assert_eq!(
        [depth(slot), depth(head), depth(then), depth(end)],
        [
            depth(step) + 2,
            depth(step) + 4,
            depth(step) + 6,
            depth(step) + 4
        ]
    );
    assert!(lines[end].contains(" == on at end at "), "{}", lines[end]);
    assert!(grid > end);
}

/// Judgment J177 (`hbs_plan.md` "SLOT-C"): until package SLOT-N2, a plan with a slot or an
/// ordered expectation (an end read stands under a slot) is refused by `not-in-this-stage` on
/// each bound `slot` line and on the head line of each ordered expectation of a `within`, and
/// it does not run. The rest of the hand file has no error. Catches a slot plan that runs with
/// its slot silently left out, and the refusal on another line.
#[test]
fn a_plan_with_a_slot_or_an_ordered_expectation_is_not_in_this_stage() {
    let built = built(SLOT_HBT, None);
    let refused: Vec<(usize, &str)> = built
        .plan
        .diagnostics()
        .iter()
        .filter(|diagnostic| matches!(diagnostic.severity, Severity::Error | Severity::Unresolved))
        .map(|diagnostic| {
            let line = built
                .document
                .position(diagnostic.range.start)
                .map_or(0, |position| position.line);
            (line, diagnostic.kind.0)
        })
        .collect();
    let lines: Vec<(usize, &str)> = [11, 19, 25, 36, 42]
        .into_iter()
        .map(|line| (line, NOT_IN_THIS_STAGE))
        .collect();
    assert_eq!(refused, lines);
    for diagnostic in built.plan.diagnostics() {
        if diagnostic.kind.0 == NOT_IN_THIS_STAGE {
            assert_eq!(diagnostic.layer, Layer::Binding);
            assert!(
                diagnostic.message.contains("이 단계에 없음"),
                "{}",
                diagnostic.message
            );
            let words = built.document.text(diagnostic.range).unwrap_or_default();
            assert!(
                words.starts_with("slot ") || words == "expect BUS_B.frame id=0x200",
                "{words}"
            );
        }
    }
    assert!(built.plan.into_runnable().is_err());
}

/// Acceptance 4 (`hbs_plan.md` "SLOT-C", the projection): the projection of the hand file has
/// one slot per row of `plan/slot.timeline`: its test, its `slot` line, `W`, the anchor and the
/// interval in its chain (`from` to `from + W`). Its marks are the slot's lines, an ordered
/// expectation one mark per line numbered from 1 and the end read its own mode, and the
/// ordered expectation of the `within` is on its window. Catches a grid slot that does not
/// start at the end of the slot before it, a chain carried across another part, and an
/// ordered line drawn as a plain `expect`.
#[test]
fn the_projection_of_the_slots_is_the_hand_timeline() {
    let built = built(SLOT_HBT, None);
    let projection = hbs_plan::project(&built.plan, 0).unwrap_or_else(|error| panic!("{error:?}"));
    let line = |id| built.document.line(id).map_or(0, |line| line.number);
    let mut found = Vec::new();
    let mut marks = Vec::new();
    let mut windows = Vec::new();
    for test in &projection.tests {
        for part in &test.body {
            let ProjectedKind::Step { slot, parts, .. } = &part.kind else {
                continue;
            };
            for inner in parts {
                if let ProjectedKind::Action(action) = &inner.kind {
                    for window in &action.windows {
                        windows.extend(window.marks.iter().map(|mark| mark.mode.clone()));
                    }
                }
            }
            let Some(slot) = slot else {
                continue;
            };
            let (Length::Known(length), Length::Known(from)) = (slot.length, slot.from) else {
                panic!("known lengths: {slot:?}");
            };
            let anchor = match slot.anchor {
                PlannedAnchor::Start => "start",
                PlannedAnchor::Grid => "grid",
            };
            found.push((
                line(test.source.line),
                line(slot.source.line),
                length.0,
                anchor.to_owned(),
                from.0,
                from.0 + length.0,
            ));
            marks.push(
                slot.marks
                    .iter()
                    .map(|mark| mark.mode.clone())
                    .collect::<Vec<_>>(),
            );
        }
    }
    assert_eq!(found, timeline());
    let ordered = |ordinal| MarkMode::Ordered { ordinal };
    assert_eq!(marks.len(), 4);
    assert_eq!(
        marks[0],
        [
            MarkMode::Expect { hold: None },
            MarkMode::Expect { hold: None }
        ]
    );
    assert_eq!(marks[1], []);
    assert_eq!(marks[2][..3], [ordered(1), ordered(2), ordered(3)]);
    assert_eq!(marks[2][3], MarkMode::Never);
    assert!(matches!(marks[2][4], MarkMode::Let { .. }));
    assert_eq!(marks[2][5], MarkMode::EndRead);
    assert_eq!(marks[2].len(), 6);
    assert_eq!(marks[3][0], MarkMode::Always);
    assert!(matches!(marks[3][1], MarkMode::Expect { hold: Some(_) }));
    assert_eq!(windows, [ordered(1), ordered(2)]);
}

/// The plan text of an ordered expectation of a `within`: the head line in the window, its
/// `then` line under it. Catches the window's ordered expectation left out of the text.
#[test]
fn the_plan_text_shows_the_ordered_expectation_of_a_window() {
    let built = built(SLOT_HBT, None);
    let rendered = hbs_plan::render(&built.plan);
    let lines: Vec<&str> = rendered.lines().collect();
    let at = |prefix: &str| {
        lines
            .iter()
            .position(|line| line.trim_start().starts_with(prefix))
            .unwrap_or_else(|| panic!("no line `{prefix}` in\n{rendered}"))
    };
    let depth = |index: usize| lines[index].len() - lines[index].trim_start().len();
    let window = at("within action 50 ms at ");
    let head = at("expect BUS_B.frame:data id=512 event occurs at ");
    let then = at("then BUS_B.frame:data id=512 event == hex\"02\" at ");
    assert_eq!((head, then), (window + 1, window + 2));
    assert_eq!(
        [depth(head), depth(then)],
        [depth(window) + 2, depth(window) + 4]
    );
}
