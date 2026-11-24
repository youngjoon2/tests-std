use crate::LinkState;
use hbs_record::{Capability, EndState, LineValue, VerdictNote, VerificationLevel};
use hbs_runs::RecordedVerdict;
use hbs_schema::{ClockName, Detail, Origin, Source, Value, Verdict};
use hbs_ui::icons::Icon;

pub(crate) fn verdict(lang: hbs_ui::UiLanguage, v: Verdict) -> (String, Icon) {
    let (word, icon) = match v {
        Verdict::Pass => (lang.label("Passed", "통과"), Icon::Success),
        Verdict::Fail => (lang.label("Failed", "실패"), Icon::Error),
        Verdict::Inconclusive(_) => (lang.label("Indeterminate", "판정 불가"), Icon::Warning),
        Verdict::NotEvaluated(_) => (lang.label("Not evaluated", "미평가"), Icon::Info),
        Verdict::Error => (lang.label("Error", "오류"), Icon::Error),
        Verdict::Skipped(_) => (lang.label("Skipped", "건너뜀"), Icon::Info),
        Verdict::Aborted => (lang.label("Aborted", "중단"), Icon::Warning),
        Verdict::NoVerdict => (lang.label("No verdict", "판정 없음"), Icon::Info),
    };
    (
        v.reason()
            .map_or_else(|| word.to_owned(), |reason| format!("{word}({reason})")),
        icon,
    )
}
pub(crate) fn source(lang: hbs_ui::UiLanguage, s: Source) -> &'static str {
    match s {
        Source::Simulated => lang.label("Simulation", "시뮬레이션"),
        Source::Bench => lang.label("Bench driver", "벤치 드라이버"),
    }
}
pub(crate) fn end(lang: hbs_ui::UiLanguage, s: EndState) -> &'static str {
    match s {
        EndState::Confirmed => lang.label("Confirmed", "확인됨"),
        EndState::Commanded => lang.label("Commanded (unverifiable)", "지령됨(확인 불가)"),
        EndState::Failed => lang.label("Failed", "실패"),
        EndState::Unknown => lang.label("Unknown", "알 수 없음"),
    }
}
fn origin(lang: hbs_ui::UiLanguage, s: Origin) -> &'static str {
    match s {
        Origin::Measured => lang.label("Measurement", "측정"),
        Origin::Acknowledged => lang.label("Acknowledged", "응답 확인"),
        Origin::Commanded => lang.label("Commanded", "지령"),
        Origin::CommandedUnconfirmed => lang.label("Commanded (unconfirmed)", "지령(미확인)"),
        Origin::SetpointReadback => lang.label("Setpoint readback", "설정값 되읽기"),
        Origin::Unknown => lang.label("Unknown", "알 수 없음"),
    }
}
pub(crate) fn clock(lang: hbs_ui::UiLanguage, c: ClockName) -> &'static str {
    match c {
        ClockName::Virtual => lang.label("Virtual", "가상"),
        ClockName::Engine => lang.label("Engine", "엔진"),
        ClockName::Device => lang.label("Device", "장비"),
        ClockName::Adapter => lang.label("Adapter", "어댑터"),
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
pub(crate) fn verification(lang: hbs_ui::UiLanguage, level: VerificationLevel) -> &'static str {
    match level {
        VerificationLevel::Declared => lang.label("Declared", "선언됨"),
        VerificationLevel::SelfSimulated => {
            lang.label("Matches own simulation", "자기 시뮬레이션과 일치")
        }
    }
}
pub(crate) fn value(lang: hbs_ui::UiLanguage, v: &LineValue) -> String {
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
        LineValue::UnknownUnit(q) => hbs_ui::ui_format!(
            lang,
            "Value unknown to this version {} {}",
            "이 버전이 모르는 값 {} {}",
            q.value,
            q.symbol
        ),
        LineValue::UnknownUnitValue { symbol } => hbs_ui::ui_format!(
            lang,
            "Value unknown to this version {symbol}",
            "이 버전이 모르는 값 {symbol}"
        ),
        other => hbs_ui::ui_format!(
            lang,
            "Value unknown to this version {other:?}",
            "이 버전이 모르는 값 {other:?}"
        ),
    }
}
pub(crate) fn evidence(lang: hbs_ui::UiLanguage, e: &RecordedVerdict) -> String {
    let j = &e.judgement;
    let mut parts = vec![
        hbs_ui::ui_format!(
            lang,
            "Event {} · {}",
            "사건 {} · {}",
            e.number,
            source(lang, e.source)
        ),
        hbs_ui::ui_format!(
            lang,
            "Value {}",
            "값 {}",
            j.value
                .as_ref()
                .map(|v| value(lang, v))
                .as_deref()
                .unwrap_or(lang.label("Unknown", "알 수 없음"))
        ),
        hbs_ui::ui_format!(
            lang,
            "Origin {}",
            "출처 {}",
            j.origin
                .map(|v| origin(lang, v))
                .unwrap_or(lang.label("Unknown", "알 수 없음"))
        ),
    ];
    let clock = j
        .clock
        .map(|v| clock(lang, v))
        .unwrap_or(lang.label("Unknown clock", "시계 알 수 없음"));
    if let Some(w) = j.window {
        parts.push(hbs_ui::ui_format!(
            lang,
            "Record · Window {}..{} ns · {clock}",
            "기록 · 창 {}..{} ns · {clock}",
            w.start.0,
            w.end.0
        ));
    }
    if let Some(t) = j.evidence {
        parts.push(hbs_ui::ui_format!(
            lang,
            "Measured · {}..{} ns · {clock}",
            "측정 · {}..{} ns · {clock}",
            t.earliest
                .map(|v| v.0.to_string())
                .as_deref()
                .unwrap_or(lang.label("Unknown", "알 수 없음")),
            t.latest.0
        ));
    }
    parts.push(hbs_ui::ui_format!(lang, "Samples {}", "표본 {}", j.samples));
    parts.push(match j.gap {
        Some(v) => hbs_ui::ui_format!(
            lang,
            "Record · Longest gap {v} ns · {clock}",
            "기록 · 가장 긴 간격 {v} ns · {clock}"
        ),
        None => lang
            .label("Longest gap unknown", "가장 긴 간격 알 수 없음")
            .to_owned(),
    });
    if let Some(v) = j.hold {
        parts.push(hbs_ui::ui_format!(
            lang,
            "Record · Hold {v} ns · {clock}",
            "기록 · 유지 {v} ns · {clock}"
        ));
    }
    if let Some(v) = j.through {
        parts.push(hbs_ui::ui_format!(
            lang,
            "Record · Barrier {} ns · {clock}",
            "기록 · 장벽 {} ns · {clock}",
            v.0
        ));
    }
    for n in &j.notes {
        parts.push(match n {
            VerdictNote::StimulusUnconfirmed => {
                lang.label("Stimulus unconfirmed", "자극 미확인").to_owned()
            }
        });
    }
    parts.join(" · ")
}
pub(crate) fn link(lang: hbs_ui::UiLanguage, l: &LinkState) -> String {
    match l {
        LinkState::Searching => lang.label("Searching", "찾는 중").into(),
        LinkState::NotOpen => lang
            .label("Document is not open", "문서가 열려 있지 않음")
            .into(),
        LinkState::Same(_) => lang.label("Unchanged", "같음").into(),
        LinkState::Moved(_) => lang.label("Moved", "옮겨짐").into(),
        LinkState::Gone => lang.label("Gone", "사라짐").into(),
        LinkState::Limit(_) => lang
            .label("Unavailable (comparison limit)", "쓸 수 없음(비교 한도)")
            .into(),
        LinkState::Unavailable(s) => {
            hbs_ui::ui_format!(lang, "Unavailable ({s})", "쓸 수 없음({s})")
        }
    }
}

pub(crate) fn manual(
    lang: hbs_ui::UiLanguage,
    n: u64,
    src: Source,
    m: &hbs_record::ManualEvent,
) -> String {
    use hbs_record::{ManualMember, ManualOutcome};
    let (kind, name) = match &m.member {
        ManualMember::Read(name) => (lang.label("Read", "읽기"), name),
        ManualMember::Verb(name) => (lang.label("Verb", "동사"), name),
    };
    let args = m
        .args
        .iter()
        .map(|(n, v)| format!("{}={}", n.as_str(), value(lang, v)))
        .collect::<Vec<_>>()
        .join(", ");
    let outcome = match &m.outcome {
        ManualOutcome::Requested => lang.label("Requested", "요청").into(),
        ManualOutcome::Issued { outcome, detail: d } => d.as_ref().map_or_else(
            || hbs_ui::debug_display::manual_outcome_in(lang, outcome.as_str()),
            |d| {
                format!(
                    "{} · {}",
                    hbs_ui::debug_display::manual_outcome_in(lang, outcome.as_str()),
                    detail(d)
                )
            },
        ),
        ManualOutcome::Refused(e) => format!(
            "{} · {}",
            hbs_ui::debug_display::manual_outcome_in(lang, "refused"),
            e.as_str()
        ),
    };
    let pos = m.halted_token.map_or_else(
        || lang.label("Idle", "유휴").into(),
        |t| hbs_ui::ui_format!(lang, "Pause token {t}", "정지 토큰 {t}"),
    );
    hbs_ui::ui_format!(
        lang,
        "Record · event {n} · {} · {kind} {}.{}({args}) · {outcome} · {pos} · {} clock {} ns",
        "기록 · 사건 {n} · {} · {kind} {}.{}({args}) · {outcome} · {pos} · {} 시계 {} ns",
        source(lang, src),
        m.role.as_str(),
        name.as_str(),
        clock(lang, m.clock),
        m.at.0
    )
}

pub(crate) fn stage(
    lang: hbs_ui::UiLanguage,
    target: Source,
    refusal: Option<hbs_record::RefusalStage>,
) -> gpui::SharedString {
    use hbs_record::RefusalStage;
    match refusal {
        Some(RefusalStage::StaticCheck) => lang.label("Static check", "정적 검사"),
        Some(RefusalStage::Preflight) => lang.label("Preflight", "사전 점검"),
        Some(RefusalStage::BenchSession) => lang.label("Bench run", "벤치 실행"),
        Some(other) => {
            return hbs_ui::ui_format!(
                lang,
                "Value unknown to this version {}",
                "이 버전이 모르는 값 {}",
                other.as_str()
            )
            .into();
        }
        None if target == Source::Bench => lang.label("Bench run", "벤치 실행"),
        None => lang.label("Simulation run", "시뮬레이션 실행"),
    }
    .into()
}
