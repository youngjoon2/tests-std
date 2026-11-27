//! The AI operation channel (contract 59, `docs/interfaces/hbs_control_mcp.md`): the ticket the
//! app writes for one conversation, the line JSON-RPC messages between the operation server
//! (`hbs_control_mcp`) and the app over the conversation's named pipe, and the table of the
//! operations an agent may ask for (ADR 0045). The MCP bodies the server writes to the agent are
//! built from the same table.
//!
//! The table, the grades and the constants are real. The codecs are the skeleton of the contract
//! package AIC-C and return `OperateError::NotInThisStage`; package W of the AIC-C plan writes
//! them against the hand references in `fixtures/s10/control/`.

use crate::{RawJson, WireError};

/// The server's argument before the ticket's absolute path (6.1): `--ticket <path>`.
pub const TICKET_ARG: &str = "--ticket";
/// The version of the ticket file (6.2).
pub const TICKET_VERSION: u32 = 1;
/// The protocol of the channel, agreed in `operate.hello` (6.4).
pub const CHANNEL_PROTOCOL: u32 = 1;
/// One channel line without its LF (6.3): the line bound of `hbs_rpc::MAX_LINE_BYTES`.
pub const CHANNEL_LINE_BYTES: usize = 256 * 1024;
/// The pipe name before its random part (6.2, 6.3).
pub const PIPE_PREFIX: &str = r"\\.\pipe\hbstudio-operate-";
/// The lowercase hex digits of the pipe name's random part.
pub const PIPE_HEX_LEN: usize = 32;
/// The lowercase hex digits of the ticket's secret: 256 bits.
pub const SECRET_HEX_LEN: usize = 64;
/// The records of one `list_records` page (3.1).
pub const RECORD_PAGE: usize = 64;
/// The tests of one `get_record` page (3.1).
pub const TEST_PAGE: usize = 32;
/// The number of operations, the tools of `tools/list` (3).
pub const TOOL_COUNT: usize = 33;

/// The grade of an operation (ADR 0045, judgment 2). The person-only actions have no
/// operation and so no grade.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Grade {
    /// 조회: no approval.
    Look,
    /// 바꿈: a card, unless setting 11 is on or the kind is allowed in the conversation.
    Change,
    /// 실행: as `Change`.
    Run,
    /// 벤치: as `Change`; the arming dialog stays the person's.
    Bench,
    /// 안전 쪽: no approval.
    SafeSide,
}

impl Grade {
    /// The grades in the order of the table.
    pub const ALL: [Grade; 5] = [
        Grade::Look,
        Grade::Change,
        Grade::Run,
        Grade::Bench,
        Grade::SafeSide,
    ];

    /// Whether an operation of this grade waits for the person's approval while setting 11
    /// is off (4.1).
    pub fn needs_approval(self) -> bool {
        matches!(self, Grade::Change | Grade::Run | Grade::Bench)
    }

    /// The spelling of the grade.
    pub fn as_str(self) -> &'static str {
        match self {
            Grade::Look => "look",
            Grade::Change => "change",
            Grade::Run => "run",
            Grade::Bench => "bench",
            Grade::SafeSide => "safe_side",
        }
    }
}

/// One row of the operation table: the tool name, its grade and the English sentence of
/// `tools/list` (7: the fixed words of the server are English).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperationSpec {
    pub name: &'static str,
    pub grade: Grade,
    pub description: &'static str,
}

const NO_APPROVAL: &str = "No approval.";
const WAITS: &str = "Waits for the person's approval unless approval is off.";

macro_rules! spec {
    ($name:literal, $grade:ident, $what:literal, look) => {
        OperationSpec {
            name: $name,
            grade: Grade::$grade,
            description: concat!($what, " ", "No approval."),
        }
    };
    ($name:literal, $grade:ident, $what:literal, waits) => {
        OperationSpec {
            name: $name,
            grade: Grade::$grade,
            description: concat!(
                $what,
                " ",
                "Waits for the person's approval unless approval is off."
            ),
        }
    };
}

/// The operation table of contract 59, section 3, in its order: the order of `tools/list`.
pub const OPERATIONS: [OperationSpec; TOOL_COUNT] = [
    spec!(
        "get_state",
        Look,
        "Look: the open project, the open documents, the chosen DUT profile, bench and target, the bench and run state, and whether approval is off.",
        look
    ),
    spec!(
        "list_tests",
        Look,
        "Look: the tests of one test file of the project, or of all its test files.",
        look
    ),
    spec!(
        "get_diagnostics",
        Look,
        "Look: the diagnostics of an open document, or of the project check when no file is given.",
        look
    ),
    spec!(
        "get_plan",
        Look,
        "Look: the plan of a test file with the chosen or the given DUT profile.",
        look
    ),
    spec!(
        "get_run",
        Look,
        "Look: the state of the current or the last run.",
        look
    ),
    spec!(
        "list_records",
        Look,
        "Look: the run records of the project, 64 a page.",
        look
    ),
    spec!(
        "get_record",
        Look,
        "Look: the results of one run record, 32 tests a page.",
        look
    ),
    spec!(
        "list_packs",
        Look,
        "Look: the packs with their places, states and verification levels.",
        look
    ),
    spec!(
        "list_profiles",
        Look,
        "Look: the DUT profiles of the project.",
        look
    ),
    spec!(
        "list_benches",
        Look,
        "Look: the bench files of the project, without addresses, serials or wiring.",
        look
    ),
    spec!(
        "open_folder",
        Change,
        "Change: open a folder as the project.",
        waits
    ),
    spec!(
        "open_document",
        Change,
        "Change: open a file of the project in a tab.",
        waits
    ),
    spec!(
        "new_test",
        Change,
        "Change: create a test file that starts with one test.",
        waits
    ),
    spec!(
        "save_document",
        Change,
        "Change: save an open document as it is now.",
        waits
    ),
    spec!(
        "import_test",
        Change,
        "Change: convert a test CSV file into a .hbt file.",
        waits
    ),
    spec!(
        "export_test",
        Change,
        "Change: convert a .hbt file into a test CSV file.",
        waits
    ),
    spec!(
        "export_record",
        Change,
        "Change: export a run record as JUnit XML, CSV or line CSV.",
        waits
    ),
    spec!(
        "install_pack",
        Change,
        "Change: install a pack from a folder; only the person enables it.",
        waits
    ),
    spec!(
        "set_setting",
        Change,
        "Change: set the theme mode, a font size or the screen language.",
        waits
    ),
    spec!(
        "choose_dut",
        Change,
        "Change: choose the DUT profile for runs.",
        waits
    ),
    spec!(
        "choose_bench",
        Change,
        "Change: choose the bench file.",
        waits
    ),
    spec!(
        "choose_target",
        Change,
        "Change: choose simulation or the bench as the run target.",
        waits
    ),
    spec!(
        "open_example",
        Change,
        "Change: create the example project in a folder and open it.",
        waits
    ),
    spec!(
        "start_simulation",
        Run,
        "Run: start a simulation run of a saved test file.",
        waits
    ),
    spec!(
        "debug_control",
        Run,
        "Run: continue or step the halted run or the plan replay.",
        waits
    ),
    spec!(
        "set_breakpoint",
        Run,
        "Run: set or clear a breakpoint on a line.",
        waits
    ),
    spec!(
        "replay_plan",
        Run,
        "Run: open the plan replay of a saved test file.",
        waits
    ),
    spec!(
        "bench_connect",
        Bench,
        "Bench: connect the chosen bench.",
        waits
    ),
    spec!(
        "bench_preflight",
        Bench,
        "Bench: run the preflight of the connected bench.",
        waits
    ),
    spec!(
        "start_bench_run",
        Bench,
        "Bench: start a bench run of a saved test file; when the bench is not armed, the person answers the arming dialog.",
        waits
    ),
    spec!(
        "stop_run",
        SafeSide,
        "Safe side: stop the current run (the first stop, with cleanup).",
        look
    ),
    spec!(
        "pause_run",
        SafeSide,
        "Safe side: pause the current run between commands.",
        look
    ),
    spec!(
        "make_safe",
        SafeSide,
        "Safe side: make the bench safe.",
        look
    ),
];

/// The two sentences that end every description: the look and safe-side grades, and the
/// grades that wait for approval.
pub const DESCRIPTION_ENDINGS: [&str; 2] = [NO_APPROVAL, WAITS];

/// The spec of the operation named `name`, if the table holds one.
pub fn spec_named(name: &str) -> Option<&'static OperationSpec> {
    OPERATIONS.iter().find(|spec| spec.name == name)
}

/// The run arguments of `start_simulation` (3.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimulationStart {
    pub file: String,
    pub test: Option<String>,
    pub tag: Option<String>,
    pub profile: Option<String>,
    pub debug: bool,
}

/// The run arguments of `start_bench_run` (3.4): the profile is the chosen one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchStart {
    pub file: String,
    pub test: Option<String>,
    pub tag: Option<String>,
    pub debug: bool,
}

/// `export_record`'s `format`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordFormat {
    Junit,
    Csv,
    Lines,
}

/// `install_pack`'s `place`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallPlace {
    Project,
    User,
}

/// `set_setting`'s `key`: the look settings only (ADR 0045 B, 10).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LookSetting {
    ThemeMode,
    UiFontSize,
    ContentFontSize,
    Language,
}

/// `set_setting`'s `value`: a text or an integer, as the key takes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingInput {
    Text(String),
    Integer(i64),
}

/// `choose_target`'s `target`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunTargetChoice {
    Simulated,
    Bench,
}

/// `debug_control`'s `action`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DebugAction {
    Continue,
    StepOver,
    StepIn,
    StepOut,
}

/// One operation with its typed arguments: what `tools/call` and `operate.request` carry
/// (3, 6.4, 6.5). A path is the project-relative path as given, or the absolute path the
/// table allows; the app checks it, this type does not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Operation {
    GetState,
    ListTests {
        file: Option<String>,
    },
    GetDiagnostics {
        file: Option<String>,
    },
    GetPlan {
        file: String,
        profile: Option<String>,
    },
    GetRun,
    ListRecords {
        offset: Option<u64>,
    },
    GetRecord {
        id: String,
        offset: Option<u64>,
    },
    ListPacks,
    ListProfiles,
    ListBenches,
    OpenFolder {
        path: String,
    },
    OpenDocument {
        path: String,
    },
    NewTest {
        path: String,
    },
    SaveDocument {
        path: String,
    },
    ImportTest {
        source: String,
        target: String,
    },
    ExportTest {
        source: String,
        target: String,
    },
    ExportRecord {
        id: String,
        format: RecordFormat,
        path: String,
    },
    InstallPack {
        folder: String,
        place: InstallPlace,
    },
    SetSetting {
        key: LookSetting,
        value: SettingInput,
    },
    ChooseDut {
        profile: String,
    },
    ChooseBench {
        bench: String,
    },
    ChooseTarget {
        target: RunTargetChoice,
    },
    OpenExample {
        folder: String,
    },
    StartSimulation(SimulationStart),
    DebugControl {
        action: DebugAction,
    },
    SetBreakpoint {
        file: String,
        line: u32,
        on: bool,
    },
    ReplayPlan {
        file: String,
        profile: Option<String>,
    },
    BenchConnect,
    BenchPreflight,
    StartBenchRun(BenchStart),
    StopRun,
    PauseRun,
    MakeSafe,
}

impl Operation {
    /// The index of this operation's row in `OPERATIONS`.
    pub fn index(&self) -> usize {
        match self {
            Operation::GetState => 0,
            Operation::ListTests { .. } => 1,
            Operation::GetDiagnostics { .. } => 2,
            Operation::GetPlan { .. } => 3,
            Operation::GetRun => 4,
            Operation::ListRecords { .. } => 5,
            Operation::GetRecord { .. } => 6,
            Operation::ListPacks => 7,
            Operation::ListProfiles => 8,
            Operation::ListBenches => 9,
            Operation::OpenFolder { .. } => 10,
            Operation::OpenDocument { .. } => 11,
            Operation::NewTest { .. } => 12,
            Operation::SaveDocument { .. } => 13,
            Operation::ImportTest { .. } => 14,
            Operation::ExportTest { .. } => 15,
            Operation::ExportRecord { .. } => 16,
            Operation::InstallPack { .. } => 17,
            Operation::SetSetting { .. } => 18,
            Operation::ChooseDut { .. } => 19,
            Operation::ChooseBench { .. } => 20,
            Operation::ChooseTarget { .. } => 21,
            Operation::OpenExample { .. } => 22,
            Operation::StartSimulation(_) => 23,
            Operation::DebugControl { .. } => 24,
            Operation::SetBreakpoint { .. } => 25,
            Operation::ReplayPlan { .. } => 26,
            Operation::BenchConnect => 27,
            Operation::BenchPreflight => 28,
            Operation::StartBenchRun(_) => 29,
            Operation::StopRun => 30,
            Operation::PauseRun => 31,
            Operation::MakeSafe => 32,
        }
    }

    /// This operation's row of the table.
    pub fn spec(&self) -> &'static OperationSpec {
        &OPERATIONS[self.index()]
    }

    /// The tool name.
    pub fn name(&self) -> &'static str {
        self.spec().name
    }

    /// The grade.
    pub fn grade(&self) -> Grade {
        self.spec().grade
    }
}

/// A text the screen shows, in both languages (7): the reason of `쓸 수 없음(이유)`, a state
/// word, a refusal. The server never picks one language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words {
    pub en: String,
    pub ko: String,
}

/// How a performed operation was approved (6.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Approval {
    /// A look or safe-side operation: none is asked.
    None,
    /// The person pressed [허용] on this card.
    Asked,
    /// The person allowed this operation for the conversation.
    KindAllowed,
    /// Setting 11 was on.
    WithoutApproval,
}

impl Approval {
    /// The spelling of `approval`.
    pub fn as_str(self) -> &'static str {
        match self {
            Approval::None => "none",
            Approval::Asked => "asked",
            Approval::KindAllowed => "kind_allowed",
            Approval::WithoutApproval => "without_approval",
        }
    }

    /// The record's approval of a run this operation started (8): none for `None`.
    pub fn of_record(self) -> Option<hbs_record::started_by::AgentApproval> {
        use hbs_record::started_by::AgentApproval;
        match self {
            Approval::None => None,
            Approval::Asked => Some(AgentApproval::Asked),
            Approval::KindAllowed => Some(AgentApproval::KindAllowed),
            Approval::WithoutApproval => Some(AgentApproval::WithoutApproval),
        }
    }
}

/// Who or what refused an operation (6.4, `refused.by`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Person,
    TurnCancelled,
    NoTurn,
    Busy,
    ConversationClosed,
}

impl Refusal {
    /// The spelling of `by`.
    pub fn as_str(self) -> &'static str {
        match self {
            Refusal::Person => "person",
            Refusal::TurnCancelled => "turn_cancelled",
            Refusal::NoTurn => "no_turn",
            Refusal::Busy => "busy",
            Refusal::ConversationClosed => "conversation_closed",
        }
    }
}

/// The app's answer to one `operate.request` (6.4). `card` is the card's number in the
/// conversation, from 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Performed {
        card: u64,
        approval: Approval,
        facts: RawJson,
    },
    Unavailable {
        card: u64,
        reason: Words,
    },
    Refused {
        card: u64,
        by: Refusal,
    },
    CouldNotPerform {
        card: u64,
        approval: Approval,
        reason: Words,
    },
    Withdrawn {
        card: u64,
    },
}

impl Outcome {
    /// The card the outcome belongs to.
    pub fn card(&self) -> u64 {
        match self {
            Outcome::Performed { card, .. }
            | Outcome::Unavailable { card, .. }
            | Outcome::Refused { card, .. }
            | Outcome::CouldNotPerform { card, .. }
            | Outcome::Withdrawn { card } => *card,
        }
    }

    /// Whether the MCP result is an error (`isError`, 6.5): all but `performed`.
    pub fn is_error(&self) -> bool {
        !matches!(self, Outcome::Performed { .. })
    }
}

/// The ticket file of one conversation (6.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ticket {
    /// The whole pipe name: `PIPE_PREFIX` and `PIPE_HEX_LEN` lowercase hex digits.
    pub pipe: String,
    /// `SECRET_HEX_LEN` lowercase hex digits.
    pub secret: String,
}

/// The server's greeting (`operate.hello`, 6.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hello {
    pub protocol: u32,
    pub secret: String,
    pub server_name: String,
    pub server_version: String,
}

/// The JSON-RPC id of an `operate.request`, as the server wrote it (`"op:<n>"`, 6.3).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RequestId(pub String);

/// One message the app reads from the channel (6.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChannelMessage {
    Hello { id: RequestId, hello: Hello },
    Request { id: RequestId, operation: Operation },
    Withdraw { request: RequestId },
}

/// Why a channel body or an MCP body could not be read or written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OperateError {
    /// The codec of this contract is not written yet (package W of the AIC-C plan).
    NotInThisStage,
    /// The JSON is not what the contract holds.
    Wire(WireError),
    /// A tool name the table does not hold (`unknown_tool`, 6.5).
    UnknownTool(String),
}

impl From<WireError> for OperateError {
    fn from(error: WireError) -> OperateError {
        OperateError::Wire(error)
    }
}

impl Ticket {
    /// The ticket file's bytes (6.2).
    pub fn encode(&self) -> Result<Vec<u8>, OperateError> {
        Err(OperateError::NotInThisStage)
    }

    /// Reads a ticket file: version, members, the pipe name's and the secret's form.
    pub fn decode(_bytes: &[u8]) -> Result<Ticket, OperateError> {
        Err(OperateError::NotInThisStage)
    }
}

/// Reads one channel line the server wrote (6.4).
pub fn decode_channel_line(_line: &[u8]) -> Result<ChannelMessage, OperateError> {
    Err(OperateError::NotInThisStage)
}

/// The app's reply line to an `operate.request`.
pub fn encode_outcome(_id: &RequestId, _outcome: &Outcome) -> Result<String, OperateError> {
    Err(OperateError::NotInThisStage)
}

/// The server's request line for an operation read from `tools/call`.
pub fn encode_request(_id: &RequestId, _operation: &Operation) -> Result<String, OperateError> {
    Err(OperateError::NotInThisStage)
}

/// Reads the `name` and `arguments` of an MCP `tools/call` into an operation: an unknown name
/// is `UnknownTool`, a wrong argument shape is `Wire`.
pub fn operation_of_tool_call(_params: &str) -> Result<Operation, OperateError> {
    Err(OperateError::NotInThisStage)
}

/// The MCP `tools/list` result: the table in its order with each input schema (6.5).
pub fn tool_list() -> Result<RawJson, OperateError> {
    Err(OperateError::NotInThisStage)
}

/// The MCP `tools/call` result of an outcome: its JSON as the one text content, `isError` when
/// it is not `performed` (6.5).
pub fn tool_result(_outcome: &Outcome) -> Result<RawJson, OperateError> {
    Err(OperateError::NotInThisStage)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The table and the variants agree, so `Operation::name` is the tool the table lists at
    /// that place. Catches a variant mapped to another row and a name listed twice.
    #[test]
    fn every_row_is_one_operation_and_names_are_unique() {
        for (index, spec) in OPERATIONS.iter().enumerate() {
            assert_eq!(spec_named(spec.name).map(|s| s.name), Some(spec.name));
            assert_eq!(
                OPERATIONS.iter().filter(|s| s.name == spec.name).count(),
                1,
                "{index}"
            );
            let ending = if spec.grade.needs_approval() {
                WAITS
            } else {
                NO_APPROVAL
            };
            assert!(spec.description.ends_with(ending), "{}", spec.name);
        }
        let samples = [
            (Operation::GetState, "get_state", Grade::Look),
            (Operation::ListBenches, "list_benches", Grade::Look),
            (
                Operation::OpenExample {
                    folder: "C:\\EXAMPLE".into(),
                },
                "open_example",
                Grade::Change,
            ),
            (
                Operation::ReplayPlan {
                    file: "tests/a.hbt".into(),
                    profile: None,
                },
                "replay_plan",
                Grade::Run,
            ),
            (
                Operation::StartBenchRun(BenchStart {
                    file: "tests/a.hbt".into(),
                    test: None,
                    tag: None,
                    debug: false,
                }),
                "start_bench_run",
                Grade::Bench,
            ),
            (Operation::MakeSafe, "make_safe", Grade::SafeSide),
        ];
        for (operation, name, grade) in samples {
            assert_eq!(operation.name(), name);
            assert_eq!(operation.grade(), grade);
        }
    }
}
