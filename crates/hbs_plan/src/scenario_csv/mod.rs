//! Loss-aware interchange between HBT source and six-column test CSV. The input
//! remains the caller's immutable document even when several rows cannot convert.
//!
//! [`convert`] is the strict conversion of ADR 0038: a file converts whole or not at all.
//! [`draft`] is the draft import of ADR 0056: the slots that convert are written as the strict
//! conversion writes them, and every other row stays an `unconverted` line with its original;
//! [`reconvert`] converts such a line again.
mod cells;
mod draft;
mod forward;
mod reverse;
mod state;
mod values;

pub use draft::{
    Draft, ReconvertRefusal, Reconverted, draft, reconvert, unconverted_line, unconverted_lines,
    unconverted_reason,
};

use hbs_catalog::{CsvLookup, Registry};
use hbs_schema::language::{Language, StatusWord};
use hbs_script::UnconvertedReason;
use hbs_text::TextDocument;

pub const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description";

/// The name of the time column in a CSV test file's header (ADR 0066).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeHeader {
    /// `WindowTime`: the header of [`HEADER`], the one a conversion to CSV writes.
    WindowTime,
    /// `Timeout`: the earlier name of the same column, read as `WindowTime` (J157). A
    /// conversion says that it read it so (`hbs convert`).
    Timeout,
}

impl TimeHeader {
    /// The header's word as the CSV writes it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::WindowTime => "WindowTime",
            Self::Timeout => "Timeout",
        }
    }
}

/// The time column's header of the CSV test file `csv`, when its first record is a header the
/// conversion reads (ADR 0066): `None` for any other first record, which the conversion refuses.
pub fn time_header(csv: &TextDocument) -> Option<TimeHeader> {
    cells::time_header(csv.as_str())
}
pub const MAX_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_ROWS: usize = 100_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Hbt,
    Csv,
}
impl Format {
    pub fn other(self) -> Self {
        match self {
            Self::Hbt => Self::Csv,
            Self::Csv => Self::Hbt,
        }
    }
    pub fn extension(self) -> &'static str {
        match self {
            Self::Hbt => "hbt",
            Self::Csv => "csv",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    Syntax,
    Params,
    /// The registry or a type does not declare the name (the diagnostic's `풀리지 않음`).
    Unresolved,
    /// The packs map no CSV form for this line (package FU3-PLAN, J47): no CSV command for the
    /// action, the reading or the wait, or no CSV key for one of its arguments. The line itself
    /// resolves; it only has no counterpart in the six columns.
    Unmapped,
    Conflict,
    Structure,
    Timing,
    Limit,
    Declaration,
}
impl Reason {
    /// The reason's words in `language`: the one table of them, which the refusal's label and
    /// the refusal table of the screens both use (`ux.md` 3, `변환할 수 없음`).
    pub fn label(&self, language: Language) -> &'static str {
        match self {
            Self::Syntax => language.label("Invalid syntax", "형식 오류"),
            Self::Params => language.label("Invalid parameters", "매개변수 오류"),
            Self::Unresolved => StatusWord::Unresolved.text(language),
            Self::Unmapped => language.label("No mapping", "대응 없음"),
            Self::Conflict => language.label("Conflicting mappings", "대응 충돌"),
            Self::Structure => language.label("Unrepresentable structure", "표현할 수 없는 구조"),
            Self::Timing => language.label("Different observation interval", "관측 시각 불일치"),
            Self::Limit => language.label("Document limit", "문서 한도"),
            Self::Declaration => language.label("Invalid pack declaration", "팩 선언 오류"),
        }
    }
}
/// The words of the reason of an `unconverted` line in `language` (ADR 0056, `ux.md` 3): the
/// refusal's reason words where the reason is one ([`Reason::label`]), and the two fixed words
/// of a draft alone (`StatusWord::AnotherRowOfTheSlot`, `StatusWord::HoldingNotReleased`).
pub fn unconverted_label(reason: UnconvertedReason, language: Language) -> &'static str {
    match reason {
        UnconvertedReason::Unresolved => Reason::Unresolved.label(language),
        UnconvertedReason::Param => Reason::Params.label(language),
        UnconvertedReason::Conflict => Reason::Conflict.label(language),
        UnconvertedReason::Structure => Reason::Structure.label(language),
        UnconvertedReason::Timing => Reason::Timing.label(language),
        UnconvertedReason::Declaration => Reason::Declaration.label(language),
        UnconvertedReason::Slot => StatusWord::AnotherRowOfTheSlot.text(language),
        UnconvertedReason::Hold => StatusWord::HoldingNotReleased.text(language),
    }
}

/// The word of a document that holds `count` `unconverted` lines (ADR 0056, `ux.md` 3):
/// `초안(변환 안 된 줄 <n>)` / `Draft (<n> unconverted lines)` with the count.
pub fn draft_label(count: usize, language: Language) -> String {
    StatusWord::DraftUnconvertedLines
        .text(language)
        .replace("<n>", &count.to_string())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub line: usize,
    pub original: String,
    pub reason: Reason,
    pub detail: String,
    pub translated: Option<(Language, String)>,
}

/// One row of the CSV form of an HBT document (package FU3-PLAN, `hbs_plan.md` 「CSV 변환」):
/// the row the conversion writes, its six cells before CSV quoting, and the HBT lines it is made
/// of. A screen draws these values; it does not read the CSV text back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CsvRow {
    /// The 1-based line of the row in the CSV text; the header is line 1.
    pub line: usize,
    /// The row as the CSV text writes it, without its line ending.
    pub record: String,
    /// TC#, Sequence, Command, Params, WindowTime and Description, before CSV quoting.
    pub cells: [String; 6],
    /// The 1-based HBT lines of the row: the line of its slot (the `within` it stands under, or
    /// the row's own line) and the row's own line.
    pub source: (usize, usize),
}

/// The CSV form of an HBT document as its rows, in the order of the CSV text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CsvTable {
    pub rows: Vec<CsvRow>,
}
impl CsvTable {
    /// The CSV text: the header and each row, every line ending with LF (what [`convert`] from
    /// [`Format::Hbt`] gives).
    pub fn text(&self) -> String {
        let mut text = String::with_capacity(
            HEADER.len() + 1 + self.rows.iter().map(|r| r.record.len() + 1).sum::<usize>(),
        );
        text.push_str(HEADER);
        text.push('\n');
        for row in &self.rows {
            text.push_str(&row.record);
            text.push('\n');
        }
        text
    }
}
impl Format {
    /// The CSV form of the HBT document `hbt` as its rows: the conversion of [`convert`] from
    /// [`Format::Hbt`], with the same refusals and limits. It is a function of `Format` so that
    /// a crate that reaches the conversion only through `Format` and `convert` (a view, through
    /// `hbs_workspace::scenario_file`) reaches it too.
    pub fn csv_table(hbt: &TextDocument, registry: &Registry) -> Result<CsvTable, Vec<Refusal>> {
        admit(hbt, registry)?;
        let table = reverse::convert(hbt, registry)?;
        bounded(&table.text())?;
        Ok(table)
    }
}
impl Refusal {
    fn new(
        line: usize,
        original: &str,
        reason: Reason,
        detail: impl Into<hbs_schema::language::LocalizedText>,
    ) -> Self {
        let detail = detail.into();
        Self {
            line,
            original: original.into(),
            reason,
            translated: (detail.english != detail.korean)
                .then_some((Language::Korean, detail.korean)),
            detail: detail.english,
        }
    }
    /// The detail in `language`: its translation when it has one in that language.
    pub fn detail_in(&self, language: Language) -> &str {
        self.translated
            .as_ref()
            .filter(|(l, _)| *l == language)
            .map_or(self.detail.as_str(), |(_, s)| s.as_str())
    }
    pub fn label(&self, language: Language) -> String {
        let word = StatusWord::CannotConvert.text(language);
        let gap = match language {
            Language::English => " ",
            Language::Korean => "",
        };
        format!(
            "{} · {word}{gap}({}: {}) · {}",
            self.line,
            self.reason.label(language),
            self.detail_in(language),
            self.original
        )
    }
}
type Problem = (Reason, hbs_schema::language::LocalizedText);
impl From<CsvLookup> for Reason {
    fn from(v: CsvLookup) -> Self {
        match v {
            CsvLookup::Conflict => Self::Conflict,
            CsvLookup::Unresolved => Self::Unresolved,
        }
    }
}
pub fn convert(
    input: &TextDocument,
    from: Format,
    registry: &Registry,
) -> Result<String, Vec<Refusal>> {
    match from {
        Format::Hbt => Format::csv_table(input, registry).map(|table| table.text()),
        Format::Csv => {
            admit(input, registry)?;
            let output = forward::convert(input, registry)?;
            bounded(&output)?;
            Ok(output)
        }
    }
}
/// The input's limits and the packs' map declarations, before either direction converts.
fn admit(input: &TextDocument, registry: &Registry) -> Result<(), Vec<Refusal>> {
    if input.as_bytes().len() > MAX_BYTES || input.lines().len() > MAX_ROWS {
        return Err(vec![limit()]);
    }
    let errors = registry.csv_commands().errors();
    if !errors.is_empty() {
        return Err(errors
            .iter()
            .map(|s| Refusal::new(1, "", Reason::Declaration, s.clone()))
            .collect());
    }
    Ok(())
}
/// The output's limits.
fn bounded(output: &str) -> Result<(), Vec<Refusal>> {
    if output.len() > MAX_BYTES || output.lines().take(MAX_ROWS + 1).count() > MAX_ROWS {
        return Err(vec![limit()]);
    }
    Ok(())
}
fn limit() -> Refusal {
    Refusal::new(
        1,
        "",
        Reason::Limit,
        hbs_schema::human_text!(
            "{MAX_BYTES} bytes / {MAX_ROWS} lines",
            "{MAX_BYTES}바이트 / {MAX_ROWS}줄"
        ),
    )
}
