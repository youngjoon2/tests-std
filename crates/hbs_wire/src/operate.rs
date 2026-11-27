//! The AI operation channel (contract 59, `docs/interfaces/hbs_control_mcp.md`): the ticket the
//! app writes for one conversation, the line JSON-RPC messages between the operation server
//! (`hbs_control_mcp`) and the app over the conversation's named pipe, and the table of the
//! operations an agent may ask for (ADR 0045). The MCP bodies the server writes to the agent are
//! built from the same table.
//!
//! The table, the grades and the constants came with the contract package AIC-C; package W of
//! its plan wrote the codecs against the hand references in `fixtures/s10/control/`:
//!
//! - the ticket file ([`Ticket::encode`], [`Ticket::decode`]);
//! - the channel lines both ways: what the server writes ([`encode_channel_message`],
//!   [`encode_request`]) and the app reads ([`decode_channel_line`]), what the app writes
//!   ([`encode_outcome`], [`encode_hello_reply`], [`encode_channel_fault`]) and the server reads
//!   ([`decode_reply_line`], [`decode_outcome`]);
//! - the MCP bodies of the operation server ([`initialize`], [`tool_list`],
//!   [`operation_of_tool_call`], [`tool_result`], [`channel_closed_result`], [`ServerFault`],
//!   [`tool_call_fault`]);
//! - the facts of a performed operation from typed inputs ([`Facts`], [`performed`]), cut to the
//!   channel's line bound.
//!
//! Every text is written with the members in the contract's order and no white space, and read
//! back strictly: a key twice, a member the contract does not hold, a value of the wrong form and
//! an empty text where a value belongs are refused with their cause. Nothing is written that the
//! reader would not read back as the same value.

use crate::{RawJson, WireError};

mod arguments;
mod channel;
mod facts;
mod mcp;
mod ticket;

pub use channel::{
    ChannelFault, ChannelReply, decode_channel_line, decode_outcome, decode_reply_line,
    encode_channel_fault, encode_channel_message, encode_hello_reply, encode_outcome,
    encode_request,
};
pub use facts::{
    Arming, Basis, BenchFact, BenchState, BenchesFacts, CapabilityLevel, Choice, DeviceFact,
    DiagnosticFact, DiagnosticScope, DiagnosticsFacts, DocumentState, EndState, Evidence, Fact,
    Facts, Frame, Freshness, Halt, PackFact, PackPlace, PacksFacts, PersonLineKind, PersonQuestion,
    PlanFacts, PreflightProblem, ProfileFact, ProfilesFacts, RecordEntry, RecordFacts, RecordTest,
    RecordsFacts, RunFacts, RunSelection, RunStarted, SafeVia, Severity, StateFacts, TestEntry,
    TestFile, TestFileTests, TestsFacts, Text, TimeLeft, Unreadable, VerdictCount, Word, performed,
};
pub use mcp::{
    INSTRUCTIONS, SERVER_NAME, ServerFault, channel_closed_result, check_mcp_id, initialize,
    operation_of_tool_call, tool_call_fault, tool_list, tool_result,
};

/// The server's argument before the ticket's absolute path (6.1): `--ticket <path>`.
pub const TICKET_ARG: &str = "--ticket";
/// The version of the ticket file (6.2).
pub const TICKET_VERSION: u32 = 1;
/// The protocol of the channel, agreed in `operate.hello` (6.4).
pub const CHANNEL_PROTOCOL: u32 = 1;
/// One channel line without its LF (6.3): the line bound of `hbs_rpc::MAX_LINE_BYTES`.
pub const CHANNEL_LINE_BYTES: usize = 256 * 1024;
/// One MCP line the server writes to the agent, without its LF (6.5): contract 41's frame
/// bound, the number of `hbs_rpc::MAX_LINE_BYTES`. A tool result carries the app's result
/// escaped, so its line is longer than the channel line it came on.
pub const MCP_LINE_BYTES: usize = 256 * 1024;
/// The longest MCP request id the server takes, as the JSON text it was received as (6.5). A
/// `tools/call` with a longer id is refused before it reaches the app ([`check_mcp_id`]).
pub const MCP_ID_BYTES: usize = 256;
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
pub const TOOL_COUNT: usize = 35;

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
    /// 벤치: as `Change`; the arming dialog stays the person's, and every bench run waits for
    /// the person's confirmation whatever the approval (4.3).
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
        "Change: open as the project a folder the person opened before in this app (a recent folder).",
        waits
    ),
    spec!(
        "new_project",
        Change,
        "Change: open the new project wizard with the folder, the project name and the DUT profile name filled in; the person completes it and creates the project.",
        waits
    ),
    spec!(
        "open_example",
        Change,
        "Change: create the example project in a new folder under the given folder and open it.",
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
        "Change: convert a test CSV file into a new .hbt file proposed in the review; nothing is written until the person accepts it.",
        waits
    ),
    spec!(
        "export_test",
        Change,
        "Change: convert a .hbt file of the project into a test CSV file; an existing file is never replaced.",
        waits
    ),
    spec!(
        "export_record",
        Change,
        "Change: export a run record as JUnit XML, CSV or line CSV; an existing file is never replaced.",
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
        "bench_discover",
        Bench,
        "Bench: discover what one driver finds on one of its transports; the addresses are shown to the person, not returned.",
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
        "Bench: start a bench run of a saved test file; the person confirms every bench run, in the arming dialog when the bench is not armed.",
        waits
    ),
    spec!(
        "bench_close",
        Bench,
        "Bench: close the bench connection.",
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

/// A closed table of spellings, in the order of the tool's `enum` (3, `tools/list`).
macro_rules! spelled {
    ($kind:ident { $($variant:ident => $spelling:literal),+ $(,)? }) => {
        impl $kind {
            /// Every value, in the order of the tool's `enum`.
            pub const ALL: &'static [$kind] = &[$($kind::$variant),+];
            /// The spellings, in the same order.
            pub const SPELLINGS: &'static [&'static str] = &[$($spelling),+];

            /// The spelling.
            pub fn as_str(self) -> &'static str {
                match self {
                    $($kind::$variant => $spelling,)+
                }
            }

            /// The value of a spelling; `None` for every other text.
            pub fn parse(text: &str) -> Option<$kind> {
                match text {
                    $($spelling => Some($kind::$variant),)+
                    _ => None,
                }
            }
        }
    };
}

/// `export_record`'s `format`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordFormat {
    Junit,
    Csv,
    Lines,
}

spelled!(RecordFormat {
    Junit => "junit",
    Csv => "csv",
    Lines => "lines",
});

/// `set_setting`'s `key`: the look settings only (ADR 0045 B, 10).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LookSetting {
    ThemeMode,
    UiFontSize,
    ContentFontSize,
    Language,
}

spelled!(LookSetting {
    ThemeMode => "theme_mode",
    UiFontSize => "ui_font_size",
    ContentFontSize => "content_font_size",
    Language => "language",
});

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

spelled!(RunTargetChoice {
    Simulated => "simulated",
    Bench => "bench",
});

/// `debug_control`'s `action`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DebugAction {
    Continue,
    StepOver,
    StepIn,
    StepOut,
}

spelled!(DebugAction {
    Continue => "continue",
    StepOver => "step_over",
    StepIn => "step_in",
    StepOut => "step_out",
});

/// One operation with its typed arguments: what `tools/call` and `operate.request` carry
/// (3, 6.4, 6.5). A path is the project path as given, or the absolute path the table allows;
/// the app checks it (3's paths: no path into a conversation folder, a project path stays in
/// the project), this type does not.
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
    /// The wizard's first two steps (3.2): the parent folder, the project name and the DUT
    /// profile name. The person does the rest and presses [만들기].
    NewProject {
        folder: String,
        project: String,
        profile: String,
    },
    OpenExample {
        folder: String,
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
    /// A driver and one of its transports, as the registry names them (3.4).
    BenchDiscover {
        driver: String,
        transport: String,
    },
    BenchConnect,
    BenchPreflight,
    StartBenchRun(BenchStart),
    BenchClose,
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
            Operation::NewProject { .. } => 11,
            Operation::OpenExample { .. } => 12,
            Operation::OpenDocument { .. } => 13,
            Operation::NewTest { .. } => 14,
            Operation::SaveDocument { .. } => 15,
            Operation::ImportTest { .. } => 16,
            Operation::ExportTest { .. } => 17,
            Operation::ExportRecord { .. } => 18,
            Operation::SetSetting { .. } => 19,
            Operation::ChooseDut { .. } => 20,
            Operation::ChooseBench { .. } => 21,
            Operation::ChooseTarget { .. } => 22,
            Operation::StartSimulation(_) => 23,
            Operation::DebugControl { .. } => 24,
            Operation::SetBreakpoint { .. } => 25,
            Operation::ReplayPlan { .. } => 26,
            Operation::BenchDiscover { .. } => 27,
            Operation::BenchConnect => 28,
            Operation::BenchPreflight => 29,
            Operation::StartBenchRun(_) => 30,
            Operation::BenchClose => 31,
            Operation::StopRun => 32,
            Operation::PauseRun => 33,
            Operation::MakeSafe => 34,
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
    /// The four approvals, in the order of 6.4.
    pub const ALL: [Approval; 4] = [
        Approval::None,
        Approval::Asked,
        Approval::KindAllowed,
        Approval::WithoutApproval,
    ];

    /// The approval of a spelling; `None` for every other text.
    pub fn parse(text: &str) -> Option<Approval> {
        Approval::ALL
            .into_iter()
            .find(|approval| approval.as_str() == text)
    }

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
    /// The five refusals, in the order of 6.4.
    pub const ALL: [Refusal; 5] = [
        Refusal::Person,
        Refusal::TurnCancelled,
        Refusal::NoTurn,
        Refusal::Busy,
        Refusal::ConversationClosed,
    ];

    /// The refusal of a spelling; `None` for every other text.
    pub fn parse(text: &str) -> Option<Refusal> {
        Refusal::ALL
            .into_iter()
            .find(|refusal| refusal.as_str() == text)
    }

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

    /// Which outcome this is.
    pub fn kind(&self) -> OutcomeKind {
        match self {
            Outcome::Performed { .. } => OutcomeKind::Performed,
            Outcome::Unavailable { .. } => OutcomeKind::Unavailable,
            Outcome::Refused { .. } => OutcomeKind::Refused,
            Outcome::CouldNotPerform { .. } => OutcomeKind::CouldNotPerform,
            Outcome::Withdrawn { .. } => OutcomeKind::Withdrawn,
        }
    }
}

/// The spellings of `outcome` (6.4, 6.5). `ChannelClosed` is the server's own result once the
/// channel has ended; the app never answers it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutcomeKind {
    Performed,
    Unavailable,
    Refused,
    CouldNotPerform,
    Withdrawn,
    ChannelClosed,
}

impl OutcomeKind {
    /// The kinds in the order of 6.4, then the server's own.
    pub const ALL: [OutcomeKind; 6] = [
        OutcomeKind::Performed,
        OutcomeKind::Unavailable,
        OutcomeKind::Refused,
        OutcomeKind::CouldNotPerform,
        OutcomeKind::Withdrawn,
        OutcomeKind::ChannelClosed,
    ];

    /// The kind of a spelling; `None` for every other text.
    pub fn parse(text: &str) -> Option<OutcomeKind> {
        OutcomeKind::ALL
            .into_iter()
            .find(|kind| kind.as_str() == text)
    }

    /// The spelling of `outcome`.
    pub fn as_str(self) -> &'static str {
        match self {
            OutcomeKind::Performed => "performed",
            OutcomeKind::Unavailable => "unavailable",
            OutcomeKind::Refused => "refused",
            OutcomeKind::CouldNotPerform => "could_not_perform",
            OutcomeKind::Withdrawn => "withdrawn",
            OutcomeKind::ChannelClosed => "channel_closed",
        }
    }
}

/// The server's greeting on the channel (6.4).
pub const METHOD_HELLO: &str = "operate.hello";
/// One operation the server passes on (6.4).
pub const METHOD_REQUEST: &str = "operate.request";
/// The notification that withdraws an earlier `operate.request` (6.4).
pub const METHOD_WITHDRAW: &str = "operate.withdraw";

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

/// The JSON-RPC id of a channel request, as the server wrote it (`"op:<n>"`, 6.3: from
/// `"op:1"`, one up for each request). The codecs read and write only that form: `op:` and a
/// decimal number from 1 without leading zeros that fits 64 bits.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RequestId(pub String);

impl RequestId {
    /// The id of the `n`th request of a channel (`n` from 1; the greeting is the first).
    pub fn nth(n: std::num::NonZeroU64) -> RequestId {
        RequestId(format!("op:{n}"))
    }

    /// Whether the id is of the form the server writes.
    pub fn is_well_formed(&self) -> bool {
        let Some(digits) = self.0.strip_prefix("op:") else {
            return false;
        };
        !digits.is_empty()
            && !digits.starts_with('0')
            && digits.bytes().all(|byte| byte.is_ascii_digit())
            && digits.parse::<u64>().is_ok()
    }
}

/// One message the app reads from the channel (6.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChannelMessage {
    Hello { id: RequestId, hello: Hello },
    Request { id: RequestId, operation: Operation },
    Withdraw { request: RequestId },
}

/// Why a ticket, a channel line or an MCP body could not be read or written. Every variant
/// names its cause; no value is chosen in place of the one that was wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OperateError {
    /// The JSON is not what the contract holds: no object (or no JSON, or no UTF-8), a key twice
    /// (`DuplicateKey`), a member missing, a member of the wrong type or of a form its type
    /// cannot hold (an empty text where a value belongs, a hex text of the wrong length or
    /// case, an id that is not `op:<n>`), or a typed value that cannot be written so that it
    /// reads back as itself (`Unencodable`).
    Wire(WireError),
    /// A member the contract does not hold, by its path from the text's object
    /// (`arguments.extra`): the inputs are closed (`additionalProperties: false`, 6.2, 6.5).
    UnknownMember(String),
    /// A tool name the table does not hold (`unknown_tool`, 6.5), as received.
    UnknownTool(String),
    /// A channel method this contract does not hold (`method_not_found`, 6.6), as received.
    UnknownMethod(String),
    /// A ticket of another version (6.2): the version as read.
    TicketVersion(u64),
    /// The text holds this contract's values but not in its one form: the members in the
    /// table's order, no white space, and for the ticket one line and one LF (6.2). Read from
    /// the app's own reply, a result in another form could not be carried as its bytes (6.5).
    NotCanonical,
    /// One channel line longer than `CHANNEL_LINE_BYTES` without its LF (6.3): its length.
    LineTooLong { bytes: usize },
}

impl From<WireError> for OperateError {
    fn from(error: WireError) -> OperateError {
        OperateError::Wire(error)
    }
}

/// The words in English, the language of the server's fixed text (7): what the server writes
/// into `data.detail` and its own diagnostics.
impl std::fmt::Display for OperateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OperateError::Wire(error) => write!(f, "{error}"),
            OperateError::UnknownMember(path) => write!(f, "Unknown member: {path}"),
            OperateError::UnknownTool(name) => write!(f, "Unknown tool: {name}"),
            OperateError::UnknownMethod(method) => write!(f, "Unknown method: {method}"),
            OperateError::TicketVersion(version) => {
                write!(f, "Unknown ticket version: {version}")
            }
            OperateError::NotCanonical => f.write_str("Not in the contract's form"),
            OperateError::LineTooLong { bytes } => write!(
                f,
                "Line too long: {bytes} bytes, the bound is {CHANNEL_LINE_BYTES}"
            ),
        }
    }
}

impl std::error::Error for OperateError {}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tool name and the grade of every variant, written by hand from contract 59's table.
    /// The match has no catch-all arm, so a variant added without its row here does not
    /// compile.
    fn by_hand(operation: &Operation) -> (&'static str, Grade) {
        use Grade::{Bench, Change, Look, Run, SafeSide};
        match operation {
            Operation::GetState => ("get_state", Look),
            Operation::ListTests { .. } => ("list_tests", Look),
            Operation::GetDiagnostics { .. } => ("get_diagnostics", Look),
            Operation::GetPlan { .. } => ("get_plan", Look),
            Operation::GetRun => ("get_run", Look),
            Operation::ListRecords { .. } => ("list_records", Look),
            Operation::GetRecord { .. } => ("get_record", Look),
            Operation::ListPacks => ("list_packs", Look),
            Operation::ListProfiles => ("list_profiles", Look),
            Operation::ListBenches => ("list_benches", Look),
            Operation::OpenFolder { .. } => ("open_folder", Change),
            Operation::NewProject { .. } => ("new_project", Change),
            Operation::OpenExample { .. } => ("open_example", Change),
            Operation::OpenDocument { .. } => ("open_document", Change),
            Operation::NewTest { .. } => ("new_test", Change),
            Operation::SaveDocument { .. } => ("save_document", Change),
            Operation::ImportTest { .. } => ("import_test", Change),
            Operation::ExportTest { .. } => ("export_test", Change),
            Operation::ExportRecord { .. } => ("export_record", Change),
            Operation::SetSetting { .. } => ("set_setting", Change),
            Operation::ChooseDut { .. } => ("choose_dut", Change),
            Operation::ChooseBench { .. } => ("choose_bench", Change),
            Operation::ChooseTarget { .. } => ("choose_target", Change),
            Operation::StartSimulation(_) => ("start_simulation", Run),
            Operation::DebugControl { .. } => ("debug_control", Run),
            Operation::SetBreakpoint { .. } => ("set_breakpoint", Run),
            Operation::ReplayPlan { .. } => ("replay_plan", Run),
            Operation::BenchDiscover { .. } => ("bench_discover", Bench),
            Operation::BenchConnect => ("bench_connect", Bench),
            Operation::BenchPreflight => ("bench_preflight", Bench),
            Operation::StartBenchRun(_) => ("start_bench_run", Bench),
            Operation::BenchClose => ("bench_close", Bench),
            Operation::StopRun => ("stop_run", SafeSide),
            Operation::PauseRun => ("pause_run", SafeSide),
            Operation::MakeSafe => ("make_safe", SafeSide),
        }
    }

    /// One value of every variant.
    fn one_of_each() -> Vec<Operation> {
        let file = || "tests/a.hbt".to_owned();
        vec![
            Operation::GetState,
            Operation::ListTests { file: None },
            Operation::GetDiagnostics { file: None },
            Operation::GetPlan {
                file: file(),
                profile: None,
            },
            Operation::GetRun,
            Operation::ListRecords { offset: None },
            Operation::GetRecord {
                id: "20261127T000000Z-1".into(),
                offset: None,
            },
            Operation::ListPacks,
            Operation::ListProfiles,
            Operation::ListBenches,
            Operation::OpenFolder {
                path: "C:\\EXAMPLE".into(),
            },
            Operation::NewProject {
                folder: "C:\\EXAMPLE".into(),
                project: "bench_a".into(),
                profile: "board_a".into(),
            },
            Operation::OpenExample {
                folder: "C:\\EXAMPLE".into(),
            },
            Operation::OpenDocument { path: file() },
            Operation::NewTest { path: file() },
            Operation::SaveDocument { path: file() },
            Operation::ImportTest {
                source: "legacy/a.csv".into(),
                target: file(),
            },
            Operation::ExportTest {
                source: file(),
                target: "out/a.csv".into(),
            },
            Operation::ExportRecord {
                id: "20261127T000000Z-1".into(),
                format: RecordFormat::Junit,
                path: "out/a.xml".into(),
            },
            Operation::SetSetting {
                key: LookSetting::Language,
                value: SettingInput::Text("ko".into()),
            },
            Operation::ChooseDut {
                profile: "board".into(),
            },
            Operation::ChooseBench {
                bench: "desk1".into(),
            },
            Operation::ChooseTarget {
                target: RunTargetChoice::Simulated,
            },
            Operation::StartSimulation(SimulationStart {
                file: file(),
                test: None,
                tag: None,
                profile: None,
                debug: false,
            }),
            Operation::DebugControl {
                action: DebugAction::StepOver,
            },
            Operation::SetBreakpoint {
                file: file(),
                line: 3,
                on: true,
            },
            Operation::ReplayPlan {
                file: file(),
                profile: None,
            },
            Operation::BenchDiscover {
                driver: "std".into(),
                transport: "tcp".into(),
            },
            Operation::BenchConnect,
            Operation::BenchPreflight,
            Operation::StartBenchRun(BenchStart {
                file: file(),
                test: None,
                tag: None,
                debug: false,
            }),
            Operation::BenchClose,
            Operation::StopRun,
            Operation::PauseRun,
            Operation::MakeSafe,
        ]
    }

    /// The table, the variants and the hand mapping agree: every row has one variant, and every
    /// variant's `name` and `grade` are its row's as written by hand. Catches two arms of
    /// `Operation::index` swapped (any of the thirty-five), a row with no variant or two, a name
    /// listed twice, and a description whose ending does not say the row's approval.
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
        let all = one_of_each();
        let mut rows: Vec<usize> = all.iter().map(Operation::index).collect();
        rows.sort_unstable();
        assert_eq!(rows, (0..TOOL_COUNT).collect::<Vec<_>>());
        for operation in &all {
            let (name, grade) = by_hand(operation);
            assert_eq!(operation.name(), name, "{operation:?}");
            assert_eq!(operation.grade(), grade, "{operation:?}");
        }
    }
}
