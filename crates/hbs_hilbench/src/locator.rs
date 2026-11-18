//! P4 proposal reader. No hash computation, row resolution or implicit capability lookup.
use crate::*;
use hbs_rpc::Message;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SourceLocatorPlace {
    Inspect,
    Progress,
    Events,
    Results,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SourceLocatorUnavailable {
    CapabilityAbsent,
    NotObject,
    Missing(String),
    DuplicateKey(String),
    WrongType { path: String, problem: ShapeProblem },
    UnknownSchema(RawJson),
    NotAttached(SourceLocatorPlace),
    InvalidRaw(ErrorKind),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceLocatorCapability {
    /// Includes unknown names, duplicates and original order, without interpretation.
    pub attached: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceLocatorAvailability {
    pub raw: Option<RawJson>,
    pub result: Result<SourceLocatorCapability, SourceLocatorUnavailable>,
}

impl SourceLocatorAvailability {
    /// Capabilities MUST come from the same executable as the MCP responses.
    /// As with DebugAvailability, target identity is the caller's responsibility.
    pub fn assess(capabilities: &Capabilities) -> Self {
        wire::source_locator_availability(capabilities)
    }

    pub fn at(&self, place: SourceLocatorPlace) -> Result<(), SourceLocatorUnavailable> {
        wire::source_locator_at(self, place)
    }

    pub fn contracts(&self) -> Vec<Contract> {
        wire::source_locator_contracts(&[], None)
    }

    pub fn read_inspection(&self, message: &Message) -> SourceLocatorRead<InspectOutcome> {
        wire::located_inspection(self, message)
    }

    pub fn read_progress(&self, message: &Message, id: &JobId) -> SourceLocatorRead<GetJobOutcome> {
        wire::located_progress(self, message, id)
    }

    pub fn read_events(
        &self,
        message: &Message,
        after: &DebugNumber,
    ) -> SourceLocatorRead<DebugEventsOutcome> {
        wire::located_events(self, message, after)
    }

    pub fn read_summary(
        &self,
        message: &Message,
        job: &JobSnapshot,
    ) -> SourceLocatorRead<SummaryOutcome> {
        wire::located_summary(self, message, job)
    }
}

/// A positive integer's exact decimal token, with no machine-integer upper bound.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceLine(pub(crate) String);
impl SourceLine {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScriptSha256 {
    pub(crate) value: String,
    pub(crate) raw: RawJson,
}
impl ScriptSha256 {
    pub fn as_str(&self) -> &str {
        &self.value
    }
    pub fn raw(&self) -> &RawJson {
        &self.raw
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceLocatorData {
    pub script_sha256: Option<ScriptSha256>,
    /// Inspect: one entry per diagnostic (text => None). Events: one per event.
    /// Progress: exactly one entry. Summary: empty. None means not provided.
    pub source_lines: Vec<Option<SourceLine>>,
}

/// Full-response validation: a malformed locator makes the existing outcome an
/// error at its normal scope. No partially read source values escape on failure.
#[derive(Clone, Debug)]
pub struct SourceLocatorRead<T> {
    pub outcome: T,
    /// None for an unadvertised place or unsuccessful/invalid response.
    pub source: Option<SourceLocatorData>,
    pub response: Message,
    /// Existing outcome evidence plus P4 proposal rows when this place is enabled.
    pub contracts: Vec<Contract>,
}

/// Explicit RESULT header expectation. Never selected by examining CSV bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResultHeader {
    Original,
    SourceLocator,
}
impl ResultHeader {
    pub fn from_availability(availability: &SourceLocatorAvailability) -> Self {
        if availability.at(SourceLocatorPlace::Results).is_ok() {
            Self::SourceLocator
        } else {
            Self::Original
        }
    }
}
