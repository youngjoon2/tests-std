//! Event model of a run, the verdict fold and the exit code (contract 19, pure part).
//!
//! The description document is `docs/interfaces/hbs_record.md`: the line types with their
//! closed spelling tables, the values a line holds ([`LineValue`]: read with the record's own
//! unit table, or kept as written), [`fold`], which folds a record into its result, and
//! [`exit_code`].
//!
//! The record is the source of truth of a run: the result and the exit code are folded from
//! its lines and stored nowhere else. This crate does not depend on the planner: a step
//! reference is a name from `hbs_schema`, so a record is read and folded without a plan.

mod export;
pub use export::{
    EXPORT_VERSION, ExportError, ExportFormat, ExportSource, OPERATOR_ANSWER, export,
    input_test_ids,
};
mod lines;
pub use lines::{ExportKind, LINE_EXPORT_VERSION, RecordLines, export_lines, export_report};
mod event;
mod fold;
mod person;
pub use person::{OperatorAnswer, PersonCut, PersonEvent};
mod spelling;
mod stage_three;
// Who started a run, as the control side said (contract 59, section 8; ADR 0045).
pub mod started_by;
mod streaming;
mod value;
// The new labels and values of record version 5 (contract change P2-C, ADR 0057-0059).
pub mod version5;
// The new line and labels of record version 6 (contract change SLOT-C, ADR 0067).
pub mod version6;
// The new line, members and labels of record version 7 (contract change P3-C2, ADR 0061, 0062).
pub mod version7;

#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use event::{
    ActionEvent, ActionOutcome, BenchRefusal, BenchRefusalKind, CommandValue, DutRef, EndState,
    EndStateEvent, Enter, Event, EventBody, FaultEvent, FaultKind, Flow, Header, IdentityCause,
    IdentityNote, ImageCause, ImageRef, InputKind, InputRef, IterInfo, Leave, LetEvent, LetSource,
    LimitRefusal, LimitRule, LineOutcome, LineThrough, ManualEvent, ManualMember, ManualOutcome,
    MarkEvent, Mode, PackItem, PackPlace, PackRef, PackUnit, PathKind, PreconditionCause,
    PreflightRefusal, RECORD_VERSION, RECORD_VERSIONS_READ, ReadCause, ReadEvent, ReadValue,
    RefusalError, RefusalStage, Refused, RefusedAbout, RefusedDiagnostic, RefusedPlace, RegionNote,
    ResourceEvent, ResourceOp, ResourceOutcome, RoleRef, RunSelection, SafeChannelLine, SafeEvent,
    SafeNothing, SafePlanEvent, SafePlanLine, ScopeKind, StreamEvent, StreamItemLine, StreamRef,
    SubscribeEvent, Tool, UnboundNote, UnfitArg, UnrunPlan, VerdictEvent, VerdictNote, WaitEvent,
    WriteSpanCause,
};
pub use fold::{
    CleanupFailure, EndStateResult, ExitCode, FileResult, FoldError, LineEvidence, LineResult,
    MAX_SCOPE_DEPTH, RunResult, ScopeResult, TestResult, exit_code, fold,
};
pub use stage_three::{
    ArmEvent, ArmState, ArmingHeader, BenchHeader, Capability, CapabilityVerification,
    ConnectionAction, ConnectionEvent, ControlLoss, ControlLostEvent, DeviceIdentity,
    IdentityLabel, IdentityReport, JobCheck, JournalFailureEvent, LadderEvent, LadderStep,
    MAX_RECORD_LINE_BYTES, MAX_RECORD_LINES, NodeErrorEvent, NodePhase, NotRunEvent, NotRunReason,
    PauseAction, PauseEvent, ReleaseScope, RevocationReason, RunEndEvent, RunFlag,
    StageThreeDetail, StopEvent, StopKind, UnknownMember, VerificationLevel,
};
pub use streaming::{RecordFold, TestFold};
pub use value::{LineLimitNote, LineQuantity, LineValue, UnknownUnit};
