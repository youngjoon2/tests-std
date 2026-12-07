//! Contract 58. Recorded evidence and the source links of a selected run.
use gpui::{Entity, SharedString};
use hbs_record::{EndState, IterInfo, RefusalStage};
use hbs_runs::{HistoryState, RecordedVerdict, Runs};
use hbs_schema::language::LocalizedText;
use hbs_schema::{Detail, StepRef, Verdict};
use hbs_text::{CompareError, LineId};
use hbs_ui::icons::Icon;
use hbs_workspace::{Documents, Navigator};
use std::{path::Path, sync::Arc};
pub const STAGE: &str = "시뮬레이션 실행";
pub const RECORD_INCOMPLETE: &str = "기록 미완";
pub const ATTACHMENT_MISMATCH: &str = "첨부가 기록과 맞지 않음";
#[derive(Clone)]
pub struct ResultsServices {
    runs: Entity<Runs>,
    documents: Entity<Documents>,
    navigator: Entity<Navigator>,
}
impl ResultsServices {
    pub fn new(
        runs: Entity<Runs>,
        documents: Entity<Documents>,
        navigator: Entity<Navigator>,
    ) -> Self {
        Self {
            runs,
            documents,
            navigator,
        }
    }
    pub fn runs(&self) -> Entity<Runs> {
        self.runs.clone()
    }
    pub fn documents(&self) -> Entity<Documents> {
        self.documents.clone()
    }
    pub fn navigator(&self) -> Entity<Navigator> {
        self.navigator.clone()
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkState {
    Searching,
    NotOpen,
    Same(LineId),
    Moved(LineId),
    Gone,
    Unavailable(Arc<str>),
    Limit(CompareError),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultRowRecord {
    pub stage: gpui::SharedString,
    pub step: StepRef,
    pub title: Arc<str>,
    pub verdict: Verdict,
    pub word: Arc<str>,
    pub icon: Icon,
    pub iterations: Arc<[IterInfo]>,
    pub evidence: Arc<[RecordedVerdict]>,
    pub link: LinkState,
    /// The name of the file that holds the line, from the record's inputs; `None` when the
    /// record does not settle it (FR-UXB-26).
    pub file: Option<Arc<str>>,
}
/// A cause row of the record: a node error or a call the guard refused, with the line it
/// happened on (FR-GAP-7). Enter on the row goes to that line, as on a result row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CauseRowRecord {
    pub step: StepRef,
    pub text: Arc<str>,
    pub file: Option<Arc<str>>,
    pub link: LinkState,
}
/// A selected test a person's stop left unrun (record version 2, judgment D-1): `미평가(정지)`
/// with its title, at its `test` line. Enter on the row goes to that line, as on a result row.
/// It has no verdict of the record's: it was never entered (`RunResult::not_run`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnrunRowRecord {
    pub step: StepRef,
    pub title: Arc<str>,
    pub reason: hbs_record::NotRunReason,
    /// The words of the row's verdict place, `미평가(정지)` in the view's language.
    pub word: Arc<str>,
    pub file: Option<Arc<str>>,
    pub link: LinkState,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelRecord {
    pub number: u64,
    pub source: hbs_schema::Source,
    pub role: Arc<str>,
    pub channel: Arc<str>,
    pub state: EndState,
    pub reason: Option<Detail>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShownRecord {
    pub source: Option<&'static str>,
    pub stage: gpui::SharedString,
    pub folder: Arc<Path>,
    pub rows: Arc<[ResultRowRecord]>,
    /// The node errors and refused calls, in record order (FR-GAP-7).
    pub causes: Arc<[CauseRowRecord]>,
    /// The selected tests a person's stop left unrun, in record order (judgment D-1).
    pub unrun: Arc<[UnrunRowRecord]>,
    pub channels: Arc<[ChannelRecord]>,
    pub refusal: Option<RefusalStage>,
    pub notices: Arc<[Arc<str>]>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultsFrame {
    pub position: Option<hbs_runs::debug::RecordedPoint>,
    /// What the record walk's position line says of `position` (the record line, its time and
    /// frames, and at a `let` line what the value came from, FX-UI2e); `None` without a walk.
    pub position_words: Option<SharedString>,
    pub history_rows: Arc<[hbs_ui::tree::TreeRowFrame]>,
    pub detail_rows: Arc<[hbs_ui::tree::TreeRowFrame]>,
    pub visible_rows: Arc<[hbs_ui::tree::TreeRowFrame]>,
    pub history: Option<HistoryState>,
    pub shown: Option<Arc<ShownRecord>>,
    pub rows_built: Option<usize>,
    pub message: Option<SharedString>,
    /// Only the failures of the record are shown (FX-RES, [`RecordAction::FailuresOnly`]).
    pub failures_only: bool,
    /// The run folders of the history rows a person marked (FX-RES), in history order.
    pub marked: Arc<[Arc<Path>]>,
    /// The line that counts the marked records and their size; `None` without marks.
    pub marks: Option<SharedString>,
    /// The record walk is open (contract change UXR-C4, package UXR-W3K, `ux.md` 7.2): the debug
    /// keys walk it wherever the focus is, until it closes.
    pub walking: bool,
}
/// Where the open record walk stands, for the host that shows its line in the source (package
/// UXR-W3K, `ux.md` 7.2 「따라온다」): [`ResultsView::walk_target`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalkTarget {
    /// The number of the walk's moves so far: a target of another number is of another place,
    /// and the words the host gives back for it ([`ResultsView::set_walk_link`]) name it.
    pub moves: u64,
    /// The record's line of the place: its file, the bytes the run read and the line's number;
    /// why the line cannot be compared with a document (`쓸 수 없음`'s reason); `None` at a place
    /// that is no line of a file (the record's start or end).
    pub line: Option<Result<WalkLine, LocalizedText>>,
}
/// A line of a record as the run read it: the file's path, the file's bytes the record holds
/// and the 1-based line number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalkLine {
    pub path: Arc<Path>,
    pub recorded: Arc<hbs_text::TextDocument>,
    pub line: u32,
}
/// Why the view could not do something. The reason of `Unavailable` is in both languages
/// (review I9): the view keeps the value and words it in the window's language of the moment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResultsViewError {
    Unavailable(LocalizedText),
    Run(hbs_runs::RunError),
    Record(hbs_runs::ResultsError),
}
/// A size in bytes in `lang` (`ux.md` 13.2): `{n}바이트`, `{n} bytes`, `1 byte`.
pub(crate) fn bytes_text(lang: hbs_ui::UiLanguage, n: u64) -> String {
    hbs_schema::byte_size(model_language(lang), n)
}
/// The language of the models' words for the view's language.
pub(crate) fn model_language(lang: hbs_ui::UiLanguage) -> hbs_workspace::Language {
    lang.select(
        hbs_workspace::Language::English,
        hbs_workspace::Language::Korean,
    )
}
/// A text in both languages, `make` in each (review I9): kept as a pair and shown in the
/// window's language of the moment.
pub(crate) fn said(make: impl Fn(hbs_ui::UiLanguage) -> String) -> LocalizedText {
    LocalizedText::render(|language| {
        make(match language {
            hbs_schema::language::Language::English => hbs_ui::UiLanguage::English,
            hbs_schema::language::Language::Korean => hbs_ui::UiLanguage::Korean,
        })
    })
}
impl ResultsViewError {
    /// `Unavailable` with a reason of the kit's words.
    pub(crate) fn unavailable(english: &str, korean: &str) -> Self {
        Self::Unavailable(LocalizedText {
            english: english.to_owned(),
            korean: korean.to_owned(),
        })
    }
    pub fn text_in(&self, lang: hbs_ui::UiLanguage) -> String {
        let model = model_language(lang);
        match self {
            Self::Unavailable(reason) => {
                hbs_schema::language::unavailable(model, reason.text(model))
            }
            Self::Run(e) => e.message_in(model),
            Self::Record(e) => e.message_in(model),
        }
    }
}
/// What the view tells the assembly.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResultsEvent {
    /// A warning in both languages (review I9): the notice follows the window's language.
    Notice(LocalizedText),
}
/// Whether a system path window would leave the make-safe key without effect now, as the host
/// knows it (a bench is connected): the view then asks first, as the host does before its own
/// path windows (FX-RES; `hbstudio.md`). The host gives it ([`ResultsView::set_path_guard`]).
pub type PathGuard = std::rc::Rc<dyn Fn(&gpui::App) -> bool>;
/// What the results view does from its buttons, for the palette's commands (FR-GAP-17): delete
/// the selected record, and the record walk's [계속], Step Over, Step In, Step Out, [기록 끝으로]
/// and [원본 줄]. [`ResultsView::action_reason`] says why one cannot run now, the same reason its
/// button is drawn off with; [`ResultsView::perform`] does what the button does.
///
/// FX-RES (judgment 97) adds the walk's [처음으로] (`Start`) and [한 걸음 뒤로] (`StepBack`),
/// [실패만 보기] (`FailuresOnly`, on and off), [이전 실패] and [다음 실패], and the export of the
/// selected record as JUnit XML or CSV. `Remove` deletes the marked history records when rows
/// are marked, else the selected record. FX-MEAS2 adds the export of the selected record's line
/// report, the line CSV of `hbs export --format csv-lines` (`ExportLines`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordAction {
    Remove,
    Continue,
    StepOver,
    StepIn,
    StepOut,
    End,
    SourceLine,
    Start,
    StepBack,
    FailuresOnly,
    PreviousFailure,
    NextFailure,
    ExportJunit,
    ExportCsv,
    ExportLines,
}
impl RecordAction {
    pub const ALL: [Self; 15] = [
        Self::Remove,
        Self::Continue,
        Self::StepOver,
        Self::StepIn,
        Self::StepOut,
        Self::End,
        Self::SourceLine,
        Self::Start,
        Self::StepBack,
        Self::FailuresOnly,
        Self::PreviousFailure,
        Self::NextFailure,
        Self::ExportJunit,
        Self::ExportCsv,
        Self::ExportLines,
    ];
}
/// A question the view asks in the host's overlay, answered with
/// [`ResultsView::removal_answer`]: the deletion of the selected record or of the marked
/// records, and for an export the system path window's warning and the replacement of a file
/// already at the chosen path (FX-RES).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemovalPrompt {
    pub id: SharedString,
    pub spec: hbs_ui::modal::ModalSpec,
}
mod record;
mod view;
mod words;
/// The words this view shows of a record, for an AI operation that answers what the view shows
/// (package AIC-F fix round 2, H1): each test's evidence rows and a channel's end state.
pub use record::{test_page_evidence, tests_evidence_in};
pub use view::{ResultsView, create_results};
pub use words::end as end_state_text_in;

#[cfg(test)]
mod dimension_literals {
    /// Catches a spacing or height this crate writes itself instead of the kit's named steps
    /// (package UXR-VIS): restoring one `scaled_px(10.)` or `px(2.)` in its sources fails it.
    /// The exceptions are named widths, heights of lists and dialogs and mark geometry, none of
    /// them a spacing or a row height.
    #[test]
    fn the_results_writes_no_spacing_or_height_of_its_own() {
        let checked = hbs_ui::source_check::check_crate(
            env!("CARGO_MANIFEST_DIR"),
            &[
                // the history column's width
                "HISTORY_WIDTH",
            ],
        );
        assert!(checked.as_ref().is_ok_and(Vec::is_empty), "{checked:?}");
    }
}
