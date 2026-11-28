//! The facts of a performed operation (contract 59, 3's "결과" column and 7) from typed inputs.
//! The assembly fills the inputs from the snapshots the screen draws; the member names and their
//! order are here only.
//!
//! The inputs hold no unknown value as a value (7): a text is a [`Text`], never empty; a line
//! and a turn are not 0; where the model may not know a value the input says so (`null` only
//! where the column writes it, [`Choice::Unavailable`], [`Fact::Unavailable`],
//! [`Fact::Unknown`]); a word the screen shows is both languages, and a state word keeps its
//! record or protocol spelling ([`Word`]). No input carries a bench file's address, serial,
//! identity, wiring or host name (7's masking): [`Facts::BenchDiscover`] holds the count of what
//! was found, and [`BenchFact`] the devices' names, types and drivers.

use std::num::{NonZeroU32, NonZeroU64};

use hbs_record::started_by::{StartedBy, StartedByRecord};
use hbs_schema::language::StatusWord;
use hbs_schema::{ClockName, Source, TimeInterval};

use super::channel::{check_words, encode_outcome, raw};
use super::mcp::widest_mcp_reply;
use super::{
    Approval, LookSetting, OPERATIONS, OperateError, Operation, Outcome, RECORD_PAGE, RequestId,
    RunTargetChoice, SettingInput, TEST_PAGE, Words,
};
use crate::WireError;
use crate::json::{self, Array, Object};

/// A text that is a value: a name, a path, an id, a spelling. Never empty (7: an unknown value
/// is not written as an empty text).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Text(String);

impl Text {
    /// The text; `None` when it is empty.
    pub fn new(text: impl Into<String>) -> Option<Text> {
        let text = text.into();
        (!text.is_empty()).then_some(Text(text))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A state word (7): both languages, and the record's or the protocol's spelling when it has
/// one (`{"spelling":"passed","en":"Passed","ko":"통과"}`). A word without a spelling (a run
/// state) is the pair only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Word {
    pub spelling: Option<Text>,
    pub words: Words,
}

impl Word {
    /// A spelling this version does not know (FB-2): the spelling as received, and the pair
    /// `이 버전이 모르는 값 {철자}` / `Value unknown to this version {spelling}` (ux 3).
    pub fn unrecognized(spelling: Text) -> Word {
        let phrase = StatusWord::ValueUnknownToThisVersion.phrase();
        Word {
            words: Words {
                en: format!("{} {}", phrase.english, spelling.as_str()),
                ko: format!("{} {}", phrase.korean, spelling.as_str()),
            },
            spelling: Some(spelling),
        }
    }
}

/// A value the model may not have (7): the value, `{"unavailable": 글}` or `{"unknown": 글}`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fact<T> {
    Known(T),
    /// 쓸 수 없음 and why.
    Unavailable(Words),
    /// 알 수 없음 and why.
    Unknown(Words),
}

/// One choice of `get_state` (3.1): the chosen name `{"name"}`, `{"unavailable": 글}`, or
/// nothing chosen (`null`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice<T> {
    Chosen(T),
    Unavailable(Words),
    NotChosen,
}

/// Whose bytes a test file's facts are (3.1): the open document's or the saved file's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Basis {
    Document,
    Saved,
}

impl Basis {
    pub fn as_str(self) -> &'static str {
        match self {
            Basis::Document => "document",
            Basis::Saved => "saved",
        }
    }
}

/// Whether facts derived from a document are of its current bytes (3.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Freshness {
    Current,
    Stale,
}

impl Freshness {
    pub fn as_str(self) -> &'static str {
        match self {
            Freshness::Current => "current",
            Freshness::Stale => "stale",
        }
    }
}

/// The range of `get_diagnostics` (3.1, ADR 0042).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiagnosticScope {
    Document,
    Project,
}

impl DiagnosticScope {
    pub fn as_str(self) -> &'static str {
        match self {
            DiagnosticScope::Document => "document",
            DiagnosticScope::Project => "project",
        }
    }
}

/// A diagnostic's severity (3.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
    Hint,
    Unresolved,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Hint => "hint",
            Severity::Unresolved => "unresolved",
        }
    }
}

/// Where a pack is installed (3.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackPlace {
    Product,
    User,
    Project,
}

impl PackPlace {
    pub fn as_str(self) -> &'static str {
        match self {
            PackPlace::Product => "product",
            PackPlace::User => "user",
            PackPlace::Project => "project",
        }
    }
}

/// How the person confirmed a bench run an operation started (4.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arming {
    /// The person armed in that run's arming dialog.
    ArmedByPerson,
    /// The bench was armed; the person confirmed that run.
    ConfirmedByPerson,
}

impl Arming {
    pub fn as_str(self) -> &'static str {
        match self {
            Arming::ArmedByPerson => "armed_by_person",
            Arming::ConfirmedByPerson => "confirmed_by_person",
        }
    }
}

/// The way "make safe" went (3.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SafeVia {
    /// The connection's `bench.safe`.
    Connection,
    /// No connection: the power ledger's recovery.
    Ledger,
}

impl SafeVia {
    pub fn as_str(self) -> &'static str {
        match self {
            SafeVia::Connection => "connection",
            SafeVia::Ledger => "ledger",
        }
    }
}

/// `get_state` (3.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateFacts {
    /// The open project's name; `None` when no folder is open (`null`).
    pub project: Option<Text>,
    /// The open document tabs of the project's files, in their order.
    pub documents: Vec<DocumentState>,
    /// How many open document tabs are of files outside the project: their paths are no fact
    /// (3's paths), their count is (judgment AIC-P round 3, request 4).
    pub documents_outside: u64,
    pub dut: Choice<Text>,
    pub bench: Choice<Text>,
    pub target: Choice<RunTargetChoice>,
    pub bench_state: BenchState,
    /// The run state word (no spelling, 7).
    pub run_state: Words,
    /// Setting 11's value now (an invalid value and an unreadable file are off, 4.2).
    pub without_approval: bool,
    /// The conversation's turn, from 1.
    pub turn: NonZeroU64,
}

/// One open document tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentState {
    pub path: Text,
    pub unsaved: bool,
    pub saving: bool,
    pub active: bool,
}

/// The bench axis word and whether a bench is connected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchState {
    pub state: Words,
    pub connected: bool,
}

/// `get_run` (3.1): the current or the last run of the run panel (`RunsSnapshot`). `None` in
/// [`Facts::GetRun`] is an app with no run yet (`"run":null`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunFacts {
    /// The run state word (no spelling, 7).
    pub state: Words,
    /// The stage word: `시뮬레이션 실행` / `벤치 실행` (7).
    pub stage: Words,
    pub file: Text,
    pub selection: RunSelection,
    pub profile: Text,
    /// The engine's run id; `None` before the engine took the start (`null`).
    pub engine_run: Option<Text>,
    /// The run folder's name; `None` when the run has none (`null`).
    pub record: Option<Text>,
    /// The frames of the position in the run, outermost first; `None` when the run is at no
    /// position (`null`). A position of no frame is not written.
    pub position: Option<Vec<Frame>>,
    /// The person line the run asks now; `None` when it asks none (`null`).
    pub person: Option<PersonQuestion>,
    /// The debug halt; `None` when the run is not halted (`null`).
    pub halt: Option<Halt>,
    /// The folded record's count by verdict, in the order of the verdict axis, with no verdict
    /// no test has; `None` when the run has no record (`null`). A record without tests has an
    /// empty list.
    pub verdicts: Option<Vec<VerdictCount>>,
    /// Who started the run (8): `None` is a run without the member (`null`).
    pub started_by: Option<StartedByRecord>,
}

/// The selection a run started with, as written (two empty lists: every test).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunSelection {
    /// Test titles or ids.
    pub tests: Vec<Text>,
    pub tags: Vec<Text>,
}

/// One frame of a run's position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    pub kind: Text,
    /// The title as the file writes it.
    pub title: String,
    pub line: NonZeroU32,
}

/// Which person line asks (`line`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PersonLineKind {
    Ask,
    Operator,
}

impl PersonLineKind {
    pub fn as_str(self) -> &'static str {
        match self {
            PersonLineKind::Ask => "ask",
            PersonLineKind::Operator => "operator",
        }
    }
}

/// The person's question of a run (3.1 `person`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonQuestion {
    pub line: PersonLineKind,
    /// The question's text as the test writes it.
    pub text: String,
    pub left: TimeLeft,
}

/// What is left of a person line's wait.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TimeLeft {
    /// Whole seconds left, rounded down: `{"seconds":n,"clock":"engine"}`.
    Seconds(u64),
    /// The wait is not measured, and why: `{"unavailable": 글}`.
    Unavailable(Words),
}

/// A debug halt (3.1 `halt`), as the run panel's debug band shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Halt {
    /// The halt's state word; a state this version does not know is its `이 버전이 모르는 값
    /// {철자}` words (FB-2).
    pub state: Words,
    /// The line it is held at; `None` for a halt the engine reported at no step, whose band
    /// shows its state only (`null`).
    pub line: Option<NonZeroU32>,
}

/// How many tests of the folded record have one verdict (`{"verdict": 낱말, "count": n}`): the
/// unit of the results panel's count by verdict (`hbs_runs::verdict_counts_in`). Never 0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerdictCount {
    pub verdict: Word,
    pub count: NonZeroU64,
}

/// `list_tests` (3.1). `truncated` is written by [`performed`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestsFacts {
    pub files: Vec<TestFile>,
}

/// One test file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestFile {
    pub path: Text,
    pub basis: Basis,
    pub tests: TestFileTests,
}

/// The tests of a file, or why they could not be read. An unreadable file is written with
/// `"tests":[]` and its `unreadable` reason: the column holds `tests` in every file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TestFileTests {
    Read(Vec<TestEntry>),
    Unreadable(Words),
}

/// One test of a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestEntry {
    /// `None` for a test without an id (`null`).
    pub id: Option<Text>,
    /// The title as the file writes it.
    pub title: String,
    /// The names of its `tags` lines; `Fact::Unknown` when a line of the test could not be
    /// typed, so a `tags` line may be among them (the explorer's `태그를 읽지 못함`), never an
    /// empty list (7, package AIC-F).
    pub tags: Fact<Vec<Text>>,
    pub line: NonZeroU32,
}

/// `get_diagnostics` (3.1). `truncated` is written by [`performed`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiagnosticsFacts {
    pub scope: DiagnosticScope,
    pub freshness: Freshness,
    pub diagnostics: Vec<DiagnosticFact>,
    /// The text of each layer that did not run (empty when every layer ran).
    pub not_run: Vec<Words>,
}

/// One diagnostic, its place 1-based as the problems panel shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiagnosticFact {
    pub path: Text,
    pub line: NonZeroU32,
    pub column: NonZeroU32,
    pub severity: Severity,
    pub kind: Text,
    /// The excerpt of the source as it is.
    pub excerpt: String,
}

/// `get_plan` (3.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanFacts {
    pub path: Text,
    pub profile: Text,
    pub freshness: Freshness,
    pub basis: Basis,
    /// The standard plan text (contract 41's `plan`).
    pub plan: String,
    pub diagnostics: Vec<DiagnosticFact>,
}

/// `list_records` (3.1): one page of at most `RECORD_PAGE` records from `offset`.
/// `next_offset` is written by [`performed`] from the page it writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordsFacts {
    pub total: u64,
    pub offset: u64,
    pub records: Vec<RecordEntry>,
}

/// One record of the history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordEntry {
    /// The run folder's name.
    pub id: Text,
    pub started_utc: Fact<Text>,
    pub target: Fact<Source>,
    pub exit_code: Option<i64>,
    pub complete: Option<bool>,
    /// The header's `started_by` (8): `Known(None)` is a record without the member (`null`).
    pub started_by: Fact<Option<StartedByRecord>>,
    pub unreadable: Option<Words>,
}

/// `get_record` (3.1): one page of at most `TEST_PAGE` tests from `offset`. `offset` is not
/// written; `next_offset` is written by [`performed`] from the page it writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordFacts {
    pub id: Text,
    pub target: Source,
    pub dut: Text,
    pub started_utc: Text,
    /// The header's `started_by` (8): `None` is a record without the member (`null`).
    pub started_by: Option<StartedByRecord>,
    pub complete: bool,
    pub exit_code: Option<i64>,
    /// The header's flags as spelled.
    pub flags: Vec<Text>,
    pub offset: u64,
    pub tests: Vec<RecordTest>,
    pub end_states: Vec<EndState>,
    pub total_tests: u64,
}

/// One test of a record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordTest {
    pub title: String,
    pub id: Option<Text>,
    pub verdict: Word,
    pub evidence: Vec<Evidence>,
}

/// One piece of a test's evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Evidence {
    pub line: NonZeroU32,
    pub value: Option<Text>,
    pub unit: Option<Text>,
    pub origin: Word,
    /// `interval_ns`: `[a | null, b]`.
    pub interval: TimeInterval,
    pub clock: ClockName,
}

/// The state a role's channel ended in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndState {
    pub role: Text,
    pub channel: Text,
    pub state: Word,
}

/// `list_packs` (3.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PacksFacts {
    pub packs: Vec<PackFact>,
    /// The registry's problems, each a text.
    pub problems: Vec<Words>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackFact {
    pub id: Text,
    pub version: Text,
    pub place: PackPlace,
    pub state: Word,
    pub levels: Vec<CapabilityLevel>,
}

/// The verification level of one capability.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapabilityLevel {
    pub capability: Text,
    pub level: Word,
}

/// A file of a list that could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unreadable {
    pub path: Text,
    pub reason: Words,
}

/// `list_profiles` (3.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfilesFacts {
    pub profiles: Vec<ProfileFact>,
    pub unreadable: Vec<Unreadable>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileFact {
    pub name: Text,
    pub path: Text,
    pub extends: Vec<Text>,
}

/// `list_benches` (3.1): no address, serial, identity or wiring (7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchesFacts {
    pub benches: Vec<BenchFact>,
    pub unreadable: Vec<Unreadable>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchFact {
    pub name: Text,
    pub path: Text,
    pub devices: Vec<DeviceFact>,
}

/// A bench device by its name, its type and its driver: nothing of where it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceFact {
    pub name: Text,
    pub device_type: Text,
    pub driver: Text,
}

/// What a run start returned (3.3, 3.4): the engine took the start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunStarted {
    pub engine_run: Text,
    /// The run folder's name; `None` when the run has none (`null`).
    pub record: Option<Text>,
    pub debug: bool,
}

/// One preflight problem (3.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreflightProblem {
    pub kind: Text,
    pub subject: Text,
    pub text: Words,
}

/// The facts of one performed operation, by the operation (3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Facts {
    GetState(StateFacts),
    ListTests(TestsFacts),
    GetDiagnostics(DiagnosticsFacts),
    GetPlan(PlanFacts),
    /// `None`: no run yet (`"run":null`).
    GetRun(Option<RunFacts>),
    ListRecords(RecordsFacts),
    GetRecord(RecordFacts),
    ListPacks(PacksFacts),
    ListProfiles(ProfilesFacts),
    ListBenches(BenchesFacts),
    OpenFolder {
        project: Text,
    },
    /// The project and the DUT profile as the person created them (they may have changed the
    /// fields the operation filled in).
    NewProject {
        project: Text,
        profile: Text,
    },
    OpenExample {
        project: Text,
    },
    OpenDocument {
        path: Text,
        already_open: bool,
    },
    NewTest {
        path: Text,
    },
    SaveDocument {
        path: Text,
    },
    /// The proposal's target; `review` is `proposed`.
    ImportTest {
        target: Text,
    },
    ExportTest {
        target: Text,
    },
    ExportRecord {
        path: Text,
    },
    SetSetting {
        key: LookSetting,
        value: SettingInput,
    },
    ChooseDut {
        profile: Text,
    },
    ChooseBench {
        bench: Text,
    },
    ChooseTarget {
        target: RunTargetChoice,
    },
    StartSimulation(RunStarted),
    /// `status` is `requested`.
    DebugControl,
    SetBreakpoint {
        path: Text,
        line: NonZeroU32,
        /// The breakpoint axis word, or why it could not be set.
        state: Words,
    },
    ReplayPlan {
        path: Text,
        freshness: Freshness,
    },
    /// The count of what was found; the addresses and identities are the person's only (7).
    BenchDiscover {
        driver: Text,
        transport: Text,
        found: u64,
    },
    BenchConnect {
        bench: Text,
        state: Words,
    },
    BenchPreflight {
        problems: Vec<PreflightProblem>,
    },
    StartBenchRun {
        started: RunStarted,
        arming: Arming,
    },
    BenchClose {
        state: Words,
    },
    /// `status` is `requested`.
    StopRun,
    /// `status` is `requested`.
    PauseRun,
    MakeSafe {
        via: SafeVia,
    },
}

impl Facts {
    /// The row of the operation these facts belong to in `OPERATIONS`.
    pub fn index(&self) -> usize {
        match self {
            Facts::GetState(_) => 0,
            Facts::ListTests(_) => 1,
            Facts::GetDiagnostics(_) => 2,
            Facts::GetPlan(_) => 3,
            Facts::GetRun(_) => 4,
            Facts::ListRecords(_) => 5,
            Facts::GetRecord(_) => 6,
            Facts::ListPacks(_) => 7,
            Facts::ListProfiles(_) => 8,
            Facts::ListBenches(_) => 9,
            Facts::OpenFolder { .. } => 10,
            Facts::NewProject { .. } => 11,
            Facts::OpenExample { .. } => 12,
            Facts::OpenDocument { .. } => 13,
            Facts::NewTest { .. } => 14,
            Facts::SaveDocument { .. } => 15,
            Facts::ImportTest { .. } => 16,
            Facts::ExportTest { .. } => 17,
            Facts::ExportRecord { .. } => 18,
            Facts::SetSetting { .. } => 19,
            Facts::ChooseDut { .. } => 20,
            Facts::ChooseBench { .. } => 21,
            Facts::ChooseTarget { .. } => 22,
            Facts::StartSimulation(_) => 23,
            Facts::DebugControl => 24,
            Facts::SetBreakpoint { .. } => 25,
            Facts::ReplayPlan { .. } => 26,
            Facts::BenchDiscover { .. } => 27,
            Facts::BenchConnect { .. } => 28,
            Facts::BenchPreflight { .. } => 29,
            Facts::StartBenchRun { .. } => 30,
            Facts::BenchClose { .. } => 31,
            Facts::StopRun => 32,
            Facts::PauseRun => 33,
            Facts::MakeSafe { .. } => 34,
        }
    }

    /// The tool name of the operation these facts belong to.
    pub fn name(&self) -> &'static str {
        OPERATIONS[self.index()].name
    }

    /// The facts object with every item of its page (`cut` `None`), or with the first `cut`
    /// items only (7: a page cut to fit the line).
    fn encode(&self, cut: Option<usize>) -> Result<String, WireError> {
        json::object(|out| write_facts(self, cut, out))
    }

    /// The number of items a cut counts, for the facts whose page can be cut: the tests of
    /// `list_tests` (a file without tests counts as one), the diagnostics of
    /// `get_diagnostics`, the records of `list_records`, the tests of `get_record`.
    fn items(&self) -> Option<usize> {
        match self {
            Facts::ListTests(facts) => Some(facts.files.iter().map(file_items).sum()),
            Facts::GetDiagnostics(facts) => Some(facts.diagnostics.len()),
            Facts::ListRecords(facts) => Some(facts.records.len()),
            Facts::GetRecord(facts) => Some(facts.tests.len()),
            _ => None,
        }
    }
}

/// The outcome of a performed operation with its facts (6.4), whose lines fit their bounds
/// whatever ids they answer (7): the app's reply line on the channel (6.3, the longest
/// `op:<n>`) and the server's MCP reply line that carries it, escaped, to the agent (6.5, an MCP
/// id of `MCP_ID_BYTES`, within `MCP_LINE_BYTES`). When the full facts do not fit, the list is
/// cut to the most items that do, and the cut says so (7): a result without pages
/// (`list_tests`, `get_diagnostics`) says `truncated`, a page (`list_records`, `get_record`) is a
/// shorter page with its `next_offset`. Facts that cannot be cut and do not fit are
/// `LineTooLong`; so are cut facts whose list of no item does not fit.
///
/// Refused as `Unencodable`: facts of another operation than `operation`, an approval that is
/// not the operation's grade (`none` exactly for the look and safe-side grades, 6.4), an empty
/// pair of words, a page longer than its bound or past its total.
pub fn performed(
    operation: &Operation,
    card: u64,
    approval: Approval,
    facts: &Facts,
) -> Result<Outcome, OperateError> {
    if facts.index() != operation.index() {
        return Err(unencodable(format!(
            "the facts of {} for the operation {}",
            facts.name(),
            operation.name()
        )));
    }
    if operation.grade().needs_approval() == (approval == Approval::None) {
        return Err(unencodable(format!(
            "the approval {} for {}, an operation of the grade {}",
            approval.as_str(),
            operation.name(),
            operation.grade().as_str()
        )));
    }
    let outcome = |cut: Option<usize>| -> Result<Outcome, OperateError> {
        Ok(Outcome::Performed {
            card,
            approval,
            facts: raw(facts.encode(cut)?)?,
        })
    };
    let full = outcome(None)?;
    if fits(&full)? {
        return Ok(full);
    }
    let Some(items) = facts.items() else {
        return Err(too_long(&full));
    };
    let none = outcome(Some(0))?;
    if !fits(&none)? {
        return Err(too_long(&none));
    }
    // The longest page that fits: `low` fits, `high` does not.
    let (mut low, mut high) = (0, items);
    while high - low > 1 {
        let middle = low + (high - low) / 2;
        if fits(&outcome(Some(middle))?)? {
            low = middle;
        } else {
            high = middle;
        }
    }
    outcome(Some(low))
}

/// The longest request id the codecs write: `op:` and the largest 64-bit number.
fn widest_id() -> RequestId {
    RequestId(format!("op:{}", u64::MAX))
}

/// The length of the line that carries `outcome` past its bound, if one does: the channel reply
/// to the longest id, then the MCP reply to the longest MCP id.
fn over(outcome: &Outcome) -> Result<Option<usize>, OperateError> {
    match encode_outcome(&widest_id(), outcome) {
        Ok(_) => {}
        Err(OperateError::LineTooLong { bytes }) => return Ok(Some(bytes)),
        Err(error) => return Err(error),
    }
    let mcp = widest_mcp_reply(outcome)?;
    Ok((mcp > super::MCP_LINE_BYTES).then_some(mcp))
}

fn fits(outcome: &Outcome) -> Result<bool, OperateError> {
    Ok(over(outcome)?.is_none())
}

fn too_long(outcome: &Outcome) -> OperateError {
    match over(outcome) {
        Ok(Some(bytes)) => OperateError::LineTooLong { bytes },
        Ok(None) => WireError::Unencodable {
            detail: "a result that fits was taken for one that does not".to_owned(),
        }
        .into(),
        Err(error) => error,
    }
}

fn unencodable(detail: String) -> OperateError {
    WireError::Unencodable { detail }.into()
}

fn file_items(file: &TestFile) -> usize {
    match &file.tests {
        TestFileTests::Read(tests) => tests.len().max(1),
        TestFileTests::Unreadable(_) => 1,
    }
}

fn words(out: &mut Object<'_>, key: &str, pair: &Words) -> Result<(), WireError> {
    check_words(pair)?;
    super::channel::write_words(out, key, pair)
}

fn words_item(items: &mut Array<'_>, pair: &Words) -> Result<(), WireError> {
    check_words(pair)?;
    items.object(|item| {
        item.string("en", &pair.en);
        item.string("ko", &pair.ko);
        Ok(())
    })
}

fn word(out: &mut Object<'_>, key: &str, word: &Word) -> Result<(), WireError> {
    check_words(&word.words)?;
    out.object(key, |item| {
        if let Some(spelling) = &word.spelling {
            item.string("spelling", spelling.as_str());
        }
        item.string("en", &word.words.en);
        item.string("ko", &word.words.ko);
        Ok(())
    })
}

fn opt_text(out: &mut Object<'_>, key: &str, text: &Option<Text>) {
    match text {
        Some(text) => out.string(key, text.as_str()),
        None => out.null(key),
    }
}

fn texts(out: &mut Object<'_>, key: &str, texts: &[Text]) {
    let all: Vec<String> = texts.iter().map(|text| text.as_str().to_owned()).collect();
    out.strings(key, &all);
}

fn name(out: &mut Object<'_>, key: &str, value: &str) -> Result<(), WireError> {
    out.object(key, |item| {
        item.string("name", value);
        Ok(())
    })
}

fn choice<T>(
    out: &mut Object<'_>,
    key: &str,
    choice: &Choice<T>,
    spell: impl Fn(&T) -> &str,
) -> Result<(), WireError> {
    match choice {
        Choice::Chosen(value) => name(out, key, spell(value)),
        Choice::Unavailable(why) => {
            check_words(why)?;
            out.object(key, |item| words(item, "unavailable", why))
        }
        Choice::NotChosen => {
            out.null(key);
            Ok(())
        }
    }
}

fn fact<T>(
    out: &mut Object<'_>,
    key: &str,
    fact: &Fact<T>,
    known: impl FnOnce(&mut Object<'_>, &str, &T) -> Result<(), WireError>,
) -> Result<(), WireError> {
    match fact {
        Fact::Known(value) => known(out, key, value),
        Fact::Unavailable(why) => out.object(key, |item| words(item, "unavailable", why)),
        Fact::Unknown(why) => out.object(key, |item| words(item, "unknown", why)),
    }
}

fn opt_number(out: &mut Object<'_>, key: &str, value: Option<impl std::fmt::Display>) {
    match value {
        Some(value) => out.number(key, value),
        None => out.null(key),
    }
}

fn opt_bool(out: &mut Object<'_>, key: &str, value: Option<bool>) {
    match value {
        Some(value) => out.bool(key, value),
        None => out.null(key),
    }
}

/// `started_by` (8): `null`, `{"by","agent","approval"}`, or `{"unrecognized": <원문>}`.
fn started_by(
    out: &mut Object<'_>,
    key: &str,
    value: &Option<StartedByRecord>,
) -> Result<(), WireError> {
    match value {
        None => {
            out.null(key);
            Ok(())
        }
        Some(StartedByRecord::Read(by @ StartedBy::Agent { agent, approval })) => {
            out.object(key, |item| {
                item.string("by", by.by());
                item.string("agent", agent.as_str());
                item.string("approval", approval.as_str());
                Ok(())
            })
        }
        Some(StartedByRecord::Unrecognized(text)) => {
            // The member's JSON text as it was kept: it must be one JSON value.
            json::read_value(text)?;
            out.object(key, |item| {
                item.raw("unrecognized", text);
                Ok(())
            })
        }
    }
}

/// `{"status":"requested"}`.
fn requested(out: &mut Object<'_>) {
    out.string("status", "requested");
}

fn started(out: &mut Object<'_>, run: &RunStarted, target: &str) {
    out.string("engine_run", run.engine_run.as_str());
    opt_text(out, "record", &run.record);
    out.string("target", target);
    out.bool("debug", run.debug);
}

fn diagnostic(items: &mut Array<'_>, diagnostic: &DiagnosticFact) -> Result<(), WireError> {
    items.object(|item| {
        item.string("path", diagnostic.path.as_str());
        item.number("line", diagnostic.line);
        item.number("column", diagnostic.column);
        item.string("severity", diagnostic.severity.as_str());
        item.string("kind", diagnostic.kind.as_str());
        item.string("excerpt", &diagnostic.excerpt);
        Ok(())
    })
}

fn unreadable(out: &mut Object<'_>, files: &[Unreadable]) -> Result<(), WireError> {
    out.array("unreadable", |items| {
        for file in files {
            items.object(|item| {
                item.string("path", file.path.as_str());
                words(item, "reason", &file.reason)
            })?;
        }
        Ok(())
    })
}

/// The `next_offset` of a page of `count` items from `offset` of `total`: `null` at the end.
fn next_offset(out: &mut Object<'_>, offset: u64, count: usize, total: u64) {
    let end = offset.saturating_add(count as u64);
    if end < total {
        out.number("next_offset", end);
    } else {
        out.null("next_offset");
    }
}

/// A page's bound and its place in its total.
fn check_page(len: usize, bound: usize, offset: u64, total: u64) -> Result<(), WireError> {
    if len > bound {
        return Err(WireError::Unencodable {
            detail: format!("a page of {len} items, the bound is {bound}"),
        });
    }
    if offset.saturating_add(len as u64) > total {
        return Err(WireError::Unencodable {
            detail: format!("a page of {len} items from {offset} past its total {total}"),
        });
    }
    Ok(())
}

fn write_facts(facts: &Facts, cut: Option<usize>, out: &mut Object<'_>) -> Result<(), WireError> {
    match facts {
        Facts::GetState(state) => write_state(state, out),
        Facts::ListTests(tests) => write_tests(tests, cut, out),
        Facts::GetDiagnostics(found) => {
            out.string("scope", found.scope.as_str());
            out.string("freshness", found.freshness.as_str());
            let total = found.diagnostics.len();
            let count = cut.map_or(total, |cut| cut.min(total));
            out.array("diagnostics", |items| {
                for item in found.diagnostics.iter().take(count) {
                    diagnostic(items, item)?;
                }
                Ok(())
            })?;
            out.array("not_run", |items| {
                for layer in &found.not_run {
                    words_item(items, layer)?;
                }
                Ok(())
            })?;
            out.bool("truncated", count < total);
            Ok(())
        }
        Facts::GetPlan(plan) => {
            out.string("path", plan.path.as_str());
            out.string("profile", plan.profile.as_str());
            out.string("freshness", plan.freshness.as_str());
            out.string("basis", plan.basis.as_str());
            out.string("plan", &plan.plan);
            out.array("diagnostics", |items| {
                for item in &plan.diagnostics {
                    diagnostic(items, item)?;
                }
                Ok(())
            })
        }
        Facts::GetRun(run) => match run {
            Some(run) => out.object("run", |item| write_run(run, item)),
            None => {
                out.null("run");
                Ok(())
            }
        },
        Facts::ListRecords(page) => write_records(page, cut, out),
        Facts::GetRecord(record) => write_record(record, cut, out),
        Facts::ListPacks(packs) => {
            out.array("packs", |items| {
                for pack in &packs.packs {
                    items.object(|item| {
                        item.string("id", pack.id.as_str());
                        item.string("version", pack.version.as_str());
                        item.string("place", pack.place.as_str());
                        word(item, "state", &pack.state)?;
                        item.array("levels", |levels| {
                            for level in &pack.levels {
                                levels.object(|entry| {
                                    entry.string("capability", level.capability.as_str());
                                    word(entry, "level", &level.level)
                                })?;
                            }
                            Ok(())
                        })
                    })?;
                }
                Ok(())
            })?;
            out.array("problems", |items| {
                for problem in &packs.problems {
                    words_item(items, problem)?;
                }
                Ok(())
            })
        }
        Facts::ListProfiles(profiles) => {
            out.array("profiles", |items| {
                for profile in &profiles.profiles {
                    items.object(|item| {
                        item.string("name", profile.name.as_str());
                        item.string("path", profile.path.as_str());
                        texts(item, "extends", &profile.extends);
                        Ok(())
                    })?;
                }
                Ok(())
            })?;
            unreadable(out, &profiles.unreadable)
        }
        Facts::ListBenches(benches) => {
            out.array("benches", |items| {
                for bench in &benches.benches {
                    items.object(|item| {
                        item.string("name", bench.name.as_str());
                        item.string("path", bench.path.as_str());
                        item.array("devices", |devices| {
                            for device in &bench.devices {
                                devices.object(|entry| {
                                    entry.string("name", device.name.as_str());
                                    entry.string("type", device.device_type.as_str());
                                    entry.string("driver", device.driver.as_str());
                                    Ok(())
                                })?;
                            }
                            Ok(())
                        })
                    })?;
                }
                Ok(())
            })?;
            unreadable(out, &benches.unreadable)
        }
        Facts::OpenFolder { project } | Facts::OpenExample { project } => {
            name(out, "project", project.as_str())
        }
        Facts::NewProject { project, profile } => {
            name(out, "project", project.as_str())?;
            out.string("profile", profile.as_str());
            Ok(())
        }
        Facts::OpenDocument { path, already_open } => {
            out.string("path", path.as_str());
            out.bool("already_open", *already_open);
            Ok(())
        }
        Facts::NewTest { path } | Facts::SaveDocument { path } | Facts::ExportRecord { path } => {
            out.string("path", path.as_str());
            Ok(())
        }
        Facts::ImportTest { target } => {
            out.string("target", target.as_str());
            out.string("review", "proposed");
            Ok(())
        }
        Facts::ExportTest { target } => {
            out.string("target", target.as_str());
            Ok(())
        }
        Facts::SetSetting { key, value } => {
            out.string("key", key.as_str());
            match value {
                SettingInput::Text(text) => out.string("value", text),
                SettingInput::Integer(number) => out.number("value", number),
            }
            Ok(())
        }
        Facts::ChooseDut { profile } => name(out, "dut", profile.as_str()),
        Facts::ChooseBench { bench } => name(out, "bench", bench.as_str()),
        Facts::ChooseTarget { target } => {
            out.string("target", target.as_str());
            Ok(())
        }
        Facts::StartSimulation(run) => {
            started(out, run, RunTargetChoice::Simulated.as_str());
            Ok(())
        }
        Facts::DebugControl | Facts::StopRun | Facts::PauseRun => {
            requested(out);
            Ok(())
        }
        Facts::SetBreakpoint { path, line, state } => {
            out.string("path", path.as_str());
            out.number("line", line);
            words(out, "state", state)
        }
        Facts::ReplayPlan { path, freshness } => {
            out.string("path", path.as_str());
            out.string("freshness", freshness.as_str());
            Ok(())
        }
        Facts::BenchDiscover {
            driver,
            transport,
            found,
        } => {
            out.string("driver", driver.as_str());
            out.string("transport", transport.as_str());
            out.number("found", found);
            Ok(())
        }
        Facts::BenchConnect { bench, state } => {
            name(out, "bench", bench.as_str())?;
            words(out, "state", state)
        }
        Facts::BenchPreflight { problems } => out.array("problems", |items| {
            for problem in problems {
                items.object(|item| {
                    item.string("kind", problem.kind.as_str());
                    item.string("subject", problem.subject.as_str());
                    words(item, "text", &problem.text)
                })?;
            }
            Ok(())
        }),
        Facts::StartBenchRun {
            started: run,
            arming,
        } => {
            started(out, run, RunTargetChoice::Bench.as_str());
            out.string("arming", arming.as_str());
            Ok(())
        }
        Facts::BenchClose { state } => words(out, "state", state),
        Facts::MakeSafe { via } => {
            requested(out);
            out.string("via", via.as_str());
            Ok(())
        }
    }
}

fn write_run(run: &RunFacts, out: &mut Object<'_>) -> Result<(), WireError> {
    words(out, "state", &run.state)?;
    words(out, "stage", &run.stage)?;
    out.string("file", run.file.as_str());
    out.object("selection", |selection| {
        texts(selection, "tests", &run.selection.tests);
        texts(selection, "tags", &run.selection.tags);
        Ok(())
    })?;
    out.string("profile", run.profile.as_str());
    opt_text(out, "engine_run", &run.engine_run);
    opt_text(out, "record", &run.record);
    match &run.position {
        Some(frames) if frames.is_empty() => {
            return Err(WireError::Unencodable {
                detail: "a position of no frame: no position is null".to_owned(),
            });
        }
        Some(frames) => out.array("position", |items| {
            for frame in frames {
                items.object(|item| {
                    item.string("kind", frame.kind.as_str());
                    item.string("title", &frame.title);
                    item.number("line", frame.line);
                    Ok(())
                })?;
            }
            Ok(())
        })?,
        None => out.null("position"),
    }
    match &run.person {
        Some(person) => out.object("person", |item| {
            item.string("line", person.line.as_str());
            item.string("text", &person.text);
            item.object("left", |left| match &person.left {
                TimeLeft::Seconds(seconds) => {
                    left.number("seconds", seconds);
                    left.string("clock", ClockName::Engine.as_str());
                    Ok(())
                }
                TimeLeft::Unavailable(why) => words(left, "unavailable", why),
            })
        })?,
        None => out.null("person"),
    }
    match &run.halt {
        Some(halt) => out.object("halt", |item| {
            words(item, "state", &halt.state)?;
            opt_number(item, "line", halt.line);
            Ok(())
        })?,
        None => out.null("halt"),
    }
    match &run.verdicts {
        Some(counts) => out.array("verdicts", |items| {
            for count in counts {
                items.object(|item| {
                    word(item, "verdict", &count.verdict)?;
                    item.number("count", count.count);
                    Ok(())
                })?;
            }
            Ok(())
        })?,
        None => out.null("verdicts"),
    }
    started_by(out, "started_by", &run.started_by)
}

fn write_state(state: &StateFacts, out: &mut Object<'_>) -> Result<(), WireError> {
    match &state.project {
        Some(project) => name(out, "project", project.as_str())?,
        None => out.null("project"),
    }
    out.array("documents", |items| {
        for document in &state.documents {
            items.object(|item| {
                item.string("path", document.path.as_str());
                item.bool("unsaved", document.unsaved);
                item.bool("saving", document.saving);
                item.bool("active", document.active);
                Ok(())
            })?;
        }
        Ok(())
    })?;
    out.number("documents_outside", state.documents_outside);
    out.object("choices", |choices| {
        choice(choices, "dut", &state.dut, Text::as_str)?;
        choice(choices, "bench", &state.bench, Text::as_str)?;
        choice(choices, "target", &state.target, |target| target.as_str())
    })?;
    out.object("bench", |bench| {
        words(bench, "state", &state.bench_state.state)?;
        bench.bool("connected", state.bench_state.connected);
        Ok(())
    })?;
    out.object("run", |run| words(run, "state", &state.run_state))?;
    out.object("approval", |approval| {
        approval.bool("without_approval", state.without_approval);
        Ok(())
    })?;
    out.number("turn", state.turn);
    Ok(())
}

fn write_tests(
    facts: &TestsFacts,
    cut: Option<usize>,
    out: &mut Object<'_>,
) -> Result<(), WireError> {
    let total: usize = facts.files.iter().map(file_items).sum();
    let count = cut.map_or(total, |cut| cut.min(total));
    let mut left = count;
    out.array("files", |items| {
        for file in &facts.files {
            if left == 0 {
                break;
            }
            let (tests, why): (&[TestEntry], Option<&Words>) = match &file.tests {
                TestFileTests::Read(tests) => (tests, None),
                TestFileTests::Unreadable(why) => (&[], Some(why)),
            };
            let take = if tests.is_empty() {
                left -= 1;
                0
            } else {
                let take = tests.len().min(left);
                left -= take;
                take
            };
            items.object(|item| {
                item.string("path", file.path.as_str());
                item.string("basis", file.basis.as_str());
                item.array("tests", |entries| {
                    for test in tests.iter().take(take) {
                        entries.object(|entry| {
                            opt_text(entry, "id", &test.id);
                            entry.string("title", &test.title);
                            fact(entry, "tags", &test.tags, |out, key, tags| {
                                texts(out, key, tags);
                                Ok(())
                            })?;
                            entry.number("line", test.line);
                            Ok(())
                        })?;
                    }
                    Ok(())
                })?;
                if let Some(why) = why {
                    words(item, "unreadable", why)?;
                }
                Ok(())
            })?;
        }
        Ok(())
    })?;
    out.bool("truncated", count < total);
    Ok(())
}

fn write_records(
    page: &RecordsFacts,
    cut: Option<usize>,
    out: &mut Object<'_>,
) -> Result<(), WireError> {
    check_page(page.records.len(), RECORD_PAGE, page.offset, page.total)?;
    let count = cut.map_or(page.records.len(), |cut| cut.min(page.records.len()));
    out.number("total", page.total);
    out.number("offset", page.offset);
    next_offset(out, page.offset, count, page.total);
    out.array("records", |items| {
        for record in page.records.iter().take(count) {
            items.object(|item| {
                item.string("id", record.id.as_str());
                fact(
                    item,
                    "started_utc",
                    &record.started_utc,
                    |out, key, text| {
                        out.string(key, text.as_str());
                        Ok(())
                    },
                )?;
                fact(item, "target", &record.target, |out, key, source| {
                    out.string(key, source.as_str());
                    Ok(())
                })?;
                opt_number(item, "exit_code", record.exit_code);
                opt_bool(item, "complete", record.complete);
                fact(item, "started_by", &record.started_by, started_by)?;
                if let Some(why) = &record.unreadable {
                    words(item, "unreadable", why)?;
                }
                Ok(())
            })?;
        }
        Ok(())
    })
}

fn write_record(
    record: &RecordFacts,
    cut: Option<usize>,
    out: &mut Object<'_>,
) -> Result<(), WireError> {
    check_page(
        record.tests.len(),
        TEST_PAGE,
        record.offset,
        record.total_tests,
    )?;
    let count = cut.map_or(record.tests.len(), |cut| cut.min(record.tests.len()));
    out.string("id", record.id.as_str());
    out.string("target", record.target.as_str());
    out.string("dut", record.dut.as_str());
    out.string("started_utc", record.started_utc.as_str());
    started_by(out, "started_by", &record.started_by)?;
    out.bool("complete", record.complete);
    opt_number(out, "exit_code", record.exit_code);
    texts(out, "flags", &record.flags);
    out.array("tests", |items| {
        for test in record.tests.iter().take(count) {
            items.object(|item| {
                item.string("title", &test.title);
                opt_text(item, "id", &test.id);
                word(item, "verdict", &test.verdict)?;
                item.array("evidence", |entries| {
                    for evidence in &test.evidence {
                        entries.object(|entry| {
                            entry.number("line", evidence.line);
                            opt_text(entry, "value", &evidence.value);
                            opt_text(entry, "unit", &evidence.unit);
                            word(entry, "origin", &evidence.origin)?;
                            entry.array("interval_ns", |ends| {
                                match evidence.interval.earliest {
                                    Some(earliest) => ends.number(earliest.0),
                                    None => ends.null(),
                                }
                                ends.number(evidence.interval.latest.0);
                                Ok(())
                            })?;
                            entry.string("clock", evidence.clock.as_str());
                            Ok(())
                        })?;
                    }
                    Ok(())
                })
            })?;
        }
        Ok(())
    })?;
    out.array("end_states", |items| {
        for end in &record.end_states {
            items.object(|item| {
                item.string("role", end.role.as_str());
                item.string("channel", end.channel.as_str());
                word(item, "state", &end.state)
            })?;
        }
        Ok(())
    })?;
    out.number("total_tests", record.total_tests);
    next_offset(out, record.offset, count, record.total_tests);
    Ok(())
}
