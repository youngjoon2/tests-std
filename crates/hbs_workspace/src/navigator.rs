//! The selection that panels share and "go to position" (contract 27; S2-CG plan 4.2 "shared
//! selection and navigation", 4.3 items 25 to 27). One place in the model layer
//! (`architecture/overview.md`); views never reference each other.

use std::path::Path;
use std::sync::Arc;

use gpui::{Context, EventEmitter};
use hbs_schema::language::LocalizedText;
use hbs_text::{ByteRange, LineId, Revision, TextDocument};

use crate::{DocumentId, TestKey};

/// Which view instance set a selection. Issued by `Navigator::new_tag`, one per view
/// instance; never chosen by a view.
///
/// ```compile_fail
/// let tag = hbs_workspace::ViewTag(1);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ViewTag(u32);

/// The one selection of the workspace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectionSnapshot {
    pub document: DocumentId,
    /// The selected line, stable across edits (I2).
    pub line: LineId,
    /// A byte range measured in `revision`, when the selection is more than a line.
    pub range: Option<ByteRange>,
    /// The revision the selection was measured in. A consumer whose text is newer uses only
    /// `line`.
    pub revision: Revision,
    /// The view that set it; that view ignores the event it caused.
    pub by: ViewTag,
}

/// Where in a document to go.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NavTarget {
    /// The document's first position.
    Start,
    Line(LineId),
    /// A byte range measured in `revision` (`None`: in the current text).
    Range {
        range: ByteRange,
        revision: Option<Revision>,
    },
    /// A test by the name design 6.7 gives it; resolved by the view against a current
    /// analysis.
    Test(TestKey),
    /// A line from 1 and a column from 1 in Unicode scalars (package UXR-NAV: 「줄로 가기」,
    /// `이름:줄`, a line of the 「찾기」 panel, a place of the location history). A place the text
    /// does not have is gone; nothing is cut to a nearer one. With `expect`, the line's text
    /// was that when the place was found: a line that differs now is still gone to and said
    /// (`ux.md` 4.9: `찾은 뒤에 바뀐 줄`).
    Position {
        line: u32,
        column: Option<u32>,
        expect: Option<Arc<str>>,
    },
}

/// A request to open or activate the document at `path` and reveal `target`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavRequest {
    pub path: Arc<Path>,
    pub target: NavTarget,
}

/// What the navigator reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NavigatorEvent {
    /// `select` was called; this is the new selection.
    SelectionChanged(Arc<SelectionSnapshot>),
    /// `go_to` was called; the assembly opens the document and asks its view to reveal.
    Requested(NavRequest),
}

/// The number of one request to reveal a line from a recorded input.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub struct NavRequestId(u64);

/// A recorded line must be resolved against the document that Documents actually opened.
#[derive(Clone, Debug)]
pub enum NavLineEvent {
    Requested {
        number: NavRequestId,
        path: Arc<Path>,
        recorded: Arc<TextDocument>,
        /// Physical line of the recorded document, starting at one.
        line: u32,
    },
    Answered {
        number: NavRequestId,
        /// The line reached, or why it was not, in both languages: the panel that asked keeps
        /// the pair and shows the half of the window's language of the moment (review I9).
        result: Result<(DocumentId, LineId), LocalizedText>,
    },
}

/// The shared selection and navigation requests, as a gpui entity.
pub struct Navigator {
    /// The raw value of the next tag; tags are never handed out twice.
    next_tag: u32,
    next_line_request: u64,
    selection: Option<Arc<SelectionSnapshot>>,
}

impl EventEmitter<NavigatorEvent> for Navigator {}
impl EventEmitter<NavLineEvent> for Navigator {}

impl Navigator {
    /// No selection, no tag handed out.
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Navigator {
            next_tag: 0,
            next_line_request: 0,
            selection: None,
        }
    }

    /// A tag no earlier call of this navigator returned.
    pub fn new_tag(&mut self) -> ViewTag {
        let tag = ViewTag(self.next_tag);
        self.next_tag += 1;
        tag
    }

    /// The current selection; `None` before the first `select`.
    pub fn selection(&self) -> Option<Arc<SelectionSnapshot>> {
        self.selection.clone()
    }

    /// Makes `selection` the shared selection and emits `SelectionChanged` with it, also when
    /// it equals the one held.
    pub fn select(&mut self, selection: SelectionSnapshot, cx: &mut Context<Self>) {
        let selection = Arc::new(selection);
        self.selection = Some(Arc::clone(&selection));
        cx.emit(NavigatorEvent::SelectionChanged(selection));
    }

    /// Ask the assembly to open this file and reveal the corresponding recorded line.
    pub fn request_line(
        &mut self,
        path: Arc<Path>,
        recorded: Arc<TextDocument>,
        line: u32,
        cx: &mut Context<Self>,
    ) -> NavRequestId {
        let number = NavRequestId(self.next_line_request);
        self.next_line_request += 1;
        cx.emit(NavLineEvent::Requested {
            number,
            path,
            recorded,
            line,
        });
        number
    }

    /// Complete the same request after opening and resolving the line, or report its cause.
    pub fn answer_line(
        &mut self,
        number: NavRequestId,
        result: Result<(DocumentId, LineId), LocalizedText>,
        cx: &mut Context<Self>,
    ) {
        cx.emit(NavLineEvent::Answered { number, result });
    }

    /// Emits `Requested` with `request`. The navigator opens nothing itself.
    pub fn go_to(&mut self, request: NavRequest, cx: &mut Context<Self>) {
        cx.emit(NavigatorEvent::Requested(request));
    }
}
