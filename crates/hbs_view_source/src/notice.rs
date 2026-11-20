//! What the view reports and refuses, with the text a showing place uses (S2-CG plan 5.3,
//! items 5 and 7; `hbs_view_source.md` 4). The view draws none of it: the assembly keeps the
//! notices in its message item (plan 7.4 item 7) and shows the `Err` of a call it made.

use std::fmt;

use gpui::SharedString;
use hbs_ui::editor::EditorError;

/// The text of [`SourceNotice::TargetGone`]: a reveal named a place that is not in the text
/// the view shows (`hbs_view_source.md` 4).
pub const NOTICE_TARGET_GONE: &str = "가려는 자리가 글에 없습니다";

/// The text of [`SourceViewError::UnknownDocument`]: the documents service no longer holds
/// the view's document (`hbs_view_source.md` 4).
pub const ERROR_UNKNOWN_DOCUMENT: &str = "문서가 열려 있지 않습니다";

/// The text of the stage stubs (plan G-1). Not a fixed string of the contract: the stubs
/// leave with the packages that write the bodies (S2-CG decisions 9).
const STAGE_STUB: &str = "이 단계에 없음";

/// Why a call of the view did nothing. A call that returns one changed nothing and emitted
/// nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourceViewError {
    /// The documents service does not hold the view's document (it was closed, or it was not
    /// open when the view was built).
    UnknownDocument,
    /// The widget refused the call; the kit's error says why (`hbs_ui.md` 46.3, 28.8).
    Editor(EditorError),
    /// A request part 1 cannot answer: `perform(ShowCompletions)` (the stage stub, plan G-1;
    /// package S2-G9 removes it).
    NotInThisStage,
}

impl fmt::Display for SourceViewError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownDocument => f.write_str(ERROR_UNKNOWN_DOCUMENT),
            Self::Editor(error) => error.fmt(f),
            Self::NotInThisStage => f.write_str(STAGE_STUB),
        }
    }
}

impl std::error::Error for SourceViewError {}

/// A refusal or failure the view reports and does not show itself (plan 2.3, "notice"). Its
/// `Display` text is what the showing place writes.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourceNotice {
    /// The widget refused input that has no caller to answer (a key, the input method, the
    /// pointer, a paste) or the host refused a request (`EditorEvent::Rejected`). The text is
    /// the kit's.
    Rejected(EditorError),
    /// The widget could not draw its text (`EditorEvent::RenderFailed`). The text is the
    /// kit's, as given.
    RenderFailed(SharedString),
    /// A reveal named a line or range that is not in the text the view shows; the caret did
    /// not move.
    TargetGone,
    /// A request part 1 cannot answer: a reveal of a test, or an explicit request for
    /// completion (the stage stub, plan G-1; package S2-G9 removes it).
    NotInThisStage,
}

impl fmt::Display for SourceNotice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rejected(error) => error.fmt(f),
            Self::RenderFailed(text) => f.write_str(text),
            Self::TargetGone => f.write_str(NOTICE_TARGET_GONE),
            Self::NotInThisStage => f.write_str(STAGE_STUB),
        }
    }
}

/// What the view emits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceViewEvent {
    /// Something the user must see; nothing is swallowed (ER-4).
    Notice(SourceNotice),
}
