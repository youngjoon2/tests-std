use hbs_catalog::{Command, Evidence, Versions, WaitBehavior};
use hbs_doc::{Input, Reading, RowId, Span, Uncertainty};

/// Only planned milliseconds. Neither elapsed time nor a position on a live clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlannedMillis(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeSource {
    StudioPlan,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowKind {
    Action,
    Expect,
    Wait,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SlotKey {
    pub tc: u64,
    pub sequence: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    NumericSlotOrder,
    FileRowOrder,
    CatalogClassification,
    WindowTimeInput,
    EmptyWindowTimeIsZero,
    ActionMaximum,
    ExpectMaximum,
    ActionExpectZeroMinimum,
    ActionOnlyZero,
    ExplicitDirectWait,
    WindowTimeDirectWait,
    SingleWaitCycle,
    CatalogRoles,
    ResourceCandidates,
    ContextCandidates,
    EditAction,
    EditExpectTime,
    EditExpectPlacement,
    EditWait,
    EditRelations,
    ExpectConsumption,
    CatalogEvidence,
    EvidenceEligibility,
    ReceptionEvidence,
    StateEvidence,
    StoredEvidence,
    JudgmentTiming,
    ExplicitWaitTimeCondition,
    ActiveResourceCondition,
    ReferenceCondition,
    CatalogWaitBehavior,
    WaitClassificationCompatibility,
    ConditionalWaitMaximum,
    ConditionalWaitCycle,
}

impl Rule {
    pub fn reference(self) -> &'static str {
        match self {
            Self::NumericSlotOrder => "문서 03 §1 L8; HC-040, HC-149",
            Self::FileRowOrder => "문서 03 §1 L9; HC-041, HC-149",
            Self::CatalogClassification => "interfaces.md 4.6; HC-059, HC-154",
            Self::WindowTimeInput => "문서 02 §1 L20; HC-187",
            Self::EmptyWindowTimeIsZero => "문서 02 §1 L20; HC-020",
            Self::ActionMaximum => "문서 03 §1 L14, L19~L20; HC-043, HC-047, HC-151",
            Self::ExpectMaximum => "문서 03 §1 L15; HC-044",
            Self::ActionExpectZeroMinimum => "문서 03 §1 L16; HC-045, HC-152",
            Self::ActionOnlyZero => "문서 03 §1 L17; HC-046, HC-152",
            Self::ExplicitDirectWait => "문서 03 §3 L42~L48; HC-051, HC-052, HC-056, HC-189",
            Self::WindowTimeDirectWait => "문서 03 §3 L43; HC-052",
            Self::SingleWaitCycle => "문서 03 §3 L44~L47; HC-053, HC-054, HC-055, HC-153",
            Self::CatalogRoles => "문서 03 §5 L66~L68; HC-068, HC-069, HC-190",
            Self::ResourceCandidates => "문서 03 §2 L37~L38, §5 L67~L69; HC-069, HC-070",
            Self::ContextCandidates => "문서 02 §3 L52~L53, L59~L60; HC-071, HC-109",
            Self::EditAction => "문서 03 §6 L79; §1 L9, L14, L19~L20",
            Self::EditExpectTime => "문서 03 §6 L80; §1 L15, L19; HC-047",
            Self::EditExpectPlacement => "문서 03 §6 L81; 문서 02 §1 L25; HC-061",
            Self::EditWait => "문서 03 §6 L82; §3 L42~L43; HC-051, HC-153",
            Self::EditRelations => "문서 03 §6 L83; §5 L67~L69; HC-069",
            Self::ExpectConsumption => "문서 03 §4 L61~L62; HC-066",
            Self::CatalogEvidence => "문서 03 §4 L55~L60; interfaces.md 4.6; HC-190",
            Self::EvidenceEligibility => "interfaces.md 4.6; T017 결정 3 (Expect only)",
            Self::ReceptionEvidence => "문서 03 §2 L27~L36, §4 L55~L56; HC-060, HC-061, HC-205",
            Self::StateEvidence => "문서 03 §2 L30~L36, §4 L57; HC-062, HC-206",
            Self::StoredEvidence => "문서 03 §2 L36, §4 L59; HC-064",
            Self::JudgmentTiming => "문서 03 §4 L58, §7 L93; HC-063; Q-52",
            Self::ExplicitWaitTimeCondition => "문서 03 §3 L48; HC-056, HC-189; Q-43; T017 결정 2",
            Self::ActiveResourceCondition => "문서 03 §5 L69; HC-072; Q-27; Studio 계산",
            Self::ReferenceCondition => "문서 02 §3 L60, §6 L96; HC-109; Studio 계산",
            Self::CatalogWaitBehavior => "문서 03 §3 L49~L51; HC-059, HC-213; Q-54",
            Self::WaitClassificationCompatibility => "T035 결정 2; hbs_plan.md 6.1; HC-213",
            Self::ConditionalWaitMaximum => "문서 03 §3 L49, §7 L92; HC-057, HC-214; T035 결정 5",
            Self::ConditionalWaitCycle => "문서 03 §3 L50; HC-058, HC-213; T035 결정 3; Q-54",
        }
    }
}

/// Studio/document assumptions and supplier evidence remain distinct (HC register §17).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Basis {
    pub rules: Vec<Rule>,
    pub assumptions: Vec<&'static str>,
    pub catalog_evidence: Vec<Evidence>,
}

impl Basis {
    pub(crate) fn rule(&mut self, rule: Rule) {
        if !self.rules.contains(&rule) {
            self.rules.push(rule);
        }
    }

    pub(crate) fn assume(&mut self, contract: &'static str) {
        if !self.assumptions.contains(&contract) {
            self.assumptions.push(contract);
        }
    }

    pub(crate) fn evidence(&mut self, evidence: &Evidence) {
        if !self.catalog_evidence.contains(evidence) {
            self.catalog_evidence.push(evidence.clone());
        }
    }

    pub(crate) fn merge(&mut self, other: &Self) {
        for rule in &other.rules {
            self.rule(*rule);
        }
        for contract in &other.assumptions {
            self.assume(contract);
        }
        for evidence in &other.catalog_evidence {
            self.evidence(evidence);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome<T> {
    Determined(T),
    Undetermined(Vec<Issue>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fact<T> {
    pub outcome: Outcome<T>,
    /// All rows used by the derivation; the winning rows of a maximum are separate.
    pub rows: Vec<RowId>,
    pub basis: Basis,
}

impl<T> Fact<T> {
    pub fn value(&self) -> Option<&T> {
        match &self.outcome {
            Outcome::Determined(value) => Some(value),
            Outcome::Undetermined(_) => None,
        }
    }

    pub(crate) fn issues(&self) -> &[Issue] {
        match &self.outcome {
            Outcome::Determined(_) => &[],
            Outcome::Undetermined(issues) => issues,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrderScope {
    AllTestCases,
    TestCase(u64),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    CatalogUnavailable,
    CommandMissing,
    AmbiguousCommand {
        candidates: Vec<usize>,
    },
    ClassificationNotProvided,
    OtherClassification(String),
    CommandCellUnavailable,
    CommandCellEmpty,
    DocumentInput(Uncertainty),
    IdentityUnavailable {
        column: hbs_doc::Column,
        input: Input<u64>,
    },
    /// Follow the matching ExecutionOrder::gaps for the source rows and readings.
    UnplacedRows(OrderScope),
    LegacyTimeoutMeaning,
    AmbiguousWaitTime,
    EmptyWaitTime,
    WaitTimeNotation,
    WaitTimeOverflow,
    NonPositiveWaitTime,
    WaitCompositionUnspecified,
    RolesNotProvided,
    EmptyRolesNotExhaustive,
    OtherRole(String),
    ContextParamNotProvided,
    EmptyContextParam,
    MissingResourceKey(String),
    AmbiguousResourceKey(String),
    EmptyResourceKey,
    /// Indirect reference to Relations::gaps, without copying every gap into every link.
    RelationOrderIncomplete,
    /// Indirect reference to Relations::unknown_roles and events with unknown keys.
    RelationParticipationIncomplete,
    /// Shared group in Relations::unordered_groups, selected by slot/domain/key.
    RelationSlotOrderUnspecified(SlotKey),
    SameRowRoleOrder,
    DifferentEditSessions,
    DifferentCatalogs,
    EvidenceRangeNotModeled,
    ChannelIdentityNotProvided,
    /// Follow the matching PlannedSlot::action_order instead of copying its issues.
    SlotActionOrderIncomplete(SlotKey),
    EvidenceKindNotProvided,
    OtherEvidenceKind(String),
    ClassificationEvidenceMismatch,
    /// Follow this slot's observation, including its rows, rules and issues.
    SlotObservationIncomplete(SlotKey),
    /// Follow this row in Plan::order.gaps for the original identity issues.
    EvidenceRowUnplaced,
    JudgmentTimeUnspecified,
    WaitBehaviorNotProvided,
    OtherWaitBehavior(String),
    ClassificationWaitMismatch,
    DirectWaitHasNoConditionalMaximum,
    MissingConditionalWaitParam(String),
    AmbiguousConditionalWaitParam(String),
    EmptyConditionalWaitMaximum,
    ConditionalWaitMaximumNotation,
    ConditionalWaitMaximumOverflow,
    NonPositiveConditionalWaitMaximum,
    ConditionalWaitCycleUnspecified,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Issue {
    pub row: Option<RowId>,
    pub reason: Reason,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrderGap {
    pub row: RowId,
    pub scope: OrderScope,
    pub issues: Vec<Issue>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionOrder {
    /// Sorted known keys only. Not a complete runnable sequence when gaps is nonempty.
    pub known_slots: Vec<SlotKey>,
    /// File order. Unknown TC affects all TCs; known TC with unknown Sequence affects that TC.
    pub gaps: Vec<OrderGap>,
    pub basis: Basis,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirectWaitSource {
    ExplicitParam,
    WindowTime,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectWait {
    pub duration: PlannedMillis,
    pub source: DirectWaitSource,
}

/// A conditional upper bound, never a prediction of elapsed time or an end position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConditionalWaitSemantics {
    UpperBoundMayCompleteEarlier,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConditionalWaitMaximum {
    pub upper_bound: PlannedMillis,
    pub source: TimeSource,
    pub semantics: ConditionalWaitSemantics,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observation {
    pub duration: PlannedMillis,
    pub rule: Rule,
    /// All tied maxima, or all rule-triggering rows for the zero-cycle rules.
    pub determined_by: Vec<RowId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlannedRow {
    pub id: RowId,
    pub line: usize,
    pub span: Span,
    pub tc: Reading<u64>,
    pub sequence: Reading<u64>,
    /// None means no semantic Command cell was available; it is not an empty cell.
    pub command: Option<Input<String>>,
    pub window_time: Reading<u64>,
    pub classification: Fact<RowKind>,
    pub window: Fact<PlannedMillis>,
    /// Some only for a catalog-classified Wait, even if its duration is undetermined.
    pub direct_wait: Option<Fact<DirectWait>>,
    /// Supplied independently of classification, including uninterpreted Other text.
    pub wait_behavior: Fact<WaitBehavior>,
    /// Every row has a result: unknown/missing input is not a zero-length wait.
    pub conditional_wait_maximum: Fact<ConditionalWaitMaximum>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlannedSlot {
    pub key: SlotKey,
    pub rows: Vec<RowId>,
    /// Action and Wait IDs in file order; an unknown classification or placement blocks it.
    pub action_order: Fact<Vec<RowId>>,
    pub observation: Fact<Observation>,
}

/// Exact memory inputs, including absent versions and duplicate catalog records.
/// Versions alone need not uniquely identify two differently supplied snapshots.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogInput {
    pub versions: Versions,
    pub commands: Vec<Command>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanInputs {
    pub document_source: String,
    pub catalog: Option<CatalogInput>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub source: TimeSource,
    pub inputs: PlanInputs,
    /// Every document candidate row, including broken and unplaced rows, in file order.
    pub rows: Vec<PlannedRow>,
    pub order: ExecutionOrder,
    pub slots: Vec<PlannedSlot>,
}
