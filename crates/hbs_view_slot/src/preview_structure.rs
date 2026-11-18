//! Structural preview presentation, prepared on the background executor.
//! The model's raw source and the request's published Document are authoritative.
use super::{PreviewRowKind, PreviewRows, line_text};
use hbs_doc::{Diagnostic, DiagnosticKind, Document, LineKind, Severity, Uncertainty};
use hbs_project::slots::{PreviewRow, RowMove};
use std::collections::HashMap;

pub(super) fn append(
    result: &mut PreviewRows,
    inserted: &[PreviewRow],
    removed: &[PreviewRow],
    moved: &[RowMove],
    document: &Document,
) {
    // T064 decision 6: diagnostics are not promised to be in physical-line order.
    let mut by_line: HashMap<usize, Vec<&Diagnostic>> = HashMap::new();
    if !removed.is_empty() {
        for diagnostic in document.diagnostics() {
            by_line.entry(diagnostic.line).or_default().push(diagnostic);
        }
    }
    let mut broken_count = 0;
    for row in removed {
        let line = document.row(row.id).map(|row| row.line);
        let mut reasons = Vec::new();
        if let Some(line) = line {
            if let Some(source_line) = line.checked_sub(1).and_then(|i| document.lines().get(i))
                && let LineKind::Unresolved { reason, .. } = source_line.kind
            {
                reasons.push(format!("미확정 행 · {}", uncertainty(reason)));
            }
            if let Some(diagnostics) = by_line.get(&line) {
                for diagnostic in diagnostics {
                    let severity = match diagnostic.severity {
                        Severity::Error => "오류",
                        Severity::Unresolved => "미확정",
                    };
                    reasons.push(format!(
                        "{severity} · {}",
                        diagnostic_text(&diagnostic.kind)
                    ));
                }
            }
        }
        let broken = !reasons.is_empty();
        broken_count += usize::from(broken);
        let marker = if broken {
            format!(" · 깨진 줄 · {}", reasons.join(" · "))
        } else {
            String::new()
        };
        result.push(
            PreviewRowKind::Removed {
                row: row.id,
                line,
                broken,
            },
            format!(
                "지울 원문 · {} · 끝 줄바꿈: {}{marker} · 원문 「{}」",
                line_text(line),
                ending_label(&row.source),
                row.source,
            ),
        );
    }
    for row in inserted {
        // Inserted IDs only exist in the preview. They cannot locate a row in
        // the request document, so no original-row classification is invented.
        result.push(
            PreviewRowKind::Inserted,
            format!(
                "넣을 원문 · 끝 줄바꿈: {} · 원문 「{}」",
                ending_label(&row.source),
                row.source,
            ),
        );
    }
    for row in moved {
        result.push(
            PreviewRowKind::Moved {
                row: row.row,
                before_line: row.before_line,
                after_line: row.after_line,
            },
            format!("옮길 행 · 줄 {} → 줄 {}", row.before_line, row.after_line),
        );
    }
    if !removed.is_empty() || !inserted.is_empty() || !moved.is_empty() {
        result.summary = Some(
            format!(
                "지울 줄 {}개 가운데 깨진 줄 {broken_count}개 · 넣을 줄 {}개 · 옮길 행 {}개",
                removed.len(),
                inserted.len(),
                moved.len(),
            )
            .into(),
        );
    }
}

fn ending_label(source: &str) -> &'static str {
    // This describes supplied bytes only. It neither parses nor normalizes CSV.
    if source.ends_with("\r\n") {
        "CRLF"
    } else if source.ends_with('\n') {
        "LF"
    } else if source.ends_with('\r') {
        "단독 CR"
    } else {
        "없음"
    }
}

// T112 decision 5 requires the source view's vocabulary. These exhaustive tables
// mirror hbs_view_source/lines.rs; the view dependency rule forbids importing it.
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

fn uncertainty(reason: Uncertainty) -> &'static str {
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

#[cfg(test)]
#[path = "preview_structure_tests.rs"]
mod tests;
