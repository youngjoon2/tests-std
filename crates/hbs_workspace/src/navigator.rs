//! The selection that panels share and "go to position" (contract 27; S2-CG plan 4.2 "shared
//! selection and navigation", 4.3 items 25 to 27). One place in the model layer
//! (`architecture/overview.md`); views never reference each other.

use std::path::Path;
use std::sync::Arc;

use gpui::{Context, EventEmitter};
use hbs_text::{ByteRange, LineId, Revision};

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

/// The shared selection and navigation requests, as a gpui entity.
pub struct Navigator {
    /// The raw value of the next tag; tags are never handed out twice.
    next_tag: u32,
    selection: Option<Arc<SelectionSnapshot>>,
}

impl EventEmitter<NavigatorEvent> for Navigator {}

impl Navigator {
    /// No selection, no tag handed out.
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Navigator {
            next_tag: 0,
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

    /// Emits `Requested` with `request`. The navigator opens nothing itself.
    pub fn go_to(&mut self, request: NavRequest, cx: &mut Context<Self>) {
        cx.emit(NavigatorEvent::Requested(request));
    }
}
