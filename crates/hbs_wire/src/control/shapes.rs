//! Typed control bodies with lossless opaque values for unknown reply variants.

use super::{ErrorKind, FrameKind, RefusalKind, StartedBy, Target};
use crate::device::PeerInfo;
use crate::{Known, RawJson};
use hbs_schema::StepRef;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Initialize {
    pub protocol: u32,
    pub client: PeerInfo,
    /// Explicit opt-in to bench control while preserving the frozen simulation handshake.
    pub bench_control: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Initialized {
    pub protocol: u32,
    pub engine: PeerInfo,
    pub targets: Vec<Known<Target>>,
}

/// One saved input; content is read and checked by the engine, never sent by the GUI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputFile {
    pub path: String,
    pub sha256: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    pub tests: Vec<String>,
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Start {
    /// Required for the bench target; absent for a simulated run.
    pub bench_session: Option<u64>,
    pub tests: Vec<InputFile>,
    /// Selected leaf profile first, followed by its parents in extends order.
    pub profile_chain: Vec<InputFile>,
    /// The run input digest of the whole run (`hbs_cli.md` 20.4 A12). A start of two or more
    /// test files may give [`Start::test_inputs`] in its place (FX-START): exactly one of the
    /// two is there.
    pub input_sha256: Option<String>,
    /// One run input digest per test file, in the order of `tests` (FX-START, member
    /// `test_inputs` in the place of `input_sha256`): the digest of a run of that test file
    /// alone with the same profile, which is what a client that analyses each file on its own
    /// makes. Only with two or more test files; empty, the member is absent.
    pub test_inputs: Vec<String>,
    pub target: Known<Target>,
    pub selection: Selection,
    pub output_parent: String,
    /// The client's subscription to the run's monitor (FX-SIMMON, member `monitor` after
    /// `output_parent`): `Some(true)` asks the engine to send `run.monitor` batches of this
    /// simulation run. Absent, the start's bytes are those of before and nothing is sent. Only a
    /// simulated start carries it: a bench run's evidence is its connection's (`bench.observe`).
    pub monitor: Option<bool>,
    /// The image files this PC runs with in place of the profile's (FX-START, member `images`
    /// after `monitor`), as the command line's `--image <name>=<path>`. Empty, the member is
    /// absent. The engine reads and hashes each file when the run starts.
    pub images: Vec<ImageInput>,
    /// Real speed (FX-START, member `real_time` after `images`): `Some(true)` asks the engine
    /// not to let the virtual time of this simulation run go ahead of the wall clock. Only a
    /// simulated start carries it. It changes no byte of the record.
    pub real_time: Option<bool>,
    /// Who started the run (contract 59, 8; member `requested_by` after `real_time`, the last of
    /// the start, the inner start of a debug start too): the app gives it only for a run an AI
    /// operation of a conversation starts. Absent, the start's bytes are those of before (a
    /// person's start). The engine writes it into the record header as `started_by` and does not
    /// check it. A value this version does not read is kept as the member's JSON text
    /// (`Known::Unrecognized`), and one this version reads is never written as that text.
    pub requested_by: Option<Known<StartedBy>>,
    /// The run suite file of a suite run (ADR 0058, member `suite` after `requested_by`, the
    /// last of the start): its path and digest. Then `tests` are the suite's entry files in
    /// entry order, the selection is empty and the run input digest is `input_sha256` (never
    /// `test_inputs`). Absent, the start's bytes are those of before.
    pub suite: Option<InputFile>,
}

/// The `detail` of the refusal `usage` of a run suite's start (P2-C, ADR 0058): its selection
/// is not empty (the suite's entries select).
pub const SUITE_SELECTION: &str = "suite_selection";
/// The `detail` of the refusal `usage` of a run suite's start whose `tests` are not the suite's
/// entry files in entry order.
pub const SUITE_ENTRIES: &str = "suite_entries";
/// The `detail` of the refusal `usage` of a run suite's start whose profile chain's leaf is
/// none of the DUT profiles the suite declares.
pub const SUITE_DUTS: &str = "suite_duts";
/// The `detail` of the refusal `usage` of a run suite's start whose suite file does not decode.
pub const SUITE_INVALID: &str = "suite_invalid";

/// One image override of a start (FX-START): a name the run's DUT profile declares and the file
/// to run with in its place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageInput {
    pub name: String,
    pub path: String,
}

/// A folder exists. This says nothing about preflight, execution or the result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Started {
    pub target: Known<Target>,
    pub run: String,
    pub directory: String,
    pub started_utc: String,
}

/// Data for logic, separate from the engine's human-readable text. `None` in a digest
/// mismatch names the combined input digest, not a missing file name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefusalData {
    DigestMismatch {
        path: Option<String>,
        expected: String,
        actual: String,
    },
    Usage {
        detail: String,
    },
    Load {
        path: Option<String>,
        detail: String,
    },
    Busy {
        run: String,
    },
    Unrecognized {
        kind: String,
        data: RawJson,
    },
}

impl RefusalData {
    pub fn kind(&self) -> Known<RefusalKind> {
        match self {
            Self::DigestMismatch { .. } => Known::Known(RefusalKind::DigestMismatch),
            Self::Usage { .. } => Known::Known(RefusalKind::Usage),
            Self::Load { .. } => Known::Known(RefusalKind::Load),
            Self::Busy { .. } => Known::Known(RefusalKind::Busy),
            Self::Unrecognized { kind, .. } => Known::Unrecognized(kind.clone()),
        }
    }
}

/// No run folder or input copy has been written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotStarted {
    pub target: Known<Target>,
    pub reason: RefusalData,
    /// Engine-authored Korean text; consumers do not branch on this string.
    pub message: String,
    /// The engine's words of the refusal in English and Korean (wire member `reason` with `en`
    /// and `ko` after `message`, the shape of [`ErrorData::reason`]; FX-CLI3). The engine
    /// writes them when the kind and its data do not say why (`usage`, `load`); a
    /// `digest_mismatch` or `busy` refusal says it in its data. The receiver shows the one of
    /// its window's language.
    pub words: Option<Box<ErrorReason>>,
}

/// A lost reply after transmission is a client-side outcome, never an invented reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StartReply {
    Started(Started),
    NotStarted(NotStarted),
    Unrecognized { status: String, body: RawJson },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stop {
    pub run: String,
}

/// The fixed result `{status: "requested"}` acknowledges receipt, not completion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StopRequested {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heartbeat {}

/// Current stack, outermost first. Iteration is the enclosing repeat/foreach path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    pub kind: Known<FrameKind>,
    pub title: String,
    pub step: StepRef,
    pub iteration: Vec<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Progress {
    pub target: Known<Target>,
    pub run: String,
    pub frames: Vec<Frame>,
}

/// Returns exactly one credit when the client takes one progress notification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Credit {
    pub run: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finished {
    pub target: Known<Target>,
    pub run: String,
    pub exit_code: u8,
    pub complete: bool,
    pub directory: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shutdown {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShutdownAccepted {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErrorData {
    pub kind: Known<ErrorKind>,
    pub detail: Option<String>,
    /// The host's words of why, in both product languages, when the kind and the detail do
    /// not carry them (FR-FNB-3: a refused pack request, a store or host refusal without a
    /// spelling of its own). The receiver shows the one of its window's language.
    pub reason: Option<Box<ErrorReason>>,
}

/// A host's reason in English and Korean (wire member `reason` with `en` and `ko`). Values the
/// host takes from files, devices or the system are in both texts as received.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErrorReason {
    pub english: String,
    pub korean: String,
}

/// The device error envelope shape, with the independent control kind/code table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErrorObject {
    pub code: i64,
    pub message: String,
    pub data: ErrorData,
}
