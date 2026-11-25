use std::collections::{HashSet, VecDeque};
use std::rc::Rc;
use std::sync::Arc;

use crate::rows::{Built, FoldKey, Source};
use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, SharedString,
    Subscription, Window, div, prelude::*, px,
};
use hbs_plan::{Projected, SourceMap};
use hbs_text::LineId;
use hbs_ui::tree::{Tree, TreeEvent, TreeSource};
use hbs_ui::{Button, UiAppearance, focus_handle, focus_scope};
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
    pub message: Option<SharedString>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveDirection {
    Up,
    Down,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepsError {
    Unavailable(SharedString),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepsEvent {
    Notice(SharedString),
}

pub struct AuthorCard(pub Option<LineId>);
impl EventEmitter<AuthorCard> for StepsView {}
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

pub struct StepsView {
    document: DocumentId,
    services: StepsServices,
    appearance: Entity<UiAppearance>,
    tree: Entity<Tree>,
    source: Rc<Source>,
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
    author: FocusHandle,
    up: FocusHandle,
    down: FocusHandle,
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
        let tree = cx.new(|cx| Tree::new("", appearance.clone(), tab_index, cx));
        let tag = services
            .navigator
            .update(cx, |navigator, _| navigator.new_tag());
        let mut prior = appearance.read(cx).snapshot().language;
        let subscriptions = vec![
            cx.observe_in(
                &appearance,
                window,
                move |v: &mut StepsView, appearance, window, cx| {
                    let lang = appearance.read(cx).snapshot().language;
                    if lang != prior {
                        prior = lang;
                        let _ = v.set_analysis(v.analysis.clone(), v.now, window, cx);
                    }
                },
            ),
            cx.subscribe_in(&tree, window, StepsView::tree_event),
            cx.subscribe_in(&services.navigator, window, StepsView::navigator_event),
            cx.subscribe_in(&services.analysis, window, StepsView::analysis_event),
            cx.subscribe_in(&services.documents, window, StepsView::document_event),
        ];
        let published = services.analysis.read(cx).snapshot(document);
        let now = services.analysis.read(cx).now(document);
        let mut view = StepsView {
            document,
            services,
            appearance,
            tree,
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
            author: focus_handle(tab_index + 1, cx),
            up: focus_handle(tab_index + 2, cx),
            down: focus_handle(tab_index + 3, cx),
            frame: StepsFrame {
                state: DerivedState::Searching,
                key: None,
                cards: Arc::from([]),
                rows_built: 0,
                visible: Arc::from([]),
                rows: Arc::from([]),
                layer: None,
                highlighted: None,
                card: None,
                folded: Arc::from([]),
                reparented: Arc::from([]),
                reindented: Arc::from([]),
                reparented_lines: Arc::from([]),
                reindented_lines: Arc::from([]),
                message: None,
            },
            _subscriptions: subscriptions,
        };
        let _ = view.set_analysis(published, now, window, cx);
        view
    })
}

impl StepsView {
    pub fn frame(&self, cx: &App) -> StepsFrame {
        let mut frame = self.frame.clone();
        let painted = self.tree.read(cx).frame();
        frame.rows_built = painted.constructed;
        if painted.source_revision == self.tree.read(cx).source_revision() {
            frame.visible = painted
                .rows
                .iter()
                .filter_map(|row| self.source.lines.get(row.index).copied().flatten())
                .collect();
        }
        frame.rows = painted.rows.into();
        frame.card = self.selected_card();
        frame
    }
    pub fn document(&self) -> DocumentId {
        self.document
    }
    pub fn services(&self) -> &StepsServices {
        &self.services
    }
    fn selected_card(&self) -> Option<LineId> {
        let built = self.built.as_ref()?;
        let mut row = built.lines.get(&self.frame.highlighted?).copied();
        while let Some(index) = row {
            if let Some(line) = built.rows[index].line
                && built.card_lines.contains(&line)
            {
                return Some(line);
            }
            row = built.rows[index].parent;
        }
        None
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
                lang.label(
                    "Analysis belongs to a different document",
                    "이 문서의 분석이 아님",
                ),
                cx,
            );
        }
        self.generation += 1;
        self.now = now;
        self.frame.state = if analysis.is_none() || self.built.is_none() {
            DerivedState::Searching
        } else {
            DerivedState::Stale
        };
        self.frame.message = Some(
            self.frame
                .state
                .label_in(crate::model_language(lang))
                .into(),
        );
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
            self.frame.message = Some(
                hbs_schema::language::StatusWord::Stale
                    .label_with(lang.labels())
                    .into(),
            );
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
        self.frame.reparented = Arc::from([]);
        self.frame.reindented = Arc::from([]);
        self.moved_revision = None;
        self.frame.cards = prepared.built.cards.clone();
        self.frame.key = self.analysis.as_ref().map(|analysis| analysis.key);
        self.frame.state = crate::state::state(lang, self.analysis.as_deref(), self.now.as_ref());
        self.frame.message = Some(
            self.frame
                .state
                .label_in(crate::model_language(lang))
                .into(),
        );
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
        let source: Rc<dyn TreeSource> = self.source.clone();
        self.tree.update(cx, |tree, cx| tree.set_source(source, cx));
        cx.background_spawn(async move { drop(old) }).detach();
    }
    fn clear(&mut self, cx: &mut Context<Self>) {
        if let Some(old) = self.built.take() {
            cx.background_spawn(async move { drop(old) }).detach();
        }
        self.frame.cards = Arc::from([]);
        self.frame.layer = None;
        self.frame.reparented = Arc::from([]);
        self.frame.reindented = Arc::from([]);
        self.moved_revision = None;
        self.frame.highlighted = None;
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
        let lang = self.appearance.read(cx).snapshot().language;
        let Some(snapshot) = self.services.documents.read(cx).snapshot(self.document) else {
            return self.refuse(lang.label("Document closed", "문서가 닫힘"), cx);
        };
        if snapshot.text.line(line).is_none() {
            return self.refuse(lang.label("No line to select", "선택할 줄이 없음"), cx);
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
        let lang = self.appearance.read(cx).snapshot().language;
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
            return self.refuse(lang.label("No step to fold", "접을 단계가 없음"), cx);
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
                lang.label(
                    "Current text analysis required",
                    "현재 텍스트 분석이 필요함",
                ),
                cx,
            );
        }
        let Some(analysis) = self.analysis.clone() else {
            return self.refuse(
                lang.label(
                    "Current text analysis required",
                    "현재 텍스트 분석이 필요함",
                ),
                cx,
            );
        };
        let Some(script) = analysis.script.clone() else {
            return self.refuse(
                lang.label(
                    "Current text analysis required",
                    "현재 텍스트 분석이 필요함",
                ),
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
                lang.label(
                    "Current text analysis required",
                    "현재 텍스트 분석이 필요함",
                ),
                cx,
            );
        };
        let cards = self.frame.cards.clone();
        let base = snapshot.revision;
        let task = cx.background_spawn(async move {
            let plan =
                crate::move_card::plan(lang, &snapshot.text, &script, &cards, line, direction)?;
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
            Ok::<_, String>((plan, head, reported))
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
                            let now = |lines: &[(LineId, Option<usize>)]| -> Arc<[usize]> {
                                let mut numbers: Vec<usize> = lines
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
                                        Some(edited.text.line(id)?.number)
                                    })
                                    .collect();
                                numbers.sort_unstable();
                                numbers.into()
                            };
                            view.frame.reparented_lines = now(&reparented);
                            view.frame.reindented_lines = now(&reindented);
                            view.frame.reparented = plan.reparented.into();
                            view.frame.reindented = plan.reindented.into();
                            view.frame.state = DerivedState::Stale;
                            view.frame.message = Some(
                                hbs_schema::language::StatusWord::Stale
                                    .label_with(lang.labels())
                                    .into(),
                            );
                            cx.notify();
                        }
                        Err(error) => view.notice(
                            StepsError::Unavailable(
                                hbs_ui::ui_format!(
                                    lang,
                                    "Document edit · {}",
                                    "문서 편집 · {}",
                                    hbs_workspace::edit_failure_text_in(
                                        &error,
                                        crate::model_language(lang)
                                    )
                                )
                                .into(),
                            ),
                            cx,
                        ),
                    }
                }
                Err(reason) => view.notice(StepsError::Unavailable(reason.into()), cx),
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
    fn move_chosen(&mut self, direction: MoveDirection, window: &mut Window, cx: &mut Context<Self>) {
        match self.selected_card() {
            Some(line) => {
                let _ = self.move_card(line, direction, window, cx);
            }
            None => {
                let lang = self.appearance.read(cx).snapshot().language;
                self.notice(StepsError::Unavailable(no_card_reason(lang).into()), cx);
            }
        }
    }
    fn notice(&mut self, error: StepsError, cx: &mut Context<Self>) {
        let lang = self.appearance.read(cx).snapshot().language;
        let StepsError::Unavailable(reason) = error;
        let message: SharedString =
            hbs_schema::language::unavailable(crate::model_language(lang), &reason).into();
        self.frame.message = Some(message.clone());
        cx.emit(StepsEvent::Notice(message));
        cx.notify();
    }
    fn refuse<T>(&mut self, reason: &str, cx: &mut Context<Self>) -> Result<T, StepsError> {
        let error = StepsError::Unavailable(reason.to_owned().into());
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
                let lang = self.appearance.read(cx).snapshot().language;
                self.notice(StepsError::Unavailable(error.message_in(lang).into()), cx);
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
                self.frame.message = Some(
                    self.frame
                        .state
                        .label_in(crate::model_language(lang))
                        .into(),
                );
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
                    self.frame.reparented = Arc::from([]);
                    self.frame.reindented = Arc::from([]);
                    self.frame.reparented_lines = Arc::from([]);
                    self.frame.reindented_lines = Arc::from([]);
                    self.moved_revision = None;
                }
                if let Some(now) = &mut self.now {
                    now.revision = snapshot.revision;
                }
                self.frame.state = DerivedState::Stale;
                self.frame.message = Some(
                    hbs_schema::language::StatusWord::Stale
                        .label_with(lang.labels())
                        .into(),
                );
                cx.notify();
            }
            DocumentEvent::Closed { id } if *id == self.document => {
                self.generation += 1;
                self.analysis = None;
                self.now = None;
                self.clear(cx);
                self.frame.state = DerivedState::Unavailable(Arc::from(
                    lang.label("Document closed", "문서가 닫힘"),
                ));
                self.frame.message = Some(
                    self.frame
                        .state
                        .label_in(crate::model_language(lang))
                        .into(),
                );
                cx.notify();
            }
            _ => {}
        }
    }
}
impl EventEmitter<StepsEvent> for StepsView {}
impl Focusable for StepsView {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.tree.focus_handle(cx)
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
            .frame
            .message
            .clone()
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
        .unavailable(no_card.clone())
        .on_activate(move |window, cx| {
            let _ = weak.update(cx, |view, cx| view.move_chosen(MoveDirection::Up, window, cx));
        });
        let weak = cx.entity().downgrade();
        let down = Button::new(
            "move-down",
            lang.label("Move down", "아래로 옮기기"),
            &self.down,
            self.appearance.clone(),
        )
        .unavailable(no_card)
        .on_activate(move |window, cx| {
            let _ = weak.update(cx, |view, cx| view.move_chosen(MoveDirection::Down, window, cx));
        });
        // The chosen card by its words, so that what the buttons act on is on screen
        // (FR-UXA-20).
        let chosen = card.and_then(|line| {
            let record = self.frame.cards.iter().find(|c| c.source.line == line)?;
            let words = record.title.clone().unwrap_or_else(|| record.raw.clone());
            Some(SharedString::from(hbs_ui::ui_format!(
                lang,
                "Card: {words}",
                "카드: {words}"
            )))
        });
        let moved = (!self.frame.reparented.is_empty()).then(|| {
            hbs_ui::ui_format!(
                lang,
                "Parent changed: {}",
                "소속 바뀜: {}",
                line_list(lang, &self.frame.reparented_lines, self.frame.reparented.len())
            )
        });
        let indented = (!self.frame.reindented.is_empty()).then(|| {
            hbs_ui::ui_format!(
                lang,
                "Indentation only: {}",
                "들여쓰기만 바뀜: {}",
                line_list(lang, &self.frame.reindented_lines, self.frame.reindented.len())
            )
        });
        focus_scope("steps", &focus, style)
            .size_full()
            .flex()
            .flex_col()
            .min_h_0()
            .gap(px(style.metrics.space()))
            .child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .gap(px(style.metrics.space()))
                    .children(badge)
                    .child(author)
                    .child(up)
                    .child(down)
                    .children(chosen.map(|words| {
                        div()
                            .debug_selector(|| "steps-chosen-card".into())
                            .flex()
                            .items_center()
                            .min_w_0()
                            .overflow_hidden()
                            .child(words)
                    })),
            )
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
            .children(moved.and_then(|s| {
                note(
                    s.into(),
                    hbs_ui::icons::Icon::Warning,
                    hbs_ui::StatusTone::Warning,
                )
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
            .child(div().flex_1().min_h_0().child(self.tree.clone()))
    }
}

/// Why the move buttons have nothing to move (FR-UXA-19).
fn no_card_reason(lang: hbs_ui::UiLanguage) -> &'static str {
    lang.label("No card chosen", "고른 카드 없음")
}

/// The lines of a report by their numbers (`lines 4, 7` / `4줄, 7줄`); their count alone when
/// a number is not known, so no line of the report is dropped silently.
fn line_list(lang: hbs_ui::UiLanguage, numbers: &[usize], count: usize) -> String {
    if numbers.len() == count {
        match lang {
            hbs_ui::UiLanguage::English => format!(
                "lines {}",
                numbers
                    .iter()
                    .map(usize::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            hbs_ui::UiLanguage::Korean => numbers
                .iter()
                .map(|n| format!("{n}줄"))
                .collect::<Vec<_>>()
                .join(", "),
        }
    } else {
        hbs_ui::ui_format!(lang, "{count} lines", "{count}개 줄")
    }
}
