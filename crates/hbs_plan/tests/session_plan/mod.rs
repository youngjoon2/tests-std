//! Package P3-N1 (contract change P3-C1, ADR 0061 and ADR 0062; `hbs_plan.md`, "P3-C1"): the
//! binding of the session forms against the hand tables of `fixtures/s15/session/syntax/`, the
//! stage refusal of the lines it binds, the first name of a source, the checks in line order,
//! the capture estimate, the table files, the plan text and the completion.

use hbs_catalog::fixtures::{registry_rig_bus, rig_bus_resources};
use hbs_catalog::session::TableColumn;
use hbs_plan::session::{HandleField, SecretSource, TableFileFault, capture_items, table_rows};
use hbs_plan::{
    CandidateKind, CompletionInput, ObservedSource, Plan, PlanInput, PlanNode, PlanNodeKind,
    PlanValue, ProcedureLayers, SourceFile, build, complete, render, warn_record_lines,
};
use hbs_schema::fixtures::{decimal, name, unit};
use hbs_schema::{Diagnostic, Layer, Nanos, Quantity, Severity, UnitTable, ValueType};
use hbs_script::parse;
use hbs_text::TextDocument;

use crate::support::case_digest;

const SESSION_HBT: &str = include_str!("../../../../fixtures/s15/session/syntax/session.hbt");
const PLAN_REFUSED_HBT: &str =
    include_str!("../../../../fixtures/s15/session/syntax/plan-refused.hbt");
const PLAN_REFUSED_DIAG: &str =
    include_str!("../../../../fixtures/s15/session/syntax/plan-refused.diag");
const RAMP: &[u8] = include_bytes!("../../../../fixtures/s15/session/syntax/profiles/ramp.csv");
const BAD_HEADER: &[u8] =
    include_bytes!("../../../../fixtures/s15/session/syntax/profiles/bad-header.csv");
const BAD_CELL: &[u8] =
    include_bytes!("../../../../fixtures/s15/session/syntax/profiles/bad-cell.csv");

/// The line limit of a record and of an attachment: `hbs_record::MAX_RECORD_LINES`, which the
/// callers of `warn_record_lines` give (this crate does not know the record).
const RECORD_LINES: u64 = 1_000_000;

struct Built {
    document: TextDocument,
    plan: Plan,
}

/// The plan of `text` with the registry of `rig.bus@1` alone and no profile (the roles bound to
/// the types their `uses` lines name), and the estimates of `warn_record_lines`.
fn built(text: &str) -> Built {
    let document = TextDocument::parse(text.as_bytes())
        .unwrap_or_else(|error| panic!("a case text is UTF-8: {error:?}"));
    let script = parse(&document);
    let registry = registry_rig_bus();
    let file = case_digest();
    let mut plan = build(&PlanInput {
        files: &[SourceFile::new(&document, &script, &file)],
        pack_groups: &[],
        registry: &registry,
        dut: None,
        listed: &[],
    });
    warn_record_lines(&mut plan, RECORD_LINES);
    Built { document, plan }
}

/// The `hbs-diag 1` line of a diagnostic.
fn diag_line(document: &TextDocument, diagnostic: &Diagnostic) -> String {
    let Some(position) = document.position(diagnostic.range.start) else {
        panic!("{:?} starts off a character", diagnostic.range);
    };
    format!(
        "{}:{} {} {} {} {}..{}\n",
        position.line,
        position.column,
        diagnostic.severity.as_str(),
        diagnostic.layer.as_str(),
        diagnostic.kind.0,
        diagnostic.range.start,
        diagnostic.range.end,
    )
}

/// The binding diagnostics but the stage refusal, in the `hbs-diag 1` form.
fn binding_diag(built: &Built) -> String {
    let mut text = String::from("hbs-diag 1\n");
    for diagnostic in built.plan.diagnostics() {
        if diagnostic.layer == Layer::Binding && diagnostic.kind.0 != "not-in-this-stage" {
            text.push_str(&diag_line(&built.document, diagnostic));
        }
    }
    text
}

/// Every node of a list, parents first, with the nodes under steps, loops and calls.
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

/// Every node of every test of a plan.
fn nodes(plan: &Plan) -> Vec<&PlanNode> {
    let mut all = Vec::new();
    for test in plan.tests() {
        all.extend(every(&test.setup));
        all.extend(every(&test.body));
        all.extend(every(&test.teardown));
    }
    all
}

/// Acceptance: the binding findings of `plan-refused.hbt` with the registry of
/// `pack/types/bus.type.toml`, the stage refusal left out, are `plan-refused.diag` byte for byte,
/// with one line more: the capture of `log` (line 5), which stays held to `stop log` past the
/// `wait 20 min` of line 34, so the rule of `hbs_plan.md` "P3-C1" (the sure time from the
/// `start` to the first `stop` of its handle) gives it too. The hand table names only the capture
/// of `big` (reported to the lead). The script has no finding. Catches each kind left out, a
/// finding on another range (the source with its arguments, the line), and a second finding of
/// one fault.
#[test]
fn the_binding_findings_of_the_session_forms_are_the_hand_table() {
    let built = built(PLAN_REFUSED_HBT);
    let script: Vec<&Diagnostic> = built
        .plan
        .diagnostics()
        .iter()
        .filter(|diagnostic| diagnostic.layer != Layer::Binding)
        .collect();
    assert_eq!(script, Vec::<&Diagnostic>::new());
    let log = PLAN_REFUSED_HBT
        .find("as log")
        .map(|at| at + "as ".len())
        .unwrap_or_else(|| panic!("no `as log`"));
    let line = format!(
        "5:20 warning binding capture-lines-exceeded {log}..{}\n",
        log + 3
    );
    let mut expected = String::new();
    for (index, row) in PLAN_REFUSED_DIAG.split_inclusive('\n').enumerate() {
        expected.push_str(row);
        if index == 0 {
            expected.push_str(&line);
        }
    }
    assert_eq!(binding_diag(&built), expected);
    assert!(built.plan.into_runnable().is_err());
}

/// Acceptance: `session.hbt` binds with the stage refusal on each line that binds a session's
/// `start`, an `update`, a handle read, an aggregate read, a secret or a sensitive reading, and
/// with three findings of rules older than contract change P3-C1, which the hand file does not
/// keep (reported to the lead): the group `unlock_with` names the role `bus`, which a group
/// reaches through a role parameter only (design 6.8: `role-unknown`, and `call-has-errors` on
/// its call), and the `always` of the window of `update hb` (an update's window counts from the
/// send, `hbs_plan.md` "P3-C1") has no delay (`window-from-send`). Catches a form the binder
/// refuses (a handle read taken for a role, a table path, a group's `secret` parameter), and a
/// refused line that would run: the engine does not run these yet.
#[test]
fn the_session_file_has_the_stage_refusal_only() {
    let built = built(SESSION_HBT);
    let others: Vec<String> = built
        .plan
        .diagnostics()
        .iter()
        .filter(|diagnostic| diagnostic.kind.0 != "not-in-this-stage")
        .map(|diagnostic| diag_line(&built.document, diagnostic))
        .collect();
    assert_eq!(
        others,
        [
            "7:3 error binding role-unknown 115..118
",
            "23:9 warning binding window-from-send 550..556
",
            "53:3 error binding call-has-errors 1404..1441
",
        ]
    );
    let refused: Vec<usize> = built
        .plan
        .diagnostics()
        .iter()
        .filter(|diagnostic| diagnostic.kind.0 == "not-in-this-stage")
        .map(|diagnostic| {
            assert_eq!(diagnostic.severity, Severity::Error);
            built
                .document
                .position(diagnostic.range.start)
                .map_or(0, |position| position.line)
        })
        .collect();
    assert_eq!(
        refused,
        [
            11, 14, 17, 18, 20, 23, 24, 27, 28, 32, 33, 40, 41, 43, 45, 46, 47, 52, 53, 54, 55
        ]
    );
    let Err(plan) = built.plan.into_runnable() else {
        panic!("a plan with the stage refusal runs");
    };
    // The nodes the forms bind to.
    let found = nodes(&plan);
    let starts = found
        .iter()
        .filter(|node| matches!(node.kind, PlanNodeKind::StartSession(_)))
        .count();
    let updates = found
        .iter()
        .filter(|node| matches!(node.kind, PlanNodeKind::Update(_)))
        .count();
    assert_eq!((starts, updates), (3, 3));
    let secrets: Vec<&PlanValue> = found
        .iter()
        .filter_map(|node| match &node.kind {
            PlanNodeKind::Invoke(invoke) => invoke.args.first().map(|(_, value)| value),
            _ => None,
        })
        .filter(|value| matches!(value, PlanValue::Secret(_)))
        .collect();
    assert_eq!(
        secrets.first(),
        Some(&&PlanValue::Secret(SecretSource::Stored(name("diag_key"))))
    );
    assert!(
        secrets
            .iter()
            .any(|value| matches!(value, PlanValue::Secret(SecretSource::Sensitive(_))))
    );
}

/// The first name of a source (`hbs_plan.md`, "P3-C1"): a handle in scope makes a handle read
/// (`h.state` the state, `h.<field>` a field with the session's poll period), any other name a
/// role's reading. Catches a handle read bound as a reading of a role named like the handle, and
/// a field read without the session's period.
#[test]
fn the_first_name_of_a_source_is_a_handle_or_a_role() {
    let text = "hbt 1\nuses rig.bus bus\ntest t\n  start bus.periodic id=1 data=hex\"01\" \
                period=10ms as hb\n  expect hb.state == running\n  expect hb.sent >= 1\n  \
                expect bus.state == on\n  stop hb\n  expect hb.state == stopped\n";
    let built = built(text);
    let kinds: Vec<&str> = built
        .plan
        .diagnostics()
        .iter()
        .map(|diagnostic| diagnostic.kind.0)
        .filter(|kind| *kind != "not-in-this-stage")
        .collect();
    assert_eq!(kinds, Vec::<&str>::new());
    let Err(plan) = built.plan.into_runnable() else {
        panic!("runnable");
    };
    let sources: Vec<&ObservedSource> = nodes(&plan)
        .into_iter()
        .filter_map(|node| match &node.kind {
            PlanNodeKind::Check(observation) => Some(&observation.source),
            _ => None,
        })
        .collect();
    assert_eq!(sources.len(), 4);
    let ObservedSource::Handle(state) = sources[0] else {
        panic!("{:?}", sources[0]);
    };
    assert_eq!(
        (
            state.field.clone(),
            state.poll_period,
            state.session.as_str()
        ),
        (HandleField::State, None, "periodic")
    );
    let ObservedSource::Handle(sent) = sources[1] else {
        panic!("{:?}", sources[1]);
    };
    assert_eq!(sent.field, HandleField::Field(name("sent")));
    assert_eq!(sent.poll_period, Some(Nanos(100_000_000)));
    assert!(matches!(sources[2], ObservedSource::Reading(reading) if reading.role == name("bus")));
    // After `stop hb` the state is still read: the engine's last knowledge.
    assert!(matches!(sources[3], ObservedSource::Handle(read) if read.field == HandleField::State));
}

/// The plan text of the forms (`hbs_plan.md`, "P3-C1"): `start session`, `update` and a handle
/// read as `handle <slot> state`, and a secret by its name. Catches a session's start written as
/// a stream's and a secret's name lost from the text.
#[test]
fn the_plan_text_shows_the_session_forms() {
    let text = "hbt 1\nuses rig.bus bus\ntest t\n  start bus.periodic id=1 data=hex\"01\" \
                period=10ms as hb\n  update hb data=hex\"02\"\n  expect hb.state == running\n  \
                bus.unlock key=$secret.k\n  stop hb\n";
    let rendered = render(&built(text).plan);
    for wanted in [
        "start session bus.periodic id=1 data=hex\"01\" period=10 ms as $hb#0",
        "update $hb#0 data=hex\"02\"",
        "check handle $hb#0 state level == running",
        "bus.unlock key=secret(k)",
    ] {
        assert!(rendered.contains(wanted), "no `{wanted}` in\n{rendered}");
    }
}

/// The capture estimate rounds the items down (`hbs_plan.md`, "P3-C1"). Catches a rate read in
/// its written unit (kHz as Hz), an estimate rounded up, and one that overflows.
#[test]
fn the_capture_estimate_is_the_rate_times_the_time_rounded_down() {
    let rate = |mantissa: i128, scale: u8, symbol: &str| Quantity {
        value: decimal(mantissa, scale),
        unit: unit(symbol),
    };
    assert_eq!(
        capture_items(&rate(1, 0, "kHz"), Nanos(1_200_000_000_000)),
        1_200_000
    );
    assert_eq!(capture_items(&rate(1, 0, "kHz"), Nanos(1_999_999)), 1);
    assert_eq!(capture_items(&rate(25, 1, "Hz"), Nanos(1_000_000_000)), 2);
    assert_eq!(capture_items(&rate(1, 0, "Hz"), Nanos(999_999_999)), 0);
    assert_eq!(capture_items(&rate(1, 0, "GHz"), Nanos(u64::MAX)), u64::MAX);
}

/// The three table files of the corpus against the declared columns of `profile.file`: the
/// ramp takes three rows, the other header and the `int` cell `ten` are `table-file-invalid`
/// (`TableFileFault`), and a file of more rows than the bound too. Catches a header compared out
/// of order or loosely, and a cell not read with its column's type.
#[test]
fn the_table_files_are_held_against_their_columns() {
    let resources = rig_bus_resources();
    let Some(profile) = resources.session(&name("profile")) else {
        panic!("no profile");
    };
    let columns: &[TableColumn] = &profile.tables[0].columns;
    let units = UnitTable::product();
    assert_eq!(table_rows(columns, RAMP, &units), Ok(3));
    assert_eq!(
        table_rows(columns, BAD_HEADER, &units),
        Err(TableFileFault::Header)
    );
    assert_eq!(
        table_rows(columns, BAD_CELL, &units),
        Err(TableFileFault::Cell {
            row: 3,
            column: name("level"),
        })
    );
    assert_eq!(
        table_rows(columns, b"level,at\n10,0ms\n", &units),
        Err(TableFileFault::Header)
    );
    assert_eq!(
        table_rows(columns, b"at,level\r\n0ms,1\r\n5ms,2", &units),
        Ok(2)
    );
    assert_eq!(
        table_rows(columns, b"at,level\n0ms\n", &units),
        Err(TableFileFault::Cell {
            row: 2,
            column: name("level"),
        })
    );
    let many = format!("at,level\n{}", "0ms,1\n".repeat(100_001));
    assert_eq!(
        table_rows(columns, many.as_bytes(), &units),
        Err(TableFileFault::TooManyRows)
    );
    assert_eq!(
        table_rows(columns, &[0xff, 0xfe], &units),
        Err(TableFileFault::NotText)
    );
    let _ = ValueType::Int;
}

/// The labels the completion offers at the end of `text`, with their kinds.
fn offered(text: &str) -> Vec<(String, CandidateKind)> {
    let document = TextDocument::parse(text.as_bytes())
        .unwrap_or_else(|error| panic!("a case text is UTF-8: {error:?}"));
    let script = parse(&document);
    let registry = registry_rig_bus();
    let file = case_digest();
    complete(&CompletionInput {
        files: &[SourceFile::new(&document, &script, &file)],
        file: 0,
        offset: text.len(),
        pack_groups: &[],
        registry: &registry,
        dut: None,
        layers: ProcedureLayers::default(),
    })
    .candidates
    .into_iter()
    .map(|candidate| (candidate.label, candidate.kind))
    .collect()
}

/// The completion of the forms (`hbs_plan.md`, "P3-C1", 8): the sessions after `start bus.`, the
/// held session handles after `update `, the session's `update` arguments after `update hb `,
/// `state` and the fields after `hb.`, and `$secret.` in a `secret` argument. Catches a session
/// offered nowhere, a stopped handle offered, and a value offered where only a secret stands.
#[test]
fn the_completion_offers_the_session_forms() {
    let head = "hbt 1\nuses rig.bus bus\ntest t\n  start bus.periodic id=1 data=hex\"01\" \
                period=10ms as hb\n  start bus.burst id=2 period=5ms length=50ms as b\n  stop b\n";
    let labels =
        |text: &str| -> Vec<String> { offered(text).into_iter().map(|(label, _)| label).collect() };
    assert_eq!(
        labels(&format!("{head}  start bus.")),
        ["log", "periodic", "burst", "profile"]
    );
    assert!(labels(&format!("{head}  u")).contains(&"update".to_owned()));
    assert_eq!(labels(&format!("{head}  update ")), ["hb"]);
    assert_eq!(labels(&format!("{head}  update hb ")), ["data", "period"]);
    assert_eq!(labels(&format!("{head}  expect hb.")), ["state", "sent"]);
    assert_eq!(
        offered(&format!("{head}  bus.unlock key=")),
        [("$secret.".to_owned(), CandidateKind::Reference)]
    );
}
