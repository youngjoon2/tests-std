//! The last verdict of each test row of the explorer (package UXR-TEST; contract change UXR-C2,
//! ADR 0071 decision 2; `ux.md` 2.1.3 「테스트 행의 마지막 판정」).
//!
//! The assembly judges the marks off the foreground from the history the runs model read, the
//! project's test index of the saved bytes and the status bar's DUT profile and target, and
//! gives them to the explorer, which only places them. A mark is of one DUT profile and one
//! target: a simulation's pass is never shown when the bench is chosen, nor another profile's.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{AppContext, Context, SharedString};
use hbs_runs::{HistoryState, LastRecord, RecordedOutcome, RunScope, RunView};
use hbs_schema::language::{Language, StatusWord as W, unavailable};
use hbs_schema::{Source, VerdictKind};
use hbs_ui::{icons::Icon, theme::Token};
use hbs_view_explorer::{TestMark, TestMarks};
use hbs_workspace::{FileIndex, ProjectSnapshot, ProjectState, Tags, Target, TestKey};

use super::Assembly;

/// What the marks were last judged from, so that an event that changes none of it judges
/// nothing again; and the number of the newest judgment, whose answer alone is given.
#[derive(Default)]
pub(super) struct MarksState {
    generation: u64,
    judged: Option<Judged>,
}

#[derive(Clone, PartialEq)]
struct Judged {
    project: Option<Arc<ProjectSnapshot>>,
    history: HistoryState,
    running: Option<(hbs_runs::RunId, hbs_runs::Phase)>,
    dut: Option<Arc<Path>>,
    target: Option<Target>,
}

impl Assembly {
    /// Judges the explorer's last verdicts again when the history, the project's snapshot, the
    /// run in progress or the status bar's choices changed since the last judgment.
    pub(super) fn refresh_test_marks(&mut self, cx: &mut Context<Self>) {
        let Some(explorer) = self.explorer() else {
            return;
        };
        let runs = self.models.runs.read(cx).snapshot();
        let context = self.models.context.read(cx).snapshot();
        let project = self.models.project.read(cx).state();
        let snapshot = match project.as_ref() {
            ProjectState::Ready(snapshot) => Some(snapshot.clone()),
            ProjectState::Scanning { previous, .. } => previous.clone(),
            ProjectState::NoFolder | ProjectState::Failed { .. } => None,
        };
        let current = runs.current.clone();
        let judged = Judged {
            project: snapshot.clone(),
            history: runs.history.clone(),
            running: current.as_deref().map(|run| (run.id, run.phase)),
            dut: context.dut.clone(),
            target: context.target,
        };
        let state = &mut self.runtime.marks;
        if state.judged.as_ref() == Some(&judged) {
            return;
        }
        state.judged = Some(judged);
        state.generation += 1;
        let generation = state.generation;
        let Some(snapshot) = snapshot else {
            explorer.update(cx, |view, cx| view.set_test_marks(None, cx));
            return;
        };
        let history = runs.history.clone();
        let (dut, target) = (context.dut.clone(), context.target);
        let work = cx.background_spawn(async move {
            test_marks(
                &snapshot,
                &history,
                current.as_deref(),
                dut.as_deref(),
                target,
            )
        });
        cx.spawn(async move |this, cx| {
            let marks = work.await;
            this.update(cx, |this, cx| {
                if this.runtime.marks.generation == generation {
                    explorer.update(cx, |view, cx| {
                        view.set_test_marks(Some(Arc::new(marks)), cx)
                    });
                }
            })
            .ok();
        })
        .detach();
    }
}

/// Both languages of `text`.
fn both(text: impl Fn(Language) -> String) -> [SharedString; 2] {
    [Language::English, Language::Korean].map(|lang| text(lang).into())
}

/// A mark without a record: its icon, colour and words, the same words as its tooltip.
fn plain(icon: Icon, token: Token, text: [SharedString; 2]) -> TestMark {
    TestMark {
        icon,
        token,
        tooltip: text.clone(),
        text,
        record: None,
    }
}

/// `YYYY-MM-DD hh:mm:ss UTC` of a run folder's start `<YYYYMMDD>T<hhmmss>Z`; the start as it
/// is when it is not of that form.
fn started_text(started: &str) -> String {
    let digits = |range: std::ops::Range<usize>| started.get(range).unwrap_or_default();
    if started.len() == 16 && started.as_bytes().get(8) == Some(&b'T') {
        format!(
            "{}-{}-{} {}:{}:{} UTC",
            digits(0..4),
            digits(4..6),
            digits(6..8),
            digits(9..11),
            digits(11..13),
            digits(13..15)
        )
    } else {
        started.to_owned()
    }
}

/// The marks of the test rows of `snapshot` in the DUT profile `dut` and the target `target`
/// (`ux.md` 2.1.3): each test's last record in that profile and target, its verdict with the
/// record's phase word, and `낡음` when the bytes the run read are not the saved bytes the index
/// read now (`쓸 수 없음(이유)` when they cannot be compared); a record that did not end says so
/// (`기록 미완`); a run in progress that chose the test says `실행 중`; a test no such record
/// holds is `기록 없음`. Without a DUT profile or a target, or before the history is read, every
/// test says why. Blocking: on the background executor.
pub(crate) fn test_marks(
    snapshot: &ProjectSnapshot,
    history: &HistoryState,
    current: Option<&RunView>,
    dut: Option<&Path>,
    target: Option<Target>,
) -> TestMarks {
    let no_record = both(|lang| W::NoRecord.text(lang).to_owned());
    let reason_mark = |english: &'static str, korean: &'static str| {
        plain(
            Icon::Warning,
            Token::Warning,
            both(|lang| unavailable(lang, lang.label(english, korean))),
        )
    };
    let empty = |otherwise| TestMarks {
        tests: HashMap::new(),
        otherwise,
        files: HashMap::new(),
        no_record: no_record.clone(),
    };
    let root = snapshot.root();
    let Some(dut) = dut else {
        return empty(reason_mark(
            "no DUT profile selected",
            "DUT 프로필을 고르지 않음",
        ));
    };
    let Some(target) = target else {
        return empty(reason_mark("Target not selected", "대상을 고르지 않음"));
    };
    let source = match target {
        Target::Simulation => Source::Simulated,
        Target::Bench => Source::Bench,
    };
    let entries = match history {
        HistoryState::NotRead | HistoryState::Reading => {
            return empty(plain(
                Icon::Search,
                Token::TextMuted,
                both(|lang| lang.label("Searching", "찾는 중").to_owned()),
            ));
        }
        HistoryState::Failed { detail, .. } => {
            return empty(plain(
                Icon::Warning,
                Token::Warning,
                both(|lang| unavailable(lang, detail.text(lang))),
            ));
        }
        HistoryState::Ready(entries) => entries,
    };
    // The entry of each file of the project, by its path from the root.
    let entry_of: HashMap<&Path, u32> = snapshot
        .entries()
        .iter()
        .enumerate()
        .filter_map(|(index, entry)| Some((entry.path.as_ref(), u32::try_from(index).ok()?)))
        .collect();
    let tests_of = |file: &Path| {
        let Some(Some(FileIndex::Tests(tests))) = entry_of.get(file).map(|e| snapshot.index(*e))
        else {
            return Vec::new();
        };
        tests
            .iter()
            .map(|test| hbs_runs::IndexedTest {
                title: &test.title,
                id: match &test.key {
                    TestKey::Id(id) => Some(id),
                    TestKey::Title(_) => None,
                },
                tags: match &test.tags {
                    Tags::Known(tags) => Some(tags),
                    Tags::Unknown => None,
                },
            })
            .collect::<Vec<_>>()
    };
    let dut_from_root = dut.strip_prefix(root).unwrap_or(dut);
    let last = hbs_runs::last_records(entries, root, dut_from_root, source, &tests_of);
    let mut marks = empty(plain(Icon::Info, Token::TextMuted, no_record.clone()));
    let mut newest: HashMap<Arc<Path>, (Arc<str>, Arc<Path>)> = HashMap::new();
    for ((file, title), record) in &last {
        let file: Arc<Path> = Arc::from(file.as_path());
        let saved = entry_of
            .get(file.as_ref())
            .map(|entry| (snapshot.saved_digest(*entry), snapshot.index(*entry)));
        let mark = record_mark(record, saved);
        match newest.get(&file) {
            Some((started, _)) if *started >= record.started_utc => {}
            _ => {
                newest.insert(
                    file.clone(),
                    (record.started_utc.clone(), record.folder.clone()),
                );
            }
        }
        marks.tests.insert((file, title.clone()), mark);
    }
    marks.files = newest
        .into_iter()
        .map(|(file, (_, folder))| (file, folder))
        .collect();
    if let Some(run) = current.filter(|run| run.phase != hbs_runs::Phase::Ended) {
        running_marks(&mut marks, run, root, dut, source, &tests_of);
    }
    marks
}

/// The mark of a test's last record, its file's saved digest and index entry beside it.
fn record_mark(
    record: &LastRecord,
    saved: Option<(Option<&hbs_schema::Digest>, Option<&FileIndex>)>,
) -> TestMark {
    let phase = match record.target {
        Source::Simulated => W::SimulationRun,
        Source::Bench => W::BenchRun,
    };
    // `현재` says nothing on the row; `낡음` always does; bytes that cannot be compared are
    // never `현재` (`ux.md` 2.1.3 「신선도」).
    let fresh = |lang: Language| -> (Option<String>, String) {
        match saved {
            Some((Some(digest), _)) if *digest == record.file_digest => {
                (None, W::Current.text(lang).to_owned())
            }
            Some((Some(_), _)) => {
                let stale = W::Stale.text(lang).to_owned();
                (Some(stale.clone()), stale)
            }
            Some((None, Some(FileIndex::Unreadable(_)))) => {
                let why = unavailable(
                    lang,
                    lang.label("saved bytes not read", "저장된 바이트를 읽지 못함"),
                );
                (Some(why.clone()), why)
            }
            _ => {
                let why = unavailable(lang, lang.label("Searching", "찾는 중"));
                (Some(why.clone()), why)
            }
        }
    };
    let (icon, token, verdict): (Icon, Token, [String; 2]) = match &record.outcome {
        RecordedOutcome::Folded { kind, words } => {
            let (icon, token) = match kind {
                VerdictKind::Pass => (Icon::Success, Token::Success),
                VerdictKind::Fail | VerdictKind::Error => (Icon::Error, Token::Error),
                VerdictKind::Inconclusive | VerdictKind::Aborted => (Icon::Warning, Token::Warning),
                VerdictKind::NotEvaluated | VerdictKind::Skipped | VerdictKind::NoVerdict => {
                    (Icon::Info, Token::TextMuted)
                }
            };
            (icon, token, [words.english.clone(), words.korean.clone()])
        }
        RecordedOutcome::Unfolded => (
            Icon::Warning,
            Token::Warning,
            [Language::English, Language::Korean].map(|l| W::IncompleteRecord.text(l).to_owned()),
        ),
    };
    let text = both(|lang| {
        let i = usize::from(lang == Language::Korean);
        let mut text = format!("{} · {}", verdict[i], phase.text(lang));
        if let (Some(suffix), _) = fresh(lang) {
            text.push_str(" · ");
            text.push_str(&suffix);
        }
        text
    });
    let tooltip = both(|lang| {
        let i = usize::from(lang == Language::Korean);
        format!(
            "{} · {} · {} · {} · {} · {}",
            verdict[i],
            phase.text(lang),
            record.dut,
            started_text(&record.started_utc),
            fresh(lang).1,
            W::Record.text(lang)
        )
    });
    TestMark {
        icon,
        token,
        text,
        tooltip,
        record: Some(record.folder.clone()),
    }
}

/// `실행 중` on the tests the run in progress chose, when it runs in the chosen DUT profile and
/// target (`ux.md` 2.1.3 「판정을 접지 못한 기록」).
fn running_marks<'a>(
    marks: &mut TestMarks,
    run: &RunView,
    root: &Path,
    dut: &Path,
    source: Source,
    tests_of: &dyn Fn(&Path) -> Vec<hbs_runs::IndexedTest<'a>>,
) {
    let request = &run.request;
    if request.target.source() != source
        || request.profile_chain.first().map(|f| f.path.as_ref()) != Some(dut)
    {
        return;
    }
    let files = std::iter::once(request.file.path.clone())
        .chain(run.choices.more.iter().map(|more| more.file.path.clone()));
    let words = both(|lang| W::Running.text(lang).to_owned());
    for file in files {
        let Ok(relative) = file.strip_prefix(root) else {
            continue;
        };
        let relative: PathBuf = relative.to_path_buf();
        for test in tests_of(&relative) {
            let chosen = match &request.scope {
                RunScope::File => true,
                RunScope::Test(name) => {
                    **name == *test.title || test.id.is_some_and(|id| id == &**name)
                }
                RunScope::Tag(tag) => test
                    .tags
                    .is_some_and(|tags| tags.iter().any(|t| **t == *tag.as_str())),
                RunScope::Tests(names) => names
                    .iter()
                    .any(|name| **name == *test.title || test.id.is_some_and(|id| id == &**name)),
            };
            if chosen {
                marks.tests.insert(
                    (Arc::from(relative.as_path()), Arc::from(test.title)),
                    plain(Icon::Run, Token::TextAccent, words.clone()),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn digest(fill: char) -> hbs_schema::Digest {
        hbs_schema::Digest::new(&format!("sha256:{}", fill.to_string().repeat(64)))
            .unwrap_or_else(|| panic!("hand digest"))
    }

    /// A pass of the simulation, of the bytes `a…`, started 2026-01-01 00:00:00 UTC.
    fn passed() -> LastRecord {
        LastRecord {
            folder: Arc::from(Path::new("C:/example/runs/20260101T000000Z-00000001")),
            started_utc: Arc::from("20260101T000000Z"),
            target: Source::Simulated,
            dut: Arc::from("ecu_a"),
            outcome: RecordedOutcome::Folded {
                kind: VerdictKind::Pass,
                words: hbs_schema::language::LocalizedText {
                    english: "Passed".into(),
                    korean: "통과".into(),
                },
            },
            file_digest: digest('a'),
        }
    }

    /// `ux.md` 2.1.3 「신선도」 (ACC-7.33): the saved bytes the run read say nothing on the row
    /// (`현재` only in the tooltip), other saved bytes add `낡음`, and bytes that cannot be
    /// compared are never `현재` but `쓸 수 없음(이유)`; the phase word stands with the verdict.
    /// Catches `현재` shown for bytes not compared, a stale verdict shown as current, and a
    /// verdict without its phase word.
    #[test]
    fn a_verdict_is_current_stale_or_not_compared_with_its_phase_word() {
        let record = passed();
        let same = digest('a');
        let other = digest('b');
        let current = record_mark(&record, Some((Some(&same), None)));
        assert_eq!(current.text[1].as_ref(), "통과 · 시뮬레이션 실행");
        assert_eq!(current.text[0].as_ref(), "Passed · Simulation run");
        assert_eq!(
            current.tooltip[1].as_ref(),
            "통과 · 시뮬레이션 실행 · ecu_a · 2026-01-01 00:00:00 UTC · 현재 · 기록"
        );
        assert_eq!(current.icon, Icon::Success);
        let stale = record_mark(&record, Some((Some(&other), None)));
        assert_eq!(stale.text[1].as_ref(), "통과 · 시뮬레이션 실행 · 낡음");
        let unreadable = FileIndex::Unreadable(hbs_workspace::OpenError::NotAbsolute);
        let unknown = record_mark(&record, Some((None, Some(&unreadable))));
        assert_eq!(
            unknown.text[1].as_ref(),
            "통과 · 시뮬레이션 실행 · 쓸 수 없음(저장된 바이트를 읽지 못함)"
        );
        let searching = record_mark(&record, None);
        assert_eq!(
            searching.text[1].as_ref(),
            "통과 · 시뮬레이션 실행 · 쓸 수 없음(찾는 중)"
        );
        assert_eq!(searching.record, Some(record.folder.clone()));
    }

    /// A record that did not end shows `기록 미완` in the verdict's place, never a verdict
    /// (`ux.md` 2.1.3 「판정을 접지 못한 기록」). Catches an incomplete record drawn as a pass.
    #[test]
    fn a_record_that_did_not_end_shows_incomplete_record() {
        let mut record = passed();
        record.outcome = RecordedOutcome::Unfolded;
        let mark = record_mark(&record, Some((Some(&digest('a')), None)));
        assert_eq!(mark.text[1].as_ref(), "기록 미완 · 시뮬레이션 실행");
        assert_eq!(mark.icon, Icon::Warning);
    }
}
