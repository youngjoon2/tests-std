//! The diagnostics strip of the source view and its words (contract 28 view share, row c2;
//! S2-CG plan 5.3 item 8; `ux.md` 3 and 4.8; `hbs_view_source.md` 9.4, 9.9): which items the
//! strip shows for an analysis, in which order, with which text. Real and pure: no gpui call.
//!
//! Every text here is a message, not a state label (`ux.md` 3: the literal text of the
//! stage-2 source view's messages is the contract document's). The state words in them are
//! the fixed words of `ux.md` 3: `찾는 중`, `쓸 수 없음(이유)`, `낡음`, the axis "진단", the
//! pack states. A value this version does not know is `이 버전이 모르는 값 {철자}` (FB-2).

use std::fmt::Debug;
use std::path::Path;
use std::sync::Arc;

use gpui::SharedString;
use hbs_catalog::PackState;
use hbs_schema::Severity;
use hbs_workspace::{
    CHECK_LAYERS, CheckLayer, DocumentAnalysis, Freshness, ItemPack, LayerReason, LayerState,
    PackNote,
};

use crate::tables::SEVERITY_LABELS;

/// The strip while the document has no published analysis yet (`ux.md` 3: the answer has not
/// come). Never "no problems".
pub const STRIP_PENDING: &str = "찾는 중";

/// Why a view or a panel built without the analysis service shows no language help
/// (`SourceServices` without `with_analysis`) [출발점].
pub const NO_ANALYSIS: &str = "분석이 이어지지 않음";

/// The fixed phrase of a value this version does not know (`ux.md` 3, FB-2). It is followed by
/// one space and the value's spelling (its `Debug` text for a variant of another crate's
/// `#[non_exhaustive]` enumeration), without a colon.
pub const UNKNOWN_VALUE: &str = "이 버전이 모르는 값";

/// The note of a completion item whose pack contract 25 does not name (`ItemPack::NotNamed`):
/// its pack is not known, and it is never shown as allowed [출발점].
pub const ITEM_PACK_UNKNOWN: &str = "팩: 알 수 없음";

/// The head of the note on the files the analysis read from their saved bytes while they are
/// open with unsaved edits (`ux.md` 3, the message `저장된 내용 기준`).
pub const SAVED_BYTES: &str = "저장된 내용 기준";

/// The names of the three check layers in the strip (`ux.md` 4.8: "텍스트, 레지스트리, DUT
/// 프로필과 벤치", CHK-1) [출발점], in the order of `CHECK_LAYERS`, in both languages.
pub const LAYER_NAMES: [(CheckLayer, hbs_ui::UiPhrase); 3] = [
    (CheckLayer::Text, hbs_ui::UiPhrase::new("Text", "텍스트")),
    (
        CheckLayer::Registry,
        hbs_ui::UiPhrase::new("Registry", "레지스트리"),
    ),
    (
        CheckLayer::Bench,
        hbs_ui::UiPhrase::new("DUT profile and bench", "DUT 프로필과 벤치"),
    ),
];

/// What one item of the strip says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StripKind {
    /// No analysis of the document is published yet: [`STRIP_PENDING`].
    Pending,
    /// How many findings of this severity the layers that ran found.
    Count(Severity),
    /// This layer did not run: `{layer}: 쓸 수 없음({이유})`.
    Unavailable(CheckLayer),
    /// What this layer shows is stale: `{layer}: 낡음`.
    Stale(CheckLayer),
    /// A pack whose declarations the document uses and whose state is neither `Enabled` nor
    /// `Product`: `{pack}: {state}`, a state that needs admission or is not verified.
    Pack,
    /// A verified product pack the document uses (`Product`, contract change S3-CS):
    /// `{pack}: 제품 자리(확인됨)`. It needs no admission, so the strip does not draw it as a
    /// warning (S3-C decisions 20, review C2).
    VerifiedPack,
    /// The files the analysis read from their saved bytes while they are open with unsaved
    /// edits.
    UnsavedInputs,
}

/// One item of the strip: what it says and its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StripItem {
    pub kind: StripKind,
    pub text: SharedString,
}

impl StripItem {
    fn new(kind: StripKind, text: impl Into<SharedString>) -> StripItem {
        StripItem {
            kind,
            text: text.into(),
        }
    }
}

/// The compact toolbar label, prepared from the same facts as the full tooltip.
pub(crate) enum StripLabel {
    Full,
    /// A count (the status bar's document group draws it, package UXR-RUN2): its value only
    /// sets the tone of a 0.
    Count {
        value: usize,
    },
    Pack {
        name: SharedString,
        state: &'static str,
    },
    IconOnly,
}

/// The items of the strip, in their order (`hbs_view_source.md` 9.4):
///
/// 1. No published analysis (`None`): one item, [`StripKind::Pending`].
/// 2. The count of each severity, in the order of [`SEVERITY_LABELS`], over the findings of the
///    layers that ran. A count that is not 0 is always shown; a count of 0 only when every
///    layer the file's kind has ran (at least one), so that a 0 never speaks for a layer that
///    did not run (FR-UXA-30: a clean DUT profile shows `문제 0`).
/// 3. For each layer in the order of `CHECK_LAYERS`: its reason when it did not run, then
///    `낡음` when its `freshness` is `Stale`. A layer the file's kind does not have
///    (`NotThisKind`) is no layer that did not run and is not listed; a file of a kind with no
///    layer at all has one item that says so ([`no_layer_text_in`]).
/// 4. One item per pack note that has a state word ([`pack_note_text_in`]), in the analysis'
///    order: [`StripKind::VerifiedPack`] for a `Product` note, [`StripKind::Pack`] for another.
/// 5. When `unsaved` is not empty, one item that names those files ([`unsaved_inputs_text_in`]).
///
/// `freshness` is `freshness(&analysis.key, &now)`; a view that cannot ask `now` passes
/// `Stale` for each layer (it cannot show the analysis as current).
pub fn strip_items_in(
    lang: hbs_ui::UiLanguage,
    analysis: Option<&DocumentAnalysis>,
    freshness: [Freshness; 3],
    unsaved: &[Arc<Path>],
) -> Vec<StripItem> {
    strip_rows_in(lang, analysis, freshness, unsaved)
        .into_iter()
        .map(|(item, _)| item)
        .collect()
}

pub(crate) fn strip_rows_in(
    lang: hbs_ui::UiLanguage,
    analysis: Option<&DocumentAnalysis>,
    freshness: [Freshness; 3],
    unsaved: &[Arc<Path>],
) -> Vec<(StripItem, StripLabel)> {
    let full = |item| (item, StripLabel::Full);
    let Some(analysis) = analysis else {
        return vec![full(StripItem::new(
            StripKind::Pending,
            lang.label("Searching", STRIP_PENDING),
        ))];
    };
    let mut items = Vec::new();
    let not_this_kind =
        |state: &LayerState| matches!(state, LayerState::Unavailable(LayerReason::NotThisKind));
    let applicable = !analysis.layers.iter().all(not_this_kind);
    if !applicable {
        items.push(full(StripItem::new(
            StripKind::Unavailable(CheckLayer::Text),
            no_layer_text_in(lang),
        )));
    }
    for (severity, _) in SEVERITY_LABELS {
        let count = analysis
            .findings
            .iter()
            .filter(|finding| finding.diagnostic.severity == severity)
            .count();
        if count > 0 || applicable && diagnostic_kind(severity).shows_zero() {
            items.push((
                StripItem::new(
                    StripKind::Count(severity),
                    count_text_in(lang, severity, count),
                ),
                StripLabel::Count { value: count },
            ));
        }
    }
    for layer in CHECK_LAYERS {
        if let LayerState::Unavailable(reason) = &analysis.layers[layer.index()]
            && *reason != LayerReason::NotThisKind
        {
            items.push(full(StripItem::new(
                StripKind::Unavailable(layer),
                unavailable_text_in(lang, layer, reason),
            )));
        }
        if freshness[layer.index()] == Freshness::Stale {
            items.push(full(StripItem::new(
                StripKind::Stale(layer),
                stale_text_in(lang, layer),
            )));
        }
    }
    for note in analysis.pack_notes.iter() {
        // The item's words are the note's (`pack_note_text_in`), the one place that makes them;
        // its compact label is the pack's name and the same state word.
        if let (Some(state), Some(text)) = (
            pack_state_word_in(lang, note.state),
            pack_note_text_in(lang, note),
        ) {
            let (kind, label) = if note.state == PackState::Product {
                (StripKind::VerifiedPack, StripLabel::IconOnly)
            } else {
                (
                    StripKind::Pack,
                    StripLabel::Pack {
                        name: note.pack.as_str().to_owned().into(),
                        state,
                    },
                )
            };
            items.push((StripItem::new(kind, text), label));
        }
    }
    if let Some(text) = unsaved_inputs_text_in(lang, unsaved) {
        items.push(full(StripItem::new(StripKind::UnsavedInputs, text)));
    }
    items
}

/// The name of `layer` in [`LAYER_NAMES`].
pub fn layer_name_in(lang: hbs_ui::UiLanguage, layer: CheckLayer) -> &'static str {
    let place = match layer {
        CheckLayer::Text => 0,
        CheckLayer::Registry => 1,
        CheckLayer::Bench => 2,
    };
    LAYER_NAMES[place].1.text(lang)
}

/// The reason of a layer that did not run, the `이유` of `쓸 수 없음(이유)` [출발점]. The
/// context's profile that cannot be used reads by its cause: its chain or its layers
/// (`ProfileProblem::Chain`, `Findings`) are `DUT 프로필을 읽지 못함`, the procedure file it
/// names (`ProfileProblem::Procedures`) is `DUT 절차 파일을 읽지 못함`. A document whose path is
/// not Unicode and that imports (`PathNotUnicode`) is `들여올 파일을 읽지 못함: 경로가 유니코드가
/// 아님` (package S2-RF-G). A reason this version does not know, a profile problem of one
/// included, is `이 버전이 모르는 값 {Debug}` with the reason's `Debug`.
pub fn layer_reason_text_in(lang: hbs_ui::UiLanguage, reason: &LayerReason) -> String {
    // With the cause of a profile that could not be used (FR-UXA-44).
    hbs_workspace::layer_reason_with_cause_in(reason, crate::model_language(lang))
}

/// `{word} {count}`: the count of findings of `severity` (`ux.md` 3, the axis "진단").
pub fn count_text_in(lang: hbs_ui::UiLanguage, severity: Severity, count: usize) -> String {
    format!(
        "{} {count}",
        crate::tables::severity_label_in(lang, severity)
    )
}

/// `{layer}: 쓸 수 없음({이유})`: `layer` did not run.
pub fn unavailable_text_in(
    lang: hbs_ui::UiLanguage,
    layer: CheckLayer,
    reason: &LayerReason,
) -> String {
    hbs_ui::ui_format!(
        lang,
        "{}: Unavailable ({})",
        "{}: 쓸 수 없음({})",
        layer_name_in(lang, layer),
        layer_reason_text_in(lang, reason)
    )
}

/// `검사: 쓸 수 없음(이 파일 종류에는 없음)`: the file's kind has no check layer at all.
pub fn no_layer_text_in(lang: hbs_ui::UiLanguage) -> String {
    hbs_ui::ui_format!(
        lang,
        "Checks: Unavailable ({})",
        "검사: 쓸 수 없음({})",
        layer_reason_text_in(lang, &LayerReason::NotThisKind)
    )
}

/// `{layer}: 낡음`: what `layer` shows was made from inputs that changed since.
pub fn stale_text_in(lang: hbs_ui::UiLanguage, layer: CheckLayer) -> String {
    hbs_ui::ui_format!(lang, "{}: Stale", "{}: 낡음", layer_name_in(lang, layer))
}

/// The word of a pack state beside a declaration of that pack (`ux.md` 3: `허용 안 됨`,
/// `제품 자리(미검증)`, `제품 자리(확인됨)`, `허용 뒤 바뀜`, `개발 중`); `None` for `Enabled`,
/// the one state that needs no word (plan 4.3 item 16). `제품 자리(확인됨)` is the word of the
/// verified product pack (contract change S3-CS, S3-C decisions 6.3): the strip shows it where it
/// showed `제품 자리(미검증)`, and a completion item shows none ([`item_note_in`]).
pub fn pack_state_word_in(lang: hbs_ui::UiLanguage, state: PackState) -> Option<&'static str> {
    match state {
        PackState::Enabled => None,
        PackState::Product => Some(
            hbs_schema::language::StatusWord::ProductLocationVerified.label_with(lang.labels()),
        ),
        PackState::ProductUnverified => Some(
            hbs_schema::language::StatusWord::ProductLocationUnverified.label_with(lang.labels()),
        ),
        PackState::NotEnabled => {
            Some(hbs_schema::language::StatusWord::NotPermitted.label_with(lang.labels()))
        }
        PackState::Changed => {
            Some(hbs_schema::language::StatusWord::ChangedSinceApproval.label_with(lang.labels()))
        }
        PackState::Development => {
            Some(hbs_schema::language::StatusWord::InDevelopment.label_with(lang.labels()))
        }
    }
}

/// `{pack}: {state}` for a pack whose state has a word ([`pack_state_word_in`]); `None` otherwise.
pub fn pack_note_text_in(lang: hbs_ui::UiLanguage, note: &PackNote) -> Option<String> {
    pack_state_word_in(lang, note.state).map(|word| format!("{}: {word}", note.pack.as_str()))
}

/// The note of a completion item's pack in its menu row: the pack and its state word for a
/// pack that is neither `Product` nor `Enabled` (the two states that need no admission: `ux.md`
/// 3 puts no word on a completion item for them), [`ITEM_PACK_UNKNOWN`] when contract 25 does
/// not name the pack (it is never shown as allowed), nothing for an item of no pack.
pub fn item_note_in(lang: hbs_ui::UiLanguage, pack: &ItemPack) -> Option<String> {
    match pack {
        ItemPack::NoPack => None,
        ItemPack::Pack(note) if note.state == PackState::Product => None,
        ItemPack::Pack(note) => pack_note_text_in(lang, note),
        ItemPack::NotNamed => Some(lang.label("Pack: Unknown", ITEM_PACK_UNKNOWN).to_owned()),
    }
}

/// `저장된 내용 기준: {이름}, {이름}`: the file names of `paths`, in their order, joined by `, `;
/// `None` when there are none.
pub fn unsaved_inputs_text_in(lang: hbs_ui::UiLanguage, paths: &[Arc<Path>]) -> Option<String> {
    if paths.is_empty() {
        return None;
    }
    let names: Vec<String> = paths.iter().map(|path| file_name(path)).collect();
    Some(format!(
        "{}: {}",
        lang.label("Based on saved content", SAVED_BYTES),
        names.join(", ")
    ))
}

/// The last segment of `path` as text, or the whole path when it has none.
fn file_name(path: &Path) -> String {
    match path.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => path.display().to_string(),
    }
}

/// `이 버전이 모르는 값 {Debug}` (FB-2), the one form of `ux.md` 3 in `lang`: the fixed phrase
/// from its declared pair, one space and the value's spelling.
pub(crate) fn unknown_text_in(lang: hbs_ui::UiLanguage, value: &impl Debug) -> String {
    format!(
        "{} {value:?}",
        hbs_schema::language::StatusWord::ValueUnknownToThisVersion
            .text(crate::model_language(lang))
    )
}

pub(crate) fn diagnostic_kind(severity: Severity) -> hbs_ui::icons::DiagnosticKind {
    use hbs_ui::icons::DiagnosticKind as Kind;
    match severity {
        Severity::Error => Kind::Error,
        Severity::Warning => Kind::Warning,
        Severity::Unresolved => Kind::Unresolved,
        Severity::Hint => Kind::Hint,
    }
}
