//! Report projections of a folded run, contract 19.
use crate::{
    Capability, EndState, Header, LineResult, LineValue, NotRunEvent, NotRunReason, PersonCut,
    RunResult, TestResult,
};
use hbs_schema::{Digest, Name, Source, StepRef, Value, Verdict, VerdictKind};
use hbs_script::{NodeKind, parse};
use hbs_text::TextDocument;
use std::collections::HashMap;

/// Version 2 (FR-VER-13, GEN-X-08): the DUT profile the run used (the header's name and
/// digest), the simulation's DUT model, and the evidence of a failed, inconclusive or erring
/// test (its deciding line, the line as written, the value and origin it recorded). FX-STOP
/// adds to version 2, in its columns, a person's stop (record version 2): the kind of the stop
/// as the reason of a test it aborted and of the `[run]` row, and a row per selected test it
/// left unrun (`not_evaluated`, `stopped`). FX-ENG4: the same row for a test any other end left
/// unrun, its reason the end's spelling (`safety_requested`, `control_lost`, `port_lost`, ...).
/// FX-END: a test an end without a line of its own aborted has that end's spelling as its
/// reason, and the `[run]` row names the end of a `run_end` line though no test was left unrun.
/// FX-ASK1 (record version 4): an `ask` that decided its test has the answer of its `ask` line
/// as what was observed and [`OPERATOR_ANSWER`] as its origin; an `operator` without an answer
/// that cut its test decides it when no verdict line before it has the test's verdict, with its
/// answer and the same origin (judgment C2); the reasons `no_operator` and `operator_timeout`
/// stand where any reason does.
///
/// Version 3 (contract change SLOT-C, package SLOT-N2, ADR 0067; `hbs_record.md`, "기록 판 6"):
/// the warnings of a test, each slot of it that did not keep its time ([`slot_warning`]), in
/// record order: the CSV column `warnings` (joined by `;`) and, in JUnit, a `<properties>` first
/// in the test case with one `<property name="warning">` each. A warning changes no verdict.
pub const EXPORT_VERSION: u32 = 3;

/// The text of one warning of a test in a report (export version 3): an overran slot as
/// `slot_overrun:<slot line>:<overrun in ns>:<cause>` (`fixtures/s13/slot/export/headers.txt`).
pub(crate) fn slot_warning(step: &StepRef, overrun: &crate::version6::Overrun) -> String {
    format!(
        "slot_overrun:{}:{}:{}",
        step.line,
        overrun.by,
        overrun.cause.as_str()
    )
}

/// The origin cell of an `ask` line in a report (record version 4, FX-ASK1): the person's answer
/// (사람의 답). It is the line kind's, not a device origin's (`hbs_schema::Origin` has no such
/// spelling, so no device can say it).
pub const OPERATOR_ANSWER: &str = "operator_answer";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportFormat {
    Junit,
    Csv,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExportError {
    SourceMismatch,
    InputUnavailable { digest: Digest, detail: String },
    DigestMismatch { expected: Digest, actual: Digest },
    MissingTest { digest: Digest, line: u32 },
    AmbiguousId { digest: Digest, line: u32 },
    InvalidXmlCharacter(char),
}
impl std::fmt::Display for ExportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InputUnavailable { digest, detail } => {
                write!(f, "Input {}: {detail}", digest.as_str())
            }
            Self::DigestMismatch { expected, actual } => write!(
                f,
                "Input digest mismatch: expected {}, found {}",
                expected.as_str(),
                actual.as_str()
            ),
            Self::MissingTest { digest, line } => {
                write!(f, "No test at {}:{line}", digest.as_str())
            }
            Self::AmbiguousId { digest, line } => {
                write!(f, "Ambiguous test ID at {}:{line}", digest.as_str())
            }
            Self::SourceMismatch => f.write_str("Record source mismatch"),
            Self::InvalidXmlCharacter(c) => write!(f, "XML 1.0: U+{:04X}", u32::from(*c)),
        }
    }
}
impl std::error::Error for ExportError {}

struct Outcome<'a> {
    kind: &'static str,
    word: &'static str,
    reason: &'a str,
}
/// The outcome of an entered test: its verdict, and for a test an end of the run aborted its
/// reason: the kind of a person's stop (`stop`, `second_stop`; record version 2), or the
/// spelling of the end without a line of its own that cut it (`safety_requested`, …; FX-END).
fn test_outcome(test: &TestResult) -> Outcome<'static> {
    let mut outcome = verdict_outcome(test.verdict);
    if test.verdict == Verdict::Aborted {
        match (test.cut_by, test.stopped) {
            (Some(NotRunReason::Stopped) | None, Some(kind)) => outcome.reason = kind.as_str(),
            (Some(end), _) => outcome.reason = end.as_str(),
            (None, None) => {}
        }
    }
    outcome
}
/// The outcome of a selected test that did not run (record version 2): 미평가 with its
/// reason, a skipped test case like every other not-evaluated one.
fn not_run_outcome(test: &NotRunEvent) -> Outcome<'static> {
    Outcome {
        kind: "skipped",
        word: VerdictKind::NotEvaluated.as_str(),
        reason: test.reason.as_str(),
    }
}
fn verdict_outcome(verdict: Verdict) -> Outcome<'static> {
    let word = verdict.kind().as_str();
    let kind = match verdict {
        Verdict::Pass => "",
        Verdict::Fail => "failure",
        Verdict::Inconclusive(_) | Verdict::Error | Verdict::Aborted => "error",
        Verdict::NotEvaluated(_) | Verdict::Skipped(_) | Verdict::NoVerdict => "skipped",
    };
    let reason = if verdict == Verdict::NoVerdict {
        "no_verdict_line"
    } else {
        verdict.reason().unwrap_or("")
    };
    Outcome { kind, word, reason }
}
fn run_outcome(run: &RunResult) -> Option<(bool, String)> {
    let mut reasons = Vec::new();
    if !run.complete {
        reasons.push("incomplete".into());
    }
    if run.control_lost {
        reasons.push("control_lost".into());
    }
    for stop in &run.stops {
        reasons.push(stop.kind.as_str().into());
    }
    if run.refused {
        reasons.push("refused".into());
    }
    if let Some(arm) = &run.arm_refusal {
        reasons.push(format!("arm.{}", arm.state.as_str()));
    }
    for f in &run.faults {
        reasons.push(f.as_str().into());
    }
    // The end without a line of its own, once: from its `run_end` line (FX-END), else from the
    // tests it left unrun (FX-ENG4, a record written before FX-END). A person's stop, a lost
    // control side and a lost port have their own lines and are said above.
    let ends = run.ends.iter().map(|end| end.reason);
    for end in ends.chain(run.not_run.iter().map(|test| test.reason)) {
        let said = end.as_str();
        if !end.has_own_line() && !reasons.iter().any(|reason: &String| reason == said) {
            reasons.push(said.into());
        }
    }
    for e in &run.end_states {
        if e.state != EndState::Confirmed {
            reasons.push(format!(
                "{}/{}={}",
                e.role.as_str(),
                e.channel,
                e.state.as_str()
            ));
        }
    }
    if !reasons.is_empty() {
        return Some((false, reasons.join("; ")));
    }
    run.tests.is_empty().then(|| (true, "no_tests".into()))
}
struct Row<'a> {
    file: &'a str,
    title: &'a str,
    id: Option<&'a Name>,
    line: Option<u32>,
    checks: Option<u32>,
    outcome: Outcome<'a>,
    evidence: Option<Evidence>,
    /// The test's warnings (export version 3): its overran slots, in record order.
    warnings: Vec<String>,
}

/// The deciding line of a test that failed, was inconclusive or erred ([`deciding_line`]).
/// Only recorded facts: the line as written in the input copy, and the value and origin its
/// verdict line holds (a person line's answer and the person's answer as its origin).
struct Evidence {
    line: u32,
    expected: String,
    observed: Option<String>,
    origin: Option<&'static str>,
}

/// The value as the record spells it, in one text: a quantity as its number and symbol, a word
/// or a text as written, bytes in lowercase hex, an address in decimal (`hbs_record.md` 4.5).
pub(crate) fn value_text(value: &LineValue) -> String {
    match value {
        LineValue::Known(known) => match known {
            Value::Quantity(quantity) => quantity.to_string(),
            Value::Int(number) => number.to_string(),
            Value::Bool(truth) => truth.to_string(),
            Value::Text(text) | Value::Path(text) => text.clone(),
            Value::Word(word) | Value::Role(word) => word.as_str().to_owned(),
            Value::Bytes(bytes) => bytes.iter().map(|byte| format!("{byte:02x}")).collect(),
            Value::Address(address) => address.to_string(),
            Value::Unit(unit) => unit.symbol.clone(),
            // A value of a later version: its debug text, as the screens show it (FB-2).
            other => format!("{other:?}"),
        },
        LineValue::UnknownUnit(unknown) => format!("{} {}", unknown.value, unknown.symbol),
        LineValue::UnknownUnitValue { symbol } => symbol.clone(),
        // A marker stays a marker: no value stands in for it.
        LineValue::Secret(marker) => marker.as_text(),
    }
}

pub(crate) fn line_text(document: &TextDocument, line: u32) -> Option<String> {
    let index = usize::try_from(line).ok()?.checked_sub(1)?;
    let found = document.lines().get(index)?;
    document
        .text(found.content)
        .map(|text| text.trim().to_owned())
}

/// The line that decided a test, for its evidence.
enum Deciding<'a> {
    /// A verdict line.
    Line(&'a LineResult),
    /// The `operator` line without an answer that cut the test (record version 4, judgment C2).
    Cut(&'a PersonCut),
}

impl<'a> Deciding<'a> {
    fn step(&self) -> &'a StepRef {
        match *self {
            Deciding::Line(line) => &line.step,
            Deciding::Cut(cut) => &cut.step,
        }
    }
}

/// The deciding line of a test that failed, was inconclusive or erred: the first, in record
/// order, of its verdict lines and of the `operator` line that cut it, whose verdict is the
/// test's.
fn deciding_line(test: &TestResult) -> Option<Deciding<'_>> {
    if !matches!(
        test.verdict,
        Verdict::Fail | Verdict::Inconclusive(_) | Verdict::Error
    ) {
        return None;
    }
    let first = test
        .lines
        .iter()
        .position(|line| line.verdict == test.verdict);
    match &test.operator_cut {
        Some(cut)
            if cut.verdict() == test.verdict && first.is_none_or(|first| first >= cut.after) =>
        {
            Some(Deciding::Cut(cut))
        }
        _ => first
            .and_then(|first| test.lines.get(first))
            .map(Deciding::Line),
    }
}

/// The test file's identity in a report (export version 2, GEN-R-18): its recorded path made
/// the same however the caller wrote it (`/` between segments, no `.` segment, a `..` taken
/// back over the segment before it), or nothing when the path is absolute: a path of one PC
/// (it may hold a user's folder) is no identity of the test, and the digest names it instead.
pub(crate) fn portable(path: &str) -> Option<String> {
    let separators = ['/', '\\'];
    let rooted = path.starts_with(separators)
        || path
            .split(separators)
            .next()
            .is_some_and(|first| first.contains(':'));
    if rooted {
        return None;
    }
    let mut segments: Vec<&str> = Vec::new();
    for segment in path.split(separators) {
        match segment {
            "" | "." => {}
            ".." if segments.last().is_some_and(|last| *last != "..") => {
                segments.pop();
            }
            other => segments.push(other),
        }
    }
    (!segments.is_empty()).then(|| segments.join("/"))
}

/// The fact of the simulation's DUT model: `none` without one (DUT 모델 없음), else the
/// digest of the model the run used. A bench run has no such fact.
fn dut_model(header: &Header) -> Option<String> {
    (header.target == Source::Simulated).then(|| {
        header
            .sim_model
            .as_ref()
            .map_or_else(|| "none".to_owned(), |model| model.as_str().to_owned())
    })
}
fn xml_attr(raw: &str) -> Result<String, ExportError> {
    let mut out = String::with_capacity(raw.len());
    for c in raw.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\r' => out.push_str("&#13;"),
            '\n' => out.push_str("&#10;"),
            '\t' => out.push_str("&#9;"),
            '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}' => {
                out.push(c)
            }
            _ => return Err(ExportError::InvalidXmlCharacter(c)),
        }
    }
    Ok(out)
}
pub(crate) fn csv_row(out: &mut String, fields: &[&str]) {
    for (i, field) in fields.iter().enumerate() {
        if i != 0 {
            out.push(',');
        }
        if field.contains([',', '"', '\r', '\n']) {
            out.push('"');
            out.push_str(&field.replace('"', "\"\""));
            out.push('"');
        } else {
            out.push_str(field);
        }
    }
    out.push_str("\r\n");
}
fn verification(header: &Header) -> Vec<(String, &'static str)> {
    let mut facts = Vec::new();
    for role in &header.roles {
        for v in &role.verification {
            let capability = match &v.capability {
                Capability::Base => "base".to_owned(),
                Capability::Group(g) => format!("group.{}", g.as_str()),
                Capability::SafetyEof => "safety_eof".to_owned(),
            };
            facts.push((
                format!("{}.{}", role.role.as_str(), capability),
                v.level.as_str(),
            ));
        }
    }
    facts
}
/// A copy from the run's content-addressed input directory. Its loader supplies
/// the digest computed from these bytes. A missing copy fails the export.
pub struct ExportSource {
    pub digest: Digest,
    pub document: TextDocument,
}

pub(crate) fn checked(
    digest: &Digest,
    load: &mut impl FnMut(&Digest) -> Result<ExportSource, ExportError>,
) -> Result<TextDocument, ExportError> {
    let source = load(digest)?;
    if source.digest != *digest {
        return Err(ExportError::DigestMismatch {
            expected: digest.clone(),
            actual: source.digest,
        });
    }
    Ok(source.document)
}

/// The id of each test of the input copy `document` (of digest `digest`), by the 1-based line of
/// its `test` line: its `id` line's name, `None` for a test without one; a test with two `id`
/// lines is [`ExportError::AmbiguousId`]. The reading the CSV export names its tests' ids by
/// (package AIC-F fix round 2, H1: an AI operation's `get_record` gives the same ids).
fn test_ids(
    digest: &Digest,
    document: &TextDocument,
) -> Result<HashMap<u32, Option<Name>>, ExportError> {
    let parsed = parse(document);
    let mut ids = HashMap::new();
    for node in &parsed.nodes {
        if !matches!(node.kind, NodeKind::Test(_)) {
            continue;
        }
        let Some(line) = document
            .line(node.line)
            .and_then(|line| u32::try_from(line.number).ok())
        else {
            continue;
        };
        let mut declared = node.children.iter().filter_map(|child| match &child.kind {
            NodeKind::Id(name) => Some(&name.value),
            _ => None,
        });
        let id = declared.next().cloned();
        if declared.next().is_some() {
            return Err(ExportError::AmbiguousId {
                digest: digest.clone(),
                line,
            });
        }
        ids.insert(line, id);
    }
    Ok(ids)
}

/// [`test_ids`] of the input `digest` of a run whose header is `header`, for a report. The script's
/// grammar does not read a Python or CSV test (ADR 0076), so the ending of its recorded path
/// says how it is read: a Python test is the `def` line of its function, whose name is its id;
/// a CSV test is the line of its first row and has no id.
pub fn input_test_ids(
    header: &Header,
    digest: &Digest,
    document: &TextDocument,
) -> Result<HashMap<u32, Option<Name>>, ExportError> {
    let Some(ending) = live_ending(header, digest) else {
        return test_ids(digest, document);
    };
    let mut ids = HashMap::new();
    for line in document.lines() {
        let Ok(number) = u32::try_from(line.number) else {
            continue;
        };
        let text = document.text(line.content).unwrap_or_default();
        let function = text
            .strip_prefix("def ")
            .and_then(|rest| rest.split(['(', ' ', '[']).find(|name| !name.is_empty()));
        match (ending, function) {
            (LiveEnding::Csv, _) => {
                ids.insert(number, None);
            }
            (LiveEnding::Python, Some(name)) => {
                ids.insert(number, Name::new(name));
            }
            (LiveEnding::Python, None) => {}
        }
    }
    Ok(ids)
}

/// The file of a test whose lines are asked for as it runs (ADR 0076).
#[derive(Clone, Copy)]
pub(crate) enum LiveEnding {
    Python,
    Csv,
}

pub(crate) fn live_ending(header: &Header, digest: &Digest) -> Option<LiveEnding> {
    let input = header.inputs.iter().find(|input| input.input == *digest)?;
    let ending = input.path.rsplit_once('.')?.1;
    if ending.eq_ignore_ascii_case("py") {
        Some(LiveEnding::Python)
    } else if ending.eq_ignore_ascii_case("csv") {
        Some(LiveEnding::Csv)
    } else {
        None
    }
}

/// The name of each input of the header in a report: its portable path, or `None` when the
/// path is absolute or two different paths name the same digest (the digest names it then).
pub(crate) fn file_names(header: &Header) -> HashMap<&Digest, Option<String>> {
    let mut files: HashMap<&Digest, Option<String>> = HashMap::new();
    for input in &header.inputs {
        let path = portable(&input.path);
        files
            .entry(&input.input)
            .and_modify(|old| {
                if *old != path {
                    *old = None;
                }
            })
            .or_insert(path);
    }
    files
}

/// Project only recorded facts. Machine report bytes have a fixed language in both CLI modes.
pub fn export(
    header: &Header,
    run: &RunResult,
    format: ExportFormat,
    mut load: impl FnMut(&Digest) -> Result<ExportSource, ExportError>,
) -> Result<String, ExportError> {
    if header.target != run.source {
        return Err(ExportError::SourceMismatch);
    }
    let files = file_names(header);
    let mut documents: HashMap<&Digest, TextDocument> = HashMap::new();
    let mut inputs = HashMap::new();
    let steps = run
        .tests
        .iter()
        .map(|test| &test.step)
        .chain(run.not_run.iter().map(|test| &test.step));
    for step in steps {
        if let std::collections::hash_map::Entry::Vacant(entry) = inputs.entry(&step.input) {
            let document = checked(&step.input, &mut load)?;
            entry.insert(input_test_ids(header, &step.input, &document)?);
            documents.insert(&step.input, document);
        }
    }
    let mut evidence = Vec::with_capacity(run.tests.len());
    for test in &run.tests {
        let Some(deciding) = deciding_line(test) else {
            evidence.push(None);
            continue;
        };
        let step = deciding.step();
        // FX-MEAS2: a file the header does not list as an input (a pack's group file: the header
        // names the pack, not its files) has no copy in the run, so its line has no text here and
        // nothing is loaded for it. A listed file's copy is read, and missing it fails as before.
        let expected = if files.contains_key(&step.input) {
            if !documents.contains_key(&step.input) {
                let document = checked(&step.input, &mut load)?;
                documents.insert(&step.input, document);
            }
            documents
                .get(&step.input)
                .and_then(|document| line_text(document, step.line))
                .ok_or_else(|| ExportError::MissingTest {
                    digest: step.input.clone(),
                    line: step.line,
                })?
        } else {
            String::new()
        };
        // A person line (record version 4): what was observed is the answer its line holds,
        // and the source is the person's answer, from the line's kind (FX-ASK1): an `ask`'s, and
        // the `operator` that cut the test (judgment C2).
        let (observed, origin) = match deciding {
            Deciding::Line(line) => {
                let kept = line.evidence.as_deref();
                (
                    kept.and_then(|kept| kept.value.as_ref())
                        .map(value_text)
                        .or_else(|| {
                            kept.and_then(|kept| kept.answer)
                                .map(|a| a.as_str().to_owned())
                        }),
                    kept.and_then(|kept| kept.origin)
                        .map(|origin| origin.as_str())
                        .or_else(|| kept.and_then(|kept| kept.answer).map(|_| OPERATOR_ANSWER)),
                )
            }
            Deciding::Cut(cut) => (Some(cut.answer.as_str().to_owned()), Some(OPERATOR_ANSWER)),
        };
        evidence.push(Some(Evidence {
            line: step.line,
            expected,
            observed,
            origin,
        }));
    }
    let issues = run_outcome(run);
    let mut rows: Vec<_> = run
        .tests
        .iter()
        .zip(evidence)
        .map(|(t, evidence)| {
            let id = inputs
                .get(&t.step.input)
                .and_then(|index| index.get(&t.step.line))
                .ok_or_else(|| ExportError::MissingTest {
                    digest: t.step.input.clone(),
                    line: t.step.line,
                })?;
            Ok(Row {
                id: id.as_ref(),
                file: files
                    .get(&t.step.input)
                    .and_then(|path| path.as_deref())
                    .unwrap_or(t.step.input.as_str()),
                title: &t.title,
                line: Some(t.step.line),
                checks: Some(t.checks),
                outcome: test_outcome(t),
                evidence,
                warnings: t
                    .slot_overruns
                    .iter()
                    .map(|(step, overrun)| slot_warning(step, overrun))
                    .collect(),
            })
        })
        .collect::<Result<_, ExportError>>()?;
    // The selected tests the run's end left unrun follow the entered ones, in record order: no
    // judging line of theirs ran, so they count no check.
    for t in &run.not_run {
        let id = inputs
            .get(&t.step.input)
            .and_then(|index| index.get(&t.step.line))
            .ok_or_else(|| ExportError::MissingTest {
                digest: t.step.input.clone(),
                line: t.step.line,
            })?;
        rows.push(Row {
            id: id.as_ref(),
            file: files
                .get(&t.step.input)
                .and_then(|path| path.as_deref())
                .unwrap_or(t.step.input.as_str()),
            title: &t.title,
            line: Some(t.step.line),
            checks: Some(0),
            outcome: not_run_outcome(t),
            evidence: None,
            warnings: Vec::new(),
        });
    }
    // The run's warnings (round 3 of package SLOT-N2): the overran slots of a run suite's and
    // of each file's setup and teardown, the suite's first. In CSV they are the `[run]` row's,
    // a row of its own when the run has no issue; in JUnit they are properties of the suite.
    let run_warnings: Vec<String> = run
        .suite_scope
        .iter()
        .chain(run.files.iter())
        .flat_map(|file| file.slot_overruns.iter())
        .map(|(step, overrun)| slot_warning(step, overrun))
        .collect();
    let csv_warnings = || match format {
        ExportFormat::Csv => run_warnings.clone(),
        ExportFormat::Junit => Vec::new(),
    };
    if let Some((empty, reason)) = &issues {
        rows.push(Row {
            file: "",
            title: "[run]",
            id: None,
            line: None,
            checks: None,
            evidence: None,
            warnings: csv_warnings(),
            outcome: if *empty {
                Outcome {
                    kind: "skipped",
                    word: "skipped",
                    reason,
                }
            } else {
                Outcome {
                    kind: "error",
                    word: "error",
                    reason,
                }
            },
        });
    } else if format == ExportFormat::Csv && !run_warnings.is_empty() {
        rows.push(Row {
            file: "",
            title: "[run]",
            id: None,
            line: None,
            checks: None,
            evidence: None,
            warnings: csv_warnings(),
            outcome: Outcome {
                kind: "",
                word: "",
                reason: "",
            },
        });
    }
    match format {
        ExportFormat::Junit => junit(header, run.rehearsal, &rows, &run_warnings),
        ExportFormat::Csv => Ok(csv(header, run.rehearsal, &rows)),
    }
}
fn junit(
    header: &Header,
    rehearsal: bool,
    rows: &[Row<'_>],
    run_warnings: &[String],
) -> Result<String, ExportError> {
    let count = |kind| rows.iter().filter(|r| r.outcome.kind == kind).count();
    let mut out = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<testsuite name=\"hbs [{}]{}\" tests=\"{}\" failures=\"{}\" errors=\"{}\" skipped=\"{}\">\n  <properties>\n",
        header.target.as_str(),
        if rehearsal { " [rehearsal]" } else { "" },
        rows.len(),
        count("failure"),
        count("error"),
        count("skipped")
    );
    let mut property = |name: &str, value: &str| -> Result<(), ExportError> {
        out.push_str(&format!(
            "    <property name=\"{}\" value=\"{}\"/>\n",
            xml_attr(name)?,
            xml_attr(value)?
        ));
        Ok(())
    };
    property("export_version", &EXPORT_VERSION.to_string())?;
    property("run", &header.run)?;
    property("clock", header.clock.as_str())?;
    property("dut", header.dut.name.as_str())?;
    property("dut_digest", header.dut.input.as_str())?;
    if let Some(model) = dut_model(header) {
        property("dut_model", &model)?;
    }
    // A suite run's record (record version 5, ADR 0058): the suite's name and its file's digest.
    if let Some(suite) = &header.suite {
        property("suite", suite.name.as_str())?;
        property("suite_digest", suite.input.as_str())?;
    }
    for (key, level) in verification(header) {
        property(&format!("verification.{key}"), level)?;
    }
    for warning in run_warnings {
        property("warning", warning)?;
    }
    out.push_str("  </properties>\n");
    for r in rows {
        if let Some(id) = r.id {
            out.push_str(&format!(
                "  <testcase classname=\"hbs.id\" name=\"{}\" file=\"{}\" title=\"{}\"",
                xml_attr(id.as_str())?,
                xml_attr(r.file)?,
                xml_attr(r.title)?
            ));
        } else {
            let file = if r.line.is_some() { r.file } else { "hbs.run" };
            out.push_str(&format!(
                "  <testcase classname=\"{}\" name=\"{}\"",
                xml_attr(file)?,
                xml_attr(r.title)?
            ));
        }
        if let (Some(line), Some(checks)) = (r.line, r.checks) {
            out.push_str(&format!(" line=\"{line}\" checks=\"{checks}\""));
        }
        if r.outcome.kind.is_empty() && r.warnings.is_empty() {
            out.push_str("/>\n");
            continue;
        }
        out.push_str(">\n");
        // Export version 3: the warnings of the test first, each a property.
        if !r.warnings.is_empty() {
            out.push_str("    <properties>\n");
            for warning in &r.warnings {
                out.push_str(&format!(
                    "      <property name=\"warning\" value=\"{}\"/>\n",
                    xml_attr(warning)?
                ));
            }
            out.push_str("    </properties>\n");
        }
        if r.outcome.kind.is_empty() {
            out.push_str("  </testcase>\n");
        } else {
            out.push_str(&format!(
                "    <{} type=\"{}\"",
                r.outcome.kind, r.outcome.word
            ));
            if !r.outcome.reason.is_empty() {
                out.push_str(&format!(" message=\"{}\"", xml_attr(r.outcome.reason)?));
            }
            if let Some(evidence) = &r.evidence {
                out.push_str(&format!(
                    " evidence_line=\"{}\" expected=\"{}\"",
                    evidence.line,
                    xml_attr(&evidence.expected)?
                ));
                if let Some(observed) = &evidence.observed {
                    out.push_str(&format!(" observed=\"{}\"", xml_attr(observed)?));
                }
                if let Some(origin) = evidence.origin {
                    out.push_str(&format!(" origin=\"{origin}\""));
                }
            }
            out.push_str("/>\n  </testcase>\n");
        }
    }
    out.push_str("</testsuite>\n");
    Ok(out)
}
fn csv(header: &Header, rehearsal: bool, rows: &[Row<'_>]) -> String {
    const HEADER: &str = "export_version,kind,source,rehearsal,file,line,id,title,verdict,reason,checks,verification,dut,dut_digest,dut_model,evidence_line,expected,observed,origin,warnings\r\n";
    let mut out = String::from(HEADER);
    let levels = verification(header)
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("; ");
    let version = EXPORT_VERSION.to_string();
    let model = dut_model(header).unwrap_or_default();
    for r in rows {
        let test = r.line.is_some();
        let evidence_line = r
            .evidence
            .as_ref()
            .map(|e| e.line.to_string())
            .unwrap_or_default();
        let warnings = r.warnings.join(";");
        csv_row(
            &mut out,
            &[
                &version,
                if test { "test" } else { "run" },
                header.target.as_str(),
                if rehearsal { "true" } else { "false" },
                r.file,
                &r.line.map(|n| n.to_string()).unwrap_or_default(),
                r.id.map_or("", Name::as_str),
                if test { r.title } else { "" },
                r.outcome.word,
                r.outcome.reason,
                &r.checks.map(|n| n.to_string()).unwrap_or_default(),
                &levels,
                header.dut.name.as_str(),
                header.dut.input.as_str(),
                &model,
                &evidence_line,
                r.evidence.as_ref().map_or("", |e| e.expected.as_str()),
                r.evidence
                    .as_ref()
                    .and_then(|e| e.observed.as_deref())
                    .unwrap_or(""),
                r.evidence.as_ref().and_then(|e| e.origin).unwrap_or(""),
                &warnings,
            ],
        );
    }
    out
}
