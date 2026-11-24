//! What the view reports and refuses, with the text a showing place uses (S2-CG plan 5.3,
//! items 5 and 7; `hbs_view_source.md` 4). The view draws none of it: the assembly keeps the
//! notices in its message item (plan 7.4 item 7) and shows the `Err` of a call it made.

use std::fmt;

use gpui::SharedString;
use hbs_script::FixRefusal;
use hbs_ui::editor::EditorError;
use hbs_workspace::AnalysisError;

use crate::strip::{NO_ANALYSIS, layer_reason_text, unknown_text};

/// The text of [`SourceNotice::TargetGone`]: a reveal named a place that is not in the text
/// the view shows (`hbs_view_source.md` 4).
pub const NOTICE_TARGET_GONE: &str = "가려는 자리가 글에 없습니다";

/// The text of [`SourceViewError::UnknownDocument`]: the documents service no longer holds
/// the view's document (`hbs_view_source.md` 4).
pub const ERROR_UNKNOWN_DOCUMENT: &str = "문서가 열려 있지 않습니다";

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
}

impl SourceViewError {
    pub fn text_in(&self, lang: hbs_ui::UiLanguage) -> String {
        match self {
            Self::UnknownDocument => lang.label("Document closed", ERROR_UNKNOWN_DOCUMENT).into(),
            Self::Editor(e) => e.message_in(lang),
        }
    }
}
impl fmt::Display for SourceViewError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownDocument => f.write_str(ERROR_UNKNOWN_DOCUMENT),
            Self::Editor(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for SourceViewError {}

/// A refusal or failure the view reports and does not show itself (plan 2.3, "notice"). Its
/// `Display` text is what the showing place writes.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourceNotice {
    Breakpoint(hbs_workspace::BreakpointError),
    /// The widget refused input that has no caller to answer (a key, the input method, the
    /// pointer, a paste) or the host refused a request (`EditorEvent::Rejected`). The text is
    /// the kit's.
    Rejected(EditorError),
    /// The widget could not draw its text (`EditorEvent::RenderFailed`). The text is the
    /// kit's, as given.
    RenderFailed(SharedString),
    /// A reveal named a line, a range or a test that is not in the text the view shows (a
    /// test: not in the current analysis of its text layer); the caret did not move.
    TargetGone,
    /// An explicit request for completion (`ShowCompletions`, its key or its command) got no
    /// list: why (`hbs_view_source.md` 9.5). A completion a typed character asked for stays
    /// silent (`ux.md` 4.8). Contract row c2.
    CompletionUnavailable(CompletionUnavailable),
    /// The quick fix of the finding under the caret was refused for a reason other than "no
    /// fix" (`FixState::Refused`): an internal mismatch, shown and never dropped (ER-4;
    /// `hbs_view_source.md` 9.6). Contract row c2.
    FixRefused(FixRefusal),
    /// A quick fix was asked for while the text layer of the analysis it belongs to is stale:
    /// nothing was applied (`ux.md` 4.8; `hbs_view_source.md` 9.6). Contract row c2.
    FixStale,
}

impl fmt::Display for SourceNotice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Breakpoint(reason) => write!(f, "중단점 · 쓸 수 없음({reason})"),
            Self::Rejected(error) => error.fmt(f),
            Self::RenderFailed(text) => f.write_str(text),
            Self::TargetGone => f.write_str(NOTICE_TARGET_GONE),
            // The form of `ux.md` 1 for a command that cannot run: `{항목}: 쓸 수 없음({이유})`.
            Self::CompletionUnavailable(why) => write!(f, "완성: 쓸 수 없음({why})"),
            Self::FixRefused(refusal) => {
                write!(f, "빠른 수정: 쓸 수 없음({})", fix_refusal_text(*refusal))
            }
            Self::FixStale => write!(f, "빠른 수정: 쓸 수 없음({FIX_STALE_REASON})"),
        }
    }
}

/// The reason of [`SourceNotice::FixStale`] [출발점].
const FIX_STALE_REASON: &str = "분석이 낡음";

/// The reason a fix was refused (`hbs_script.md` 24) [출발점].
fn fix_refusal_text(refusal: FixRefusal) -> &'static str {
    match refusal {
        FixRefusal::NoFix => "수정 없음",
        FixRefusal::NotOfThisDocument => "이 문서의 진단이 아님",
    }
}

/// Why an explicit request for completion got no list (`hbs_view_source.md` 9.5). Its
/// `Display` text is the reason in `완성: 쓸 수 없음({이유})`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CompletionUnavailable {
    /// The view was built without the analysis service (`SourceServices` without
    /// `with_analysis`): [`NO_ANALYSIS`].
    NoAnalysis,
    /// `Analysis::complete` refused the request: its error (`hbs_workspace.md` 27.33 item 1).
    Refused(AnalysisError),
}

impl fmt::Display for CompletionUnavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoAnalysis => f.write_str(NO_ANALYSIS),
            Self::Refused(AnalysisError::Unavailable(reason)) => {
                f.write_str(&layer_reason_text(reason))
            }
            Self::Refused(AnalysisError::StaleBase { .. }) => f.write_str(COMPLETION_STALE_BASE),
            Self::Refused(AnalysisError::UnknownDocument) => {
                f.write_str(COMPLETION_UNKNOWN_DOCUMENT)
            }
            // A refusal this version does not know (`AnalysisError` is `#[non_exhaustive]`).
            Self::Refused(other) => f.write_str(&unknown_text(other)),
        }
    }
}

/// The reason of `Refused(StaleBase)`: the text changed between the request and its answer
/// [출발점].
const COMPLETION_STALE_BASE: &str = "글이 바뀜";

/// The reason of `Refused(UnknownDocument)` [출발점].
const COMPLETION_UNKNOWN_DOCUMENT: &str = "문서가 열려 있지 않음";

/// What the view emits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceViewEvent {
    /// Something the user must see; nothing is swallowed (ER-4).
    Notice(SourceNotice),
}

impl SourceNotice {
    pub fn text(&self, lang: hbs_ui::UiLanguage) -> String {
        if lang == hbs_ui::UiLanguage::Korean {
            return self.to_string();
        }
        match self {
            Self::Breakpoint(reason) => format!(
                "Breakpoint · Unavailable ({})",
                reason.message_in(crate::model_language(lang))
            ),
            Self::Rejected(error) => error.message_in(lang),
            Self::RenderFailed(text) => text.to_string(),
            Self::TargetGone => "Navigation target missing from the document".into(),
            Self::CompletionUnavailable(why) => {
                let reason = match why {
                    CompletionUnavailable::NoAnalysis => "Analysis is not connected".into(),
                    CompletionUnavailable::Refused(AnalysisError::Unavailable(r)) => {
                        hbs_workspace::layer_reason_text_in(r, crate::model_language(lang))
                    }
                    CompletionUnavailable::Refused(AnalysisError::StaleBase { .. }) => {
                        "Text changed".into()
                    }
                    CompletionUnavailable::Refused(AnalysisError::UnknownDocument) => {
                        "Document is not open".into()
                    }
                    CompletionUnavailable::Refused(other) => {
                        format!("Value unknown to this version {other:?}")
                    }
                };
                format!("Completion: Unavailable ({reason})")
            }
            Self::FixRefused(reason) => format!(
                "Quick fix: Unavailable ({})",
                match reason {
                    FixRefusal::NoFix => "No fix",
                    FixRefusal::NotOfThisDocument => "Finding belongs to another document",
                }
            ),
            Self::FixStale => "Quick fix: Unavailable (stale analysis)".into(),
        }
    }
}
