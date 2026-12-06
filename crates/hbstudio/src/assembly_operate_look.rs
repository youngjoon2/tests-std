//! The look operations (contract 59, 3.1): facts made from the snapshots the screen draws, once
//! when the operation is performed (never while drawing).
use super::{phrase, text, unwritable};
use crate::assembly::Assembly;
use gpui::{App, AppContext, Context};
use hbs_assist::operate::{
    Approval, Basis, BenchFact, BenchState, BenchesFacts, Choice, DeviceFact, DocumentState,
    EndState, Fact, Facts, Frame, Halt, Operation, PackFact, PackPlace, PacksFacts, PersonLineKind,
    PersonQuestion, ProfileFact, ProfilesFacts, RecordEntry, RecordFacts, RecordTest, RecordsFacts,
    RunFacts, RunSelection, RunTargetChoice, StateFacts, TestEntry, TestListPage, TestsFacts, Text,
    TimeLeft, Unreadable, VerdictCount, Word, Words,
};
use hbs_schema::language::{Language, StatusWord};
use std::num::{NonZeroU32, NonZeroU64};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The records of one `list_records` page (contract 59, 3.1: `RECORD_PAGE`); the facts' builder
/// refuses a longer page.
const RECORD_PAGE: usize = 64;

/// The tests of one `get_record` page (contract 59, 3.1: `TEST_PAGE`); the facts' builder
/// refuses a longer page.
const TEST_PAGE: usize = 32;

/// The project path of `path` (names joined with `/` from `root`); `None` outside the project.
pub(super) fn project_path_of(root: Option<&Path>, path: &Path) -> Option<String> {
    let relative = path.strip_prefix(root?).ok()?;
    let names: Option<Vec<&str>> = relative
        .components()
        .map(|c| match c {
            std::path::Component::Normal(name) => name.to_str(),
            _ => None,
        })
        .collect();
    let names = names?;
    (!names.is_empty()).then(|| names.join("/"))
}

/// The name a file of `kind` is chosen by: its file name without the kind's double extension
/// (`board.dut.toml` → `board`, `desk1.bench.toml` → `desk1`). The bench rerun confirmation
/// names its rows with it too (package KEY-G1).
pub(crate) fn chosen_name(path: &Path, suffix: &str) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    let lower = name.to_ascii_lowercase();
    lower
        .strip_suffix(suffix)
        .map(|stem| name[..stem.len()].to_owned())
        .filter(|stem| !stem.is_empty())
}

use super::paths::{place_in, role};

fn both(make: impl Fn(Language) -> String) -> Words {
    super::spoken(make)
}

/// A run's state words as an AI operation gives them: each host location an end holds (the input
/// a refusal names, those of the engine's own words) by its place (contract 59, 7; judgment
/// J91): in the open project by its path from there, the run's record folder, this PC's store
/// and the installed engine by their roles, any other by `실행 입력`.
pub(super) fn run_state(run: &hbs_runs::RunView, places: &super::paths::HostPlaces) -> Words {
    both(|lang| {
        run.state_words_with_paths(lang, &|path| {
            places.place(lang, Some(&run.request.out), path, role::RUN_INPUT)
        })
    })
}

/// A record's read failure as an AI operation gives it: each location of the record store by
/// its place in the open project, which is the folder the app opened (judgment J84: the records
/// beside a project file found above it are outside it).
fn record_unread(error: &hbs_runs::ResultsError, root: Option<&Path>) -> Words {
    super::spoken(|lang| {
        error.message_with_paths(lang, |path| place_in(lang, root, path, role::RUN_RECORD))
    })
}

/// Why the record folder `out` could not be listed, as the results panel says it, with the folder
/// by its place in the open project: `쓸 수 없음({자리}: {원인})`.
fn history_failed(
    out: &Path,
    detail: &hbs_schema::language::LocalizedText,
    root: Option<&Path>,
) -> Words {
    super::spoken(|lang| {
        hbs_schema::human_format!(
            lang,
            "Unavailable ({}: {})",
            "쓸 수 없음({}: {})",
            place_in(lang, root, out, role::RUN_RECORD),
            detail.text(lang)
        )
    })
}

impl Assembly {
    pub(super) fn perform_look(
        &mut self,
        card: u64,
        operation: &Arc<Operation>,
        approval: Approval,
        paths: &[PathBuf],
        cx: &mut Context<Self>,
    ) {
        let facts = match &**operation {
            Operation::GetState => self.state_facts(cx).map(Facts::GetState),
            Operation::GetRun => self.run_facts(cx).map(Facts::GetRun),
            Operation::ListRecords { offset } => self
                .records_facts(offset.unwrap_or(0), cx)
                .map(Facts::ListRecords),
            Operation::GetRecord { id, offset } => {
                let history = self.models.runs.read(cx).snapshot();
                let root = self.project_root(cx);
                let id = id.clone();
                let offset = offset.unwrap_or(0);
                self.look_in_background(
                    card,
                    operation.clone(),
                    approval,
                    move || {
                        let entry = match &history.history {
                            hbs_runs::HistoryState::Ready(entries) => entries.iter().find(|e| {
                                e.folder.file_name().and_then(|name| name.to_str()) == Some(&id)
                            }),
                            _ => None,
                        }
                        .ok_or_else(|| super::Outcome::Unavailable {
                            card,
                            reason: super::act::no_record(&id),
                        })?;
                        let exit_code = match entry.state {
                            hbs_runs::EntryState::Recorded { exit, .. } => Some(exit as i64),
                            _ => None,
                        };
                        let root = root.as_deref();
                        let results = hbs_runs::RunResults::read_from(&entry.folder)
                            .map_err(|error| record_unread(&error, root));
                        results
                            .and_then(|results| {
                                record_facts(&id, &results, exit_code, offset, root)
                            })
                            .map(Facts::GetRecord)
                            .map_err(|reason| super::Outcome::CouldNotPerform {
                                card,
                                approval,
                                reason,
                            })
                    },
                    cx,
                );
                return;
            }
            Operation::ListTests { .. } => {
                let snapshot = self.scanned(cx);
                let only = paths.first().cloned();
                self.look_in_background(
                    card,
                    operation.clone(),
                    approval,
                    move || {
                        snapshot
                            .ok_or_else(|| {
                                phrase("Searching", hbs_view_explorer::EXPLORER_SCANNING)
                            })
                            .and_then(|snapshot| {
                                Self::tests_facts(card, &snapshot, only.as_deref())
                            })
                            .map(Facts::ListTests)
                            .map_err(|reason| super::Outcome::CouldNotPerform {
                                card,
                                approval,
                                reason,
                            })
                    },
                    cx,
                );
                return;
            }
            Operation::ListProfiles | Operation::ListBenches => {
                self.picker_facts_for(card, operation, approval, cx);
                return;
            }
            Operation::ListPacks => self.packs_facts(cx).map(Facts::ListPacks),
            _ => Err(super::misrouted()),
        };
        match facts {
            Ok(facts) => self.finish_facts(card, operation, approval, facts, cx),
            Err(reason) => self.could_not(card, reason, cx),
        }
    }

    /// `list_tests` (3.1): the explorer's test rows, of the test file at `only` or of every test
    /// file of the project, in the explorer's order. The rows are the test index's, of the saved
    /// bytes (the explorer's, OD-30: `basis` `saved`, its `저장된 내용 기준` too), each test at the
    /// line of its `test` line in those bytes; a file not indexed yet or not readable is the
    /// explorer's note of it, tags not known are not known.
    fn tests_facts(
        card: u64,
        snapshot: &hbs_workspace::ProjectSnapshot,
        only: Option<&Path>,
    ) -> Result<TestsFacts, Words> {
        let root = snapshot.root();
        let codec = super::fact_error_words;
        let mut page = TestListPage::new(card).map_err(codec)?;
        for (number, entry) in (0u32..).zip(snapshot.entries()) {
            if snapshot.kind(number) != Some(hbs_workspace::FileKind::Test) {
                continue;
            }
            let at = root.join(&entry.path);
            if only.is_some_and(|only| *only != at) {
                continue;
            }
            let path = project_path_of(Some(root), &at)
                .and_then(text)
                .ok_or_else(|| unwritable("files[].path"))?;
            let index = snapshot.index(number);
            let unreadable = match index {
                Some(hbs_workspace::FileIndex::Tests(_)) => None,
                Some(hbs_workspace::FileIndex::Unreadable(error)) => Some(super::render(|lang| {
                    hbs_view_explorer::open_error_note(lang, error)
                        .as_ref()
                        .to_owned()
                })),
                _ => Some(phrase("Searching", hbs_view_explorer::EXPLORER_SCANNING)),
            };
            if !page.file(path, Basis::Saved, unreadable).map_err(codec)? {
                break;
            }
            if let Some(hbs_workspace::FileIndex::Tests(tests)) = index {
                for (at, test) in tests.iter().enumerate() {
                    let entry = TestEntry {
                        id: match &test.key {
                            hbs_workspace::TestKey::Id(id) => {
                                Some(text(&**id).ok_or_else(|| unwritable("tests[].id"))?)
                            }
                            hbs_workspace::TestKey::Title(_) => None,
                        },
                        title: test.title.to_string(),
                        tags: match &test.tags {
                            hbs_workspace::Tags::Known(names) => Fact::Known(
                                names
                                    .iter()
                                    .map(|name| text(&**name))
                                    .collect::<Option<Vec<_>>>()
                                    .ok_or_else(|| unwritable("tests[].tags"))?,
                            ),
                            hbs_workspace::Tags::Unknown => Fact::Unknown(phrase(
                                "Could not read tags",
                                hbs_view_explorer::EXPLORER_TAGS_UNKNOWN,
                            )),
                        },
                        line: snapshot
                            .test_line(number, at)
                            .ok_or_else(|| unwritable("tests[].line"))?,
                    };
                    if !page.test(entry).map_err(codec)? {
                        return Ok(page.finish());
                    }
                }
            }
        }
        Ok(page.finish())
    }

    /// `list_profiles`, `list_benches` (3.1): the files of the status bar's pickers (the scan's
    /// DUT profiles, or its bench files, in the scan's order), each read on the background
    /// executor as the engine reads it: a profile's chain (`read_profile_chain`, its parents
    /// nearest first), a bench file's devices by name and driver (`saved_bench_devices`). A file
    /// that cannot be read is `unreadable` with why.
    fn picker_facts_for(
        &mut self,
        card: u64,
        operation: &Arc<Operation>,
        approval: Approval,
        cx: &mut Context<Self>,
    ) {
        let Some(snapshot) = self.scanned(cx) else {
            self.could_not(
                card,
                phrase("Searching", hbs_view_explorer::EXPLORER_SCANNING),
                cx,
            );
            return;
        };
        let profiles = matches!(**operation, Operation::ListProfiles);
        let kind = if profiles {
            hbs_workspace::FileKind::DutProfile
        } else {
            hbs_workspace::FileKind::Bench
        };
        let root = snapshot.root().clone();
        let files: Vec<PathBuf> = snapshot
            .files()
            .iter()
            .filter(|file| snapshot.kind(file.entry) == Some(kind))
            .filter_map(|file| snapshot.entries().get(file.entry as usize))
            .map(|entry| root.join(&entry.path))
            .collect();
        if let Some(held) = &mut self.operate.held {
            held.wait = super::Wait::Looking;
        }
        let made = cx.background_spawn(async move {
            if profiles {
                profiles_facts(&root, &files).map(Facts::ListProfiles)
            } else {
                benches_facts(&root, &files).map(Facts::ListBenches)
            }
        });
        let operation = operation.clone();
        cx.spawn(async move |this, cx| {
            let made = made.await;
            let _ = this.update(cx, |this, cx| {
                if this
                    .held(card)
                    .is_none_or(|held| !matches!(held.wait, super::Wait::Looking))
                {
                    return;
                }
                match made {
                    Ok(facts) => this.finish_facts(card, &operation, approval, facts, cx),
                    Err(reason) => this.could_not(card, reason, cx),
                }
            });
        })
        .detach();
    }

    /// `list_packs` (3.1): the pack manager's rows of the registry it shows, one per pack and
    /// place, with the manager's words of its state (`hbs_view_packs::pack_state_text_in`), and
    /// its registry problems' words (`registry_problem_fact_in`). While the registry loads the
    /// manager says `찾는 중`: so does the card.
    fn packs_facts(&self, cx: &App) -> Result<PacksFacts, Words> {
        let Some(registries) = self.models.registries() else {
            return Err(super::one_line(&self.fixed.no_packs));
        };
        let state = registries.read(cx).state();
        let hbs_workspace::RegistryState::Ready(ready) = &*state else {
            return Err(phrase("Searching", "찾는 중"));
        };
        let registry = &ready.snapshot().registry;
        let mut packs = Vec::new();
        for pack in registry.packs() {
            for place in &pack.places {
                packs.push(PackFact {
                    id: text(pack.id.as_str()).ok_or_else(|| unwritable("packs[].id"))?,
                    version: text(pack.version.as_str())
                        .ok_or_else(|| unwritable("packs[].version"))?,
                    place: match place.as_str() {
                        "product" => PackPlace::Product,
                        "user" => PackPlace::User,
                        "project" => PackPlace::Project,
                        other => return Err(unwritable(&format!("packs[].place {other}"))),
                    },
                    state: Word {
                        spelling: text(pack.state.as_str()),
                        words: super::render(|lang| {
                            hbs_view_packs::pack_state_text_in(lang, pack.state).to_owned()
                        }),
                    },
                });
            }
        }
        let problems = registry
            .problems()
            .iter()
            .map(|problem| {
                super::render(|lang| hbs_view_packs::registry_problem_fact_in(lang, problem))
            })
            .collect();
        Ok(PacksFacts { packs, problems })
    }

    /// Project only the requested facts and encode their bounded reply on the background worker.
    fn look_in_background(
        &mut self,
        card: u64,
        operation: Arc<Operation>,
        approval: Approval,
        build: impl FnOnce() -> Result<Facts, super::Outcome> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        if let Some(held) = &mut self.operate.held {
            held.wait = super::Wait::Looking;
        }
        let work = cx.background_spawn(async move {
            match build() {
                Ok(facts) => super::facts_outcome(card, &operation, approval, &facts),
                Err(outcome) => outcome,
            }
        });
        cx.spawn(async move |this, cx| {
            let outcome = work.await;
            let _ = this.update(cx, |this, cx| {
                if this
                    .held(card)
                    .is_some_and(|held| matches!(held.wait, super::Wait::Looking))
                {
                    this.finish(card, outcome, cx);
                }
            });
        })
        .detach();
    }

    /// The open folder's scan the explorer shows: the ready one, or while a new scan runs the
    /// one before it.
    pub(super) fn scanned(&self, cx: &App) -> Option<Arc<hbs_workspace::ProjectSnapshot>> {
        match &*self.models.project.read(cx).state() {
            hbs_workspace::ProjectState::Ready(snapshot)
            | hbs_workspace::ProjectState::Scanning {
                previous: Some(snapshot),
                ..
            } => Some(snapshot.clone()),
            _ => None,
        }
    }

    /// `get_state` (3.1): the status bar, the document tabs, the bench and run panels.
    fn state_facts(&self, cx: &App) -> Result<StateFacts, Words> {
        let root = self.project_root(cx);
        let project = root
            .as_deref()
            .and_then(|r| r.file_name())
            .and_then(|n| n.to_str())
            .and_then(text);
        let mut documents = Vec::new();
        let mut documents_outside = 0u64;
        if let Some(shell) = &self.shell {
            let shell = shell.read(cx);
            let active = shell.active_tab();
            for tab in shell.tabs().iter() {
                let Some(doc) = self
                    .document_of(&tab.id)
                    .and_then(|id| self.models.documents.read(cx).snapshot(id))
                else {
                    continue;
                };
                // A path outside the project is not a fact (3's paths): its tab is counted, its
                // path is not given.
                if !root
                    .as_deref()
                    .is_some_and(|root| doc.path.starts_with(root))
                {
                    documents_outside += 1;
                    continue;
                }
                let path = project_path_of(root.as_deref(), &doc.path)
                    .and_then(text)
                    .ok_or_else(|| unwritable("documents[].path"))?;
                documents.push(DocumentState {
                    path,
                    unsaved: doc.dirty,
                    saving: doc.saving.is_some(),
                    active: active.as_ref() == Some(&tab.id),
                });
            }
        }
        let context = self.models.context.read(cx).snapshot();
        let chosen = |path: Option<&Path>, suffix: &str| match path {
            None => Choice::NotChosen,
            Some(path) => match chosen_name(path, suffix).and_then(text) {
                Some(name) => Choice::Chosen(name),
                None => Choice::Unavailable(phrase("Name unknown", "이름 알 수 없음")),
            },
        };
        let station = self.models.station.read(cx).snapshot();
        let runs = self.models.runs.read(cx).snapshot();
        let turn = self.models.assist.read(cx).conversation().turns();
        Ok(StateFacts {
            project,
            documents,
            documents_outside,
            dut: chosen(context.dut.as_deref(), ".dut.toml"),
            bench: chosen(context.bench.as_deref(), ".bench.toml"),
            target: match context.target {
                None => Choice::NotChosen,
                Some(hbs_workspace::Target::Simulation) => {
                    Choice::Chosen(RunTargetChoice::Simulated)
                }
                Some(hbs_workspace::Target::Bench) => Choice::Chosen(RunTargetChoice::Bench),
            },
            bench_state: BenchState {
                state: both(|lang| station.bench.status_in(lang.labels())),
                connected: station.bench.connection.is_some(),
            },
            run_state: match runs.current.as_deref() {
                Some(run) => run_state(run, &self.host_places(cx)),
                None => super::word(StatusWord::NoActiveRun),
            },
            without_approval: self
                .models
                .settings
                .read(cx)
                .snapshot()
                .agent_operations_without_approval(),
            turn: NonZeroU64::new(turn).ok_or_else(|| unwritable("turn"))?,
        })
    }

    /// `get_run` (3.1): the run panel's run, `None` before any.
    fn run_facts(&self, cx: &App) -> Result<Option<RunFacts>, Words> {
        let runs = self.models.runs.read(cx).snapshot();
        let Some(run) = runs.current.as_deref() else {
            return Ok(None);
        };
        let root = self.project_root(cx);
        let request = &run.request;
        let named = |path: &Path| {
            project_path_of(root.as_deref(), path)
                .or_else(|| path.file_name().and_then(|n| n.to_str()).map(str::to_owned))
                .and_then(text)
        };
        let results = run
            .outcome
            .as_ref()
            .and_then(|outcome| outcome.results.as_ref().ok());
        let stage = both(|lang| {
            match results {
                Some(record) => hbs_runs::stage_text_in(
                    lang,
                    record.header().target,
                    record.refusal().map(|r| r.stage),
                ),
                None => hbs_runs::stage_text_in(lang, request.target.source(), None),
            }
            .to_string()
        });
        let selection = match &request.scope {
            hbs_runs::RunScope::File => RunSelection {
                tests: Vec::new(),
                tags: Vec::new(),
            },
            hbs_runs::RunScope::Test(name) => RunSelection {
                tests: vec![text(name.to_string()).ok_or_else(|| unwritable("run.selection"))?],
                tags: Vec::new(),
            },
            hbs_runs::RunScope::Tag(name) => RunSelection {
                tests: Vec::new(),
                tags: vec![text(name.as_str()).ok_or_else(|| unwritable("run.selection"))?],
            },
            hbs_runs::RunScope::Tests(names) => RunSelection {
                tests: names
                    .iter()
                    .map(|name| text(name.to_string()).ok_or_else(|| unwritable("run.selection")))
                    .collect::<Result<_, _>>()?,
                tags: Vec::new(),
            },
        };
        // The panel's frames, every one of them: a frame the facts cannot carry (an empty kind,
        // no line) is a fact not given, never a frame left out.
        let position = if run.phase != hbs_runs::Phase::Ended && !run.frames.is_empty() {
            let mut frames = Vec::with_capacity(run.frames.len());
            for f in run.frames.iter() {
                let kind = match &f.kind {
                    hbs_runs::Known::Known(hbs_runs::FrameKind::Test) => "test".to_owned(),
                    hbs_runs::Known::Known(hbs_runs::FrameKind::Group) => "group".to_owned(),
                    hbs_runs::Known::Known(hbs_runs::FrameKind::Step) => "step".to_owned(),
                    hbs_runs::Known::Unrecognized(word) => word.to_string(),
                };
                frames.push(Frame {
                    kind: text(kind).ok_or_else(|| unwritable("run.position.kind"))?,
                    title: f.title.to_string(),
                    line: NonZeroU32::new(f.step.line)
                        .ok_or_else(|| unwritable("run.position.line"))?,
                });
            }
            Some(frames)
        } else {
            None
        };
        let person = match run.person.as_deref() {
            None => None,
            Some(wait) => Some((
                wait,
                match &wait.asked.line {
                    hbs_runs::Known::Known(hbs_runs::PersonLine::Ask) => PersonLineKind::Ask,
                    hbs_runs::Known::Known(hbs_runs::PersonLine::Operator) => {
                        PersonLineKind::Operator
                    }
                    // A line this version does not know is no `ask` nor `operator` (FB-2).
                    _ => return Err(unwritable("run.person.line")),
                },
            )),
        };
        let person = person.map(|(wait, line)| {
            let left = match wait.left(cx.background_executor().now()) {
                Some(left) => TimeLeft::Seconds(left.as_secs()),
                None => {
                    TimeLeft::Unavailable(phrase("The wait is not measured", "기다림을 재지 않음"))
                }
            };
            PersonQuestion {
                line,
                text: wait.asked.text.to_string(),
                left,
            }
        });
        let verdicts = results.map(|record| {
            let [en, ko] =
                Language::ALL.map(|lang| hbs_runs::verdict_counts_in(lang, record.result()));
            en.into_iter()
                .zip(ko)
                .filter_map(|(en, ko)| {
                    Some(VerdictCount {
                        // The verdict axis' spelling of the count's verdict word (judgment
                        // AIC-P C2): the record's spelling, without the reason the words carry.
                        verdict: Word {
                            spelling: text(en.kind.as_str()),
                            words: Words {
                                en: en.word,
                                ko: ko.word,
                            },
                        },
                        count: NonZeroU64::new(en.count as u64)?,
                    })
                })
                .collect()
        });
        // The halt the run panel's debug band shows (3.1): a debug run held at a pause, a
        // breakpoint or a failure, with its line when the engine gave its step (a halt at no
        // step shows its state only: `null`); a state this version does not know is shown as
        // the band shows it, `이 버전이 모르는 값 {철자}` (FB-2), never left out.
        let halt = match run.debug.as_deref() {
            Some(debug) if run.phase != hbs_runs::Phase::Ended => {
                let state = match &debug.state {
                    hbs_runs::Known::Known(hbs_runs::DebugState::Paused) => {
                        Some(super::word(StatusWord::Paused))
                    }
                    hbs_runs::Known::Known(hbs_runs::DebugState::AtBreakpoint) => {
                        Some(super::word(StatusWord::PausedBreakpoint))
                    }
                    hbs_runs::Known::Known(hbs_runs::DebugState::AtFailure) => {
                        Some(super::word(StatusWord::PausedFailureOrError))
                    }
                    hbs_runs::Known::Known(_) => None,
                    hbs_runs::Known::Unrecognized(raw) => {
                        let phrase = StatusWord::ValueUnknownToThisVersion.phrase();
                        Some(Words {
                            en: format!("{} {raw}", phrase.english),
                            ko: format!("{} {raw}", phrase.korean),
                        })
                    }
                };
                match state {
                    Some(state) => Some(Halt {
                        state,
                        line: match &debug.step {
                            Some(step) => Some(
                                NonZeroU32::new(step.line)
                                    .ok_or_else(|| unwritable("run.halt.line"))?,
                            ),
                            None => None,
                        },
                    }),
                    None => None,
                }
            }
            _ => None,
        };
        // Who started it (8): the record's member, or for a run with no record yet the start's
        // own (`RunView::started_by`, a record value through `hbs_runs::StartedByRecord`).
        let started_by = match results {
            Some(record) => record.started_by().cloned(),
            None => run.started_by().map(hbs_runs::StartedByRecord::Read),
        };
        Ok(Some(RunFacts {
            state: run_state(run, &self.host_places(cx)),
            stage,
            file: named(&request.file.path).ok_or_else(|| unwritable("run.file"))?,
            selection,
            profile: request
                .profile_chain
                .first()
                .and_then(|p| chosen_name(&p.path, ".dut.toml"))
                .and_then(text)
                .ok_or_else(|| unwritable("run.profile"))?,
            engine_run: run.engine_run.as_deref().and_then(text),
            record: run
                .folder
                .as_deref()
                .and_then(|f| f.file_name())
                .and_then(|n| n.to_str())
                .and_then(text),
            position,
            person,
            halt,
            verdicts,
            started_by,
        }))
    }

    /// `list_records` (3.1): the results panel's history, read as the panel reads it.
    fn records_facts(&self, offset: u64, cx: &App) -> Result<RecordsFacts, Words> {
        let runs = self.models.runs.read(cx).snapshot();
        let entries = match &runs.history {
            hbs_runs::HistoryState::Ready(entries) => entries.clone(),
            hbs_runs::HistoryState::Failed { out, detail } => {
                return Err(history_failed(
                    out,
                    detail,
                    self.project_root(cx).as_deref(),
                ));
            }
            hbs_runs::HistoryState::NotRead | hbs_runs::HistoryState::Reading => {
                return Err(phrase("Searching", "찾는 중"));
            }
        };
        let root = self.project_root(cx);
        let total = entries.len() as u64;
        fn unknown<T>() -> Fact<T> {
            Fact::Unknown(phrase("Header not read", "머리를 읽지 못함"))
        }
        let records = entries
            .iter()
            .skip(usize::try_from(offset).unwrap_or(usize::MAX))
            .take(RECORD_PAGE)
            .map(|entry| {
                // A record whose folder name is no text is a fact not given, never a record
                // left out of the page.
                let id = entry
                    .folder
                    .file_name()
                    .and_then(|name| name.to_str())
                    .and_then(text)
                    .ok_or_else(|| unwritable("records[].id"))?;
                Ok(RecordEntry {
                    id,
                    started_utc: entry
                        .started_utc
                        .as_deref()
                        .and_then(text)
                        .map_or_else(unknown, Fact::Known),
                    target: entry.target.map_or_else(unknown, Fact::Known),
                    exit_code: match &entry.state {
                        hbs_runs::EntryState::Recorded { exit, .. } => Some(*exit as i64),
                        hbs_runs::EntryState::Unreadable(_) => None,
                    },
                    complete: match &entry.state {
                        hbs_runs::EntryState::Recorded { complete, .. } => Some(*complete),
                        hbs_runs::EntryState::Unreadable(_) => None,
                    },
                    started_by: match entry.started_by() {
                        Some(by) => Fact::Known(by.cloned()),
                        None => unknown(),
                    },
                    // The results panel's row of a record it could not read: its reason.
                    unreadable: match &entry.state {
                        hbs_runs::EntryState::Unreadable(error) => {
                            Some(record_unread(error, root.as_deref()))
                        }
                        hbs_runs::EntryState::Recorded { .. } => None,
                    },
                })
            })
            .collect::<Result<_, Words>>()?;
        Ok(RecordsFacts {
            total,
            offset: offset.min(total),
            records,
        })
    }
}

/// `get_record`'s facts of the record `results` (its folder's name `id`), the page of its tests
/// from `offset`. Blocking (the evidence rows and the ids read the record's input copies).
fn record_facts(
    id: &str,
    results: &hbs_runs::RunResults,
    exit_code: Option<i64>,
    offset: u64,
    root: Option<&Path>,
) -> Result<RecordFacts, Words> {
    let header = results.header();
    let folded = results.result();
    let total = folded.tests.len() + folded.not_run.len();
    let start = usize::try_from(offset).unwrap_or(usize::MAX).min(total);
    let end = total.min(start.saturating_add(TEST_PAGE));
    let mut evidence = hbs_view_results::test_page_evidence(results, start..end).into_iter();
    let mut lookup = results.test_id_lookup();
    let mut test_id = |step: &hbs_schema::StepRef| -> Result<Option<Text>, Words> {
        match lookup(step) {
            Ok(Some(name)) => Ok(Some(
                text(name.as_str()).ok_or_else(|| unwritable("tests[].id"))?,
            )),
            Ok(None) => Ok(None),
            Err(error) => Err(super::spoken(|lang| {
                error.message_with_paths(lang, &|path| place_in(lang, root, path, role::RUN_RECORD))
            })),
        }
    };
    let mut tests = Vec::new();
    for at in start..end {
        if let Some(test) = folded.tests.get(at) {
            let verdict = Word {
                spelling: text(test.verdict.kind().as_str()),
                words: super::spoken(|lang| {
                    hbs_runs::aborted_by_end_in(lang, test)
                        .unwrap_or_else(|| hbs_runs::verdict_text_in(lang, test.verdict))
                }),
            };
            let rows = evidence
                .next()
                .ok_or_else(|| unwritable("tests[].evidence"))?;
            tests.push(RecordTest {
                title: test.title.clone(),
                id: test_id(&test.step)?,
                verdict,
                evidence: rows.into_iter().map(|[en, ko]| Words { en, ko }).collect(),
            });
        } else if let Some(unrun) = folded.not_run.get(at - folded.tests.len()) {
            tests.push(RecordTest {
                title: unrun.title.clone(),
                id: test_id(&unrun.step)?,
                verdict: Word {
                    spelling: text(hbs_schema::VerdictKind::NotEvaluated.as_str()),
                    words: super::spoken(|lang| hbs_runs::not_run_verdict_in(lang, unrun.reason)),
                },
                evidence: Vec::new(),
            });
        }
    }
    let mut end_states = Vec::new();
    for end in results.end_states() {
        let state = end.channel.state;
        end_states.push(EndState {
            role: text(end.channel.role.as_str()).ok_or_else(|| unwritable("end_states[].role"))?,
            channel: text(end.channel.channel.as_str())
                .ok_or_else(|| unwritable("end_states[].channel"))?,
            state: Word {
                spelling: text(state.as_str()),
                words: super::render(|lang| {
                    hbs_view_results::end_state_text_in(lang, state).to_owned()
                }),
            },
        });
    }
    let mut flags = Vec::new();
    for flag in &header.flags {
        flags.push(text(flag.as_str()).ok_or_else(|| unwritable("flags"))?);
    }
    Ok(RecordFacts {
        id: text(id).ok_or_else(|| unwritable("id"))?,
        target: header.target,
        dut: text(header.dut.name.as_str()).ok_or_else(|| unwritable("dut"))?,
        started_utc: text(header.started_utc.as_str())
            .ok_or_else(|| unwritable("record.started_utc"))?,
        started_by: results.started_by().cloned(),
        complete: folded.complete,
        exit_code,
        flags,
        offset: start as u64,
        tests,
        end_states,
        total_tests: total as u64,
    })
}

/// The project path and the picker's name of a file of the pickers.
fn picked(root: &Path, path: &Path, suffix: &str) -> Result<(Text, Text), Words> {
    let shown = project_path_of(Some(root), path)
        .and_then(text)
        .ok_or_else(|| unwritable("path"))?;
    let name = chosen_name(path, suffix)
        .and_then(text)
        .ok_or_else(|| unwritable("name"))?;
    Ok((shown, name))
}

/// `list_profiles`' facts of the DUT profile files `files` under `root`: each with the chain the
/// engine reads from it, its parents' names nearest first. Blocking.
fn profiles_facts(root: &Path, files: &[PathBuf]) -> Result<ProfilesFacts, Words> {
    let mut profiles = Vec::new();
    let mut unreadable = Vec::new();
    for path in files {
        let (shown, name) = picked(root, path, ".dut.toml")?;
        match hbs_workspace::read_profile_chain(path, &[]) {
            Ok(chain) => {
                let mut extends = Vec::new();
                for parent in chain.files.iter().skip(1) {
                    extends.push(
                        chosen_name(&parent.path, ".dut.toml")
                            .and_then(text)
                            .ok_or_else(|| unwritable("extends"))?,
                    );
                }
                profiles.push(ProfileFact {
                    name,
                    path: shown,
                    extends,
                });
            }
            Err(error) => unreadable.push(Unreadable {
                path: shown,
                reason: super::spoken(|lang| {
                    error.message_with_paths(lang, |path| {
                        place_in(lang, Some(root), path, role::DUT_PROFILE)
                    })
                }),
            }),
        }
    }
    Ok(ProfilesFacts {
        profiles,
        unreadable,
    })
}

/// `list_benches`' facts of the bench files `files` under `root`: each with its saved devices by
/// name and driver. Blocking.
fn benches_facts(root: &Path, files: &[PathBuf]) -> Result<BenchesFacts, Words> {
    let mut benches = Vec::new();
    let mut unreadable = Vec::new();
    for path in files {
        let (shown, name) = picked(root, path, ".bench.toml")?;
        match hbs_workspace::saved_bench_devices(path, Path::new(shown.as_str())) {
            Ok(devices) => {
                let mut listed = Vec::with_capacity(devices.len());
                for (device, driver) in devices {
                    listed.push(DeviceFact {
                        name: text(device.as_str()).ok_or_else(|| unwritable("devices[].name"))?,
                        driver: text(driver.as_str())
                            .ok_or_else(|| unwritable("devices[].driver"))?,
                    });
                }
                benches.push(BenchFact {
                    name,
                    path: shown,
                    devices: listed,
                });
            }
            Err(reason) => unreadable.push(Unreadable {
                path: shown,
                reason: super::localized(&reason),
            }),
        }
    }
    Ok(BenchesFacts {
        benches,
        unreadable,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Review FU3 A-F1 (`get_record`, `list_records`) and judgment J84: a record's read failure
    /// and the record folder's names its places from the open project's root; when the open
    /// folder is a subfolder of the project, the records beside the project file above it are
    /// outside, `실행 기록`. The system's text stays. Catches the absolute record path in the
    /// reason, a record of the open project named only by its role, and the system's text lost.
    #[test]
    fn record_failures_name_the_record_store_from_the_open_folder() {
        let project = Path::new(r"C:\EXAMPLE\project");
        let runs = project.join(".hbstudio").join("runs");
        let error = hbs_runs::ResultsError::Read {
            path: runs.join("r1").join("run.jsonl").into(),
            detail: hbs_schema::human_text!("EXAMPLE system", "EXAMPLE system"),
        };
        let detail = hbs_schema::human_text!("EXAMPLE listed", "EXAMPLE listed");
        let opened = project.join("sub");
        for (root, place) in [
            (opened.as_path(), ["Run record", "실행 기록"]),
            (project, [r".hbstudio\runs", r".hbstudio\runs"]),
        ] {
            let read = record_unread(&error, Some(root));
            let listed = history_failed(&runs, &detail, Some(root));
            for (words, system) in [(&read, "EXAMPLE system"), (&listed, "EXAMPLE listed")] {
                for (message, place) in [(&words.en, place[0]), (&words.ko, place[1])] {
                    assert!(
                        message.contains(place) && message.contains(system),
                        "{message}"
                    );
                    assert!(!message.contains(r"C:\EXAMPLE"), "{message}");
                }
            }
        }
        assert_eq!(
            history_failed(&runs, &detail, Some(project)).ko,
            r"쓸 수 없음(.hbstudio\runs: EXAMPLE listed)"
        );
    }

    /// Catches a path outside the project given as a fact, a `\` in a project path, and a
    /// chosen file's name that keeps its double extension or its case.
    #[test]
    fn facts_name_project_paths_and_chosen_files() {
        let root = Path::new(r"C:\EXAMPLE\example");
        assert_eq!(
            project_path_of(Some(root), &root.join("tests").join("a.hbt")).as_deref(),
            Some("tests/a.hbt")
        );
        assert_eq!(
            project_path_of(Some(root), Path::new(r"C:\EXAMPLE\other\a.hbt")),
            None
        );
        assert_eq!(project_path_of(None, &root.join("a.hbt")), None);
        assert_eq!(
            chosen_name(Path::new(r"C:\x\Board.DUT.toml"), ".dut.toml").as_deref(),
            Some("Board")
        );
        assert_eq!(chosen_name(Path::new(r"C:\x\.dut.toml"), ".dut.toml"), None);
        assert_eq!(
            chosen_name(Path::new(r"C:\x\desk1.bench.toml"), ".bench.toml").as_deref(),
            Some("desk1")
        );
    }
}
