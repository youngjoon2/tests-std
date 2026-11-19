//! Physical-line operations. No IO, Editor ownership, or hilbench interpretation.
use hbs_doc::{
    DiagnosticKind, Document, Edit, LineEnding, LineKind, RowId, RowPosition, Severity, Span,
    Uncertainty,
};
use hbs_project::revision::RevisionStamp;
use std::collections::HashMap;

// ST-3 / T064 decision 5: a viewport row shapes at most 512 Unicode scalars.
// This comfortably exceeds a normal-width CSV preview while bounding a 1 MiB line.
pub const PREVIEW_CHARACTERS: usize = 512;

pub struct LineInfo {
    pub row: Option<RowId>,
    pub kind: &'static str,
    pub diagnostics: Vec<usize>,
}
pub struct LineIndex {
    pub stamp: RevisionStamp,
    pub lines: Vec<LineInfo>,
    pub diagnostics: Vec<gpui::SharedString>,
    pub row_order: Vec<RowId>,
    pub row_positions: HashMap<RowId, usize>,
}
impl LineIndex {
    /// One pass per published stamp, always on the background executor.
    pub fn prepare(stamp: RevisionStamp, document: &Document) -> Self {
        let mut lines: Vec<_> = document
            .lines()
            .iter()
            .map(|line| LineInfo {
                row: match line.kind {
                    LineKind::Data(id) | LineKind::Unresolved { row: id, .. } => Some(id),
                    _ => None,
                },
                kind: match line.kind {
                    LineKind::Blank => "빈 줄",
                    LineKind::Comment => "주석",
                    LineKind::Header => "헤더",
                    LineKind::Data(_) => "행",
                    LineKind::Unresolved { .. } => "미확정 행",
                },
                diagnostics: Vec::new(),
            })
            .collect();
        let mut diagnostics = Vec::new();
        // diagnostics() does not promise line ordering (T064 decision 6).
        for diagnostic in document.diagnostics() {
            let severity = match diagnostic.severity {
                Severity::Error => "오류",
                Severity::Unresolved => "미확정",
            };
            let message = format!(
                "{}줄 · {severity} · {}",
                diagnostic.line,
                diagnostic_text(&diagnostic.kind)
            );
            let index = diagnostics.len();
            diagnostics.push(message.into());
            if let Some(line) = diagnostic
                .line
                .checked_sub(1)
                .and_then(|i| lines.get_mut(i))
            {
                line.diagnostics.push(index);
            }
        }
        let row_order: Vec<_> = document.rows().iter().map(|row| row.id).collect();
        let row_positions = row_order
            .iter()
            .enumerate()
            .map(|(i, id)| (*id, i))
            .collect();
        Self {
            stamp,
            lines,
            diagnostics,
            row_order,
            row_positions,
        }
    }
}

pub fn preview(source: &str) -> (String, bool) {
    let end = source
        .char_indices()
        .nth(PREVIEW_CHARACTERS)
        .map(|(byte, _)| byte);
    match end {
        Some(end) => (source[..end].to_owned(), true),
        None => (source.to_owned(), false),
    }
}
pub fn ending_text(ending: LineEnding) -> &'static str {
    match ending {
        LineEnding::Lf => "\n",
        LineEnding::CrLf => "\r\n",
        LineEnding::Cr => "\r",
        LineEnding::None => "",
    }
}
pub fn insertion_ending(document: &Document, index: usize) -> Option<LineEnding> {
    document.lines().get(index).and_then(|line| {
        if line.ending != LineEnding::None {
            Some(line.ending)
        } else {
            index
                .checked_sub(1)
                .and_then(|i| document.lines().get(i))
                .map(|line| line.ending)
                .filter(|ending| *ending != LineEnding::None)
        }
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    Above,
    Below,
}

pub fn insert(
    document: &Document,
    index: usize,
    placement: Placement,
    ending: LineEnding,
    value: &str,
) -> Result<Edit, &'static str> {
    if value.contains(['\r', '\n']) {
        return Err("줄바꿈은 넣을 수 없음");
    }
    let separator = ending_text(ending);
    if separator.is_empty() {
        return Err("새 줄의 LF 또는 CRLF를 고르세요");
    }
    let (position, prefix) = match document.lines().get(index) {
        Some(line) if placement == Placement::Above => (line.span.start, ""),
        Some(line) => (
            line.span.end,
            if line.ending == LineEnding::None {
                separator
            } else {
                ""
            },
        ),
        None if document.lines().is_empty() => (document.source().len(), ""),
        None => return Err("선택한 줄이 없습니다"),
    };
    // At unterminated EOF the old bytes remain untouched. The insertion owns a
    // separating newline AND its own ending, including when the new value is empty.
    Ok(Edit::Replace {
        span: Span {
            start: position,
            end: position,
        },
        text: format!("{prefix}{value}{separator}"),
    })
}

pub fn delete(
    document: &Document,
    info: &LineInfo,
    index: usize,
) -> Result<Vec<Edit>, &'static str> {
    if let Some(row) = info.row {
        return Ok(vec![Edit::DeleteRow { row }]);
    }
    let line = document.lines().get(index).ok_or("선택한 줄이 없습니다")?;
    Ok(vec![Edit::Replace {
        span: line.span,
        text: String::new(),
    }])
}

pub fn move_line(
    document: &Document,
    prepared: &LineIndex,
    index: usize,
    up: bool,
) -> Result<Vec<Edit>, &'static str> {
    let info = prepared.lines.get(index).ok_or("선택한 줄이 없습니다")?;
    if let Some(row) = info.row {
        let position = *prepared
            .row_positions
            .get(&row)
            .ok_or("행 위치가 준비되지 않았습니다")?;
        let at = if up {
            let previous = position.checked_sub(1).ok_or("첫 행입니다")?;
            RowPosition::Before(prepared.row_order[previous])
        } else {
            if position + 1 >= prepared.row_order.len() {
                return Err("마지막 행입니다");
            }
            prepared
                .row_order
                .get(position + 2)
                .copied()
                .map_or(RowPosition::End, RowPosition::Before)
        };
        let separator =
            insertion_ending(document, index).ok_or("행 이동에 쓸 줄바꿈이 없습니다")?;
        return Ok(vec![Edit::MoveRow { row, at, separator }]);
    }
    let other = if up {
        index.checked_sub(1)
    } else {
        index.checked_add(1).filter(|i| *i < document.lines().len())
    }
    .ok_or("이 방향으로 옮길 줄이 없습니다")?;
    let line = &document.lines()[index];
    let adjacent = &document.lines()[other];
    // Keep a neighbouring row whole if the document model provides a multi-line span.
    let adjacent_span = prepared.lines[other]
        .row
        .and_then(|id| document.row(id))
        .map_or(adjacent.span, |row| {
            // Row::span is content-only. Include the last physical line ending.
            let last = document
                .lines()
                .partition_point(|line| line.span.start < row.span.end)
                .saturating_sub(1);
            Span {
                start: row.span.start,
                end: document.lines()[last].span.end,
            }
        });
    let (first, second) = if up {
        (adjacent_span, line.span)
    } else {
        (line.span, adjacent_span)
    };
    let a = document
        .text(first)
        .ok_or("옮길 범위가 유효하지 않습니다")?;
    let b = document
        .text(second)
        .ok_or("옮길 범위가 유효하지 않습니다")?;
    let separator = if b.ends_with(['\r', '\n']) {
        ""
    } else {
        ending_text(
            insertion_ending(document, index)
                .or_else(|| insertion_ending(document, other))
                .ok_or("줄 이동에 쓸 줄바꿈이 없습니다")?,
        )
    };
    // Two replacements preserve the untouched neighbouring row's ID; coordinates
    // are relative to the preceding command. One submit means one undo step.
    Ok(vec![
        Edit::Replace {
            span: line.span,
            text: String::new(),
        },
        Edit::Replace {
            span: Span {
                start: if up {
                    first.start
                } else {
                    second.end - (line.span.end - line.span.start)
                },
                end: if up {
                    first.start
                } else {
                    second.end - (line.span.end - line.span.start)
                },
            },
            text: if up {
                format!("{b}{separator}")
            } else {
                format!("{separator}{a}")
            },
        },
    ])
}

// T064 decision 5: exhaustive Korean wording, independent of hilbench validation.
fn diagnostic_text(kind: &DiagnosticKind) -> String {
    match kind {
        DiagnosticKind::MissingHeader => "헤더 없음".into(),
        DiagnosticKind::NonCanonicalHeader => "표준과 다른 헤더".into(),
        DiagnosticKind::UnknownHeaderName => "알 수 없는 컬럼 이름".into(),
        DiagnosticKind::DuplicateHeader(column) => format!("중복 컬럼: {}", column.name()),
        DiagnosticKind::MissingColumn(column) => format!("컬럼 없음: {}", column.name()),
        DiagnosticKind::HeaderOrder => "컬럼 순서 미확정".into(),
        DiagnosticKind::ConflictingTimeColumns => "WindowTime과 Timeout 동시 사용".into(),
        DiagnosticKind::ColumnCount { expected, actual } => {
            format!("컬럼 수: 기대 {expected}, 실제 {actual}")
        }
        DiagnosticKind::Csv(reason) => format!("CSV: {}", uncertainty(*reason)),
        DiagnosticKind::Integer { column, reason } => {
            format!("{}: {}", column.name(), uncertainty(*reason))
        }
        DiagnosticKind::DashColumn(column) => format!("{}의 dash 의미 미확정", column.name()),
        DiagnosticKind::ParamsMissingKey => "Params 키 없음".into(),
        DiagnosticKind::ParamsMissingEquals => "Params 등호 없음".into(),
        DiagnosticKind::Params(reason) => format!("Params: {}", uncertainty(*reason)),
    }
}
pub fn uncertainty(reason: Uncertainty) -> &'static str {
    match reason {
        Uncertainty::HeaderUnavailable => "헤더를 읽을 수 없음",
        Uncertainty::MalformedRow => "행 형식 미확정",
        Uncertainty::CsvQuotePlacement => "CSV 인용 위치 미확정",
        Uncertainty::UnclosedCsvQuote => "닫히지 않은 CSV 인용",
        Uncertainty::QuotedLineBreak => "인용 안 줄바꿈 미확정",
        Uncertainty::MixedLineEndings => "혼합 줄바꿈 미확정",
        Uncertainty::LoneCarriageReturn => "단독 CR 미확정",
        Uncertainty::WhitespaceOnlyLine => "공백만 있는 줄 미확정",
        Uncertainty::DashIdentity => "번호 dash 미확정",
        Uncertainty::EmptyIdentity => "빈 번호 미확정",
        Uncertainty::ZeroIdentity => "0 번호 미확정",
        Uncertainty::LeadingZeroIdentity => "앞자리 0 번호 미확정",
        Uncertainty::SignedIdentity => "부호 있는 번호 미확정",
        Uncertainty::NonDecimalInteger => "10진 정수가 아님",
        Uncertainty::IntegerOverflow => "정수 표현 한도 초과",
        Uncertainty::WindowTimeNotation => "WindowTime 표기 미확정",
        Uncertainty::LegacyTimeoutMeaning => "Timeout 의미 미확정",
        Uncertainty::SingleQuotedParams => "작은따옴표 Params 미확정",
        Uncertainty::ParamsQuoteSyntax => "Params 인용 문법 미확정",
        Uncertainty::SurroundingWhitespace => "둘레 공백 미확정",
        Uncertainty::EmptyParamPair => "빈 Params 쌍 미확정",
        Uncertainty::DuplicateParamKey => "중복 Params 키 미확정",
        Uncertainty::ParamKeyCase => "Params 키 대소문자 미확정",
        Uncertainty::InvalidParamPair => "Params 쌍 형식 미확정",
    }
}
