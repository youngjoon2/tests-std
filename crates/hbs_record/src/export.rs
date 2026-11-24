//! Report projections of a folded run, contract 19.
use crate::{Capability, EndState, Header, RunResult};
use hbs_schema::{Digest, Name, Verdict};
use hbs_script::{NodeKind, parse};
use hbs_text::TextDocument;
use std::collections::HashMap;

pub const EXPORT_VERSION: u32 = 1;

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
    if run.refused {
        reasons.push("refused".into());
    }
    if let Some(arm) = &run.arm_refusal {
        reasons.push(format!("arm.{}", arm.state.as_str()));
    }
    for f in &run.faults {
        reasons.push(f.as_str().into());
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
fn csv_row(out: &mut String, fields: &[&str]) {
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

fn test_ids(
    digest: &Digest,
    load: &mut impl FnMut(&Digest) -> Result<ExportSource, ExportError>,
) -> Result<HashMap<u32, Option<Name>>, ExportError> {
    let source = load(digest)?;
    if source.digest != *digest {
        return Err(ExportError::DigestMismatch {
            expected: digest.clone(),
            actual: source.digest,
        });
    }
    let parsed = parse(&source.document);
    let mut ids = HashMap::new();
    for node in &parsed.nodes {
        if !matches!(node.kind, NodeKind::Test(_)) {
            continue;
        }
        let Some(line) = source
            .document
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
    let mut files: HashMap<&Digest, Option<&str>> = HashMap::new();
    for input in &header.inputs {
        let path = Some(input.path.as_str());
        files
            .entry(&input.input)
            .and_modify(|old| {
                if *old != path {
                    *old = None;
                }
            })
            .or_insert(path);
    }
    let mut inputs = HashMap::new();
    for test in &run.tests {
        if let std::collections::hash_map::Entry::Vacant(entry) = inputs.entry(&test.step.input) {
            entry.insert(test_ids(&test.step.input, &mut load)?);
        }
    }
    let issues = run_outcome(run);
    let mut rows: Vec<_> = run
        .tests
        .iter()
        .map(|t| {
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
                    .copied()
                    .flatten()
                    .unwrap_or(t.step.input.as_str()),
                title: &t.title,
                line: Some(t.step.line),
                checks: Some(t.checks),
                outcome: verdict_outcome(t.verdict),
            })
        })
        .collect::<Result<_, ExportError>>()?;
    if let Some((empty, reason)) = &issues {
        rows.push(Row {
            file: "",
            title: "[run]",
            id: None,
            line: None,
            checks: None,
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
    }
    match format {
        ExportFormat::Junit => junit(header, run.rehearsal, &rows),
        ExportFormat::Csv => Ok(csv(header, run.rehearsal, &rows)),
    }
}
fn junit(header: &Header, rehearsal: bool, rows: &[Row<'_>]) -> Result<String, ExportError> {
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
    for (key, level) in verification(header) {
        property(&format!("verification.{key}"), level)?;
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
        if r.outcome.kind.is_empty() {
            out.push_str("/>\n");
        } else {
            out.push_str(&format!(
                ">\n    <{} type=\"{}\"",
                r.outcome.kind, r.outcome.word
            ));
            if !r.outcome.reason.is_empty() {
                out.push_str(&format!(" message=\"{}\"", xml_attr(r.outcome.reason)?));
            }
            out.push_str("/>\n  </testcase>\n");
        }
    }
    out.push_str("</testsuite>\n");
    Ok(out)
}
fn csv(header: &Header, rehearsal: bool, rows: &[Row<'_>]) -> String {
    const HEADER: &str = "export_version,kind,source,rehearsal,file,line,id,title,verdict,reason,checks,verification\r\n";
    let mut out = String::from(HEADER);
    let levels = verification(header)
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("; ");
    let version = EXPORT_VERSION.to_string();
    for r in rows {
        let test = r.line.is_some();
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
            ],
        );
    }
    out
}
