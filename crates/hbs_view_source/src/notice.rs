//! What the view reports and refuses, with the text a showing place uses (S2-CG plan 5.3,
//! items 5 and 7; `hbs_view_source.md` 4). The view draws none of it: the assembly keeps the
//! notices in its message item (plan 7.4 item 7) and shows the `Err` of a call it made.

use gpui::SharedString;
use hbs_script::FixRefusal;
use hbs_ui::editor::EditorError;
use hbs_workspace::AnalysisError;

use crate::strip::{NO_ANALYSIS, unknown_text_in};

/// The text of [`SourceNotice::TargetGone`]: a reveal named a place that is not in the text
/// the view shows (`hbs_view_source.md` 4). The Korean half; the English one is
/// `Navigation target missing from the document`.
pub const NOTICE_TARGET_GONE: &str = "가려는 자리가 글에 없음";

/// The text of [`SourceViewError::UnknownDocument`]: the documents service no longer holds
/// the view's document (`hbs_view_source.md` 4). The Korean half; the English one is
/// `Document is not open` (the declared `StatusWord::DocumentIsNotOpen`).
pub const ERROR_UNKNOWN_DOCUMENT: &str = "문서가 열려 있지 않음";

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
            Self::UnknownDocument => lang
                .label("Document is not open", ERROR_UNKNOWN_DOCUMENT)
                .into(),
            Self::Editor(e) => e.message_in(lang),
        }
    }
}

/// A refusal or failure the view reports and does not show itself (plan 2.3, "notice"). Its
/// text in either language ([`SourceNotice::text`]) is what the showing place writes; its
/// `Display` text is the Korean one.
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
    /// A reveal of a line of the 「찾기」 panel went to that line and its text is not the one
    /// found (package UXR-NAV, `ux.md` 4.9: `찾은 뒤에 바뀐 줄`).
    LineChanged,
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
    /// The documents service refused an edit, a move, an undo or a redo for a reason the user
    /// can act on: a DUT profile or bench file is read-only while the bench is armed
    /// (`SafetyLocked`). Nothing changed (FR-UXA-2).
    EditRefused(hbs_workspace::EditFailure),
    /// An explicit request for completion was answered with no candidate: the key did work
    /// (FR-UXA-52).
    NoCompletions,
    /// `이 줄 다시 변환` / `Convert this line again` (ADR 0056, package CSVD-G) changed nothing:
    /// why. The text was left as it is.
    ConvertAgain(ConvertAgainFailure),
}

/// Why converting an `unconverted` line again changed nothing (ADR 0056 decision 9, package
/// CSVD-G).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConvertAgainFailure {
    /// The conversion refused: the slot's rows that still do not convert, each with its reason
    /// and its original, or a line that is no `unconverted` row line (a `hold` line, another
    /// line).
    Refused(hbs_workspace::ReconvertRefusal),
    /// The view was built without the analysis service.
    NoAnalysis,
    /// The analysis service could not convert: the document is no open test file, or no
    /// registry can be used (`Analysis::reconvert`).
    Analysis(AnalysisError),
    /// The documents service refused the conversion's patches: the text changed while it was
    /// converted (`StaleBase`), or another refusal.
    Edit(hbs_workspace::EditFailure),
}

impl ConvertAgainFailure {
    /// The failure in `lang`: the refusals of the conversion as `hbs_plan` words them, one per
    /// line, or `쓸 수 없음(<이유>)`.
    pub fn text_in(&self, lang: hbs_ui::UiLanguage) -> String {
        let model = crate::model_language(lang);
        let unavailable = |reason: &str| hbs_schema::language::unavailable(model, reason);
        match self {
            Self::Refused(refusal) => hbs_workspace::reconvert_refusal_text(refusal, model),
            // The reasons a completion request gives for the same causes.
            Self::NoAnalysis => unavailable(&CompletionUnavailable::NoAnalysis.reason_in(lang)),
            Self::Analysis(error) => {
                unavailable(&CompletionUnavailable::Refused(error.clone()).reason_in(lang))
            }
            Self::Edit(failure) => unavailable(hbs_workspace::edit_failure_text_in(failure, model)),
        }
    }
}

/// The reason of [`SourceNotice::FixStale`] [출발점].
const FIX_STALE_REASON: hbs_ui::UiPhrase = hbs_ui::UiPhrase::new("stale analysis", "분석이 낡음");

/// The reason a fix was refused (`hbs_script.md` 24) [출발점].
fn fix_refusal_text(lang: hbs_ui::UiLanguage, refusal: FixRefusal) -> &'static str {
    match refusal {
        FixRefusal::NoFix => lang.label("no fix", "수정 없음"),
        FixRefusal::NotOfThisDocument => lang.label(
            "finding belongs to another document",
            "이 문서의 진단이 아님",
        ),
    }
}

/// Why an explicit request for completion got no list (`hbs_view_source.md` 9.5). Its
/// reason in either language ([`CompletionUnavailable::reason_in`]) is the reason in
/// `완성: 쓸 수 없음({이유})`; its `Display` text is the Korean one.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CompletionUnavailable {
    /// The view was built without the analysis service (`SourceServices` without
    /// `with_analysis`): [`NO_ANALYSIS`].
    NoAnalysis,
    /// `Analysis::complete` refused the request: its error (`hbs_workspace.md` 27.33 item 1).
    Refused(AnalysisError),
    /// The answer had no candidates because two supplied command files declare one group
    /// (`CompletionList::problem`, FR-UXA-28).
    Ambiguous(hbs_workspace::ReachError),
}

impl CompletionUnavailable {
    /// The reason in `lang`.
    pub fn reason_in(&self, lang: hbs_ui::UiLanguage) -> String {
        match self {
            Self::NoAnalysis => lang.label("analysis is not connected", NO_ANALYSIS).into(),
            Self::Refused(AnalysisError::Unavailable(reason)) => {
                hbs_workspace::layer_reason_with_cause_in(reason, crate::model_language(lang))
            }
            Self::Refused(AnalysisError::StaleBase { .. }) => {
                lang.label("text changed", COMPLETION_STALE_BASE).into()
            }
            // The fixed word of `ux.md` 3 (the axis of the record's line), from its declared
            // pair.
            Self::Refused(AnalysisError::UnknownDocument) => {
                hbs_schema::language::StatusWord::DocumentIsNotOpen
                    .text(crate::model_language(lang))
                    .into()
            }
            // A refusal this version does not know (`AnalysisError` is `#[non_exhaustive]`).
            Self::Refused(other) => unknown_text_in(lang, other),
            Self::Ambiguous(error) => {
                hbs_workspace::reach_error_text_in(error, crate::model_language(lang))
            }
        }
    }
}

/// The reason of `Refused(StaleBase)`: the text changed between the request and its answer
/// [출발점].
const COMPLETION_STALE_BASE: &str = "글이 바뀜";

/// What the view emits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceViewEvent {
    /// Something the user must see; nothing is swallowed (ER-4).
    Notice(SourceNotice),
}

impl SourceNotice {
    /// The text a showing place writes, in `lang`. A command that cannot run has the form of
    /// `ux.md` 1, `{item}: 쓸 수 없음({reason})`, with the fixed word from its declared pair.
    pub fn text(&self, lang: hbs_ui::UiLanguage) -> String {
        let unavailable =
            |reason: &str| hbs_schema::language::unavailable(crate::model_language(lang), reason);
        match self {
            Self::Breakpoint(reason) => hbs_ui::ui_format!(
                lang,
                "Breakpoint · {}",
                "중단점 · {}",
                unavailable(&reason.message_in(crate::model_language(lang)))
            ),
            Self::Rejected(error) => error.message_in(lang),
            Self::RenderFailed(text) => text.to_string(),
            Self::TargetGone => lang
                .label(
                    "Navigation target missing from the document",
                    NOTICE_TARGET_GONE,
                )
                .into(),
            Self::LineChanged => lang
                .label("Line changed since the search", "찾은 뒤에 바뀐 줄")
                .into(),
            Self::CompletionUnavailable(why) => hbs_ui::ui_format!(
                lang,
                "Completion: {}",
                "완성: {}",
                unavailable(&why.reason_in(lang))
            ),
            Self::FixRefused(refusal) => hbs_ui::ui_format!(
                lang,
                "Quick fix: {}",
                "빠른 수정: {}",
                unavailable(fix_refusal_text(lang, *refusal))
            ),
            Self::FixStale => hbs_ui::ui_format!(
                lang,
                "Quick fix: {}",
                "빠른 수정: {}",
                unavailable(FIX_STALE_REASON.text(lang))
            ),
            Self::NoCompletions => lang
                .label("Completion: No candidates", "완성: 후보 없음")
                .into(),
            Self::ConvertAgain(failure) => format!(
                "{}: {}",
                crate::tables::quick_fix_title_in(lang, "unconverted-line"),
                failure.text_in(lang)
            ),
            Self::EditRefused(failure) => hbs_ui::ui_format!(
                lang,
                "Edit: {}",
                "편집: {}",
                unavailable(hbs_workspace::edit_failure_text_in(
                    failure,
                    crate::model_language(lang)
                ))
            ),
        }
    }
}
