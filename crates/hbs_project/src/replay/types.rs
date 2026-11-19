use crate::{derived::CatalogGeneration, revision::RevisionStamp};
use hbs_doc::{RowId, Span};
use hbs_plan::{Issue, OrderScope, SlotKey};
use std::{collections::HashMap, sync::Arc};

/// Consumers match model-owned variants, never the backend's borrowed DTOs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Operation {
    Continue,
    StepOver,
    StepIn,
    StepOut,
    Pause,
    Stop,
}
impl Operation {
    pub fn label(self) -> &'static str {
        match self {
            Self::Continue => "continue",
            Self::StepOver => "step over",
            Self::StepIn => "step in",
            Self::StepOut => "step out",
            Self::Pause => "pause",
            Self::Stop => "stop",
        }
    }
    pub const ALL: [Self; 6] = [
        Self::Continue,
        Self::StepOver,
        Self::StepIn,
        Self::StepOut,
        Self::Pause,
        Self::Stop,
    ];
    pub(super) fn backend(self) -> hbs_debug::Operation {
        match self {
            Self::Continue => hbs_debug::Operation::Continue,
            Self::StepOver => hbs_debug::Operation::StepOver,
            Self::StepIn => hbs_debug::Operation::StepIn,
            Self::StepOut => hbs_debug::Operation::StepOut,
            Self::Pause => hbs_debug::Operation::Pause,
            Self::Stop => hbs_debug::Operation::Stop,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Location {
    SlotBoundary(SlotKey),
    Command { slot: SlotKey, row: RowId },
    SlotEnd(SlotKey),
    PlanEnd,
}
impl Location {
    pub fn label(self) -> &'static str {
        match self {
            Self::SlotBoundary(_) => "슬롯 경계",
            Self::Command { .. } => "명령",
            Self::SlotEnd(_) => "슬롯 끝",
            Self::PlanEnd => "계획 끝",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IssueDetail {
    /// Original reason and source row, retained without interpretation or repair.
    pub original: Issue,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gap {
    pub row: RowId,
    pub scope: OrderScope,
    pub issues: Arc<[IssueDetail]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RowKind {
    Command,
    Observation,
    ClassificationUndetermined,
    SlotOrderUndetermined,
    Unplaced,
}
impl RowKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Command => "걸음",
            Self::Observation => "관측",
            Self::ClassificationUndetermined => "분류 미확정",
            Self::SlotOrderUndetermined => "순서 미확정",
            Self::Unplaced => "미배치",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplayRow {
    pub row: RowId,
    pub span: Span,
    pub raw: Arc<str>,
    pub kind: RowKind,
    pub slot: Option<SlotKey>,
    pub location: Option<Location>,
    pub issues: Arc<[IssueDetail]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slot {
    pub key: SlotKey,
    /// File order, not an execution order between Expect rows.
    pub observations: Arc<[RowId]>,
    pub order_issues: Arc<[IssueDetail]>,
}

/// Prepared once on the background executor. Operations keep this exact Arc.
#[derive(Debug)]
pub struct ReplayData {
    pub rows: Arc<[Arc<ReplayRow>]>,
    pub gaps: Arc<[Arc<Gap>]>,
    pub(super) rows_by_id: HashMap<RowId, Arc<ReplayRow>>,
    pub(super) slots: HashMap<(u64, u64), Arc<Slot>>,
    pub(super) gaps_by_row: HashMap<RowId, Arc<Gap>>,
}
impl ReplayData {
    pub fn row(&self, row: RowId) -> Option<&Arc<ReplayRow>> {
        self.rows_by_id.get(&row)
    }
    pub fn slot(&self, key: SlotKey) -> Option<&Arc<Slot>> {
        self.slots.get(&(key.tc, key.sequence))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Position {
    pub source: &'static str,
    pub location: Location,
    pub command: Option<Arc<ReplayRow>>,
    pub slot: Option<Arc<Slot>>,
    pub order_incomplete: bool,
}
impl Position {
    pub fn order_notice(&self) -> Option<&'static str> {
        self.order_incomplete.then_some("순서가 불완전함")
    }
}

/// The shared view contract can acquire a live origin later without assigning
/// an invented document revision to an external execution copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DebugOrigin<'a> {
    PlanReplay {
        stamp: &'a RevisionStamp,
        stale_reason: Option<StaleReason>,
    },
}

/// Lightweight view of the current shared location. It borrows model-owned
/// data, not a backend Position. No document or observation list is copied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DebugLocation<'a> {
    pub origin: DebugOrigin<'a>,
    pub position: &'a Position,
}
impl DebugLocation<'_> {
    pub fn source(&self) -> &'static str {
        self.position.source
    }
    pub fn can_highlight(&self, current: &RevisionStamp) -> bool {
        match self.origin {
            DebugOrigin::PlanReplay {
                stamp,
                stale_reason,
            } => stale_reason.is_none() && stamp == current,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum StaleReason {
    DocumentChanged,
    EditorReplaced,
    CatalogChanged,
    DocumentClosed,
}
impl StaleReason {
    pub fn message(self) -> &'static str {
        match self {
            Self::DocumentChanged => "낡음: 문서 revision이 바뀌었습니다",
            Self::EditorReplaced => "낡음: 다시 읽기로 문서의 편집 계보가 바뀌었습니다",
            Self::CatalogChanged => "낡음: 공급받은 명령 지식이 바뀌었습니다",
            Self::DocumentClosed => "낡음: 세션 문서가 프로젝트에서 닫혔습니다",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum UnavailableKind {
    NoSession,
    Starting,
    NoPauseTarget,
    Stopped,
    Stale,
    NothingToWalk,
    PlanEnd,
    SlotOrderUndetermined,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unavailable {
    pub kind: UnavailableKind,
    pub message: &'static str,
    pub slot: Option<SlotKey>,
    pub issues: Arc<[IssueDetail]>,
    pub gaps: Arc<[Arc<Gap>]>,
}
impl Unavailable {
    pub(super) fn new(kind: UnavailableKind) -> Self {
        let message = match kind {
            UnavailableKind::NoSession => "사용 불가: 계획 재생 세션이 없습니다",
            UnavailableKind::Starting => "사용 불가: 계획 재생 시작 중",
            UnavailableKind::NoPauseTarget => "사용 불가: 계획 재생에는 멈출 대상이 없습니다",
            UnavailableKind::Stopped => "사용 불가: 끝낸 계획 재생 세션입니다",
            UnavailableKind::Stale => "사용 불가: 낡음인 계획 재생은 진행할 수 없습니다",
            UnavailableKind::NothingToWalk => "사용 불가: 걸을 슬롯이 없습니다",
            UnavailableKind::PlanEnd => "사용 불가: 계획 끝입니다",
            UnavailableKind::SlotOrderUndetermined => "사용 불가: 슬롯의 명령 순서가 미확정입니다",
        };
        Self {
            kind,
            message,
            slot: None,
            issues: Arc::from([]),
            gaps: Arc::from([]),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BreakpointKind {
    Command,
    ObservationBoundary,
    UndeterminedBoundary,
    Unplaced,
    RowAbsent,
}
impl BreakpointKind {
    pub fn message(self) -> &'static str {
        match self {
            Self::Command => "명령 행의 걸음에 해소됨",
            Self::ObservationBoundary => "관측 행이므로 더 거친 슬롯 경계에 해소됨",
            Self::UndeterminedBoundary => "순서 미확정이므로 더 거친 슬롯 경계에 해소됨",
            Self::Unplaced => "해소 안 됨: 자리를 정하지 못한 행입니다",
            Self::RowAbsent => "해소 안 됨: 세션 계획에 없는 행입니다",
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BreakpointResolution {
    pub row: RowId,
    pub kind: BreakpointKind,
    pub location: Option<Location>,
    pub issues: Arc<[IssueDetail]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SessionState {
    Paused,
    Stopped,
}
impl SessionState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Paused => "정지됨",
            Self::Stopped => "재생 세션 끝냄",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Outcome {
    Moved,
    Stopped,
}
impl Outcome {
    pub fn message(self) -> &'static str {
        match self {
            Self::Moved => "계획 위치 이동",
            Self::Stopped => "재생 세션 끝냄",
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperationResult {
    pub operation: Operation,
    pub outcome: Outcome,
    pub position: Position,
    pub hit_breakpoints: Arc<[RowId]>,
    pub skipped_slots: Arc<[Arc<Slot>]>,
}

#[derive(Clone, Debug)]
pub struct ReplaySnapshot {
    pub stamp: RevisionStamp,
    pub catalog_generation: CatalogGeneration,
    pub state: SessionState,
    pub stale_reason: Option<StaleReason>,
    pub position: Position,
    pub data: Arc<ReplayData>,
    pub operations: [(Operation, Result<(), Unavailable>); 6],
    pub breakpoints: Arc<[BreakpointResolution]>,
    pub last_operation: Option<OperationResult>,
}
impl ReplaySnapshot {
    pub fn source(&self) -> &'static str {
        "계획"
    }
    pub fn mode(&self) -> &'static str {
        "계획 재생"
    }
    pub fn progress_unit(&self) -> &'static str {
        "명령"
    }
    pub fn freshness(&self) -> crate::revision::Freshness {
        if self.stale_reason.is_some() {
            crate::revision::Freshness::Stale
        } else {
            crate::revision::Freshness::Current
        }
    }
    pub fn freshness_label(&self) -> &'static str {
        if self.stale_reason.is_some() {
            "낡음"
        } else {
            "현재"
        }
    }
    /// Exact identity only. A stale position is never a current-document highlight.
    pub fn can_highlight(&self, stamp: &RevisionStamp) -> bool {
        self.debug_location().can_highlight(stamp)
    }
    pub fn debug_location(&self) -> DebugLocation<'_> {
        DebugLocation {
            origin: DebugOrigin::PlanReplay {
                stamp: &self.stamp,
                stale_reason: self.stale_reason,
            },
            position: &self.position,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Starting {
    pub stamp: RevisionStamp,
    pub catalog_generation: CatalogGeneration,
    pub stale_reason: Option<StaleReason>,
}
impl Starting {
    pub fn message(&self) -> &'static str {
        "계획 재생 시작 중"
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum StartErrorKind {
    NoProject,
    NoDocument,
    AuthoringDocument,
    NoPlan,
    PlanUpdating,
    InvalidPlan,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartError {
    pub kind: StartErrorKind,
    pub message: &'static str,
    pub invalid: Option<InvalidStructure>,
}
impl StartError {
    pub(super) fn new(kind: StartErrorKind) -> Self {
        let message = match kind {
            StartErrorKind::NoProject => "사용 불가: 열린 프로젝트가 없습니다",
            StartErrorKind::NoDocument => "사용 불가: 보이는 문서가 없습니다",
            StartErrorKind::AuthoringDocument => {
                "사용 불가: 형식 문서의 계획 재생은 지원하지 않습니다"
            }
            StartErrorKind::NoPlan => "사용 불가: 아직 게시된 계획이 없습니다",
            StartErrorKind::PlanUpdating => {
                "사용 불가: 현재 문서와 명령 지식의 계획을 갱신 중입니다"
            }
            StartErrorKind::InvalidPlan => "사용 불가: 계획 구조 오류입니다",
        };
        Self {
            kind,
            message,
            invalid: None,
        }
    }
}
impl std::fmt::Display for StartError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.message)?;
        if let Some(invalid) = &self.invalid {
            write!(f, ": {}", invalid.message)?;
        }
        Ok(())
    }
}
impl std::error::Error for StartError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum InvalidKind {
    DuplicateRow,
    DuplicateSlot,
    SlotOrderMismatch,
    MissingRow,
    DuplicatePlacement,
    UnaccountedRow,
    InvalidActionOrder,
    EmptyUncertainty,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvalidStructure {
    pub kind: InvalidKind,
    pub message: &'static str,
    pub row: Option<RowId>,
    pub slot: Option<SlotKey>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BreakpointError {
    DocumentClosed,
    StaleStamp,
    RowAbsent,
}
impl BreakpointError {
    pub fn message(self) -> &'static str {
        match self {
            Self::DocumentClosed => "사용 불가: breakpoint 대상 문서가 닫혔습니다",
            Self::StaleStamp => "사용 불가: breakpoint 요청의 문서 기준이 낡음입니다",
            Self::RowAbsent => "사용 불가: 현재 문서에 없는 행입니다",
        }
    }
}

#[derive(Clone, Debug)]
pub struct BreakpointReset {
    pub previous_stamp: RevisionStamp,
    pub count: usize,
}
impl BreakpointReset {
    pub fn message(&self) -> &'static str {
        "다시 읽기로 편집 계보가 바뀌어 이전 breakpoint를 새 문서에 연결하지 않았습니다"
    }
}

/// Current stamp plus current-lineage IDs, also usable by future live model code.
#[derive(Debug)]
pub struct DocumentBreakpoints {
    pub stamp: RevisionStamp,
    pub reset: Option<BreakpointReset>,
    pub(super) values: hbs_debug::Breakpoints,
}
impl DocumentBreakpoints {
    pub fn rows(&self) -> &[RowId] {
        self.values.rows()
    }
}
