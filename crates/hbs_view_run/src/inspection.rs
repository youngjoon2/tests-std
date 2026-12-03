//! The live inspection of a debug halt in the run panel (FX-LIVE: FR-GAP-5, FR-UXB-1; design 8
//! "실시간 들여다보기", UC-5.4 flow 2): what the run holds and the line that took it, the state of
//! its debugger targets, its armed observers, and the role readings of the run's monitor with
//! their origin, source and age. Only at a halt: a run that goes on shows none of it (its values
//! could be stale the moment they are drawn). Made when the panel's snapshot changes, never
//! while drawing.
use gpui::SharedString;
use hbs_runs::{
    DebugChanged, HeldBy, HeldEntry, HeldKind, Inspection, Known, ManualCompletion, ObserverEntry,
    ObserverMode, Phase, RunTarget, RunView, TargetEntry,
};
use hbs_schema::{ClockName, Nanos};
use hbs_station::{
    EvidenceValue, StationSnapshot,
    monitor::{MonitorOf, MonitorReading, MonitorSnapshot},
};
use hbs_ui::{UiLanguage, icons::Icon};
use hbs_workspace::scenario_file::RegistrySnapshot;
use std::{collections::BTreeMap, sync::Arc};

/// How many rows of each kind (held resources, targets, observers, role readings) the panel
/// shows at a halt [출발점]; the rest, with what the engine counted past its own bound, are
/// counted in one row. The panel's rows are not a virtual list (as `END_FACTS_MAX`). A code
/// constant (RS-5), not a setting.
pub const INSPECTION_ROWS_MAX: usize = 8;

/// The verification evidence of each bench reading `(role, reading)` of a bench run: the
/// station's one finder (`hbs_station::monitor::bench_readings`, as the monitor's rows) over the
/// observation of the run's own connection and the registry the host gave (FU-RUN2). A role
/// typed twice keeps its last type's readings, as in the monitor. Empty for a simulation run
/// (its values have no verification level), without the registry, and without an observation
/// of that connection: no level is guessed.
type Levels<'a> = BTreeMap<(&'a str, &'a str), Option<&'a EvidenceValue>>;

fn bench_levels<'a>(
    run: &RunView,
    station: &'a StationSnapshot,
    registry: Option<&'a RegistrySnapshot>,
) -> Levels<'a> {
    let RunTarget::Bench { session } = &run.request.target else {
        return Levels::new();
    };
    let report = station
        .bench
        .observation
        .as_deref()
        .filter(|report| report.session == *session);
    let (Some(report), Some(registry)) = (report, registry) else {
        return Levels::new();
    };
    hbs_station::monitor::bench_readings(report, &registry.registry)
        .map(|r| ((r.role, r.reading.name.as_str()), r.verification))
        .collect()
}

/// The evidence `levels` holds for `r`'s role and reading; `None` when it holds none.
fn level_of<'a>(levels: &Levels<'a>, r: &MonitorReading) -> Option<&'a EvidenceValue> {
    levels
        .get(&(r.role.as_str(), r.reading.as_str()))
        .copied()
        .flatten()
}

/// The lines of the inspection of `run`'s halt, with their icons; empty while the run is not
/// halted, has ended, or its start did not ask for the inspection. `registry` is the host's
/// (`RunPanel::set_registry`).
#[derive(Default)]
pub(crate) struct InspectionView {
    pub lines: Arc<[(SharedString, Icon)]>,
    pub readings: Vec<[SharedString; 5]>,
    pub first_reading: usize,
    pub target_source: SharedString,
    pub unknown_targets: Vec<(usize, SharedString)>,
}

pub(crate) fn lines(
    lang: UiLanguage,
    run: &RunView,
    station: &StationSnapshot,
    registry: Option<&RegistrySnapshot>,
) -> InspectionView {
    let Some(debug) = run.debug.as_deref().filter(|_| run.phase != Phase::Ended) else {
        return InspectionView::default();
    };
    let halted = matches!(&debug.state, Known::Known(state) if state.is_halt());
    let (true, Some(inspection)) = (halted, &debug.inspection) else {
        return InspectionView::default();
    };
    let levels = bench_levels(run, station, registry);
    let mut out = Vec::new();
    held_lines(lang, run, inspection, &mut out);
    let first_target = out.len();
    target_lines(lang, debug, inspection, &levels, &mut out);
    let unknown_targets = inspection
        .targets
        .iter()
        .take(INSPECTION_ROWS_MAX)
        .enumerate()
        .filter(|(_, t)| t.outcome.is_none() || t.state.is_none())
        .map(|(i, t)| (first_target + i, format!("{}.state", t.role).into()))
        .collect();
    observer_lines(lang, run, debug, inspection, &mut out);
    let first_reading = out.len();
    let readings = reading_lines(lang, run, debug, station, &levels, &mut out);
    InspectionView {
        lines: out.into(),
        readings,
        first_reading,
        target_source: match run.request.target {
            hbs_runs::RunTarget::Simulated => lang.label("Simulation", "시뮬레이션"),
            hbs_runs::RunTarget::Bench { .. } => lang.label("Bench", "벤치"),
        }
        .into(),
        unknown_targets,
    }
}

fn push(out: &mut Vec<(SharedString, Icon)>, text: String, icon: Icon) {
    out.push((text.into(), icon));
}

/// The rows of `items`, at most [`INSPECTION_ROWS_MAX`], then `<head> · n more` for the rest and
/// for the `omitted` the engine counted past its bound.
fn rows<T>(
    lang: UiLanguage,
    head: &str,
    items: &[T],
    omitted: u64,
    row: impl Fn(&T) -> (String, Icon),
    out: &mut Vec<(SharedString, Icon)>,
) {
    for item in items.iter().take(INSPECTION_ROWS_MAX) {
        let (text, icon) = row(item);
        push(out, text, icon);
    }
    let past = u64::try_from(items.len().saturating_sub(INSPECTION_ROWS_MAX)).unwrap_or(u64::MAX);
    let more = past.saturating_add(omitted);
    if more > 0 {
        push(
            out,
            hbs_ui::ui_format!(lang, "{head} · {more} more", "{head} · 그 밖에 {more}개"),
            Icon::Info,
        );
    }
}

fn unknown_word(lang: UiLanguage, raw: &str) -> String {
    format!(
        "{} {raw}",
        hbs_schema::language::StatusWord::ValueUnknownToThisVersion.label_with(lang.labels())
    )
}

fn held_lines(
    lang: UiLanguage,
    run: &RunView,
    inspection: &Inspection,
    out: &mut Vec<(SharedString, Icon)>,
) {
    let head = lang.label("Held resource", "잡고 있는 자원");
    if inspection.held.is_empty() && inspection.held_omitted == 0 {
        push(
            out,
            lang.label("No held resources", "잡고 있는 자원 없음")
                .into(),
            Icon::Info,
        );
        return;
    }
    rows(
        lang,
        head,
        &inspection.held,
        inspection.held_omitted,
        |entry| (held_text(lang, run, head, entry), Icon::Info),
        out,
    );
}

fn held_text(lang: UiLanguage, run: &RunView, head: &str, entry: &HeldEntry) -> String {
    let member = |value: &Option<String>| value.as_deref().unwrap_or_default().to_owned();
    let what = match &entry.kind {
        Known::Known(HeldKind::Pair) => hbs_ui::ui_format!(
            lang,
            "{} · state pair {} · released by {}",
            "{} · 상태 쌍 {} · 놓는 동작 {}",
            entry.role,
            member(&entry.pair),
            member(&entry.release)
        ),
        Known::Known(HeldKind::Release) => hbs_ui::ui_format!(
            lang,
            "{} · released by {}",
            "{} · 놓는 동작 {}",
            entry.role,
            member(&entry.release)
        ),
        Known::Known(HeldKind::Handle) => hbs_ui::ui_format!(
            lang,
            "handle {} · {}.{}",
            "핸들 {} · {}.{}",
            member(&entry.handle),
            entry.role,
            member(&entry.stream)
        ),
        Known::Unrecognized(raw) => format!("{} · {}", unknown_word(lang, raw), entry.role),
    };
    let by = match &entry.by {
        Known::Known(HeldBy::Test) => "test".to_owned(),
        Known::Known(HeldBy::File) => lang.label("file scope", "파일 범위").to_owned(),
        Known::Known(HeldBy::Manual) => lang.label("manual operation", "수동 조작").to_owned(),
        Known::Unrecognized(raw) => unknown_word(lang, raw),
    };
    match &entry.step {
        Some(step) => format!(
            "{head} · {what} · {by} · {}",
            crate::line_place(lang, &run.request, step)
        ),
        None => format!("{head} · {what} · {by}"),
    }
}

fn target_lines(
    lang: UiLanguage,
    debug: &DebugChanged,
    inspection: &Inspection,
    levels: &Levels<'_>,
    out: &mut Vec<(SharedString, Icon)>,
) {
    let head = lang.label("Target state", "타깃 상태");
    if inspection.targets.is_empty() && inspection.targets_omitted == 0 {
        push(
            out,
            hbs_ui::ui_format!(
                lang,
                "{head} · Unavailable (no debugger role in this run)",
                "{head} · 쓸 수 없음(이 실행에 디버거 역할 없음)"
            ),
            Icon::Warning,
        );
        return;
    }
    rows(
        lang,
        head,
        &inspection.targets,
        inspection.targets_omitted,
        |target| {
            let (text, icon) = target_text(lang, debug, levels, target);
            (format!("{head} · {} · {text}", target.role), icon)
        },
        out,
    );
}

/// What the run knows of a target: the last `state` it read, or why it knows none.
fn target_text(
    lang: UiLanguage,
    debug: &DebugChanged,
    levels: &Levels<'_>,
    target: &TargetEntry,
) -> (String, Icon) {
    let unknown = hbs_schema::language::StatusWord::Unknown.label_with(lang.labels());
    match (&target.outcome, &target.state) {
        (None, _) => (
            hbs_ui::ui_format!(
                lang,
                "{unknown} · not read in this run",
                "{unknown} · 이 실행에서 읽지 않음"
            ),
            Icon::Warning,
        ),
        (Some(_), Some(state)) => (
            reading_text(lang, debug, None, state, level_of(levels, state)),
            Icon::Info,
        ),
        (Some(outcome), None) => (
            hbs_ui::ui_format!(
                lang,
                "{unknown} · last read {}",
                "{unknown} · 마지막 읽기 {}",
                outcome_text(lang, outcome)
            ),
            Icon::Warning,
        ),
    }
}

/// The words of a read's outcome: the manual result axis of ux.md 3 (the record's meaning).
fn outcome_text(lang: UiLanguage, outcome: &Known<ManualCompletion>) -> String {
    use hbs_schema::language::StatusWord as W;
    let word = match outcome {
        Known::Known(ManualCompletion::Done) => W::Acknowledged,
        Known::Known(ManualCompletion::Failed) => W::Failed,
        Known::Known(ManualCompletion::Unknown) => W::Unknown,
        Known::Known(ManualCompletion::NotSent) => W::UnavailableCouldNotSend,
        Known::Known(ManualCompletion::GuardRefused) => W::UnavailableGuardRefused,
        Known::Known(ManualCompletion::DeviceRejected) => W::UnavailableDeviceRefused,
        Known::Known(ManualCompletion::AdapterRejected) => W::UnavailableDriverRefused,
        Known::Unrecognized(raw) => return unknown_word(lang, raw),
    };
    let text = word.label_with(lang.labels());
    match outcome {
        // A done read whose answer had no `state` field.
        Known::Known(ManualCompletion::Done) => {
            hbs_ui::ui_format!(lang, "{text} · no state field", "{text} · state 필드 없음")
        }
        _ => text.to_owned(),
    }
}

fn observer_lines(
    lang: UiLanguage,
    run: &RunView,
    debug: &DebugChanged,
    inspection: &Inspection,
    out: &mut Vec<(SharedString, Icon)>,
) {
    let head = lang.label("Armed observer", "준비된 관측자");
    if inspection.observers.is_empty() && inspection.observers_omitted == 0 {
        push(
            out,
            lang.label("No armed observers", "준비된 관측자 없음")
                .into(),
            Icon::Info,
        );
        return;
    }
    rows(
        lang,
        head,
        &inspection.observers,
        inspection.observers_omitted,
        |observer| (observer_text(lang, run, debug, head, observer), Icon::Info),
        out,
    );
}

fn observer_text(
    lang: UiLanguage,
    run: &RunView,
    debug: &DebugChanged,
    head: &str,
    o: &ObserverEntry,
) -> String {
    // The line's own words: the keywords of the test language.
    let mode = match &o.mode {
        Known::Known(mode) => match mode {
            ObserverMode::Expect => "expect",
            ObserverMode::Always => "always",
            ObserverMode::Never => "never",
            ObserverMode::WatchAlways => "watch always",
            ObserverMode::WatchNever => "watch never",
            ObserverMode::Let => "let",
            ObserverMode::WaitUntil => "wait until",
            ObserverMode::Ask => "ask",
            ObserverMode::ExpectAtEnd => "expect at end",
        }
        .to_owned(),
        Known::Unrecognized(raw) => unknown_word(lang, raw),
    };
    let since = match (o.from, &debug.at) {
        (Some(from), Some((clock, _))) => hbs_ui::ui_format!(
            lang,
            "judged from {} · {} clock",
            "판정 구간 시작 {} · {} 시계",
            hbs_runs::time_text::nanos_text(from.0),
            crate::debug_controls::clock_text(lang, clock)
        ),
        // Not near the fixed phrase `창 이전` (ux 3절, an event before its barrier): the line's
        // judging interval has not begun (the lead's judgment 2 of the fix round).
        _ => lang
            .label("window not yet open", "판정 구간 시작 전")
            .to_owned(),
    };
    format!(
        "{head} · {mode} · {}.{} · {} · {since}",
        o.role,
        o.reading,
        crate::line_place(lang, &run.request, &o.step)
    )
}

/// The monitor of the run: a simulation run's by its engine session, its id and the station's
/// run monitor number of its start (MON-FIX2: the ended run of the same id in the same engine
/// session holds the station's monitor until the run's first batch, and its values are not this
/// run's), a bench run's by its connection.
pub(super) fn monitor_of<'s>(
    run: &RunView,
    station: &'s StationSnapshot,
) -> Option<&'s MonitorSnapshot> {
    let of = match &run.request.target {
        RunTarget::Simulated => MonitorOf::Run {
            generation: run.generation,
            run: run.engine_run.as_deref()?,
            from: run.monitor_from,
        },
        RunTarget::Bench { session } => MonitorOf::Bench(*session),
    };
    station.monitor_of(&of).map(Arc::as_ref)
}

fn reading_lines(
    lang: UiLanguage,
    run: &RunView,
    debug: &DebugChanged,
    station: &StationSnapshot,
    levels: &Levels<'_>,
    out: &mut Vec<(SharedString, Icon)>,
) -> Vec<[SharedString; 5]> {
    let head = lang.label("Role reading", "역할 읽기");
    let monitor = monitor_of(run, station);
    let readings = monitor
        .map(MonitorSnapshot::last_readings)
        .unwrap_or_default();
    if readings.is_empty() {
        push(
            out,
            hbs_ui::ui_format!(
                lang,
                "{head} · Unavailable (no monitor values of this run)",
                "{head} · 쓸 수 없음(이 실행의 모니터 값 없음)"
            ),
            Icon::Warning,
        );
        return Vec::new();
    }
    let latest = monitor
        .and_then(|m| m.batches.back())
        .map(|b| (&b.clock, b.at));
    let mut cells = Vec::new();
    for r in readings.iter().take(INSPECTION_ROWS_MAX) {
        let key = format!("{}.{}.{}", r.role, r.reading, r.field);
        let verification = level_of(levels, r);
        let parts = hbs_station::monitor::reading_text_parts_in(
            crate::model_language(lang),
            r,
            verification,
        );
        push(
            out,
            format!(
                "{head} · {key} · {}",
                reading_text(lang, debug, latest, r, verification)
            ),
            Icon::Info,
        );
        let clock = crate::debug_controls::clock_text(lang, &r.clock);
        let time = r.interval.map_or_else(
            || lang.label("Interval unknown", "구간 알 수 없음").to_owned(),
            |i| {
                let start = i
                    .earliest
                    .map(|n| hbs_runs::time_text::nanos_text(n.0))
                    .unwrap_or_else(|| lang.label("Unknown", "알 수 없음").into());
                format!("{start}..{}", hbs_runs::time_text::nanos_text(i.latest.0))
            },
        );
        cells.push([
            key.into(),
            match &r.value {
                Some(EvidenceValue::Text(text)) => format!("{text:?}").into(),
                _ => parts.value.into(),
            },
            parts.origin.into(),
            parts.source.into(),
            format!("{clock} · {time}").into(),
        ]);
    }
    if readings.len() > cells.len() {
        let more = readings.len() - cells.len();
        push(
            out,
            hbs_ui::ui_format!(lang, "{head} · {more} more", "{head} · 그 밖에 {more}개"),
            Icon::Info,
        );
    }
    cells
}

/// A reading's value, origin, source and age. The age runs to the later of the halt's
/// observation time and the latest monitor batch's time on the reading's own clock; without one
/// on that clock it is unknown. `verification` is the evidence of the reading's capability
/// ([`bench_levels`]).
fn reading_text(
    lang: UiLanguage,
    debug: &DebugChanged,
    latest: Option<(&Known<ClockName>, Nanos)>,
    r: &MonitorReading,
    verification: Option<&EvidenceValue>,
) -> String {
    let now = [debug.at.as_ref().map(|(clock, at)| (clock, *at)), latest]
        .into_iter()
        .flatten()
        .filter(|(clock, _)| **clock == r.clock)
        .map(|(_, at)| at)
        .max();
    let age = now.and_then(|now| match &r.clock {
        Known::Known(clock) => r.age(*clock, now),
        Known::Unrecognized(_) => None,
    });
    let age = match age {
        Some(age) => hbs_ui::ui_format!(
            lang,
            "Age {} · {} clock",
            "나이 {} · {} 시계",
            hbs_runs::time_text::nanos_text(age.0),
            crate::debug_controls::clock_text(lang, &r.clock)
        ),
        None => hbs_ui::ui_format!(
            lang,
            "Age {}",
            "나이 {}",
            hbs_schema::language::StatusWord::Unknown.label_with(lang.labels())
        ),
    };
    // The value, origin and source as the monitor's rows say them (FU-RUN), a bench driver's
    // value with the level of its capability on its role's device (FU-RUN2).
    format!(
        "{} · {age}",
        hbs_station::monitor::reading_text_in(crate::model_language(lang), r, verification)
    )
}
