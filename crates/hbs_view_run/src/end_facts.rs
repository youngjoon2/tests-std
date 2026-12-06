//! What a finished run's record says beside its status (judgment D-1, FX-STOP's request 3): the
//! tests an end cut with that end as their reason, the selected tests it left unrun, each stop
//! the engine accepted and each end without a line of its own (FX-END, FX-UI3) and where, and
//! the record's node errors. The same facts as the
//! results view and `hbs run`'s result lines, in the panel's language; the whole lists are in the
//! results.
use gpui::SharedString;
use hbs_runs::{RunOutcome, RunResults};
use hbs_schema::StepRef;
use hbs_ui::icons::Icon;
use std::sync::Arc;

/// How many rows of each kind (cut tests, unrun tests, node errors) the panel shows; the rest
/// are counted in one row. The panel's rows are not a virtual list, the results' are.
pub const END_FACTS_MAX: usize = 8;

/// The facts of `outcome`'s record in `lang`, in the order of `hbs run`'s result lines: cut
/// tests, unrun tests, node errors, stops, the ends without a line of their own. Nothing when the
/// run has no record.
pub(crate) fn lines(lang: hbs_ui::UiLanguage, outcome: &RunOutcome) -> Arc<[(SharedString, Icon)]> {
    let Ok(record) = &outcome.results else {
        return Arc::from([]);
    };
    let model = crate::model_language(lang);
    let result = record.result();
    let mut out = Vec::new();
    // A test an end cut, with that end as its reason: a person's stop by its kind, an end
    // without a line of its own by its word (`중단(안전 상태로)`; FX-END, FX-UI3).
    let cut = result.tests.iter().filter_map(|test| {
        Some(format!(
            "{} · {}",
            hbs_runs::aborted_by_end_in(model, test)?,
            test.title
        ))
    });
    bounded(lang, &mut out, cut, Icon::Warning);
    // Each slot that did not keep its time (record version 6, ADR 0067; package SLOT-G), as
    // `hbs run`'s line 2f says it: the warning with its amount and what was late, where its
    // `slot` line is, and the test or the file it is of. A warning: the verdicts stay as they
    // are, and the counts below are the verdicts'.
    let overruns = result
        .tests
        .iter()
        .flat_map(|test| {
            test.slot_overruns
                .iter()
                .map(move |overrun| (overrun, test.title.as_str()))
        })
        .chain(result.files.iter().flat_map(|file| {
            file.slot_overruns
                .iter()
                .map(|overrun| (overrun, lang.label("File scope", "파일 범위")))
        }))
        .map(|((step, overrun), owner)| {
            format!(
                "{} · {} · {owner}",
                hbs_runs::slot_overrun_text_in(model, overrun),
                place(lang, record, step)
            )
        });
    bounded(lang, &mut out, overruns, Icon::Warning);
    // A run suite's stop left the tests after it unrun (ADR 0058): one fact, how many, as
    // `미평가(묶음 중단) · 3`; any other end's unrun tests one row each.
    let unrun = result
        .not_run
        .iter()
        .filter(|test| !hbs_runs::left_by_suite_stop(test))
        .map(|test| {
            format!(
                "{} · {}",
                hbs_runs::not_run_verdict_in(model, test.reason),
                test.title
            )
        });
    bounded(lang, &mut out, unrun, Icon::Info);
    if let Some(stopped) = hbs_runs::suite_stopped_text_in(model, &result.not_run) {
        out.push((stopped.into(), Icon::Info));
    }
    let errors = result.node_errors.iter().map(|error| {
        let cause = match &error.cause.text {
            Some(text) => format!("{} · {text}", error.cause.kind),
            None => error.cause.kind.clone(),
        };
        hbs_ui::ui_format!(
            lang,
            "Node error · {} · {} · {cause}",
            "노드 오류 · {} · {} · {cause}",
            place(lang, record, &error.step),
            error.phase.as_str()
        )
    });
    bounded(lang, &mut out, errors, Icon::Error);
    // A run has at most a first and a second stop: each is shown.
    for stop in &result.stops {
        out.push((
            end_row(
                lang,
                record,
                hbs_runs::stop_text_in(model, stop.kind),
                stop.step.as_ref(),
            ),
            Icon::Warning,
        ));
    }
    // Each end without a line of its own (the `run_end` lines of record version 3), the first
    // and any that came after it, as a stop is shown (FX-END, FX-UI3; `hbs_cli.md` 7.7 line 2e).
    for end in &result.ends {
        out.push((
            end_row(
                lang,
                record,
                &hbs_runs::not_run_text_in(model, end.reason),
                end.step.as_ref(),
            ),
            Icon::Warning,
        ));
    }
    out.into()
}

/// The row of an end the record names: its word and where it found the run, `정지 · two.hbt ·
/// 줄 12`, or `위치 없음` when no test or file scope stood.
fn end_row(
    lang: hbs_ui::UiLanguage,
    record: &RunResults,
    word: &str,
    step: Option<&StepRef>,
) -> SharedString {
    let at = step.map_or_else(
        || lang.label("No position", "위치 없음").to_owned(),
        |step| place(lang, record, step),
    );
    format!("{word} · {at}").into()
}

/// The verdicts of a finished run's tests counted, the line under its status (FX-RES, judgment
/// 97 1; FR-UXB-33): `판정 · 통과 2 · 실패 1 · 중단(정지) 1`, each verdict of ux 3 with its reason
/// and how many tests have it, a verdict no test has left out; ` · 기록 미완` when the record
/// did not end. Its icon is the worst: `Error` for a failure or an error, `Warning` for an
/// indeterminate or aborted test or an incomplete record, `Success` when every test passed,
/// else `Info`. A run without a record has no counts made up: the line is `결과 · <why>`. A
/// record without tests has no line: its end and the facts above say what happened.
/// Whether the run `outcome` ended not cleanly (contract change UXR-C2, `ux.md` 7 「실행이 끝난
/// 뒤」): an end other than finishing, a record that cannot be read or is incomplete, a verdict
/// `실패`, `판정 불가`, `오류` or `중단`, or an end fact the panel shows. The host then brings the
/// results forward; after a clean end it changes no panel.
pub fn ended_unclean(outcome: &RunOutcome) -> bool {
    use hbs_schema::VerdictKind as K;
    let Ok(record) = &outcome.results else {
        return true;
    };
    if !matches!(outcome.cause, hbs_runs::EndCause::Finished) || !record.result().complete {
        return true;
    }
    let counts =
        hbs_runs::verdict_counts_in(hbs_schema::language::Language::English, record.result());
    counts
        .iter()
        .any(|c| matches!(c.kind, K::Fail | K::Inconclusive | K::Error | K::Aborted))
        || !lines(hbs_ui::UiLanguage::English, outcome).is_empty()
}

pub(crate) fn summary(
    lang: hbs_ui::UiLanguage,
    outcome: &RunOutcome,
) -> Option<(SharedString, Icon)> {
    let model = crate::model_language(lang);
    let record = match &outcome.results {
        Ok(record) => record,
        Err(error) => {
            return Some((
                format!(
                    "{} · {}",
                    lang.label("Results", "결과"),
                    error.message_in(model)
                )
                .into(),
                Icon::Warning,
            ));
        }
    };
    let counts = hbs_runs::verdict_counts_in(model, record.result());
    if counts.is_empty() {
        return None;
    }
    use hbs_schema::VerdictKind as K;
    let complete = record.result().complete;
    let has = |kinds: &[K]| counts.iter().any(|c| kinds.contains(&c.kind));
    let icon = if has(&[K::Fail, K::Error]) {
        Icon::Error
    } else if has(&[K::Inconclusive, K::Aborted]) || !complete {
        Icon::Warning
    } else if counts.iter().all(|c| c.kind == K::Pass) {
        Icon::Success
    } else {
        Icon::Info
    };
    let mut text = lang.label("Verdicts", "판정").to_owned();
    for count in &counts {
        text.push_str(&format!(" · {} {}", count.word, count.count));
    }
    if !complete {
        text.push_str(&format!(
            " · {}",
            lang.label("Incomplete record", "기록 미완")
        ));
    }
    Some((text.into(), icon))
}

/// The first [`END_FACTS_MAX`] of `rows` with `icon`, then how many more the results hold.
fn bounded(
    lang: hbs_ui::UiLanguage,
    out: &mut Vec<(SharedString, Icon)>,
    rows: impl Iterator<Item = String>,
    icon: Icon,
) {
    let mut more = 0usize;
    for (index, row) in rows.enumerate() {
        if index < END_FACTS_MAX {
            out.push((row.into(), icon));
        } else {
            more += 1;
        }
    }
    if more > 0 {
        out.push((
            hbs_ui::ui_format!(
                lang,
                "{more} more in the results",
                "외 {more}건 · 결과에 있음"
            )
            .into(),
            icon,
        ));
    }
}

/// The file of a recorded line, by the record's inputs, and its line: `two.hbt · 12줄`. A file
/// the record does not settle is `파일 알 수 없음`.
fn place(lang: hbs_ui::UiLanguage, record: &RunResults, step: &StepRef) -> String {
    let file = record.input_path(&step.input).map(|path| {
        path.file_name()
            .map_or_else(|| path.to_string_lossy(), |name| name.to_string_lossy())
            .into_owned()
    });
    let file = file.unwrap_or_else(|| lang.label("File unknown", "파일 알 수 없음").to_owned());
    hbs_ui::ui_format!(lang, "{file} · line {}", "{file} · {}줄", step.line)
}
