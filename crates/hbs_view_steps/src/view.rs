#[path = "cards.rs"]
mod cards;
use std::cell::RefCell;
use std::collections::{HashSet, VecDeque};
use std::rc::Rc;
use std::sync::Arc;

use crate::lanes::{CardLanes, LaneDrawn, WindowLane};
use crate::rows::{Built, FoldKey, SlotRows, Source};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Render,
    SharedString, Subscription, Window, div, prelude::*, px, relative,
};
use hbs_plan::{Projected, SourceMap};
use hbs_schema::language::LocalizedText;
use hbs_text::LineId;
use hbs_ui::list::{ListSelection, VirtualList};
use hbs_ui::tree::{Tree, TreeEvent, TreeSource};
use hbs_ui::{Button, UiAppearance, UiStyle, focus_handle, focus_scope};
pub use hbs_workspace::DerivedState;
use hbs_workspace::{
    Analysis, AnalysisEvent, AnalysisKey, DocumentAnalysis, DocumentEvent, DocumentId, Documents,
    EditMerge, Freshness, Navigator, NavigatorEvent, Now, SelectionSnapshot, ViewTag, freshness,
};

/// Service handles are private so construction has one stable entry point.
#[derive(Clone)]
pub struct StepsServices {
    documents: Entity<Documents>,
    navigator: Entity<Navigator>,
    analysis: Entity<Analysis>,
}
impl StepsServices {
    pub fn new(
        documents: Entity<Documents>,
        navigator: Entity<Navigator>,
        analysis: Entity<Analysis>,
    ) -> Self {
        Self {
            documents,
            navigator,
            analysis,
        }
    }
    pub fn documents(&self) -> Entity<Documents> {
        self.documents.clone()
    }
    pub fn navigator(&self) -> Entity<Navigator> {
        self.navigator.clone()
    }
    pub fn analysis(&self) -> Entity<Analysis> {
        self.analysis.clone()
    }
}

/// One source card. Parts retain their projection values and order, including nested loops.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardRecord {
    pub source: SourceMap,
    pub title: Option<Arc<str>>,
    pub raw: Arc<str>,
    pub unresolved: bool,
    pub parts: Arc<[Projected]>,
}

/// Cheap immutable record of what the last render displayed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepsFrame {
    pub state: DerivedState,
    pub key: Option<AnalysisKey>,
    pub cards: Arc<[CardRecord]>,
    pub rows_built: usize,
    pub visible: Arc<[LineId]>,
    pub rows: Arc<[hbs_ui::tree::TreeRowFrame]>,
    /// The lane rows the lane pane's list built in its last frame (FX-LANE).
    pub lane_rows_built: usize,
    pub layer: Option<SharedString>,
    pub highlighted: Option<LineId>,
    /// The card the move buttons and the structure editor act on: the highlighted line's own
    /// card, or the card it belongs to (FR-UXA-20). The view names it beside the buttons.
    pub card: Option<LineId>,
    pub folded: Arc<[LineId]>,
    pub reparented: Arc<[LineId]>,
    pub reindented: Arc<[LineId]>,
    /// The 1-based numbers, in the text the last move made, of the lines of `reparented` and
    /// `reindented`: where they stand now (FR-ALL-20, FR-GAP-20 (2)).
    pub reparented_lines: Arc<[usize]>,
    pub reindented_lines: Arc<[usize]>,
    /// The lines of `reparented_lines`, in the same order, by their ids in the text the move
    /// made: where each [Go to line] button goes (FX-LANE, FR-GAP-20 (2)).
    pub reparented_at: Arc<[LineId]>,
    /// The window lanes of the chosen card (`card`): what the lane pane shows. `None` without a
    /// chosen card or for a card without a window (FX-LANE, FR-UXA-14).
    pub lanes: Option<Arc<CardLanes>>,
    pub message: Option<SharedString>,
    /// The plan replay's place in this document in the view's language (FX-REPLAY):
    /// `계획 · n줄`, or `계획 · 낡음` for a stale replay. Its card is the one the shared
    /// selection highlights, as for a running position.
    pub position: Option<SharedString>,
}

/// The most lane rows the lane pane shows at once; more scroll in its virtual list.
const LANE_ROWS: usize = 5;
const CARD_HEIGHT_REM: f32 = 5.;
/// The width of the length chips' column of the lane pane, in rem.
const CHIP_REM: f32 = 10.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveDirection {
    Up,
    Down,
}
/// Why the view could not do something, with its reason in both languages (review I9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepsError {
    Unavailable(LocalizedText),
}
/// What the view tells the assembly.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepsEvent {
    /// `쓸 수 없음(이유)` in both languages (review I9): the notice follows the window's
    /// language.
    Notice(LocalizedText),
}

pub struct AuthorCard(pub Option<LineId>);
impl EventEmitter<AuthorCard> for StepsView {}
/// A [Go to line] button of a move's report was pressed (FX-UI2e, FX-LANE request 3): the line,
/// by its id in the document's text, is the shared selection now, and the host shows it in the
/// document's source subview.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GoToLine(pub LineId);
impl EventEmitter<GoToLine> for StepsView {}
enum FoldChange {
    Set(Vec<FoldKey>, bool),
}
#[derive(Clone)]
struct Prepared {
    built: Arc<Built>,
    folded: Arc<HashSet<FoldKey>>,
    source: Source,
    lines: Arc<[LineId]>,
}
fn folded_lines(built: &Built, folded: &HashSet<FoldKey>) -> Arc<[LineId]> {
    let mut lines = folded
        .iter()
        .filter_map(|key| match key {
            FoldKey::Line(line) => Some(*line),
            FoldKey::Imported(_) => None,
        })
        .collect::<Vec<_>>();
    lines.sort_by_key(|line| built.lines.get(line).copied());
    lines.into()
}

/// A slot card submitted in the last frame, used by the Studio measurement example.
#[cfg(feature = "fixtures")]
#[derive(Clone, Copy)]
pub struct PaintedSlot {
    pub index: usize,
    pub bounds: gpui::Bounds<gpui::Pixels>,
    pub selected: bool,
}

pub struct StepsView {
    document: DocumentId,
    services: StepsServices,
    appearance: Entity<UiAppearance>,
    tree: Entity<Tree>,
    source: Rc<Source>,
    visible_slot: Option<LineId>,
    row_offset: usize,
    slot_focus: FocusHandle,
    slot_scroll: gpui::ListState,
    slot_bar: hbs_ui::scrollbar::Scrollbar,
    detail_scroll: gpui::ScrollHandle,
    detail_bar: hbs_ui::scrollbar::Scrollbar,
    #[cfg(feature = "fixtures")]
    painted_slots: Rc<RefCell<Vec<PaintedSlot>>>,
    detail_go: FocusHandle,
    roles: Entity<VirtualList>,
    built: Option<Arc<Built>>,
    analysis: Option<Arc<DocumentAnalysis>>,
    now: Option<Now>,
    tag: ViewTag,
    folded: Arc<HashSet<FoldKey>>,
    fold_changes: VecDeque<FoldChange>,
    source_generation: u64,
    source_busy: bool,
    generation: u64,
    reveal_selection: bool,
    moved_revision: Option<hbs_text::Revision>,
    tab_index: isize,
    author: FocusHandle,
    up: FocusHandle,
    down: FocusHandle,
    /// One per line of `frame.reparented_at`: the [Go to line] buttons (FX-LANE).
    go: Vec<FocusHandle>,
    /// The lane pane's rows and the lanes they draw (FX-LANE).
    lanes: Entity<VirtualList>,
    shown_lanes: Rc<RefCell<Option<Arc<CardLanes>>>>,
    /// The plan replay's place in this document and its words, from the host (FX-REPLAY);
    /// `frame.position` is the words in the view's language.
    plan_line: Option<LineId>,
    plan_words: Option<hbs_schema::language::LocalizedText>,
    /// The last notice, in both languages: `frame.message` says it in the window's language
    /// until the analysis state is said again (review I9).
    notice: Option<LocalizedText>,
    /// The generation of a remaking for the window's language only: the notice stays.
    notice_kept: Option<u64>,
    /// The document closed: the state says so in the window's language of the moment.
    closed: bool,
    frame: StepsFrame,
    _subscriptions: Vec<Subscription>,
}

pub fn create_steps(
    document: DocumentId,
    services: StepsServices,
    appearance: Entity<UiAppearance>,
    tab_index: isize,
    window: &mut Window,
    cx: &mut App,
) -> Entity<StepsView> {
    cx.new(|cx| {
        let tree = cx.new(|cx| Tree::new("", appearance.clone(), tab_index + 5, cx));
        let tag = services
            .navigator
            .update(cx, |navigator, _| navigator.new_tag());
        let mut prior = appearance.read(cx).snapshot().language;
        let shown_lanes = Rc::new(RefCell::new(None::<Arc<CardLanes>>));
        let painted = shown_lanes.clone();
        let rows_appearance = appearance.clone();
        let lanes = cx.new(|cx| {
            let mut list = VirtualList::new(
                0,
                no_window(prior),
                appearance.clone(),
                tab_index + 5,
                move |index, style, _, _| {
                    let shown = painted.borrow();
                    match shown.as_ref().and_then(|lanes| lanes.lanes.get(index)) {
                        Some(lane) => lane_row(index, lane, style, &rows_appearance),
                        None => div().into_any_element(),
                    }
                },
                cx,
            );
            // More lanes than the pane's height scroll with the kit's bar (BB3-UI F1).
            list.set_scrollbar(true, cx);
            list
        });
        let role_view = cx.weak_entity();
        let roles = cx.new(|cx| {
            let mut list = VirtualList::new(
                0,
                "",
                appearance.clone(),
                tab_index + 7,
                move |i, style, window, cx| {
                    let Some(view) = role_view.upgrade() else {
                        return div().into_any_element();
                    };
                    let view: &StepsView = view.read(cx);
                    let Some(role) = view.slot().and_then(|s| s.roles.get(i)) else {
                        return div().into_any_element();
                    };
                    let pixel_width = (f32::from(window.viewport_size().width)
                        * window.scale_factor())
                    .ceil() as u32;
                    role_row(i, role, style, &view.appearance, pixel_width).into_any_element()
                },
                cx,
            )
            // A role's name and its device word stack in the mock's `.tl-lane` (FU3-KIT K3).
            .with_lane_rows();
            // More roles than its four rows scroll with the kit's bar (BB3-UI F1).
            list.set_scrollbar(true, cx);
            list
        });
        let subscriptions = vec![
            cx.observe_in(
                &appearance,
                window,
                move |v: &mut StepsView, appearance, window, cx| {
                    let lang = appearance.read(cx).snapshot().language;
                    if lang != prior {
                        prior = lang;
                        v.lanes
                            .update(cx, |list, cx| list.set_empty_label(no_window(lang), cx));
                        v.frame.position = plan_note(lang, v.plan_words.as_ref());
                        if v.closed {
                            v.say_closed(lang);
                        } else {
                            // Only the language changed: a notice stays (review I9).
                            v.notice_kept = v.notice.is_some().then_some(v.generation + 1);
                            let _ = v.set_analysis(v.analysis.clone(), v.now, window, cx);
                        }
                    }
                },
            ),
            cx.subscribe_in(&tree, window, StepsView::tree_event),
            cx.subscribe_in(&lanes, window, StepsView::lane_selected),
            cx.subscribe_in(&services.navigator, window, StepsView::navigator_event),
            cx.subscribe_in(&services.analysis, window, StepsView::analysis_event),
            cx.subscribe_in(&services.documents, window, StepsView::document_event),
        ];
        let published = services.analysis.read(cx).snapshot(document);
        let now = services.analysis.read(cx).now(document);
        // Measure two cards beyond the viewport so a wheel can reveal unmeasured rows.
        let metrics = appearance.read(cx).snapshot().metrics;
        let overdraw = px(metrics.rem() * 2. * CARD_HEIGHT_REM);
        let slot_scroll = gpui::ListState::new(0, gpui::ListAlignment::Top, overdraw);
        let detail_scroll = gpui::ScrollHandle::new();
        let mut view = StepsView {
            slot_bar: hbs_ui::scrollbar::Scrollbar::new(
                hbs_ui::scrollbar::ScrollAxis::Vertical,
                slot_scroll.clone(),
            ),
            detail_bar: hbs_ui::scrollbar::Scrollbar::new(
                hbs_ui::scrollbar::ScrollAxis::Vertical,
                detail_scroll.clone(),
            ),
            detail_scroll,
            document,
            services,
            appearance,
            tree,
            slot_focus: focus_handle(tab_index, cx),
            slot_scroll,
            #[cfg(feature = "fixtures")]
            painted_slots: Default::default(),
            detail_go: focus_handle(tab_index + 8, cx),
            roles,
            visible_slot: None,
            row_offset: 0,
            source: Rc::new(Source::empty()),
            built: None,
            analysis: None,
            now,
            tag,
            folded: Arc::new(HashSet::new()),
            fold_changes: VecDeque::new(),
            source_generation: 0,
            source_busy: false,
            generation: 0,
            reveal_selection: false,
            moved_revision: None,
            tab_index,
            author: focus_handle(tab_index + 1, cx),
            up: focus_handle(tab_index + 2, cx),
            down: focus_handle(tab_index + 3, cx),
            go: Vec::new(),
            lanes,
            shown_lanes,
            plan_line: None,
            plan_words: None,
            frame: StepsFrame {
                state: DerivedState::Searching,
                key: None,
                cards: Arc::from([]),
                rows_built: 0,
                visible: Arc::from([]),
                rows: Arc::from([]),
                lane_rows_built: 0,
                layer: None,
                highlighted: None,
                card: None,
                folded: Arc::from([]),
                reparented: Arc::from([]),
                reindented: Arc::from([]),
                reparented_lines: Arc::from([]),
                reindented_lines: Arc::from([]),
                reparented_at: Arc::from([]),
                lanes: None,
                message: None,
                position: None,
            },
            notice: None,
            notice_kept: None,
            closed: false,
            _subscriptions: subscriptions,
        };
        let _ = view.set_analysis(published, now, window, cx);
        view
    })
}

impl StepsView {
    #[cfg(feature = "fixtures")]
    pub fn painted_slots(&self) -> Vec<PaintedSlot> {
        self.painted_slots.borrow().clone()
    }

    pub fn frame(&self, cx: &App) -> StepsFrame {
        let mut frame = self.frame.clone();
        let painted = self.tree.read(cx).frame();
        frame.rows_built = painted.constructed;
        if painted.source_revision == self.tree.read(cx).source_revision() {
            frame.visible = painted
                .rows
                .iter()
                .filter_map(|row| {
                    self.source
                        .lines
                        .get(self.row_offset + row.index)
                        .copied()
                        .flatten()
                })
                .collect();
        }
        frame.rows = painted.rows.into();
        frame.card = self.selected_card();
        frame.lane_rows_built = self.lanes.read(cx).frame().constructed;
        if let Some(notice) = &self.notice {
            let lang = self.appearance.read(cx).snapshot().language;
            frame.message = Some(notice.text(crate::model_language(lang)).to_owned().into());
        }
        frame
    }
    /// The message line says the analysis state, `text`; a notice goes unless `keep`.
    fn say_state(&mut self, text: SharedString, keep: bool) {
        self.frame.message = Some(text);
        if !keep {
            self.notice = None;
            self.notice_kept = None;
        }
    }
    /// The state of a closed document, in `lang`.
    fn say_closed(&mut self, lang: hbs_ui::UiLanguage) {
        self.frame.state =
            DerivedState::Unavailable(Arc::from(lang.label("document closed", "문서가 닫힘")));
        let text = self
            .frame
            .state
            .label_in(crate::model_language(lang))
            .into();
        self.say_state(text, true);
    }
    /// The lane pane's and the Timeline roles' vertical bars as last painted (BB3-UI F1): `None`
    /// while their rows fit (five lanes, four roles).
    pub fn list_scrollbars(&self, cx: &App) -> [Option<hbs_ui::scrollbar::ScrollbarFrame>; 2] {
        [
            self.lanes.read(cx).scrollbar_frame(),
            self.roles.read(cx).scrollbar_frame(),
        ]
    }
    pub fn document(&self) -> DocumentId {
        self.document
    }
    pub fn services(&self) -> &StepsServices {
        &self.services
    }
    /// The plan replay's place in this document, from the host (FX-REPLAY; `hbs_debug.md`
    /// 4.2): its `line` and the `words` the view shows (`계획 · n줄`). A stale replay has
    /// `words` (`계획 · 낡음`) and no `line`. `None` and `None`: no replay place here. The card
    /// is the one the shared selection highlights: the host selects the replay's line, as it
    /// does a running position's.
    pub fn set_plan_position(
        &mut self,
        line: Option<LineId>,
        words: Option<hbs_schema::language::LocalizedText>,
        cx: &mut Context<Self>,
    ) {
        if self.plan_line == line && self.plan_words == words {
            return;
        }
        let lang = self.appearance.read(cx).snapshot().language;
        self.frame.position = plan_note(lang, words.as_ref());
        self.plan_line = line;
        self.plan_words = words;
        cx.notify();
    }
    fn slot(&self) -> Option<&crate::slots::Slot> {
        let built = self.built.as_ref()?;
        built
            .slots
            .get(*built.card_lines.get(&self.selected_card()?)?)
    }

    fn selected_card(&self) -> Option<LineId> {
        let built = self.built.as_ref()?;
        let mut row = built.lines.get(&self.frame.highlighted?).copied();
        while let Some(index) = row {
            if let Some(line) = built.rows[index].line
                && built.card_lines.contains_key(&line)
            {
                return Some(line);
            }
            row = built.rows[index].parent;
        }
        None
    }
    /// Shows the lanes of the chosen card in the lane pane: a lookup of the lanes built with the
    /// cards, made when the highlight changes, never in a render (FX-LANE).
    fn sync_lanes(&mut self, cx: &mut Context<Self>) {
        if self.visible_slot != self.selected_card() {
            self.show_slot_rows(cx);
        }
        let slot = self
            .selected_card()
            .and_then(|line| self.built.as_ref()?.card_lines.get(&line).copied());
        let count = self.slot().map_or(0, |s| s.roles.len());
        self.roles.update(cx, |list, cx| list.set_count(count, cx));
        if let Some(i) = slot.and_then(|i| self.built.as_ref()?.local_cards.binary_search(&i).ok())
        {
            self.slot_scroll.scroll_to_reveal_item(i);
        }
        let lanes = self.selected_card().and_then(|card| {
            self.built
                .as_ref()
                .and_then(|built| built.lanes.get(&card).cloned())
        });
        let same = match (&lanes, &self.frame.lanes) {
            (Some(new), Some(old)) => Arc::ptr_eq(new, old),
            (None, None) => true,
            _ => false,
        };
        if same {
            return;
        }
        let count = lanes.as_ref().map_or(0, |lanes| lanes.lanes.len());
        self.shown_lanes.replace(lanes.clone());
        self.frame.lanes = lanes;
        self.lanes.update(cx, |list, cx| {
            list.clear_selection(cx);
            list.set_count(count, cx);
        });
        cx.notify();
    }
    /// A lane row chosen in the lane pane makes its window line the shared selection.
    fn lane_selected(
        &mut self,
        _: &Entity<VirtualList>,
        event: &ListSelection,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let line = self.frame.lanes.as_ref().and_then(|lanes| {
            let lane = lanes.lanes.get(event.index)?;
            (lane.source.file == lanes.card.file).then_some(lane.source.line)
        });
        if let Some(line) = line
            && self.frame.highlighted != Some(line)
        {
            let _ = self.select_line(line, window, cx);
        }
    }

    pub fn set_analysis(
        &mut self,
        analysis: Option<Arc<DocumentAnalysis>>,
        now: Option<Now>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), StepsError> {
        let lang = self.appearance.read(cx).snapshot().language;
        if analysis
            .as_ref()
            .is_some_and(|analysis| analysis.key.document != self.document)
        {
            return self.refuse(
                "analysis belongs to a different document",
                "이 문서의 분석이 아님",
                cx,
            );
        }
        self.generation += 1;
        let keep = self.notice_kept == Some(self.generation);
        self.now = now;
        self.frame.state = if analysis.is_none() || self.built.is_none() {
            DerivedState::Searching
        } else {
            DerivedState::Stale
        };
        let text = self
            .frame
            .state
            .label_in(crate::model_language(lang))
            .into();
        self.say_state(text, keep);
        self.frame.layer = analysis.as_ref().and_then(|a| match &a.layers[2] {
            hbs_workspace::LayerState::Unavailable(reason)
                if a.layers[..2]
                    .iter()
                    .all(|l| matches!(l, hbs_workspace::LayerState::Done)) =>
            {
                Some(
                    hbs_ui::ui_format!(
                        lang,
                        "DUT profile and bench: Unavailable ({})",
                        "DUT 프로필과 벤치: 쓸 수 없음({})",
                        hbs_workspace::layer_reason_text_in(reason, crate::model_language(lang))
                    )
                    .into(),
                )
            }
            _ => None,
        });
        let old = std::mem::replace(&mut self.analysis, analysis.clone());
        cx.background_spawn(async move {
            drop(old);
        })
        .detach();
        let Some(analysis) = analysis else {
            self.frame.key = None;
            self.clear(cx);
            cx.notify();
            return Ok(());
        };
        let snapshot = self.services.documents.read(cx).snapshot(self.document);
        let Some(snapshot) = snapshot.filter(|snapshot| snapshot.revision == analysis.key.revision)
        else {
            self.frame.state = DerivedState::Stale;
            let text = hbs_schema::language::StatusWord::Stale
                .label_with(lang.labels())
                .into();
            self.say_state(text, keep);
            cx.notify();
            return Ok(());
        };
        let generation = self.generation;
        let initial = self.built.is_none();
        let mut folded = self.folded.clone();
        let task = cx.background_spawn(async move {
            let built = Arc::new(Built::new(lang, &analysis, &snapshot.text));
            let set = Arc::make_mut(&mut folded);
            if initial {
                *set = built.initial_folds();
            } else {
                set.retain(
                    |key| matches!(key, FoldKey::Line(line) if built.lines.contains_key(line)),
                );
                set.extend(
                    built
                        .initial_folds()
                        .into_iter()
                        .filter(|key| matches!(key, FoldKey::Imported(_))),
                );
            }
            let source = Source::new(&built, set);
            let lines = folded_lines(&built, set);
            Prepared {
                built,
                folded,
                source,
                lines,
            }
        });
        cx.spawn(async move |view, cx| {
            let built = task.await;
            let supplied = built.clone();
            view.update(cx, |view, cx| view.finish(generation, supplied, cx))
                .ok();
            cx.background_spawn(async move { drop(built) }).detach();
        })
        .detach();
        cx.notify();
        Ok(())
    }

    fn finish(&mut self, generation: u64, prepared: Prepared, cx: &mut Context<Self>) {
        let lang = self.appearance.read(cx).snapshot().language;
        if generation != self.generation {
            cx.background_spawn(async move { drop(prepared) }).detach();
            return;
        }
        self.source_generation += 1;
        self.source_busy = false;
        self.fold_changes.clear();
        // The report of a move belongs to the text the move made: the analysis of that text
        // keeps it, so its lines stay reachable (FX-LANE); an analysis of any other text ends it.
        let moved = self.moved_revision.is_some()
            && self.analysis.as_ref().map(|analysis| analysis.key.revision) == self.moved_revision;
        if !moved {
            self.end_move_report();
        }
        self.slot_scroll
            .reset(prepared.built.local_cards.len() + prepared.built.skipped.len());
        self.frame.cards = prepared.built.cards.clone();
        self.frame.key = self.analysis.as_ref().map(|analysis| analysis.key);
        self.frame.state = crate::state::state(lang, self.analysis.as_deref(), self.now.as_ref());
        let text = self
            .frame
            .state
            .label_in(crate::model_language(lang))
            .into();
        self.say_state(text, self.notice_kept == Some(generation));
        self.frame.highlighted = None;
        let old = (
            self.built.replace(prepared.built),
            std::mem::replace(&mut self.folded, prepared.folded),
            std::mem::replace(&mut self.frame.folded, prepared.lines),
        );
        cx.background_spawn(async move {
            drop(old);
        })
        .detach();
        self.frame.visible = self.frame(cx).visible;
        self.tree
            .update(cx, |tree, cx| tree.set_source(Rc::new(Source::empty()), cx));
        self.replace_source(prepared.source, cx);
        self.follow_selection(cx);
        cx.notify();
    }

    fn rebuild(&mut self, cx: &mut Context<Self>) {
        if self.source_busy {
            return;
        }
        let Some(built) = self.built.clone() else {
            return;
        };
        let Some(change) = self.fold_changes.pop_front() else {
            return;
        };
        self.source_generation += 1;
        self.source_busy = true;
        let generation = self.source_generation;
        let mut folded = self.folded.clone();
        let task = cx.background_spawn(async move {
            let set = Arc::make_mut(&mut folded);
            match change {
                FoldChange::Set(keys, closed) => {
                    for key in keys {
                        if closed {
                            set.insert(key);
                        } else {
                            set.remove(&key);
                        }
                    }
                }
            }
            let mut lines = set
                .iter()
                .filter_map(|key| match key {
                    FoldKey::Line(line) => Some(*line),
                    FoldKey::Imported(_) => None,
                })
                .collect::<Vec<_>>();
            lines.sort_by_key(|line| built.lines.get(line).copied());
            (
                Source::new(&built, set),
                folded,
                Arc::<[LineId]>::from(lines),
            )
        });
        cx.spawn(async move |view, cx| {
            let (source, folded, lines) = task.await;
            let supplied = source.clone();
            view.update(cx, |view, cx| {
                if generation == view.source_generation {
                    view.replace_source(supplied, cx);
                    let old = (
                        std::mem::replace(&mut view.folded, folded),
                        std::mem::replace(&mut view.frame.folded, lines),
                    );
                    cx.background_spawn(async move {
                        drop(old);
                    })
                    .detach();
                    view.source_busy = false;
                    if !view.fold_changes.is_empty() {
                        view.rebuild(cx);
                    } else if view.reveal_selection {
                        view.follow_selection(cx);
                    }
                    cx.notify();
                } else {
                    cx.background_spawn(async move {
                        drop((folded, lines));
                    })
                    .detach();
                }
            })
            .ok();
            cx.background_spawn(async move { drop(source) }).detach();
        })
        .detach();
    }

    fn replace_source(&mut self, source: Source, cx: &mut Context<Self>) {
        self.frame.visible = self.frame(cx).visible;
        let old = (*self.source).clone();
        self.source = Rc::new(source);
        self.show_slot_rows(cx);
        cx.background_spawn(async move { drop(old) }).detach();
    }
    fn show_slot_rows(&mut self, cx: &mut Context<Self>) {
        self.visible_slot = self.selected_card();
        let subset = SlotRows::new(self.source.clone(), self.visible_slot);
        self.row_offset = subset.start;
        self.tree
            .update(cx, |t, cx| t.set_source(Rc::new(subset), cx));
    }
    /// Ends the report of the last move: its lines and their [Go to line] buttons.
    fn end_move_report(&mut self) {
        self.frame.reparented = Arc::from([]);
        self.frame.reindented = Arc::from([]);
        self.frame.reparented_lines = Arc::from([]);
        self.frame.reindented_lines = Arc::from([]);
        self.frame.reparented_at = Arc::from([]);
        self.go.clear();
        self.moved_revision = None;
    }
    fn clear(&mut self, cx: &mut Context<Self>) {
        self.slot_scroll.reset(0);
        if let Some(old) = self.built.take() {
            cx.background_spawn(async move { drop(old) }).detach();
        }
        self.frame.cards = Arc::from([]);
        self.frame.layer = None;
        self.end_move_report();
        self.frame.highlighted = None;
        self.sync_lanes(cx);
        self.source_generation += 1;
        self.source_busy = false;
        self.fold_changes.clear();
        let old = std::mem::replace(&mut self.folded, Arc::new(HashSet::new()));
        cx.background_spawn(async move {
            drop(old);
        })
        .detach();
        self.frame.folded = Arc::from([]);
        self.replace_source(Source::empty(), cx);
    }

    pub fn select_line(
        &mut self,
        line: LineId,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), StepsError> {
        let Some(snapshot) = self.services.documents.read(cx).snapshot(self.document) else {
            return self.refuse("document closed", "문서가 닫힘", cx);
        };
        if snapshot.text.line(line).is_none() {
            return self.refuse("no line to select", "선택할 줄이 없음", cx);
        }
        self.frame.highlighted = Some(line);
        self.services.navigator.update(cx, |navigator, cx| {
            navigator.select(
                SelectionSnapshot {
                    document: self.document,
                    line,
                    range: None,
                    revision: snapshot.revision,
                    by: self.tag,
                },
                cx,
            )
        });
        self.follow_selection(cx);
        cx.notify();
        Ok(())
    }
    pub fn set_folded(
        &mut self,
        line: LineId,
        folded: bool,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), StepsError> {
        let valid = self
            .built
            .as_ref()
            .and_then(|built| {
                built
                    .lines
                    .get(&line)
                    .map(|&index| built.rows[index].container)
            })
            .unwrap_or(false);
        if !valid {
            return self.refuse("no step to fold", "접을 단계가 없음", cx);
        }
        self.fold_changes
            .push_back(FoldChange::Set(vec![FoldKey::Line(line)], folded));
        self.reveal_selection = false;
        self.rebuild(cx);
        Ok(())
    }
    pub fn move_card(
        &mut self,
        line: LineId,
        direction: MoveDirection,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), StepsError> {
        let lang = self.appearance.read(cx).snapshot().language;
        let current =
            self.analysis
                .as_ref()
                .zip(self.now.as_ref())
                .is_some_and(|(analysis, now)| {
                    self.frame.key == Some(analysis.key)
                        && freshness(&analysis.key, now)[0] == Freshness::Current
                });
        if !current {
            return self.refuse(
                "current text analysis required",
                "현재 텍스트 분석이 필요함",
                cx,
            );
        }
        let Some(analysis) = self.analysis.clone() else {
            return self.refuse(
                "current text analysis required",
                "현재 텍스트 분석이 필요함",
                cx,
            );
        };
        let Some(script) = analysis.script.clone() else {
            return self.refuse(
                "current text analysis required",
                "현재 텍스트 분석이 필요함",
                cx,
            );
        };
        let Some(snapshot) = self
            .services
            .documents
            .read(cx)
            .snapshot(self.document)
            .filter(|snapshot| snapshot.revision == analysis.key.revision)
        else {
            return self.refuse(
                "current text analysis required",
                "현재 텍스트 분석이 필요함",
                cx,
            );
        };
        let cards = self.frame.cards.clone();
        let base = snapshot.revision;
        let task = cx.background_spawn(async move {
            let plan = crate::move_card::plan(&snapshot.text, &script, &cards, line, direction)?;
            // Where a line stands in the lines that move with the card; `None` outside them.
            let block = hbs_script::block_of(&snapshot.text, &script, line).ok();
            let place = |id: LineId| {
                let block = block.as_ref()?;
                let first = snapshot.text.line(block.first)?.number;
                let last = snapshot.text.line(block.last)?.number;
                let number = snapshot.text.line(id)?.number;
                (first..=last).contains(&number).then(|| number - first)
            };
            let head = place(line);
            let places = |ids: &[LineId]| ids.iter().map(|&id| (id, place(id))).collect::<Vec<_>>();
            let reported = (places(&plan.reparented), places(&plan.reindented));
            Ok::<_, LocalizedText>((plan, head, reported))
        });
        cx.spawn(async move |view, cx| {
            let result = task.await;
            view.update(cx, |view, cx| match result {
                Ok((plan, head, (reparented, reindented))) => {
                    let edited = view.services.documents.update(cx, |documents, cx| {
                        documents.edit(view.document, base, &plan.patches, EditMerge::NewStep, cx)
                    });
                    match edited {
                        Ok(edited) => {
                            // The moved card stays the chosen one (FR-UXA-5): a move writes its
                            // lines anew, so its line is the new line at its new place.
                            if let Some(moved) = head.and_then(|head| {
                                crate::move_card::moved_line(&plan, head, &edited.text)
                            }) {
                                view.choose_moved(moved, edited.revision, cx);
                            }
                            view.moved_revision = Some(edited.revision);
                            // Where the reported lines stand now: a line that moved with the
                            // card is a new line at its new place; any other keeps its id.
                            let now = |lines: &[(LineId, Option<usize>)]| {
                                let mut found: Vec<(usize, LineId)> = lines
                                    .iter()
                                    .filter_map(|&(id, place)| {
                                        let id = match place {
                                            Some(place) => crate::move_card::moved_line(
                                                &plan,
                                                place,
                                                &edited.text,
                                            )?,
                                            None => id,
                                        };
                                        Some((edited.text.line(id)?.number, id))
                                    })
                                    .collect();
                                found.sort_unstable_by_key(|&(number, _)| number);
                                found
                            };
                            let parent_changed = now(&reparented);
                            view.frame.reparented_lines =
                                parent_changed.iter().map(|&(number, _)| number).collect();
                            view.frame.reparented_at =
                                parent_changed.iter().map(|&(_, id)| id).collect();
                            view.frame.reindented_lines = now(&reindented)
                                .into_iter()
                                .map(|(number, _)| number)
                                .collect();
                            // The [Go to line] buttons come after the move buttons.
                            let order = view.tab_index + 4;
                            view.go = parent_changed
                                .iter()
                                .map(|_| focus_handle(order, cx))
                                .collect();
                            view.frame.reparented = plan.reparented.into();
                            view.frame.reindented = plan.reindented.into();
                            view.frame.state = DerivedState::Stale;
                            let text = hbs_schema::language::StatusWord::Stale
                                .label_with(lang.labels())
                                .into();
                            view.say_state(text, false);
                            cx.notify();
                        }
                        Err(error) => view.notice(
                            StepsError::Unavailable(crate::said(|lang| {
                                hbs_ui::ui_format!(
                                    lang,
                                    "Document edit · {}",
                                    "문서 편집 · {}",
                                    hbs_workspace::edit_failure_text_in(
                                        &error,
                                        crate::model_language(lang)
                                    )
                                )
                            })),
                            cx,
                        ),
                    }
                }
                Err(reason) => view.notice(StepsError::Unavailable(reason), cx),
            })
            .ok();
        })
        .detach();
        Ok(())
    }
    /// Makes the moved card's new line the shared selection, measured in the revision the
    /// move made: the view keeps the card it moved highlighted.
    fn choose_moved(&mut self, line: LineId, revision: hbs_text::Revision, cx: &mut Context<Self>) {
        self.frame.highlighted = Some(line);
        self.sync_lanes(cx);
        self.services.navigator.update(cx, |navigator, cx| {
            navigator.select(
                SelectionSnapshot {
                    document: self.document,
                    line,
                    range: None,
                    revision,
                    by: self.tag,
                },
                cx,
            )
        });
    }
    /// A move button: the chosen card moves, or the notice says there is none (FR-UXA-19).
    fn move_chosen(
        &mut self,
        direction: MoveDirection,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match self.selected_card() {
            Some(line) => {
                let _ = self.move_card(line, direction, window, cx);
            }
            None => {
                self.notice(
                    StepsError::Unavailable(crate::said(|lang| no_card_reason(lang).to_owned())),
                    cx,
                );
            }
        }
    }
    /// `쓸 수 없음(이유)` of `error` in both languages: the message line, and the assembly's
    /// notice.
    fn notice(&mut self, error: StepsError, cx: &mut Context<Self>) {
        let StepsError::Unavailable(reason) = error;
        let message = LocalizedText::render(|language| {
            hbs_schema::language::unavailable(language, reason.text(language))
        });
        self.notice = Some(message.clone());
        self.notice_kept = None;
        cx.emit(StepsEvent::Notice(message));
        cx.notify();
    }
    fn refuse<T>(
        &mut self,
        english: &str,
        korean: &str,
        cx: &mut Context<Self>,
    ) -> Result<T, StepsError> {
        let error = StepsError::Unavailable(crate::pair(english, korean));
        self.notice(error.clone(), cx);
        Err(error)
    }
    fn tree_event(
        &mut self,
        _: &Entity<Tree>,
        event: &TreeEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id = match event {
            TreeEvent::Selected { id }
            | TreeEvent::Activated { id }
            | TreeEvent::ToggleRequested { id, .. } => id,
        };
        let Some(position) = self.source.position(id) else {
            return;
        };
        if let TreeEvent::ToggleRequested { expand, .. } = event {
            let index = self.source.indices[position];
            if let Some(built) = &self.built {
                let key = FoldKey::at(index, &built.rows[index]);
                self.fold_changes
                    .push_back(FoldChange::Set(vec![key], !expand));
                self.reveal_selection = false;
                self.rebuild(cx);
            }
            return;
        }
        let Some(line) = self.source.lines[position] else {
            return;
        };
        match event {
            TreeEvent::Selected { .. } | TreeEvent::Activated { .. }
                if self.frame.highlighted != Some(line) =>
            {
                let _ = self.select_line(line, window, cx);
            }
            _ => {}
        }
    }
    fn navigator_event(
        &mut self,
        _: &Entity<Navigator>,
        event: &NavigatorEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let NavigatorEvent::SelectionChanged(selection) = event
            && selection.by != self.tag
        {
            self.follow_selection(cx);
        }
    }
    fn follow_selection(&mut self, cx: &mut Context<Self>) {
        self.reveal_selection = true;
        let Some(selection) = self
            .services
            .navigator
            .read(cx)
            .selection()
            .filter(|selection| selection.document == self.document)
        else {
            self.frame.highlighted = None;
            self.sync_lanes(cx);
            self.reveal_selection = false;
            self.frame.visible = self.frame(cx).visible;
            let source: Rc<dyn TreeSource> = self.source.clone();
            self.tree.update(cx, |tree, cx| {
                tree.set_source(Rc::new(Source::empty()), cx);
                tree.set_source(source, cx);
            });
            return;
        };
        // The navigator's rule (D-13): a text newer than the selection's revision uses only its
        // `line`, which stays the same line across edits (I2). A line the cards do not hold is
        // highlighted on no card.
        self.frame.highlighted = Some(selection.line);
        self.sync_lanes(cx);
        if let Some(built) = &self.built {
            let mut parent = built
                .lines
                .get(&selection.line)
                .and_then(|&index| built.rows[index].parent);
            let mut changed = Vec::new();
            while let Some(index) = parent {
                let key = FoldKey::at(index, &built.rows[index]);
                if self.folded.contains(&key) {
                    changed.push(key);
                }
                parent = built.rows[index].parent;
            }
            if !changed.is_empty() {
                self.fold_changes.push_back(FoldChange::Set(changed, false));
                self.rebuild(cx);
                return;
            }
        }
        if let Some(&index) = self.source.line_positions.get(&selection.line) {
            let id = self.source.rows[index].id.clone();
            let result = self.tree.update(cx, |tree, cx| tree.select(&id, cx));
            if let Err(error) = result {
                self.notice(
                    StepsError::Unavailable(crate::said(|lang| error.message_in(lang))),
                    cx,
                );
            }
        }
        self.reveal_selection = false;
        cx.notify();
    }
    fn analysis_event(
        &mut self,
        _: &Entity<Analysis>,
        event: &AnalysisEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let lang = self.appearance.read(cx).snapshot().language;
        match event {
            AnalysisEvent::Updated { id, analysis } if *id == self.document => {
                let now = self.services.analysis.read(cx).now(*id);
                let _ = self.set_analysis(Some(analysis.clone()), now, window, cx);
            }
            AnalysisEvent::Stale { id } if *id == self.document => {
                self.now = self.services.analysis.read(cx).now(*id);
                self.frame.state =
                    crate::state::state(lang, self.analysis.as_deref(), self.now.as_ref());
                let text = self
                    .frame
                    .state
                    .label_in(crate::model_language(lang))
                    .into();
                self.say_state(text, false);
                cx.notify();
            }
            _ => {}
        }
    }
    fn document_event(
        &mut self,
        _: &Entity<Documents>,
        event: &DocumentEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let lang = self.appearance.read(cx).snapshot().language;
        match event {
            DocumentEvent::Changed { id, snapshot } if *id == self.document => {
                if self.moved_revision != Some(snapshot.revision) {
                    self.end_move_report();
                }
                if let Some(now) = &mut self.now {
                    now.revision = snapshot.revision;
                }
                self.frame.state = DerivedState::Stale;
                let text = hbs_schema::language::StatusWord::Stale
                    .label_with(lang.labels())
                    .into();
                self.say_state(text, false);
                cx.notify();
            }
            DocumentEvent::Closed { id } if *id == self.document => {
                self.generation += 1;
                self.analysis = None;
                self.now = None;
                self.clear(cx);
                self.closed = true;
                self.notice = None;
                self.say_closed(lang);
                cx.notify();
            }
            _ => {}
        }
    }
}
impl EventEmitter<StepsEvent> for StepsView {}
impl Focusable for StepsView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.slot_focus.clone()
    }
}
impl Render for StepsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.appearance.read(cx).snapshot().language;
        let style = self.appearance.read(cx).snapshot();
        let focus = self.tree.focus_handle(cx);
        let status: SharedString = self
            .frame
            .state
            .label_in(crate::model_language(lang))
            .into();
        let (icon, tone) = self.frame.state.style(hbs_ui::DERIVED_STYLES);
        let badge =
            hbs_ui::StatusLabel::new(status.clone(), icon, tone, self.appearance.clone()).ok();
        let notice = self
            .notice
            .as_ref()
            .map(|notice| notice.text(crate::model_language(lang)).to_owned().into())
            .or_else(|| self.frame.message.clone())
            .filter(|message| *message != status);
        let note = |text: SharedString, icon, tone| {
            hbs_ui::StatusLabel::new(text, icon, tone, self.appearance.clone()).ok()
        };
        let weak = cx.entity().downgrade();
        let author = Button::new(
            "author-card",
            style.language.label("Edit structure", "구조 편집"),
            &self.author,
            self.appearance.clone(),
        )
        .on_activate(move |_, cx| {
            let _ = weak.update(cx, |s, cx| cx.emit(AuthorCard(s.selected_card())));
        });
        // Without a chosen card the move buttons are drawn disabled with the reason, and a
        // press says it (FR-UXA-19).
        let card = self.selected_card();
        let no_card: Option<SharedString> = card.is_none().then(|| {
            hbs_schema::language::unavailable(crate::model_language(lang), no_card_reason(lang))
                .into()
        });
        let weak = cx.weak_entity();
        let up = Button::new(
            "move-up",
            lang.label("Move up", "위로 옮기기"),
            &self.up,
            self.appearance.clone(),
        )
        .icon_only(hbs_ui::icons::Icon::UpArrow)
        .unavailable(no_card.clone())
        .on_activate(move |window, cx| {
            let _ = weak.update(cx, |view, cx| {
                view.move_chosen(MoveDirection::Up, window, cx)
            });
        });
        let weak = cx.entity().downgrade();
        let down = Button::new(
            "move-down",
            lang.label("Move down", "아래로 옮기기"),
            &self.down,
            self.appearance.clone(),
        )
        .icon_only(hbs_ui::icons::Icon::DownArrow)
        .unavailable(no_card)
        .on_activate(move |window, cx| {
            let _ = weak.update(cx, |view, cx| {
                view.move_chosen(MoveDirection::Down, window, cx)
            });
        });
        // The chosen card by its words, so that what the buttons act on is on screen
        // (FR-UXA-20): its record by the index made with the cards, so the render does not
        // walk the document's cards (BB-X-7).
        let chosen = self.slot().map(|s| s.title.clone());
        let moved = (!self.frame.reparented.is_empty()).then(|| {
            hbs_ui::ui_format!(
                lang,
                "Parent changed: {}",
                "소속 바뀜: {}",
                line_list(
                    lang,
                    &self.frame.reparented_lines,
                    self.frame.reparented.len()
                )
            )
        });
        let indented = (!self.frame.reindented.is_empty()).then(|| {
            hbs_ui::ui_format!(
                lang,
                "Indentation only: {}",
                "들여쓰기만 바뀜: {}",
                line_list(
                    lang,
                    &self.frame.reindented_lines,
                    self.frame.reindented.len()
                )
            )
        });
        focus_scope("steps", &focus, style)
            .size_full()
            .flex()
            .flex_col()
            .min_h_0()
            .gap(px(style.metrics.space()))
            .when(self.frame.state != DerivedState::Current, |d| d.children(badge))
            // The plan replay's place: the position word `계획` with its line, or `낡음`
            // (FX-REPLAY, `ux.md` 3).
            .children(self.frame.position.clone().and_then(|s| {
                if self.plan_line.is_some() {
                    note(s, hbs_ui::icons::Icon::Info, hbs_ui::StatusTone::Info)
                } else {
                    note(s, hbs_ui::icons::Icon::Refresh, hbs_ui::StatusTone::Hint)
                }
            }))
            .children(
                notice.and_then(|s| {
                    note(s, hbs_ui::icons::Icon::Warning, hbs_ui::StatusTone::Warning)
                }),
            )
            .children(
                self.frame.layer.clone().and_then(|s| {
                    note(s, hbs_ui::icons::Icon::Warning, hbs_ui::StatusTone::Warning)
                }),
            )
            .children(moved.map(|s| {
                // The report, then a button for each of its lines: a press makes that line the
                // shared selection, so the source shows it (FX-LANE, FR-GAP-20 (2)), and asks
                // the host to show the source subview there (FX-UI2e).
                let go = self
                    .frame
                    .reparented_at
                    .iter()
                    .zip(self.frame.reparented_lines.iter())
                    .zip(self.go.iter())
                    .enumerate()
                    .map(|(index, ((&line, &number), focus))| {
                        let weak = cx.weak_entity();
                        Button::new(
                            ("go-reparented", index),
                            hbs_ui::ui_format!(lang, "Go to line {number}", "{number}줄로 가기"),
                            focus,
                            self.appearance.clone(),
                        )
                        .on_activate(move |window, cx| {
                            let _ = weak.update(cx, |view, cx| {
                                if view.select_line(line, window, cx).is_ok() {
                                    cx.emit(GoToLine(line));
                                }
                            });
                        })
                    });
                div()
                    .flex()
                    .flex_shrink_0()
                    .flex_wrap()
                    .items_center()
                    .gap(px(style.metrics.space()))
                    .children(note(
                        s.into(),
                        hbs_ui::icons::Icon::Warning,
                        hbs_ui::StatusTone::Warning,
                    ))
                    .children(go)
            }))
            .children(indented.and_then(|s| {
                note(
                    s.into(),
                    hbs_ui::icons::Icon::Info,
                    hbs_ui::StatusTone::Info,
                )
            }))
            .when(
                self.source.rows.is_empty() && self.frame.state == DerivedState::Current,
                |root| root.child(lang.label("No steps to display", "표시할 단계 없음")),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .gap(px(style.metrics.space()))
                    .child(
                        div()
                            .debug_selector(|| "slots-region-slots".into())
                            .w(relative(0.27))
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(self.cards_view(style, cx)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
            .child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .gap(px(style.metrics.space()))
                    .flex_wrap()
                    .items_center()
                    .px(px(style.metrics.padding()))
                    .children(chosen.map(|words| {
                        div()
                            .debug_selector(|| "steps-chosen-card".into())
                            .flex()
                            .items_center()
                            .min_w_0()
                            .overflow_hidden()
                            .font_weight(gpui::FontWeight::SEMIBOLD).child(hbs_ui::painted_text(words))
                    })).when_some(self.slot(), |d,s| d.children(s.kind_counts.iter().map(|(icon, count)| {
                        div().flex().items_center().gap(style.metrics.gap(hbs_ui::metrics::Space::Tight)).text_size(px(style.metrics.secondary_size()))
                            .child(icon.draw(style.theme, crate::slots::kind_color(*icon), style.metrics)).child(count.clone())
                    })))
                    // The chosen step's slot length chip (package SLOT-G).
                    .when_some(self.slot().and_then(|s| s.slot_chip.clone()), |d, chip| {
                        d.child(div().debug_selector(|| "steps-chosen-slot-chip".into()).child(hbs_ui::lane::length_chip(chip, style)))
                    })
                    .child(div().flex_1())
                    .child(div().border_1().border_color(style.theme.color(hbs_ui::theme::Token::Border)).px(px(style.metrics.space())).child(hbs_ui::painted_text(hbs_plan::words::POSITION.text(crate::model_language(lang))))),
            )
            .child(div().flex().items_center().gap(px(style.metrics.space())).px(style.metrics.start_line()).child(author).child(up).child(down)
            )
                            .child(
                                style
                                    .section_with_hint(lang.label("Timeline", "타임라인"), self.frame.lanes.as_ref().filter(|l| l.axis.span() > 0).map(|l| {
                                        // The clock name and the span in the plan's words (BB3-UI F6).
                                        hbs_plan::words::relative_length(hbs_plan::Length::Known(hbs_schema::Nanos(l.axis.span())), crate::model_language(lang)).text().into()
                                    }))
                                    .debug_selector(|| "slots-region-timeline".into())
                                    .min_w_0()
                                    .when(self.slot().is_none(), |d| {
                                        d.child(lang.label("Choose a slot", "슬롯을 고르세요"))
                                    })
                                    .when_some(
                                        self.frame.lanes.as_ref().filter(|l| l.axis.span() > 0),
                                        |d, lanes| {
                                            let end = hbs_plan::words::length(
                                                hbs_plan::Length::Known(hbs_schema::Nanos(
                                                    lanes.axis.span(),
                                                )),
                                                crate::model_language(lang),
                                            );
                                            d.child(
                                                div()
                                                    .flex()
                                                    .gap(px(style.metrics.space()))
                                                     .child(div().w(relative(0.26)))
                                                    .child(
                                                        div().flex_1().relative().flex().justify_end()
                                                        .child({
                                                            let origin = lanes.axis.origin();
                                                            gpui::canvas(|_, _, _| {}, move |bounds, _, window, _| {
                                                                let width = bounds.size.width * (f32::from(origin) / f32::from(hbs_ui::lane::TRACK));
                                                                hbs_ui::lane::LeadHatch::Axis.paint(gpui::Bounds::new(bounds.origin, gpui::size(width, bounds.size.height)), style, window);
                                                            }).absolute().top_0().left_0().size_full()
                                                        })
                                                            .text_color(style.theme.color(hbs_ui::theme::Token::TextMuted))
                                                            .text_size(px(style.metrics.secondary_size()))
                                                            .children({
                                                                let span = lanes.axis.span();
                                                                let seconds = (span - 1) / 1_000_000_000;
                                                                let stride = seconds.div_ceil(5).max(1);
                                                                (0..=seconds / stride).map(move |n| {
                                                                    let sec = n * stride;
                                                                    let x = lanes.axis.place(sec * 1_000_000_000);
                                                                    div().absolute().left(relative(f32::from(x) / f32::from(hbs_ui::lane::TRACK)))
                                                                        .child(hbs_ui::painted_text(format!("{sec} s")))
                                                                })
                                                            })
                                                            .child(hbs_ui::painted_text(end)),
                                                    )
                                                    ,
                                            )
                                        },
                                    )
                                    .when(self.slot().is_some_and(|s| !s.roles.is_empty()), |d| {
                                        d.child(
                                            div()
                                                .debug_selector(|| "steps-roles".into())
                                                // The rows and the list's 1 DIP focus border
                                                // above and below them: four roles fit without
                                                // scrolling (BB3-UI F1).
                                                .h(px(style.metrics.lane_row_height()
                                                    * self.roles.read(cx).count().min(4) as f32
                                                    + 2. * style.metrics.line()))
                                                .child(self.roles.clone()),
                                        )
                                    })
                            // The step's slot (package SLOT-G): its nominal span on the card's
                            // axis, above the window lanes.
                            .children(self.frame.lanes.as_ref().and_then(|lanes| lanes.slot.as_ref()).map(|slot| {
                                slot_lane_row(slot, style, &self.appearance)
                            }))
                            .children(self.frame.lanes.as_ref().filter(|lanes| !lanes.lanes.is_empty()).map(|lanes| {
                                let shown = lanes.lanes.len().min(LANE_ROWS) as f32;
                                // The rows and the list's focus border: five lanes fit (BB3-UI F1).
                                div().id("steps-lane-scroll").debug_selector(|| "steps-lanes".into()).w_full()
                                    .h(px(style.metrics.row_height() * shown + 2. * style.metrics.line())).child(self.lanes.clone())
                            }))
                                    .when(
                                        self.slot().is_some() && self.frame.lanes.is_none(),
                                        |d| {
                                            d.child(hbs_ui::painted_text(lang.label(
                                                "In order · no time window",
                                                "순서 · 시간 창 없음",
                                            )))
                                        },
                                    ),
                            )
                            .child(
                                style
                                    .section(lang.label("Rows", "행"))
                                    .debug_selector(|| "slots-region-rows".into())
                                    .flex_1()
                                    .min_h_0()
                                    .child(self.tree.clone()),
                            ),
                    )
                    .child(
                        div().relative().w(relative(0.28)).min_w_0().child(div()
                            .id("slot-details")
                            .debug_selector(|| "slots-region-details".into())
                            .size_full()
                            .track_scroll(&self.detail_scroll)
                            .overflow_y_scroll()
                            .child(style
                            .section(lang.label("Details", "상세"))
                            .relative()
                            .w_full()
                            .when_some(self.built.as_ref().and_then(|b| b.short.get(&self.frame.highlighted?)), |section, row| {
                                section.child(
                                    div().absolute().right(style.section_text_inset()).top_0()
                                        .max_w(relative(0.5)).min_w_0().overflow_hidden()
                                        .h(px(style.metrics.header_height())).flex().items_center()
                                        .gap(style.metrics.gap(hbs_ui::metrics::Space::Tight))
                                        .child(row.icon.draw(style.theme, hbs_ui::theme::Token::TextMuted, style.metrics))
                                        .child(hbs_ui::TruncatedLabel::new("slot-detail-kind", row.kind.clone(), self.appearance.clone()).secondary()),
                                )
                            })
                            .when_some(
                                self.built.as_ref().and_then(|b| {
                                    b.rows.get(*b.lines.get(&self.frame.highlighted?)?)
                                }),
                                |d, row| {
                                    let original = row
                                        .line
                                        .and_then(|id| self.built.as_ref()?.originals.get(&id));
                                    let go = row.line.map(|line| {
                                        let view = cx.weak_entity();
                                        Button::new(
                                                "slot-go-to-line",
                                                lang.label("Go to line", "줄로 가기"),
                                                &self.detail_go,
                                                self.appearance.clone(),
                                            )
                                            .on_activate(move |window, cx| {
                                                let _ = view.update(cx, |v, cx| {
                                                    if v.select_line(line, window, cx).is_ok() {
                                                        cx.emit(GoToLine(line));
                                                    }
                                                });
                                            })
                                    });

                                    let mut detail = d;
                                    if let Some((number, raw)) = original {
                                        detail = detail.child(style.code_box(raw.trim().to_owned())).child(
                                            div().flex().flex_wrap().items_center()
                                                .px(style.section_text_inset()).py(style.metrics.gap(hbs_ui::metrics::Space::Tight))
                                                .gap(px(style.metrics.space()))
                                                .min_h(px(style.metrics.section_row_height()))
                                                .border_t_1().border_color(style.theme.color(hbs_ui::theme::Token::BorderVariant))
                                                .child(hbs_ui::painted_text(hbs_ui::ui_format!(lang, "line {number}", "{number}줄"))
                                                    .text_size(px(style.metrics.secondary_size()))
                                                    .text_color(style.theme.color(hbs_ui::theme::Token::TextMuted)))
                                                .children(go),
                                        );
                                    } else {
                                        detail = detail.child(style.code_box(row.label.clone())).children(go);
                                    }
                                    if let Some(timing) = row.line.and_then(|line| self.built.as_ref()?.plans.get(&line)) {
                                        detail = detail.child(detail_phrase(style, &self.appearance, hbs_plan::words::POSITION.text(crate::model_language(lang)), timing, false));
                                    }
                                    if let Some(reading) = row.line.and_then(|line| self.slot()?.readings.get(&line)) {
                                        detail = detail.child(detail_phrase(style, &self.appearance, lang.label("Reading", "읽기"), reading, true));
                                    }
                                    detail
                                },
                            )
                            .when_some(self.slot(), |d, slot| {
                                d.child(
                                    style
                                        .section(lang.label("Slot", "슬롯"))
                                        .child(
                                            style.section_row_with_label_width(
                                                lang.label("Where", "위치"),
                                                hbs_ui::painted_text(slot.location.clone().or_else(|| slot.group.as_ref().map(|g| g.tooltip.clone()))
                                                    .unwrap_or_else(|| slot.title.clone())), hbs_ui::metrics::KeyWidth::Short),
                                        )
                                        .child(style.section_row_with_label_width(
                                            lang.label("Rows", "행"),
                                            hbs_ui::painted_text(slot.row_count.to_string()), hbs_ui::metrics::KeyWidth::Short)),
                                )
                            }))).child(self.detail_bar.element(style)),
                    ),
            )
    }
}

/// Let the value fall below its key if a quantity or a status phrase needs the full column.
fn detail_phrase(
    style: hbs_ui::UiStyle,
    appearance: &Entity<UiAppearance>,
    key: &'static str,
    phrase: &crate::slots::DetailPhrase,
    reading: bool,
) -> gpui::Div {
    let text = phrase.text.clone();
    let full = phrase.text.clone();
    let look = appearance.clone();
    let value = div()
        .id(if reading {
            "slot-detail-reading"
        } else {
            "slot-detail-plan"
        })
        .flex()
        .flex_wrap()
        .gap_x(px(style.metrics.space()))
        // The whole line, states and their reasons whole, is the tooltip: a chunk wider than
        // the column ends in an ellipsis (J87, `ux.md` 3 「계획 구간의 기준」).
        .tooltip(move |_, cx| {
            cx.new(|cx| hbs_ui::Tooltip::new(full.clone(), look.clone(), cx))
                .into()
        })
        // The chunks the plan's words give: a line breaks between two of them only. A chunk
        // wider than the column keeps one line and ends in an ellipsis (J34).
        .children(
            phrase
                .chunks
                .iter()
                .cloned()
                .map(|chunk| hbs_ui::painted_text(chunk).max_w_full().truncate()),
        );
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .w_full()
        .px(style.section_text_inset())
        .py(style.metrics.gap(hbs_ui::metrics::Space::Tight))
        .gap_x(style.metrics.gap(hbs_ui::metrics::Space::Gap))
        .border_t_1()
        .border_color(style.theme.color(hbs_ui::theme::Token::BorderVariant))
        .child(
            hbs_ui::painted_text(key)
                .w(style.metrics.key_width(hbs_ui::metrics::KeyWidth::Short))
                .text_color(style.theme.color(hbs_ui::theme::Token::TextMuted)),
        )
        .child(
            value
                .debug_selector(move || hbs_ui::text_selector(&text))
                .flex_grow(1.)
                .flex_basis(style.metrics.scaled_px(VALUE_BASIS))
                .min_w_0()
                .when(reading, |v| {
                    v.text_size(px(style.metrics.secondary_size()))
                        .text_color(style.theme.color(hbs_ui::theme::Token::TextMuted))
                }),
        )
}

/// The plan replay's words in `lang` (FX-REPLAY), made when they or the language change.
fn plan_note(
    lang: hbs_ui::UiLanguage,
    words: Option<&hbs_schema::language::LocalizedText>,
) -> Option<SharedString> {
    words.map(|words| words.text(crate::model_language(lang)).to_owned().into())
}

/// The words of the lane pane's empty list. The pane is shown only for a card with lanes.
fn no_window(lang: hbs_ui::UiLanguage) -> &'static str {
    lang.label("No window", "창 없음")
}

/// No role track can be wider than its window. Marks landing in one window
/// pixel are also subpixel on the track. Skip to the next column by binary
/// search over prepared positions; work is bounded by visible resolution.
fn visible_columns<T>(
    mut marks: &[T],
    width: u32,
    end: impl Fn(&T) -> u16,
) -> impl Iterator<Item = &T> {
    let column =
        move |mark: &T| u64::from(end(mark)) * u64::from(width) / u64::from(hbs_ui::lane::TRACK);
    std::iter::from_fn(move || {
        let (first, rest) = marks.split_first()?;
        let x = column(first);
        marks = &rest[rest.partition_point(|mark| column(mark) == x)..];
        Some(first)
    })
}

/// Role events share the selected slot's axis. Only projected windows get a bar and an end.
fn role_row(
    i: usize,
    role: &crate::slots::RoleRow,
    style: UiStyle,
    look: &Entity<UiAppearance>,
    pixel_width: u32,
) -> gpui::Div {
    let unit = style.metrics.space();
    let line = style.metrics.line();
    let accent = style.theme.color(hbs_ui::theme::Token::TextAccent);
    div()
        .size_full()
        .flex()
        .items_center()
        .gap(px(unit))
        .child(
            div()
                .w(relative(0.26))
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    // The mock's `.tl-lane .rn`: the code font at the label size `--lbl`
                    // (judgment J80 2).
                    hbs_ui::TruncatedLabel::new(("slot-role", i), role.name.clone(), look.clone())
                        .code()
                        .stacked()
                        .color(hbs_ui::theme::Token::SyntaxFunction),
                )
                .children(role.device.clone().map(|device| {
                    // The kit's label holds the word's glyphs in its stacked line box (package
                    // FU3-KIT K3; UIX owner check R3, where the one-em box cut the tails of p
                    // and y), the mock's `.tl-lane .rn small`.
                    hbs_ui::TruncatedLabel::new(("slot-device", i), device, look.clone())
                        .secondary()
                        .stacked()
                        .color(hbs_ui::theme::Token::TextMuted)
                })),
        )
        .child(
            div()
                .relative()
                .h_full()
                .flex_1()
                .min_w_0()
                .debug_selector(move || format!("slot-role-track:{i}"))
                .children(
                    visible_columns(&role.track.observed, pixel_width, |r| r.1).map(
                        |&(start, end)| {
                            div()
                                .absolute()
                                .left(relative(f32::from(start) / f32::from(hbs_ui::lane::TRACK)))
                                .w(relative(
                                    f32::from(end - start) / f32::from(hbs_ui::lane::TRACK),
                                ))
                                .bottom(style.metrics.scaled_px(WATCH_RISE))
                                .h(style.metrics.scaled_px(WATCH_BAR))
                                .bg(style.theme.color(hbs_ui::theme::Token::Success))
                        },
                    ),
                )
                .children(visible_columns(&role.track.ends, pixel_width, |r| r.0).map(
                    |&(end, n)| {
                        div()
                            .absolute()
                            .right(relative(
                                1. - f32::from(end) / f32::from(hbs_ui::lane::TRACK),
                            ))
                            .top_0()
                            .h_full()
                            .w(px(line))
                            .border_l(px(line))
                            .border_dashed()
                            .border_color(accent)
                            .debug_selector(move || format!("role-window-end:{i}-{n}"))
                    },
                ))
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .left(px(unit))
                        .right_0()
                        .flex()
                        .items_start()
                        .child(
                            hbs_ui::TruncatedLabel::new(
                                ("role-commands", i),
                                role.events.clone(),
                                look.clone(),
                            )
                            .secondary(),
                        ),
                )
                .children(
                    visible_columns(&role.track.holds, pixel_width, |r| r.1)
                        .enumerate()
                        .map(|(n, (start, end, label))| {
                            let ink = style.theme.color(hbs_ui::theme::Token::Success);
                            div()
                                .absolute()
                                .left(relative(f32::from(*start) / f32::from(hbs_ui::lane::TRACK)))
                                .bottom(px(style.metrics.line()))
                                .w(relative(
                                    f32::from(end - start) / f32::from(hbs_ui::lane::TRACK),
                                ))
                                .h(style.metrics.scaled_px(INSIDE_BAR))
                                .bg(ink)
                                .id(("role-hold", n))
                                .debug_selector(move || format!("role-hold:{i}-{n}"))
                                .tooltip({
                                    let look = look.clone();
                                    let label = label.clone();
                                    move |_, cx| {
                                        cx.new(|cx| {
                                            hbs_ui::Tooltip::new(label.clone(), look.clone(), cx)
                                        })
                                        .into()
                                    }
                                })
                        }),
                )
                .when(role.action, |d| {
                    d.child(
                        div()
                            .absolute()
                            .left_0()
                            .bottom(style.metrics.scaled_px(TICK_RISE))
                            .h(px(2. * unit))
                            .w(px(line))
                            .bg(accent)
                            .debug_selector(move || format!("role-action:{i}")),
                    )
                }),
        )
}
/// One row of the lane pane: the owner's and the window's source with the loops around them,
/// then the lane and its length chip, or the unknown value's words. Every place comes from the
/// snapshot (FX-LANE).
fn lane_row(
    index: usize,
    lane: &WindowLane,
    style: UiStyle,
    appearance: &Entity<UiAppearance>,
) -> AnyElement {
    let metrics = style.metrics;
    let theme = style.theme;
    let mut label = div()
        .debug_selector(move || format!("lane-label:steps-{index}"))
        .w(relative(0.26))
        .flex_shrink_0()
        .min_w_0()
        .overflow_hidden()
        .flex()
        .items_center()
        .gap(px(metrics.space()))
        .child(
            div().min_w_0().flex().overflow_hidden().child(
                hbs_ui::TruncatedLabel::new(
                    ("lane-label", index),
                    style.language.label("Window", "창"),
                    appearance.clone(),
                )
                .with_tooltip(lane.label.clone()),
            ),
        );
    if let Some(rounds) = &lane.rounds {
        label = label.child(
            div()
                .flex_shrink_0()
                .max_w(relative(0.5))
                .overflow_hidden()
                .text_color(theme.color(hbs_ui::theme::Token::TextMuted))
                .child(hbs_ui::painted_text(rounds.clone())),
        );
    }
    let drawn = match &lane.drawn {
        LaneDrawn::Known { shape, chip } => div()
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .items_center()
            .gap(px(metrics.space()))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(
                        hbs_ui::lane::lane_track(format!("steps-{index}").into(), *shape, style)
                            .absolute()
                            .top(px(metrics.row_height() * 0.21)),
                    )
                    .relative()
                    .child({
                        let from = f32::from(if shape.lead {
                            shape.origin
                        } else {
                            shape.start
                        }) / f32::from(hbs_ui::lane::TRACK);
                        let end = f32::from(shape.end) / f32::from(hbs_ui::lane::TRACK);
                        div()
                            .absolute()
                            .left(relative(from))
                            .top(
                                px(metrics.row_height() * 0.71)
                                    - metrics.scaled_px(CURSOR_BAR) * 0.5,
                            )
                            .w(relative((end - from).max(0.)))
                            .h(metrics.scaled_px(CURSOR_BAR))
                            .bg(theme.color(hbs_ui::theme::Token::TextAccent))
                    })
                    .child(
                        div()
                            .absolute()
                            .right(relative(
                                1. - f32::from(shape.end) / f32::from(hbs_ui::lane::TRACK),
                            ))
                            .top_0()
                            .h_full()
                            .border_l_1()
                            .border_dashed()
                            .border_color(theme.color(hbs_ui::theme::Token::TextMuted)),
                    ),
            )
            // The value stays above the measured band on the shared axis.
            .child(
                div()
                    .absolute()
                    .top_0()
                    .right_0()
                    .max_w(px(metrics.rem_pixels(CHIP_REM)))
                    .flex_shrink_0()
                    .flex()
                    .overflow_hidden()
                    .child(hbs_ui::lane::length_chip(chip.clone(), style)),
            ),
        LaneDrawn::Unknown { words } => div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(metrics.space()))
            .child(hbs_ui::icons::Icon::Info.draw(theme, hbs_ui::theme::Token::Icon, metrics))
            .child(hbs_ui::painted_text(words.clone())),
    };
    div()
        .size_full()
        .flex()
        .items_center()
        .gap(px(metrics.space()))
        .child(label)
        .child(drawn)
        .into_any_element()
}

/// The lane of the chosen card's slot (ADR 0067, design 6.10 「카드」; package SLOT-G): the `slot`
/// line and where it starts (`첫 슬롯`, `격자 · …`), then its nominal span across the step on the
/// card's axis with its chip `명목 · 10 ms`, the grid's mark that links it to the slot before at
/// its start, and a mark at its end for each end read; or the unknown length's words. The plan's
/// span only: a run's measurement of the slot is in the results. Every place comes from the
/// snapshot.
fn slot_lane_row(
    slot: &crate::SlotLane,
    style: UiStyle,
    appearance: &Entity<UiAppearance>,
) -> AnyElement {
    let metrics = style.metrics;
    let theme = style.theme;
    let accent = theme.color(hbs_ui::theme::Token::TextAccent);
    let label = div()
        .w(relative(0.26))
        .flex_shrink_0()
        .min_w_0()
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(
            hbs_ui::TruncatedLabel::new("slot-lane-label", slot.label.clone(), appearance.clone())
                .code()
                .stacked()
                .with_tooltip(slot.label.clone()),
        )
        .child(
            hbs_ui::TruncatedLabel::new(
                "slot-lane-anchor",
                slot.anchor.clone(),
                appearance.clone(),
            )
            .secondary()
            .stacked()
            .with_tooltip(slot.anchor.clone()),
        );
    let drawn = match &slot.drawn {
        LaneDrawn::Known { shape, chip } => {
            let place = |n: u16| f32::from(n) / f32::from(hbs_ui::lane::TRACK);
            let (start, end) = (place(shape.start), place(shape.end));
            let end_read = theme.color(hbs_ui::theme::Token::SyntaxString);
            div()
                .relative()
                .flex_1()
                .min_w_0()
                .h_full()
                .child(
                    div()
                        .debug_selector(|| "slot-lane-nominal".into())
                        .absolute()
                        .left(relative(start))
                        .w(relative((end - start).max(0.)))
                        .top(px(metrics.row_height() * 0.62))
                        .h(metrics.scaled_px(LIMIT_BOX))
                        .border_1()
                        .border_color(accent),
                )
                .when(slot.grid, |d| {
                    d.child(
                        div()
                            .debug_selector(|| "slot-lane-grid".into())
                            .absolute()
                            .left(relative(start))
                            .top(px(metrics.row_height() * 0.45))
                            .h(metrics.scaled_px(END_MARK))
                            .w(px(2. * metrics.line()))
                            .bg(accent),
                    )
                })
                .children(slot.end_reads.iter().enumerate().map(|(n, _)| {
                    div()
                        .debug_selector(move || format!("slot-lane-end-read:{n}"))
                        .absolute()
                        .right(relative(1. - end))
                        .top(px(metrics.row_height() * 0.45))
                        .h(metrics.scaled_px(END_MARK))
                        .w(metrics.scaled_px(END_READ_WIDTH))
                        .bg(end_read)
                }))
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .right_0()
                        .max_w(px(metrics.rem_pixels(CHIP_REM)))
                        .flex()
                        .overflow_hidden()
                        .debug_selector({
                            let chip = chip.clone();
                            move || format!("slot-lane-chip:{chip}")
                        })
                        .child(hbs_ui::lane::length_chip(chip.clone(), style)),
                )
        }
        LaneDrawn::Unknown { words } => div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(metrics.space()))
            .child(hbs_ui::icons::Icon::Info.draw(theme, hbs_ui::theme::Token::Icon, metrics))
            .child(hbs_ui::painted_text(words.clone())),
    };
    div()
        .debug_selector(|| "steps-slot-lane".into())
        .w_full()
        .h(px(metrics.lane_row_height()))
        .flex()
        .items_center()
        .gap(px(metrics.space()))
        .child(label)
        .child(drawn)
        .into_any_element()
}

/// Why the move buttons have nothing to move (FR-UXA-19).
fn no_card_reason(lang: hbs_ui::UiLanguage) -> &'static str {
    lang.label("no card chosen", "고른 카드 없음")
}

/// The lines of a report by their numbers (`lines 4, 7` / `4줄, 7줄`); their count alone when
/// a number is not known, so no line of the report is dropped silently.
fn line_list(lang: hbs_ui::UiLanguage, numbers: &[usize], count: usize) -> String {
    if numbers.len() == count {
        numbers
            .iter()
            .map(|n| hbs_ui::ui_format!(lang, "line {n}", "{n}줄"))
            .collect::<Vec<_>>()
            .join(", ")
    } else {
        let noun = hbs_ui::english_noun(count, "line", "lines");
        hbs_ui::ui_format!(lang, "{count} {noun}", "{count}개 줄")
    }
}

/// Marks of the Timeline lanes at the default UI size (the mock's `.mk`): a watch's rise and bar,
/// a mark inside a window, an action tick's rise, the cursor's bar, a limit's box, the end marks
/// and an end reading's width. Mark geometry, not spacing steps.
const WATCH_RISE: f32 = 5.;
const WATCH_BAR: f32 = 4.;
const INSIDE_BAR: f32 = 3.;
const TICK_RISE: f32 = 4.;
const CURSOR_BAR: f32 = 5.;
const LIMIT_BOX: f32 = 7.;
const END_MARK: f32 = 13.;
const END_READ_WIDTH: f32 = 3.;
/// A slot detail value's flex basis at the default UI size: a width, not a spacing step.
const VALUE_BASIS: f32 = 115.;

#[cfg(test)]
mod track_tests {
    use super::visible_columns;

    #[test]
    fn distinct_endpoints_cost_at_most_one_marker_per_screen_column() {
        let endpoints: Vec<_> = (0..=hbs_ui::lane::TRACK).collect();
        let visible = visible_columns(&endpoints, 100, |mark| *mark)
            .copied()
            .collect::<Vec<_>>();
        assert_eq!(visible.len(), 101);
        assert_eq!(visible.first(), Some(&0));
        assert_eq!(visible.last(), Some(&hbs_ui::lane::TRACK));
    }
}
