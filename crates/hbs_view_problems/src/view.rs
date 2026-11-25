use crate::{
    OPEN_DOCUMENTS,
    rows::{Input, Rows},
};
use gpui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, Render, SharedString, Subscription,
    Window, div, prelude::*,
};
use hbs_schema::Severity;
use hbs_text::{ByteRange, Revision};
use hbs_ui::tree::{Tree, TreeEvent};
use hbs_ui::{UiAppearance, focus_scope};
use hbs_workspace::{
    Analysis, AnalysisEvent, CheckLayer, DocumentAnalysis, DocumentEvent, DocumentId, Documents,
    Freshness, LayerReason, NavRequest, NavTarget, Navigator, Now,
};
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

#[derive(Clone)]
pub struct ProblemsServices {
    documents: Entity<Documents>,
    navigator: Entity<Navigator>,
    analysis: Entity<Analysis>,
}
impl ProblemsServices {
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
pub enum LayerRecord {
    Counts {
        by_severity: Arc<[(Severity, usize)]>,
        freshness: Freshness,
    },
    Unavailable {
        reason: LayerReason,
        freshness: Freshness,
    },
    Searching,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProblemRecord {
    pub line_id: hbs_text::LineId,
    pub severity: Severity,
    pub layer: CheckLayer,
    pub kind: Arc<str>,
    pub message: Arc<str>,
    pub line: u32,
    pub column: u32,
    pub range: ByteRange,
    pub revision: Revision,
    pub freshness: Freshness,
    /// The DUT profile the finding was found against, as its data names it
    /// (`DiagnosticData::Profile`: the run's or one a `duts` line lists); `None` for a finding
    /// whose data names none (FX-DOC1 request 6b, package FX-GEN-W2).
    pub profile: Option<Arc<str>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileGroupRecord {
    pub document: DocumentId,
    pub path: Arc<Path>,
    pub layers: [LayerRecord; 3],
    pub rows: Arc<[ProblemRecord]>,
    /// The files its findings were made from the saved bytes of (FR-UXA-43).
    pub unsaved: Arc<[Arc<Path>]>,
    /// The DUT profile its bench layer checked against (GEN-R-7).
    pub profile: Option<Arc<Path>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProblemsScope {
    OpenDocuments,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProblemsFrame {
    pub scope: ProblemsScope,
    pub files: Option<Arc<[FileGroupRecord]>>,
    pub rows_built: Option<usize>,
    pub message: Option<SharedString>,
    pub message_icon: Option<hbs_ui::icons::Icon>,
    pub painted: Vec<hbs_ui::tree::TreeRowFrame>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProblemsError {
    Unavailable(SharedString),
}

impl ProblemsError {
    fn label(&self, lang: hbs_ui::UiLanguage) -> String {
        match self {
            Self::Unavailable(reason) => hbs_schema::language::unavailable(
                lang.select(
                    hbs_schema::language::Language::English,
                    hbs_schema::language::Language::Korean,
                ),
                reason,
            ),
        }
    }
}
/// What the panel's line above the tree says: its icon and tone come from the kind, not from
/// its words, which are in the window's language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MessageKind {
    Searching,
    Stale,
    Refusal,
}

pub struct ProblemsView {
    lang: hbs_ui::UiLanguage,
    /// The kind of `frame.message`, set with it.
    message_kind: Option<MessageKind>,
    services: ProblemsServices,
    appearance: Entity<UiAppearance>,
    tree: Entity<Tree>,
    inputs: Vec<Input>,
    rows: Rc<Rows>,
    generation: u64,
    frame: ProblemsFrame,
    _subscriptions: Vec<Subscription>,
}

pub fn create_problems(
    services: ProblemsServices,
    appearance: Entity<UiAppearance>,
    tab_index: isize,
    window: &mut Window,
    cx: &mut App,
) -> Entity<ProblemsView> {
    cx.new(|cx| {
        let lang = appearance.read(cx).snapshot().language;
        let tree = cx.new(|cx| {
            Tree::new(
                lang.label("No open documents", "열린 문서 없음"),
                appearance.clone(),
                tab_index,
                cx,
            )
        });
        let subscriptions = vec![
            cx.observe_in(&appearance, window, |v: &mut ProblemsView, a, _, cx| {
                let lang = a.read(cx).snapshot().language;
                if lang != v.lang {
                    v.lang = lang;
                    v.tree.update(cx, |t, cx| {
                        t.set_empty_label(lang.label("No open documents", "열린 문서 없음"), cx)
                    });
                    v.prepare(cx);
                }
            }),
            cx.subscribe_in(&tree, window, ProblemsView::tree_event),
            cx.subscribe_in(&services.analysis, window, ProblemsView::analysis_event),
            cx.subscribe_in(&services.documents, window, ProblemsView::document_event),
        ];
        let inputs = services
            .documents
            .read(cx)
            .ids()
            .into_iter()
            .filter_map(|id| {
                let document = services.documents.read(cx).snapshot(id)?;
                let analysis = services
                    .analysis
                    .read(cx)
                    .snapshot(id)
                    .filter(|a| a.key.revision == document.revision);
                Some(Input {
                    document,
                    analysis,
                    now: services.analysis.read(cx).now(id),
                    unsaved: services.analysis.read(cx).unsaved_inputs(id),
                })
            })
            .collect();
        let mut view = ProblemsView {
            lang,
            message_kind: Some(MessageKind::Searching),
            services,
            appearance,
            tree,
            inputs,
            rows: Rc::new(Rows::default()),
            generation: 0,
            frame: ProblemsFrame {
                scope: ProblemsScope::OpenDocuments,
                files: None,
                rows_built: None,
                message: Some(lang.label("Searching", "찾는 중").into()),
                message_icon: None,
                painted: Vec::new(),
            },
            _subscriptions: subscriptions,
        };
        view.prepare(cx);
        view
    })
}
impl ProblemsView {
    fn set_message(&mut self, kind: MessageKind, text: impl Into<SharedString>) {
        self.frame.message = Some(text.into());
        self.message_kind = Some(kind);
    }
    pub fn services(&self) -> &ProblemsServices {
        &self.services
    }
    pub fn frame(&self, cx: &App) -> ProblemsFrame {
        let mut frame = self.frame.clone();
        if frame.files.is_some() {
            let painted = self.tree.read(cx).frame();
            frame.rows_built = Some(painted.constructed);
            frame.painted = painted.rows;
        }
        frame.message_icon = self.message_kind.map(|kind| message_style(kind).0);
        frame
    }
    pub fn set_analysis(
        &mut self,
        document: DocumentId,
        analysis: Option<Arc<DocumentAnalysis>>,
        now: Option<Now>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), ProblemsError> {
        if analysis
            .as_ref()
            .is_some_and(|a| a.key.document != document)
        {
            return Err(ProblemsError::Unavailable(
                self.lang
                    .label(
                        "Analysis belongs to another document",
                        "이 문서의 분석이 아님",
                    )
                    .into(),
            ));
        }
        let snapshot = self
            .services
            .documents
            .read(cx)
            .snapshot(document)
            .ok_or_else(|| {
                ProblemsError::Unavailable(
                    self.lang.label("Document is closed", "문서가 닫힘").into(),
                )
            })?;
        let unsaved = self.services.analysis.read(cx).unsaved_inputs(document);
        let previous = self.inputs.iter_mut().find(|i| i.document.id == document);
        if analysis
            .as_ref()
            .is_some_and(|a| a.key.revision != snapshot.revision)
        {
            // Keep the original text of the last publication so its coordinates stay meaningful.
            if let Some(input) = previous {
                input.now = now;
                input.unsaved = unsaved;
            } else {
                self.inputs.push(Input {
                    document: snapshot,
                    analysis: None,
                    now,
                    unsaved,
                });
            }
        } else {
            let input = Input {
                document: snapshot,
                analysis,
                now,
                unsaved,
            };
            if let Some(slot) = previous {
                let old = std::mem::replace(slot, input);
                cx.background_spawn(async move { drop(old) }).detach();
            } else {
                self.inputs.push(input);
            }
        }
        self.prepare(cx);
        Ok(())
    }
    fn prepare(&mut self, cx: &mut Context<Self>) {
        self.generation += 1;
        let generation = self.generation;
        let lang = self.lang;
        // The rows shown stay until the new ones are made: the panel does not blink to one line
        // at each keystroke, and `낡음` says what they are (FR-UXA-49).
        let had_files = self.frame.files.is_some();
        if had_files || self.message_kind == Some(MessageKind::Stale) {
            self.set_message(
                MessageKind::Stale,
                hbs_schema::language::StatusWord::Stale.label_with(lang.labels()),
            );
        } else {
            self.set_message(MessageKind::Searching, lang.label("Searching", "찾는 중"));
        }
        cx.notify();
        let inputs = self.inputs.clone();
        let task = cx.background_spawn(async move { Rows::new(&inputs, lang) });
        cx.spawn(async move |view, cx| {
            let prepared = task.await;
            view.update(cx, |view, cx| {
                if view.generation != generation {
                    cx.background_spawn(async move { drop(prepared) }).detach();
                    return;
                }
                match prepared {
                    Ok(rows) => {
                        let rows = Rc::new(rows);
                        let old_files = view.frame.files.replace(rows.files.clone());
                        let old_rows = view.rows.clone();
                        view.tree
                            .update(cx, |tree, cx| tree.set_source(rows.clone(), cx));
                        view.rows = rows;
                        let retired = Rc::try_unwrap(old_rows).ok();
                        cx.background_spawn(async move { drop((old_files, retired)) })
                            .detach();
                        view.frame.message = None;
                        view.message_kind = None;
                    }
                    Err(reason) => {
                        let text = reason.label(view.lang);
                        view.set_message(MessageKind::Refusal, text);
                        view.frame.files = None;
                        view.rows = Rc::new(Rows::default());
                        view.tree
                            .update(cx, |tree, cx| tree.set_source(view.rows.clone(), cx));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
    fn analysis_event(
        &mut self,
        _: &Entity<Analysis>,
        event: &AnalysisEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            AnalysisEvent::Updated { id, analysis } => {
                let now = self.services.analysis.read(cx).now(*id);
                let _ = self.set_analysis(*id, Some(analysis.clone()), now, window, cx);
            }
            // The files read from saved bytes changed: the file's header says it (FR-UXA-43).
            AnalysisEvent::UnsavedInputs { id, paths } => {
                if let Some(input) = self.inputs.iter_mut().find(|i| i.document.id == *id) {
                    input.unsaved = paths.clone();
                    self.prepare(cx);
                }
            }
            AnalysisEvent::Stale { id } => {
                if let Some(input) = self.inputs.iter_mut().find(|i| i.document.id == *id) {
                    input.now = self.services.analysis.read(cx).now(*id);
                    self.set_message(
                        MessageKind::Stale,
                        hbs_schema::language::StatusWord::Stale.label_with(self.lang.labels()),
                    );
                    cx.notify();
                    self.prepare(cx);
                }
            }
            _ => {}
        }
    }
    fn document_event(
        &mut self,
        _: &Entity<Documents>,
        event: &DocumentEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            DocumentEvent::Opened { id, .. } => {
                let a = self.services.analysis.read(cx).snapshot(*id);
                let now = self.services.analysis.read(cx).now(*id);
                let _ = self.set_analysis(*id, a, now, window, cx);
            }
            DocumentEvent::Changed { id, snapshot } => {
                if let Some(input) = self.inputs.iter_mut().find(|i| i.document.id == *id) {
                    if let Some(now) = &mut input.now {
                        now.revision = snapshot.revision;
                    }
                    self.prepare(cx);
                }
            }
            DocumentEvent::Closed { id } => {
                self.inputs.retain(|i| i.document.id != *id);
                self.prepare(cx);
            }
            _ => {}
        }
    }
    fn tree_event(
        &mut self,
        _: &Entity<Tree>,
        event: &TreeEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let TreeEvent::Activated { id } = event
            && let Some((document, row)) = self.rows.finding(id)
            && let Err(e) = self.go_to(document, row, cx)
        {
            let text = e.label(self.lang);
            self.set_message(MessageKind::Refusal, text);
            cx.notify();
        }
    }
    pub fn go_to(
        &mut self,
        document: DocumentId,
        row: usize,
        cx: &mut Context<Self>,
    ) -> Result<(), ProblemsError> {
        let file = self
            .rows
            .files
            .iter()
            .find(|f| f.document == document)
            .ok_or_else(|| {
                ProblemsError::Unavailable(
                    self.lang
                        .label("File could not be found", "파일을 찾을 수 없음")
                        .into(),
                )
            })?;
        let finding = file.rows.get(row).ok_or_else(|| {
            ProblemsError::Unavailable(
                self.lang
                    .label("Finding could not be found", "발견을 찾을 수 없음")
                    .into(),
            )
        })?;
        let request = NavRequest {
            path: file.path.clone(),
            target: NavTarget::Range {
                range: finding.range,
                revision: Some(finding.revision),
            },
        };
        self.services
            .navigator
            .update(cx, |n, cx| n.go_to(request, cx));
        Ok(())
    }
}
impl Focusable for ProblemsView {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.tree.focus_handle(cx)
    }
}
impl Render for ProblemsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        focus_scope("problems", &self.tree.focus_handle(cx), style)
            .size_full()
            .flex()
            .flex_col()
            .min_h_0()
            .child(hbs_ui::painted_text(
                style.language.label(OPEN_DOCUMENTS.0, OPEN_DOCUMENTS.1),
            ))
            .children(self.frame.message.clone().zip(self.message_kind).and_then(
                |(label, kind)| {
                    let (icon, tone) = message_style(kind);
                    hbs_ui::StatusLabel::new(label, icon, tone, self.appearance.clone()).ok()
                },
            ))
            .when(self.frame.files.is_some(), |el| {
                el.child(div().flex_1().min_h_0().child(self.tree.clone()))
            })
    }
}

fn message_style(kind: MessageKind) -> (hbs_ui::icons::Icon, hbs_ui::StatusTone) {
    use hbs_ui::{StatusTone, icons::Icon};
    match kind {
        MessageKind::Searching => (Icon::Search, StatusTone::Info),
        MessageKind::Stale => (Icon::Refresh, StatusTone::Warning),
        MessageKind::Refusal => (Icon::Warning, StatusTone::Warning),
    }
}
