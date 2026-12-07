//! The source view of one document and its frame record (S2-CG plan 5.3;
//! `hbs_view_source.md` 2, 3 and 9): the kit's document editor over the text of the documents
//! service.
//!
//! The view owns no text (3.1). The widget's host (`host.rs`) turns the widget's requests into
//! edits of the service; the view gives the widget the changes made elsewhere (3.3), answers
//! its searches from the background executor and turns its replace requests into edits (3.4),
//! and passes its refusals on as notices (3.5). With the analysis service (part 2, 9.4 to
//! 9.8) it gives the widget the decorations of each analysis, draws the diagnostics strip,
//! answers completion and quick-fix requests with menus and their edits, and resolves a test
//! target against a current analysis. It reports the caret's line to the shared selection.

#[path = "gutter.rs"]
mod gutter;
use std::cell::RefCell;
use std::ops::Range;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, Subscription, Window, div,
    prelude::*, px,
};
use hbs_text::{ByteRange, LineId, Revision, TextDocument};
use hbs_ui::editor::{
    CONTEXT_CLIPBOARD_ACTIONS, ContextItem, Decorations, DocumentEditor, EditKind, EditorAction,
    EditorError, EditorEvent, EditorFrame, EditorHost, EditorMenu, EditorOptions, EditorSource,
    FIND_MATCHES_MAX, FindMatches, FindRequest, MenuPurpose, ReplaceRequest, ReplaceScope,
    Selection, SourceChange, TextEdit,
};
use hbs_ui::theme::Token;
use hbs_ui::{InputError, StatusLabel, UiAppearance};
use hbs_workspace::{
    Analysis, AnalysisError, AnalysisEvent, AnalysisKey, ChangeCause, CompletionList,
    DocumentAnalysis, DocumentEvent, DocumentId, DocumentSnapshot, Documents, FixState, Freshness,
    NavTarget, Navigator, NavigatorEvent, SelectionSnapshot, TestKey, ViewTag,
};

use crate::host::{DocumentHost, Held, HeldCell};
use crate::language::{
    Asked, Decorated, Language, MenuShown, decorations_of, line_at, line_place, patch_edits,
    test_line, text_current,
};
use crate::source::{DocumentText, NoText};
use crate::strip::{StripItem, StripLabel, strip_rows_in};
use crate::tables::{
    CONTEXT_BREAKPOINT_OFF, CONTEXT_BREAKPOINT_ON, CONTEXT_EDIT_STRUCTURE, CONTEXT_NOT_A_TEST_FILE,
    completion_menu_item_in, quick_fix_menu_item_in,
};
use crate::{
    CompletionUnavailable, ConvertAgainFailure, SOURCE_COMMENT_PREFIX, SOURCE_DEFAULT_LINE_BREAK,
    SOURCE_INDENT_DEFAULT, SourceNotice, SourceServices, SourceViewError, SourceViewEvent,
};

/// What the view showed in its last frame: the widget's record and the text it holds, and
/// from part 2 the analysis it shows and its diagnostics strip. A record of submitted values,
/// not a picture of the screen (`hbs_ui.md` 46.1). Fields are private so that a later row can
/// add records (plan G-14).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceViewFrame {
    document: DocumentId,
    revision: Option<Revision>,
    text: Option<Arc<TextDocument>>,
    generation: u64,
    selection: Selection,
    editor: EditorFrame,
    strip: Arc<[StripItem]>,
    analysis: Option<AnalysisKey>,
    freshness: Option<[Freshness; 3]>,
    pending_reveal: Option<TestKey>,
    followed_line: Option<LineId>,
}

impl SourceViewFrame {
    /// The document the view was built for.
    pub fn document(&self) -> DocumentId {
        self.document
    }

    /// The document revision whose text the widget holds; `None` while the view shows no
    /// text of the document (`hbs_view_source.md` 3.1).
    pub fn revision(&self) -> Option<Revision> {
        self.revision
    }

    /// The text the widget holds, the text of [`SourceViewFrame::revision`].
    pub fn text(&self) -> Option<&Arc<TextDocument>> {
        self.text.as_ref()
    }

    /// The widget's source generation (`DocumentEditor::generation`; not a revision).
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// The widget's selection, in byte offsets of [`SourceViewFrame::text`].
    pub fn selection(&self) -> Selection {
        self.selection
    }

    /// The widget's record of its last paint (`DocumentEditor::frame`).
    pub fn editor(&self) -> &EditorFrame {
        &self.editor
    }

    /// The items of the diagnostics strip the view drew, in order (`strip_items`,
    /// `hbs_view_source.md` 9.4). Empty for a view without the analysis service, which draws
    /// no strip.
    pub fn strip(&self) -> &[StripItem] {
        &self.strip
    }

    /// The key of the analysis whose tokens and marks the view gave the widget last; `None`
    /// while it gave none (no analysis yet, or no analysis service).
    pub fn analysis(&self) -> Option<&AnalysisKey> {
        self.analysis.as_ref()
    }

    /// The freshness of each layer of that analysis against the current inputs (in the order
    /// of `CHECK_LAYERS`), as the strip shows it; `None` when [`SourceViewFrame::analysis`] is
    /// `None`.
    pub fn freshness(&self) -> Option<[Freshness; 3]> {
        self.freshness
    }

    /// The line revealed for a selection published by another view (part 3).
    pub fn followed_line(&self) -> Option<LineId> {
        self.followed_line
    }

    /// The test a reveal asked for that waits for a current analysis of the text layer
    /// (`hbs_view_source.md` 9.8); `None` when no reveal waits.
    pub fn pending_reveal(&self) -> Option<&TestKey> {
        self.pending_reveal.as_ref()
    }
}

/// The view of one open document: the kit's document editor over the text of the documents
/// service. `Render`, `Focusable`, `EventEmitter<SourceViewEvent>`.
pub struct AuthorLine(pub Option<LineId>);
impl gpui::EventEmitter<AuthorLine> for SourceView {}
impl gpui::EventEmitter<crate::marker::RunMarkerAction> for SourceView {}
/// The person chose the quick fix `선언된 이름에서 고르기…` of an unresolved name (`ux.md` 4.9
/// 「빠른 수정」, package UXR-FIN): the name's bytes `range` in the text of `revision`. The host
/// lists the declared names of its kind for the person and, with the one chosen, calls
/// [`SourceView::replace_declared_name`]. Nothing is chosen for the person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChooseDeclaredName {
    pub revision: hbs_text::Revision,
    pub range: hbs_text::ByteRange,
}
impl gpui::EventEmitter<ChooseDeclaredName> for SourceView {}
pub struct SourceView {
    docked_toolbar: bool,
    gutter_work: Option<Arc<()>>,
    debug_note: Option<gpui::SharedString>,
    debug_rows: Arc<[hbs_workspace::BreakpointRow]>,
    /// The plan replay's place in this document and its words, from the host (FX-REPLAY), and
    /// those words in the window's language, made in `refresh_debug_gutter`.
    plan_line: Option<LineId>,
    plan_words: Option<hbs_schema::language::LocalizedText>,
    plan_note: Option<gpui::SharedString>,
    pub(crate) services: SourceServices,
    pub(crate) document: DocumentId,
    pub(crate) appearance: Entity<UiAppearance>,
    pub(crate) editor: Entity<DocumentEditor>,
    /// The revision and text the widget holds, shared with its host (3.2 item 4).
    held: HeldCell,
    /// The service's refusal of the widget's last request, shared with its host.
    refusal: crate::host::RefusalCell,
    /// The view's own tag in the shared selection (9.8 item 2).
    tag: ViewTag,
    followed_line: Option<LineId>,
    /// The line of the caret the view reported last to the shared selection.
    reported: Option<LineId>,
    /// Part 2: what the view holds of the analysis service; `None` without it.
    pub(crate) language: Option<Language>,
    /// The context menu shown (`hbs_view_source.md`, "원문의 문맥 메뉴").
    pub(crate) context: Option<ContextShown>,
    /// The run marker menu shown: its generation and the test of its line (package UXR-TEST).
    pub(crate) marker_menu: Option<(u64, hbs_workspace::TestKey)>,
    /// The assembly's judgment of the run markers' actions (package UXR-TEST).
    pub(crate) marker_judgments: Option<crate::marker::MarkerJudgments>,
    /// The status bar's view of the document's facts, made once ([`SourceView::status_facts`]).
    facts_view: Option<gpui::AnyView>,
    _events: Vec<Subscription>,
}

impl EventEmitter<SourceViewEvent> for SourceView {}

impl Focusable for SourceView {
    /// The widget's focus handle: focusing the view puts focus on the widget's text (3.1
    /// item 4).
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.editor.read(cx).focus_handle(cx)
    }
}

/// How much faster the toolbar's other items shrink than the path, the scope and the counts:
/// the pack name and a layer's words give nearly all their room (down to their ellipsis, the
/// full words in the tooltip) before the path gives any (`hbs_view_source.md`: room for the
/// scope and the counts; the pack name narrows first).
const STATUS_SHRINK: f32 = 1000.;

/// `item` as one of the toolbar's other items, which give their room first (`STATUS_SHRINK`).
fn yielding<E: gpui::Styled>(mut item: E) -> E {
    item.style().flex_shrink = Some(STATUS_SHRINK);
    item
}

/// `item` clipping what it cannot hold without being a scroll container: its content's width
/// still counts in the width its group asks for (a scroll container would ask for its flex
/// basis alone).
fn clipping<E: gpui::Styled>(mut item: E) -> E {
    let overflow = &mut item.style().overflow;
    overflow.x = Some(gpui::Overflow::Clip);
    overflow.y = Some(gpui::Overflow::Clip);
    item
}

struct SourceToolbar {
    source: Entity<SourceView>,
    path: gpui::AnyView,
    _updated: Subscription,
}
impl gpui::Render for SourceToolbar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.source.read(cx).toolbar(Some(self.path.clone()), cx)
    }
}
impl SourceView {
    /// Combines the host's project-relative path with the current scope (the tool bar is the
    /// path, the scope, the view's choice and [실행]: contract change UXR-C2, `ux.md` 4.8).
    pub fn editor_toolbar(
        &mut self,
        path: impl Into<gpui::AnyView>,
        cx: &mut Context<Self>,
    ) -> gpui::AnyView {
        self.docked_toolbar = true;
        let source = cx.entity();
        cx.notify();
        cx.new(|cx| SourceToolbar {
            _updated: cx.observe(&source, |_, _, cx| cx.notify()),
            source,
            path: path.into(),
        })
        .into()
    }
    fn toolbar(&self, path: Option<gpui::AnyView>, cx: &App) -> gpui::Div {
        let style = self.appearance.read(cx).snapshot();
        let gap = px(style.metrics.space());
        let strip = div()
            .debug_selector(|| "source-toolbar".into())
            .flex()
            .w_full()
            .min_w_0()
            .overflow_hidden()
            .justify_end()
            .items_center()
            .gap(gap);
        // The path and the scope take at least their own width (R1 of package FU3-PLAN): they
        // shrink only when the toolbar has no room for them, after the pack name has given its
        // room. The spare room goes to the scope's place, which yields it first.
        let mut trail = clipping(div())
            .debug_selector(|| "source-toolbar-breadcrumb".into())
            .flex()
            .min_w_0()
            .flex_auto()
            .items_center()
            .line_height(px(style.metrics.rem_pixels(PATH_LINE_REM)))
            .gap(px(style.metrics.line()));
        let Some(language) = &self.language else {
            return strip.child(trail.children(path));
        };
        let has_path = path.is_some();
        let title = language.analysis.as_ref().and_then(|a| {
            let doc = self.services.documents().read(cx).snapshot(self.document)?;
            if doc.revision != a.key.revision {
                return None;
            }
            let line = self
                .services
                .navigator()
                .read(cx)
                .selection()
                .filter(|s| s.document == self.document)
                .map(|s| s.line)
                .or(self.reported)?;
            let at = doc.text.line(line)?.content.start;
            let prepared = language
                .decorated
                .as_ref()
                .filter(|d| Arc::ptr_eq(&d.analysis, a))?;
            let i = prepared
                .roots
                .partition_point(|&i| a.outline[i].range.start <= at)
                .checked_sub(1)?;
            let entry = &a.outline[prepared.roots[i]];
            entry
                .title
                .clone()
                .or_else(|| entry.kind.lifecycle_keyword().map(Into::into))
        });
        trail = trail.when_some(path, |trail, path| {
            trail.child(
                div()
                    .min_w_0()
                    .flex_initial()
                    .when(title.is_some(), |part| {
                        // Two component initials, their ellipses, and the path separator.
                        part.min_w(px(style.metrics.rem_pixels(PATH_LEAST_REM)))
                            .text_color(style.theme.color(Token::TextMuted))
                    })
                    .child(path),
            )
        });
        // The least width of the path and the scope: two component initials, their ellipses and
        // the path separator, and the scope's first letter after them (J86).
        let least = px(style.metrics.rem()
            * match (has_path, title.is_some()) {
                (_, true) => PATH_LEAST_REM + SCOPE_AFTER_PATH_REM,
                (true, false) => PATH_LEAST_REM,
                (false, false) => 0.,
            });
        let trail = trail.min_w(least).flex_basis(least);
        let trail = trail.when_some(title, |bar, title| {
            bar.child(style.breadcrumb_separator()).child(
                div()
                    .flex()
                    .flex_auto()
                    .min_w(px(style.metrics.rem_pixels(SCOPE_LEAST_REM)))
                    .debug_selector(|| "source-toolbar-scope".into())
                    .child(hbs_ui::TruncatedLabel::new(
                        "source-scope",
                        title.to_string(),
                        self.appearance.clone(),
                    )),
            )
        });
        // The tool bar is the path and the scope only (contract change UXR-C2, `ux.md` 4.8;
        // package UXR-RUN2): the counts, the check state, the packs and the breakpoints' note are
        // the status bar's document group ([`SourceView::status_facts`]).
        strip.child(trail)
    }

    /// The facts of the document the status bar's document group shows after its diagnostic
    /// counts (contract change UXR-C2, `ux.md` 1 「문서 묶음」, 4.8; package UXR-RUN2), in this
    /// order: the check state (the strip's items that are no count: `찾는 중`, each layer that did
    /// not run with its reason, each stale layer, the files read from their saved bytes), the
    /// packs the document uses, the breakpoints' note, the plan replay's place. Moved from the
    /// tool bar as they were: nothing is left out. A name gives its room first; the state icons
    /// and fixed words stay whole, the whole words in the tooltip.
    fn facts(&self, cx: &App) -> gpui::Div {
        let style = self.appearance.read(cx).snapshot();
        let gap = px(style.metrics.space());
        let item_gap = style.metrics.status_item_gap();
        // No `min_w_0`: the group shrinks to its names' least widths, never under its states.
        let group = div()
            .debug_selector(|| "source-facts".into())
            .flex()
            .items_center()
            .gap(item_gap);
        let Some(language) = &self.language else {
            return group;
        };
        let mut checks = Vec::new();
        let mut packs = Vec::new();
        for (i, (item, (icon, tone, label))) in language
            .strip
            .iter()
            .zip(language.badges.iter())
            .enumerate()
        {
            use crate::strip::StripKind;
            if matches!(item.kind, StripKind::Count(_)) {
                continue;
            }
            let color = match tone {
                hbs_ui::StatusTone::Error => Token::Error,
                hbs_ui::StatusTone::Warning => Token::Warning,
                hbs_ui::StatusTone::Success => Token::Success,
                hbs_ui::StatusTone::Info => Token::Info,
                hbs_ui::StatusTone::Hint | hbs_ui::StatusTone::Neutral => Token::TextMuted,
            };
            let full = item.text.clone();
            let look = self.appearance.clone();
            if let StripLabel::Pack { name, state } = label {
                // The pack name gives its room first; the state word stays whole.
                let pack = yielding(div())
                    .debug_selector(move || format!("source-pack-{i}"))
                    .flex()
                    .items_center()
                    .gap(gap)
                    .child(
                        div()
                            .id(("strip-pack-icon", i))
                            .flex_none()
                            .child(icon.draw_status(style.theme, color, style.metrics))
                            .tooltip({
                                let full = full.clone();
                                let look = look.clone();
                                move |_, cx| {
                                    cx.new(|cx| {
                                        hbs_ui::Tooltip::new(full.clone(), look.clone(), cx)
                                    })
                                    .into()
                                }
                            }),
                    )
                    .child(
                        div()
                            .min_w(px(style.metrics.rem_pixels(INITIAL_REM)))
                            .max_w(px(style.metrics.rem_pixels(PACK_NAME_MOST_REM)))
                            .child(
                                hbs_ui::TruncatedLabel::new(
                                    ("strip-pack", i),
                                    name.clone(),
                                    look.clone(),
                                )
                                .secondary()
                                .with_tooltip(full.clone()),
                            ),
                    )
                    .child(
                        div()
                            .debug_selector(move || format!("source-pack-state-{i}"))
                            .flex_none()
                            .child(
                                hbs_ui::painted_text(*state)
                                    .id(("strip-pack-state", i))
                                    .whitespace_nowrap()
                                    .text_size(px(style.metrics.secondary_size()))
                                    .tooltip(move |_, cx| {
                                        cx.new(|cx| {
                                            hbs_ui::Tooltip::new(full.clone(), look.clone(), cx)
                                        })
                                        .into()
                                    }),
                            ),
                    );
                packs.push(pack.into_any_element());
                continue;
            }
            let short = match label {
                StripLabel::Full => Some(full.clone()),
                StripLabel::Count { .. } | StripLabel::IconOnly | StripLabel::Pack { .. } => None,
            };
            // An icon keeps its size (R2 of package FU3-PLAN): an item of an icon alone does not
            // shrink, and the icon of an item with words gives no room to them.
            let icon_only = short.is_none();
            let indicator = div()
                .id(("source-indicator", i))
                .debug_selector(move || format!("source-indicator-{i}"))
                .flex()
                .min_w_0()
                .when(icon_only, |d| d.flex_none())
                .items_center()
                .gap(style.metrics.gap(hbs_ui::metrics::Space::Tight))
                .child(
                    icon.draw_status(style.theme, color, style.metrics)
                        .flex_none(),
                )
                .when_some(short, |indicator, text| {
                    // Its words give their room first, down to their first letter and an
                    // ellipsis beside the icon; the full words stay in the tooltip.
                    yielding(indicator)
                        .min_w(
                            px(style.metrics.row_icon_size()
                                + style.metrics.rem_pixels(INITIAL_REM))
                                + style.metrics.gap(hbs_ui::metrics::Space::Tight),
                        )
                        .max_w(px(style.metrics.rem_pixels(INDICATOR_MOST_REM)))
                        .child(
                            hbs_ui::TruncatedLabel::new(
                                ("source-strip-item", i),
                                text,
                                self.appearance.clone(),
                            )
                            .secondary()
                            .with_tooltip(item.text.clone()),
                        )
                })
                .tooltip(move |_, cx| {
                    cx.new(|cx| hbs_ui::Tooltip::new(full.clone(), look.clone(), cx))
                        .into()
                });
            checks.push(indicator.into_any_element());
        }
        group
            .children(checks)
            .children(packs)
            // The breakpoints' words are state words (`ux.md` 3): a label with its icon
            // (FR-UXA-24).
            .children(self.debug_note.clone().and_then(|note| {
                StatusLabel::new(
                    note,
                    hbs_ui::icons::Icon::Warning,
                    hbs_ui::StatusTone::Warning,
                    self.appearance.clone(),
                )
                .ok()
                .map(|label| {
                    div()
                        .debug_selector(|| "source-breakpoint-note".into())
                        .flex_none()
                        .child(label)
                })
            }))
            // The plan replay's place: the position word `계획` with its line, or `낡음` without
            // one (FX-REPLAY, `ux.md` 3).
            .children(self.plan_note.clone().and_then(|note| {
                let (icon, tone) = if self.plan_line.is_some() {
                    (hbs_ui::icons::Icon::Info, hbs_ui::StatusTone::Info)
                } else {
                    (hbs_ui::icons::Icon::Refresh, hbs_ui::StatusTone::Hint)
                };
                StatusLabel::new(note, icon, tone, self.appearance.clone())
                    .ok()
                    .map(|label| {
                        div()
                            .debug_selector(|| "source-plan-note".into())
                            .flex_none()
                            .child(label)
                    })
            }))
    }

    /// The status bar's view of this document's facts ([`SourceView::facts`], the document
    /// group after the diagnostic counts: contract change UXR-C2, `ux.md` 1 「문서 묶음」; package
    /// UXR-RUN2). One view for the life of the source view; it follows the view and holds it
    /// weakly, so the status bar keeps no closed document alive.
    pub fn status_facts(&mut self, cx: &mut Context<Self>) -> gpui::AnyView {
        if let Some(view) = &self.facts_view {
            return view.clone();
        }
        let source = cx.entity();
        let view: gpui::AnyView = cx
            .new(|cx| SourceFacts {
                _updated: cx.observe(&source, |_, _, cx| cx.notify()),
                source: source.downgrade(),
            })
            .into();
        self.facts_view = Some(view.clone());
        view
    }
}

/// The status bar's view of a source view's facts ([`SourceView::status_facts`]).
struct SourceFacts {
    source: gpui::WeakEntity<SourceView>,
    _updated: Subscription,
}
impl gpui::Render for SourceFacts {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        match self.source.upgrade() {
            Some(source) => source.read(cx).facts(cx),
            None => div(),
        }
    }
}
impl Render for SourceView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .when(!self.docked_toolbar && self.language.is_some(), |d| {
                d.child(self.toolbar(None, cx))
            })
            .child(div().flex_1().min_h_0().child(self.editor.clone()))
    }
}

/// The options the view gives the widget before the first analysis, and for a file whose
/// analysis has no indent unit (3.1 item 3, 9.4 item 3).
fn source_options() -> EditorOptions {
    match indent_options(SOURCE_INDENT_DEFAULT) {
        Ok(options) => options,
        // Three constants of this crate, which the kit accepts (the surface test
        // `the_three_options_are_values_the_kit_accepts` holds it).
        Err(error) => panic!("the kit refused the source view's fixed options: {error:?}"),
    }
}

/// The options with the indent width `width` and the two other fixed values.
fn indent_options(width: u8) -> Result<EditorOptions, EditorError> {
    EditorOptions::new(
        width,
        Some(SOURCE_COMMENT_PREFIX.into()),
        SOURCE_DEFAULT_LINE_BREAK,
    )
}

/// The first caret place of `text`: after a byte order mark (`hbs_ui.md` 46.5).
fn first_offset(text: &TextDocument) -> usize {
    text.bom().map_or(0, |bom| bom.end)
}

/// Whether `offset` is a caret place of `text` (`hbs_ui.md` 46.5): inside the text, after a
/// byte order mark, on a scalar boundary and not between the two bytes of a CRLF.
fn is_caret_place(text: &TextDocument, offset: usize) -> bool {
    let bytes = text.as_bytes();
    let inside_crlf =
        offset > 0 && bytes.get(offset - 1) == Some(&b'\r') && bytes.get(offset) == Some(&b'\n');
    offset >= first_offset(text) && text.as_str().is_char_boundary(offset) && !inside_crlf
}

/// The text of line `line` (from 1) of `text`, without its ending.
fn line_text(text: &TextDocument, line: u32) -> Option<&str> {
    let index = usize::try_from(line).ok()?.checked_sub(1)?;
    let found = text.lines().get(index)?;
    text.as_str().get(found.content.start..found.content.end)
}

/// The offset of line `line` (from 1) and column `column` (from 1, in Unicode scalars; the
/// line's start without one) of `text`: `None` when the text has no such line or the line no
/// such column (one past its last scalar is a caret place). Nothing is cut to a nearer place
/// (package UXR-NAV, `ux.md` 4.9).
pub(crate) fn position_place(text: &TextDocument, line: u32, column: Option<u32>) -> Option<usize> {
    let index = usize::try_from(line).ok()?.checked_sub(1)?;
    let found = text.lines().get(index)?;
    let content = text.as_str().get(found.content.start..found.content.end)?;
    let Some(column) = column else {
        return Some(found.content.start);
    };
    let skip = usize::try_from(column).ok()?.checked_sub(1)?;
    let at = if skip == content.chars().count() {
        content.len()
    } else {
        content.char_indices().nth(skip)?.0
    };
    Some(found.content.start + at)
}

fn byte_range(range: ByteRange) -> Range<usize> {
    range.start..range.end
}

/// Where a view's caret is and which line it shows first (package UXR-WORK): lines and the
/// column from 1, the column in Unicode scalars.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ViewPlace {
    pub line: u32,
    pub column: u32,
    pub top_line: u32,
}

/// Where a reveal goes.
enum Place {
    /// This range, chosen forward.
    At(Range<usize>),
    /// Not in the text: `TargetGone`.
    Gone,
    /// A test without a current analysis: held, nothing moves.
    Wait,
}

impl SourceView {
    /// The view of the document `id`. Does not fail: a view for a document the service does
    /// not hold shows no text, and every edit of it is refused (`hbs_view_source.md` 3.1).
    pub fn new(
        services: SourceServices,
        id: DocumentId,
        appearance: Entity<UiAppearance>,
        tab_index: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let documents = services.documents().clone();
        let snapshot = documents.read(cx).snapshot(id);
        let source: Rc<dyn EditorSource> = match &snapshot {
            Some(snapshot) => Rc::new(DocumentText::new(Arc::clone(&snapshot.text))),
            None => Rc::new(NoText),
        };
        let held: HeldCell = Rc::new(RefCell::new(snapshot.as_deref().map(Held::of)));
        // The caret starts on the first line: a move within it is no move to another line.
        let reported = snapshot
            .as_deref()
            .and_then(|snapshot| line_at(&snapshot.text, first_offset(&snapshot.text)));
        let refusal: crate::host::RefusalCell = Rc::new(RefCell::new(None));
        let host: Rc<dyn EditorHost> = Rc::new(DocumentHost::new(
            documents.clone(),
            id,
            Rc::clone(&held),
            Rc::clone(&refusal),
        ));
        let editor = cx.new(|cx| {
            DocumentEditor::new(
                appearance.clone(),
                source_options(),
                source,
                host,
                tab_index,
                window,
                cx,
            )
        });
        if snapshot
            .as_ref()
            .is_some_and(|doc| hbs_workspace::kind_of(&doc.path) == hbs_workspace::FileKind::Test)
        {
            editor.update(cx, |editor, _| editor.enable_breakpoint_clicks());
        }
        let tag = services
            .navigator()
            .update(cx, |navigator, _| navigator.new_tag());
        // Events, not `observe` (3.3 item 1, OD-15; 9.2).
        let mut previous = appearance.read(cx).snapshot().language;
        let mut events = vec![
            cx.observe(&appearance, move |v: &mut Self, appearance, cx| {
                let lang = appearance.read(cx).snapshot().language;
                if previous != lang {
                    previous = lang;
                    v.refresh_strip(cx);
                    // The breakpoints' notes are words of the window's language (FR-UXA-25).
                    v.refresh_debug_gutter(cx);
                    let current = v
                        .language
                        .as_ref()
                        .and_then(|x| x.analysis.clone())
                        .zip(v.held.borrow().clone());
                    if let Some((analysis, held)) = current {
                        v.decorate(analysis, held, cx);
                    }
                }
            }),
            cx.subscribe_in(&editor, window, Self::on_editor_event),
            cx.subscribe(
                &editor,
                |view: &mut Self, _, menu: &hbs_ui::editor::LineMenuRequest, cx| {
                    view.marker_menu = None;
                    view.context_menu(menu.generation, menu.offset, cx);
                },
            ),
            cx.subscribe(
                &editor,
                |view: &mut Self, _, pressed: &hbs_ui::editor::RunMarkerPressed, cx| {
                    view.marker_pressed(pressed, cx);
                },
            ),
            cx.subscribe(
                &editor,
                |view: &mut Self, _, menu: &hbs_ui::editor::GutterMenuRequest, cx| {
                    view.marker_menu = None;
                    view.gutter_menu(menu.generation, menu.row, cx);
                },
            ),
            cx.subscribe_in(&documents, window, Self::on_document_event),
            cx.subscribe(
                &documents,
                |this: &mut SourceView, _, event: &hbs_workspace::BreakpointChange, cx| {
                    if event.document == this.document {
                        this.refresh_debug_gutter(cx);
                    }
                },
            ),
            cx.subscribe(
                &documents,
                |this: &mut SourceView, _, _: &hbs_workspace::LiveLineChanged, cx| {
                    this.refresh_debug_gutter(cx)
                },
            ),
            cx.subscribe_in(services.navigator(), window, Self::on_shared_selection),
        ];
        let language = services.analysis().cloned().map(|service| {
            events.push(cx.subscribe_in(&service, window, Self::on_analysis_event));
            Language::new(service)
        });
        let mut view = SourceView {
            docked_toolbar: false,
            gutter_work: None,
            debug_note: None,
            plan_line: None,
            plan_words: None,
            plan_note: None,
            debug_rows: Arc::from([]),
            services,
            document: id,
            appearance,
            editor,
            held,
            refusal,
            tag,
            followed_line: None,
            reported,
            language,
            context: None,
            marker_menu: None,
            marker_judgments: None,
            facts_view: None,
            _events: events,
        };
        // The run markers' tooltip (package UXR-RUN2, `ux.md` 4.8): the view's words for the
        // widget's place in the gutter.
        let weak = cx.weak_entity();
        view.editor.update(cx, |editor, _| {
            editor.set_run_mark_tooltip(Rc::new(move |row, cx| {
                weak.upgrade()?.read(cx).marker_tooltip(row, cx)
            }))
        });
        view.start_language(window, cx);
        view.refresh_debug_gutter(cx);
        view
    }

    /// Asks the analysis service once for what it holds of the document (9.4 item 1): the
    /// strip follows at once; a published analysis is taken after this update, so that a
    /// notice it causes reaches the subscribers the creator adds now.
    fn start_language(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let id = self.document;
        let Some(language) = &mut self.language else {
            return;
        };
        let service = language.service.read(cx);
        let published = service.snapshot(id);
        language.unsaved = service.unsaved_inputs(id);
        // The strip asks `now` itself.
        self.refresh_strip(cx);
        if let Some(analysis) = published {
            cx.defer_in(window, move |view, window, cx| {
                view.take(analysis, window, cx)
            });
        }
    }

    /// The document the view was built for.
    pub fn document(&self) -> DocumentId {
        self.document
    }

    /// The widget, for the test seam `fixtures::widget::editor_of` only: the harness's
    /// input-method helpers call the input handler of this entity (`hbs_view_source.md` 8).
    /// Product code cannot name it: the feature `fixtures` is never on in a product build.
    #[cfg(feature = "fixtures")]
    pub(crate) fn widget(&self) -> &Entity<DocumentEditor> {
        &self.editor
    }

    /// The source editor's current refusal for a clipboard command, shared with its context menu.
    pub fn clipboard_unavailable(
        &self,
        action: EditorAction,
        cx: &App,
    ) -> Option<hbs_ui::editor::ClipboardRefusal> {
        self.editor.read(cx).clipboard_unavailable(action, cx)
    }

    /// Finish the widget's preedit before the document owner captures the bytes for a save.
    pub fn commit_composition(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), SourceViewError> {
        self.editor
            .update(cx, |editor, cx| editor.commit_composition(window, cx))
            .map_err(SourceViewError::Editor)
    }

    /// Does what the key of `action` does, without the key (`DocumentEditor::perform`;
    /// `hbs_view_source.md` 3.6). A request the service refuses is reported as
    /// `Notice(Rejected(Refused))` and the call is `Ok(())`. `ShowCompletions` makes the
    /// widget ask for completions, which the view answers (9.5).
    pub fn perform(
        &mut self,
        action: EditorAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), SourceViewError> {
        if !self.in_service(cx) {
            return Err(SourceViewError::UnknownDocument);
        }
        self.editor
            .update(cx, |editor, cx| editor.perform(action, window, cx))
            .map_err(SourceViewError::Editor)
    }

    /// Moves the caret (or the selection) to `target` and scrolls it into view
    /// (`hbs_view_source.md` 3.7, 9.8 item 1). Focus does not move. A line, range or test that
    /// is not in the text the view shows is the notice `TargetGone` and the call is `Ok(())`.
    /// A test without a current analysis of the text layer waits, and the next current
    /// analysis resolves it; a new reveal replaces a waiting one.
    pub fn reveal(
        &mut self,
        target: &NavTarget,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), SourceViewError> {
        if !self.in_service(cx) {
            return Err(SourceViewError::UnknownDocument);
        }
        let Some(held) = self.held.borrow().clone() else {
            // Not reached: a document the service holds has its text in the widget.
            return Err(SourceViewError::UnknownDocument);
        };
        let text = held.text.as_ref();
        let start = first_offset(text);
        // Without the analysis service no analysis comes to resolve a test: the start, and
        // the test is gone (9.8 item 1).
        let no_test = matches!(target, NavTarget::Test(_)) && self.language.is_none();
        let place = match target {
            NavTarget::Start => Place::At(start..start),
            NavTarget::Line(id) => {
                line_place(text, *id).map_or(Place::Gone, |at| Place::At(at..at))
            }
            NavTarget::Range { range, revision } => {
                // A range of another revision cannot be moved to this text.
                let current = revision.is_none_or(|revision| revision == held.revision);
                if current
                    && range.start <= range.end
                    && is_caret_place(text, range.start)
                    && is_caret_place(text, range.end)
                {
                    Place::At(byte_range(*range))
                } else {
                    Place::Gone
                }
            }
            NavTarget::Test(_) if no_test => Place::At(start..start),
            NavTarget::Test(key) => self.test_place(key, &held, cx),
            NavTarget::Position { line, column, .. } => {
                position_place(text, *line, *column).map_or(Place::Gone, |at| Place::At(at..at))
            }
        };
        // A line of the 「찾기」 panel whose text is not the one found (package UXR-NAV).
        let changed = match (target, &place) {
            (
                NavTarget::Position {
                    line,
                    expect: Some(expect),
                    ..
                },
                Place::At(_),
            ) => line_text(text, *line).is_some_and(|now| now != &**expect),
            _ => false,
        };
        match place {
            Place::Wait => {
                if let (Some(language), NavTarget::Test(key)) = (&mut self.language, target) {
                    language.pending = Some(key.clone());
                }
                Ok(())
            }
            Place::Gone => {
                self.forget_pending();
                self.notice(SourceNotice::TargetGone, cx);
                Ok(())
            }
            Place::At(place) => {
                self.select_and_reveal(place, window, cx)
                    .map_err(SourceViewError::Editor)?;
                self.forget_pending();
                if no_test {
                    self.notice(SourceNotice::TargetGone, cx);
                }
                if changed {
                    self.notice(SourceNotice::LineChanged, cx);
                }
                Ok(())
            }
        }
    }

    /// Where the test `key` is: the line of its first outline entry in the analysis held when
    /// that analysis is of the held revision and its text layer is current; else it waits.
    fn test_place(&self, key: &TestKey, held: &Held, cx: &App) -> Place {
        let Some(language) = &self.language else {
            return Place::Wait;
        };
        let now = language.service.read(cx).now(self.document);
        let current = language.analysis.as_ref().filter(|analysis| {
            analysis.key.revision == held.revision && text_current(&analysis.key, now.as_ref())
        });
        let Some(analysis) = current else {
            return Place::Wait;
        };
        match test_line(analysis, key).and_then(|line| line_place(&held.text, line)) {
            Some(at) => Place::At(at..at),
            None => Place::Gone,
        }
    }

    /// Where the caret is and which line is shown first (package UXR-WORK, `ux.md` 2.1.1
    /// 「캐럿과 스크롤의 복원」): the caret's line and column (from 1, the column in Unicode
    /// scalars) and the first line of the viewport. `None` for a view without text.
    pub fn place(&self, cx: &App) -> Option<ViewPlace> {
        let held = self.held.borrow();
        let text = held.as_ref()?.text.as_ref();
        let editor = self.editor.read(cx);
        let head = editor.selection().head;
        let lines = text.lines();
        let index = lines
            .partition_point(|line| line.content.start <= head)
            .checked_sub(1)?;
        let line = lines.get(index)?;
        let before = text
            .as_str()
            .get(line.content.start..head.min(line.content.end))?;
        let column = before.chars().count() + 1;
        let top = editor.top_row().min(lines.len().saturating_sub(1));
        Some(ViewPlace {
            line: u32::try_from(index + 1).ok()?,
            column: u32::try_from(column).ok()?,
            top_line: u32::try_from(top + 1).ok()?,
        })
    }

    /// Puts the caret on `place` and shows its `top_line` first (package UXR-WORK, `ux.md`
    /// 2.1.1 「캐럿과 스크롤의 복원」). A caret place or a top line the text does not have now
    /// leaves the view at the start of the document: no other place is made up, and nothing is
    /// said. `Ok(true)` when the place was restored, `Ok(false)` when the view went to the start.
    /// Focus does not move.
    pub fn restore_place(
        &mut self,
        place: ViewPlace,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<bool, SourceViewError> {
        if !self.in_service(cx) {
            return Err(SourceViewError::UnknownDocument);
        }
        let Some(held) = self.held.borrow().clone() else {
            return Err(SourceViewError::UnknownDocument);
        };
        let text = held.text.as_ref();
        let caret = position_place(text, place.line, Some(place.column));
        let top = usize::try_from(place.top_line)
            .ok()
            .and_then(|line| line.checked_sub(1))
            .filter(|top| *top < text.lines().len());
        let (at, top, restored) = match (caret, top) {
            (Some(at), Some(top)) => (at, top, true),
            _ => (first_offset(text), 0, false),
        };
        self.editor
            .update(cx, |editor, cx| {
                editor.set_selection(Selection::caret(at), window, cx)?;
                editor.scroll_to_row(top, cx)
            })
            .map_err(SourceViewError::Editor)?;
        self.forget_pending();
        Ok(restored)
    }

    /// Selects `place` forward (the anchor at the start, the caret at the end) and reveals
    /// it.
    fn select_and_reveal(
        &mut self,
        place: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), EditorError> {
        let selection = Selection {
            anchor: place.start,
            head: place.end,
        };
        self.editor.update(cx, |editor, cx| {
            editor.set_selection(selection, window, cx)?;
            editor.reveal(place, window, cx)
        })
    }

    /// Drops a waiting test reveal: a newer reveal replaced it.
    fn forget_pending(&mut self) {
        if let Some(language) = &mut self.language {
            language.pending = None;
        }
    }

    /// The record of the last frame.
    pub fn frame(&self, cx: &App) -> SourceViewFrame {
        let editor = self.editor.read(cx);
        let (revision, text) = match self.held.borrow().as_ref() {
            Some(held) => (Some(held.revision), Some(Arc::clone(&held.text))),
            None => (None, None),
        };
        let language = self.language.as_ref();
        let decorated = language.and_then(|language| {
            let decorated = language.decorated.as_ref()?;
            let key = decorated.analysis.key;
            Some((key, language.freshness_of(&key)))
        });
        SourceViewFrame {
            document: self.document,
            revision,
            text,
            generation: editor.generation(),
            selection: editor.selection(),
            editor: editor.frame().clone(),
            strip: language.map_or_else(|| Arc::from([]), |language| language.strip.clone()),
            analysis: decorated.map(|(key, _)| key),
            freshness: decorated.map(|(_, freshness)| freshness),
            pending_reveal: language.and_then(|language| language.pending.clone()),
            followed_line: self.followed_line,
        }
    }

    /// Whether the documents service holds the view's document.
    fn in_service(&self, cx: &App) -> bool {
        self.services
            .documents()
            .read(cx)
            .snapshot(self.document)
            .is_some()
    }

    /// Emits `notice` for the assembly to show; the view draws none (3.5 item 4). A refusal of
    /// the host whose reason the user can act on (a DUT profile or bench file that is read-only
    /// while the bench is armed) is `EditRefused` with that reason, not the kit's
    /// `Rejected(Refused)` (FR-UXA-2).
    pub(crate) fn notice(&mut self, notice: SourceNotice, cx: &mut Context<Self>) {
        let refusal = self.refusal.borrow_mut().take();
        // The service's reason goes with every refusal it made, not only the safety lock: the
        // kit only knows that the edit was refused (FR-UXA-34).
        let notice = match (notice, refusal) {
            (SourceNotice::Rejected(EditorError::Refused), Some(failure)) => {
                SourceNotice::EditRefused(failure)
            }
            (notice, _) => notice,
        };
        cx.emit(SourceViewEvent::Notice(notice));
    }

    fn on_editor_event(
        &mut self,
        _: &Entity<DocumentEditor>,
        event: &EditorEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            // In the order received, none left out (3.5 item 1, ER-4).
            EditorEvent::ToggleBreakpoint { generation, row } => {
                if *generation == self.editor.read(cx).generation()
                    && let Err(reason) = self.toggle_breakpoint_row(*row, cx)
                {
                    self.notice(SourceNotice::Breakpoint(reason), cx);
                }
            }
            EditorEvent::Rejected(error) => self.notice(SourceNotice::Rejected(*error), cx),
            EditorEvent::RenderFailed(text) => {
                self.notice(SourceNotice::RenderFailed(text.clone()), cx)
            }
            EditorEvent::FindRequested(request) => self.find(request, cx),
            EditorEvent::ReplaceRequested(request) => self.replace(request, window, cx),
            EditorEvent::SelectionChanged(selection) => self.report_caret(*selection, cx),
            EditorEvent::CompletionRequested {
                generation,
                offset,
                typed,
            } => self.complete(*generation, *offset, *typed, window, cx),
            EditorEvent::QuickFixRequested { generation, mark } => {
                self.quick_fix(*generation, *mark, window, cx)
            }
            EditorEvent::MenuAccepted {
                generation,
                purpose: MenuPurpose::Context,
                index,
            } => {
                if !self.marker_accepted(*generation, *index, cx) {
                    self.context_accepted(*generation, *index, window, cx)
                }
            }
            EditorEvent::MenuAccepted {
                generation,
                purpose,
                index,
            } => self.accept(*generation, *purpose, *index, window, cx),
            EditorEvent::MenuDismissed => {
                self.context = None;
                self.marker_menu = None;
                if let Some(language) = &mut self.language {
                    language.menu = None;
                }
            }
            EditorEvent::FindClosed => {}
        }
    }

    fn on_document_event(
        &mut self,
        _: &Entity<Documents>,
        event: &DocumentEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            DocumentEvent::Changed { id, snapshot } if *id == self.document => {
                self.changed(snapshot, window, cx);
                self.refresh_debug_gutter(cx)
            }
            // Saves, reloads and other documents change nothing the view shows (3.3 item 6).
            // After `Closed` the view keeps its last text; the service refuses every edit of
            // it and `perform` and `reveal` answer `UnknownDocument` (3.3 item 5).
            DocumentEvent::Changed { .. }
            | DocumentEvent::Opened { .. }
            | DocumentEvent::OpenFailed { .. }
            | DocumentEvent::Saved { .. }
            | DocumentEvent::SaveFailed { .. }
            | DocumentEvent::Closed { .. }
            | DocumentEvent::Created { .. }
            | DocumentEvent::CreateFailed { .. }
            | DocumentEvent::Reloaded { .. }
            | DocumentEvent::ReloadFailed { .. } => {}
        }
    }

    /// The analysis service's events for this document (9.4 item 1): a new analysis, a stale
    /// one, the files read from their saved bytes, and completion lists (9.5 item 2).
    fn on_analysis_event(
        &mut self,
        _: &Entity<Analysis>,
        event: &AnalysisEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            AnalysisEvent::Updated { id, analysis } if *id == self.document => {
                self.take(Arc::clone(analysis), window, cx);
                self.refresh_debug_gutter(cx)
            }
            AnalysisEvent::Stale { id } if *id == self.document => {
                self.refresh_strip(cx);
                self.refresh_debug_gutter(cx)
            }
            AnalysisEvent::UnsavedInputs { id, paths } if *id == self.document => {
                if let Some(language) = &mut self.language {
                    language.unsaved = Arc::clone(paths);
                }
                self.refresh_debug_gutter(cx);
                self.refresh_strip(cx)
            }
            AnalysisEvent::Completions(list) => self.completions(list, window, cx),
            AnalysisEvent::Updated { .. }
            | AnalysisEvent::Stale { .. }
            | AnalysisEvent::UnsavedInputs { .. }
            | AnalysisEvent::Form(_)
            | AnalysisEvent::Declaration(_) => {}
        }
    }

    /// A change of the document (3.3 items 2 to 4).
    fn changed(
        &mut self,
        snapshot: &DocumentSnapshot,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(held) = self.held.borrow().clone() else {
            // The view shows no text of this document.
            return;
        };
        // Revisions rise with every change of one document (`hbs_text` `Revision`). Up to the
        // held one, the widget holds this text already (the host made it) or went past it
        // (a step of the host came after it): nothing to give.
        if snapshot.revision <= held.revision {
            return;
        }
        let change = match snapshot.last_change {
            Some(change) if change.before == held.revision => {
                let whole = ByteRange {
                    start: 0,
                    end: held.text.as_bytes().len(),
                };
                if change.cause == ChangeCause::Reload && change.span.old == whole {
                    // Another text: the caret to its start (plan 5.3 item 2).
                    SourceChange::Reset
                } else {
                    SourceChange::Replaced {
                        old: byte_range(change.span.old),
                        new: byte_range(change.span.new),
                    }
                }
            }
            // A change of a revision the widget does not hold: its span does not fit the
            // held text.
            _ => SourceChange::Reset,
        };
        let source: Rc<dyn EditorSource> = Rc::new(DocumentText::new(Arc::clone(&snapshot.text)));
        let taken = self.editor.update(cx, |editor, cx| {
            let replaced = matches!(change, SourceChange::Replaced { .. });
            match editor.set_source(Rc::clone(&source), change, window, cx) {
                // The widget refused the pair: the same source as another text (46.9).
                Err(EditorError::Input(InputError::InvalidRange)) if replaced => {
                    editor.set_source(source, SourceChange::Reset, window, cx)
                }
                other => other,
            }
        });
        match taken {
            Ok(()) => *self.held.borrow_mut() = Some(Held::of(snapshot)),
            Err(error) => self.notice(SourceNotice::Rejected(error), cx),
        }
    }

    /// Follow another view without focusing the editor or echoing its caret notification.
    fn on_shared_selection(
        &mut self,
        _: &Entity<Navigator>,
        event: &NavigatorEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let NavigatorEvent::SelectionChanged(selection) = event else {
            return;
        };
        if selection.document != self.document
            || selection.by == self.tag
            || self.editor.read(cx).composition().is_some()
        {
            return;
        }
        let offset = self.held.borrow().as_ref().and_then(|held| {
            held.text
                .line(selection.line)
                .map(|line| line.content.start.max(first_offset(&held.text)))
        });
        let Some(offset) = offset else { return };
        match self.select_and_reveal(offset..offset, window, cx) {
            Ok(()) => {
                self.reported = Some(selection.line);
                self.followed_line = Some(selection.line);
                cx.notify();
            }
            Err(error) => self.notice(SourceNotice::Rejected(error), cx),
        }
    }

    /// Makes the caret's line the shared selection when the shared selection names another
    /// document or none (FR-UXA-4): the assembly calls it when the view's tab becomes the
    /// visible one, so the panels that follow the shared selection follow the document on
    /// screen. A selection already in this document stays as it is: it may be a line another
    /// view of the same document chose. Nothing happens for a view without text or with the
    /// caret on the end row of a text that ends with a line break.
    pub fn share_selection(&mut self, cx: &mut Context<Self>) {
        let shared = self.services.navigator().read(cx).selection();
        if shared.is_some_and(|shared| shared.document == self.document) {
            return;
        }
        let selection = self.editor.read(cx).selection();
        self.reported = None;
        self.report_caret(selection, cx);
    }

    /// Reports the caret's line to the shared selection when it moved to another line (9.8
    /// item 2): one binary search over the line table, nothing on a move within the line.
    fn report_caret(&mut self, selection: Selection, cx: &mut Context<Self>) {
        let Some(held) = self.held.borrow().clone() else {
            return;
        };
        // The end row of a text that ends with a line break has no line: nothing to report.
        let Some(line) = line_at(&held.text, selection.head) else {
            return;
        };
        if self.reported == Some(line) {
            return;
        }
        self.reported = Some(line);
        let shared = SelectionSnapshot {
            document: self.document,
            line,
            range: Some(ByteRange {
                start: selection.head,
                end: selection.head,
            }),
            revision: held.revision,
            by: self.tag,
        };
        self.services
            .navigator()
            .update(cx, |navigator, cx| navigator.select(shared, cx));
    }

    /// Takes `analysis` when it is of the revision the widget holds (9.4 item 1): its indent
    /// unit, the strip, the decorations (built in the background), and a waiting test reveal.
    /// An analysis of another revision is late and dropped (9.10, G-10).
    fn take(
        &mut self,
        analysis: Arc<DocumentAnalysis>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(held) = self.held.borrow().clone() else {
            return;
        };
        let Some(language) = &mut self.language else {
            return;
        };
        if analysis.key.revision != held.revision {
            return;
        }
        language.analysis = Some(Arc::clone(&analysis));
        self.give_indent(&analysis, cx);
        self.refresh_strip(cx);
        self.decorate(analysis, held, cx);
        self.resolve_pending(window, cx);
    }

    /// Gives the widget the indent unit of `analysis` when it is the first or another one
    /// (9.4 item 3): `SOURCE_INDENT_DEFAULT` without a unit. A unit the kit refuses is the
    /// notice `Rejected(Options)` and the options stay.
    fn give_indent(&mut self, analysis: &DocumentAnalysis, cx: &mut Context<Self>) {
        let unit = analysis
            .indent_unit
            .unwrap_or(usize::from(SOURCE_INDENT_DEFAULT));
        let Some(language) = &mut self.language else {
            return;
        };
        if language.indent_unit == Some(unit) {
            return;
        }
        language.indent_unit = Some(unit);
        let options = u8::try_from(unit)
            .map_err(|_| EditorError::Options)
            .and_then(indent_options);
        match options {
            Ok(options) => self
                .editor
                .update(cx, |editor, cx| editor.set_options(options, cx)),
            Err(error) => self.notice(SourceNotice::Rejected(error), cx),
        }
    }

    /// Asks `now` again and makes the strip (9.4 item 4).
    fn refresh_strip(&mut self, cx: &mut Context<Self>) {
        let lang = self.appearance.read(cx).snapshot().language;
        let id = self.document;
        let Some(language) = &mut self.language else {
            return;
        };
        language.now = language.service.read(cx).now(id);
        let freshness = match &language.analysis {
            Some(analysis) => language.freshness_of(&analysis.key),
            None => [Freshness::Stale; 3],
        };
        let items = strip_rows_in(
            lang,
            language.analysis.as_deref(),
            freshness,
            &language.unsaved,
        );
        language.set_strip(items);
        cx.notify();
    }

    /// Builds the decorations of `analysis` over the held text on the background executor and
    /// gives them to the widget if it still holds that text (9.4 item 2).
    fn decorate(&mut self, analysis: Arc<DocumentAnalysis>, held: Held, cx: &mut Context<Self>) {
        let lang = self.appearance.read(cx).snapshot().language;
        let generation = self.editor.read(cx).generation();
        let Some(language) = &mut self.language else {
            return;
        };
        let stale = !text_current(&analysis.key, language.now.as_ref());
        language.builds += 1;
        let build = language.builds;
        let test_file = self
            .services
            .documents()
            .read(cx)
            .snapshot(self.document)
            .is_some_and(|doc| hbs_workspace::kind_of(&doc.path) == hbs_workspace::FileKind::Test);
        let made = {
            let analysis = Arc::clone(&analysis);
            cx.background_spawn(async move {
                let (decorations, findings) = decorations_of(lang, &analysis, &held.text, stale)?;
                let roots = analysis
                    .outline
                    .iter()
                    .enumerate()
                    .filter_map(|(i, e)| (e.depth == 0).then_some(i))
                    .collect();
                // The run markers: the rows of the top-level `test` lines in the held text.
                let runs = if test_file {
                    analysis
                        .outline
                        .iter()
                        .filter(|e| {
                            e.depth == 0
                                && e.kind
                                    == hbs_workspace::OutlineKind::Script(
                                        hbs_script::OutlineKind::Test,
                                    )
                        })
                        .filter_map(|e| {
                            let row = held.text.line(e.line)?.number.checked_sub(1)?;
                            Some((row, e.test.clone()?))
                        })
                        .collect()
                } else {
                    std::collections::BTreeMap::new()
                };
                Ok((
                    decorations,
                    Decorated {
                        analysis,
                        findings,
                        roots,
                        runs: Arc::new(runs),
                    },
                ))
            })
        };
        // `None` when the view was released before the build ended: nobody is left to draw.
        cx.spawn(async move |this, cx| -> Option<()> {
            let made = made.await;
            this.update(cx, |view, cx| view.decorated(build, generation, made, cx))
                .ok()
        })
        .detach();
    }

    /// The end of a decoration build: given to the widget for `generation` when no later build
    /// started; the widget refuses it (`Ok(false)`) when it took another source since.
    fn decorated(
        &mut self,
        build: u64,
        generation: u64,
        made: Result<(Decorations, Decorated), EditorError>,
        cx: &mut Context<Self>,
    ) {
        if self
            .language
            .as_ref()
            .is_none_or(|language| language.builds != build)
        {
            return;
        }
        let (decorations, prepared) = match made {
            Ok(made) => made,
            Err(error) => {
                self.notice(SourceNotice::Rejected(error), cx);
                return;
            }
        };
        let runs: std::collections::BTreeSet<usize> = prepared.runs.keys().copied().collect();
        let given = self.editor.update(cx, |editor, cx| {
            let given = editor.set_decorations(generation, decorations, cx)?;
            // The run markers of the same text (package UXR-TEST).
            let marked = if given {
                editor
                    .set_run_marks(generation, Arc::new(runs), cx)
                    .map(|_| ())
            } else {
                Ok(())
            };
            Ok::<_, EditorError>((given, marked))
        });
        match given {
            Ok((true, marked)) => {
                if let Some(language) = &mut self.language {
                    language.decorated = Some(prepared);
                }
                if marked.is_err() {
                    self.notice(
                        SourceNotice::Breakpoint(hbs_workspace::BreakpointError::NoLine),
                        cx,
                    );
                }
                cx.notify();
            }
            Ok((false, _)) => {}
            Err(error) => self.notice(SourceNotice::Rejected(error), cx),
        }
    }

    /// Reveals the waiting test against the analysis held when it is current (9.8 item 1). A
    /// reveal the widget refuses while composing waits for the next current analysis.
    fn resolve_pending(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(held) = self.held.borrow().clone() else {
            return;
        };
        let Some(key) = self
            .language
            .as_ref()
            .and_then(|language| language.pending.clone())
        else {
            return;
        };
        let place = match self.test_place(&key, &held, cx) {
            Place::Wait => return,
            Place::Gone => {
                self.forget_pending();
                self.notice(SourceNotice::TargetGone, cx);
                return;
            }
            Place::At(place) => place,
        };
        match self.select_and_reveal(place, window, cx) {
            Ok(()) => self.forget_pending(),
            Err(EditorError::Input(InputError::Composing)) => {}
            Err(error) => {
                self.forget_pending();
                self.notice(SourceNotice::Rejected(error), cx);
            }
        }
    }

    /// The widget's completion request (9.5 item 1).
    fn complete(
        &mut self,
        generation: u64,
        offset: usize,
        typed: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(service) = self
            .language
            .as_ref()
            .map(|language| language.service.clone())
        else {
            if !typed {
                self.notice(
                    SourceNotice::CompletionUnavailable(CompletionUnavailable::NoAnalysis),
                    cx,
                );
            }
            return;
        };
        // A typed request of an editor without focus gets no menu (S2-CG decisions 17 (c)).
        if typed && !self.editor.read(cx).focus_handle(cx).is_focused(window) {
            return;
        }
        let base = self.held.borrow().as_ref().map(|held| held.revision);
        let id = self.document;
        let asked = match base {
            Some(base) => {
                service.update(cx, |analysis, cx| analysis.complete(id, base, offset, cx))
            }
            None => Err(AnalysisError::UnknownDocument),
        };
        match asked {
            Ok(request) => {
                if let Some(language) = &mut self.language {
                    language.asked = Some(Asked {
                        request,
                        generation,
                        typed,
                    });
                }
            }
            // A typed request that cannot be answered stays silent (`ux.md` 4.8).
            Err(_) if typed => {}
            Err(error) => self.notice(
                SourceNotice::CompletionUnavailable(CompletionUnavailable::Refused(error)),
                cx,
            ),
        }
    }

    /// A completion list (9.5 item 2): used when it answers the request the view waits for,
    /// for the revision the widget holds, the current registry generation and the widget's
    /// generation of the request, while the widget has focus; else dropped.
    fn completions(
        &mut self,
        list: &Arc<CompletionList>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let lang = self.appearance.read(cx).snapshot().language;
        let id = self.document;
        let held = self.held.borrow().as_ref().map(|held| held.revision);
        let generation = self.editor.read(cx).generation();
        let Some(language) = &mut self.language else {
            return;
        };
        let Some(asked) = language.asked.filter(|asked| asked.request == list.request) else {
            return;
        };
        language.asked = None;
        let now = language.service.read(cx).now(id);
        let registry = now.map(|now| now.registry);
        // A list made for another chosen DUT profile names that profile's procedures and
        // values: it is dropped as one of another text is (GEN-X-06).
        let current = list.document == id
            && Some(list.revision) == held
            && registry == Some(list.registry)
            && now.map(|now| now.context) == Some(list.context)
            && generation == asked.generation;
        if !current {
            return;
        }
        // A list that comes after focus left the widget gets no menu (S2-CG decisions 17 (c),
        // 9.5 item 2): the keys would go elsewhere and the menu would stay until the next
        // selection change. Nothing is shown and nothing is said; the request is forgotten.
        if !self.editor.read(cx).focus_handle(cx).is_focused(window) {
            return;
        }
        if list.items.is_empty() {
            // Nothing to choose from: no menu; a completion menu still shown holds the items
            // of an earlier text and closes [출발점]. An explicit request says why, or that
            // there is nothing (FR-UXA-28, FR-UXA-52); a typed one stays silent (`ux.md` 4.8).
            if matches!(language.menu, Some(MenuShown::Completion { .. })) {
                language.menu = None;
                let closed = self.editor.update(cx, |editor, cx| {
                    editor.set_menu(asked.generation, None, window, cx)
                });
                if let Err(error) = closed {
                    self.notice(SourceNotice::Rejected(error), cx);
                }
            }
            if !asked.typed {
                let notice = match &list.problem {
                    Some(problem) => SourceNotice::CompletionUnavailable(
                        CompletionUnavailable::Ambiguous(problem.clone()),
                    ),
                    None => SourceNotice::NoCompletions,
                };
                self.notice(notice, cx);
            }
            return;
        }
        let menu = EditorMenu {
            purpose: MenuPurpose::Completion,
            anchor: list.offset,
            items: list
                .items
                .iter()
                .map(|item| {
                    let mut row = completion_menu_item_in(lang, item);
                    // A `$dut.` value or a `dut.` procedure names the profile it came from
                    // (GEN-R-7): the chosen one, which need not be a profile the test runs on.
                    if profile_item(item) {
                        row.detail = list
                            .profile
                            .as_deref()
                            .and_then(Path::file_name)
                            .map(|name| name.to_string_lossy().into_owned().into());
                    }
                    row
                })
                .collect(),
            left_out: list.left_out,
        };
        let shown = self.editor.update(cx, |editor, cx| {
            editor.set_menu(asked.generation, Some(menu), window, cx)
        });
        match shown {
            Ok(true) => {
                if let Some(language) = &mut self.language {
                    language.menu = Some(MenuShown::Completion {
                        generation: asked.generation,
                        list: Arc::clone(list),
                    });
                }
            }
            Ok(false) => {}
            Err(error) => self.notice(SourceNotice::Rejected(error), cx),
        }
    }

    /// The widget's quick-fix request for the mark `mark` of the decorations it holds (9.6
    /// item 1).
    fn quick_fix(
        &mut self,
        generation: u64,
        mark: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let lang = self.appearance.read(cx).snapshot().language;
        let id = self.document;
        let Some(language) = &self.language else {
            return;
        };
        let Some(decorated) = language.decorated.clone() else {
            return;
        };
        let Some(finding) = decorated
            .findings
            .get(mark)
            .and_then(|&index| decorated.analysis.findings.get(index))
        else {
            return;
        };
        let key = decorated.analysis.key;
        let now = language.service.read(cx).now(id);
        if !text_current(&key, now.as_ref()) {
            // The fix belongs to the revision of its analysis (`ux.md` 4.8).
            self.notice(SourceNotice::FixStale, cx);
            return;
        }
        match &finding.fix {
            FixState::Fix(patches) => {
                let menu = EditorMenu {
                    purpose: MenuPurpose::QuickFix,
                    anchor: finding.diagnostic.range.start,
                    items: Arc::from([quick_fix_menu_item_in(lang, finding.diagnostic.kind.0)]),
                    left_out: 0,
                };
                let shown = self.editor.update(cx, |editor, cx| {
                    editor.set_menu(generation, Some(menu), window, cx)
                });
                match shown {
                    Ok(true) => {
                        if let Some(language) = &mut self.language {
                            language.menu = Some(MenuShown::QuickFix {
                                generation,
                                key,
                                patches: Arc::clone(patches),
                            });
                        }
                    }
                    Ok(false) => {}
                    Err(error) => self.notice(SourceNotice::Rejected(error), cx),
                }
            }
            FixState::ConvertAgain(line) => {
                let menu = EditorMenu {
                    purpose: MenuPurpose::QuickFix,
                    anchor: finding.diagnostic.range.start,
                    items: Arc::from([quick_fix_menu_item_in(lang, finding.diagnostic.kind.0)]),
                    left_out: 0,
                };
                let line = *line;
                let shown = self.editor.update(cx, |editor, cx| {
                    editor.set_menu(generation, Some(menu), window, cx)
                });
                match shown {
                    Ok(true) => {
                        if let Some(language) = &mut self.language {
                            language.menu = Some(MenuShown::ConvertAgain {
                                generation,
                                key,
                                line,
                            });
                        }
                    }
                    Ok(false) => {}
                    Err(error) => self.notice(SourceNotice::Rejected(error), cx),
                }
            }
            FixState::ChooseDeclared(range) => {
                let menu = EditorMenu {
                    purpose: MenuPurpose::QuickFix,
                    anchor: finding.diagnostic.range.start,
                    items: Arc::from([hbs_ui::editor::MenuItem {
                        label: crate::tables::CHOOSE_DECLARED.text(lang).into(),
                        detail: None,
                        help: None,
                        note: None,
                    }]),
                    left_out: 0,
                };
                let range = *range;
                let shown = self.editor.update(cx, |editor, cx| {
                    editor.set_menu(generation, Some(menu), window, cx)
                });
                match shown {
                    Ok(true) => {
                        if let Some(language) = &mut self.language {
                            language.menu = Some(MenuShown::ChooseDeclared {
                                generation,
                                key,
                                range,
                            });
                        }
                    }
                    Ok(false) => {}
                    Err(error) => self.notice(SourceNotice::Rejected(error), cx),
                }
            }
            FixState::Refused(refusal) => self.notice(SourceNotice::FixRefused(*refusal), cx),
            // The widget does not ask for these (`offers_fix` is false).
            FixState::NoFix | FixState::NoFixFunction => {}
        }
    }

    /// The widget asks for the context menu at `offset` ("원문의 문맥 메뉴", FR-UXA-53): the
    /// kit's four clipboard items, then, when the line at `offset` holds a breakpoint, the item
    /// that turns it off or on (package UXR-W3M, `ux.md` 7.2: the menu of the gutter's mark,
    /// opened on its line), then the structure item, which cannot be chosen in a document that is
    /// no test file. A refusal of the widget is a notice.
    fn context_menu(&mut self, generation: u64, offset: usize, cx: &mut Context<Self>) {
        let language = self.appearance.read(cx).snapshot().language;
        let documents = self.services.documents().read(cx);
        let doc = documents.snapshot(self.document);
        let test = doc
            .as_ref()
            .is_some_and(|doc| hbs_workspace::kind_of(&doc.path) == hbs_workspace::FileKind::Test);
        let breakpoint = doc
            .as_ref()
            .and_then(|doc| self.menu_breakpoint(menu_line(&doc.text, offset)?, cx));
        let editor = self.editor.read(cx);
        if generation != editor.generation() {
            return;
        }
        let mut items = editor.clipboard_items(cx);
        items.extend(breakpoint.map(|at| breakpoint_item(language, at)));
        items.push(ContextItem {
            label: CONTEXT_EDIT_STRUCTURE.text(language).into(),
            detail: None,
            unavailable: (!test).then(|| CONTEXT_NOT_A_TEST_FILE.text(language).into()),
        });
        let shown = ContextShown::Text {
            generation,
            offset,
            breakpoint,
        };
        self.show_context(generation, offset, items, shown, cx);
    }

    /// The right button on a breakpoint's mark in the gutter (package UXR-T1, `ux.md` 7.2): the
    /// menu of that line's breakpoint, the one item that turns it off or on. A mark on a line
    /// that holds no breakpoint (where a moved one stops) opens the line's own menu, which has
    /// no such item.
    fn gutter_menu(&mut self, generation: u64, row: usize, cx: &mut Context<Self>) {
        let doc = self.services.documents().read(cx).snapshot(self.document);
        let line = doc.as_ref().and_then(|doc| doc.text.lines().get(row));
        let Some((line, offset)) = line.map(|line| (line.id, line.range.start)) else {
            return;
        };
        let Some(at) = self.menu_breakpoint(line, cx) else {
            self.context_menu(generation, offset, cx);
            return;
        };
        let item = breakpoint_item(self.appearance.read(cx).snapshot().language, at);
        let shown = ContextShown::Breakpoint { generation, at };
        self.show_context(generation, offset, vec![item], shown, cx);
    }

    /// The breakpoint of `line`, and whether a menu's item turns it on; `None` for a line
    /// without one.
    fn menu_breakpoint(&self, line: LineId, cx: &App) -> Option<MenuBreakpoint> {
        let set = self
            .services
            .documents()
            .read(cx)
            .breakpoints(self.document)?;
        set.contains(line).then(|| (line, !set.is_on(line)))
    }

    /// Shows `items` as the context menu at `offset`; `shown` is what accepting one does.
    fn show_context(
        &mut self,
        generation: u64,
        offset: usize,
        items: Vec<ContextItem>,
        shown: ContextShown,
        cx: &mut Context<Self>,
    ) {
        let taken = self.editor.update(cx, |editor, cx| {
            editor.show_context_menu(generation, offset, items, cx)
        });
        match taken {
            Ok(true) => {
                self.context = Some(shown);
                // The context menu took the place of a completion or quick-fix menu.
                if let Some(language) = &mut self.language {
                    language.menu = None;
                }
            }
            Ok(false) => {}
            Err(error) => self.notice(SourceNotice::Rejected(error), cx),
        }
    }

    /// The item `index` of the context menu was accepted ("원문의 문맥 메뉴"): a clipboard item
    /// does what its key does; the structure item asks for the structure editor at the line of
    /// the menu ([`AuthorLine`]).
    fn context_accepted(
        &mut self,
        generation: u64,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(shown) = self.context.take() else {
            return;
        };
        let (offset, breakpoint) = match shown {
            ContextShown::Text {
                generation: shown,
                offset,
                breakpoint,
            } if shown == generation => (offset, breakpoint),
            ContextShown::Breakpoint {
                generation: shown,
                at,
            } if shown == generation => {
                if index == 0 {
                    self.set_menu_breakpoint(at, cx);
                }
                return;
            }
            _ => return,
        };
        if let Some(&action) = CONTEXT_CLIPBOARD_ACTIONS.get(index) {
            let done = self
                .editor
                .update(cx, |editor, cx| editor.perform(action, window, cx));
            if let Err(error) = done {
                self.notice(SourceNotice::Rejected(error), cx);
            }
            return;
        }
        if let Some(at) = breakpoint
            && index == CONTEXT_CLIPBOARD_ACTIONS.len()
        {
            self.set_menu_breakpoint(at, cx);
            return;
        }
        let Some(doc) = self.services.documents().read(cx).snapshot(self.document) else {
            return;
        };
        if hbs_workspace::kind_of(&doc.path) != hbs_workspace::FileKind::Test {
            return;
        }
        cx.emit(AuthorLine(menu_line(&doc.text, offset)));
    }

    /// Turns the breakpoint of a menu's item on or off in its place; a refusal is a notice.
    fn set_menu_breakpoint(&mut self, (line, on): MenuBreakpoint, cx: &mut Context<Self>) {
        let id = self.document;
        let done = self
            .services
            .documents()
            .update(cx, |d, cx| d.set_breakpoint_enabled(id, line, on, cx));
        if let Err(reason) = done {
            self.notice(SourceNotice::Breakpoint(reason), cx);
        }
    }

    /// An accepted menu item: the completion item's patches, or the fix's, as one edit (9.5
    /// item 3, 9.6 item 2). A fix whose text layer went stale since is not applied.
    fn accept(
        &mut self,
        generation: u64,
        purpose: MenuPurpose,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id = self.document;
        let Some(language) = &mut self.language else {
            return;
        };
        let edits = match (purpose, language.menu.take()) {
            (
                MenuPurpose::Completion,
                Some(MenuShown::Completion {
                    generation: shown,
                    list,
                }),
            ) if shown == generation => {
                // Candidates of another chosen DUT profile are not taken (GEN-X-06).
                let now = language.service.read(cx).now(id);
                if now.map(|now| now.context) != Some(list.context) {
                    let closed = self.editor.update(cx, |editor, cx| {
                        editor.set_menu(generation, None, window, cx)
                    });
                    if let Err(error) = closed {
                        self.notice(SourceNotice::Rejected(error), cx);
                    }
                    return;
                }
                match list.items.get(index) {
                    Some(item) => patch_edits(&item.patches),
                    None => return,
                }
            }
            (
                MenuPurpose::QuickFix,
                Some(MenuShown::QuickFix {
                    generation: shown,
                    key,
                    patches,
                }),
            ) if shown == generation => {
                let now = language.service.read(cx).now(id);
                if !text_current(&key, now.as_ref()) {
                    self.notice(SourceNotice::FixStale, cx);
                    return;
                }
                patch_edits(&patches)
            }
            (
                MenuPurpose::QuickFix,
                Some(MenuShown::ConvertAgain {
                    generation: shown,
                    key,
                    line,
                }),
            ) if shown == generation => {
                let now = language.service.read(cx).now(id);
                if !text_current(&key, now.as_ref()) {
                    self.notice(SourceNotice::FixStale, cx);
                    return;
                }
                self.convert_again(line, cx);
                return;
            }
            (
                MenuPurpose::QuickFix,
                Some(MenuShown::ChooseDeclared {
                    generation: shown,
                    key,
                    range,
                }),
            ) if shown == generation => {
                let now = language.service.read(cx).now(id);
                if !text_current(&key, now.as_ref()) {
                    self.notice(SourceNotice::FixStale, cx);
                    return;
                }
                cx.emit(ChooseDeclaredName {
                    revision: key.revision,
                    range,
                });
                return;
            }
            // A menu the view did not give.
            _ => return,
        };
        self.edit_widget(generation, edits, EditKind::Program, window, cx);
    }

    /// `이 줄 다시 변환` / `Convert this line again` on the caret's line (ADR 0056 decision 9,
    /// package CSVD-G): the palette command's way to the quick fix of an `unconverted` line.
    /// The line is converted again with the packs' maps of the registry the document binds
    /// against, on the background executor; what converts replaces the slot's lines as one undo
    /// step, and what does not is a notice with its reasons, the text left as it is. A caret
    /// that is not on an `unconverted` row line is that notice too. `UnknownDocument` when the
    /// documents service no longer holds the view's document.
    pub fn convert_line_again(&mut self, cx: &mut Context<Self>) -> Result<(), SourceViewError> {
        if !self.in_service(cx) {
            return Err(SourceViewError::UnknownDocument);
        }
        let head = self.editor.read(cx).selection().head;
        let line = self
            .held
            .borrow()
            .as_ref()
            .and_then(|held| line_at(&held.text, head));
        match line {
            Some(line) => self.convert_again(line, cx),
            None => self.notice(
                SourceNotice::ConvertAgain(ConvertAgainFailure::Refused(
                    hbs_workspace::ReconvertRefusal::NotUnconverted,
                )),
                cx,
            ),
        }
        Ok(())
    }

    /// Asks the analysis service to convert `line` again and takes its answer.
    fn convert_again(&mut self, line: LineId, cx: &mut Context<Self>) {
        let Some(service) = self.services.analysis().cloned() else {
            self.notice(
                SourceNotice::ConvertAgain(ConvertAgainFailure::NoAnalysis),
                cx,
            );
            return;
        };
        let asked = service.read(cx).reconvert(self.document, line, cx);
        let task = match asked {
            Ok(task) => task,
            Err(error) => {
                self.notice(
                    SourceNotice::ConvertAgain(ConvertAgainFailure::Analysis(error)),
                    cx,
                );
                return;
            }
        };
        // The update answers `Err` only when the view was released: nobody is left to answer.
        cx.spawn(async move |view, cx| {
            let answer = task.await;
            let _ = view.update(cx, |view, cx| view.converted_again(answer, cx));
        })
        .detach();
    }

    /// The answer of converting a line again: its patches as one undo step against the revision
    /// it read (an edit made since refuses them), or its refusal as a notice.
    fn converted_again(&mut self, answer: hbs_workspace::ReconvertAnswer, cx: &mut Context<Self>) {
        let failure = match answer.answer {
            Ok(reconverted) => {
                let documents = self.services.documents().clone();
                let id = self.document;
                let edited = documents.update(cx, |documents, cx| {
                    documents.edit(
                        id,
                        answer.revision,
                        &reconverted.patches,
                        hbs_workspace::EditMerge::NewStep,
                        cx,
                    )
                });
                match edited {
                    Ok(_) => return,
                    Err(failure) => ConvertAgainFailure::Edit(failure),
                }
            }
            Err(refusal) => ConvertAgainFailure::Refused(refusal),
        };
        self.notice(SourceNotice::ConvertAgain(failure), cx);
    }

    /// Searches the text of the request's generation on the background executor and answers
    /// the widget on the foreground (3.4 item 1).
    fn find(&mut self, request: &FindRequest, cx: &mut Context<Self>) {
        if self.editor.read(cx).generation() != request.generation {
            // The widget took another source since; it asks again for that one, and the text
            // of this generation is no longer held.
            return;
        }
        let text = self
            .held
            .borrow()
            .as_ref()
            .map(|held| Arc::clone(&held.text));
        let query = request.query.clone();
        let case_sensitive = request.case_sensitive;
        let search = cx.background_spawn(async move {
            let mut found = matches(text.as_deref(), &query, case_sensitive);
            let ranges: Vec<_> = found.by_ref().take(FIND_MATCHES_MAX).collect();
            // More than the bound: the first ones, and a count that is a lower bound (46.11).
            let complete = found.next().is_none();
            FindMatches { ranges, complete }
        });
        let request = request.clone();
        // The update answers `None` when the view was released before the search ended:
        // nobody is left to answer.
        cx.spawn(async move |this, cx| -> Option<()> {
            let matches = search.await;
            this.update(cx, |view, cx| {
                let answer = view.editor.update(cx, |editor, cx| {
                    editor.set_find_matches(&request, matches, cx)
                });
                // A late answer is `Ok(false)` and changes nothing (46.11).
                if let Err(error) = answer {
                    view.notice(SourceNotice::Rejected(error), cx);
                }
            })
            .ok()
        })
        .detach();
    }

    /// The person's choice of the quick fix `선언된 이름에서 고르기…` ([`ChooseDeclaredName`]):
    /// the bytes `range` of the text of `revision` become `name`, as one edit (one undo step).
    /// A text that changed since is the fix's staleness notice and nothing is edited
    /// (`ux.md` 4.8: a fix belongs to the revision of its analysis).
    pub fn replace_declared_name(
        &mut self,
        revision: hbs_text::Revision,
        range: hbs_text::ByteRange,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let current = self
            .held
            .borrow()
            .as_ref()
            .is_some_and(|held| held.revision == revision);
        if !current {
            self.notice(SourceNotice::FixStale, cx);
            return;
        }
        let generation = self.editor.read(cx).generation();
        let edit = TextEdit {
            range: range.start..range.end,
            text: name.to_owned().into(),
        };
        self.edit_widget(generation, vec![edit], EditKind::Program, window, cx);
    }

    /// One edit for the request's generation (3.4 item 3).
    fn replace(&mut self, request: &ReplaceRequest, window: &mut Window, cx: &mut Context<Self>) {
        let generation = request.find.generation;
        match &request.scope {
            ReplaceScope::Active(range) => {
                let edit = TextEdit {
                    range: range.clone(),
                    text: request.replacement.clone(),
                };
                self.edit_widget(generation, vec![edit], EditKind::Replace, window, cx);
            }
            ReplaceScope::All => {
                if self.editor.read(cx).generation() != generation {
                    // The text the matches were found in is gone: the widget refuses an edit
                    // for another generation as `Stale`, and so does the view.
                    self.notice(SourceNotice::Rejected(EditorError::Stale), cx);
                    return;
                }
                let text = self
                    .held
                    .borrow()
                    .as_ref()
                    .map(|held| Arc::clone(&held.text));
                let query = request.find.query.clone();
                let case_sensitive = request.find.case_sensitive;
                let replacement = request.replacement.clone();
                // Every match, not only the ones a find answer carries (`FIND_MATCHES_MAX`).
                let search = cx.background_spawn(async move {
                    matches(text.as_deref(), &query, case_sensitive)
                        .map(|range| TextEdit {
                            range,
                            text: replacement.clone(),
                        })
                        .collect::<Vec<_>>()
                });
                // `None` when the view was released before the search ended, as in `find`.
                cx.spawn_in(window, async move |this, cx| -> Option<()> {
                    let edits = search.await;
                    this.update_in(cx, |view, window, cx| {
                        view.edit_widget(generation, edits, EditKind::ReplaceAll, window, cx);
                    })
                    .ok()
                })
                .detach();
            }
        }
    }

    /// `DocumentEditor::edit`. A refusal of the service comes as the widget's
    /// `Rejected(Refused)`; an `Err` of the widget is not sent again, so the view reports it
    /// (3.4 item 3, 3.5 item 2, 9.5 item 3).
    fn edit_widget(
        &mut self,
        generation: u64,
        edits: Vec<TextEdit>,
        kind: EditKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let edited = self.editor.update(cx, |editor, cx| {
            editor.edit(generation, edits, kind, None, window, cx)
        });
        if let Err(error) = edited {
            self.notice(SourceNotice::Rejected(error), cx);
        }
    }
}

/// Whether a completion item comes from the chosen DUT profile: a `$dut.` value, or a `dut.`
/// procedure (GEN-R-7).
fn profile_item(item: &hbs_workspace::CompletionItem) -> bool {
    item.kind == hbs_workspace::CandidateKind::DutValue || item.label.starts_with("dut.")
}

/// Text widths of the editor tool bar and of the status bar's document group in rem (J86,
/// package FU3-PLAN; package UXR-RUN2): the path's least width (two initials, their ellipses and
/// the separator), the scope's first letter, one initial with its ellipsis, the pack name's and
/// an indicator's greatest width. Text measures, not spacing steps.
const PATH_LEAST_REM: f32 = 3.6;
/// The scope's first letter and its separator after the path's least width (5.1 rem in all).
const SCOPE_AFTER_PATH_REM: f32 = 1.5;
const SCOPE_LEAST_REM: f32 = 0.65;
const INITIAL_REM: f32 = 1.05;
const PACK_NAME_MOST_REM: f32 = 8.;
const INDICATOR_MOST_REM: f32 = 11.;
/// The line box of the tool bar's path and scope: one line within the toolbar's 2 rem whatever
/// the host's path view inherits.
const PATH_LINE_REM: f32 = 0.98;

/// The matches of the find bar's query in `text` (`hbs_view_source.md` 3.4 item 2): the
/// workspace's literal rule (`hbs_workspace::literal_matches`), which the project search shares
/// (package UXR-NAV), from after the byte order mark: it is not a caret place (46.5). `None` for
/// `text` is a view that shows no text of its document: there is nothing to search.
fn matches<'a>(
    text: Option<&'a TextDocument>,
    query: &str,
    case_sensitive: bool,
) -> hbs_workspace::LiteralMatches<'a> {
    match text {
        Some(text) => hbs_workspace::literal_matches(
            text.as_str(),
            text.bom().map_or(0, |bom| bom.end),
            query,
            case_sensitive,
        ),
        None => hbs_workspace::literal_matches("", 0, query, case_sensitive),
    }
}

/// The line whose breakpoint the context menu's [켜기] / [끄기] item turns, and whether it turns
/// it on (package UXR-W3M).
pub(crate) type MenuBreakpoint = (LineId, bool);

/// The context menu shown: what accepting one of its items does.
pub(crate) enum ContextShown {
    /// The text's menu, asked at `offset`, whose line the structure item opens, with the
    /// breakpoint item when the line holds a breakpoint.
    Text {
        generation: u64,
        offset: usize,
        breakpoint: Option<MenuBreakpoint>,
    },
    /// The menu of a breakpoint's mark in the gutter (package UXR-T1): the breakpoint item.
    Breakpoint { generation: u64, at: MenuBreakpoint },
}

/// The menu item that turns a breakpoint on or off.
fn breakpoint_item(language: hbs_ui::UiLanguage, (_, on): MenuBreakpoint) -> ContextItem {
    let label = if on {
        CONTEXT_BREAKPOINT_ON
    } else {
        CONTEXT_BREAKPOINT_OFF
    };
    ContextItem {
        label: label.text(language).into(),
        detail: None,
        unavailable: None,
    }
}

/// The line at `offset` of `text`: the one whose range holds it, or the last line when `offset`
/// is the end of a text without a final line break.
fn menu_line(text: &TextDocument, offset: usize) -> Option<LineId> {
    let lines = text.lines();
    let index = lines.partition_point(|l| l.range.end <= offset);
    lines
        .get(index)
        .or_else(|| {
            lines
                .last()
                .filter(|l| l.ending == hbs_text::LineEnding::None)
        })
        .map(|l| l.id)
}
