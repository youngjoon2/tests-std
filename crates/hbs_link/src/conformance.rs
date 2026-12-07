//! The only unguarded invocation authority is private and tunnel-only.
//! ```compile_fail
//! use hbs_link::conformance::TunnelCall;
//! ```
//! ```compile_fail
//! fn from_address(address: hbs_bench::TransportAddress) {
//!     let _ = hbs_link::conformance::ConformanceSession::open(address);
//! }
//! ```

use std::{marker::PhantomData, path::PathBuf};

use hbs_bench::{
    Version,
    descriptor::{Descriptor, rsp::RspPeer},
};
use hbs_engine::CallKind;
pub use hbs_record::{Capability, CapabilityVerification, VerificationLevel as CapabilityLevel};
use hbs_schema::{Digest, Name, TypeId, TypeName, Value, language::LocalizedText};

use crate::LinkError;

/// A text of conformance for a person in both languages.
pub(crate) type Said = LocalizedText;

/// A text of conformance for a person (a step failure, a note, the byte peer's refusal) in both
/// languages ([`Said`]): the console shows the half of the language the host selected, the
/// engine's control reply carries both (package UXR-W3O). The product's two templates through
/// [`hbs_schema::human_text!`], with pack, device and wire values put in unchanged. Machine words
/// (`conformance_failed`, outcome and error kinds) stay as they are.
macro_rules! human {
    ($($text:tt)*) => {
        hbs_schema::human_text!($($text)*)
    };
}

/// A refusal of the run's preparation, the vector data or the judgment ([`crate::LinkError`],
/// one text) in the console language the host selected ([`crate::text::language`]).
macro_rules! here {
    ($english:literal, $korean:literal $(, $arg:expr)* $(,)?) => {
        hbs_schema::human_format!(crate::text::language(), $english, $korean $(, $arg)*)
    };
}

mod connection;
mod declarations;
mod observations;
mod peer;
mod peer_frame;
mod peer_register;
mod peer_rsp;
#[cfg(all(test, feature = "fixtures"))]
#[path = "../tests/conformance_peer/mod.rs"]
mod peer_tests;
mod peer_text;
mod preparation;
mod reports;
mod runner;
pub use declarations::{
    Declarations, Parameter, Reading, SafePosition, Selection, Stream, TwinInput, TwinInputKind,
    TwinSource, TypeCase, Verb, select_parameters,
};
mod vectors;
pub use vectors::{
    MAX_VECTOR_BYTES, MAX_VECTOR_STEPS, MAX_VECTORS, builtin_vectors, decode_vectors,
};

/// A vector's concrete command names are declarations, never inferred from a type id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Vector {
    pub id: Name,
    pub kind: TypeId,
    pub capability: Capability,
    /// Hand byte checks apply only to the explicitly named template driver.
    pub template: Option<TypeName>,
    pub steps: Vec<VectorStep>,
}

/// Contract C3b e fixes the data grammar and hand-written vectors for these operations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VectorStep {
    /// Expand only the selected type/capability's declarations, with the independent twin
    /// providing values. A reading with no twin value is explicitly format-only.
    Declarations,
    Handshake(u32),
    Open,
    CheckOpen,
    Invoke {
        kind: CallKind,
        member: Name,
        args: Vec<(Name, Value)>,
    },
    StoreSafePlan {
        revision: u64,
        entries: Vec<hbs_record::SafePlanLine>,
    },
    /// Expand the type's declared safe verbs over the opened channels; no name inference.
    DeclaredSafePlan(u64),
    Safe,
    Cancel,
    Kick,
    Health,
    Subscribe {
        member: Name,
    },
    Credit,
    Mark,
    EofIdle,
    EofBlocked,
    EofNonInterruptible,
    ExpectBytes {
        bytes: Vec<u8>,
        source: String,
    },
    ExpectReply(String),
    ExpectTwin,
    ExpectFormat(String),
    ExpectError(String),
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Passed,
    Failed,
}

impl Verdict {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Passed => "passed",
            Self::Failed => "failed",
        }
    }
}

/// The fixed words of a level (judgment D-17, `conformance.md`) in the console language the
/// host selected.
pub fn level_text(level: CapabilityLevel) -> &'static str {
    level_text_in(level, crate::text::language())
}

/// The fixed words of a level in `lang`: `Declared` / `선언됨`, `Matches own simulation` /
/// `자기 시뮬레이션과 일치` (ux 3).
pub const fn level_text_in(
    level: CapabilityLevel,
    lang: hbs_schema::language::Language,
) -> &'static str {
    use hbs_schema::language::StatusWord;
    match level {
        CapabilityLevel::Declared => StatusWord::Declared.text(lang),
        CapabilityLevel::SelfSimulated => StatusWord::MatchesOwnSimulation.text(lang),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConformanceKey {
    pub pack: TypeName,
    pub version: Version,
    pub pack_digest: Digest,
    pub driver: TypeName,
}

/// Why a step failed: the kind's spelling (`conformance_failed`, `not_executed`) and its words
/// in both languages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FailureDetail {
    pub kind: String,
    pub text: LocalizedText,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepFailure {
    pub vector: Name,
    pub kind: TypeId,
    pub capability: Capability,
    pub step: usize,
    pub detail: FailureDetail,
    pub sent: Vec<u8>,
    pub received: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConformanceReport {
    pub key: ConformanceKey,
    pub verdict: Verdict,
    pub capabilities: Vec<CapabilityVerification>,
    pub failures: Vec<StepFailure>,
    pub notes: Vec<StepNote>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepNote {
    pub vector: Name,
    pub kind: TypeId,
    /// The capability of its vector.
    pub capability: Capability,
    pub step: usize,
    pub text: LocalizedText,
}

/// Exact vector bytes/steps and the executed prefix. An absent or partial result never
/// counts as success. The runner alone supplies observations, not the subprocess.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VectorResult {
    pub vector: Vector,
    pub completed_steps: usize,
    pub failure: Option<StepFailure>,
    pub notes: Vec<StepNote>,
}

/// A descriptor uses the product runtime. A program carries only argv prepared by
/// the trusted pack launcher. No variant accepts a conformance transport address.
#[derive(Clone, Debug)]
pub enum DriverProgram {
    Descriptor(String),
    Executable(Vec<std::ffi::OsString>),
}
/// The independent peer the runner answers the driver's tunnel bytes from: one of two, never
/// both (contract change REV-DBG-C, ADR 0068; `hbs_link.md`).
#[derive(Clone, Debug)]
pub enum TestPeer {
    /// The `[sim]` table of a byte descriptor (contract 35).
    Descriptor(Box<Descriptor>),
    /// The RSP virtual target of an executable driver's `test_peer` (`conformance.md`, "RSP
    /// virtual target").
    Rsp(Box<RspTarget>),
}

/// An RSP virtual target with the values the host read from its `[given]` with their declared
/// types (`hbs_bench.md` 36.3). None is a device's: the open address is the tunnel.
#[derive(Clone, Debug)]
pub struct RspTarget {
    pub peer: RspPeer,
    /// `given.settings`, put before the selection rule of the open settings.
    pub settings: Vec<(Name, Value)>,
    /// `given.target`, put before the selection rule of the open target keys.
    pub target: Vec<(Name, Value)>,
    /// `given.inputs`, put before the selection rule of the call arguments.
    pub inputs: Vec<GivenArgument>,
    /// The first provided verb the selected type declares `timing = "blocks"`: the blocked
    /// call of the safety vectors. `None` when the type declares none.
    pub blocking: Option<Name>,
}

/// One call input of `given.inputs` with its typed value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GivenArgument {
    pub member: Name,
    pub parameter: Name,
    pub value: Value,
}

/// No transport address or device settings. The runner installs a tunnel internally.
#[derive(Clone, Debug)]
pub struct ConformanceRequest {
    pub executable: PathBuf,
    pub pack_dir: PathBuf,
    pub program: DriverProgram,
    pub key: ConformanceKey,
    pub peer: TestPeer,
    pub vectors: Vec<Vector>,
    pub declarations: Declarations,
}

#[derive(Debug)]
struct TunnelCall {
    invoke: hbs_wire::device::Invoke,
}

#[derive(Debug)]
pub struct ConformanceSession {
    request: ConformanceRequest,
    _authority: PhantomData<TunnelCall>,
}

impl ConformanceSession {
    pub fn open(request: ConformanceRequest) -> Result<Self, LinkError> {
        preparation::validate(&request)?;
        Ok(Self {
            request,
            _authority: PhantomData,
        })
    }

    pub fn run(self) -> Result<ConformanceReport, LinkError> {
        runner::run(self.request)
    }
}

mod judgment;
pub use judgment::{judge, required_vectors};
