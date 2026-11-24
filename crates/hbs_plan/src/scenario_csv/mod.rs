//! Loss-aware interchange between HBT source and six-column test CSV. The input
//! remains the caller's immutable document even when several rows cannot convert.
mod cells;
mod forward;
mod reverse;
mod state;
mod values;

use hbs_catalog::{CsvLookup, Registry};
use hbs_schema::language::{Language, StatusWord};
use hbs_text::TextDocument;

pub const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description";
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
    Unresolved,
    Conflict,
    Structure,
    Timing,
    Limit,
    Declaration,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub line: usize,
    pub original: String,
    pub reason: Reason,
    pub detail: String,
    pub translated: Option<(Language, String)>,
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
    pub fn label(&self, language: Language) -> String {
        let word = StatusWord::CannotConvert.text(language);
        let reason = match self.reason {
            Reason::Syntax => language.label("Invalid syntax", "형식 오류"),
            Reason::Params => language.label("Invalid parameters", "매개변수 오류"),
            Reason::Unresolved => StatusWord::Unresolved.text(language),
            Reason::Conflict => language.label("Conflicting mappings", "대응 충돌"),
            Reason::Structure => language.label("Unrepresentable structure", "표현할 수 없는 구조"),
            Reason::Timing => language.label("Different observation interval", "관측 시각 불일치"),
            Reason::Limit => language.label("Document limit", "문서 한도"),
            Reason::Declaration => language.label("Invalid pack declaration", "팩 선언 오류"),
        };
        let gap = match language {
            Language::English => " ",
            Language::Korean => "",
        };
        format!(
            "{} · {word}{gap}({reason}: {}) · {}",
            self.line,
            self.translated
                .as_ref()
                .filter(|(l, _)| *l == language)
                .map_or(self.detail.as_str(), |(_, s)| s.as_str()),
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
    if input.as_bytes().len() > MAX_BYTES || input.lines().len() > MAX_ROWS {
        return Err(vec![Refusal::new(
            1,
            "",
            Reason::Limit,
            hbs_schema::human_text!(
                "{MAX_BYTES} bytes / {MAX_ROWS} lines",
                "{MAX_BYTES}바이트 / {MAX_ROWS}줄"
            ),
        )]);
    }
    let errors = registry.csv_commands().errors();
    if !errors.is_empty() {
        return Err(errors
            .iter()
            .map(|s| Refusal::new(1, "", Reason::Declaration, s.clone()))
            .collect());
    }
    let output = match from {
        Format::Csv => forward::convert(input, registry),
        Format::Hbt => reverse::convert(input, registry),
    }?;
    if output.len() > MAX_BYTES || output.lines().take(MAX_ROWS + 1).count() > MAX_ROWS {
        return Err(vec![Refusal::new(
            1,
            "",
            Reason::Limit,
            hbs_schema::human_text!(
                "{MAX_BYTES} bytes / {MAX_ROWS} lines",
                "{MAX_BYTES}바이트 / {MAX_ROWS}줄"
            ),
        )]);
    }
    Ok(output)
}
