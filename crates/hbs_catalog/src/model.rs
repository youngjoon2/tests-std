use crate::{Evidence, Knowledge};

/// Three opaque version identifiers (문서 01 §5 L66; HC-007, HC-158).
/// Equal strings do not establish compatibility. Missing versions stay absent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Versions {
    pub runner: Knowledge<String>,
    pub catalog: Knowledge<String>,
    pub kb: Knowledge<String>,
}

/// Caller-supplied semantic classification (HC-154); never inferred from text.
/// This is an internal vocabulary, not a claimed set of hilbench wire values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandKind {
    Action,
    Expect,
    Wait,
    /// Preserve an unrecognized supplied classification without interpreting it.
    Other(String),
}

/// Caller-supplied wait semantics (HC-213), independent of `CommandKind`.
/// No wire mapping is defined; absence cannot be read as "does not wait".
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WaitBehavior {
    /// Direct waiting at the row (문서 03 §3 L42~L48; HC-051~HC-056).
    Direct,
    /// A maximum timeout, distinct from actual condition fulfillment
    /// (문서 03 §3 L49~L50; HC-057~HC-058). This does not specify whether
    /// timeout is required, cycle contribution, or behavior on expiry.
    Conditional {
        /// Supplied Params key spelling, preserved even if empty or absent from
        /// `allowed_params`. It does not prove a row has a usable value.
        /// Value notation and units are a separate assumption (HC-214).
        timeout_param: String,
    },
    /// Uninterpreted supplied semantics; retain all original text.
    Other(String),
}

/// Caller-supplied roles, not hilbench lifecycle strings or inferred behavior.
/// A command may carry several roles; their exclusivity is not documented.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandRole {
    /// Starts a persistent resource (문서 03 §2 L32, L37; §5 L68~L69).
    ResourceStart,
    /// Stops a persistent resource (문서 03 §2 L37; §5 L68~L69).
    ResourceStop,
    /// Defines a context value (문서 02 §3 L52, L59~L60).
    ContextDefinition,
    /// References a context value (문서 02 §3 L53, L59~L60).
    ContextReference,
    /// An uninterpreted supplied role, preserved without normalization.
    Other(String),
}

/// Caller-supplied evidence semantics (문서 03 §4), separate from verification
/// `Evidence` and from final PASS/FAIL timing. No command names are inspected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EvidenceKind {
    /// Received frames over the slot window (문서 03 §4 L55~L56).
    ReceptionWindow,
    /// A state value captured near the end (문서 03 §4 L57~L58).
    StateCapture,
    /// Stored output/dump inspection, not a reception interval (문서 03 §4 L59).
    StoredResult,
    /// Unknown or command-specific semantics; retain the supplied text.
    Other(String),
}

/// Opaque strings: their value sets and resource identity rules are unspecified
/// (문서 03 §5 L66~L68; HC-159, FB-2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lifecycle {
    pub role: Knowledge<String>,
    pub family: Knowledge<String>,
    pub context_param: Knowledge<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coverage {
    Complete,
    /// The caller observed that more content remains. No continuation protocol
    /// is interpreted here (문서 01 §5 L62; HC-161).
    Partial,
}

/// Body and sources are preserved exactly, including CRLF and Unicode.
/// `coverage: NotProvided` means completion is unknown, even for an empty body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KbCard {
    pub id: Knowledge<String>,
    pub body: String,
    /// Opaque source identifiers, never local paths (문서 01 §5 L63; HC-012).
    pub sources: Knowledge<Vec<String>>,
    pub coverage: Knowledge<Coverage>,
}

/// Owned input record. Once moved into a Catalog it is exposed only by shared
/// reference. Public fields allow construction without a mutable catalog API.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    pub name: String,
    pub name_evidence: Evidence,
    pub aliases: Knowledge<Vec<String>>,
    /// Order and spelling are preserved; no value schema is synthesized
    /// (문서 01 §5 L60, L64; 문서 04 §1 L19).
    pub allowed_params: Knowledge<Vec<String>>,
    pub lifecycle: Lifecycle,
    pub effect: Knowledge<String>,
    /// Absence means the semantic classification is 미확정 (HC-154, HC-059).
    pub kind: Knowledge<CommandKind>,
    /// Supplied role list, preserving order and duplicates. Its evidence applies
    /// to every role. Absence does not mean that the command has no roles.
    pub roles: Knowledge<Vec<CommandRole>>,
    /// Supplied evidence kind, independent of classification and raw metadata.
    pub evidence_kind: Knowledge<EvidenceKind>,
    /// Supplied wait semantics and evidence (HC-213), never inferred or repaired
    /// from classification, names, allowed keys, lifecycle, effect, or KB text.
    pub wait_behavior: Knowledge<WaitBehavior>,
    pub kb_cards: Knowledge<Vec<KbCard>>,
}

impl Command {
    /// Start with a supplied name and explicit evidence. Every other field is
    /// absent; name prefixes never populate classification or lifecycle.
    pub fn new(name: impl Into<String>, name_evidence: Evidence) -> Self {
        Self {
            name: name.into(),
            name_evidence,
            aliases: Knowledge::NotProvided,
            allowed_params: Knowledge::NotProvided,
            lifecycle: Lifecycle {
                role: Knowledge::NotProvided,
                family: Knowledge::NotProvided,
                context_param: Knowledge::NotProvided,
            },
            effect: Knowledge::NotProvided,
            kind: Knowledge::NotProvided,
            roles: Knowledge::NotProvided,
            evidence_kind: Knowledge::NotProvided,
            wait_behavior: Knowledge::NotProvided,
            kb_cards: Knowledge::NotProvided,
        }
    }
}
