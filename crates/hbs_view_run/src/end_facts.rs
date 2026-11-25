//! What a finished run's record says beside its status (judgment D-1, FX-STOP's request 3): the
//! tests a person's stop cut with the stop as their reason, the selected tests it left unrun,
//! each stop the engine accepted and where, and the record's node errors. The same facts as the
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
/// tests, unrun tests, node errors, stops. Nothing when the run has no record.
pub(crate) fn lines(lang: hbs_ui::UiLanguage, outcome: &RunOutcome) -> Arc<[(SharedString, Icon)]> {
    let Ok(record) = &outcome.results else {
        return Arc::from([]);
    };
    let model = crate::model_language(lang);
    let result = record.result();
    let mut out = Vec::new();
    let cut = result.tests.iter().filter_map(|test| {
        let kind = test
            .stopped
            .filter(|_| test.verdict == hbs_schema::Verdict::Aborted)?;
        Some(format!(
            "{} · {}",
            hbs_runs::aborted_by_stop_in(model, kind),
            test.title
        ))
    });
    bounded(lang, &mut out, cut, Icon::Warning);
    let unrun = result.not_run.iter().map(|test| {
        format!(
            "{} · {}",
            hbs_runs::not_run_verdict_in(model, test.reason),
            test.title
        )
    });
    bounded(lang, &mut out, unrun, Icon::Info);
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
        let at = stop.step.as_ref().map_or_else(
            || lang.label("No position", "위치 없음").to_owned(),
            |step| place(lang, record, step),
        );
        out.push((
            format!("{} · {at}", hbs_runs::stop_text_in(model, stop.kind)).into(),
            Icon::Warning,
        ));
    }
    out.into()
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

/// The file of a recorded line, by the record's inputs, and its line: `two.hbt · 줄 12`. A file
/// the record does not settle is `파일 알 수 없음`.
fn place(lang: hbs_ui::UiLanguage, record: &RunResults, step: &StepRef) -> String {
    let file = record.input_path(&step.input).map(|path| {
        path.file_name()
            .map_or_else(|| path.to_string_lossy(), |name| name.to_string_lossy())
            .into_owned()
    });
    let file = file.unwrap_or_else(|| lang.label("File unknown", "파일 알 수 없음").to_owned());
    hbs_ui::ui_format!(lang, "{file} · Line {}", "{file} · 줄 {}", step.line)
}
