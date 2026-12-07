//! The live inspection of a debug halt in the run panel (FX-LIVE: FR-GAP-5, FR-UXB-1; design 8
//! "실시간 들여다보기", UC-5.4 flow 2): what the run holds and the line that took it, the state of
//! its debugger targets, its armed observers, and the role readings of the run's monitor with
//! their origin, source and age. Only at a halt: a run that goes on shows none of it (its values
//! could be stale the moment they are drawn). Made when the panel's snapshot changes, never
//! while drawing.
use gpui::SharedString;
use hbs_runs::{
    BindingEntry, BindingKind, BindingState, DebugChanged, DebugState, HeldBy, HeldEntry, HeldKind,
    Inspection, Known, ManualCompletion, MissingWhy, ObserverEntry, ObserverMode, Phase, RunTarget,
    RunView, StopCause, StoppedBy, StoppedVerdict, TargetEntry,
};
use hbs_schema::{ClockName, Nanos, StepRef};
use hbs_station::{
    EvidenceValue, StationSnapshot,
    monitor::{MonitorOf, MonitorReading, MonitorSnapshot},
};
use hbs_ui::{UiLanguage, icons::Icon};
use hbs_workspace::{RunTexts, scenario_file::RegistrySnapshot};
use std::{collections::BTreeMap, sync::Arc};

/// How many rows of each kind (held resources, targets, observers, role readings) the panel
/// shows at a halt [출발점]; the rest, with what the engine counted past its own bound, are
/// counted in one row. The panel's rows are not a virtual list (as `END_FACTS_MAX`). A code
/// constant (RS-5), not a setting.
pub const INSPECTION_ROWS_MAX: usize = 8;

/// How many names of a halt's place the panel shows (UXR-W3J): all the engine sends, which is
/// at most its bound; the engine's count past it is one row `외 {n}개`. A code constant (RS-5).
pub const NAME_ROWS_MAX: usize = hbs_runs::INSPECTION_ENTRIES_MAX;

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
/// (`RunPanel::set_registry`); `texts` is the source the run ran, `None` while it is read.
#[derive(Default)]
pub(crate) struct InspectionView {
    pub lines: Arc<[(SharedString, Icon)]>,
    pub readings: Vec<[SharedString; 5]>,
    pub first_reading: usize,
    pub target_source: SharedString,
    pub unknown_targets: Vec<(usize, SharedString)>,
    /// UXR-W3J: how many of the first lines are the section `멈춘 까닭`, drawn at the top of the
    /// tab above the readings table.
    pub stop_rows: usize,
    /// UXR-T1: the lines that are the table of the section `이름`, from its head; empty when the
    /// section is one line (no names, or the engine reported none).
    pub name_lines: std::ops::Range<usize>,
    /// UXR-T1: the rows of the sections `멈춘 까닭` and `이름`, in their order.
    pub rows: Arc<[InspectRow]>,
    /// UXR-T1: what each section counts past its bound (`외 {n}개`).
    pub more: InspectMore,
}

/// What the sections `멈춘 까닭` and `이름` count past their bounds (`외 {n}개`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct InspectMore {
    pub stop: Option<SharedString>,
    pub names: Option<SharedString>,
}

/// Which row of a halt's inspection a row is ([`InspectRow`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InspectRowKind {
    /// What stopped the halt: the cause and the line, one cell.
    Stop,
    /// A verdict line that made the stop: verdict and reason, expected, observed, origin,
    /// source, clock with interval, line.
    Verdict,
    /// A name of the halt's place: name with kind, value, origin, source, line.
    Name,
}

/// One row of the sections `멈춘 까닭` and `이름` of a halt (package UXR-T1, `ux.md` 7.2), made in
/// [`crate::RunPanel::show`] from what the engine sent and, for the expected column, the source
/// the run ran.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InspectRow {
    pub kind: InspectRowKind,
    /// The cells, by the columns of the row's kind. A name without a value has no origin: that
    /// cell is empty and its value cell says why.
    pub cells: Arc<[SharedString]>,
    /// The whole row in one line: its tooltip, and what Ctrl+C copies.
    pub text: SharedString,
    /// The line of the row; `None` when the engine gave none.
    pub step: Option<StepRef>,
}

pub(crate) fn lines(
    lang: UiLanguage,
    run: &RunView,
    station: &StationSnapshot,
    registry: Option<&RegistrySnapshot>,
    texts: Option<&RunTexts>,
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
    let mut rows = Vec::new();
    let stop_more = stop_lines(lang, run, debug, inspection, texts, &mut out, &mut rows);
    let stop_rows = out.len();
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
    let first_name = out.len();
    let tabled = rows.len();
    let names_more = name_lines(lang, run, inspection, &mut out, &mut rows);
    let first_reading = out.len();
    let name_lines = if rows.len() > tabled {
        first_name..first_reading
    } else {
        0..0
    };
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
        stop_rows,
        name_lines,
        rows: rows.into(),
        more: InspectMore {
            stop: stop_more,
            names: names_more,
        },
    }
}

/// The word of the source of `run`'s values: `시뮬레이션` or `벤치 드라이버` (ux 3's source axis).
fn source_word(lang: UiLanguage, run: &RunView) -> &'static str {
    use hbs_schema::language::StatusWord as W;
    match run.request.target {
        RunTarget::Simulated => W::Simulation,
        RunTarget::Bench { .. } => W::BenchDriver,
    }
    .label_with(lang.labels())
}

/// `쓸 수 없음({reason})` in the panel's language, the word from its declaration.
fn unavailable(lang: UiLanguage, reason: &str) -> String {
    hbs_schema::language::unavailable(crate::model_language(lang), reason)
}

/// A value as the engine spelled it (the record line's spelling): a quantity with its unit, a
/// text in double quotes, any other value as its text. Nothing is computed from it.
fn value_text(value: &hbs_runs::ArgValue) -> String {
    let raw = value.value.get();
    let text = raw
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .map_or_else(|| raw.to_owned(), |inner| inner.replace("\\\"", "\""));
    match (&value.unit, &value.kind) {
        (Some(unit), _) => format!("{text} {unit}"),
        (None, Some(Known::Known(hbs_runs::ValueKind::Text))) => format!("{text:?}"),
        _ => text,
    }
}

/// UXR-W3J (`ux.md` 7.2 「멈춘 까닭」): at a halt at a failure whose start asked for the values, what
/// stopped it. Its cause and line, then each verdict line that made the stop as the engine wrote
/// it; the line alone with where its detail is when no verdict line stopped it; `알 수 없음` for
/// what the engine did not give.
fn stop_lines(
    lang: UiLanguage,
    run: &RunView,
    debug: &DebugChanged,
    inspection: &Inspection,
    texts: Option<&RunTexts>,
    out: &mut Vec<(SharedString, Icon)>,
    rows: &mut Vec<InspectRow>,
) -> Option<SharedString> {
    if debug.state != Known::Known(DebugState::AtFailure) || inspection.bindings.is_none() {
        return None;
    }
    let head = crate::inspect_rows::STOPPED_BY.text(lang);
    let unknown = hbs_schema::language::StatusWord::Unknown.label_with(lang.labels());
    let Some(stopped) = &inspection.stopped_by else {
        push(
            out,
            hbs_ui::ui_format!(
                lang,
                "{head} · {unknown} (the engine did not report it)",
                "{head} · {unknown}(엔진이 알리지 않음)"
            ),
            Icon::Warning,
        );
        return None;
    };
    let mut add = |row: InspectRow| {
        push(out, format!("{head} · {}", row.text), Icon::Error);
        rows.push(row);
    };
    add(stop_row(lang, run, unknown, stopped));
    for verdict in stopped.verdicts.iter().take(INSPECTION_ROWS_MAX) {
        add(verdict_row(lang, run, unknown, texts, verdict));
    }
    let past = u64::try_from(stopped.verdicts.len().saturating_sub(INSPECTION_ROWS_MAX))
        .unwrap_or(u64::MAX);
    push_more(
        lang,
        head,
        past.saturating_add(stopped.verdicts_omitted),
        out,
    )
}

/// `{head} · 외 {more}개` when there is more; the words without the head, for the section.
fn push_more(
    lang: UiLanguage,
    head: &str,
    more: u64,
    out: &mut Vec<(SharedString, Icon)>,
) -> Option<SharedString> {
    let words = (more > 0).then(|| hbs_ui::ui_format!(lang, "{more} more", "외 {more}개"))?;
    push(out, format!("{head} · {words}"), Icon::Info);
    Some(words.into())
}

/// The first row of `멈춘 까닭`: the cause's verdict word and the line that stopped it.
fn stop_row(lang: UiLanguage, run: &RunView, unknown: &str, stopped: &StoppedBy) -> InspectRow {
    let model = crate::model_language(lang);
    let cause = match &stopped.cause {
        Known::Known(StopCause::Failure) => {
            hbs_runs::verdict_word_in(model, hbs_schema::VerdictKind::Fail).to_owned()
        }
        Known::Known(StopCause::Error) => {
            hbs_runs::verdict_word_in(model, hbs_schema::VerdictKind::Error).to_owned()
        }
        Known::Unrecognized(raw) => unknown_word(lang, raw),
    };
    let place = stopped.step.as_ref().map_or_else(
        || hbs_ui::ui_format!(lang, "Line {unknown}", "줄 {unknown}"),
        |step| crate::line_place(lang, &run.request, step),
    );
    let mut text = format!("{cause} · {place}");
    if stopped.verdicts.is_empty() && stopped.verdicts_omitted == 0 {
        text.push_str(" · ");
        text.push_str(lang.label(
            "The detail is on that line of the results",
            "세부는 결과의 그 줄에 있음",
        ));
    }
    let text = SharedString::from(text);
    InspectRow {
        kind: InspectRowKind::Stop,
        cells: Arc::from([text.clone()]),
        text,
        step: stopped.step.clone(),
    }
}

/// The expected column of a verdict line: its source as the run read it, as the results' verdict
/// row says it (`ux.md` 7 「판정 행과 실패 훑기」). The engine carries no compared value and none is
/// computed. A text whose bytes are not the run's is not shown as the run's.
fn expected_text(lang: UiLanguage, texts: Option<&RunTexts>, step: &StepRef) -> String {
    let Some(texts) = texts else {
        return lang.label("Searching", "찾는 중").to_owned();
    };
    match texts.line(step) {
        Some(source) => source.to_owned(),
        None => unavailable(lang, NO_BYTES.text(lang)),
    }
}

/// Why a line's source as the run read it is not shown: the results' words of it.
pub(crate) const NO_BYTES: hbs_ui::UiPhrase =
    hbs_ui::UiPhrase::new("executed bytes unavailable", "실행한 바이트 없음");

/// One verdict line that stopped the halt, as the results' verdict row says it: its verdict and
/// reason, the source it expected, the observed value, its origin, the run's source, its clock
/// and interval, its line.
fn verdict_row(
    lang: UiLanguage,
    run: &RunView,
    unknown: &str,
    texts: Option<&RunTexts>,
    v: &StoppedVerdict,
) -> InspectRow {
    let model = crate::model_language(lang);
    let verdict = match &v.verdict {
        Known::Known(kind) => hbs_schema::Verdict::from_parts(*kind, v.reason.as_deref())
            .map_or_else(
                || hbs_runs::verdict_word_in(model, *kind).to_owned(),
                |verdict| hbs_runs::verdict_text_in(model, verdict),
            ),
        Known::Unrecognized(raw) => unknown_word(lang, raw),
    };
    let expected = expected_text(lang, texts, &v.step);
    let observed = v
        .value
        .as_ref()
        .map_or_else(|| unknown.to_owned(), value_text);
    let origin = match &v.origin {
        Some(Known::Known(origin)) => origin.word().label_with(lang.labels()).to_owned(),
        Some(Known::Unrecognized(raw)) => unknown_word(lang, raw),
        None => unknown.to_owned(),
    };
    let time = match (&v.clock, &v.evidence) {
        (Some(clock), Some(interval)) => format!(
            "{} · {}..{}",
            crate::debug_controls::clock_text(lang, clock),
            interval.earliest.map_or_else(
                || unknown.to_owned(),
                |n| hbs_runs::time_text::nanos_text(n.0)
            ),
            hbs_runs::time_text::nanos_text(interval.latest.0)
        ),
        (Some(clock), None) => crate::debug_controls::clock_text(lang, clock),
        _ => hbs_ui::ui_format!(lang, "Interval {unknown}", "구간 {unknown}"),
    };
    let source = source_word(lang, run);
    let place = crate::line_place(lang, &run.request, &v.step);
    let text = hbs_ui::ui_format!(
        lang,
        "{verdict} · expected {expected} · observed {observed} · {origin} · {source} · {time} · {place}",
        "{verdict} · 기대 {expected} · 관측 {observed} · {origin} · {source} · {time} · {place}"
    );
    InspectRow {
        kind: InspectRowKind::Verdict,
        cells: Arc::from([
            verdict.into(),
            expected.into(),
            observed.into(),
            origin.into(),
            SharedString::from(source),
            time.into(),
            place.into(),
        ]),
        text: text.into(),
        step: Some(v.step.clone()),
    }
}

/// UXR-W3J (`ux.md` 7.2 「멈춘 자리의 이름」): the names of the halt's place as the engine sent
/// them, in the plan's order, each with its value (or why it has none), its origin, the run's
/// source and its line. A halt whose start did not ask for them says the engine reported none.
fn name_lines(
    lang: UiLanguage,
    run: &RunView,
    inspection: &Inspection,
    out: &mut Vec<(SharedString, Icon)>,
    rows: &mut Vec<InspectRow>,
) -> Option<SharedString> {
    let head = crate::inspect_rows::NAMES.text(lang);
    let unknown = hbs_schema::language::StatusWord::Unknown.label_with(lang.labels());
    let Some((names, omitted)) = &inspection.bindings else {
        push(
            out,
            hbs_ui::ui_format!(
                lang,
                "{head} · {unknown} (the engine reported no names)",
                "{head} · {unknown}(엔진이 이름의 값을 알리지 않음)"
            ),
            Icon::Warning,
        );
        return None;
    };
    if names.is_empty() && *omitted == 0 {
        push(out, lang.label("No names", "이름 없음").into(), Icon::Info);
        return None;
    }
    push(out, head.into(), Icon::Info);
    let past = u64::try_from(names.len().saturating_sub(NAME_ROWS_MAX)).unwrap_or(u64::MAX);
    for name in names.iter().take(NAME_ROWS_MAX) {
        let (row, icon) = name_row(lang, run, unknown, name);
        push(out, format!("{head} · {}", row.text), icon);
        rows.push(row);
    }
    push_more(lang, head, past.saturating_add(*omitted), out)
}

/// One name: `$` less name and kind, value or why there is none, origin, source, line. A name
/// without a value says why in the availability words, never 0 or an empty text; a loop
/// variable's origin is that the plan wrote it, not a measurement or a command.
fn name_row(
    lang: UiLanguage,
    run: &RunView,
    unknown: &str,
    name: &BindingEntry,
) -> (InspectRow, Icon) {
    let kind = match &name.kind {
        // The script's keywords, the same in both languages.
        Known::Known(BindingKind::Let) => "let".to_owned(),
        Known::Known(BindingKind::Loop) => "for each".to_owned(),
        Known::Unrecognized(raw) => unknown_word(lang, raw),
    };
    let (value, icon) = match &name.state {
        Known::Known(BindingState::Value) => {
            let value = name
                .value
                .as_ref()
                .map_or_else(|| unknown.to_owned(), value_text);
            if name.not_known {
                (format!("{value} · {unknown}"), Icon::Warning)
            } else {
                (value, Icon::Info)
            }
        }
        Known::Known(BindingState::Empty) => (
            unavailable(lang, lang.label("not reached yet", "아직 닿지 않음")),
            Icon::Warning,
        ),
        Known::Known(BindingState::Missing) => {
            let why = match &name.why {
                Some(Known::Known(MissingWhy::Failed)) => lang
                    .label("gave no value · failed", "값을 내지 못함 · 실패")
                    .to_owned(),
                Some(Known::Known(MissingWhy::Errored)) => lang
                    .label("gave no value · error", "값을 내지 못함 · 오류")
                    .to_owned(),
                Some(Known::Unrecognized(raw)) => unknown_word(lang, raw),
                None => unknown.to_owned(),
            };
            (unavailable(lang, &why), Icon::Warning)
        }
        Known::Known(BindingState::Sensitive) => (
            unavailable(
                lang,
                lang.label("sensitive reading · value masked", "민감한 읽기 · 값 가림"),
            ),
            Icon::Warning,
        ),
        Known::Unrecognized(raw) => (unknown_word(lang, raw), Icon::Warning),
    };
    let origin = match (&name.kind, &name.origin) {
        (Known::Known(BindingKind::Loop), _) => lang
            .label("None (written in the plan)", "없음(계획이 적은 값)")
            .to_owned(),
        (_, Some(Known::Known(origin))) => hbs_runs::origin_text_in(
            crate::model_language(lang),
            *origin,
            name.computed_from.as_deref(),
        ),
        (_, Some(Known::Unrecognized(raw))) => unknown_word(lang, raw),
        // A `let` value without an origin copies a name the plan wrote (a loop variable, or a
        // copy of one): the engine gives an origin to every value a device or a command gave
        // (fix round 2, F2; `hbs_wire.md` 「꾸러미 UXR-W3J」).
        (_, None) if name.value.is_some() => lang
            .label("None (written in the plan)", "없음(계획이 적은 값)")
            .to_owned(),
        // A state without a value has no origin: its value words say why.
        (_, None) => String::new(),
    };
    // A computed value's cell is the origin's word; what it came from is in the row's text. An
    // input that was not known stays in the cell.
    let weak = name.computed_from.iter().flatten().any(|i| i.not_known);
    let origin_cell = match (&name.kind, &name.origin) {
        (Known::Known(BindingKind::Let), Some(Known::Known(origin))) if !weak => {
            origin.word().label_with(lang.labels()).to_owned()
        }
        _ => origin.clone(),
    };
    let label = format!("{} · {kind}", name.name);
    let source = source_word(lang, run);
    let place = crate::line_place(lang, &run.request, &name.step);
    let text = [&*label, &*value, &*origin, source, &*place]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
    let row = InspectRow {
        kind: InspectRowKind::Name,
        cells: Arc::from([
            label.into(),
            value.into(),
            origin_cell.into(),
            SharedString::from(source),
            place.into(),
        ]),
        text: text.into(),
        step: Some(name.step.clone()),
    };
    (row, icon)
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
) -> Option<&'s Arc<MonitorSnapshot>> {
    let of = match &run.request.target {
        RunTarget::Simulated => MonitorOf::Run {
            generation: run.generation,
            run: run.engine_run.as_deref()?,
            from: run.monitor_from,
        },
        RunTarget::Bench { session } => MonitorOf::Bench(*session),
    };
    station.monitor_of(&of)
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
    let readings = monitor.map(|m| m.last_readings()).unwrap_or_default();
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
