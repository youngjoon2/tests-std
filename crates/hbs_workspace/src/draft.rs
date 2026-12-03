//! The CSV draft of a test document in the app (ADR 0056, package CSVD-G): its `unconverted`
//! lines as the analysis publishes them, what a person reads of each one, and converting one
//! again with the registry the document binds against.
//!
//! The conversion is `hbs_plan::scenario_csv` (`draft`, `reconvert`); this module only carries
//! its answers to the screens. A line of a draft is never shown as a converted one: its reason
//! and its original row stay with it (`ux.md` 3, `변환 안 된 줄`).

use std::sync::Arc;

use hbs_schema::language::Language;
use hbs_script::{Node, NodeKind, Script, UnconvertedReason};
use hbs_text::{ByteRange, LineId};

pub use hbs_plan::scenario_csv::{ReconvertRefusal, Reconverted};

/// One `unconverted` line of a test document, as the text layer read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnconvertedLine {
    /// The line in the analysed revision.
    pub line: LineId,
    /// The range of the line's node: the range of its `unconverted-line` finding.
    pub range: ByteRange,
    pub reason: UnconvertedReason,
    /// The CSV row as the CSV text wrote it (`''` read as one quote); for a `hold` line the
    /// release command the test does not reach.
    pub original: Arc<str>,
}

impl UnconvertedLine {
    /// What a screen shows of the line: `변환 안 된 줄(<이유>) · <원문>` /
    /// `Unconverted line (<reason>) · <original>`. The reason is the line's word in the words of
    /// `ux.md` 3 ([`hbs_plan::scenario_csv::unconverted_label`]).
    pub fn label(&self, language: Language) -> String {
        format!(
            "{} · {}",
            reason_label(self.reason, language),
            self.original
        )
    }
}

/// `변환 안 된 줄(<이유>)` / `Unconverted line (<reason>)`: the fixed word of `ux.md` 3 with the
/// line's reason in the form of `쓸 수 없음(이유)`.
pub fn reason_label(reason: UnconvertedReason, language: Language) -> String {
    let word = hbs_schema::language::StatusWord::UnconvertedLine.text(language);
    let why = hbs_plan::scenario_csv::unconverted_label(reason, language);
    match language {
        Language::English => format!("{word} ({why})"),
        Language::Korean => format!("{word}({why})"),
    }
}

/// `초안(변환 안 된 줄 <n>)` / `Draft (<n> unconverted lines)` (ADR 0056 decision 13).
pub fn draft_label(count: usize, language: Language) -> String {
    hbs_plan::scenario_csv::draft_label(count, language)
}

/// The `unconverted` lines of a parsed document, in line order, at any depth: a line the
/// parser read as `unconverted` wherever it stands, as `hbs_plan` gives each one its
/// `unconverted-line` (ADR 0056 decision 8).
pub(crate) fn unconverted_lines(script: &Script) -> Arc<[UnconvertedLine]> {
    let mut found = Vec::new();
    let mut stack: Vec<&Node> = script.nodes.iter().rev().collect();
    while let Some(node) = stack.pop() {
        if let NodeKind::Unconverted(line) = &node.kind {
            found.push(UnconvertedLine {
                line: node.line,
                range: node.range,
                reason: line.reason.value,
                original: Arc::from(line.original.value.as_str()),
            });
        }
        stack.extend(node.children.iter().rev());
    }
    found.into()
}

/// What converting an `unconverted` line again answered: the revision whose text it read and
/// the conversion's answer for it ([`crate::Analysis::reconvert`]). The patches are against that
/// revision only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReconvertAnswer {
    pub revision: hbs_text::Revision,
    pub answer: Result<Reconverted, ReconvertRefusal>,
}

/// Why converting a line again was refused, in `language`: the refusals of the slot each as
/// `<줄> · 변환할 수 없음(<이유>: <세부>) · <원문>`, one per line; a `hold` line or another line
/// in the words of `쓸 수 없음(이유)`.
pub fn reconvert_refusal_text(refusal: &ReconvertRefusal, language: Language) -> String {
    match refusal {
        ReconvertRefusal::Refused(refusals) => refusals
            .iter()
            .map(|r| r.label(language))
            .collect::<Vec<_>>()
            .join("\n"),
        ReconvertRefusal::Hold => hbs_schema::language::unavailable(
            language,
            language.label(
                "a hold line stays until a person removes it",
                "hold 줄은 사람이 지울 때까지 남음",
            ),
        ),
        ReconvertRefusal::NotUnconverted => hbs_schema::language::unavailable(
            language,
            language.label("not an unconverted line", "변환 안 된 줄이 아님"),
        ),
    }
}
