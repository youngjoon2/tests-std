use crate::LinkState;
use hbs_record::{Capability, EndState, LineValue, VerdictNote, VerificationLevel};
use hbs_runs::RecordedVerdict;
use hbs_schema::{ClockName, Detail, Origin, Source, Value, Verdict};
use hbs_ui::icons::Icon;

pub(crate) fn verdict(v: Verdict) -> (String, Icon) {
    let (word, icon) = match v {
        Verdict::Pass => ("통과", Icon::Success),
        Verdict::Fail => ("실패", Icon::Error),
        Verdict::Inconclusive(_) => ("판정 불가", Icon::Warning),
        Verdict::NotEvaluated(_) => ("미평가", Icon::Info),
        Verdict::Error => ("오류", Icon::Error),
        Verdict::Skipped(_) => ("건너뜀", Icon::Info),
        Verdict::Aborted => ("중단", Icon::Warning),
        Verdict::NoVerdict => ("판정 없음", Icon::Info),
    };
    (
        v.reason()
            .map_or_else(|| word.to_owned(), |reason| format!("{word}({reason})")),
        icon,
    )
}
pub(crate) fn source(s: Source) -> &'static str {
    match s {
        Source::Simulated => "시뮬레이션",
        Source::Bench => "벤치 드라이버",
    }
}
pub(crate) fn end(s: EndState) -> &'static str {
    match s {
        EndState::Confirmed => "확인됨",
        EndState::Commanded => "지령됨(확인 불가)",
        EndState::Failed => "실패",
        EndState::Unknown => "알 수 없음",
    }
}
fn origin(s: Origin) -> &'static str {
    match s {
        Origin::Measured => "측정",
        Origin::Acknowledged => "응답 확인",
        Origin::Commanded => "지령",
        Origin::CommandedUnconfirmed => "지령(미확인)",
        Origin::SetpointReadback => "설정값 되읽기",
        Origin::Unknown => "알 수 없음",
    }
}
pub(crate) fn clock(c: ClockName) -> &'static str {
    match c {
        ClockName::Virtual => "가상",
        ClockName::Engine => "엔진",
        ClockName::Device => "장비",
        ClockName::Adapter => "어댑터",
    }
}
pub(crate) fn detail(d: &Detail) -> String {
    d.text
        .as_ref()
        .map_or_else(|| d.kind.clone(), |t| format!("{} · {t}", d.kind))
}
pub(crate) fn capability(c: &Capability) -> &str {
    match c {
        Capability::Base => "base",
        Capability::SafetyEof => "safety_eof",
        Capability::Group(n) => n.as_str(),
    }
}
pub(crate) fn verification(level: VerificationLevel) -> &'static str {
    match level {
        VerificationLevel::Declared => "선언됨",
        VerificationLevel::SelfSimulated => "자기 시뮬레이션과 일치",
    }
}
pub(crate) fn value(v: &LineValue) -> String {
    match v {
        LineValue::Known(Value::Quantity(q)) => format!("{} {}", q.value, q.unit.symbol),
        LineValue::Known(Value::Int(n)) => n.to_string(),
        LineValue::Known(Value::Bool(b)) => b.to_string(),
        LineValue::Known(Value::Text(s) | Value::Path(s)) => s.clone(),
        LineValue::Known(Value::Word(n) | Value::Role(n)) => n.as_str().to_owned(),
        LineValue::Known(Value::Unit(u)) => u.symbol.clone(),
        LineValue::Known(Value::Address(a)) => format!("{a:#x}"),
        LineValue::Known(Value::Bytes(b)) => b
            .iter()
            .map(|v| format!("{v:02x}"))
            .collect::<Vec<_>>()
            .join(" "),
        LineValue::UnknownUnit(q) => format!("이 버전이 모르는 값 {} {}", q.value, q.symbol),
        LineValue::UnknownUnitValue { symbol } => format!("이 버전이 모르는 값 {symbol}"),
        other => format!("이 버전이 모르는 값 {other:?}"),
    }
}
pub(crate) fn evidence(e: &RecordedVerdict) -> String {
    let j = &e.judgement;
    let mut parts = vec![
        format!("사건 {} · {}", e.number, source(e.source)),
        format!(
            "값 {}",
            j.value
                .as_ref()
                .map(value)
                .as_deref()
                .unwrap_or("알 수 없음")
        ),
        format!("출처 {}", j.origin.map(origin).unwrap_or("알 수 없음")),
    ];
    let clock = j.clock.map(clock).unwrap_or("시계 알 수 없음");
    if let Some(w) = j.window {
        parts.push(format!("기록 · 창 {}..{} ns · {clock}", w.start.0, w.end.0));
    }
    if let Some(t) = j.evidence {
        parts.push(format!(
            "측정 · {}..{} ns · {clock}",
            t.earliest
                .map(|v| v.0.to_string())
                .as_deref()
                .unwrap_or("알 수 없음"),
            t.latest.0
        ));
    }
    parts.push(format!("표본 {}", j.samples));
    parts.push(match j.gap {
        Some(v) => format!("기록 · 가장 긴 간격 {v} ns · {clock}"),
        None => "가장 긴 간격 알 수 없음".to_owned(),
    });
    if let Some(v) = j.hold {
        parts.push(format!("기록 · 유지 {v} ns · {clock}"));
    }
    if let Some(v) = j.through {
        parts.push(format!("기록 · 장벽 {} ns · {clock}", v.0));
    }
    for n in &j.notes {
        parts.push(match n {
            VerdictNote::StimulusUnconfirmed => "자극 미확인".to_owned(),
        });
    }
    parts.join(" · ")
}
pub(crate) fn link(l: &LinkState) -> String {
    match l {
        LinkState::Searching => "찾는 중".into(),
        LinkState::NotOpen => "문서가 열려 있지 않음".into(),
        LinkState::Same(_) => "같음".into(),
        LinkState::Moved(_) => "옮겨짐".into(),
        LinkState::Gone => "사라짐".into(),
        LinkState::Limit(_) => "쓸 수 없음(비교 한도)".into(),
        LinkState::Unavailable(s) => format!("쓸 수 없음({s})"),
    }
}

pub(crate) fn manual(n: u64, src: Source, m: &hbs_record::ManualEvent) -> String {
    use hbs_record::{ManualMember, ManualOutcome};
    let (kind, name) = match &m.member {
        ManualMember::Read(name) => ("읽기", name),
        ManualMember::Verb(name) => ("동사", name),
    };
    let args = m
        .args
        .iter()
        .map(|(n, v)| format!("{}={}", n.as_str(), value(v)))
        .collect::<Vec<_>>()
        .join(", ");
    let outcome = match &m.outcome {
        ManualOutcome::Requested => "요청".into(),
        ManualOutcome::Issued { outcome, detail: d } => d.as_ref().map_or_else(
            || hbs_ui::debug_display::manual_outcome(outcome.as_str()),
            |d| {
                format!(
                    "{} · {}",
                    hbs_ui::debug_display::manual_outcome(outcome.as_str()),
                    detail(d)
                )
            },
        ),
        ManualOutcome::Refused(e) => format!(
            "{} · {}",
            hbs_ui::debug_display::manual_outcome("refused"),
            e.as_str()
        ),
    };
    let pos = m
        .halted_token
        .map_or_else(|| "유휴".into(), |t| format!("정지 토큰 {t}"));
    format!(
        "기록 · 사건 {n} · {} · {kind} {}.{}({args}) · {outcome} · {pos} · {} 시계 {} ns",
        source(src),
        m.role.as_str(),
        name.as_str(),
        clock(m.clock),
        m.at.0
    )
}
