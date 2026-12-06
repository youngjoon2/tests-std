//! What the source view holds of the analysis service (part 2; S2-CG plan 5.3 items 8 to 12;
//! `hbs_view_source.md` 9.4 to 9.8), and the pure steps it takes with it: the decorations of
//! an analysis (built on the background executor), the badges of the strip, the line of a
//! caret, the line of a test, the edits of a fix or a completion item.
//!
//! The view owns the gpui side (`view.rs`); nothing here calls gpui.

use std::path::Path;
use std::sync::Arc;

use gpui::Entity;
use hbs_schema::Severity;
use hbs_text::{LineId, Patch, TextDocument};
use hbs_ui::StatusTone;
use hbs_ui::editor::{Decorations, EditorError, TextEdit, TokenSpan};
use hbs_ui::icons::Icon;
use hbs_workspace::{
    Analysis, AnalysisKey, CheckLayer, CompletionList, CompletionRequest, DocumentAnalysis,
    Freshness, Now, TestKey, freshness,
};

use crate::strip::{StripItem, StripKind, StripLabel};
use crate::tables::{finding_mark_in, token_kind};

/// The part-2 state of one source view built with the analysis service.
pub(crate) struct Language {
    pub(crate) service: Entity<Analysis>,
    /// The analysis of the revision the widget holds that the view took last
    /// (`AnalysisEvent::Updated`): what the strip counts and what a test target is found in.
    pub(crate) analysis: Option<Arc<DocumentAnalysis>>,
    /// What `Analysis::now` answered at the last refresh; `None`: the service holds no state
    /// for the document.
    pub(crate) now: Option<Now>,
    /// The files the analysis read from their saved bytes while they are open with unsaved
    /// edits (`Analysis::unsaved_inputs`, `AnalysisEvent::UnsavedInputs`).
    pub(crate) unsaved: Arc<[Arc<Path>]>,
    /// The strip the view draws, and the icon and tone of each item.
    pub(crate) strip: Arc<[StripItem]>,
    pub(crate) badges: Arc<[(Icon, StatusTone, StripLabel)]>,
    /// The analysis whose decorations the widget holds, with the finding of each mark.
    pub(crate) decorated: Option<Decorated>,
    /// The number of the last decoration build started; a build that ends after a later one
    /// started is dropped (plan G-10).
    pub(crate) builds: u64,
    /// The indent unit of the last analysis the view gave the widget, or that the kit refused;
    /// `None` before the first analysis (`hbs_view_source.md` 9.4 item 3).
    pub(crate) indent_unit: Option<usize>,
    /// The test a reveal waits for (9.8 item 1).
    pub(crate) pending: Option<TestKey>,
    /// The completion request whose answer the view waits for, with the widget's generation
    /// it was asked for (9.5 item 1).
    pub(crate) asked: Option<Asked>,
    /// What the menu the view gave the widget offers.
    pub(crate) menu: Option<MenuShown>,
}

impl Language {
    pub(crate) fn new(service: Entity<Analysis>) -> Language {
        Language {
            service,
            analysis: None,
            now: None,
            unsaved: Arc::from([]),
            strip: Arc::from([]),
            badges: Arc::from([]),
            decorated: None,
            builds: 0,
            indent_unit: None,
            pending: None,
            asked: None,
            menu: None,
        }
    }

    /// The freshness of each layer of `key` against [`Language::now`]; every layer `Stale`
    /// when the view cannot ask `now` (it cannot show the analysis as current, 9.4 item 4).
    pub(crate) fn freshness_of(&self, key: &AnalysisKey) -> [Freshness; 3] {
        layers_fresh(key, self.now.as_ref())
    }

    /// Takes `items` as the strip, with the badge of each.
    pub(crate) fn set_strip(&mut self, items: Vec<(StripItem, StripLabel)>) {
        let (strip, badges): (Vec<_>, Vec<_>) = items
            .into_iter()
            .map(|(item, label)| {
                let (icon, tone) = badge(item.kind, &label);
                (item, (icon, tone, label))
            })
            .unzip();
        self.strip = strip.into();
        self.badges = badges.into();
    }
}

/// The freshness of each layer of `key` against `now`; every layer `Stale` without `now`.
pub(crate) fn layers_fresh(key: &AnalysisKey, now: Option<&Now>) -> [Freshness; 3] {
    match now {
        Some(now) => freshness(key, now),
        None => [Freshness::Stale; 3],
    }
}

/// Whether the text layer of `key` is current against `now`.
pub(crate) fn text_current(key: &AnalysisKey, now: Option<&Now>) -> bool {
    layers_fresh(key, now)[CheckLayer::Text.index()] == Freshness::Current
}

/// The analysis whose decorations the widget holds.
#[derive(Clone)]
pub(crate) struct Decorated {
    /// Top-level scopes, in source order, for the shared editor breadcrumb.
    pub(crate) roots: Arc<[usize]>,
    pub(crate) analysis: Arc<DocumentAnalysis>,
    /// For each mark of the decorations, in their order, the index of its finding in
    /// `analysis.findings`.
    pub(crate) findings: Arc<[usize]>,
    /// The `test` lines of the text the decorations are of, by their row, each with the test's
    /// name (package UXR-TEST, `ux.md` 4.8 「실행 표지」): the run markers.
    pub(crate) runs: Arc<std::collections::BTreeMap<usize, hbs_workspace::TestKey>>,
}

/// A completion request of the view.
#[derive(Clone, Copy)]
pub(crate) struct Asked {
    pub(crate) request: CompletionRequest,
    pub(crate) generation: u64,
    /// A typed character asked, not the user explicitly: such a request stays silent when it
    /// has nothing to show (`ux.md` 4.8).
    pub(crate) typed: bool,
}

/// What a menu the view gave the widget offers.
pub(crate) enum MenuShown {
    /// The items of a completion list, for the widget's generation `generation`.
    Completion {
        generation: u64,
        list: Arc<CompletionList>,
    },
    /// The one fix of a finding of the analysis `key`.
    QuickFix {
        generation: u64,
        key: AnalysisKey,
        patches: Arc<[Patch]>,
    },
    /// The one fix of an `unconverted-line` of the analysis `key`: converting its line `line`
    /// again, worked out when the item is accepted (ADR 0056, package CSVD-G).
    ConvertAgain {
        generation: u64,
        key: AnalysisKey,
        line: LineId,
    },
    /// The fix `선언된 이름에서 고르기…` of an unresolved name of the analysis `key`: the name's
    /// bytes `range` (package UXR-FIN).
    ChooseDeclared {
        generation: u64,
        key: AnalysisKey,
        range: hbs_text::ByteRange,
    },
}

/// The decorations of `analysis` over `text`, the text of its revision: a token span for each
/// token whose class has a colour kind, a mark for each finding, the marks ascending by start
/// and, for equal starts, in the order of the findings (`hbs_view_source.md` 9.4 item 2).
/// Pure: the view runs it on the background executor. With the decorations comes the finding
/// of each mark.
pub(crate) fn decorations_of(
    lang: hbs_ui::UiLanguage,
    analysis: &DocumentAnalysis,
    text: &TextDocument,
    stale: bool,
) -> Result<(Decorations, Arc<[usize]>), EditorError> {
    let tokens: Vec<TokenSpan> = analysis
        .tokens
        .iter()
        .filter_map(|token| {
            token_kind(&token.class).map(|kind| TokenSpan {
                range: token.range.start..token.range.end,
                kind,
            })
        })
        .collect();
    let mut order: Vec<usize> = (0..analysis.findings.len()).collect();
    // A stable sort: equal starts keep the order of the findings.
    order.sort_by_key(|&index| {
        analysis
            .findings
            .get(index)
            .map_or(0, |finding| finding.diagnostic.range.start)
    });
    let marks = order
        .iter()
        .filter_map(|&index| analysis.findings.get(index))
        .map(|finding| finding_mark_in(lang, finding))
        .collect();
    let decorations = Decorations::new(text.as_str(), tokens, marks, stale)?;
    Ok((decorations, order.into()))
}

/// The icon and tone of one strip item [출발점] (`hbs_view_source.md` 9.4 item 4): a count in
/// the icon of its severity's mark style (`hbs_ui.md` 28.4) and that style's tone, a count of
/// Zero counts use the muted tone. Pending and stale layers use Refresh. Pack states
/// share the pack icon and retain the tone of their declared admission status.
fn badge(kind: StripKind, label: &StripLabel) -> (Icon, StatusTone) {
    match kind {
        StripKind::Pending => (Icon::Refresh, StatusTone::Info),
        StripKind::Count(severity) => {
            let kind = crate::strip::diagnostic_kind(severity);
            let icon = kind.icon();
            let tone = match severity {
                Severity::Warning => StatusTone::Warning,
                Severity::Error | Severity::Unresolved => StatusTone::Error,
                _ => StatusTone::Hint,
            };
            if matches!(label, StripLabel::Count { value: 0, .. }) {
                (icon, StatusTone::Hint)
            } else {
                (icon, tone)
            }
        }
        StripKind::Unavailable(_) => (Icon::Info, StatusTone::Info),
        StripKind::Stale(_) => (Icon::Refresh, StatusTone::Hint),
        StripKind::Pack => (Icon::Pack, StatusTone::Warning),
        StripKind::VerifiedPack => (Icon::Pack, StatusTone::Info),
        StripKind::UnsavedInputs => (Icon::File, StatusTone::Info),
    }
}

/// The edits of `patches` for the widget, in their order.
pub(crate) fn patch_edits(patches: &[Patch]) -> Vec<TextEdit> {
    patches
        .iter()
        .map(|patch| TextEdit {
            range: patch.range.start..patch.range.end,
            text: patch.text.clone().into(),
        })
        .collect()
}

/// The line of `text` that holds the caret place `offset`, by a binary search over the line
/// table; `None` for the end row of a text that ends with a line break (it has no line of
/// `hbs_text`, `hbs_ui.md` 46.5) and for an empty text.
pub(crate) fn line_at(text: &TextDocument, offset: usize) -> Option<LineId> {
    let lines = text.lines();
    let last = lines.last()?;
    if offset >= last.range.end && last.ending != hbs_text::LineEnding::None {
        return None;
    }
    let index = lines
        .partition_point(|line| line.range.start <= offset)
        .checked_sub(1)?;
    lines.get(index).map(|line| line.id)
}

/// The caret place of `Line(id)` (`hbs_view_source.md` 3.7 item 3): the first column of the
/// line after its leading spaces and tabs, or the end of its content.
pub(crate) fn line_place(text: &TextDocument, id: LineId) -> Option<usize> {
    let line = text.line(id)?;
    let content = text.as_bytes().get(line.content.start..line.content.end)?;
    let blank = content
        .iter()
        .take_while(|&&byte| byte == b' ' || byte == b'\t')
        .count();
    Some(line.content.start + blank)
}

/// The line of the first outline entry of the test `key` (9.8 item 1).
pub(crate) fn test_line(analysis: &DocumentAnalysis, key: &TestKey) -> Option<LineId> {
    analysis
        .outline
        .iter()
        .find(|entry| entry.test.as_ref() == Some(key))
        .map(|entry| entry.line)
}

#[cfg(test)]
mod tests {
    use hbs_ui::StatusTone;
    use hbs_ui::icons::Icon;

    use super::badge;
    use crate::strip::{StripKind, StripLabel};

    /// The verified product pack (`제품 자리(확인됨)`) is drawn with `Info` and `Info`, a pack
    /// state that needs admission or is not verified with `Warning` and `Warning` [출발점]
    /// (`hbs_view_source.md` 9.4 item 2). Mutations caught (review C2): the verified pack drawn
    /// as a warning (one shape for every pack state), or as a success (a checked pack shown as
    /// a passed test), the unverified pack no longer a warning.
    #[test]
    fn the_verified_product_pack_is_no_warning_and_the_others_are() {
        let (icon, tone) = badge(StripKind::VerifiedPack, &StripLabel::IconOnly);
        assert_eq!(icon, Icon::Pack);
        assert!(matches!(tone, StatusTone::Info), "{tone:?}");
        let (icon, tone) = badge(
            StripKind::Pack,
            &StripLabel::Pack {
                name: "std".into(),
                state: "제품 자리(미검증)",
            },
        );
        assert_eq!(icon, Icon::Pack);
        assert!(matches!(tone, StatusTone::Warning), "{tone:?}");
    }
}
