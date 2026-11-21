//! The outline panel (contract 28 view share, row c2; S2-CG plan 5.3 item 11, OD-7;
//! `hbs_view_source.md` 9.7): the outline of the document the shared selection names, as a
//! kit tree. A second view of this crate (one crate, two views: the written exception of
//! OD-7 (a)); like the source view it registers nothing.
//!
//! Row c2 wrote the surface, the strings and the rows of an outline ([`outline_rows`], real).
//! The panel itself is the stage stub of plan G-1: it draws the stub's text and its frame says
//! [`OutlineState::NotInThisStage`]; package S2-G9 writes its body and removes the variant.

use std::sync::Arc;

use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, SharedString, Window, div,
    prelude::*,
};
use hbs_text::LineId;
use hbs_ui::tree::TreeFrame;
use hbs_ui::{UiAppearance, focus_handle};
use hbs_workspace::{DocumentId, OutlineEntry, OutlineKind};

use crate::SourceServices;
use crate::notice::STAGE_STUB;
use crate::strip::unknown_text;

/// The panel's title in the left region (`ux.md` 1; plan OD-7).
pub const OUTLINE_TITLE: &str = "개요";

/// The panel's line when the document's analysis has no outline or an empty one.
pub const OUTLINE_EMPTY: &str = "개요 없음";

/// The panel's line when the shared selection names no document.
pub const OUTLINE_NO_DOCUMENT: &str = "열린 문서 없음";

/// The panel's line while the named document has no published analysis yet (`ux.md` 3: the
/// answer has not come; never "개요 없음").
pub const OUTLINE_PENDING: &str = "찾는 중";

/// The panel's label while the outline it shows was made from an older revision (`ux.md` 3,
/// the axis 신선도).
pub const OUTLINE_STALE: &str = "낡음";

/// The panel's line when it was built without the analysis service: `쓸 수 없음(분석이
/// 이어지지 않음)` (`hbs_view_source.md` 9.7) [출발점].
pub const OUTLINE_NO_ANALYSIS: &str = "쓸 수 없음(분석이 이어지지 않음)";

/// Which of its states the panel shows (`hbs_view_source.md` 9.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OutlineState {
    /// Built without the analysis service: [`OUTLINE_NO_ANALYSIS`].
    NoAnalysis,
    /// The shared selection names no document: [`OUTLINE_NO_DOCUMENT`].
    NoDocument,
    /// The named document has no published analysis yet: [`OUTLINE_PENDING`].
    Pending,
    /// Its analysis has no outline entry: [`OUTLINE_EMPTY`].
    Empty,
    /// The rows of its analysis' outline.
    Rows,
    /// The stage stub of plan G-1 (contract row c2): the panel has no body yet. Package S2-G9
    /// removes this variant.
    NotInThisStage,
}

/// One row of the outline: an entry of the analysis' outline as the tree shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutlineRow {
    /// The entry's index in `DocumentAnalysis::outline`.
    pub entry: usize,
    /// How many entries hold this one (`OutlineEntry::depth`).
    pub depth: u32,
    /// What the row shows ([`outline_rows`]).
    pub label: SharedString,
    pub kind: OutlineKind,
    /// The entry's line, the target of `Navigator::go_to(Line(id))`.
    pub line: LineId,
}

/// The rows of `outline`, one per entry in its order (`hbs_view_source.md` 9.7). The label is
/// the entry's title when it has one (a test's, a titled step's, a group's name, a table's key
/// path), else the keyword of its line as contract 22 spells it (`setup`, `teardown`, an
/// untitled `step`). An entry of a kind this version does not know is labelled
/// `이 버전이 모르는 값 {Debug}`.
pub fn outline_rows(outline: &[OutlineEntry]) -> Vec<OutlineRow> {
    outline
        .iter()
        .enumerate()
        .map(|(entry, item)| OutlineRow {
            entry,
            depth: item.depth,
            label: row_label(item),
            kind: item.kind,
            line: item.line,
        })
        .collect()
}

/// The label of one entry.
fn row_label(item: &OutlineEntry) -> SharedString {
    use hbs_script::Keyword;
    if let Some(title) = &item.title {
        return title.to_string().into();
    }
    let keyword = match item.kind {
        OutlineKind::Script(hbs_script::OutlineKind::Test) => Keyword::Test,
        OutlineKind::Script(hbs_script::OutlineKind::Step) => Keyword::Step,
        OutlineKind::Script(hbs_script::OutlineKind::Setup) => Keyword::Setup,
        OutlineKind::Script(hbs_script::OutlineKind::Teardown) => Keyword::Teardown,
        OutlineKind::Script(hbs_script::OutlineKind::Group) => Keyword::Group,
        // Contract 27 gives every table its key path (`hbs_workspace.md` 27.32 item 2); a
        // table without one is not a value this version knows.
        OutlineKind::Table => return unknown_text(&item.kind).into(),
    };
    keyword.as_str().into()
}

/// What the panel holds and what its tree last painted. A record of submitted values, not a
/// reading of the screen (`hbs_ui.md` 46.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutlineFrame {
    pub state: OutlineState,
    /// The document the shared selection named when the panel last changed; `None` when it
    /// names none (or the panel has no body yet).
    pub document: Option<DocumentId>,
    /// The panel's line above the tree: one of the `OUTLINE_*` lines; `None` with rows.
    pub message: Option<SharedString>,
    /// Whether the panel shows [`OUTLINE_STALE`]: the rows were made from an analysis whose
    /// text layer is stale.
    pub stale: bool,
    /// The rows of the tree's current source.
    pub rows: Arc<[OutlineRow]>,
    /// The row that holds the caret of the document's view, when one does.
    pub caret_row: Option<usize>,
    /// The kit tree's record of its last paint, when the panel's last paint drew the tree.
    pub tree: Option<TreeFrame>,
}

/// What the panel reports for its owner to show as a notice. Activation goes to the
/// navigator, not here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OutlineEvent {
    /// The kit tree refused the panel's rows or could not draw them: the kit's text.
    Refused(SharedString),
}

/// The outline panel. `Render`, `Focusable`, `EventEmitter<OutlineEvent>`.
pub struct OutlineView {
    // The body of package S2-G9 follows the shared selection and the analysis through them.
    _services: SourceServices,
    _appearance: Entity<UiAppearance>,
    focus: FocusHandle,
}

impl EventEmitter<OutlineEvent> for OutlineView {}

impl Focusable for OutlineView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for OutlineView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // The stage stub's text (plan G-1); package S2-G9 draws the tree.
        div().size_full().child(SharedString::from(STAGE_STUB))
    }
}

impl OutlineView {
    /// The panel over `services`; its tree takes `tab_index`. Does not fail (plan G-7). With
    /// services without the analysis service it shows [`OUTLINE_NO_ANALYSIS`]
    /// (`hbs_view_source.md` 9.7).
    ///
    /// The stage stub (contract row c2): it holds what it was given and follows nothing yet.
    pub fn new(
        services: SourceServices,
        appearance: Entity<UiAppearance>,
        tab_index: isize,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        OutlineView {
            _services: services,
            _appearance: appearance,
            focus: focus_handle(tab_index, cx),
        }
    }

    /// The record of the panel's state and its last paint.
    ///
    /// The stage stub (contract row c2): [`OutlineState::NotInThisStage`] with the stub's text,
    /// no document and no rows.
    pub fn frame(&self, _: &App) -> OutlineFrame {
        OutlineFrame {
            state: OutlineState::NotInThisStage,
            document: None,
            message: Some(STAGE_STUB.into()),
            stale: false,
            rows: Arc::from([]),
            caret_row: None,
            tree: None,
        }
    }
}
