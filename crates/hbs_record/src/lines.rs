//! The line report of a record (FX-MEAS, judgment 99, GEN-R-17; `hbs_record.md`, 「줄 단위
//! 내보내기」): one CSV row for each judging line (`verdict`) and each measurement line (`let`)
//! of the record, in record order, with what that line recorded: its value and unit, its
//! origin, its sample count, its clock and evidence interval, and the bounds its condition
//! writes in the run's copy of the input. Nothing is taken from a plan or a profile: a value the
//! record does not hold is an empty cell, never 0 or a default.
use std::collections::HashMap;
use std::collections::hash_map::Entry;

use hbs_schema::{Digest, Name, ScopeSeg, StepRef, Value};
use hbs_script::{Condition, ConditionTest, NodeKind, Reference, ValueExpr, parse};
use hbs_text::{LineId, TextDocument};

use crate::export::{
    checked, csv_row, file_names, input_test_ids, line_text, live_ending, value_text,
};
use crate::{
    Event, EventBody, ExportError, ExportSource, Header, LetEvent, LineValue, RunResult, ScopeKind,
    VerdictEvent,
};

/// The line report's version: its columns and their spelling (`hbs_record.md`). Version 2
/// (contract change SLOT-C, package SLOT-N2, ADR 0067; `hbs_record.md`, "기록 판 6") adds the
/// column `notes` (a verdict line's notes joined by `;`) and a row for each `slot` line.
pub const LINE_EXPORT_VERSION: u32 = 2;

/// The judging and measurement lines of a record, each with the test or the file scope it
/// stands in, gathered line by line in record order. A reader that folds a record line by line
/// (`RecordFold`) hands each line to [`RecordLines::push`] as well; the record itself is not
/// kept, only these lines.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecordLines {
    owners: Vec<Owner>,
    open: Option<usize>,
    lines: Vec<Gathered>,
    /// The `ask` line just taken (record version 4): the verdict line of mode `ask` after it
    /// is reported with its answer and time.
    asked: Option<crate::PersonEvent>,
}

/// The test or the file scope a line stands in.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Owner {
    /// The `enter` of a test: the step of its `test` line and its title.
    Test {
        step: StepRef,
        title: Option<String>,
    },
    /// The `enter` of a file's setup or teardown: the test file.
    File { input: Digest },
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Gathered {
    n: u64,
    owner: Option<usize>,
    line: Body,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Body {
    Verdict(VerdictEvent),
    Let(LetEvent),
    /// A judged `ask` (record version 4): its verdict line and its `ask` line.
    Ask(VerdictEvent, crate::PersonEvent),
    /// A step's slot (record version 6, line report version 2).
    Slot(crate::version6::SlotEvent),
}

impl RecordLines {
    pub fn new() -> RecordLines {
        RecordLines::default()
    }

    /// Takes the next line of the record. A test's `enter` opens the scope the lines after it
    /// stand in and its `leave` closes it, as a file's setup and teardown do; a `verdict` and a
    /// `let` line are kept with the scope open at it; every other line is passed over.
    pub fn push(&mut self, event: &Event) {
        let asked = self.asked.take();
        match &event.body {
            EventBody::Ask(line) => self.asked = Some(line.clone()),
            EventBody::Verdict(verdict) if verdict.mode == crate::Mode::Ask && asked.is_some() => {
                if let Some(line) = asked {
                    self.lines.push(Gathered {
                        n: event.n,
                        owner: self.open,
                        line: Body::Ask(verdict.clone(), line),
                    });
                }
            }
            EventBody::Enter(enter) => {
                let owner = match enter.scope {
                    ScopeKind::Test => Owner::Test {
                        step: enter.step.clone(),
                        title: enter.title.clone(),
                    },
                    ScopeKind::FileSetup | ScopeKind::FileTeardown => Owner::File {
                        input: enter.step.input.clone(),
                    },
                    _ => return,
                };
                let index = self.owners.len();
                self.owners.push(owner);
                self.open = Some(index);
            }
            EventBody::Leave(leave)
                if matches!(
                    leave.scope,
                    ScopeKind::Test | ScopeKind::FileSetup | ScopeKind::FileTeardown
                ) =>
            {
                self.open = None;
            }
            EventBody::Verdict(verdict) => self.lines.push(Gathered {
                n: event.n,
                owner: self.open,
                line: Body::Verdict(verdict.clone()),
            }),
            EventBody::Let(line) => self.lines.push(Gathered {
                n: event.n,
                owner: self.open,
                line: Body::Let(line.clone()),
            }),
            EventBody::Slot(line) => self.lines.push(Gathered {
                n: event.n,
                owner: self.open,
                line: Body::Slot(line.clone()),
            }),
            _ => {}
        }
    }
}

/// The run's copy of one input: its text, the ids of its tests (read for a test file only) and
/// the condition of each line that has one.
struct InputCopy {
    document: TextDocument,
    ids: Option<HashMap<u32, Option<Name>>>,
    conditions: HashMap<u32, Condition>,
}

/// The conditions of a script, by the 1-based physical line that writes them: the judging lines
/// (`expect`, `always`, `never`), `watch` and `wait until`. Walked with a list, not recursion.
fn conditions(document: &TextDocument) -> HashMap<u32, Condition> {
    let numbers: HashMap<LineId, usize> = document
        .lines()
        .iter()
        .map(|line| (line.id, line.number))
        .collect();
    let script = parse(document);
    let mut found = HashMap::new();
    let mut open: Vec<&hbs_script::Node> = script.nodes.iter().rev().collect();
    while let Some(node) = open.pop() {
        let condition = match &node.kind {
            NodeKind::Expect(judge) | NodeKind::Always(judge) | NodeKind::Never(judge) => {
                Some(&judge.condition)
            }
            NodeKind::Watch { condition, .. } | NodeKind::WaitUntil { condition, .. } => {
                Some(condition)
            }
            _ => None,
        };
        if let Some(condition) = condition
            && let Some(number) = numbers
                .get(&node.line)
                .and_then(|number| u32::try_from(*number).ok())
        {
            found.insert(number, condition.clone());
        }
        open.extend(node.children.iter().rev());
    }
    found
}

/// One end of a condition as written: its number and unit, or the reference it names.
#[derive(Default)]
struct Bound {
    value: String,
    unit: String,
    from: String,
}

fn bound(written: &ValueExpr) -> Bound {
    let value = |value: String| Bound {
        value,
        ..Bound::default()
    };
    match written {
        ValueExpr::Quantity { number, unit } => Bound {
            value: number.to_string(),
            unit: unit.value.clone(),
            from: String::new(),
        },
        ValueExpr::Number(number) => value(number.to_string()),
        ValueExpr::Integer { value: number, .. } => value(number.to_string()),
        ValueExpr::Word(word) => value(word.as_str().to_owned()),
        ValueExpr::Text(text) | ValueExpr::Raw(text) => value(text.clone()),
        ValueExpr::Bytes(bytes) => value(bytes.iter().map(|byte| format!("{byte:02x}")).collect()),
        // A value of the DUT profile: its path, as the limit notes of a record write it
        // (`rail.vbat.max`); the value is the profile's, which the record does not hold.
        ValueExpr::Reference(Reference::Dut { path }) => Bound {
            from: path.iter().map(Name::as_str).collect::<Vec<_>>().join("."),
            ..Bound::default()
        },
        // A name of the file: its value is the run's, which the line does not hold.
        ValueExpr::Reference(Reference::Name { name, field }) => Bound {
            from: match field {
                Some(field) => format!("${}.{}", name.as_str(), field.as_str()),
                None => format!("${}", name.as_str()),
            },
            ..Bound::default()
        },
        // A secret reference (ADR 0062): its name, never a value; the record holds no secret.
        ValueExpr::Reference(Reference::Secret { name }) => Bound {
            from: format!("$secret.{}", name.as_str()),
            ..Bound::default()
        },
        // A tolerance is no end as written; a later kind of value has none this version knows.
        _ => Bound::default(),
    }
}

/// The comparison of a condition as written, and its lower and upper end: `in L .. H` writes
/// both, `>=` and `>` the lower, `<=` and `<` the upper. `==` and `!=` (with or without a
/// tolerance), `contains` and `matches` write no end; an event that happens writes no
/// comparison.
fn comparison(condition: &Condition) -> (&'static str, Bound, Bound) {
    match &condition.test {
        ConditionTest::InRange { low, high } => ("in", bound(&low.value), bound(&high.value)),
        ConditionTest::Compare { op, value } => {
            let written = bound(&value.value);
            match op.value {
                hbs_script::CompareOp::Ge | hbs_script::CompareOp::Gt => {
                    (op.value.as_str(), written, Bound::default())
                }
                hbs_script::CompareOp::Le | hbs_script::CompareOp::Lt => {
                    (op.value.as_str(), Bound::default(), written)
                }
                hbs_script::CompareOp::Eq | hbs_script::CompareOp::Ne => {
                    (op.value.as_str(), Bound::default(), Bound::default())
                }
            }
        }
        ConditionTest::Contains(_) => ("contains", Bound::default(), Bound::default()),
        ConditionTest::Matches(_) => ("matches", Bound::default(), Bound::default()),
        _ => ("", Bound::default(), Bound::default()),
    }
}

/// The value of a line split for a report: a quantity's number and unit symbol (also one this
/// version does not know, as written), every other value as one text without a unit.
fn value_and_unit(value: &LineValue) -> (String, String) {
    match value {
        LineValue::Known(Value::Quantity(quantity)) => {
            (quantity.value.to_string(), quantity.unit.symbol.clone())
        }
        LineValue::UnknownUnit(unknown) => (unknown.value.to_string(), unknown.symbol.clone()),
        other => (value_text(other), String::new()),
    }
}

/// The part of its test or file scope a line stands in, read from its step path.
fn part(step: &StepRef) -> &'static str {
    step.path
        .iter()
        .find_map(|segment| match segment {
            ScopeSeg::Setup => Some("setup"),
            ScopeSeg::Teardown => Some("teardown"),
            _ => None,
        })
        .unwrap_or("body")
}

/// The run's copy of `digest`, read once and checked against its digest.
fn copy_of<'c>(
    header: &Header,
    copies: &'c mut HashMap<Digest, InputCopy>,
    digest: &Digest,
    load: &mut impl FnMut(&Digest) -> Result<ExportSource, ExportError>,
) -> Result<&'c mut InputCopy, ExportError> {
    match copies.entry(digest.clone()) {
        Entry::Occupied(read) => Ok(read.into_mut()),
        Entry::Vacant(place) => {
            let document = checked(digest, load)?;
            // The lines of a Python or CSV test hold no condition of the script's grammar.
            let conditions = match live_ending(header, digest) {
                Some(_) => HashMap::new(),
                None => conditions(&document),
            };
            Ok(place.insert(InputCopy {
                document,
                ids: None,
                conditions,
            }))
        }
    }
}

/// The columns of the line report, version 2.
const HEADER: &str = "export_version,source,rehearsal,dut,file,test_line,id,title,n,kind,part,line_file,line,text,mode,name,verdict,reason,value,unit,origin,samples,op,min,min_unit,min_from,max,max_unit,max_from,clock,from_ns,to_ns,notes\r\n";

/// The line report of a record: the CSV of [`LINE_EXPORT_VERSION`] over the lines `lines`
/// gathered from the record whose header is `header` and whose fold is `run`. `load` gives the
/// run's copy of an input by its digest, as for [`crate::export`]: each copy is checked against
/// its digest, and a missing or different copy, a test line or a judging line the copy does not
/// hold, and a test with two ids fail the report with their cause, as they fail that one. Only
/// the files the header lists as inputs have a copy: a line of another file (a pack's group
/// file) is reported with the file's digest, no text and no bound, and nothing is loaded for
/// it.
///
/// UTF-8 without a byte order mark, CRLF, a header row, then one row per gathered line in
/// record order; a cell with a comma, a quote, a CR or an LF is quoted with its quotes doubled.
/// The language of the caller changes no byte.
pub fn export_lines(
    header: &Header,
    run: &RunResult,
    lines: &RecordLines,
    mut load: impl FnMut(&Digest) -> Result<ExportSource, ExportError>,
) -> Result<String, ExportError> {
    if header.target != run.source {
        return Err(ExportError::SourceMismatch);
    }
    let files = file_names(header);
    let name_of = |digest: &Digest| -> String {
        files
            .get(digest)
            .and_then(|path| path.clone())
            .unwrap_or_else(|| digest.as_str().to_owned())
    };
    let mut copies: HashMap<Digest, InputCopy> = HashMap::new();
    let mut out = String::from(HEADER);
    let version = LINE_EXPORT_VERSION.to_string();
    let rehearsal = if run.rehearsal { "true" } else { "false" };
    for gathered in &lines.lines {
        // The test or the file scope.
        let (file, test_line, id, title) = match gathered.owner.and_then(|at| lines.owners.get(at))
        {
            Some(Owner::Test { step, title }) => {
                let copy = copy_of(header, &mut copies, &step.input, &mut load)?;
                if copy.ids.is_none() {
                    copy.ids = Some(input_test_ids(header, &step.input, &copy.document)?);
                }
                let id = copy
                    .ids
                    .as_ref()
                    .and_then(|ids| ids.get(&step.line))
                    .ok_or_else(|| ExportError::MissingTest {
                        digest: step.input.clone(),
                        line: step.line,
                    })?;
                (
                    name_of(&step.input),
                    step.line.to_string(),
                    id.as_ref().map_or("", Name::as_str).to_owned(),
                    title.clone().unwrap_or_default(),
                )
            }
            Some(Owner::File { input }) => {
                (name_of(input), String::new(), String::new(), String::new())
            }
            None => (String::new(), String::new(), String::new(), String::new()),
        };
        // The line as the run's copy writes it. A file the header lists as an input has its
        // copy in the run; a file it does not list (a pack's group file: the header names the
        // pack, not its files) has none, so its line has no text and no bound here.
        let step = match &gathered.line {
            Body::Verdict(verdict) => verdict
                .unrun
                .as_ref()
                .map_or(&verdict.step, |unrun| &unrun.planned_step),
            Body::Let(line) => &line.step,
            Body::Ask(_, line) => &line.step,
            Body::Slot(line) => &line.step,
        };
        let (text, ends) = if files.contains_key(&step.input) {
            let copy = copy_of(header, &mut copies, &step.input, &mut load)?;
            let text =
                line_text(&copy.document, step.line).ok_or_else(|| ExportError::MissingTest {
                    digest: step.input.clone(),
                    line: step.line,
                })?;
            (text, copy.conditions.get(&step.line).map(comparison))
        } else {
            (String::new(), None)
        };
        let no_bound = || ("", Bound::default(), Bound::default());
        let measured = |value: Option<&LineValue>| value.map(value_and_unit).unwrap_or_default();
        let notes = match &gathered.line {
            Body::Verdict(line) | Body::Ask(line, _) => line
                .notes
                .iter()
                .map(|note| note.as_str())
                .collect::<Vec<_>>()
                .join(";"),
            Body::Slot(line) if line.overrun.is_some() => {
                crate::VerdictNote::SlotOverrun.as_str().to_owned()
            }
            Body::Let(_) | Body::Slot(_) => String::new(),
        };
        let (
            kind,
            mode,
            name,
            verdict,
            reason,
            (value, unit),
            origin,
            samples,
            written,
            evidence,
            clock,
        ) = match &gathered.line {
            Body::Verdict(line) => (
                "verdict",
                line.mode.as_str(),
                "",
                line.verdict.kind().as_str(),
                line.verdict.reason().unwrap_or(""),
                measured(line.value.as_ref()),
                line.origin.map_or("", |origin| origin.as_str()),
                line.samples.to_string(),
                ends.unwrap_or_else(no_bound),
                line.evidence,
                line.clock,
            ),
            Body::Let(line) => (
                "measurement",
                "",
                line.name.as_str(),
                "",
                "",
                measured(Some(&line.value)),
                line.origin.map_or("", |origin| origin.as_str()),
                String::new(),
                no_bound(),
                line.evidence,
                line.clock,
            ),
            // A judged `ask` (record version 4, FX-ASK1): the answer of its `ask` line is
            // its value, the person's answer its origin, and the time from the asking to the
            // answer its interval, on the clock of the `ask` line.
            Body::Ask(line, asked) => (
                "verdict",
                line.mode.as_str(),
                "",
                line.verdict.kind().as_str(),
                line.verdict.reason().unwrap_or(""),
                (asked.answer.as_str().to_owned(), String::new()),
                crate::OPERATOR_ANSWER,
                line.samples.to_string(),
                no_bound(),
                Some(hbs_schema::TimeInterval {
                    earliest: Some(asked.t.start),
                    latest: asked.t.end,
                }),
                Some(asked.clock),
            ),
            // A step's slot (line report version 2): its nominal interval, and for an overran
            // slot what was late as the reason and the overrun in ns as the value.
            Body::Slot(line) => (
                "slot",
                "",
                "",
                "",
                line.overrun
                    .as_ref()
                    .map_or("", |overrun| overrun.cause.as_str()),
                line.overrun
                    .as_ref()
                    .map_or_else(Default::default, |overrun| {
                        (overrun.by.to_string(), "ns".to_owned())
                    }),
                "",
                String::new(),
                no_bound(),
                Some(hbs_schema::TimeInterval {
                    earliest: Some(line.nominal.start),
                    latest: line.nominal.end,
                }),
                Some(line.clock),
            ),
        };
        let (op, low, high) = written;
        let from = evidence
            .and_then(|interval| interval.earliest)
            .map(|at| at.0.to_string())
            .unwrap_or_default();
        let to = evidence
            .map(|interval| interval.latest.0.to_string())
            .unwrap_or_default();
        csv_row(
            &mut out,
            &[
                &version,
                header.target.as_str(),
                rehearsal,
                header.dut.name.as_str(),
                &file,
                &test_line,
                &id,
                &title,
                &gathered.n.to_string(),
                kind,
                part(step),
                &name_of(&step.input),
                &step.line.to_string(),
                &text,
                mode,
                name,
                verdict,
                reason,
                &value,
                &unit,
                origin,
                &samples,
                op,
                &low.value,
                &low.unit,
                &low.from,
                &high.value,
                &high.unit,
                &high.from,
                clock.map_or("", |clock| clock.as_str()),
                &from,
                &to,
                &notes,
            ],
        );
    }
    Ok(out)
}

/// What a report of a record is (FX-MEAS2): a report of export version 3 in `format`
/// ([`crate::export`]), or the line report ([`export_lines`]). The command line's `--format`
/// (`junit`, `csv`, `csv-lines`) and the results screen's export name one each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportKind {
    Report(crate::ExportFormat),
    Lines,
}

impl From<crate::ExportFormat> for ExportKind {
    fn from(format: crate::ExportFormat) -> ExportKind {
        ExportKind::Report(format)
    }
}

/// The report `kind` of a record (FX-MEAS2): [`crate::export`] over its header and fold, or
/// [`export_lines`] over the lines gathered from it as well, with the run's copies from `load`.
/// The command line (`hbs export`) and the results screen both make their bytes here, so a record
/// exported from either is the same bytes.
pub fn export_report(
    header: &Header,
    run: &RunResult,
    lines: &RecordLines,
    kind: ExportKind,
    load: impl FnMut(&Digest) -> Result<ExportSource, ExportError>,
) -> Result<String, ExportError> {
    match kind {
        ExportKind::Report(format) => crate::export(header, run, format, load),
        ExportKind::Lines => export_lines(header, run, lines, load),
    }
}

#[cfg(test)]
mod tests {
    use super::bound;
    use hbs_script::{Reference, ValueExpr};

    /// A secret reference of a condition is written by its name and holds no value (ADR 0062,
    /// package P3-N1): catches a secret written as an empty end, which would read as a value the
    /// record lost, and a record that would hold the value.
    #[test]
    fn a_secret_is_written_by_its_name_only() {
        let Some(key) = hbs_schema::Name::new("diag_key") else {
            panic!("`diag_key` is a name");
        };
        let written = bound(&ValueExpr::Reference(Reference::Secret { name: key }));
        assert_eq!(written.from, "$secret.diag_key");
        assert_eq!((written.value.as_str(), written.unit.as_str()), ("", ""));
    }
}
