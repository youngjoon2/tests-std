//! Korean display vocabulary. The reason table follows hbs_plan.md §§7,13;
//! it translates typed facts and never parses names or repairs their values.
use gpui::SharedString;
use hbs_catalog::Evidence;
use hbs_doc::{Input, RowId, Uncertainty};
use hbs_plan::{Basis, Fact, Issue, OrderScope, Outcome, Reason, RowKind, Rule};
use std::collections::HashMap;

pub(crate) fn classification(kind: RowKind) -> &'static str {
    match kind {
        RowKind::Action => "동작(Action)",
        RowKind::Expect => "기대 결과 확인(Expect)",
        RowKind::Wait => "대기(Wait)",
    }
}

// 문서 03 §1 L14–17; other rules expose their own Rule::reference().
pub(crate) fn rule(rule: Rule) -> &'static str {
    match rule {
        Rule::ActionMaximum => "Action 최댓값",
        Rule::ExpectMaximum => "Expect-only 최장",
        Rule::ActionExpectZeroMinimum => "최소 관측(계획 5 ms)",
        Rule::ActionOnlyZero => "zero-cycle: 추가 공유 대기 없음(inline 동작은 수행)",
        Rule::NumericSlotOrder => "TC·Sequence 숫자 순서",
        Rule::FileRowOrder => "Action·Wait 파일 순서",
        Rule::CatalogClassification => "공급 분류",
        Rule::WindowTimeInput => "WindowTime 계획값 판독",
        Rule::EmptyWindowTimeIsZero => "빈 WindowTime의 계획값 해석",
        Rule::ExplicitDirectWait => "명시 waitTime의 직접 대기",
        Rule::WindowTimeDirectWait => "WindowTime의 직접 대기",
        Rule::SingleWaitCycle => "단일 Wait의 별도 공유 cycle",
        Rule::CatalogRoles => "공급 역할",
        Rule::ResourceCandidates => "지속 자원 후보",
        Rule::ContextCandidates => "context 후보",
        Rule::EditAction => "Action 편집 영향",
        Rule::EditExpectTime => "Expect 시간 편집 영향",
        Rule::EditExpectPlacement => "Expect 위치 편집 영향",
        Rule::EditWait => "Wait 편집 영향",
        Rule::EditRelations => "관계 편집 영향",
        Rule::ExpectConsumption => "Expect 소비 관계",
        Rule::CatalogEvidence => "공급 증거 종류",
        Rule::EvidenceEligibility => "Expect 증거 표현 자격",
        Rule::ReceptionEvidence => "수신 구간 증거",
        Rule::StateEvidence => "창 끝 부근의 상태 확보",
        Rule::StoredEvidence => "저장 데이터 연결",
        Rule::JudgmentTiming => "증거 확보와 판정 시점 분리",
        Rule::ExplicitWaitTimeCondition => "명시 waitTime 조건",
        Rule::ActiveResourceCondition => "지속 자원 조건",
        Rule::ReferenceCondition => "context 참조 조건",
        Rule::CatalogWaitBehavior => "공급 대기 성격",
        Rule::WaitClassificationCompatibility => "분류와 대기 성격의 일치 여부",
        Rule::ConditionalWaitMaximum => "조건 대기 계획 상한",
        Rule::ConditionalWaitCycle => "조건 대기의 cycle 기여 미정",
    }
}

// Document reader uncertainties: hbs_doc's public input contract, HC-146–150,
// HC-187/189/191. Preserve the typed reason; do not turn unreadable data into 0.
pub(crate) fn uncertainty(value: Uncertainty) -> &'static str {
    match value {
        Uncertainty::HeaderUnavailable => "헤더를 읽을 수 없음",
        Uncertainty::MalformedRow => "행 형식이 깨짐",
        Uncertainty::CsvQuotePlacement => "CSV 인용 위치 미확정",
        Uncertainty::UnclosedCsvQuote => "CSV 인용이 닫히지 않음",
        Uncertainty::QuotedLineBreak => "인용 안 줄바꿈 미확정",
        Uncertainty::MixedLineEndings => "줄바꿈 종류가 섞임",
        Uncertainty::LoneCarriageReturn => "단독 CR 줄바꿈",
        Uncertainty::WhitespaceOnlyLine => "공백만 있는 행",
        Uncertainty::DashIdentity => "번호·명령의 dash 의미 미확정",
        Uncertainty::EmptyIdentity => "번호가 비어 있음",
        Uncertainty::ZeroIdentity => "0 번호 의미 미확정",
        Uncertainty::LeadingZeroIdentity => "앞자리 0 번호 의미 미확정",
        Uncertainty::SignedIdentity => "부호 있는 번호 의미 미확정",
        Uncertainty::NonDecimalInteger => "십진 정수 표기 아님",
        Uncertainty::IntegerOverflow => "Studio 정수 표현 범위 초과",
        Uncertainty::WindowTimeNotation => "WindowTime 숫자 표기 미확정",
        Uncertainty::LegacyTimeoutMeaning => "legacy Timeout 의미 미확정",
        Uncertainty::SingleQuotedParams => "Params 작은따옴표 의미 미확정",
        Uncertainty::ParamsQuoteSyntax => "Params 인용 문법 미확정",
        Uncertainty::SurroundingWhitespace => "둘레 공백 의미 미확정",
        Uncertainty::EmptyParamPair => "빈 Params 쌍",
        Uncertainty::DuplicateParamKey => "중복 Params 키",
        Uncertainty::ParamKeyCase => "Params 키 대소문자 후보",
        Uncertainty::InvalidParamPair => "Params 쌍 형식 미확정",
    }
}

// Each arm is the corresponding typed Reason from hbs_plan.md §§7,13.
// Wait reasons: 문서 03 §3; evidence reasons: 문서 03 §4. Raw payloads stay intact.
fn reason(value: &Reason) -> String {
    match value {
        Reason::CatalogUnavailable => "명령 지식 없음".into(),
        Reason::CommandMissing => "공급된 명령 지식에 일치하는 명령 없음".into(),
        Reason::AmbiguousCommand { candidates } => format!(
            "명령 후보가 여럿: 명령 지식 항목 번호(0부터) {}",
            candidates
                .iter()
                .map(usize::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Reason::ClassificationNotProvided => "분류 제공 안 됨".into(),
        Reason::OtherClassification(raw) => format!("이 버전이 모르는 분류: {raw}"),
        Reason::CommandCellUnavailable => "Command 셀을 읽을 수 없음".into(),
        Reason::CommandCellEmpty => "Command 셀이 비어 있음".into(),
        Reason::DocumentInput(value) => uncertainty(*value).into(),
        Reason::IdentityUnavailable { column, input } => {
            let value = match input {
                Input::Value(value) => value.to_string(),
                Input::Empty => "빈 값".into(),
                Input::DashAsEmpty => "dash".into(),
                Input::Unresolved(value) => uncertainty(*value).into(),
            };
            format!("{} 소속 미확정: {value}", column.name())
        }
        Reason::UnplacedRows(scope) => {
            let scope = match scope {
                OrderScope::AllTestCases => "전체 TC 범위".to_owned(),
                OrderScope::TestCase(tc) => format!("TC {tc}"),
            };
            format!("자리 못 정한 행의 영향({scope}); 미배치 행 참조")
        }
        Reason::LegacyTimeoutMeaning => "legacy Timeout 시간 의미 미정".into(),
        Reason::AmbiguousWaitTime => "waitTime 키가 여럿".into(),
        Reason::EmptyWaitTime => "명시 waitTime 값이 비어 있음".into(),
        Reason::WaitTimeNotation => "waitTime 숫자 표기 미확정".into(),
        Reason::WaitTimeOverflow => "waitTime이 Studio 표현 범위를 넘음".into(),
        Reason::NonPositiveWaitTime => "명시 waitTime이 양수가 아님".into(),
        Reason::WaitCompositionUnspecified => "Wait와 공유 cycle의 합성 미정".into(),
        Reason::RolesNotProvided => "역할 제공 안 됨".into(),
        Reason::EmptyRolesNotExhaustive => "빈 역할 목록의 완전성 미확정".into(),
        Reason::OtherRole(raw) => format!("이 버전이 모르는 역할: {raw}"),
        Reason::ContextParamNotProvided => "context 키 제공 안 됨".into(),
        Reason::EmptyContextParam => "context 키가 비어 있음".into(),
        Reason::MissingResourceKey(raw) => format!("자원 키 없음: {raw}"),
        Reason::AmbiguousResourceKey(raw) => format!("자원 키 후보가 여럿: {raw}"),
        Reason::EmptyResourceKey => "자원 키 값이 비어 있음".into(),
        Reason::RelationOrderIncomplete => "관계 순서 미확정".into(),
        Reason::RelationParticipationIncomplete => "관계 참여 미확정".into(),
        Reason::RelationSlotOrderUnspecified(key) => format!(
            "슬롯 내부 관계 순서 미확정: TC {} / 슬롯 {}",
            key.tc, key.sequence
        ),
        Reason::SameRowRoleOrder => "같은 행의 역할 순서 미확정".into(),
        Reason::DifferentEditSessions => "편집 세션이 다름".into(),
        Reason::DifferentCatalogs => "명령 지식이 다름".into(),
        Reason::EvidenceRangeNotModeled => "증거 소비 관계 미확정".into(),
        Reason::ChannelIdentityNotProvided => "채널 정체성 제공 안 됨".into(),
        Reason::SlotActionOrderIncomplete(key) => format!(
            "Action 순서 미확정: TC {} / 슬롯 {} 참조",
            key.tc, key.sequence
        ),
        Reason::EvidenceKindNotProvided => "증거 종류 제공 안 됨".into(),
        Reason::OtherEvidenceKind(raw) => format!("이 버전이 모르는 증거 종류: {raw}"),
        Reason::ClassificationEvidenceMismatch => "분류와 증거 종류가 맞지 않음".into(),
        Reason::SlotObservationIncomplete(key) => {
            format!("관측 창 미확정: TC {} / 슬롯 {} 참조", key.tc, key.sequence)
        }
        Reason::EvidenceRowUnplaced => "증거 행의 슬롯 미확정; 미배치 행 참조".into(),
        Reason::JudgmentTimeUnspecified => "판정 시점 미정".into(),
        Reason::WaitBehaviorNotProvided => "대기 성격 제공 안 됨: 조건 대기인지 모름".into(),
        Reason::OtherWaitBehavior(raw) => format!("이 버전이 모르는 대기 성격: {raw}"),
        Reason::ClassificationWaitMismatch => "분류와 대기 성격이 맞지 않음".into(),
        Reason::DirectWaitHasNoConditionalMaximum => {
            "직접 대기는 별도 사실; 조건 대기 상한 없음".into()
        }
        Reason::MissingConditionalWaitParam(raw) => format!("조건 대기 키 없음: {raw}"),
        Reason::AmbiguousConditionalWaitParam(raw) => format!("조건 대기 키 후보가 여럿: {raw}"),
        Reason::EmptyConditionalWaitMaximum => "조건 대기 최대값이 비어 있음".into(),
        Reason::ConditionalWaitMaximumNotation => "조건 대기 최대값의 숫자 표기 미확정".into(),
        Reason::ConditionalWaitMaximumOverflow => {
            "조건 대기 최대값이 Studio 표현 범위를 넘음".into()
        }
        Reason::NonPositiveConditionalWaitMaximum => "조건 대기 최대값이 양수가 아님".into(),
        Reason::ConditionalWaitCycleUnspecified => "조건 대기의 cycle 기여 미정".into(),
    }
}

pub(crate) fn issues(issues: &[Issue], lines: &HashMap<RowId, usize>) -> String {
    issues
        .iter()
        .map(|issue| {
            let prefix = issue
                .row
                .and_then(|row| lines.get(&row))
                .map(|line| format!("줄 {line}: "))
                .unwrap_or_default();
            format!("{prefix}{}", reason(&issue.reason))
        })
        .collect::<Vec<_>>()
        .join("; ")
}

pub(crate) fn fact<T>(
    fact: &Fact<T>,
    lines: &HashMap<RowId, usize>,
    value: impl FnOnce(&T) -> String,
) -> String {
    match &fact.outcome {
        Outcome::Determined(item) => value(item),
        Outcome::Undetermined(causes) => format!("미확정 — {}", issues(causes, lines)),
    }
}

pub(crate) fn basis(basis: &Basis, output: &mut Vec<SharedString>) {
    for value in &basis.rules {
        output.push(format!("규칙: {} — {}", rule(*value), value.reference()).into());
    }
    if !basis.assumptions.is_empty() {
        output.push(format!("계산 가정 · 연동 미검증: {}", basis.assumptions.join(", ")).into());
    }
    for evidence in &basis.catalog_evidence {
        output.push(match evidence {
            Evidence::Confirmed => "공급 근거: 공급자가 확인한 값".into(),
            Evidence::Unverified(basis) => format!(
                "공급 근거 · 연동 미검증: {}",
                basis
                    .contracts()
                    .map(|id| id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
            .into(),
        });
    }
}
