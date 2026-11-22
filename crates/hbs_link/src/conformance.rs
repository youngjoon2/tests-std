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

use hbs_bench::{Version, descriptor::Descriptor};
use hbs_engine::CallKind;
pub use hbs_record::{Capability, CapabilityVerification, VerificationLevel as CapabilityLevel};
use hbs_schema::{Detail, Digest, Name, TypeId, TypeName, Value};

use crate::LinkError;

/// A vector's concrete command names are declarations, never inferred from a type id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Vector {
    pub id: Name,
    pub kind: TypeId,
    pub capability: Capability,
    pub steps: Vec<VectorStep>,
}

/// Contract C3b e fixes the data grammar and hand-written vectors for these operations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VectorStep {
    Open,
    Invoke {
        kind: CallKind,
        member: Name,
        args: Vec<(Name, Value)>,
    },
    StoreSafePlan {
        revision: u64,
        entries: Vec<hbs_record::SafePlanLine>,
    },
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
    ExpectBytes(Vec<u8>),
    ExpectReply(String),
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

pub const fn level_text(level: CapabilityLevel) -> &'static str {
    match level {
        CapabilityLevel::Declared => "선언됨",
        CapabilityLevel::SelfSimulated => "자기 시뮬레이션과 일치",
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConformanceKey {
    pub pack: TypeName,
    pub version: Version,
    pub pack_digest: Digest,
    pub driver: TypeName,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepFailure {
    pub vector: Name,
    pub step: usize,
    pub detail: Detail,
    pub sent: Vec<u8>,
    pub received: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConformanceReport {
    pub key: ConformanceKey,
    pub verdict: Verdict,
    pub capabilities: Vec<CapabilityVerification>,
    pub failures: Vec<StepFailure>,
}

/// No transport address or device settings. The runner installs a tunnel internally.
#[derive(Clone, Debug)]
pub struct ConformanceRequest {
    pub executable: PathBuf,
    pub pack_dir: PathBuf,
    pub key: ConformanceKey,
    pub descriptor: Descriptor,
    pub vectors: Vec<Vector>,
}

#[derive(Debug)]
struct TunnelCall {
    _member: Name,
}

#[derive(Debug)]
pub struct ConformanceSession {
    _authority: PhantomData<TunnelCall>,
}

impl ConformanceSession {
    pub fn open(_request: ConformanceRequest) -> Result<Self, LinkError> {
        Err(LinkError::pending("S3-N6c tunnel-only conformance session"))
    }

    pub fn run(self) -> Result<ConformanceReport, LinkError> {
        Err(LinkError::pending("S3-N6c conformance runner"))
    }
}

pub fn decode_vectors(_text: &str) -> Result<Vec<Vector>, LinkError> {
    Err(LinkError::pending("S3-N6c vector decoding"))
}

pub fn judge(
    _key: ConformanceKey,
    _vectors: &[Vector],
    _failures: Vec<StepFailure>,
) -> Result<ConformanceReport, LinkError> {
    Err(LinkError::pending("S3-N6c capability verdict"))
}
