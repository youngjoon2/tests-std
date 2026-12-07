//! Contracts 36–37. A selected run, its recorded evidence and its history.
mod control;
pub mod debug;
mod export;
mod load;
mod removal;
pub mod reviewed_input;
mod summary;
pub mod time_text;
pub use export::{ExportFailure, ExportFormat, ExportKind, ExportStep, ExportVersion};
pub use removal::{SelectedRemoval, SelectedRemovals};
pub use summary::{HistoryVerdicts, VerdictCount, verdict_counts_in};
mod recorded;
pub use recorded::{
    IndexedTest, LastRecord, RecordedOutcome, RecordedTest, dut_from_root, input_from_root,
    last_records, tests_of,
};
mod result;
pub use result::*;
mod words;
pub use words::{
    PREFLIGHT_SPELLINGS_WITHOUT_A_WORD, aborted_by_end_in, aborted_by_stop_in,
    computed_input_text_in, end_read_late_text_in, event_ordinal_text_in, left_by_suite_stop,
    let_source_text_in, not_run_text_in, not_run_verdict_in, origin_text_in, person_answer_text_in,
    preflight_refusal_text_in, slot_overrun_text_in, stop_text_in, suite_setup_failed_meaning_in,
    suite_setup_failed_verdict_in, suite_stop_text_in, suite_stopped_meaning_in,
    suite_stopped_text_in, test_verdict_reason_in, verdict_meaning_in, verdict_text_in,
    verdict_word_in,
};
#[cfg(feature = "fixtures")]
pub mod fixtures;

use gpui::{Context, EventEmitter};
use hbs_engine_client::{ClientEvent, EngineControl, EngineEnd, NotStarted};
use hbs_record::ExitCode;
use hbs_schema::{Digest, Name, Source};
use hbs_text::TextDocument;
use std::{cell::RefCell, path::Path, rc::Rc, sync::Arc};

pub use hbs_engine_client::{DebugChanged, DebugOperation, DebugState, Frame, FrameKind, Known};
/// FX-ASK2: a person line the engine asks the run's person, and the answers a person gives.
pub use hbs_engine_client::{PersonAsked, PersonLine, PersonReply};
/// Contract 59, 8 (package AIC-P round 3): who started a run as a record value, the value
/// [`RunEntry::started_by`] gives, so a model's reader can make one of [`RunView::started_by`].
pub use hbs_record::started_by::StartedByRecord;
/// Package UXR-RUN2: the roles of a record and their drivers' verification levels, as
/// [`LastRecord::roles`] holds them for the explorer's tooltip of a bench run's verdict.
pub use hbs_record::{Capability, CapabilityVerification, RoleRef, VerificationLevel};

/// A person line the engine of the current run asks its person (FX-ASK2, ADR 0043): the engine's
/// asking, when it reached the model and when its wait ends in real time, both on the model's
/// clock (the foreground executor's, which a windowless test advances by hand), and the answer
/// sent while its reply has not come. The engine's limit (`limit_ms`) is measured here in real
/// time: at `deadline` the model answers `timeout` (a simulated run's virtual time does not run
/// while a person answers). It goes away with the asking's end, which the engine says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonWait {
    pub asked: Arc<PersonAsked>,
    pub received: std::time::Instant,
    /// `received` plus the wait's length left when the engine asked (`until - at`). `None` when
    /// the model's clock cannot hold that instant (FX-ASK3 F3): the limit is then not measured
    /// and no `timeout` is sent; the model said why (`RunsEvent::ControlError`). The wire never
    /// gives a wait longer than its limit (`hbs_wire.md` 25.1.2), and the engine's limit is a
    /// minute at most, so the clock of this version holds it.
    pub deadline: Option<std::time::Instant>,
    pub answering: Option<PersonReply>,
}
impl PersonWait {
    /// The answers the person gives this line: `예` and `아니요` to an `ask`, `확인` to an
    /// `operator`. None to a line this version does not know: no answer is guessed for it.
    pub fn answers(&self) -> &'static [PersonReply] {
        match self.asked.line {
            Known::Known(PersonLine::Ask) => &[PersonReply::Yes, PersonReply::No],
            Known::Known(PersonLine::Operator) => &[PersonReply::Confirmed],
            Known::Unrecognized(_) => &[],
        }
    }
    /// What is left of the wait at `now`, in real time; zero once its limit is reached. `None`
    /// when the limit is not measured ([`PersonWait::deadline`]).
    pub fn left(&self, now: std::time::Instant) -> Option<std::time::Duration> {
        self.deadline
            .map(|deadline| deadline.saturating_duration_since(now))
    }
}

/// The instant a wait of `left` from `received` ends on the model's clock, or `None` when the
/// clock cannot hold it (FX-ASK3 F3): no instant is made up in its place.
pub fn person_deadline(
    received: std::time::Instant,
    left: std::time::Duration,
) -> Option<std::time::Instant> {
    received.checked_add(left)
}

/// FX-ASK3 (F1, C2): how the last person line the engine asked ended when no answer of the
/// person's ended it: the answer the line took instead, as the engine said it (`timeout` when its
/// wait reached its limit: the end the engine named, or the model's own `timeout` the engine
/// took). A line the person's answer ended, or a stop, a pause or the run's end withdrew, leaves
/// none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonEnd {
    pub asked: Arc<PersonAsked>,
    pub answer: Known<PersonReply>,
}
/// UXR-W3J: the names of a halt's place and what stopped a halt at a failure, as
/// [`Inspection::bindings`] and [`Inspection::stopped_by`] carry them.
pub use hbs_engine_client::{
    BindingEntry, BindingKind, BindingState, INSPECTION_ENTRIES_MAX, ManualArgument as ArgValue,
    MissingWhy, StopCause, StoppedBy, StoppedVerdict, ValueKind,
};
/// FX-LIVE: what a debug halt shows of its run, as [`DebugChanged::inspection`] carries it.
pub use hbs_engine_client::{
    HeldBy, HeldEntry, HeldKind, Inspection, ManualCompletion, ObserverEntry, ObserverMode,
    TargetEntry,
};
/// One input of a computed name ([`BindingEntry::computed_from`]).
pub use hbs_record::version5::ComputedInput;

/// Within a saved test file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunScope {
    File,
    /// One test, by the name the engine selects it with: the run settings give the test's
    /// `id` when it has one, else its title, and only a name that no other test of the file
    /// has as its title or `id` (decision D-16: exactly that test runs).
    Test(Arc<str>),
    Tag(Name),
    /// Several tests, each by the name that selects it alone among the tests of the run's files
    /// (package UXR-TEST, `실행: 실패한 것만 다시 실행`; decision D-16 for each name).
    Tests(Arc<[Arc<str>]>),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunInputFile {
    pub path: Arc<Path>,
    pub digest: Digest,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunTarget {
    Simulated,
    Bench { session: u64 },
}

impl RunTarget {
    pub fn source(&self) -> Source {
        match self {
            Self::Simulated => Source::Simulated,
            Self::Bench { .. } => Source::Bench,
        }
    }
}

/// A recorded refusal stops at its own stage, even if the requested target was a bench. The
/// word is in the window's language `lang`.
pub fn stage_text_in(
    lang: hbs_schema::language::Language,
    target: Source,
    refusal: Option<hbs_record::RefusalStage>,
) -> gpui::SharedString {
    match refusal {
        Some(stage) => refusal_stage_text(lang, stage.as_str()),
        None => match target {
            Source::Simulated => hbs_schema::language::StatusWord::SimulationRun
                .text(lang)
                .into(),
            Source::Bench => hbs_schema::language::StatusWord::BenchRun.text(lang).into(),
        },
    }
}
fn refusal_stage_text(lang: hbs_schema::language::Language, word: &str) -> gpui::SharedString {
    use hbs_record::RefusalStage;
    match RefusalStage::parse(word) {
        Some(RefusalStage::StaticCheck) => hbs_schema::language::StatusWord::StaticCheck
            .text(lang)
            .into(),
        Some(RefusalStage::Preflight) => hbs_schema::language::StatusWord::Preflight
            .text(lang)
            .into(),
        Some(RefusalStage::BenchSession) => {
            hbs_schema::language::StatusWord::BenchRun.text(lang).into()
        }
        _ => format!(
            "{} {word}",
            hbs_schema::language::StatusWord::ValueUnknownToThisVersion.text(lang)
        )
        .into(),
    }
}
#[cfg(test)]
#[test]
fn an_unrecognized_refusal_stage_retains_the_original_word() {
    assert_eq!(
        refusal_stage_text(hbs_schema::language::Language::Korean, "future_review").as_ref(),
        "이 버전이 모르는 값 future_review"
    );
    assert_eq!(
        refusal_stage_text(hbs_schema::language::Language::English, "future_review").as_ref(),
        "Value unknown to this version future_review"
    );
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunRequest {
    pub target: RunTarget,
    pub file: RunInputFile,
    pub scope: RunScope,
    /// Leaf first, each parent follows its child. Supplied by the saved input resolver.
    pub profile_chain: Arc<[RunInputFile]>,
    pub inputs: Arc<[RunInputFile]>,
    pub input_digest: Digest,
    pub out: Arc<Path>,
}

/// What the station knows of the engine session a run is asked to start in, read right before
/// the start (MON-FIX2): the session's generation, and the number the station gives the next run
/// monitor it opens (`hbs_station::StationSnapshot::next_run_monitor`). They stand in the run's
/// [`RunView::generation`] and [`RunView::monitor_from`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StartSession {
    pub generation: u64,
    pub monitor_from: u64,
}

/// What a run's start gives besides its [`RunRequest`] (FX-START; FR-UXB-25, FR-GAP-10 (2),
/// FR-GAP-14, FR-FNB-27): the run's other test files, the image overrides and real speed, and who
/// started it (contract 59, 8). The default is a person's run of the request's one file, the
/// profile's images and the virtual clock.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RunChoices {
    /// Physical name of the first test validated by the operation. Only the engine handoff uses it.
    pub selected_file: Option<Arc<Path>>,
    /// The test files after [`RunRequest::file`], in the order chosen, each with the run input
    /// digest of its own saved inputs (the workspace's of that file alone with the same DUT
    /// profile). Then [`RunRequest::input_digest`] is the first file's; the engine checks each
    /// (`run.start` member `test_inputs`). [`RunRequest::inputs`] holds the files of all.
    pub more: Arc<[RunMoreFile]>,
    /// The image files this PC runs with in place of the profile's (the command line's
    /// `--image <name>=<path>`): a name the DUT profile declares and the file chosen.
    pub images: Arc<[RunImage]>,
    /// A simulated run's virtual time does not go ahead of the wall clock (`run.start` member
    /// `real_time`). A bench run is in real time and never carries it.
    pub real_time: bool,
    /// An AI operation of a conversation starts the run, with the approval of its card (contract
    /// 59, 8; `run.start` member `requested_by`, which the engine writes into the record header
    /// as `started_by`). `None` (the default) is every other start, a person's: its bytes are
    /// those of before. "마지막 실행 다시" is a person's button and does not take it over
    /// ([`RunsSnapshot::last_choices`] never holds it).
    pub started_by: Option<hbs_record::started_by::StartedBy>,
    /// The run is the run suite of this file (ADR 0058, `hbs_runs.md` "P2-C"): the request's file
    /// and [`RunChoices::more`] are its entries' test files in entry order, the scope is
    /// [`RunScope::File`] (the entries select their tests), and the start carries the suite and its
    /// one run input digest instead of each file's. `None`: no suite.
    pub suite: Option<RunSuite>,
}

/// The run suite a run starts (ADR 0058): the suite file with its digest, its name, and the run
/// input digest of the whole suite (`hbs_files.md` 41.3) the engine checks (`input_sha256`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunSuite {
    pub file: RunInputFile,
    pub name: Arc<str>,
    pub input_digest: Digest,
}

/// A test file of a run after its first (FX-START).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunMoreFile {
    pub file: RunInputFile,
    pub input_digest: Digest,
}

/// An image override of a run (FX-START).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunImage {
    pub name: Name,
    pub path: Arc<Path>,
}

/// The runs of one choice of several DUT profiles, one run each (FX-START, judgment D-28, the
/// screen's share of `hbs run --dut a --dut b`): each its own record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunSeries {
    /// The DUT profiles, in the order they run.
    pub profiles: Arc<[Arc<Path>]>,
    /// The runs of the series that ended, in the order they ran.
    pub ended: Arc<[Arc<RunView>]>,
    /// Why the series stopped before its last profile ran, when it did: the profiles after the
    /// ended runs (and after the current one) do not run.
    pub stopped: Option<hbs_schema::language::LocalizedText>,
}

impl RunSeries {
    /// The ended runs, the worst first (the command line's exit code order of judgment D-28:
    /// 4, 2, 1, 0, 3). A run without an exit code (a refused start, an unknown outcome, a lost
    /// control) is worse than any: nothing says how it went. Equal runs keep their order.
    pub fn worst_first(&self) -> Vec<Arc<RunView>> {
        let mut runs = self.ended.to_vec();
        runs.sort_by_key(|run| severity(run.outcome.as_ref().and_then(|o| o.exit)));
        runs
    }
}

/// The place of an exit code in the order of judgment D-28 (FX-PROF: 4, 2, 1, 0, 3), worst first;
/// no code before all.
fn severity(exit: Option<ExitCode>) -> u8 {
    match exit {
        None => 0,
        Some(ExitCode::Unconfirmed) => 1,
        Some(ExitCode::Errored) => 2,
        Some(ExitCode::Failed) => 3,
        Some(ExitCode::Clean) => 4,
        Some(ExitCode::NothingRan) => 5,
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RunId(u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Starting,
    Running,
    StopRequested,
    Ended,
}
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EndCause {
    Finished,
    Stopped,
    ControlLost(hbs_record::ControlLoss),
    EngineEnded(EngineEnd),
    ClientError(Arc<hbs_engine_client::ClientError>),
    Refused(NotStarted),
    OutcomeUnknown(EngineEnd),
}
/// The person's stops the engine has accepted for a run, debug or not (contract 36). The first
/// goes through cleanup; the second skips cleanup and goes to the safe sequence (ux 7, design 7).
/// Both show the phase `StopRequested`; neither is sent twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AcceptedStops {
    None,
    Cleanup,
    SkippingCleanup,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunView {
    pub debug: Option<Arc<DebugChanged>>,
    /// Shared receipt time. A newly opened panel uses the original engine sample.
    pub debug_received: Option<std::time::Instant>,
    pub id: RunId,
    /// The engine session (the station's generation) the run was started in, and the run's id
    /// as the engine named it once it started (FX-SIMMON): with them a view finds the run's
    /// own monitor. `None` before the start's answer, and for a start the engine refused.
    pub generation: u64,
    pub engine_run: Option<Arc<str>>,
    /// The least number the station may give the run's own run monitor (MON-FIX2): the
    /// station's next number (`hbs_station::StationSnapshot::next_run_monitor`) when the run was
    /// asked to start. Within one engine session the next run can have the ended run's id; a
    /// monitor of that session and id with a smaller number is the ended run's, not this run's.
    pub monitor_from: u64,
    pub request: Arc<RunRequest>,
    /// The run's other test files, image overrides and real speed (FX-START).
    pub choices: Arc<RunChoices>,
    /// The run is one of [`RunsSnapshot::series`]' runs: it started while that series of DUT
    /// profiles went on (FX-START).
    pub in_series: bool,
    pub phase: Phase,
    pub stops: AcceptedStops,
    /// A stop of the person's was sent and its reply has not come: nothing more is sent until
    /// it does (one stop at a time), and the screen shows Stop off while it waits.
    pub stop_pending: bool,
    pub frames: Arc<[Frame]>,
    pub folder: Option<Arc<Path>>,
    pub outcome: Option<Arc<RunOutcome>>,
    /// The person line the engine asks the run's person now (FX-ASK2); `None` when it asks none.
    pub person: Option<Arc<PersonWait>>,
    /// How the last asking ended without the person's answer (FX-ASK3), from its end until the
    /// engine asks again or the run ends; `None` when no such end stands. The model's own
    /// `timeout` that the engine took stands here from its reply, which may come just before the
    /// asking's end: a screen shows it once [`RunView::person`] is `None`.
    pub person_end: Option<Arc<PersonEnd>>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunOutcome {
    pub cause: EndCause,
    pub exit: Option<ExitCode>,
    pub results: Result<Arc<RunResults>, ResultsError>,
}
impl RunOutcome {
    /// The run's exit code as `hbs run` gives it (design 7: 0, 1, 2, 3, 4), for a screen that
    /// names how a run ended without the record crate (FX-START); `None` without one.
    pub fn exit_code(&self) -> Option<u8> {
        self.exit.map(|exit| exit as u8)
    }
    pub fn message_in(&self, lang: hbs_schema::language::Language) -> String {
        self.message_with(lang, hbs_engine_client::Places::Written)
    }

    /// [`RunOutcome::message_in`] with each host location it holds as `show` names it: an AI
    /// operation's words name a place in the open project by its path from the project's root
    /// and any other by its role (contract 59, 7). That is the input a refusal names (the path
    /// the engine gave back, the one the start sent) and every location in the engine's own
    /// words: its refusal's detail and words, its error replies, the lines it sent. `hbs.exe` is
    /// the product, so those are the host's words (judgment J91); the system's text in them stays.
    pub fn message_with_paths(
        &self,
        lang: hbs_schema::language::Language,
        show: &dyn Fn(&Path) -> String,
    ) -> String {
        self.message_with(lang, hbs_engine_client::Places::Shown(show))
    }

    /// The end's words in `lang` with their host locations as `places` names them.
    fn message_with(
        &self,
        lang: hbs_schema::language::Language,
        places: hbs_engine_client::Places<'_>,
    ) -> String {
        use hbs_schema::language::StatusWord as W;
        match &self.cause {
            EndCause::Finished => {
                let mut text = W::Finished.text(lang).to_owned();
                if let Ok(results) = &self.results {
                    for fault in &results.result().faults {
                        text.push_str(&format!(
                            " · {} {}",
                            lang.label("Recorded fault", "기록된 결함"),
                            fault.as_str()
                        ));
                    }
                }
                text
            }
            EndCause::Stopped => W::Stopped.text(lang).into(),
            EndCause::ControlLost(reason) => format!(
                "{} · {} · {}",
                W::Finished.text(lang),
                W::ControlLost.text(lang),
                reason.as_str()
            ),
            EndCause::Refused(reason) => {
                use hbs_engine_client::RefusalData::*;
                let why = match &reason.reason {
                    DigestMismatch {
                        expected,
                        actual,
                        path,
                    } => format!(
                        "{} · {} · {expected} / {actual}",
                        lang.label("Input digest mismatch", "입력 다이제스트 불일치"),
                        path.as_deref()
                            .map_or_else(String::new, |p| places.path(Path::new(p)))
                    ),
                    Busy { run } => format!(
                        "{} · {run}",
                        lang.label("Run in progress", "실행 중인 테스트가 있음")
                    ),
                    Usage { detail } | Load { detail, .. } => {
                        hbs_schema::language::RawSource::Engine
                            .marked_in(lang, &places.engine(detail))
                    }
                    Unrecognized { kind, .. } => {
                        format!("{} {kind}", W::ValueUnknownToThisVersion.text(lang))
                    }
                };
                // The engine's words in the window's language (FX-CLI3). Without them only the
                // Korean window adds the engine's `message`, which is Korean (FX-MRG3).
                use hbs_schema::language::Language;
                let engine = match lang {
                    Language::English => reason.words.as_ref().map(|words| &words.english),
                    Language::Korean => Some(
                        reason
                            .words
                            .as_ref()
                            .map_or(&reason.message, |words| &words.korean),
                    ),
                };
                match engine {
                    Some(text) => format!(
                        "{why} · {}",
                        hbs_schema::language::RawSource::Engine
                            .marked_in(lang, &places.engine(text))
                    ),
                    None => why,
                }
            }
            EndCause::EngineEnded(reason) => format!(
                "{} · {}",
                lang.label("Engine ended", "엔진 종료"),
                reason.detail_with(lang, places)
            ),
            EndCause::ClientError(error) => format!(
                "{} · {}",
                lang.label("Control error", "제어 오류"),
                error.detail_with(lang, places)
            ),
            EndCause::OutcomeUnknown(reason) => format!(
                "{} · {}",
                W::OutcomeUnknown.text(lang),
                reason.detail_with(lang, places)
            ),
        }
    }
}
/// How a run's state words read at a glance, for the icon a screen draws beside them (ux 3:
/// every status label is an icon and words). The words stay the only full signal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunTone {
    Info,
    Warning,
    Error,
}
impl RunView {
    /// Who started the run, as its start said (contract 59, 8): [`RunChoices::started_by`] of
    /// the run's choices. `None`: no AI operation started it.
    pub fn started_by(&self) -> Option<hbs_record::started_by::StartedBy> {
        self.choices.started_by
    }
    /// The run's state words (ux 3, the run state axis) in `lang`: its phase while it runs, its
    /// end words once it ended (`RunOutcome::message_in`; `끝남 · 결과 불명` for an end without an
    /// outcome). The one mapping every screen that names a run's state uses (the run panel, its
    /// debug toolbar, the monitor's head; FX-SIMMON fix F3).
    pub fn state_words(&self, lang: hbs_schema::language::Language) -> String {
        self.state_words_with(lang, hbs_engine_client::Places::Written)
    }
    /// [`RunView::state_words`] with each host location an end holds as `show` names it
    /// ([`RunOutcome::message_with_paths`]): the words an AI operation gives of the run.
    pub fn state_words_with_paths(
        &self,
        lang: hbs_schema::language::Language,
        show: &dyn Fn(&Path) -> String,
    ) -> String {
        self.state_words_with(lang, hbs_engine_client::Places::Shown(show))
    }
    fn state_words_with(
        &self,
        lang: hbs_schema::language::Language,
        places: hbs_engine_client::Places<'_>,
    ) -> String {
        use hbs_schema::language::StatusWord as W;
        match self.phase {
            Phase::Starting => W::Starting.text(lang).to_owned(),
            Phase::Running => W::Running.text(lang).to_owned(),
            Phase::StopRequested => W::StopRequested.text(lang).to_owned(),
            Phase::Ended => self.outcome.as_ref().map_or_else(
                || {
                    format!(
                        "{} · {}",
                        W::Finished.text(lang),
                        W::OutcomeUnknown.text(lang)
                    )
                },
                |outcome| outcome.message_with(lang, places),
            ),
        }
    }
    /// The icon level of [`RunView::state_words`]: a stop and an unknown outcome warn, an end
    /// the engine or the control did not bring (lost control, a control error, the engine's
    /// end, a refused start) is an error, the rest is information.
    pub fn state_tone(&self) -> RunTone {
        match self.phase {
            Phase::Starting | Phase::Running => RunTone::Info,
            Phase::StopRequested => RunTone::Warning,
            Phase::Ended => match self.outcome.as_ref().map(|o| &o.cause) {
                None | Some(EndCause::Stopped | EndCause::OutcomeUnknown(_)) => RunTone::Warning,
                Some(
                    EndCause::ControlLost(_)
                    | EndCause::ClientError(_)
                    | EndCause::EngineEnded(_)
                    | EndCause::Refused(_),
                ) => RunTone::Error,
                Some(EndCause::Finished) => RunTone::Info,
            },
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryState {
    Recorded { complete: bool, exit: ExitCode },
    Unreadable(ResultsError),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunEntry {
    pub owned_bytes: Result<u64, hbs_schema::language::LocalizedText>,
    pub folder: Arc<Path>,
    /// The start from the folder's name `<started_utc>-<run>`. `None` for a folder of the record
    /// folder whose name is not a run folder's (judgment D-12): that folder is one entry,
    /// `Unreadable` with the reason, and the other runs stay listed.
    pub started_utc: Option<Arc<str>>,
    pub target: Option<Source>,
    pub refusal: Option<hbs_record::RefusalStage>,
    pub source: Option<Source>,
    /// The record's header as read: DUT, inputs, selection, flags and pack states (FR-UXB-9).
    /// `None` when the header could not be read, like `target` and `source`.
    pub header: Option<Arc<hbs_record::Header>>,
    /// Verdict counts and accepted stops from a complete record. Missing for unreadable or incomplete records.
    pub verdicts: Option<HistoryVerdicts>,
    /// The tests the record holds, each joined to its file of [`RunEntry::header`] (package
    /// UXR-TEST): the explorer's last verdict of a test and the rerun of failed tests read them.
    /// Empty for a record that could not be read.
    pub tests: Arc<[RecordedTest]>,
    pub state: EntryState,
}
impl RunEntry {
    /// Who started the run, from the record's header (contract 59, 8): `Some(Some(_))` when the
    /// header holds the member `started_by`, `Some(None)` when the header was read and holds none
    /// (no AI operation of this app started the run: which start it was, the record does not
    /// say), `None` when the header could not be read (then it is not known either way).
    pub fn started_by(&self) -> Option<Option<&hbs_record::started_by::StartedByRecord>> {
        self.header
            .as_deref()
            .map(|header| header.started_by.as_ref())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HistoryState {
    NotRead,
    Reading,
    Ready(Arc<[RunEntry]>),
    Failed {
        out: Arc<Path>,
        detail: hbs_schema::language::LocalizedText,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunsSnapshot {
    pub current: Option<Arc<RunView>>,
    pub last: Option<Arc<RunRequest>>,
    /// The choices of the last run besides its request (FX-START): "마지막 실행 다시" runs the
    /// same files, images and speed.
    pub last_choices: Arc<RunChoices>,
    /// The runs of the last choice of several DUT profiles (FX-START, judgment D-28).
    pub series: Option<Arc<RunSeries>>,
    pub history: HistoryState,
}
/// Each record of one confirmation of several with its answer, in the confirmation's order
/// ([`RunsEvent::RemovalsFinished`]).
pub type RemovalAnswers = Arc<[(Arc<Path>, Result<(), RunError>)]>;
#[derive(Clone, Debug)]
pub enum RunsEvent {
    RemovalFinished {
        folder: Arc<Path>,
        result: Result<(), RunError>,
    },
    /// The answers of one confirmation of several records' deletion ([`Runs::confirm_removals`],
    /// FX-RES), each folder with its own, in the order of the confirmation.
    RemovalsFinished {
        results: RemovalAnswers,
    },
    ControlError {
        id: RunId,
        detail: hbs_schema::language::LocalizedText,
    },
    Changed(Arc<RunsSnapshot>),
    Opened {
        folder: Arc<Path>,
        results: Result<Arc<RunResults>, ResultsError>,
    },
    /// The record of accepted changes ([`Runs::keep_reviews_in`]) could not be written: a later
    /// session may not show the lines before its first run.
    ReviewRecordFailed {
        detail: hbs_schema::language::LocalizedText,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunError {
    ReviewRequired(reviewed_input::RunReview),
    Busy,
    NoActiveRun,
    StopAlreadyRequested,
    InvalidInput(hbs_schema::language::LocalizedText),
}
impl RunError {
    pub fn reason_in(&self, lang: hbs_schema::language::Language) -> String {
        match self {
            Self::ReviewRequired(_) => lang
                .label("Review accepted changes", "수락한 변경 줄 확인 필요")
                .into(),
            Self::Busy => lang
                .label("a test is running", "실행 중인 테스트가 있음")
                .into(),
            Self::NoActiveRun => lang.label("no active run", "진행 중인 실행 없음").into(),
            Self::StopAlreadyRequested => lang
                .label("stop already requested", "정지가 이미 요청됨")
                .into(),
            Self::InvalidInput(reason) => reason.text(lang).into(),
        }
    }
    pub fn message_in(&self, lang: hbs_schema::language::Language) -> String {
        let reason = self.reason_in(lang);
        if matches!(self, Self::ReviewRequired(_)) {
            reason
        } else {
            hbs_schema::human_format!(lang, "Unavailable ({reason})", "쓸 수 없음({reason})")
        }
    }
}
pub struct Runs {
    reviewed: reviewed_input::ReviewLedger,
    /// Simulated runs subscribe their monitor ([`Runs::subscribe_run_monitors`], FX-SIMMON).
    monitor_runs: bool,
    /// Debug starts ask for the inspection of each halt ([`Runs::inspect_debug_halts`], FX-LIVE).
    inspect_halts: bool,
    /// Debug starts ask for the names and the stopping verdict of each halt with its inspection
    /// ([`Runs::name_debug_halts`], UXR-C4).
    halt_values: bool,
    active: Option<control::Active>,
    next_id: u64,
    history_generation: u64,
    history_root: Option<Arc<Path>>,
    removal_owner: Arc<()>,
    removing: Option<Arc<Path>>,
    interrupted_removals:
        std::collections::BTreeMap<Arc<Path>, (RunEntry, Arc<hbs_run_store::RunSelection>)>,
    snapshot: Arc<RunsSnapshot>,
}
impl EventEmitter<RunsEvent> for Runs {}
impl Runs {
    pub fn new(_: &mut Context<Self>) -> Self {
        Self {
            reviewed: Default::default(),
            monitor_runs: false,
            inspect_halts: false,
            halt_values: false,
            active: None,
            next_id: 0,
            history_generation: 0,
            history_root: None,
            removal_owner: Arc::new(()),
            removing: None,
            interrupted_removals: Default::default(),
            snapshot: Arc::new(RunsSnapshot {
                current: None,
                last: None,
                last_choices: Arc::default(),
                series: None,
                history: HistoryState::NotRead,
            }),
        }
    }
    pub fn snapshot(&self) -> Arc<RunsSnapshot> {
        self.snapshot.clone()
    }
    /// From the next start on, every simulated run's start subscribes the run's monitor
    /// (`run.start` member `monitor`, FX-SIMMON): the composition that shows a monitor calls it
    /// once. Without it a start's bytes are those of before.
    pub fn subscribe_run_monitors(&mut self) {
        self.monitor_runs = true;
    }
    /// From the next debug start on, every debug start asks for the inspection of each halt
    /// (`run.debug_start` member `inspect`, FX-LIVE): what the run holds, its targets and its
    /// armed observers come with each halt's [`DebugChanged`]. The composition that shows a run
    /// panel calls it once. Without it a start's bytes are those of before.
    pub fn inspect_debug_halts(&mut self) {
        self.inspect_halts = true;
    }
    /// From the next debug start on, every debug start that asks for the inspection asks for the
    /// names of each halt's place and what stopped a halt at a failure as well (`run.debug_start`
    /// member `values`, UXR-C4). The composition whose panel shows them calls it once, with
    /// [`Runs::inspect_debug_halts`]. Without it a start's bytes are those of before.
    pub fn name_debug_halts(&mut self) {
        self.halt_values = true;
    }
    /// Pure lookup in the immutable result. A recorded input that failed to load keeps its error.
    pub fn input_text(
        &self,
        results: &RunResults,
        input: &Digest,
    ) -> Result<Option<Arc<TextDocument>>, ResultsError> {
        results.input_text(input)
    }
}
