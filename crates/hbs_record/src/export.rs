//! Report projections of a folded run, contract 19.
use crate::{Capability, EndState, Header, RunResult};
use hbs_schema::{Digest, Verdict};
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
    InvalidXmlCharacter(char),
}
impl std::fmt::Display for ExportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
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
    let (kind, word) = match verdict {
        Verdict::Pass => ("", "통과"),
        Verdict::Fail => ("failure", "실패"),
        Verdict::Inconclusive(_) => ("error", "판정 불가"),
        Verdict::Error => ("error", "오류"),
        Verdict::Aborted => ("error", "중단"),
        Verdict::NotEvaluated(_) => ("skipped", "미평가"),
        Verdict::Skipped(_) => ("skipped", "건너뜀"),
        Verdict::NoVerdict => ("skipped", "판정 없음"),
    };
    let reason = if verdict == Verdict::NoVerdict {
        "판정 줄 없음"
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
/// Project only recorded facts. Machine report bytes have a fixed language in both CLI modes.
pub fn export(
    header: &Header,
    run: &RunResult,
    format: ExportFormat,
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
    let issues = run_outcome(run);
    let mut rows: Vec<_> = run
        .tests
        .iter()
        .map(|t| Row {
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
        .collect();
    if let Some((empty, reason)) = &issues {
        rows.push(Row {
            file: "",
            title: "[run]",
            line: None,
            checks: None,
            outcome: if *empty {
                Outcome {
                    kind: "skipped",
                    word: "건너뜀",
                    reason,
                }
            } else {
                Outcome {
                    kind: "error",
                    word: "오류",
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
        let file = if r.line.is_some() { r.file } else { "hbs.run" };
        out.push_str(&format!(
            "  <testcase classname=\"{}\" name=\"{}\"",
            xml_attr(file)?,
            xml_attr(r.title)?
        ));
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
    const HEADER: &str = "export_version,kind,source,rehearsal,file,line,title,verdict,reason,checks,verification\r\n";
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
