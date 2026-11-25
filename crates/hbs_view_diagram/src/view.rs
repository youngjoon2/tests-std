use crate::{MarkKind, PlanInterval};
use crate::{
    drawing,
    layout::{Layout, Visible},
};
use gpui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, Render, SharedString, Subscription,
    Window, div, prelude::*,
};
use hbs_plan::{Lane, SlotId, SourceMap};
use hbs_schema::StepRef;
use hbs_text::LineId;
use hbs_ui::{UiAppearance, focus_scope};
use hbs_ui::{
    list::{ListSelection, VirtualList},
    tree::{Tree, TreeEvent},
};
use hbs_workspace::{
    Analysis, AnalysisEvent, AnalysisKey, DerivedState, DocumentAnalysis, DocumentEvent,
    DocumentId, Documents, Navigator, NavigatorEvent, Now, SelectionSnapshot, ViewTag,
};
use std::sync::Arc;
use std::{cell::RefCell, collections::HashSet, rc::Rc};

#[derive(Clone)]
pub struct DiagramServices {
    documents: Entity<Documents>,
    navigator: Entity<Navigator>,
    analysis: Entity<Analysis>,
}
impl DiagramServices {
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChainRecord {
    pub source: SourceMap,
    pub step: Option<StepRef>,
    pub detail: Option<SharedString>,
    pub icon: Option<hbs_ui::icons::Icon>,
    pub label: Arc<str>,
    pub depth: usize,
    pub foldable: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkRecord {
    pub source: SourceMap,
    pub kind: MarkKind,
    pub label: Arc<str>,
    pub lane_span: Option<(usize, usize)>,
    pub interval: Option<PlanInterval>,
    pub lane: Option<(SlotId, Lane)>,
    /// Where the mark stands on the timeline's one axis (`DiagramFrame::axis`): a wait's gap, a
    /// window's bar with its start delay, the delay, a hold, and the `always`/`never` of a
    /// window over that window's interval. `None` for a mark without a length of its own and
    /// for a length the plan does not know: no length is drawn for it (FX-LANE, FR-UXA-14).
    pub shape: Option<hbs_ui::lane::LaneShape>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiagramFrame {
    pub state: DerivedState,
    pub key: Option<AnalysisKey>,
    pub chain: Option<Arc<[ChainRecord]>>,
    pub timeline: Option<Arc<[MarkRecord]>>,
    pub highlighted: Option<LineId>,
    pub folded: Option<Arc<[LineId]>>,
    pub rows_built: Option<usize>,
    pub message: Option<SharedString>,
    pub message_icon: hbs_ui::icons::Icon,
    pub dut_layer: Option<SharedString>,
    pub painted: Vec<hbs_ui::tree::TreeRowFrame>,
    /// The one axis of the timeline's lengths and its words (the position `계획`, the clock
    /// `상대`, the scale and the span); `None` without a known length (FX-LANE).
    pub axis: Option<hbs_ui::lane::Axis>,
    pub axis_caption: Option<SharedString>,
    /// The plan replay's place in this document in the view's language (FX-REPLAY):
    /// `계획 · 줄 n`, or `계획 · 낡음` for a stale replay. Its row is the one the shared
    /// selection highlights, as for a running position.
    pub position: Option<SharedString>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiagramError {
    Unavailable(SharedString),
}

pub struct DiagramView {
    document: DocumentId,
    services: DiagramServices,
    appearance: Entity<UiAppearance>,
    tree: Entity<Tree>,
    timeline: Entity<VirtualList>,
    display: Rc<RefCell<Visible>>,
    layout: Option<Arc<Layout>>,
    closed: Arc<HashSet<usize>>,
    selected: Option<LineId>,
    tag: ViewTag,
    generation: u64,
    drawing_generation: u64,
    echo: Option<SharedString>,
    /// The plan replay's place in this document and its words, from the host (FX-REPLAY);
    /// `frame.position` is the words in the view's language.
    plan_line: Option<LineId>,
    plan_words: Option<hbs_schema::language::LocalizedText>,
    frame: DiagramFrame,
    _subscriptions: Vec<Subscription>,
}

pub fn create_diagram(
    document: DocumentId,
    services: DiagramServices,
    appearance: Entity<UiAppearance>,
    tab_index: isize,
    window: &mut Window,
    cx: &mut App,
) -> Entity<DiagramView> {
    let lang = appearance.read(cx).snapshot().language;
    cx.new(|cx| {
        let tree = cx.new(|cx| {
            Tree::new(
                lang.label("No steps in the plan", "계획의 단계 없음"),
                appearance.clone(),
                tab_index,
                cx,
            )
        });
        let display = Rc::new(RefCell::new(Visible::default()));
        let painted = display.clone();
        let timeline = cx.new(|cx| {
            VirtualList::new(
                0,
                lang.label("No plan timeline markers", "계획의 타임라인 표지 없음"),
                appearance.clone(),
                tab_index,
                move |i, style, _, _| {
                    let data = painted.borrow();
                    match data.marks.get(i) {
                        Some(mark) => drawing::mark_element(mark, data.total_nodes, style),
                        None => div().into_any_element(),
                    }
                },
                cx,
            )
        });
        let tag = services.navigator.update(cx, |n, _| n.new_tag());
        let mut prior = lang;
        let subscriptions = vec![
            cx.observe_in(
                &appearance,
                window,
                move |v: &mut DiagramView, appearance, window, cx| {
                    let lang = appearance.read(cx).snapshot().language;
                    if lang != prior {
                        prior = lang;
                        v.tree.update(cx, |tree, cx| {
                            tree.set_empty_label(
                                lang.label("No steps in the plan", "계획의 단계 없음"),
                                cx,
                            )
                        });
                        v.timeline.update(cx, |list, cx| {
                            list.set_empty_label(
                                lang.label("No plan timeline markers", "계획의 타임라인 표지 없음"),
                                cx,
                            )
                        });
                        v.frame.position = plan_note(lang, v.plan_words.as_ref());
                        let model = v.services.analysis.read(cx);
                        let analysis = model.snapshot(v.document);
                        let now = model.now(v.document);
                        let _ = v.set_analysis(analysis, now, window, cx);
                    }
                },
            ),
            cx.subscribe_in(&tree, window, DiagramView::tree_event),
            cx.subscribe_in(&timeline, window, DiagramView::mark_selected),
            cx.subscribe_in(&services.navigator, window, DiagramView::navigation),
            cx.subscribe_in(&services.analysis, window, DiagramView::analysis_event),
            cx.subscribe_in(&services.documents, window, DiagramView::document_event),
        ];
        let analysis = services.analysis.read(cx).snapshot(document);
        let now = services.analysis.read(cx).now(document);
        let mut view = DiagramView {
            document,
            services,
            appearance,
            tree,
            timeline,
            display,
            layout: None,
            closed: Arc::default(),
            generation: 0,
            drawing_generation: 0,
            echo: None,
            tag,
            selected: None,
            plan_line: None,
            plan_words: None,
            frame: DiagramFrame {
                state: DerivedState::Searching,
                key: None,
                chain: None,
                timeline: None,
                highlighted: None,
                folded: None,
                rows_built: None,
                message: Some(lang.label("Searching", "찾는 중").into()),
                message_icon: hbs_ui::icons::Icon::Search,
                dut_layer: None,
                painted: Vec::new(),
                axis: None,
                axis_caption: None,
                position: None,
            },
            _subscriptions: subscriptions,
        };
        let _ = view.set_analysis(analysis, now, window, cx);
        view
    })
}
/// The plan replay's words in `lang` (FX-REPLAY), made when they or the language change.
fn plan_note(
    lang: hbs_ui::UiLanguage,
    words: Option<&hbs_schema::language::LocalizedText>,
) -> Option<SharedString> {
    words.map(|words| words.text(crate::model_language(lang)).to_owned().into())
}
impl DiagramView {
    pub fn services(&self) -> &DiagramServices {
        &self.services
    }
    pub fn document(&self) -> DocumentId {
        self.document
    }
    /// The plan replay's place in this document, from the host (FX-REPLAY; `hbs_debug.md`
    /// 4.2): its `line` and the `words` the view shows (`계획 · 줄 n`). A stale replay has
    /// `words` (`계획 · 낡음`) and no `line`. `None` and `None`: no replay place here. The row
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
    pub fn frame(&self, cx: &App) -> DiagramFrame {
        let mut f = self.frame.clone();
        f.message_icon = f.state.style(hbs_ui::DERIVED_STYLES).0;
        if f.chain.is_some() {
            let tree = self.tree.read(cx).frame();
            f.rows_built = Some(tree.constructed + self.timeline.read(cx).frame().constructed);
            f.painted = tree.rows;
        }
        f
    }
    fn reset(&mut self, cx: &mut Context<Self>) {
        self.drawing_generation += 1;
        self.frame.chain = None;
        self.frame.dut_layer = None;
        self.frame.timeline = None;
        self.frame.axis = None;
        self.frame.axis_caption = None;
        self.frame.folded = None;
        self.frame.highlighted = None;
        let empty = Visible::default();
        self.tree
            .update(cx, |t, cx| t.set_source(Rc::new(empty.clone()), cx));
        self.timeline.update(cx, |l, cx| l.set_count(0, cx));
        let old = self.display.replace(empty);
        let layout = self.layout.take();
        cx.background_spawn(async move { drop((old, layout)) })
            .detach();
    }
    pub fn set_analysis(
        &mut self,
        analysis: Option<Arc<DocumentAnalysis>>,
        now: Option<Now>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), DiagramError> {
        let lang = self.appearance.read(cx).snapshot().language;
        if analysis
            .as_ref()
            .is_some_and(|a| a.key.document != self.document)
        {
            return Err(DiagramError::Unavailable(
                lang.label(
                    "Analysis belongs to a different document",
                    "이 문서의 분석이 아님",
                )
                .into(),
            ));
        }
        self.generation += 1;
        self.drawing_generation += 1;
        let generation = self.generation;
        let state = crate::state::state(lang, analysis.as_deref(), now.as_ref());
        self.frame.message = Some(state.label_in(crate::model_language(lang)).into());
        self.frame.state = state.clone();
        let snapshot = self.services.documents.read(cx).snapshot(self.document);
        let Some((analysis, snapshot)) = analysis.zip(snapshot) else {
            self.reset(cx);
            self.frame.key = None;
            cx.notify();
            return Ok(());
        };
        if analysis.key.revision != snapshot.revision {
            self.frame.state = DerivedState::Stale;
            self.frame.message = Some(
                hbs_schema::language::StatusWord::Stale
                    .label_with(lang.labels())
                    .into(),
            );
            cx.notify();
            return Ok(());
        }
        let Some(projection) = analysis.projection.clone() else {
            self.reset(cx);
            self.frame.key = Some(analysis.key);
            cx.notify();
            return Ok(());
        };
        let key = analysis.key;
        let dut_layer = match &analysis.layers[hbs_workspace::CheckLayer::Bench.index()] {
            hbs_workspace::LayerState::Unavailable(reason) => Some(
                hbs_ui::ui_format!(
                    lang,
                    "DUT profile and bench: Unavailable ({})",
                    "DUT 프로필과 벤치: 쓸 수 없음({})",
                    hbs_workspace::layer_reason_text_in(reason, crate::model_language(lang))
                )
                .into(),
            ),
            hbs_workspace::LayerState::Done => None,
        };
        self.reset(cx);
        self.frame.key = None;
        self.frame.state = DerivedState::Searching;
        self.frame.message = Some(lang.label("Searching", "찾는 중").into());
        cx.notify();
        let task = cx.background_spawn(async move {
            let layout = Arc::new(Layout::build(lang, &projection, &snapshot.text, &analysis));
            let closed = Arc::new(
                layout
                    .nodes
                    .iter()
                    .enumerate()
                    .filter_map(|(i, n)| n.chain.foldable.then_some(i))
                    .collect(),
            );
            let visible = Visible::build(&layout, Arc::clone(&closed));
            (layout, closed, visible)
        });
        cx.spawn(async move |view, cx| {
            let prepared = task.await;
            view.update(cx, |view, cx| {
                if view.generation != generation {
                    cx.background_spawn(async move { drop(prepared) }).detach();
                    return;
                }
                let (layout, closed, visible) = prepared;
                view.frame.axis = layout.axis;
                view.frame.axis_caption = layout.caption.clone();
                let old = view.layout.replace(layout);
                view.frame.key = Some(key);
                view.frame.message = Some(state.label_in(crate::model_language(lang)).into());
                view.frame.state = state;
                view.frame.dut_layer = dut_layer;
                view.closed = closed;
                view.echo = None;
                view.tree.update(cx, |tree, cx| {
                    tree.set_source(Rc::new(Visible::default()), cx)
                });
                cx.background_spawn(async move { drop(old) }).detach();
                view.apply(visible, cx);
                let selection = view.services.navigator.read(cx).selection();
                if let Some(selection) = selection.filter(|s| s.document == view.document) {
                    view.reveal(selection.line, cx);
                }
            })
            .ok();
        })
        .detach();
        Ok(())
    }
    fn apply(&mut self, visible: Visible, cx: &mut Context<Self>) {
        self.frame.chain = Some(visible.chain.clone());
        self.frame.timeline = Some(visible.marks.clone());
        self.frame.folded = Some(visible.folded.clone());
        self.tree
            .update(cx, |tree, cx| tree.set_source(Rc::new(visible.clone()), cx));
        self.timeline.update(cx, |list, cx| {
            list.clear_selection(cx);
            list.set_count(visible.marks.len(), cx);
        });
        let old = self.display.replace(visible);
        cx.background_spawn(async move { drop(old) }).detach();
        self.highlight(cx);
        cx.notify();
    }
    fn change_visibility(&mut self, cx: &mut Context<Self>) {
        let Some(layout) = self.layout.clone() else {
            return;
        };
        self.drawing_generation += 1;
        let version = self.drawing_generation;
        let closed = self.closed.clone();
        let task = cx.background_spawn(async move { Visible::build(&layout, closed) });
        cx.spawn(async move |view, cx| {
            let visible = task.await;
            view.update(cx, |view, cx| {
                if view.drawing_generation == version {
                    view.apply(visible, cx);
                } else {
                    cx.background_spawn(async move { drop(visible) }).detach();
                }
            })
            .ok();
        })
        .detach();
    }
    fn highlight(&mut self, cx: &mut Context<Self>) {
        let active = self.selected.and_then(|line| {
            self.display
                .borrow()
                .local
                .get(&line)
                .copied()
                .map(|i| (line, i))
        });
        self.frame.highlighted = active.map(|(line, _)| line);
        if active.is_none() {
            self.echo = None;
            self.tree.update(cx, |t, cx| t.clear_selection(cx));
        }
        if let Some((_, index)) = active {
            let id = SharedString::from(self.display.borrow().nodes[index].to_string());
            if self.tree.read(cx).selected().as_ref() != Some(&id) {
                self.echo = Some(id.clone());
                if self.tree.update(cx, |t, cx| t.select(&id, cx)).is_err() {
                    self.echo = None;
                }
            }
        }
    }
    fn reveal(&mut self, line: LineId, cx: &mut Context<Self>) {
        self.selected = Some(line);
        let Some(layout) = &self.layout else {
            return;
        };
        let mut node = layout
            .lines
            .get(&line)
            .copied()
            .and_then(|i| layout.nodes[i].parent);
        let mut opened = false;
        while let Some(i) = node {
            if self.closed.contains(&i) {
                opened |= Arc::make_mut(&mut self.closed).remove(&i);
            }
            node = layout.nodes[i].parent;
        }
        if opened {
            self.change_visibility(cx);
        } else {
            self.highlight(cx);
            cx.notify();
        }
    }
    pub fn select_line(
        &mut self,
        line: LineId,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), DiagramError> {
        let lang = self.appearance.read(cx).snapshot().language;
        let doc = self
            .services
            .documents
            .read(cx)
            .snapshot(self.document)
            .ok_or_else(|| {
                DiagramError::Unavailable(lang.label("Document closed", "문서가 닫힘").into())
            })?;
        if doc.text.line(line).is_none()
            || !self
                .layout
                .as_ref()
                .is_some_and(|layout| layout.lines.contains_key(&line))
        {
            return Err(DiagramError::Unavailable(
                lang.label("No line to select", "선택할 줄이 없음").into(),
            ));
        }
        self.services.navigator.update(cx, |n, cx| {
            n.select(
                SelectionSnapshot {
                    document: self.document,
                    line,
                    range: None,
                    revision: doc.revision,
                    by: self.tag,
                },
                cx,
            )
        });
        self.reveal(line, cx);
        Ok(())
    }
    pub fn set_folded(
        &mut self,
        line: LineId,
        folded: bool,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), DiagramError> {
        let lang = self.appearance.read(cx).snapshot().language;
        let layout = self.layout.as_ref().ok_or_else(|| {
            DiagramError::Unavailable(lang.label("No projection", "투영 없음").into())
        })?;
        let i = layout
            .lines
            .get(&line)
            .copied()
            .filter(|i| layout.nodes[*i].chain.foldable)
            .ok_or_else(|| {
                DiagramError::Unavailable(lang.label("No block to fold", "접을 상자가 없음").into())
            })?;
        self.fold_node(i, folded, cx);
        Ok(())
    }
    fn fold_node(&mut self, i: usize, folded: bool, cx: &mut Context<Self>) {
        let changed = if folded {
            Arc::make_mut(&mut self.closed).insert(i)
        } else {
            Arc::make_mut(&mut self.closed).remove(&i)
        };
        if changed {
            self.change_visibility(cx);
        }
    }
    fn tree_event(
        &mut self,
        _: &Entity<Tree>,
        event: &TreeEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            TreeEvent::ToggleRequested { id, expand } => {
                if let Ok(i) = id.parse::<usize>() {
                    self.fold_node(i, !expand, cx);
                }
            }
            TreeEvent::Selected { id } => {
                if self.echo.as_ref() == Some(id) {
                    self.echo = None;
                    return;
                }
                if let Some((file, source)) = self.layout.as_ref().and_then(|l| {
                    Some((l.file, l.nodes.get(id.parse::<usize>().ok()?)?.chain.source))
                }) && source.file == file
                {
                    let _ = self.select_line(source.line, window, cx);
                }
            }
            TreeEvent::Activated { .. } => {}
        }
    }
    fn mark_selected(
        &mut self,
        _: &Entity<VirtualList>,
        event: &ListSelection,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let source = self
            .display
            .borrow()
            .marks
            .get(event.index)
            .map(|m| m.source);
        if let Some(source) = source
            && self.layout.as_ref().is_some_and(|l| l.file == source.file)
        {
            let _ = self.select_line(source.line, window, cx);
        }
    }
    fn navigation(
        &mut self,
        _: &Entity<Navigator>,
        event: &NavigatorEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let NavigatorEvent::SelectionChanged(s) = event
            && s.by != self.tag
            && s.document == self.document
        {
            self.reveal(s.line, cx);
        }
    }
    fn analysis_event(
        &mut self,
        _: &Entity<Analysis>,
        event: &AnalysisEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let lang = self.appearance.read(cx).snapshot().language;
        match event {
            AnalysisEvent::Updated { id, analysis } if *id == self.document => {
                let now = self.services.analysis.read(cx).now(*id);
                let _ = self.set_analysis(Some(analysis.clone()), now, w, cx);
            }
            AnalysisEvent::Stale { id } if *id == self.document => {
                self.generation += 1;
                self.frame.state = DerivedState::Stale;
                self.frame.message = Some(
                    hbs_schema::language::StatusWord::Stale
                        .label_with(lang.labels())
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
            DocumentEvent::Changed { id, .. } if *id == self.document => {
                self.generation += 1;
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
                self.reset(cx);
                self.frame.key = None;
                self.frame.state = DerivedState::Unavailable(Arc::from(
                    lang.label("Document closed", "문서가 닫힘"),
                ));
                self.frame.message = Some(
                    lang.label("Unavailable (document closed)", "쓸 수 없음(문서가 닫힘)")
                        .into(),
                );
                cx.notify();
            }
            _ => {}
        }
    }
}
impl Focusable for DiagramView {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.tree.focus_handle(cx)
    }
}
impl Render for DiagramView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let have = self.frame.chain.is_some();
        focus_scope("diagram", &self.tree.focus_handle(cx), style)
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .children(self.frame.message.clone().and_then(|text| {
                let (icon, tone) = self.frame.state.style(hbs_ui::DERIVED_STYLES);
                hbs_ui::StatusLabel::new(text, icon, tone, self.appearance.clone()).ok()
            }))
            // The plan replay's place: the position word `계획` with its line, or `낡음`
            // (FX-REPLAY, `ux.md` 3).
            .children(self.frame.position.clone().and_then(|text| {
                let (icon, tone) = if self.plan_line.is_some() {
                    (hbs_ui::icons::Icon::Info, hbs_ui::StatusTone::Info)
                } else {
                    (hbs_ui::icons::Icon::Refresh, hbs_ui::StatusTone::Hint)
                };
                hbs_ui::StatusLabel::new(text, icon, tone, self.appearance.clone()).ok()
            }))
            .children(self.frame.dut_layer.clone().and_then(|text| {
                hbs_ui::StatusLabel::new(
                    text,
                    hbs_ui::icons::Icon::Warning,
                    hbs_ui::StatusTone::Warning,
                    self.appearance.clone(),
                )
                .ok()
            }))
            .when(have, |el| {
                el.child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .flex()
                        .child(div().flex_1().min_w_0().child(self.tree.clone()))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                // The axis of the timeline's lengths in words (FX-LANE).
                                .children(self.frame.axis_caption.clone().map(|caption| {
                                    div()
                                        .debug_selector(|| "diagram-axis".into())
                                        .flex_shrink_0()
                                        .min_w_0()
                                        .overflow_hidden()
                                        .child(hbs_ui::painted_text(caption))
                                }))
                                .child(div().flex_1().min_h_0().child(self.timeline.clone())),
                        ),
                )
            })
    }
}
