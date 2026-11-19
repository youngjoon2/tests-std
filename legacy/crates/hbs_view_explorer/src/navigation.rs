use gpui::SharedString;
use hbs_doc::{LookupError, LookupProblem, LookupUncertainty, RowId, RowLookup, Uncertainty};
use hbs_project::{
    revision::{Freshness, RevisionStamp},
    selection::NavigationSnapshot,
    service::DocumentSnapshot,
};

pub(crate) struct NavigationRow {
    pub label: SharedString,
    pub target: Option<RowId>,
}
#[derive(Default)]
pub(crate) struct NavigationDisplay {
    pub stamp: Option<RevisionStamp>,
    pub request: SharedString,
    pub status: SharedString,
    pub rows: Vec<NavigationRow>,
    pub pending: bool,
}
impl NavigationDisplay {
    pub fn prepare(
        navigation: Option<&NavigationSnapshot>,
        snapshot: Option<&DocumentSnapshot>,
    ) -> Self {
        let Some(snapshot) = snapshot else {
            return Self {
                status: "열린 문서 없음".into(),
                ..Self::default()
            };
        };
        let Some(navigation) =
            navigation.filter(|n| n.stamp.document_id() == snapshot.stamp.document_id())
        else {
            return Self {
                status: "TC와 Sequence를 입력하세요".into(),
                ..Self::default()
            };
        };
        let current =
            navigation.freshness() == Freshness::Current && navigation.stamp == snapshot.stamp;
        let mut display = Self {
            stamp: Some(navigation.stamp.clone()),
            request: format!(
                "TC {} · Sequence {} · {}",
                single_line(&navigation.reference.tc),
                single_line(&navigation.reference.sequence),
                navigation
                    .reference
                    .command
                    .as_ref()
                    .map(|v| format!("Command {}", single_line(v)))
                    .unwrap_or_else(|| "명령 없음".into())
            )
            .into(),
            status: format!(
                "{} · {}",
                if navigation.pending {
                    "조회 중"
                } else {
                    "조회 완료"
                },
                if current {
                    "현재".to_owned()
                } else {
                    format!("낡음 · {}", navigation.stamp.revision())
                }
            )
            .into(),
            rows: Vec::new(),
            pending: navigation.pending,
        };
        if let Some(result) = navigation.result.as_deref() {
            match result {
                Ok(value) => display.add_result(value, snapshot, current, false),
                Err(LookupError::UnresolvedReference { problems }) => {
                    display.status = format!("{} · 미확정 · 입력 원문 확인", display.status).into();
                    display.rows.extend(problems.iter().map(|p| NavigationRow {
                        label: problem(p).into(),
                        target: None,
                    }));
                }
                Err(LookupError::Incomplete {
                    observed,
                    unresolved,
                }) => {
                    display.status = format!("{} · 미확정 · 부분 관찰", display.status).into();
                    display.add_result(observed, snapshot, current, true);
                    for row in unresolved {
                        let reasons = row
                            .problems
                            .iter()
                            .map(problem)
                            .collect::<Vec<_>>()
                            .join(" · ");
                        let original = if current {
                            snapshot
                                .document
                                .row(row.row)
                                .and_then(|r| snapshot.document.text(r.span))
                                .map(|v| {
                                    single_line(
                                        &v.chars()
                                            .take(super::data::EXCERPT_LIMIT)
                                            .collect::<String>(),
                                    )
                                })
                        } else {
                            None
                        };
                        display.rows.push(NavigationRow {
                            label: format!(
                                "{}줄 · {reasons} · 원문: {}",
                                row.line,
                                original.unwrap_or_else(|| "이전 revision의 원문 참조".into())
                            )
                            .into(),
                            target: None,
                        });
                    }
                }
            }
        }
        display
    }
    fn add_result(
        &mut self,
        result: &RowLookup,
        snapshot: &DocumentSnapshot,
        current: bool,
        partial: bool,
    ) {
        let label = match result {
            RowLookup::Exact { row, .. } => {
                let line = if current {
                    snapshot
                        .document
                        .row(*row)
                        .map(|r| r.line.to_string())
                        .unwrap_or_else(|| "없음".into())
                } else {
                    "이전 revision".into()
                };
                format!("정확 · {line}줄")
            }
            RowLookup::Ambiguous { candidates, .. } => {
                for (index, row) in candidates.iter().enumerate() {
                    let line = if current {
                        snapshot
                            .document
                            .row(*row)
                            .map(|r| r.line.to_string())
                            .unwrap_or_else(|| "없음".into())
                    } else {
                        "이전 revision".into()
                    };
                    self.rows.push(NavigationRow {
                        label: format!("후보 {} · {line}줄", index + 1).into(),
                        target: (current && !partial).then_some(*row),
                    });
                }
                format!("모호 · 후보 {}개 · 직접 고르세요", candidates.len())
            }
            RowLookup::SlotOnly { slot, rows } => format!(
                "슬롯까지 · TC {} / Sequence {} · 행 {}개",
                slot.tc,
                slot.sequence,
                rows.len()
            ),
            RowLookup::NotFound => "없음".into(),
        };
        if partial {
            self.rows.insert(
                0,
                NavigationRow {
                    label: format!("부분 관찰(완전한 결과 아님) · {label}").into(),
                    target: None,
                },
            );
        } else {
            self.status = format!("{} · {label}", self.status).into();
        }
    }
}

fn problem(problem: &LookupProblem) -> String {
    format!("{}: {}", problem.column.name(), reason(problem.reason))
}

/// Display-only markers keep controls visible without altering lookup inputs.
/// Printable source characters (including quotes and backslashes) stay literal.
fn single_line(value: &str) -> String {
    let mut label = String::new();
    for character in value.chars() {
        match character {
            '\n' => label.push_str("〈줄바꿈 LF〉"),
            '\r' => label.push_str("〈캐리지 리턴 CR〉"),
            '\t' => label.push_str("〈탭〉"),
            '\u{2028}' => label.push_str("〈줄 구분 U+2028〉"),
            '\u{2029}' => label.push_str("〈문단 구분 U+2029〉"),
            control if control.is_control() => {
                label.push_str(&format!("〈제어 문자 U+{:04X}〉", control as u32));
            }
            printable => label.push(printable),
        }
    }
    label
}

/// Local presentation table only. Interpretation stays in hbs_doc (interface 1 §9).
fn reason(reason: LookupUncertainty) -> &'static str {
    match reason {
        LookupUncertainty::Empty => "빈 값",
        LookupUncertainty::DashAsEmpty => "대시로 표기한 빈 값",
        LookupUncertainty::Unavailable => "컬럼을 읽을 수 없음",
        LookupUncertainty::Unresolved(reason) => match reason {
            Uncertainty::HeaderUnavailable => "헤더를 읽을 수 없음",
            Uncertainty::MalformedRow => "행 형식 미확정",
            Uncertainty::CsvQuotePlacement => "CSV 인용 위치 미확정",
            Uncertainty::UnclosedCsvQuote => "닫히지 않은 CSV 인용",
            Uncertainty::QuotedLineBreak => "인용 안 줄바꿈",
            Uncertainty::MixedLineEndings => "혼합 줄바꿈",
            Uncertainty::LoneCarriageReturn => "단독 CR",
            Uncertainty::WhitespaceOnlyLine => "공백만 있는 줄",
            Uncertainty::DashIdentity => "번호·이름의 대시",
            Uncertainty::EmptyIdentity => "빈 번호·이름",
            Uncertainty::ZeroIdentity => "0 번호",
            Uncertainty::LeadingZeroIdentity => "앞자리 0",
            Uncertainty::SignedIdentity => "부호가 있는 번호",
            Uncertainty::NonDecimalInteger => "표준 10진 정수가 아님",
            Uncertainty::IntegerOverflow => "정수 표현 한도 초과",
            Uncertainty::WindowTimeNotation => "WindowTime 표기 미확정",
            Uncertainty::LegacyTimeoutMeaning => "Timeout 의미 미확정",
            Uncertainty::SingleQuotedParams => "Params 작은따옴표",
            Uncertainty::ParamsQuoteSyntax => "Params 인용 문법",
            Uncertainty::SurroundingWhitespace => "둘레 공백",
            Uncertainty::EmptyParamPair => "빈 Params 쌍",
            Uncertainty::DuplicateParamKey => "중복 Params 키",
            Uncertainty::ParamKeyCase => "Params 키 대소문자",
            Uncertainty::InvalidParamPair => "Params 쌍 형식 미확정",
        },
    }
}
