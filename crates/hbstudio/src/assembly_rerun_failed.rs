//! `실행: 실패한 것만 다시 실행` (package UXR-TEST; contract change UXR-C2, ADR 0071 decision 2;
//! `ux.md` 7 「실패한 것만 다시 실행」).
//!
//! The last run's record says which tests to run again: those whose verdict is `실패`,
//! `판정 불가(이유)` or `오류`. `중단`, `미평가`, `건너뜀`, `판정 없음` and `통과` are not, and
//! their counts are said word by word. A test of the record the file does not hold now is left
//! out and counted; no other test stands in for it. The run is the last run again, its files,
//! DUT profile, target and choices, with only those tests: [마지막 실행 다시]'s path, its
//! judgment and, on the bench, its confirmation before any start request.

use std::path::Path;
use std::sync::Arc;

use gpui::{App, Context};
use hbs_runs::RecordedOutcome;
use hbs_schema::VerdictKind;
use hbs_schema::language::{Language, StatusWord as W};
use hbs_shell::{Availability, OneLine};
use hbs_ui::UiPhrase;
use hbs_workspace::{FileIndex, ProjectState, TestKey};

use super::{Assembly, Models, register::Fixed, register::WindowParts};
use crate::NoticeLevel;

/// `실행: 실패한 것만 다시 실행`. No default key (`hbs_keymap.md` 12.5).
pub(super) const RERUN_FAILED: &str = "hbstudio.run.rerun_failed";

/// The command of this file as `(id, title in both languages)`.
pub(super) const COMMANDS: [(&str, UiPhrase); 1] = [(
    RERUN_FAILED,
    UiPhrase::new("Run: Rerun failed tests", "실행: 실패한 것만 다시 실행"),
)];

/// The verdicts whose tests run again, in the order the line says them.
const RERUN: [VerdictKind; 3] = [
    VerdictKind::Fail,
    VerdictKind::Inconclusive,
    VerdictKind::Error,
];

/// The verdicts whose tests do not, in the verdict axis's order.
const LEFT: [VerdictKind; 5] = [
    VerdictKind::Pass,
    VerdictKind::NotEvaluated,
    VerdictKind::Skipped,
    VerdictKind::Aborted,
    VerdictKind::NoVerdict,
];

/// One test of a record: its verdict, the file of the run that holds it, its title.
pub(super) type Recorded = (VerdictKind, Option<Arc<Path>>, Arc<str>);
/// A file of the run with its tests now, by title, each with its key.
pub(super) type FileTests = (Arc<Path>, Vec<(Arc<str>, TestKey)>);

/// What runs again, found in the last run's record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct RerunPlan {
    /// The names that select the tests to run again, one each.
    pub(super) names: Arc<[Arc<str>]>,
    /// How many of each verdict of [`RERUN`] run again.
    rerun: [usize; 3],
    /// How many tests of each verdict of [`LEFT`] do not.
    left: [usize; 5],
    /// The tests to run again that the files do not hold now.
    missing: usize,
}

impl RerunPlan {
    /// The line said before the run starts (`ux.md` 7): `다시 돌릴 테스트 {n}개 · 실패 {a} ·
    /// 판정 불가 {b} · 오류 {c}`, then the counts not run again word by word, then the tests the
    /// files do not hold now.
    pub(super) fn line_in(&self, lang: Language) -> String {
        let n = self.names.len();
        let mut line = if n == 1 && lang == Language::English {
            "1 test to run again".to_owned()
        } else {
            hbs_schema::human_format!(lang, "{n} tests to run again", "다시 돌릴 테스트 {n}개")
        };
        for (kind, count) in RERUN.iter().zip(self.rerun) {
            line.push_str(&format!(
                " · {} {count}",
                hbs_runs::verdict_word_in(lang, *kind)
            ));
        }
        let left: Vec<String> = LEFT
            .iter()
            .zip(self.left)
            .filter(|(_, count)| *count > 0)
            .map(|(kind, count)| format!("{} {count}", hbs_runs::verdict_word_in(lang, *kind)))
            .collect();
        if !left.is_empty() {
            line.push_str(" · ");
            line.push_str(lang.label("Not run again", "다시 돌리지 않음"));
            for word in left {
                line.push_str(" · ");
                line.push_str(&word);
            }
        }
        if self.missing > 0 {
            line.push_str(" · ");
            let missing = self.missing;
            line.push_str(&if missing == 1 && lang == Language::English {
                "1 test not in the file now".to_owned()
            } else {
                hbs_schema::human_format!(
                    lang,
                    "{missing} tests not in the file now",
                    "지금 파일에 없는 테스트 {missing}개"
                )
            });
        }
        line
    }
}

/// Why the failed tests cannot run again now (`ux.md` 7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Refused {
    /// A run in progress, or the engine cannot start one: the direct start's judgment.
    Busy(hbs_schema::language::LocalizedText),
    /// No last run, or no record of it: `쓸 수 없음(기록 없음)`.
    NoRecord,
    /// The last run's record did not end: `쓸 수 없음(기록 미완)`.
    Incomplete,
    /// The record holds no test to run again: `쓸 수 없음(다시 돌릴 테스트 없음)`.
    Nothing,
    /// The last run was of several DUT profiles: this version runs again no series.
    Series,
    /// The last run was a run suite's, whose entries select its tests.
    Suite,
    /// A name of a test to run again also selects a test that does not run again.
    Selects(Arc<str>),
    /// [마지막 실행 다시]'s own reason (another DUT profile or target, a run in progress).
    Rerun(hbs_schema::language::LocalizedText),
}

impl Refused {
    /// The reason in `lang`, without `쓸 수 없음(…)` around it.
    pub(super) fn reason_in(&self, lang: Language) -> String {
        match self {
            Refused::Busy(words) => words.text(lang).to_owned(),
            Refused::NoRecord => W::NoRecord.text(lang).to_owned(),
            Refused::Incomplete => W::IncompleteRecord.text(lang).to_owned(),
            Refused::Nothing => lang
                .label("no test to run again", "다시 돌릴 테스트 없음")
                .to_owned(),
            Refused::Series => lang
                .label(
                    "a run of several DUT profiles is not run again here",
                    "여러 DUT 프로필의 실행은 여기서 다시 돌리지 않음",
                )
                .to_owned(),
            Refused::Suite => lang
                .label(
                    "A run suite's entries select its tests",
                    "실행 묶음의 항목이 테스트를 고름",
                )
                .to_owned(),
            Refused::Selects(name) => hbs_schema::human_format!(
                lang,
                "name also selects another test · {name}",
                "다른 테스트도 고르는 이름 · {name}"
            ),
            Refused::Rerun(reason) => reason.text(lang).to_owned(),
        }
    }
}

/// The tests of the project's index of the file at `path`, by their title, each with its key.
fn indexed_tests(project: &ProjectState, path: &Path) -> Option<Vec<(Arc<str>, TestKey)>> {
    let ProjectState::Ready(snapshot) = project else {
        return None;
    };
    let relative = path.strip_prefix(snapshot.root()).ok()?;
    let entry = snapshot
        .entries()
        .iter()
        .position(|entry| entry.path.as_ref() == relative)?;
    let Some(FileIndex::Tests(tests)) = snapshot.index(u32::try_from(entry).ok()?) else {
        return None;
    };
    Some(
        tests
            .iter()
            .map(|test| (test.title.clone(), test.key.clone()))
            .collect(),
    )
}

/// What runs again now, or why nothing can (`ux.md` 7 「꺼지는 이유」).
pub(super) fn judge(models: &Models, parts: &WindowParts, cx: &App) -> Result<RerunPlan, Refused> {
    if let Some(panel) = parts.run.borrow().clone()
        && let Some(words) = panel.read(cx).start_reason(cx)
    {
        return Err(Refused::Busy(words));
    }
    let runs = models.runs.read(cx).snapshot();
    let last = runs.last.clone().ok_or(Refused::NoRecord)?;
    let current = runs
        .current
        .clone()
        .filter(|run| *run.request == *last)
        .ok_or(Refused::NoRecord)?;
    if runs.series.as_ref().is_some_and(|s| s.profiles.len() > 1) && current.in_series {
        return Err(Refused::Series);
    }
    if runs.last_choices.suite.is_some() {
        return Err(Refused::Suite);
    }
    let results = current
        .outcome
        .as_ref()
        .and_then(|outcome| outcome.results.as_ref().ok())
        .ok_or(Refused::NoRecord)?;
    if !results.result().complete {
        return Err(Refused::Incomplete);
    }
    // The files of the last run, by the digest of the bytes it read.
    let files: Vec<&hbs_runs::RunInputFile> = std::iter::once(&last.file)
        .chain(runs.last_choices.more.iter().map(|more| &more.file))
        .collect();
    let project = models.project.read(cx).state();
    let header = results.header();
    // Each test of the record: its verdict and the file of the run that holds it.
    let recorded: Vec<Recorded> = hbs_runs::tests_of(results)
        .iter()
        .filter_map(|test| {
            let RecordedOutcome::Folded { kind, .. } = &test.outcome else {
                return None;
            };
            let file = header
                .inputs
                .get(test.input)
                .and_then(|input| files.iter().find(|file| file.digest == input.input))
                .map(|file| file.path.clone());
            Some((*kind, file, test.title.clone()))
        })
        .collect();
    // The tests of each file of the run, as the project's index of its saved bytes names them.
    let now: Vec<FileTests> = files
        .iter()
        .map(|file| {
            (
                file.path.clone(),
                indexed_tests(&project, &file.path).unwrap_or_default(),
            )
        })
        .collect();
    let plan = plan_of(&recorded, &now)?;
    if let Some(panel) = parts.run.borrow().clone()
        && let Some(reason) = panel.read(cx).rerun_reason()
    {
        return Err(Refused::Rerun(reason.clone()));
    }
    Ok(plan)
}

/// What runs again of the tests of a record (`recorded`: each one's verdict, the file of the run
/// that holds it, its title), with the tests of each file of the run now (`now`). Pure: the
/// command's judgment reads the record and the index and gives them here.
pub(super) fn plan_of(recorded: &[Recorded], now: &[FileTests]) -> Result<RerunPlan, Refused> {
    let tests_of = |path: &Path| {
        now.iter()
            .find(|(file, _)| file.as_ref() == path)
            .map(|(_, tests)| tests.as_slice())
            .unwrap_or_default()
    };
    let mut rerun = [0; 3];
    let mut left = [0; 5];
    let mut missing = 0;
    // The tests to run again, by their file and title.
    let mut chosen: Vec<(Arc<Path>, Arc<str>)> = Vec::new();
    for (kind, file, title) in recorded {
        if let Some(at) = LEFT.iter().position(|k| k == kind) {
            left[at] += 1;
            continue;
        }
        let Some(at) = RERUN.iter().position(|k| k == kind) else {
            continue;
        };
        let held = file
            .as_ref()
            .filter(|file| tests_of(file).iter().any(|(t, _)| t == title));
        match held {
            Some(path) => {
                rerun[at] += 1;
                chosen.push((path.clone(), title.clone()));
            }
            None => missing += 1,
        }
    }
    if chosen.is_empty() {
        return Err(Refused::Nothing);
    }
    // Each test by the name that selects it: its `id` when it has one, else its title; a name
    // that also selects a test that does not run again in any file of the run is refused.
    let mut names: Vec<Arc<str>> = Vec::new();
    for (path, title) in &chosen {
        let key = tests_of(path)
            .iter()
            .find(|(t, _)| t == title)
            .map(|(_, key)| key.clone());
        let name = match key {
            Some(TestKey::Id(id)) => id,
            _ => title.clone(),
        };
        let selects_other = now.iter().any(|(file, tests)| {
            tests.iter().any(|(t, key)| {
                let named = *t == name || matches!(key, TestKey::Id(id) if *id == name);
                named && !chosen.iter().any(|(p, c)| p == file && c == t)
            })
        });
        if selects_other {
            return Err(Refused::Selects(name));
        }
        if !names.contains(&name) {
            names.push(name);
        }
    }
    Ok(RerunPlan {
        names: names.into(),
        rerun,
        left,
        missing,
    })
}

/// Whether the command can run now; `None` for another id.
pub(super) fn availability(
    id: &str,
    models: &Models,
    fixed: &Fixed,
    parts: &WindowParts,
    cx: &App,
) -> Option<Availability> {
    if id != RERUN_FAILED {
        return None;
    }
    Some(match judge(models, parts, cx) {
        Ok(_) => Availability::Available,
        Err(refused) => {
            let [english, korean] =
                [Language::English, Language::Korean].map(|lang| refused.reason_in(lang));
            Availability::Unavailable(
                OneLine::bilingual_shared(english.into(), korean.into())
                    .unwrap_or_else(|| fixed.pending.clone()),
            )
        }
    })
}

impl Assembly {
    /// Runs the command (the shell asked its availability right before): the line says what
    /// runs again, then the last run starts again with only those tests. A bench target asks
    /// the bench rerun confirmation first, as [마지막 실행 다시] does.
    pub(super) fn rerun_failed(&mut self, cx: &mut Context<Self>) {
        let title = COMMANDS[0].1;
        let plan = match judge(&self.models, &self.parts, cx) {
            Ok(plan) => plan,
            Err(refused) => {
                self.translated_notice(
                    NoticeLevel::Warning,
                    |lang| {
                        let model = crate::text::model_language(lang);
                        crate::text::command_failed_text(
                            title.text(lang),
                            &hbs_schema::language::unavailable(model, &refused.reason_in(model)),
                        )
                    },
                    cx,
                );
                return;
            }
        };
        let line = plan.clone();
        self.translated_notice(
            NoticeLevel::Warning,
            move |lang| line.line_in(crate::text::model_language(lang)),
            cx,
        );
        let Some(panel) = self.run_panel() else {
            return;
        };
        // The bench rerun confirmation shows the same line above the names (package UXR-RUN2).
        let [english, korean] =
            [Language::English, Language::Korean].map(|lang| plan.line_in(lang));
        let said = hbs_schema::language::LocalizedText { english, korean };
        if let Err(error) = panel.update(cx, |panel, cx| panel.rerun_failed(plan.names, said, cx)) {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| crate::text::command_failed_text(title.text(lang), &error.text(lang)),
                cx,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str) -> Arc<Path> {
        Arc::from(Path::new("C:/example/project/tests").join(name).as_path())
    }

    fn titles(names: &[&str]) -> Vec<(Arc<str>, TestKey)> {
        names
            .iter()
            .map(|title| (Arc::from(*title), TestKey::Title(Arc::from(*title))))
            .collect()
    }

    /// The record of the hand mix (ACC-7.34): pass, fail, inconclusive, error, aborted and
    /// unrun, all of `boot.hbt`.
    fn mixed(file: &Arc<Path>) -> Vec<Recorded> {
        [
            (VerdictKind::Pass, "Passes"),
            (VerdictKind::Fail, "Fails"),
            (VerdictKind::Inconclusive, "Undecided"),
            (VerdictKind::Error, "Errs"),
            (VerdictKind::Aborted, "Stopped"),
            (VerdictKind::NotEvaluated, "Unrun"),
        ]
        .into_iter()
        .map(|(kind, title)| (kind, Some(file.clone()), Arc::from(title)))
        .collect()
    }

    /// `ux.md` 7 「다시 돌릴 것」 (ACC-7.34): of a record of every verdict, only the failed, the
    /// inconclusive and the error tests run again, each by its name; the line says how many and
    /// of which verdict, and the tests not run again word by word (`통과`, `미평가`, `중단`).
    /// Catches an aborted or unrun test taken for one to run again, a failure left out, and a
    /// line that hides what is not run again.
    #[test]
    fn only_the_failed_inconclusive_and_error_tests_run_again_and_the_rest_is_counted() {
        let boot = file("boot.hbt");
        let now = vec![(
            boot.clone(),
            titles(&["Passes", "Fails", "Undecided", "Errs", "Stopped", "Unrun"]),
        )];
        let plan = plan_of(&mixed(&boot), &now).unwrap_or_else(|e| panic!("{e:?}"));
        let names: Vec<&str> = plan.names.iter().map(|n| n.as_ref()).collect();
        assert_eq!(names, ["Fails", "Undecided", "Errs"]);
        assert_eq!(
            plan.line_in(Language::Korean),
            "다시 돌릴 테스트 3개 · 실패 1 · 판정 불가 1 · 오류 1 · 다시 돌리지 않음 · 통과 1 · 미평가 1 · 중단 1"
        );
        assert_eq!(
            plan.line_in(Language::English),
            "3 tests to run again · Failed 1 · Indeterminate 1 · Error 1 · Not run again · Passed 1 · Not evaluated 1 · Aborted 1"
        );
    }

    /// A test of the record the file no longer holds is left out and counted; no other test runs
    /// in its place (`지금 파일에 없는 테스트 {n}개`). With nothing left to run again the command is
    /// off with `다시 돌릴 테스트 없음`. Catches a missing test run by another of the file, and a
    /// rerun of nothing.
    #[test]
    fn a_test_the_file_no_longer_holds_is_counted_and_nothing_left_is_a_reason() {
        let boot = file("boot.hbt");
        let now = vec![(
            boot.clone(),
            titles(&["Passes", "Fails", "Stopped", "Unrun"]),
        )];
        let plan = plan_of(&mixed(&boot), &now).unwrap_or_else(|e| panic!("{e:?}"));
        let names: Vec<&str> = plan.names.iter().map(|n| n.as_ref()).collect();
        assert_eq!(names, ["Fails"]);
        assert!(
            plan.line_in(Language::Korean)
                .ends_with(" · 지금 파일에 없는 테스트 2개"),
            "{}",
            plan.line_in(Language::Korean)
        );
        assert!(
            plan.line_in(Language::English)
                .starts_with("1 test to run again")
        );
        let none = vec![(boot.clone(), titles(&["Passes", "Stopped", "Unrun"]))];
        assert_eq!(plan_of(&mixed(&boot), &none), Err(Refused::Nothing));
        assert_eq!(
            Refused::Nothing.reason_in(Language::Korean),
            "다시 돌릴 테스트 없음"
        );
        assert_eq!(Refused::NoRecord.reason_in(Language::Korean), "기록 없음");
        assert_eq!(Refused::Incomplete.reason_in(Language::Korean), "기록 미완");
    }

    /// A name of a test to run again that another file of the run also gives a test that does
    /// not run again would run that test too (decision D-16): refused with the name, never run.
    /// A test with an `id` runs by it. Catches a rerun that runs a passed test of another file.
    #[test]
    fn a_name_that_also_selects_a_test_not_run_again_is_refused() {
        let boot = file("boot.hbt");
        let other = file("other.hbt");
        let now = vec![
            (boot.clone(), titles(&["Passes", "Fails"])),
            (other.clone(), titles(&["Fails"])),
        ];
        let recorded = vec![
            (VerdictKind::Fail, Some(boot.clone()), Arc::from("Fails")),
            (VerdictKind::Pass, Some(other.clone()), Arc::from("Fails")),
        ];
        assert_eq!(
            plan_of(&recorded, &now),
            Err(Refused::Selects(Arc::from("Fails")))
        );
        let now = vec![(
            boot.clone(),
            vec![(Arc::from("Fails"), TestKey::Id(Arc::from("t2")))],
        )];
        let recorded = vec![(VerdictKind::Fail, Some(boot), Arc::from("Fails"))];
        let plan = plan_of(&recorded, &now).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(plan.names.as_ref(), [Arc::<str>::from("t2")]);
    }
}
