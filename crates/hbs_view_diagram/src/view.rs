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
    tree::TreeSource,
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
    /// Physical line in the displayed document, when its source resolves there.
    pub line_label: Option<SharedString>,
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
    /// Wait-until timeout bound on the same axis, independent of its unknown completion time.
    pub timeout_end: Option<u16>,
    pub timeout_length: Option<hbs_schema::Nanos>,
    /// A mark of a step's slot (ADR 0067, package SLOT-G): the slot's nominal bar with its grid
    /// link, a line of an ordered expectation with its place, an end read. `None` for every
    /// other mark.
    pub slot: Option<crate::SlotMark>,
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
    /// `계획 · n줄`, or `계획 · 낡음` for a stale replay. Its row is the one the shared
    /// selection highlights, as for a running position.
    pub position: Option<SharedString>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiagramError {
    Unavailable(SharedString),
}

pub struct DiagramView {
    info_scroll: gpui::ScrollHandle,
    info_bar: hbs_ui::scrollbar::Scrollbar,
    fold_focus: [FocusHandle; 2],
    document: DocumentId,
    services: DiagramServices,
    appearance: Entity<UiAppearance>,
    timeline: Entity<VirtualList>,
    display: Rc<RefCell<Visible>>,
    painted_selection: Rc<std::cell::Cell<Option<usize>>>,
    layout: Option<Arc<Layout>>,
    closed: Arc<HashSet<usize>>,
    selected: Option<LineId>,
    tag: ViewTag,
    generation: u64,
    drawing_generation: u64,
    echo: Option<usize>,
    /// The plan replay's place in this document and its words, from the host (FX-REPLAY);
    /// `frame.position` is the words in the view's language.
    plan_line: Option<LineId>,
    plan_words: Option<hbs_schema::language::LocalizedText>,
    /// The document closed: the state and the message line say so in the window's language
    /// of the moment (review I9).
    document_closed: bool,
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
        let display = Rc::new(RefCell::new(Visible::default()));
        let painted = display.clone();
        let painted_selection = Rc::new(std::cell::Cell::new(None));
        let row_selection = painted_selection.clone();
        let view_handle = cx.weak_entity();
        let row_look = appearance.clone();
        let timeline = cx.new(|cx| {
            VirtualList::new(
                0,
                lang.label("No plan timeline markers", "계획의 타임라인 표지 없음"),
                appearance.clone(),
                tab_index,
                move |i, style, _, _| {
                    let data = painted.borrow();
                    let Some(row) = data.row(i) else {
                        return div().into_any_element();
                    };
                    let node = data.nodes[i];
                    let mut chain = div()
                        .debug_selector(move || format!("diagram-chain-cell-{i}"))
                        .flex()
                        .items_center()
                        .min_w_0()
                        .overflow_hidden()
                        .w(gpui::relative(0.42))
                        .flex_shrink_0()
                        .pl(gpui::px(
                            style.metrics.space()
                                + style.metrics.tree_indent() * f32::from(row.depth),
                        ));
                    if let Some(expanded) = row.expanded {
                        let view = view_handle.clone();
                        let icon = if expanded {
                            hbs_ui::icons::Icon::Down
                        } else {
                            hbs_ui::icons::Icon::Next
                        };
                        chain = chain.child(
                            div()
                                .id(("fold-diagram", i))
                                .cursor_pointer()
                                .child(icon.draw(
                                    style.theme,
                                    hbs_ui::theme::Token::Icon,
                                    style.metrics,
                                ))
                                .on_click(move |_, _, cx| {
                                    let _ = view.update(cx, |v: &mut DiagramView, cx| {
                                        v.fold_node(node, expanded, cx)
                                    });
                                    cx.stop_propagation();
                                }),
                        );
                    }
                    if let Some(icon) = row.icon {
                        chain = chain.child(icon.draw(
                            style.theme,
                            hbs_ui::theme::Token::Icon,
                            style.metrics,
                        ));
                    }
                    let label = row.label.clone();
                    let popup = row_look.clone();
                    let highlights = data.syntax[node].iter().map(|(range, token)| {
                        (
                            range.clone(),
                            gpui::HighlightStyle {
                                color: Some(style.theme.color(*token)),
                                ..Default::default()
                            },
                        )
                    });
                    chain = chain
                        .child(
                            div()
                                .id(("diagram-chain", i))
                                .flex_1()
                                .min_w_0()
                                .font_family(hbs_ui::metrics::CODE_FONT_FAMILY)
                                .text_size(gpui::px(style.metrics.content_font_size()))
                                .line_height(gpui::px(style.metrics.content_font_size()))
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .overflow_hidden()
                                .child(gpui::StyledText::new(row.label).with_highlights(highlights))
                                .tooltip(move |_, cx| {
                                    cx.new(|cx| {
                                        hbs_ui::Tooltip::new(label.clone(), popup.clone(), cx)
                                    })
                                    .into()
                                }),
                        )
                        .when_some(row.detail, |d, text| {
                            d.child(
                                div()
                                    .w(gpui::px(style.metrics.rem_pixels(DETAIL_WIDTH_REM)))
                                    .max_w(gpui::relative(0.33))
                                    .flex_shrink_0()
                                    .child(
                                        hbs_ui::TruncatedLabel::new(
                                            ("diagram-location", i),
                                            text,
                                            row_look.clone(),
                                        )
                                        .secondary()
                                        .color(hbs_ui::theme::Token::TextMuted),
                                    ),
                            )
                        });
                    let marks = &data.marks[data.ranges[i].clone()];
                    // Keep the name beside the measured mark. A full-width limit gets
                    // a small text background so its dotted line cannot strike through the label.
                    let mark_end = marks
                        .iter()
                        .filter_map(|m| m.shape.map(|shape| shape.end).or(m.timeout_end))
                        .max()
                        .unwrap_or(0);
                    let label_start = f32::from(mark_end) / f32::from(hbs_ui::lane::TRACK);
                    let track = div()
                        .debug_selector(move || format!("diagram-track-cell-{i}"))
                        .border_l_1()
                        .border_color(style.theme.color(hbs_ui::theme::Token::BorderVariant))
                        .relative()
                        .h_full()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .child(drawing::grid(data.ticks.clone(), style))
                        .children(marks.iter().map(|mark| {
                            div()
                                .absolute()
                                .bottom_0()
                                .left_0()
                                .w_full()
                                .h_full()
                                .child(drawing::mark_element(
                                    mark,
                                    data.total_nodes,
                                    data.origin,
                                    style,
                                ))
                        }))
                        .when(!marks.is_empty(), |d| {
                            d.child(
                                div()
                                    .absolute()
                                    .left(gpui::relative(if label_start < 0.8 {
                                        label_start
                                    } else {
                                        0.73
                                    }))
                                    .pl(style.metrics.gap(hbs_ui::metrics::Space::Gap))
                                    .top_0()
                                    .bottom_0()
                                    .right_0()
                                    .flex()
                                    .items_center()
                                    .child(
                                        div()
                                            .min_w_0()
                                            .when(label_start >= 0.8, |label| {
                                                label.bg(style
                                                    .theme
                                                    .color(hbs_ui::theme::Token::PanelBackground))
                                            })
                                            .child(
                                                hbs_ui::TruncatedLabel::new(
                                                    ("diagram-short", i),
                                                    data.captions[i].clone(),
                                                    row_look.clone(),
                                                )
                                                .secondary()
                                                .color(hbs_ui::theme::Token::TextMuted)
                                                .with_tooltip(data.tooltips[i].clone()),
                                            ),
                                    ),
                            )
                        });
                    div()
                        .size_full()
                        .flex()
                        .items_center()
                        .bg(style.theme.color(hbs_ui::theme::Token::EditorBackground))
                        .when(data.blocks[i], |d| {
                            d.bg(style
                                .theme
                                .color(hbs_ui::theme::Token::EditorSubheaderBackground))
                        })
                        .when(row_selection.get() == Some(i), |row| {
                            row.bg(style.selected_row_color())
                        })
                        .border_b_1()
                        .border_color(style.theme.color(hbs_ui::theme::Token::BorderVariant))
                        .child(chain)
                        .child(track)
                        .into_any_element()
                },
                cx,
            )
            .with_compact_rows()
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
                        v.timeline.update(cx, |list, cx| {
                            list.set_empty_label(
                                lang.label("No plan timeline markers", "계획의 타임라인 표지 없음"),
                                cx,
                            )
                        });
                        v.frame.position = plan_note(lang, v.plan_words.as_ref());
                        if v.document_closed {
                            v.say_closed(lang);
                            cx.notify();
                            return;
                        }
                        let model = v.services.analysis.read(cx);
                        let analysis = model.snapshot(v.document);
                        let now = model.now(v.document);
                        let _ = v.set_analysis(analysis, now, window, cx);
                    }
                },
            ),
            cx.subscribe_in(&timeline, window, DiagramView::mark_selected),
            cx.subscribe_in(&services.navigator, window, DiagramView::navigation),
            cx.subscribe_in(&services.analysis, window, DiagramView::analysis_event),
            cx.subscribe_in(&services.documents, window, DiagramView::document_event),
        ];
        let analysis = services.analysis.read(cx).snapshot(document);
        let now = services.analysis.read(cx).now(document);
        timeline.update(cx, |list, cx| list.set_scrollbar(true, cx));
        let info_scroll = gpui::ScrollHandle::new();
        let mut view = DiagramView {
            info_bar: hbs_ui::scrollbar::Scrollbar::new(
                hbs_ui::scrollbar::ScrollAxis::Vertical,
                info_scroll.clone(),
            ),
            info_scroll,
            fold_focus: std::array::from_fn(|i| {
                hbs_ui::focus_handle(tab_index + 1 + i as isize, cx)
            }),
            document,
            services,
            appearance,
            timeline,
            display,
            painted_selection,
            layout: None,
            closed: Arc::default(),
            generation: 0,
            drawing_generation: 0,
            echo: None,
            tag,
            selected: None,
            plan_line: None,
            plan_words: None,
            document_closed: false,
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
    /// 4.2): its `line` and the `words` the view shows (`계획 · n줄`). A stale replay has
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
            let list = self.timeline.read(cx);
            let paint = list.frame();
            let data = self.display.borrow();
            f.rows_built = Some(paint.constructed);
            f.painted = paint
                .painted
                .into_iter()
                .filter_map(|(i, bounds)| {
                    let row = data.row(i)?;
                    Some(hbs_ui::tree::TreeRowFrame {
                        index: i,
                        label: Some(row.label),
                        detail: row.detail,
                        icon: row.icon,
                        bounds,
                        depth: row.depth,
                        expanded: row.expanded,
                        selected: list.selected() == Some(i),
                        marked: false,
                        fault: None,
                    })
                })
                .collect();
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
        self.timeline.update(cx, |l, cx| l.set_count(0, cx));
        let old = self.display.replace(empty);
        let layout = self.layout.take();
        cx.background_spawn(async move { drop((old, layout)) })
            .detach();
    }
    /// The state and the message line of a closed document, in `lang`.
    fn say_closed(&mut self, lang: hbs_ui::UiLanguage) {
        self.frame.state =
            DerivedState::Unavailable(Arc::from(lang.label("Document closed", "문서가 닫힘")));
        self.frame.message = Some(
            lang.label("Unavailable (document closed)", "쓸 수 없음(문서가 닫힘)")
                .into(),
        );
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
        self.timeline.update(cx, |list, cx| {
            list.clear_selection(cx);
            list.set_count(visible.chain.len(), cx);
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
            self.timeline
                .update(cx, |list, cx| list.clear_selection(cx));
        }
        if let Some((_, index)) = active
            && self.timeline.read(cx).selected() != Some(index)
        {
            self.echo = Some(index);
            if self
                .timeline
                .update(cx, |list, cx| list.select(index, cx))
                .is_err()
            {
                self.echo = None;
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
    fn fold_all(&mut self, fold: bool, cx: &mut Context<Self>) {
        let Some(layout) = self.layout.clone() else {
            return;
        };
        if !fold {
            self.closed = Arc::default();
            self.change_visibility(cx);
            return;
        }
        let task = cx.background_spawn({
            let l = layout.clone();
            async move {
                l.nodes
                    .iter()
                    .enumerate()
                    .filter(|(_, n)| n.chain.foldable)
                    .map(|(i, _)| i)
                    .collect()
            }
        });
        cx.spawn(async move |v, cx| {
            let all = task.await;
            let _ = v.update(cx, |v, cx| {
                if v.layout.as_ref().is_some_and(|l| Arc::ptr_eq(l, &layout)) {
                    v.closed = Arc::new(all);
                    v.change_visibility(cx);
                }
            });
        })
        .detach();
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
    fn mark_selected(
        &mut self,
        _: &Entity<VirtualList>,
        event: &ListSelection,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.echo.take() == Some(event.index) {
            return;
        }
        let source = self
            .display
            .borrow()
            .chain
            .get(event.index)
            .map(|row| row.source);
        cx.notify();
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
                self.document_closed = true;
                self.say_closed(lang);
                cx.notify();
            }
            _ => {}
        }
    }
}
impl Focusable for DiagramView {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.timeline.focus_handle(cx)
    }
}
impl Render for DiagramView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let have = self.frame.chain.is_some();
        self.painted_selection
            .set(self.timeline.read(cx).selected());
        focus_scope("diagram", &self.timeline.focus_handle(cx), style)
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .children(
                self.frame
                    .message
                    .clone()
                    .filter(|text| {
                        self.frame.state != DerivedState::Current
                            || text.as_ref()
                                != self
                                    .frame
                                    .state
                                    .label_in(crate::model_language(style.language))
                    })
                    .and_then(|text| {
                        let (icon, tone) = self.frame.state.style(hbs_ui::DERIVED_STYLES);
                        hbs_ui::StatusLabel::new(text, icon, tone, self.appearance.clone()).ok()
                    }),
            )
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
                let data = self.display.borrow();
                let lang = style.language;
                let selected = self
                    .timeline
                    .read(cx)
                    .selected()
                    .filter(|i| *i < data.chain.len());
                el.child(
                    div()
                        .flex()
                        .items_center()
                        .min_w_0()
                        .px(style.metrics.start_line())
                        .py(gpui::px(style.metrics.space()))
                        .gap(gpui::px(style.metrics.padding()))
                        .child(
                            div()
                                .border_1()
                                .border_color(style.theme.color(hbs_ui::theme::Token::Border))
                                .px(gpui::px(style.metrics.space()))
                                // The position word of the plan's words (BB3-UI F6).
                                .child(hbs_ui::painted_text(
                                    hbs_plan::words::POSITION.text(crate::model_language(lang)),
                                )),
                        )
                        // The axis's words in the body step and the hatching's after them in the
                        // muted secondary step (견본 6판 `.dg-top`), each chunk whole (package
                        // FU3-PLAN).
                        .child(
                            div().flex_1().min_w_0().children(
                                self.layout
                                    .as_ref()
                                    .and_then(|layout| {
                                        Some((
                                            layout.caption_words.clone()?,
                                            layout.caption.clone()?,
                                        ))
                                    })
                                    .map(|((main, lead), full)| {
                                        let chunk = |chunk: &SharedString| {
                                            hbs_ui::painted_text(chunk.clone())
                                                .max_w_full()
                                                .truncate()
                                        };
                                        let words = main.clone();
                                        // The whole line, the axis's caption, is the tooltip: a
                                        // chunk wider than the band ends in an ellipsis (J87).
                                        let look = self.appearance.clone();
                                        div()
                                            .id("diagram-caption")
                                            .debug_selector(|| "diagram-caption".into())
                                            .tooltip(move |_, cx| {
                                                cx.new(|cx| {
                                                    hbs_ui::Tooltip::new(
                                                        full.clone(),
                                                        look.clone(),
                                                        cx,
                                                    )
                                                })
                                                .into()
                                            })
                                            .child(
                                                div()
                                                    .debug_selector(move || {
                                                        hbs_ui::text_selector(&words.join(" "))
                                                    })
                                                    .flex()
                                                    .flex_wrap()
                                                    .items_baseline()
                                                    .gap_x(gpui::px(style.metrics.space()))
                                                    .children(main.iter().map(chunk))
                                                    .children(lead.iter().flat_map(|lead| {
                                                        lead.iter().map(|word| {
                                                            chunk(word)
                                                                .text_size(gpui::px(
                                                                    style.metrics.secondary_size(),
                                                                ))
                                                                .text_color(style.theme.color(
                                                                    hbs_ui::theme::Token::TextMuted,
                                                                ))
                                                        })
                                                    })),
                                            )
                                    }),
                            ),
                        )
                        .children(
                            [
                                (
                                    true,
                                    lang.label("Collapse all", "모두 접기"),
                                    hbs_ui::icons::Icon::StepOut,
                                ),
                                (
                                    false,
                                    lang.label("Expand all", "모두 펼치기"),
                                    hbs_ui::icons::Icon::StepInto,
                                ),
                            ]
                            .into_iter()
                            .enumerate()
                            .map(|(i, (fold, title, icon))| {
                                let view = cx.weak_entity();
                                hbs_ui::Button::new(
                                    ("diagram-fold-all", i),
                                    title,
                                    &self.fold_focus[i],
                                    self.appearance.clone(),
                                )
                                .icon_only(icon)
                                .on_activate(move |_, cx| {
                                    let _ = view.update(cx, |v, cx| v.fold_all(fold, cx));
                                })
                            }),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_shrink_0()
                        .px(gpui::px(style.metrics.padding()))
                        .child(
                            div().w(gpui::relative(0.42)).child(
                                hbs_ui::TruncatedLabel::new(
                                    "diagram-chain-heading",
                                    lang.label("CHAIN", "사슬"),
                                    self.appearance.clone(),
                                )
                                .secondary()
                                .color(hbs_ui::theme::Token::TextMuted),
                            ),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .debug_selector(|| "diagram-axis".into())
                                .children(
                                    self.frame
                                        .axis
                                        .as_ref()
                                        .map(|axis| drawing::axis_ruler(axis, style)),
                                ),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .on_key_down(cx.listener(|v, e: &gpui::KeyDownEvent, _, cx| {
                            if e.keystroke.modifiers != gpui::Modifiers::default() {
                                return;
                            }
                            let Some(i) = v.timeline.read(cx).selected() else {
                                return;
                            };
                            let data = v.display.borrow();
                            let Some(row) = data.row(i) else {
                                return;
                            };
                            let action = e.keystroke.key.as_str();
                            let node = data.nodes[i];
                            let jump = match (action, row.expanded) {
                                ("left", Some(true)) | ("right", Some(false)) => None,
                                ("left", _) => data.parent(i),
                                ("right", Some(true)) if data.parent(i + 1) == Some(i) => {
                                    Some(i + 1)
                                }
                                ("enter" | "space", Some(_)) if !e.is_held => None,
                                _ => return,
                            };
                            drop(data);
                            if let Some(next) = jump {
                                let _ = v.timeline.update(cx, |l, cx| l.select(next, cx));
                            } else if let Some(open) = row.expanded {
                                if action == "left" || action == "right" {
                                    if (action == "left") == open {
                                        v.fold_node(node, open, cx);
                                    }
                                } else {
                                    v.fold_node(node, open, cx);
                                }
                            }
                            cx.stop_propagation();
                        }))
                        .child(self.timeline.clone()),
                )
                .child(
                    div()
                        .relative()
                        .flex_shrink_0()
                        .max_h(gpui::relative(0.46))
                        .overflow_hidden()
                        .child(
                            div()
                                .flex()
                                .flex_shrink_0()
                                .gap(style.metrics.gap(hbs_ui::metrics::Space::Gap))
                                .px(style.section_margin())
                                .py(style.metrics.gap(hbs_ui::metrics::Space::Gap))
                                .items_start()
                                .id("diagram-information")
                                .debug_selector(|| "diagram-information".into())
                                .flex_wrap()
                                .overflow_y_scroll()
                                .max_h_full()
                                .track_scroll(&self.info_scroll)
                                .child(
                                    style
                                        .section_with_hint(
                                            lang.label("Selected", "선택한 줄"),
                                            selected.and_then(|i| data.chain[i].line_label.clone()),
                                        )
                                        .id("diagram-selected")
                                        .debug_selector(|| "diagram-selected".into())
                                        .flex_grow(1.)
                                        .flex_basis(style.metrics.scaled_px(SECTION_BASIS))
                                        .max_w_full()
                                        .when(selected.is_none(), |d| {
                                            d.child(lang.label("Select a row", "줄을 고르세요"))
                                        })
                                        .when_some(selected, |d, i| {
                                            let row = &data.chain[i];
                                            d.child(style.code_box(row.label.clone()))
                                                .children(
                                                    row.detail
                                                        .as_ref()
                                                        .filter(|words| {
                                                            Some(*words) != row.line_label.as_ref()
                                                        })
                                                        .cloned()
                                                        .map(|words| {
                                                            div()
                                                                .px(style.section_text_inset())
                                                                .child(hbs_ui::painted_text(words))
                                                        }),
                                                )
                                                .children(data.ranges[i].clone().map(|index| {
                                                    let mark = &data.marks[index];
                                                    // The mark's words in their chunks, the same
                                                    // in both languages (package FU3-PLAN).
                                                    let words = data.wrap_words[index].clone();
                                                    // The mark's whole words are the tooltip:
                                                    // a chunk wider than the column ends in an
                                                    // ellipsis (J87).
                                                    let full = mark.label.clone();
                                                    let look = self.appearance.clone();
                                                    let label = div()
                                                        .id(("diagram-selected-mark", index))
                                                        .debug_selector({
                                                            let label = mark.label.clone();
                                                            move || hbs_ui::text_selector(&label)
                                                        })
                                                        .tooltip(move |_, cx| {
                                                            cx.new(|cx| {
                                                                hbs_ui::Tooltip::new(
                                                                    full.clone(),
                                                                    look.clone(),
                                                                    cx,
                                                                )
                                                            })
                                                            .into()
                                                        })
                                                        .flex()
                                                        .flex_wrap()
                                                        .gap_x(gpui::px(style.metrics.space()))
                                                        .children(words.iter().cloned().map(
                                                            |word| {
                                                                hbs_ui::painted_text(word)
                                                                    .max_w_full()
                                                                    .truncate()
                                                            },
                                                        ));
                                                    div()
                                                        .px(style.section_text_inset())
                                                        .child(label)
                                                }))
                                        }),
                                )
                                .child(drawing::legend(style)),
                        )
                        .child(self.info_bar.element(style)),
                )
            })
    }
}

/// The chain's detail column in rem and an information section's flex basis at the default UI
/// size: widths, not spacing steps.
const DETAIL_WIDTH_REM: f32 = 6.5;
const SECTION_BASIS: f32 = 285.;
