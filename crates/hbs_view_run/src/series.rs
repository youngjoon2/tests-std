//! The runs of a choice of several DUT profiles in the run panel (FX-START, judgment D-28, the
//! screen's share of `hbs run --dut a --dut b`): which profile each run was, how it ended, the
//! worst first, and the profiles still to run or that did not.
use gpui::SharedString;
use hbs_runs::{Phase, RunSeries, RunView};
use hbs_ui::icons::Icon;
use std::{path::Path, sync::Arc};

/// The name a profile goes by in the panel: its file's name.
fn name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

/// The icon of an ended run: an exit code of a failure or an error is an error, an unconfirmed
/// end a warning, a clean run a success, a run where nothing ran information; without a code the
/// run's state says it (`RunView::state_tone`).
fn icon(run: &RunView) -> Icon {
    match run.outcome.as_ref().and_then(|o| o.exit_code()) {
        Some(1 | 2) => Icon::Error,
        Some(4) => Icon::Warning,
        Some(0) => Icon::Success,
        Some(_) => Icon::Info,
        None => match run.state_tone() {
            hbs_runs::RunTone::Error => Icon::Error,
            hbs_runs::RunTone::Warning => Icon::Warning,
            hbs_runs::RunTone::Info => Icon::Info,
        },
    }
}

/// One line of an ended run: `<profile> · <state>`, and when its record was read the stage and
/// its verdicts counted (`<stage> · 판정 · 통과 2 · 실패 1`, the words of the panel's summary).
fn ended_line(lang: hbs_ui::UiLanguage, run: &RunView) -> (SharedString, Icon) {
    let model = crate::model_language(lang);
    let profile = run
        .request
        .profile_chain
        .first()
        .map_or_else(String::new, |p| name(&p.path));
    let mut text = format!("{profile} · {}", run.state_words(model));
    if let Some(Ok(results)) = run.outcome.as_ref().map(|o| &o.results) {
        let counts = hbs_runs::verdict_counts_in(model, results.result());
        if !counts.is_empty() {
            let stage = hbs_runs::stage_text_in(
                model,
                results.header().target,
                results.refusal().map(|r| r.stage),
            );
            let words = counts
                .iter()
                .map(|c| format!("{} {}", c.word, c.count))
                .collect::<Vec<_>>()
                .join(" · ");
            text.push_str(&hbs_ui::ui_format!(
                lang,
                " · {stage} · Verdicts · {words}",
                " · {stage} · 판정 · {words}"
            ));
        }
    }
    (text.into(), icon(run))
}

/// The lines of the series: its head with how many profiles ran, each ended run (the worst
/// first), the run under way, then the profiles still to run or, when the series stopped, those
/// that did not run and why. Made when the snapshot or the language changes, never while drawing.
pub(crate) fn lines(
    lang: hbs_ui::UiLanguage,
    series: &RunSeries,
    current: Option<&RunView>,
) -> Arc<[(SharedString, Icon)]> {
    let model = crate::model_language(lang);
    let total = series.profiles.len();
    let ended = series.ended.len();
    // The series' lines go with its runs only (`RunView::in_series`): beside a current run of
    // no series (one started after the series ended or stopped) there are none.
    if current.is_some_and(|run| !run.in_series) {
        return Arc::from([]);
    }
    // The run under way is the series' next one; it is named by its own profile.
    let running = current.and_then(|run| {
        let profile = run.request.profile_chain.first()?;
        (run.phase != Phase::Ended && !series.ended.iter().any(|done| done.id == run.id))
            .then(|| (run, name(&profile.path)))
    });
    let mut lines = vec![(
        hbs_ui::ui_format!(
            lang,
            "Runs by DUT profile · {ended} / {total}",
            "DUT 프로필별 실행 · {ended} / {total}"
        )
        .into(),
        Icon::Info,
    )];
    lines.extend(series.worst_first().iter().map(|run| ended_line(lang, run)));
    if let Some((run, profile)) = &running {
        lines.push((
            format!("{profile} · {}", run.state_words(model)).into(),
            Icon::Info,
        ));
    }
    let next = ended + usize::from(running.is_some());
    let rest: Vec<String> = series.profiles.iter().skip(next).map(|p| name(p)).collect();
    if !rest.is_empty() {
        let rest = rest.join(", ");
        lines.push(match &series.stopped {
            Some(why) => (
                hbs_ui::ui_format!(
                    lang,
                    "DUT profiles not run · {rest} · {}",
                    "돌지 않은 DUT 프로필 · {rest} · {}",
                    why.text(model)
                )
                .into(),
                Icon::Warning,
            ),
            None => (
                hbs_ui::ui_format!(
                    lang,
                    "DUT profiles to run · {rest}",
                    "남은 DUT 프로필 · {rest}"
                )
                .into(),
                Icon::Info,
            ),
        });
    }
    lines.into()
}
