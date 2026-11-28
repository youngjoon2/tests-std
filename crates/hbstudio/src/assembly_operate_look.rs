//! The look operations (contract 59, 3.1): facts made from the snapshots the screen draws, once
//! when the operation is performed (never while drawing).
use super::{phrase, text};
use crate::assembly::Assembly;
use gpui::{App, Context};
use hbs_assist::operate::{
    Approval, BenchState, Choice, DocumentState, Fact, Facts, Frame, Halt, Operation,
    PersonLineKind, PersonQuestion, RecordEntry, RecordsFacts, RunFacts, RunSelection,
    RunTargetChoice, StateFacts, TimeLeft, VerdictCount, Word, Words,
};
use hbs_schema::language::{Language, StatusWord};
use std::num::{NonZeroU32, NonZeroU64};
use std::path::Path;
use std::sync::Arc;

/// The records of one `list_records` page (contract 59, 3.1: `RECORD_PAGE`); the facts' builder
/// refuses a longer page.
const RECORD_PAGE: usize = 64;

/// `이 판에서 지을 수 없는 사실: {member}`: a fact the contract asks for that no model surface of
/// this version gives the assembly (the report names each). Said, never filled with a guess.
pub(super) fn not_given(member: &str) -> Words {
    super::render(|lang| {
        hbs_ui::ui_format!(
            lang,
            "Facts this version cannot give: {member}",
            "이 판에서 지을 수 없는 사실: {member}"
        )
    })
}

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
/// (`board.dut.toml` → `board`, `desk1.bench.toml` → `desk1`).
pub(super) fn chosen_name(path: &Path, suffix: &str) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    let lower = name.to_ascii_lowercase();
    lower
        .strip_suffix(suffix)
        .map(|stem| name[..stem.len()].to_owned())
        .filter(|stem| !stem.is_empty())
}

fn both(make: impl Fn(Language) -> String) -> Words {
    super::spoken(make)
}

impl Assembly {
    pub(super) fn perform_look(
        &mut self,
        card: u64,
        operation: &Arc<Operation>,
        approval: Approval,
        cx: &mut Context<Self>,
    ) {
        let facts = match &**operation {
            Operation::GetState => self.state_facts(cx).map(Facts::GetState),
            Operation::GetRun => self.run_facts(cx).map(Facts::GetRun),
            Operation::ListRecords { offset } => self
                .records_facts(offset.unwrap_or(0), cx)
                .map(Facts::ListRecords),
            Operation::GetRecord { .. } => Err(not_given("record")),
            Operation::ListTests { .. } => Err(not_given("files[].tests[].line")),
            Operation::ListProfiles => Err(not_given("profiles[].extends")),
            Operation::ListBenches => Err(not_given("benches[].devices")),
            Operation::ListPacks => Err(not_given("packs[].levels")),
            Operation::GetDiagnostics { .. } => Err(not_given("diagnostics")),
            Operation::GetPlan { .. } => Err(not_given("plan")),
            _ => Err(super::misrouted()),
        };
        match facts {
            Ok(facts) => self.finish_facts(card, operation, approval, facts, cx),
            Err(reason) => self.could_not(card, reason, cx),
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
                // A path outside the project is not a fact (3's paths): its tab is left out.
                let Some(path) = project_path_of(root.as_deref(), &doc.path).and_then(text) else {
                    continue;
                };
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
                Some(run) => both(|lang| run.state_words(lang)),
                None => super::word(StatusWord::NoActiveRun),
            },
            without_approval: self
                .models
                .settings
                .read(cx)
                .snapshot()
                .agent_operations_without_approval(),
            turn: NonZeroU64::new(turn).ok_or_else(|| not_given("turn"))?,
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
                tests: vec![text(name.to_string()).ok_or_else(|| not_given("run.selection"))?],
                tags: Vec::new(),
            },
            hbs_runs::RunScope::Tag(name) => RunSelection {
                tests: Vec::new(),
                tags: vec![text(name.as_str()).ok_or_else(|| not_given("run.selection"))?],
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
                    kind: text(kind).ok_or_else(|| not_given("run.position.kind"))?,
                    title: f.title.to_string(),
                    line: NonZeroU32::new(f.step.line)
                        .ok_or_else(|| not_given("run.position.line"))?,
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
                    _ => return Err(not_given("run.person.line")),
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
                        verdict: Word {
                            spelling: None,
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
        // The halt the run panel shows (3.1): a debug run held at a pause, a breakpoint or a
        // failure, with its line; a halt state this version does not know is a fact not given.
        let halt = match run.debug.as_deref() {
            Some(debug) if run.phase != hbs_runs::Phase::Ended => match &debug.state {
                hbs_runs::Known::Known(state) => {
                    let word = match state {
                        hbs_runs::DebugState::Paused => Some(StatusWord::Paused),
                        hbs_runs::DebugState::AtBreakpoint => Some(StatusWord::PausedBreakpoint),
                        hbs_runs::DebugState::AtFailure => Some(StatusWord::PausedFailureOrError),
                        _ => None,
                    };
                    match word {
                        Some(word) => Some(Halt {
                            state: super::word(word),
                            line: debug
                                .step
                                .as_ref()
                                .and_then(|step| NonZeroU32::new(step.line))
                                .ok_or_else(|| not_given("run.halt.line"))?,
                        }),
                        None => None,
                    }
                }
                hbs_runs::Known::Unrecognized(_) => return Err(not_given("run.halt.state")),
            },
            _ => None,
        };
        // Who started it (8): the record's member, or for a run with no record yet the start's
        // own (`RunView::started_by`, a record value through `hbs_runs::StartedByRecord`).
        let started_by = match results {
            Some(record) => record.started_by().cloned(),
            None => run.started_by().map(hbs_runs::StartedByRecord::Read),
        };
        Ok(Some(RunFacts {
            state: both(|lang| run.state_words(lang)),
            stage,
            file: named(&request.file.path).ok_or_else(|| not_given("run.file"))?,
            selection,
            profile: request
                .profile_chain
                .first()
                .and_then(|p| chosen_name(&p.path, ".dut.toml"))
                .and_then(text)
                .ok_or_else(|| not_given("run.profile"))?,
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
            hbs_runs::HistoryState::Failed { detail, .. } => return Err(super::localized(detail)),
            hbs_runs::HistoryState::NotRead | hbs_runs::HistoryState::Reading => {
                return Err(phrase("Searching", "찾는 중"));
            }
        };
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
                    .ok_or_else(|| not_given("records[].id"))?;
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
                            Some(super::spoken(|lang| error.message_in(lang)))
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

#[cfg(test)]
mod tests {
    use super::*;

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
