use crate::LinkState;
use hbs_record::version5::ComputedInput;
use hbs_record::{Capability, EndState, LineValue, VerdictNote, VerificationLevel};
use hbs_runs::RecordedVerdict;
use hbs_schema::{ClockName, Detail, Origin, Source, Value, Verdict};
use hbs_ui::icons::Icon;
use std::sync::Arc;

/// A verdict's words with its reason and its icon. The words are `hbs_runs::verdict_text_in`'s,
/// the one table the run panel and `hbs run`'s result lines share (FX-RES request 2, FX-UI2e):
/// this view keeps no copy of them. Only the icon is the view's.
pub(crate) fn verdict(lang: hbs_ui::UiLanguage, v: Verdict) -> (String, Icon) {
    use hbs_schema::VerdictKind as K;
    let icon = match v.kind() {
        K::Pass => Icon::Success,
        K::Fail | K::Error => Icon::Error,
        K::Inconclusive | K::Aborted => Icon::Warning,
        K::NotEvaluated | K::Skipped | K::NoVerdict => Icon::Info,
    };
    (
        hbs_runs::verdict_text_in(crate::model_language(lang), v),
        icon,
    )
}
/// The one-line meaning of a verdict row (package UXR-RUN2, `ux.md` 7 「판정 행과 실패 훑기」):
/// `{판정 낱말}: {뜻}` from the glossary's table (`hbs_runs::verdict_meaning_in`), then the
/// meaning of the record's reason for it when there is one (`reason`, with its words), joined
/// by ` · `. `None` when neither has a meaning: a reason this version does not know has none.
pub(crate) fn meaning(
    lang: hbs_ui::UiLanguage,
    v: Verdict,
    reason: Option<(&'static str, &'static str)>,
) -> Option<String> {
    let model = crate::model_language(lang);
    let word = hbs_runs::verdict_meaning_in(model, v)
        .map(|meaning| format!("{}: {meaning}", hbs_runs::verdict_word_in(model, v.kind())));
    let reason = reason.map(|(words, meaning)| format!("{words}: {meaning}"));
    match (word, reason) {
        (Some(word), Some(reason)) => Some(format!("{word} · {reason}")),
        (word, reason) => word.or(reason),
    }
}
/// What a judging line's verdict compared (package UXR-RUN2, `ux.md` 7 「판정 행과 실패
/// 훑기」): the expected side and the observed. The record carries no compared value, so the
/// expected side is the line's source as the run read it (`$dut.x` stays `$dut.x`: no value is
/// made up), or why it cannot be shown; the observed side is the recorded value with its unit,
/// the person's answer of an `ask` line, or `알 수 없음`.
pub(crate) fn compared(
    lang: hbs_ui::UiLanguage,
    e: &RecordedVerdict,
    source: Option<&str>,
) -> (gpui::SharedString, gpui::SharedString) {
    let expected = source.map_or_else(
        || {
            hbs_ui::ui_format!(
                lang,
                "Unavailable ({})",
                "쓸 수 없음({})",
                lang.label("executed bytes unavailable", "실행한 바이트 없음")
            )
        },
        str::to_owned,
    );
    let observed = match (e.answer, e.judgement.value.as_ref()) {
        (Some(answer), _) => {
            hbs_runs::person_answer_text_in(crate::model_language(lang), answer).to_owned()
        }
        (None, Some(v)) => value(lang, v),
        (None, None) => hbs_schema::language::StatusWord::Unknown
            .label_with(lang.labels())
            .to_owned(),
    };
    (expected.into(), observed.into())
}
/// A short outcome and all verdict counts for the tooltip. Prepared with the row, off render.
pub(crate) struct HistoryChip {
    pub label: String,
    pub style: hbs_ui::tree::TreeDetailStyle,
    pub facts: String,
}

pub(crate) fn history_chip(lang: hbs_ui::UiLanguage, entry: &hbs_runs::RunEntry) -> HistoryChip {
    use hbs_schema::{VerdictKind as K, language::StatusWord as W};
    use hbs_ui::{StatusTone as T, tree::TreeDetailStyle};
    let model_lang = crate::model_language(lang);
    let status = |label: String, icon, tone| HistoryChip {
        facts: label.clone(),
        label,
        style: TreeDetailStyle::Status { icon, tone },
    };
    let word = |w: W| w.text(model_lang).to_owned();
    if let hbs_runs::EntryState::Unreadable(reason) = &entry.state {
        return status(reason.message_in(model_lang), Icon::Warning, T::Warning);
    }
    if matches!(
        entry.state,
        hbs_runs::EntryState::Recorded {
            complete: false,
            ..
        }
    ) {
        return status(word(W::IncompleteRecord), Icon::Warning, T::Warning);
    }
    let Some(verdicts) = &entry.verdicts else {
        return status(word(W::Unknown), Icon::Warning, T::Warning);
    };
    let counted = |kind, count| {
        let name = hbs_runs::verdict_word_in(model_lang, kind);
        match lang {
            hbs_ui::UiLanguage::English => format!("{count} {}", name.to_ascii_lowercase()),
            hbs_ui::UiLanguage::Korean => format!("{name} {count}"),
        }
    };
    let mut chip = if verdicts.stopped {
        status(word(W::Stopped).to_owned(), Icon::Warning, T::Warning)
    } else {
        // Keep the chip short. A failure or an indeterminate result remains visible alongside
        // passing tests. All of the counts stay in the tooltip in verdict-axis order.
        let kinds = [
            (K::Error, Icon::Error, T::Error),
            (K::Fail, Icon::Error, T::Error),
            (K::Aborted, Icon::Warning, T::Warning),
            (K::Inconclusive, Icon::Warning, T::Warning),
            (K::NotEvaluated, Icon::Info, T::Info),
            (K::Skipped, Icon::Info, T::Info),
            (K::NoVerdict, Icon::Info, T::Info),
            (K::Pass, Icon::Success, T::Success),
        ];
        let Some((kind, icon, tone)) = kinds
            .into_iter()
            .find(|(kind, _, _)| verdicts.count(*kind) > 0)
        else {
            return status(word(W::NoVerdict), Icon::Info, T::Info);
        };
        status(counted(kind, verdicts.count(kind)), icon, tone)
    };
    let counts = verdicts
        .counts()
        .map(|(kind, n)| counted(kind, n))
        .collect::<Vec<_>>();
    if !counts.is_empty() {
        let counts = counts.join(" · ");
        chip.facts = if verdicts.stopped {
            format!("{} · {counts}", chip.label)
        } else {
            counts
        };
    }
    chip
}
pub(crate) fn source(lang: hbs_ui::UiLanguage, s: Source) -> &'static str {
    match s {
        Source::Simulated => hbs_schema::language::StatusWord::Simulation.label_with(lang.labels()),
        Source::Bench => hbs_schema::language::StatusWord::BenchDriver.label_with(lang.labels()),
    }
}
/// The words this view shows of a channel's end state (package AIC-F fix round 2, H1: the words
/// of `get_record`'s `end_states`).
pub fn end(lang: hbs_ui::UiLanguage, s: EndState) -> &'static str {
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
/// The origin of a recorded value, with a computed value's inputs (package CALC-G):
/// `hbs_runs::origin_text_in`, the one wording of ux 3's origin axis (`계산(측정에서)`).
fn origin(lang: hbs_ui::UiLanguage, o: Origin, inputs: Option<&[ComputedInput]>) -> String {
    hbs_runs::origin_text_in(crate::model_language(lang), o, inputs)
}
/// The inputs of a computed value, one line each (`<인자> · <출처 낱말>`, `hbs_view_results.md`
/// P2-C: the row's tooltip and details); none for any other origin and for a value of plan
/// values only, which has no input to name.
pub(crate) fn inputs(
    lang: hbs_ui::UiLanguage,
    o: Option<Origin>,
    inputs: Option<&[ComputedInput]>,
) -> Arc<[gpui::SharedString]> {
    match inputs {
        Some(list) if o == Some(Origin::Computed) => list
            .iter()
            .map(|input| {
                hbs_runs::computed_input_text_in(crate::model_language(lang), input).into()
            })
            .collect(),
        _ => Arc::from([]),
    }
}
/// A `let` line of the record (FR-FNA-25, FX-UI2e): the name, what it took its value from (the
/// words of `hbs_runs::let_source_text_in`), the value and its origin, the record line and its
/// source, and when the value was observed on which clock. A copy of a name that holds no origin
/// (a loop variable) says `출처 없음`: no origin is made up for it.
pub(crate) fn binding(lang: hbs_ui::UiLanguage, line: &hbs_runs::RecordedLet) -> String {
    let e = &line.event;
    let from = hbs_runs::let_source_text_in(crate::model_language(lang), &e.source);
    let origin = e.origin.map_or_else(
        || lang.label("No origin", "출처 없음").to_owned(),
        |o| {
            hbs_ui::ui_format!(
                lang,
                "Origin {}",
                "출처 {}",
                origin(lang, o, e.computed_from.as_deref())
            )
        },
    );
    let mut text = hbs_ui::ui_format!(
        lang,
        "let {} · {from} · Value {} · {origin} · Record · event {} · {}",
        "let {} · {from} · 값 {} · {origin} · 기록 · 사건 {} · {}",
        e.name.as_str(),
        value(lang, &e.value),
        line.number,
        source(lang, line.source)
    );
    // The position word of ux 3 (`측정` / `Measurement`) on the evidence's interval and clock.
    if let (Some(t), Some(c)) = (e.evidence, e.clock) {
        text.push_str(&format!(
            " · {} · {} · {}",
            hbs_schema::language::StatusWord::Measurement.label_with(lang.labels()),
            span_text(lang, t.earliest.map(|v| v.0), t.latest.0),
            clock(lang, c)
        ));
    }
    text
}
pub(crate) fn clock(lang: hbs_ui::UiLanguage, c: ClockName) -> &'static str {
    match c {
        ClockName::Virtual => lang.label("Virtual", "가상"),
        ClockName::Engine => hbs_schema::language::StatusWord::Engine.label_with(lang.labels()),
        ClockName::Device => lang.label("Device", "장비"),
        ClockName::Adapter => lang.label("Adapter", "어댑터"),
    }
}
/// A record's detail: its spelling, then its text, the engine side's words as the record holds
/// them, after the engine's raw marker (`ux.md` 13.1, the named limit; review I4).
pub(crate) fn detail(lang: hbs_ui::UiLanguage, d: &Detail) -> String {
    d.text.as_ref().map_or_else(
        || d.kind.clone(),
        |t| {
            format!(
                "{} · {}",
                d.kind,
                hbs_schema::language::RawSource::Engine.marked_in(crate::model_language(lang), t)
            )
        },
    )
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
        LineValue::Secret(marker) => marker.as_text(),
        other => hbs_ui::ui_format!(
            lang,
            "Value unknown to this version {other:?}",
            "이 버전이 모르는 값 {other:?}"
        ),
    }
}
pub(crate) fn evidence(lang: hbs_ui::UiLanguage, e: &RecordedVerdict) -> String {
    let j = &e.judgement;
    let event = hbs_ui::ui_format!(
        lang,
        "Event {} · {}",
        "사건 {} · {}",
        e.number,
        source(lang, e.source)
    );
    // A judging line of mode `ask` (FX-ASK2): judged by the person's answer, which is its value,
    // and its origin is `사람의 답` (ux 3), from the record's `ask` line. No device gave it.
    if let Some(answer) = e.answer {
        return [
            event,
            hbs_ui::ui_format!(
                lang,
                "Value {}",
                "값 {}",
                hbs_runs::person_answer_text_in(crate::model_language(lang), answer)
            ),
            hbs_ui::ui_format!(
                lang,
                "Origin {}",
                "출처 {}",
                hbs_schema::language::StatusWord::OperatorAnswer.label_with(lang.labels())
            ),
        ]
        .join(" · ");
    }
    let mut parts = vec![
        event,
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
            j.origin.map_or_else(
                || {
                    hbs_schema::language::StatusWord::Unknown
                        .label_with(lang.labels())
                        .to_owned()
                },
                |v| origin(lang, v, j.computed_from.as_deref())
            )
        ),
    ];
    let clock = j
        .clock
        .map(|v| clock(lang, v))
        .unwrap_or(lang.label("Unknown clock", "시계 알 수 없음"));
    // Times read in their largest unit, exactly, with the clock beside them (FR-UXB-26).
    if let Some(w) = j.window {
        parts.push(hbs_ui::ui_format!(
            lang,
            "Record · Window {} · {clock}",
            "기록 · 창 {} · {clock}",
            span_text(lang, Some(w.start.0), w.end.0)
        ));
    }
    // The position word of ux 3's position axis, `측정` / `Measurement` (FX-UI3; the `let` row's
    // word too), on the evidence's interval and clock.
    if let Some(t) = j.evidence {
        parts.push(format!(
            "{} · {} · {clock}",
            hbs_schema::language::StatusWord::Measurement.label_with(lang.labels()),
            span_text(lang, t.earliest.map(|v| v.0), t.latest.0)
        ));
    }
    parts.push(hbs_ui::ui_format!(lang, "Samples {}", "표본 {}", j.samples));
    parts.push(match j.gap {
        Some(v) => hbs_ui::ui_format!(
            lang,
            "Record · Longest gap {} · {clock}",
            "기록 · 가장 긴 간격 {} · {clock}",
            nanos_text(v)
        ),
        None => lang
            .label("Longest gap unknown", "가장 긴 간격 알 수 없음")
            .to_owned(),
    });
    if let Some(v) = j.hold {
        parts.push(hbs_ui::ui_format!(
            lang,
            "Record · Hold {} · {clock}",
            "기록 · 유지 {} · {clock}",
            nanos_text(v)
        ));
    }
    if let Some(v) = j.through {
        parts.push(hbs_ui::ui_format!(
            lang,
            "Record · Barrier {} · {clock}",
            "기록 · 장벽 {} · {clock}",
            nanos_text(v.0)
        ));
    }
    // A line of a slot (record version 6, ADR 0067; package SLOT-G): the place of a line of an
    // ordered expectation, `2번째 사건`, and how late an end read asked, `끝 읽기 · E 뒤 2 ms에
    // 요청`. They change no verdict.
    if let Some(k) = j.ordinal {
        parts.push(hbs_runs::event_ordinal_text_in(
            crate::model_language(lang),
            k,
        ));
    }
    if let Some(late) = j.read_late {
        parts.push(hbs_runs::end_read_late_text_in(
            crate::model_language(lang),
            late,
        ));
    }
    for n in &j.notes {
        parts.push(match n {
            VerdictNote::StimulusUnconfirmed => {
                hbs_schema::language::StatusWord::StimulusUnconfirmed
                    .label_with(lang.labels())
                    .to_owned()
            }
            // A line of a slot that did not keep its time (ADR 0067): the warning beside the
            // verdict.
            VerdictNote::SlotOverrun => hbs_schema::language::StatusWord::SlotTimeOverrun
                .label_with(lang.labels())
                .to_owned(),
        });
    }
    parts.join(" · ")
}
/// A recorded count of nanoseconds in its largest unit, exact (FR-UXB-26).
pub(crate) fn nanos_text(nanos: u64) -> String {
    hbs_runs::time_text::nanos_text(nanos)
}
/// A recorded span `from..to`, both ends in the unit of the later one. An unknown start is
/// `알 수 없음`, not zero.
pub(crate) fn span_text(lang: hbs_ui::UiLanguage, from: Option<u64>, to: u64) -> String {
    use hbs_runs::time_text::{number_in, unit_for};
    let unit = unit_for(to.max(from.unwrap_or(0)));
    let start = from.map_or_else(
        || {
            hbs_schema::language::StatusWord::Unknown
                .label_with(lang.labels())
                .to_owned()
        },
        |n| number_in(n, unit),
    );
    format!("{start}..{} {}", number_in(to, unit), unit.symbol)
}
/// Where a recorded line is: the file that holds it and its line (FR-UXB-26). A file the
/// record does not settle is said to be unknown.
pub(crate) fn line_place(lang: hbs_ui::UiLanguage, file: Option<&str>, line: u32) -> String {
    let file = file.unwrap_or(lang.label("File unknown", "파일 알 수 없음"));
    hbs_ui::ui_format!(lang, "{file} · line {line}", "{file} · {line}줄")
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
        ManualOutcome::Requested => hbs_schema::language::StatusWord::Requested
            .label_with(lang.labels())
            .into(),
        ManualOutcome::Issued { outcome, detail: d } => d.as_ref().map_or_else(
            || hbs_ui::debug_display::manual_outcome_in(lang, outcome.as_str()),
            |d| {
                format!(
                    "{} · {}",
                    hbs_ui::debug_display::manual_outcome_in(lang, outcome.as_str()),
                    detail(lang, d)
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
        "Record · event {n} · {} · {kind} {}.{}({args}) · {outcome} · {pos} · {} clock {}",
        "기록 · 사건 {n} · {} · {kind} {}.{}({args}) · {outcome} · {pos} · {} 시계 {}",
        source(lang, src),
        m.role.as_str(),
        name.as_str(),
        clock(lang, m.clock),
        nanos_text(m.at.0)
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

fn quantity(lang: hbs_ui::UiLanguage, q: &hbs_record::LineQuantity) -> String {
    match q {
        hbs_record::LineQuantity::Known(q) => {
            value(lang, &LineValue::Known(Value::Quantity(q.clone())))
        }
        hbs_record::LineQuantity::UnknownUnit(u) => value(lang, &LineValue::UnknownUnit(u.clone())),
    }
}
/// The pack state the record header wrote, in the words of ux 3 (FR-UXB-9). A state this
/// version does not know keeps its spelling.
pub(crate) fn pack_state(lang: hbs_ui::UiLanguage, state: &str) -> (String, Icon) {
    let (word, icon) = match state {
        "product" => (
            lang.label("Product location (verified)", "제품 자리(확인됨)"),
            Icon::Info,
        ),
        "enabled" => (lang.label("Explicitly permitted", "명시 허용"), Icon::Info),
        "product_unverified" => (
            lang.label("Product location (unverified)", "제품 자리(미검증)"),
            Icon::Warning,
        ),
        "not_enabled" => (lang.label("Not permitted", "허용 안 됨"), Icon::Warning),
        "changed" => (
            lang.label("Changed since approval", "허용 뒤 바뀜"),
            Icon::Warning,
        ),
        "development" => (lang.label("In development", "개발 중"), Icon::Warning),
        other => {
            return (
                hbs_ui::ui_format!(
                    lang,
                    "Value unknown to this version {other}",
                    "이 버전이 모르는 값 {other}"
                ),
                Icon::Warning,
            );
        }
    };
    (word.to_owned(), icon)
}
fn flag(lang: hbs_ui::UiLanguage, flag: &str) -> String {
    match flag {
        "debug" => lang.label("Debug run", "디버그 실행").into(),
        "manual_intervention" => hbs_schema::language::StatusWord::ManualIntervention
            .label_with(lang.labels())
            .into(),
        "development_pack" => lang.label("Pack in development", "개발 중인 팩").into(),
        other => hbs_ui::ui_format!(
            lang,
            "Value unknown to this version {other}",
            "이 버전이 모르는 값 {other}"
        ),
    }
}
fn selection_value(lang: hbs_ui::UiLanguage, s: &hbs_record::RunSelection) -> String {
    if s.is_empty() {
        return lang.label("Every test", "모든 테스트").into();
    }
    let mut parts = Vec::new();
    if !s.tests.is_empty() {
        parts.push(hbs_ui::ui_format!(
            lang,
            "Test {}",
            "테스트 {}",
            s.tests.join(", ")
        ));
    }
    if !s.tags.is_empty() {
        parts.push(hbs_ui::ui_format!(
            lang,
            "Tag {}",
            "태그 {}",
            s.tags
                .iter()
                .map(|t| t.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    parts.join(" · ")
}
fn flags_value(lang: hbs_ui::UiLanguage, h: &hbs_record::Header) -> String {
    if h.flags.is_empty() {
        lang.label("None", "없음").into()
    } else {
        h.flags
            .iter()
            .map(|f| flag(lang, f))
            .collect::<Vec<_>>()
            .join(", ")
    }
}
fn profile_path(h: &hbs_record::Header) -> Option<&str> {
    h.inputs
        .iter()
        .find(|i| i.kind == hbs_record::InputKind::Dut && i.input == h.dut.input)
        .map(|i| i.path.as_str())
}
/// The row of who started the run, when the record header says an AI operation did (contract
/// 59, 8; ux 3 「시작 · AI 에이전트」): the words of `hbs_record`'s
/// `StartedByRecord::text_in`, the one wording the run panel's row and `hbs export`'s note
/// share (package FU-GB): `시작 · AI 에이전트 · <이름> · <승인>`, or `시작 · 이 버전이 모르는 값
/// <원문>` for a member this version does not read (FB-2). Info, and Warning when the operation
/// proceeded without approval (`StartedByRecord::warns`). Only the icon is the view's.
pub(crate) fn started_by(
    lang: hbs_ui::UiLanguage,
    by: &hbs_record::started_by::StartedByRecord,
) -> (String, Icon) {
    let icon = if by.warns() {
        Icon::Warning
    } else {
        Icon::Info
    };
    (by.text_in(crate::model_language(lang)), icon)
}
/// The run's context from its record header, one line each (FR-UXB-9): the DUT profile, the
/// test files, the selection, the flags, and every pack with the state it was used in. Last,
/// who started the run when an AI operation did (contract 59, 8): no row when the header does
/// not say so, neither a person nor the command line.
pub(crate) fn run_context(
    lang: hbs_ui::UiLanguage,
    h: &hbs_record::Header,
) -> Vec<crate::record::HeaderFact> {
    use crate::record::HeaderFact;
    let dut = h.dut.name.as_str();
    let profile = match profile_path(h) {
        Some(path) => format!("{dut} · {path}"),
        None => dut.to_owned(),
    };
    let mut lines = vec![HeaderFact::new(
        lang.label("DUT profile", "DUT 프로필"),
        profile,
        Icon::Info,
    )];
    for input in h
        .inputs
        .iter()
        .filter(|i| i.kind == hbs_record::InputKind::Test)
    {
        lines.push(HeaderFact::new(
            lang.label("Test file", "테스트 파일"),
            input.path.clone(),
            Icon::File,
        ));
    }
    // A run suite (record version 5, ADR 0058): its name and its stop policy, the verdict words
    // that stop it, or none (it runs to the end).
    if let Some(suite) = &h.suite {
        lines.push(HeaderFact::new(
            lang.label("Run suite", "실행 묶음"),
            suite.name.as_str().to_owned(),
            Icon::Info,
        ));
        let model = crate::model_language(lang);
        let words: Vec<&str> = suite
            .stop_on
            .iter()
            .map(|word| {
                let kind = match word {
                    hbs_schema::StopOn::Fail => hbs_schema::VerdictKind::Fail,
                    hbs_schema::StopOn::Inconclusive => hbs_schema::VerdictKind::Inconclusive,
                    hbs_schema::StopOn::Error => hbs_schema::VerdictKind::Error,
                };
                hbs_runs::verdict_word_in(model, kind)
            })
            .collect();
        lines.push(HeaderFact::new(
            lang.label("Stop policy", "중단 정책"),
            if words.is_empty() {
                lang.label("None", "없음").to_owned()
            } else {
                words.join(", ")
            },
            Icon::Info,
        ));
    }
    lines.push(HeaderFact::new(
        lang.label("Selection", "선택"),
        selection_value(lang, &h.selection),
        Icon::Info,
    ));
    lines.push(HeaderFact::new(
        lang.label("Flags", "플래그"),
        flags_value(lang, h),
        if h.flags.is_empty() {
            Icon::Info
        } else {
            Icon::Warning
        },
    ));
    for item in &h.packs {
        lines.push(match item {
            hbs_record::PackItem::Pack(p) => {
                let (word, icon) = pack_state(lang, &p.state);
                HeaderFact::new(
                    lang.label("Pack", "팩"),
                    format!("{} {} · {word}", p.id.as_str(), p.version),
                    icon,
                )
            }
            hbs_record::PackItem::NotRead { place } => HeaderFact::new(
                lang.label("Pack location", "팩 자리"),
                hbs_ui::ui_format!(lang, "{} · Not read", "{} · 읽지 않음", place.as_str()),
                Icon::Info,
            ),
        });
    }
    if let Some(by) = &h.started_by {
        // The record's words are one phrase (`시작 · AI 에이전트 · <이름> · <승인>`): the line
        // says them whole, not cut again at a separator into a key (BB3-UI F9).
        let (text, icon) = started_by(lang, by);
        lines.push(HeaderFact::line(text, icon));
    }
    lines
}
/// The history row's short form of the same context: DUT, test file names, selection, the
/// flags when there are any and each pack that was not permitted as it was used. At its end,
/// who started the run when an AI operation did (contract 59, 8).
/// The date and the minute of a record's start time as the history row shows them (contract
/// change UXR-C2, `ux.md` 7): `YYYY-MM-DD hh:mm` from the header's `YYYYMMDDThhmmssZ`. A time of
/// another form is shown as written: never another time in its place.
pub(crate) fn history_time(utc: &str) -> String {
    let digits = |range: std::ops::Range<usize>| {
        utc.get(range)
            .filter(|part| part.bytes().all(|b| b.is_ascii_digit()))
    };
    match (
        digits(0..4),
        digits(4..6),
        digits(6..8),
        utc.as_bytes().get(8),
        digits(9..11),
        digits(11..13),
    ) {
        (Some(year), Some(month), Some(day), Some(b'T'), Some(hour), Some(minute)) => {
            format!("{year}-{month}-{day} {hour}:{minute}")
        }
        _ => utc.to_owned(),
    }
}

/// The test file of a record's history row (contract change UXR-C2, `ux.md` 7): a run suite's
/// suite file name; else the first test file's name, with `외 {n}개` / `and {n} more` for the
/// other test files. `None` when the header names no test file.
pub(crate) fn history_file(lang: hbs_ui::UiLanguage, h: &hbs_record::Header) -> Option<String> {
    history_file_of(lang, h.inputs.iter().map(|i| (i.kind, i.path.as_str())))
}

/// [`history_file`] of the header's inputs as `(kind, path)`, in their order.
pub(crate) fn history_file_of<'a>(
    lang: hbs_ui::UiLanguage,
    inputs: impl Iterator<Item = (hbs_record::InputKind, &'a str)> + Clone,
) -> Option<String> {
    let name = |path: &str| {
        std::path::Path::new(path)
            .file_name()
            .map_or_else(|| path.to_owned(), |n| n.to_string_lossy().into_owned())
    };
    if let Some((_, suite)) = inputs
        .clone()
        .find(|(kind, _)| *kind == hbs_record::InputKind::Suite)
    {
        return Some(name(suite));
    }
    let mut tests = inputs.filter(|(kind, _)| *kind == hbs_record::InputKind::Test);
    let first = name(tests.next()?.1);
    let more = tests.count();
    Some(if more == 0 {
        first
    } else {
        hbs_ui::ui_format!(lang, "{first} and {more} more", "{first} 외 {more}개")
    })
}

pub(crate) fn run_summary(lang: hbs_ui::UiLanguage, h: &hbs_record::Header) -> String {
    let mut parts = vec![format!("DUT {}", h.dut.name.as_str())];
    for input in h
        .inputs
        .iter()
        .filter(|i| i.kind == hbs_record::InputKind::Test)
    {
        let name = std::path::Path::new(&input.path)
            .file_name()
            .map_or_else(|| input.path.clone(), |n| n.to_string_lossy().into_owned());
        parts.push(name);
    }
    parts.push(format!(
        "{} · {}",
        lang.label("Selection", "선택"),
        selection_value(lang, &h.selection)
    ));
    if !h.flags.is_empty() {
        parts.push(format!(
            "{} · {}",
            lang.label("Flags", "플래그"),
            flags_value(lang, h)
        ));
    }
    for item in &h.packs {
        if let hbs_record::PackItem::Pack(p) = item {
            let (word, icon) = pack_state(lang, &p.state);
            if icon == Icon::Warning {
                parts.push(hbs_ui::ui_format!(
                    lang,
                    "Pack {} · {word}",
                    "팩 {} · {word}",
                    p.id.as_str()
                ));
            }
        }
    }
    if let Some(by) = &h.started_by {
        parts.push(started_by(lang, by).0);
    }
    parts.join(" · ")
}
fn limit_rule(lang: hbs_ui::UiLanguage, r: &hbs_record::LimitRefusal) -> String {
    use hbs_record::LimitRefusal::*;
    match r {
        AboveMax(n) => hbs_ui::ui_format!(
            lang,
            "Above maximum · {} · {} > {} · {}",
            "최대 초과 · {} · {} > {} · {}",
            n.limit,
            quantity(lang, &n.got),
            quantity(lang, &n.bound),
            n.from
        ),
        BelowRatingMin(n) => hbs_ui::ui_format!(
            lang,
            "Below rated minimum · {} · {} < {} · {}",
            "정격 하한 미만 · {} · {} < {} · {}",
            n.limit,
            quantity(lang, &n.got),
            quantity(lang, &n.bound),
            n.from
        ),
        Negative {
            limit_kind,
            got,
            from,
        } => hbs_ui::ui_format!(
            lang,
            "Negative value · {} · {} · {from}",
            "음수 값 · {} · {} · {from}",
            limit_kind.as_str(),
            quantity(lang, got)
        ),
        Incomparable {
            limit_kind,
            got,
            from,
        } => hbs_ui::ui_format!(
            lang,
            "Not comparable with the limit · {} · {} · {from}",
            "한계와 견줄 수 없음 · {} · {} · {from}",
            limit_kind.as_str(),
            value(lang, got)
        ),
    }
}
/// Why the guard refused a call: the rule and its values for a limit refusal, and the
/// recorded spelling with its facts for the others (FR-GAP-7).
pub(crate) fn refusal(lang: hbs_ui::UiLanguage, e: &hbs_record::RefusalError) -> String {
    use hbs_record::RefusalError::*;
    match e {
        LimitRefused(rules) => rules
            .iter()
            .map(|r| limit_rule(lang, r))
            .collect::<Vec<_>>()
            .join(" · "),
        LimitUnbound(notes) => hbs_ui::ui_format!(
            lang,
            "No limit bound · {}",
            "한계가 묶이지 않음 · {}",
            notes
                .iter()
                .map(|n| format!("{} · {}", n.limit_kind.as_str(), n.from))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        PreconditionUnverified { reading, cause } => hbs_ui::ui_format!(
            lang,
            "Precondition unverified · {} · {}",
            "사전 조건 확인 불가 · {} · {}",
            reading.as_str(),
            cause.as_str()
        ),
        EffectRefused { effect } => hbs_ui::ui_format!(
            lang,
            "Effect not allowed on this target · {}",
            "이 대상에서 허용되지 않는 효과 · {}",
            effect.as_str()
        ),
        GroupNotOffered { group } => hbs_ui::ui_format!(
            lang,
            "Group not offered by the endpoint · {}",
            "끝점이 알리지 않은 그룹 · {}",
            group.as_str()
        ),
        // A refusal this version does not know: its recorded spelling and the one form of
        // `ux.md` 3 (`이 버전이 모르는 값 {Debug}`, the `Debug` exception of `ux.md` 13.2).
        other => format!(
            "{} · {} {other:?}",
            other.as_str(),
            hbs_schema::language::StatusWord::ValueUnknownToThisVersion.label_with(lang.labels())
        ),
    }
}
/// How many bytes of a torn record line its row shows. The line can be as long as a record line
/// may be (4 MiB); the row gives its number and byte count and the start of its bytes.
pub(crate) const TORN_SHOWN_BYTES: usize = 96;
/// The row of a record's torn last line (judgment D-11): its file and record line number, its
/// byte count, and its bytes as received, up to [`TORN_SHOWN_BYTES`]: as text when they are
/// UTF-8 (control characters escaped), else as hex.
pub(crate) fn torn_line(lang: hbs_ui::UiLanguage, line: &hbs_runs::TornRecordLine) -> String {
    let shown = &line.raw[..line.raw.len().min(TORN_SHOWN_BYTES)];
    let text = match std::str::from_utf8(shown) {
        Ok(text) => escaped(text),
        // A shortened prefix may end inside a character the rest of the line completes.
        Err(e) if e.error_len().is_none() && shown.len() < line.raw.len() => {
            escaped(std::str::from_utf8(&shown[..e.valid_up_to()]).unwrap_or_default())
        }
        Err(_) => shown
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<Vec<_>>()
            .join(" "),
    };
    let bytes = if shown.len() < line.raw.len() {
        let first = crate::bytes_text(lang, shown.len() as u64);
        hbs_ui::ui_format!(lang, "first {first} · {text}", "처음 {first} · {text}")
    } else {
        text
    };
    hbs_ui::ui_format!(
        lang,
        "Torn last line · {} · line {} · {} · {bytes}",
        "찢긴 마지막 줄 · {} · {}행 · {} · {bytes}",
        line.path.display(),
        line.number,
        crate::bytes_text(lang, line.raw.len() as u64)
    )
}
/// `text` with its control characters written as `\u{…}`, so a row stays one line.
fn escaped(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_control() {
                c.escape_unicode().to_string()
            } else {
                c.to_string()
            }
        })
        .collect()
}
/// A stop a person asked for and the engine accepted (judgment D-1), as `hbs run` names it: its
/// word, where the engine found the run (the file and the line, or `위치 없음` when no test or
/// file scope stood), and when, on the record's clock.
pub(crate) fn stop(
    lang: hbs_ui::UiLanguage,
    record: &hbs_runs::RunResults,
    stop: &hbs_record::StopEvent,
) -> String {
    let word = hbs_runs::stop_text_in(crate::model_language(lang), stop.kind);
    end_row(
        lang,
        record,
        word,
        stop.step.as_ref(),
        stop.at.0,
        stop.clock,
    )
}
/// An end of the run without a line of its own (record version 3, a `run_end` line; FX-END,
/// FX-UI3), as a stop's row: its word (`hbs_cli.md` 7.6, `hbs_runs::not_run_text_in`), where it
/// found the run or `위치 없음`, and when, on the record's clock:
/// `안전 상태로 · two.hbt · 12줄 · 기록 · 3 ms · 가상`.
pub(crate) fn run_end(
    lang: hbs_ui::UiLanguage,
    record: &hbs_runs::RunResults,
    end: &hbs_record::RunEndEvent,
) -> String {
    let word = hbs_runs::not_run_text_in(crate::model_language(lang), end.reason);
    end_row(lang, record, &word, end.step.as_ref(), end.at.0, end.clock)
}
/// The stop of a run suite (record version 5, the `suite_stop` line; ADR 0058): its word and
/// the verdict that stopped it, where and when, as an end's row: `묶음 중단 · 실패 ·
/// fail_current.hbt · 3줄 · 기록 · 1 s · 가상`.
pub(crate) fn suite_stop(
    lang: hbs_ui::UiLanguage,
    record: &hbs_runs::RunResults,
    stop: &hbs_record::version5::SuiteStopEvent,
) -> String {
    let word = hbs_runs::suite_stop_text_in(crate::model_language(lang), stop.verdict);
    end_row(lang, record, &word, Some(&stop.step), stop.at.0, stop.clock)
}
/// The row of an end the record names: `<word> · <place> · 기록 · <at> · <clock>`.
fn end_row(
    lang: hbs_ui::UiLanguage,
    record: &hbs_runs::RunResults,
    word: &str,
    step: Option<&hbs_schema::StepRef>,
    at: u64,
    on: ClockName,
) -> String {
    let place = step.map_or_else(
        || lang.label("No position", "위치 없음").to_owned(),
        |step| {
            let file = crate::record::file_name(record, &step.input);
            line_place(lang, file.as_deref(), step.line)
        },
    );
    hbs_ui::ui_format!(
        lang,
        "{word} · {place} · Record · {} · {}",
        "{word} · {place} · 기록 · {} · {}",
        nanos_text(at),
        clock(lang, on)
    )
}
/// A node error or a refused call, with the record line, its step line and its cause.
pub(crate) fn problem(lang: hbs_ui::UiLanguage, p: &hbs_runs::RecordedProblem) -> String {
    match p {
        hbs_runs::RecordedProblem::NodeError {
            number,
            source: s,
            event,
        } => {
            let mut text = hbs_ui::ui_format!(
                lang,
                "Node error · line {} · {} · {} · Record · event {number} · {}",
                "노드 오류 · {}줄 · {} · {} · 기록 · 사건 {number} · {}",
                event.step.line,
                event.phase.as_str(),
                detail(lang, &event.cause),
                source(lang, *s)
            );
            if let Some(v) = &event.value {
                text.push_str(&hbs_ui::ui_format!(
                    lang,
                    " · value {}",
                    " · 값 {}",
                    value(lang, v)
                ));
            }
            text
        }
        hbs_runs::RecordedProblem::Refused {
            number,
            source: s,
            action,
            refusal: why,
        } => hbs_ui::ui_format!(
            lang,
            "Guard refused · line {} · {}.{} · {} · Record · event {number} · {}",
            "가드 거부 · {}줄 · {}.{} · {} · 기록 · 사건 {number} · {}",
            action.step.line,
            action.role.as_str(),
            action.verb.as_str(),
            refusal(lang, why),
            source(lang, *s)
        ),
    }
}

#[cfg(test)]
#[path = "../tests/results/words.rs"]
mod tests;
