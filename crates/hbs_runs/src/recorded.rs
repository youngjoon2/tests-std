//! The tests a record holds, as the history reads them (package UXR-TEST; contract change
//! UXR-C2, ADR 0071 decision 2): the explorer's last verdict of each test (`ux.md` 2.1.3
//! 「테스트 행의 마지막 판정」) and the tests `실행: 실패한 것만 다시 실행` runs again (`ux.md` 7).
//! A test is joined to its file by the digest its `test` line's step carries (the header's test
//! inputs), and named by its title (design 6.7).
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use hbs_record::{Header, InputKind, RunResult};
use hbs_schema::{VerdictKind, language::LocalizedText};

/// What a record says of one of its tests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordedOutcome {
    /// The verdict the complete record folds: its word without the reason, and the verdict with
    /// its reason in both languages, the words of the results view's test row.
    Folded {
        kind: VerdictKind,
        words: LocalizedText,
    },
    /// The record did not end (`기록 미완`): it folds no verdict for the test. Never the verdict
    /// of an earlier record.
    Unfolded,
}

/// One test of a record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedTest {
    /// The index of the test's file in the header's [`Header::inputs`]: an input of kind
    /// [`InputKind::Test`].
    pub input: usize,
    /// The title of its `test` line, as the record's `enter` line or `not_run` line gives it.
    pub title: Arc<str>,
    pub outcome: RecordedOutcome,
}

/// The tests of `result`, joined to their files of `header`, in record order: the tests it
/// entered, then the selected tests its end left unrun (`미평가(<끝>)`). A test whose step names
/// no test input of the header is left out: the record does not say which file it is of. A
/// record that did not end folds no verdict ([`RecordedOutcome::Unfolded`]).
pub(crate) fn recorded_tests(header: &Header, result: &RunResult) -> Arc<[RecordedTest]> {
    let complete = result.complete;
    // Two test inputs of the same bytes have the same digest: the record enters each in input
    // order, so the n-th test of a title goes to the n-th such input.
    let mut taken: Vec<(usize, Arc<str>)> = Vec::new();
    let mut file_of = |digest: &hbs_schema::Digest, title: &Arc<str>| {
        let input = header
            .inputs
            .iter()
            .enumerate()
            .filter(|(_, input)| input.kind == InputKind::Test && input.input == *digest)
            .map(|(index, _)| index)
            .find(|index| !taken.iter().any(|(i, t)| i == index && t == title))?;
        taken.push((input, title.clone()));
        Some(input)
    };
    let mut tests = Vec::with_capacity(result.tests.len() + result.not_run.len());
    for test in &result.tests {
        let title: Arc<str> = test.title.as_str().into();
        let Some(input) = file_of(&test.step.input, &title) else {
            continue;
        };
        let outcome = if complete {
            RecordedOutcome::Folded {
                kind: test.verdict.kind(),
                words: LocalizedText::render(|lang| {
                    crate::test_verdict_reason_in(lang, test)
                        .unwrap_or_else(|| crate::verdict_text_in(lang, test.verdict))
                }),
            }
        } else {
            RecordedOutcome::Unfolded
        };
        tests.push(RecordedTest {
            input,
            title,
            outcome,
        });
    }
    for unrun in &result.not_run {
        let title: Arc<str> = unrun.title.as_str().into();
        let Some(input) = file_of(&unrun.step.input, &title) else {
            continue;
        };
        let outcome = if complete {
            RecordedOutcome::Folded {
                kind: VerdictKind::NotEvaluated,
                words: LocalizedText::render(|lang| crate::not_run_verdict_in(lang, unrun.reason)),
            }
        } else {
            RecordedOutcome::Unfolded
        };
        tests.push(RecordedTest {
            input,
            title,
            outcome,
        });
    }
    tests.into()
}

/// The tests of `results` as [`RecordedTest`]s, joined to its header's files (package UXR-TEST:
/// `실행: 실패한 것만 다시 실행` reads the last run's record with them).
pub fn tests_of(results: &crate::RunResults) -> Arc<[RecordedTest]> {
    recorded_tests(results.header(), results.result())
}

/// The path of the header's input `index` from the project root `root`: a path the writer gave
/// from the root, or one received under `root` (`hbs_cli.md` 7.5). `None` for an input outside
/// the project, or one the header does not have.
pub fn input_from_root(header: &Header, index: usize, root: &Path) -> Option<PathBuf> {
    let input = header.inputs.get(index)?;
    match header.path_kind(index) {
        Some(hbs_record::PathKind::FromRoot) => Some(input.path.split('/').collect()),
        _ => Path::new(&input.path)
            .strip_prefix(root)
            .ok()
            .map(Path::to_path_buf),
    }
}

/// The DUT profile file of the record's header, as a path from `root`; `None` when it names
/// none there.
pub fn dut_from_root(header: &Header, root: &Path) -> Option<PathBuf> {
    let index = header
        .inputs
        .iter()
        .position(|input| input.kind == InputKind::Dut)?;
    input_from_root(header, index, root)
}

/// A test of the project's test index, for a record that did not end: whether its selection
/// held it ([`last_records`]).
#[derive(Clone, Copy, Debug)]
pub struct IndexedTest<'a> {
    pub title: &'a str,
    /// The test's `id`, when it has one.
    pub id: Option<&'a str>,
    /// The names of its `tags` lines; `None` when they are not known.
    pub tags: Option<&'a [Arc<str>]>,
}

/// The last record of one test in one DUT profile and target (package UXR-TEST, `ux.md` 2.1.3
/// 「테스트 행의 마지막 판정」).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LastRecord {
    pub folder: Arc<Path>,
    /// The start from the folder's name, `<YYYYMMDD>T<hhmmss>Z`.
    pub started_utc: Arc<str>,
    pub target: hbs_schema::Source,
    /// The name of the record's DUT profile.
    pub dut: Arc<str>,
    pub outcome: RecordedOutcome,
    /// The digest of the bytes of the test's file the run read: held against the saved bytes
    /// of the file now (`현재` / `낡음`).
    pub file_digest: hbs_schema::Digest,
    /// The record's roles with what drove each and its verification levels (package UXR-RUN2):
    /// a bench run's verdict says its drivers' levels in the explorer's tooltip.
    pub roles: Arc<[hbs_record::RoleRef]>,
}

/// The last record of each test in the DUT profile `dut` (a path from `root`) and the target
/// `target`, by the test file's path from `root` and the test's title: of the records of
/// `entries` run in that profile and target, the newest that holds the test (the order is the
/// history's: the start, then the folder). A record holds the tests it entered and the ones its
/// end left unrun; one that did not end also holds every test of its test files its selection
/// chose, with `indexed` giving the tests of a file from the project's index: such a test is
/// [`RecordedOutcome::Unfolded`], never the verdict of an earlier record. A record whose header
/// could not be read is not of the profile and target: it holds no test here.
pub fn last_records<'a>(
    entries: &[crate::RunEntry],
    root: &Path,
    dut: &Path,
    target: hbs_schema::Source,
    indexed: &dyn Fn(&Path) -> Vec<IndexedTest<'a>>,
) -> HashMap<(PathBuf, Arc<str>), LastRecord> {
    let mut last: HashMap<(PathBuf, Arc<str>), LastRecord> = HashMap::new();
    let mut ordered: Vec<&crate::RunEntry> = entries.iter().collect();
    ordered.sort_by(|a, b| (&a.started_utc, &a.folder).cmp(&(&b.started_utc, &b.folder)));
    for entry in ordered {
        let (Some(header), Some(started)) = (entry.header.as_deref(), &entry.started_utc) else {
            continue;
        };
        if header.target != target || dut_from_root(header, root).as_deref() != Some(dut) {
            continue;
        }
        let complete = matches!(
            entry.state,
            crate::EntryState::Recorded { complete: true, .. }
        );
        let roles: Arc<[hbs_record::RoleRef]> = header.roles.iter().cloned().collect();
        let mut put = |file: PathBuf, title: Arc<str>, outcome: RecordedOutcome, index: usize| {
            let Some(input) = header.inputs.get(index) else {
                return;
            };
            last.insert(
                (file, title),
                LastRecord {
                    folder: entry.folder.clone(),
                    started_utc: started.clone(),
                    target: header.target,
                    dut: header.dut.name.as_str().into(),
                    outcome,
                    file_digest: input.input.clone(),
                    roles: roles.clone(),
                },
            );
        };
        let mut held: Vec<(usize, Arc<str>)> = Vec::new();
        for test in entry.tests.iter() {
            if let Some(file) = input_from_root(header, test.input, root) {
                held.push((test.input, test.title.clone()));
                put(file, test.title.clone(), test.outcome.clone(), test.input);
            }
        }
        if complete {
            continue;
        }
        // A record that did not end: the tests its selection chose of its test files, as the
        // index names them now.
        let selection = &header.selection;
        for (index, input) in header.inputs.iter().enumerate() {
            if input.kind != InputKind::Test {
                continue;
            }
            let Some(file) = input_from_root(header, index, root) else {
                continue;
            };
            for test in indexed(&file) {
                let chosen = selection.is_empty()
                    || selection
                        .tests
                        .iter()
                        .any(|name| name == test.title || Some(name.as_str()) == test.id)
                    || test.tags.is_some_and(|tags| {
                        selection
                            .tags
                            .iter()
                            .any(|tag| tags.iter().any(|t| **t == *tag.as_str()))
                    });
                if chosen && !held.iter().any(|(i, t)| *i == index && **t == *test.title) {
                    put(
                        file.clone(),
                        test.title.into(),
                        RecordedOutcome::Unfolded,
                        index,
                    );
                }
            }
        }
    }
    last
}
