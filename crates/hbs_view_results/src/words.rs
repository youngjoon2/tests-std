use crate::LinkState;
use hbs_record::{Capability, EndState, LineValue, VerdictNote, VerificationLevel};
use hbs_runs::RecordedVerdict;
use hbs_schema::{ClockName, Detail, Origin, Source, Value, Verdict};
use hbs_ui::icons::Icon;

pub(crate) fn verdict(lang: hbs_ui::UiLanguage, v: Verdict) -> (String, Icon) {
    let (word, icon) = match v {
        Verdict::Pass => (
            hbs_schema::language::StatusWord::Passed.label_with(lang.labels()),
            Icon::Success,
        ),
        Verdict::Fail => (
            hbs_schema::language::StatusWord::Failed.label_with(lang.labels()),
            Icon::Error,
        ),
        Verdict::Inconclusive(_) => (lang.label("Indeterminate", "판정 불가"), Icon::Warning),
        Verdict::NotEvaluated(_) => (lang.label("Not evaluated", "미평가"), Icon::Info),
        Verdict::Error => (
            hbs_schema::language::StatusWord::Error.label_with(lang.labels()),
            Icon::Error,
        ),
        Verdict::Skipped(_) => (lang.label("Skipped", "건너뜀"), Icon::Info),
        Verdict::Aborted => (
            hbs_schema::language::StatusWord::Aborted.label_with(lang.labels()),
            Icon::Warning,
        ),
        Verdict::NoVerdict => (
            hbs_schema::language::StatusWord::NoVerdict.label_with(lang.labels()),
            Icon::Info,
        ),
    };
    (
        v.reason()
            .map_or_else(|| word.to_owned(), |reason| format!("{word}({reason})")),
        icon,
    )
}
pub(crate) fn source(lang: hbs_ui::UiLanguage, s: Source) -> &'static str {
    match s {
        Source::Simulated => hbs_schema::language::StatusWord::Simulation.label_with(lang.labels()),
        Source::Bench => hbs_schema::language::StatusWord::BenchDriver.label_with(lang.labels()),
    }
}
pub(crate) fn end(lang: hbs_ui::UiLanguage, s: EndState) -> &'static str {
    match s {
        EndState::Confirmed => {
            hbs_schema::language::StatusWord::Confirmed.label_with(lang.labels())
        }
        EndState::Commanded => {
            hbs_schema::language::StatusWord::CommandedUnverifiable.label_with(lang.labels())
        }
        EndState::Failed => hbs_schema::language::StatusWord::Failed.label_with(lang.labels()),
        EndState::Unknown => hbs_schema::language::StatusWord::Unknown.label_with(lang.labels()),
    }
}
fn origin(lang: hbs_ui::UiLanguage, s: Origin) -> &'static str {
    match s {
        Origin::Measured => hbs_schema::language::StatusWord::Measurement.label_with(lang.labels()),
        Origin::Acknowledged => {
            hbs_schema::language::StatusWord::Acknowledged.label_with(lang.labels())
        }
        Origin::Commanded => hbs_schema::language::StatusWord::Commanded.label_with(lang.labels()),
        Origin::CommandedUnconfirmed => {
            hbs_schema::language::StatusWord::CommandedUnconfirmed.label_with(lang.labels())
        }
        Origin::SetpointReadback => {
            hbs_schema::language::StatusWord::SetpointReadback.label_with(lang.labels())
        }
        Origin::Unknown => hbs_schema::language::StatusWord::Unknown.label_with(lang.labels()),
    }
}
pub(crate) fn clock(lang: hbs_ui::UiLanguage, c: ClockName) -> &'static str {
    match c {
        ClockName::Virtual => lang.label("Virtual", "가상"),
        ClockName::Engine => hbs_schema::language::StatusWord::Engine.label_with(lang.labels()),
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
        VerificationLevel::Declared => {
            hbs_schema::language::StatusWord::Declared.label_with(lang.labels())
        }
        VerificationLevel::SelfSimulated => {
            hbs_schema::language::StatusWord::MatchesOwnSimulation.label_with(lang.labels())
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
        LineValue::UnknownUnitValue { symbol } => format!(
            "{} {symbol}",
            hbs_schema::language::StatusWord::ValueUnknownToThisVersion.label_with(lang.labels())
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
                .unwrap_or(hbs_schema::language::StatusWord::Unknown.label_with(lang.labels()))
        ),
        hbs_ui::ui_format!(
            lang,
            "Origin {}",
            "출처 {}",
            j.origin
                .map(|v| origin(lang, v))
                .unwrap_or(hbs_schema::language::StatusWord::Unknown.label_with(lang.labels()))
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
                .unwrap_or(hbs_schema::language::StatusWord::Unknown.label_with(lang.labels())),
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
                hbs_schema::language::StatusWord::StimulusUnconfirmed
                    .label_with(lang.labels())
                    .to_owned()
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
        LinkState::Same(_) => hbs_schema::language::StatusWord::Unchanged
            .label_with(lang.labels())
            .into(),
        LinkState::Moved(_) => hbs_schema::language::StatusWord::Moved
            .label_with(lang.labels())
            .into(),
        LinkState::Gone => hbs_schema::language::StatusWord::Gone
            .label_with(lang.labels())
            .into(),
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
        Some(RefusalStage::StaticCheck) => {
            hbs_schema::language::StatusWord::StaticCheck.label_with(lang.labels())
        }
        Some(RefusalStage::Preflight) => {
            hbs_schema::language::StatusWord::Preflight.label_with(lang.labels())
        }
        Some(RefusalStage::BenchSession) => {
            hbs_schema::language::StatusWord::BenchRun.label_with(lang.labels())
        }
        Some(other) => {
            return hbs_ui::ui_format!(
                lang,
                "Value unknown to this version {}",
                "이 버전이 모르는 값 {}",
                other.as_str()
            )
            .into();
        }
        None if target == Source::Bench => {
            hbs_schema::language::StatusWord::BenchRun.label_with(lang.labels())
        }
        None => hbs_schema::language::StatusWord::SimulationRun.label_with(lang.labels()),
    }
    .into()
}
