use crate::{
    FILTER_PLACEHOLDER, OPEN_DOCUMENTS, ProblemFilter, SEVERITIES, filter_line_in,
    project_labels::{
        CHECK_PROJECT, PROJECT_NO_TEST_FILES, left_out_text_in, project_generations_in,
        project_header_in, project_refusal_text_in,
    },
    project_rows::ProjectRows,
    rows::{Input, Rows, model_language},
};
use gpui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, Render, SharedString, Subscription,
    Window, div, prelude::*, px,
};
use hbs_schema::Severity;
use hbs_schema::language::LocalizedText;
use hbs_text::{ByteRange, Revision};
use hbs_ui::tree::{Tree, TreeEvent, TreeMenuChosen, TreeMenuRequested, TreeRowFrame};
use hbs_ui::{InputTextStyle, TextInput, TextInputEvent, UiAppearance, focus_scope};
use hbs_workspace::{
    Analysis, AnalysisEvent, CheckLayer, CheckedText, DocumentAnalysis, DocumentEvent, DocumentId,
    Documents, Freshness, LayerReason, NavLineEvent, NavRequest, NavRequestId, NavTarget,
    Navigator, Now, OpenError, ProjectCheck, ProjectCheckEvent, ProjectCheckPhase,
    ProjectCheckRefusal, ProjectCheckSnapshot,
};
use std::collections::HashSet;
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

/// Which findings the panel shows: the live analysis of the open documents, or the last
/// project check's report (package FX-PRJ). The header says which; the two are never mixed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProblemsScope {
    OpenDocuments,
    Project,
}

/// One finding of the project check (package FX-PRJ): as a [`ProblemRecord`], placed in the text
/// the file was checked in. The report's freshness is the file's ([`ProjectFileRecord`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectProblemRecord {
    pub severity: Severity,
    pub layer: CheckLayer,
    pub kind: Arc<str>,
    pub message: Arc<str>,
    /// 1-based, in the text checked.
    pub line: u32,
    /// 1-based, in Unicode scalars.
    pub column: u32,
    pub range: ByteRange,
    pub profile: Option<Arc<str>>,
}

/// One test file of the project check's report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectFileRecord {
    pub path: Arc<Path>,
    /// The editor's text or the saved bytes (shown on the file's row).
    pub source: CheckedText,
    /// The three layer summaries; `None` for a file that was not read.
    pub layers: Option<[LayerRecord; 3]>,
    /// Why the file was not read, when it was not.
    pub not_read: Option<OpenError>,
    /// Its findings in source order.
    pub rows: Arc<[ProjectProblemRecord]>,
    /// The DUT profile its bench layer checked against.
    pub profile: Option<Arc<Path>>,
    /// The report's freshness.
    pub freshness: Freshness,
}

/// What the project section of the last drawing shows (package FX-PRJ).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectFrame {
    /// `프로젝트`, or `프로젝트 · 파일 {n}개` with a report.
    pub header: SharedString,
    /// The input generations the report was made with; `None` without a report.
    pub generations: Option<SharedString>,
    /// The files the report left out because a declaration says they are no test files of their
    /// own, with how many of each and why (FX-UI3, `left_out_text_in`); `None` when it left none
    /// out, and without a report.
    pub left_out: Option<SharedString>,
    /// The report's freshness, shown as its word beside the header.
    pub freshness: Option<Freshness>,
    pub phase: ProjectCheckPhase,
    /// `찾는 중` while a check runs, `쓸 수 없음(이유)` for a refusal, or why a finding could not be
    /// reached.
    pub message: Option<SharedString>,
    pub message_icon: Option<hbs_ui::icons::Icon>,
    /// The files of the report's rows; `None` before a report.
    pub files: Option<Arc<[ProjectFileRecord]>>,
    /// The bound on the number of files and how many were not checked past it, when some were
    /// not.
    pub over: Option<(usize, usize)>,
    pub rows_built: Option<usize>,
    pub painted: Vec<TreeRowFrame>,
    /// How many findings of the report the filter hides; `None` while the filter is off
    /// (package UXR-FLOW).
    pub hidden: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProblemsFrame {
    pub scope: ProblemsScope,
    pub files: Option<Arc<[FileGroupRecord]>>,
    pub rows_built: Option<usize>,
    pub message: Option<SharedString>,
    pub message_icon: Option<hbs_ui::icons::Icon>,
    pub painted: Vec<hbs_ui::tree::TreeRowFrame>,
    /// The project check's section (package FX-PRJ): apart from the open documents' rows.
    pub project: ProjectFrame,
    /// The filter both scopes' rows are made with (package UXR-FLOW).
    pub filter: ProblemFilter,
    /// How many findings of the open documents the filter hides; `None` while it is off.
    pub hidden: Option<usize>,
}

/// Why the panel could not do something, with its reason in both languages (review I9): the
/// panel keeps the value and words it in the window's language of the moment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProblemsError {
    Unavailable(LocalizedText),
}

impl ProblemsError {
    /// `쓸 수 없음(이유)` of a reason of the kit's words, `english` and `korean`.
    pub(crate) fn unavailable(english: &str, korean: &str) -> Self {
        Self::Unavailable(LocalizedText {
            english: english.to_owned(),
            korean: korean.to_owned(),
        })
    }
    /// `쓸 수 없음(이유)` in both languages.
    fn labels(&self) -> LocalizedText {
        LocalizedText::render(|language| match self {
            Self::Unavailable(reason) => {
                hbs_schema::language::unavailable(language, reason.text(language))
            }
        })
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

/// The line above the open documents' tree, as a value (review I9): its words are made in the
/// window's language when the frame is read or the panel painted.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Message {
    Searching,
    Stale,
    /// The rows could not be made; made again with the rows.
    Refusal(LocalizedText),
    /// Why a finding could not be reached: it stays when only the window's language changes.
    Unreached(LocalizedText),
}

impl Message {
    fn kind(&self) -> MessageKind {
        match self {
            Self::Searching => MessageKind::Searching,
            Self::Stale => MessageKind::Stale,
            Self::Refusal(_) | Self::Unreached(_) => MessageKind::Refusal,
        }
    }
    fn text(&self, lang: hbs_ui::UiLanguage) -> SharedString {
        match self {
            Self::Searching => lang.label("Searching", "찾는 중").into(),
            Self::Stale => hbs_schema::language::StatusWord::Stale
                .label_with(lang.labels())
                .into(),
            Self::Refusal(text) | Self::Unreached(text) => {
                text.text(model_language(lang)).to_owned().into()
            }
        }
    }
}

/// What the panel asks of the assembly (package UXR-FLOW).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProblemsEvent {
    /// Enter on a layer summary `쓸 수 없음(DUT 프로필을 고르지 않음)`: the DUT profile finder, where
    /// the person picks one. The panel picks nothing.
    PickDutProfile,
}

impl gpui::EventEmitter<ProblemsEvent> for ProblemsView {}

pub struct ProblemsView {
    docked_tools: bool,
    lang: hbs_ui::UiLanguage,
    /// The line above the open documents' tree; `frame.message` is made from it.
    message: Option<Message>,
    services: ProblemsServices,
    appearance: Entity<UiAppearance>,
    tree: Entity<Tree>,
    inputs: Vec<Input>,
    rows: Rc<Rows>,
    collapsed: std::collections::HashSet<DocumentId>,
    generation: u64,
    frame: ProblemsFrame,
    /// The project check the section shows and its button asks (package FX-PRJ).
    project: Project,
    /// The filter's text field and the focus of its severity buttons (package UXR-FLOW).
    filter_input: Entity<TextInput>,
    severity_buttons: [FocusHandle; SEVERITIES.len()],
    /// How many findings of the open documents' rows shown the filter hides.
    hidden: usize,
    _subscriptions: Vec<Subscription>,
}

/// The project section's state (package FX-PRJ).
struct Project {
    check: Entity<ProjectCheck>,
    snapshot: Arc<ProjectCheckSnapshot>,
    tree: Entity<Tree>,
    rows: Rc<ProjectRows>,
    /// Rises with every preparation of the rows; an older one is dropped.
    generation: u64,
    /// The files of the rows shown; `None` before a report.
    files: Option<Arc<[crate::ProjectFileRecord]>>,
    /// Why a finding could not be reached or the rows could not be made, in both languages.
    notice: Option<LocalizedText>,
    /// The numbered line request of the last finding gone to.
    request: Option<NavRequestId>,
    /// The focus of the header's buttons: the two scopes and the check.
    buttons: [FocusHandle; 3],
    /// The files whose rows are folded under their header (package UXR-FLOW).
    collapsed: HashSet<Arc<Path>>,
    /// How many findings of the rows shown the filter hides.
    hidden: usize,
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
            let mut tree = Tree::new(
                lang.label("No open documents", "열린 문서 없음"),
                appearance.clone(),
                tab_index,
                cx,
            );
            // A row's context menu (package UXR-TEST, `ux.md` 2.1.3).
            tree.allow_menu(cx);
            tree
        });
        let subscriptions = vec![
            cx.observe_in(
                &appearance,
                window,
                |v: &mut ProblemsView, a, window, cx| {
                    let lang = a.read(cx).snapshot().language;
                    if lang != v.lang {
                        v.lang = lang;
                        v.tree.update(cx, |t, cx| {
                            t.set_empty_label(lang.label("No open documents", "열린 문서 없음"), cx)
                        });
                        let _ = v.filter_input.update(cx, |input, cx| {
                            input.set_placeholder(
                                lang.label(FILTER_PLACEHOLDER.0, FILTER_PLACEHOLDER.1),
                                window,
                                cx,
                            )
                        });
                        v.prepare_rows(true, cx);
                        v.prepare_project(cx);
                    }
                },
            ),
            cx.subscribe_in(&tree, window, ProblemsView::tree_event),
            cx.subscribe_in(
                &tree,
                window,
                |v: &mut ProblemsView, tree, asked: &TreeMenuRequested, window, cx| {
                    let entries = v.row_menu(&asked.id, false);
                    tree.update(cx, |tree, cx| tree.open_menu(entries, window, cx));
                },
            ),
            cx.subscribe_in(
                &tree,
                window,
                |v: &mut ProblemsView, tree, chosen: &TreeMenuChosen, window, cx| {
                    let event = TreeEvent::Activated {
                        id: chosen.id.clone(),
                    };
                    v.tree_event(tree, &event, window, cx);
                },
            ),
            cx.subscribe_in(&services.analysis, window, ProblemsView::analysis_event),
            cx.subscribe_in(&services.documents, window, ProblemsView::document_event),
        ];
        let check = services.analysis.read(cx).project_check();
        let project_tree = cx.new(|cx| {
            let mut tree = Tree::new(
                lang.label(PROJECT_NO_TEST_FILES.0, PROJECT_NO_TEST_FILES.1),
                appearance.clone(),
                tab_index,
                cx,
            );
            tree.allow_menu(cx);
            tree
        });
        let subscriptions: Vec<Subscription> = subscriptions
            .into_iter()
            .chain([
                cx.subscribe_in(&check, window, ProblemsView::project_event),
                cx.subscribe_in(&project_tree, window, ProblemsView::project_tree_event),
                cx.subscribe_in(
                    &project_tree,
                    window,
                    |v: &mut ProblemsView, tree, asked: &TreeMenuRequested, window, cx| {
                        let entries = v.row_menu(&asked.id, true);
                        tree.update(cx, |tree, cx| tree.open_menu(entries, window, cx));
                    },
                ),
                cx.subscribe_in(
                    &project_tree,
                    window,
                    |v: &mut ProblemsView, tree, chosen: &TreeMenuChosen, window, cx| {
                        let event = TreeEvent::Activated {
                            id: chosen.id.clone(),
                        };
                        v.project_tree_event(tree, &event, window, cx);
                    },
                ),
                cx.subscribe_in(&services.navigator, window, ProblemsView::line_event),
            ])
            .collect();
        let project = Project {
            snapshot: check.read(cx).snapshot(),
            check,
            tree: project_tree,
            rows: Rc::new(ProjectRows::default()),
            generation: 0,
            files: None,
            notice: None,
            request: None,
            buttons: [(); 3].map(|()| hbs_ui::focus_handle(tab_index, cx)),
            collapsed: HashSet::new(),
            hidden: 0,
        };
        let filter_input = cx.new(|cx| {
            TextInput::new(
                appearance.clone(),
                InputTextStyle::Ui,
                tab_index,
                window,
                cx,
            )
        });
        // The placeholder is one line of the kit's words: it is never refused.
        let _ = filter_input.update(cx, |input, cx| {
            input.set_placeholder(
                lang.label(FILTER_PLACEHOLDER.0, FILTER_PLACEHOLDER.1),
                window,
                cx,
            )
        });
        let mut subscriptions = subscriptions;
        subscriptions.push(cx.subscribe_in(&filter_input, window, ProblemsView::filter_event));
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
            docked_tools: false,
            lang,
            message: Some(Message::Searching),
            services,
            appearance,
            tree,
            inputs,
            rows: Rc::new(Rows::default()),
            collapsed: Default::default(),
            generation: 0,
            frame: ProblemsFrame {
                scope: ProblemsScope::OpenDocuments,
                files: None,
                rows_built: None,
                message: None,
                message_icon: None,
                painted: Vec::new(),
                project: ProjectFrame {
                    header: project_header_in(lang, None).into(),
                    generations: None,
                    left_out: None,
                    freshness: None,
                    phase: ProjectCheckPhase::Idle,
                    message: None,
                    message_icon: None,
                    files: None,
                    over: None,
                    rows_built: None,
                    painted: Vec::new(),
                    hidden: None,
                },
                filter: ProblemFilter::default(),
                hidden: None,
            },
            project,
            filter_input,
            severity_buttons: [(); SEVERITIES.len()].map(|()| hbs_ui::focus_handle(tab_index, cx)),
            hidden: 0,
            _subscriptions: subscriptions,
        };
        view.prepare(cx);
        view.prepare_project(cx);
        view
    })
}
impl ProblemsView {
    fn set_message(&mut self, message: Message) {
        self.message = Some(message);
    }
    pub fn services(&self) -> &ProblemsServices {
        &self.services
    }
    pub fn frame(&self, cx: &App) -> ProblemsFrame {
        let mut frame = self.frame.clone();
        // A scope's tree is painted only while that scope is shown.
        if frame.files.is_some() && frame.scope == ProblemsScope::OpenDocuments {
            let painted = self.tree.read(cx).frame();
            frame.rows_built = Some(painted.constructed);
            frame.painted = painted.rows;
        }
        frame.message = self.message.as_ref().map(|m| m.text(self.lang));
        frame.message_icon = self.message.as_ref().map(|m| message_style(m.kind()).0);
        frame.project = self.project_frame(cx);
        frame.hidden = frame.filter.is_on().then_some(self.hidden);
        frame
    }

    /// The filter the rows of both scopes are made with (package UXR-FLOW).
    pub fn filter(&self) -> &ProblemFilter {
        &self.frame.filter
    }

    /// Keeps only the findings whose message or kind holds `text`, letter for letter; empty
    /// keeps them all. The field shows `text`.
    pub fn set_filter_text(
        &mut self,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), hbs_ui::InputError> {
        self.filter_input
            .update(cx, |input, cx| input.set_value(text, window, cx))?;
        // The field's `Changed` applies it; set again for a field that held it already.
        self.apply_filter(self.frame.filter.with_text(text), cx);
        Ok(())
    }

    /// Shows or hides the findings of the severity at `index` of [`SEVERITIES`].
    pub fn set_severity_shown(&mut self, index: usize, shown: bool, cx: &mut Context<Self>) {
        self.apply_filter(self.frame.filter.with_shown(index, shown), cx);
    }

    fn apply_filter(&mut self, filter: ProblemFilter, cx: &mut Context<Self>) {
        if filter == self.frame.filter {
            return;
        }
        self.frame.filter = filter;
        self.prepare(cx);
        self.prepare_project(cx);
    }

    fn filter_event(
        &mut self,
        _: &Entity<TextInput>,
        event: &TextInputEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let TextInputEvent::Changed(value) = event {
            self.apply_filter(self.frame.filter.with_text(value), cx);
        }
    }

    /// The scope the panel shows (package FX-PRJ).
    pub fn scope(&self) -> ProblemsScope {
        self.frame.scope
    }

    /// Shows `scope`: the open documents' live rows or the project check's report. The focus
    /// that was in the tree of the scope hidden goes to the tree shown.
    pub fn set_scope(&mut self, scope: ProblemsScope, window: &mut Window, cx: &mut Context<Self>) {
        if scope == self.frame.scope {
            return;
        }
        let hidden = self.shown_tree().focus_handle(cx);
        self.frame.scope = scope;
        if hidden.contains_focused(window, cx) {
            window.focus(&self.shown_tree().focus_handle(cx), cx);
        }
        cx.notify();
    }

    /// The tree of the scope shown.
    fn shown_tree(&self) -> &Entity<Tree> {
        match self.frame.scope {
            ProblemsScope::OpenDocuments => &self.tree,
            ProblemsScope::Project => &self.project.tree,
        }
    }

    /// The tree of the project section (package FX-PRJ): its own focus, apart from the open
    /// documents' tree (`Focusable` of the view).
    pub fn project_tree(&self) -> Entity<Tree> {
        self.project.tree.clone()
    }

    /// The project section as it is drawn (package FX-PRJ).
    fn project_frame(&self, cx: &App) -> ProjectFrame {
        let snapshot = &self.project.snapshot;
        let report = snapshot.report.as_ref();
        let message = self.project_message();
        let painted = match self.frame.scope {
            ProblemsScope::Project => self.project.tree.read(cx).frame(),
            ProblemsScope::OpenDocuments => hbs_ui::tree::TreeFrame::default(),
        };
        ProjectFrame {
            header: project_header_in(self.lang, report.map(|r| r.files.len())).into(),
            generations: report.map(|r| project_generations_in(self.lang, &r.key).into()),
            left_out: report
                .and_then(|r| left_out_text_in(self.lang, &r.left_out))
                .map(Into::into),
            freshness: snapshot.freshness,
            phase: snapshot.phase.clone(),
            message_icon: message.as_ref().map(|(kind, _)| message_style(*kind).0),
            message: message.map(|(_, text)| text),
            files: self.project.files.clone(),
            over: report.filter(|r| r.left > 0).map(|r| (r.limit, r.left)),
            rows_built: Some(painted.constructed),
            painted: painted.rows,
            hidden: self.frame.filter.is_on().then_some(self.project.hidden),
        }
    }

    /// The project section's line above its tree: why a finding could not be reached, `찾는 중`
    /// while a check runs, or the refusal of the last request.
    fn project_message(&self) -> Option<(MessageKind, SharedString)> {
        if let Some(notice) = &self.project.notice {
            let text = notice.text(model_language(self.lang)).to_owned();
            return Some((MessageKind::Refusal, text.into()));
        }
        match &self.project.snapshot.phase {
            ProjectCheckPhase::Running => Some((
                MessageKind::Searching,
                self.lang.label("Searching", "찾는 중").into(),
            )),
            ProjectCheckPhase::Refused(refusal) => Some((
                MessageKind::Refusal,
                project_refusal_text_in(self.lang, refusal).into(),
            )),
            ProjectCheckPhase::Idle => None,
        }
    }

    /// Checks every test file of the project (package FX-PRJ): what the header's button and the
    /// palette command `문제: 프로젝트 검사` do. The panel shows the project scope with the check's
    /// state; a refusal is also the answer.
    pub fn check_project(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), ProjectCheckRefusal> {
        self.set_scope(ProblemsScope::Project, window, cx);
        self.project.notice = None;
        cx.notify();
        self.project.check.update(cx, |check, cx| check.check(cx))
    }

    /// Goes to the `row`th finding of the `file`th file of the project section: the file opens
    /// when it is not open, and its line in the text checked is found in the text the editor
    /// holds (`Navigator::request_line`). Why that line could not be reached is the section's
    /// line.
    pub fn go_to_project(
        &mut self,
        file: usize,
        row: usize,
        cx: &mut Context<Self>,
    ) -> Result<(), ProblemsError> {
        let missing = ProblemsError::unavailable;
        let record = self
            .project
            .rows
            .files
            .get(file)
            .ok_or_else(|| missing("File could not be found", "파일을 찾을 수 없음"))?;
        let finding = record
            .rows
            .get(row)
            .ok_or_else(|| missing("Finding could not be found", "발견을 찾을 수 없음"))?;
        let text = self
            .project
            .rows
            .text(file)
            .ok_or_else(|| missing("File could not be found", "파일을 찾을 수 없음"))?;
        let path = record.path.clone();
        let line = finding.line;
        let number = self.services.navigator.update(cx, |navigator, cx| {
            navigator.request_line(path, text, line, cx)
        });
        self.project.request = Some(number);
        self.project.notice = None;
        cx.notify();
        Ok(())
    }

    fn project_event(
        &mut self,
        _: &Entity<ProjectCheck>,
        event: &ProjectCheckEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ProjectCheckEvent::Changed(snapshot) = event;
        let new_report = match (&snapshot.report, &self.project.snapshot.report) {
            (Some(new), Some(old)) => !Arc::ptr_eq(new, old),
            (None, None) => false,
            _ => true,
        };
        if new_report || snapshot.phase == ProjectCheckPhase::Running {
            self.project.notice = None;
        }
        self.project.snapshot = snapshot.clone();
        self.prepare_project(cx);
    }

    fn project_tree_event(
        &mut self,
        _: &Entity<Tree>,
        event: &TreeEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let TreeEvent::ToggleRequested { id, expand } = event
            && let Some(path) = self.project.rows.file_header(id)
        {
            if *expand {
                self.project.collapsed.remove(&path);
            } else {
                self.project.collapsed.insert(path);
            }
            self.prepare_project(cx);
            return;
        }
        if let TreeEvent::Activated { id } = event
            && self.project.rows.needs_dut_profile(id)
        {
            cx.emit(ProblemsEvent::PickDutProfile);
            return;
        }
        if let TreeEvent::Activated { id } = event
            && let Some((file, row)) = self.project.rows.finding(id)
            && let Err(e) = self.go_to_project(file, row, cx)
        {
            self.project.notice = Some(e.labels());
            cx.notify();
        }
    }

    /// The answer to the line request of a finding of the project section.
    fn line_event(
        &mut self,
        _: &Entity<Navigator>,
        event: &NavLineEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let NavLineEvent::Answered { number, result } = event else {
            return;
        };
        if self.project.request != Some(*number) {
            return;
        }
        self.project.request = None;
        if let Err(reason) = result {
            self.project.notice = Some(reason.clone());
            cx.notify();
        }
    }

    /// Makes the project section's rows from the check's state on the background executor.
    fn prepare_project(&mut self, cx: &mut Context<Self>) {
        self.project.generation += 1;
        let generation = self.project.generation;
        let lang = self.lang;
        let snapshot = self.project.snapshot.clone();
        let collapsed = self.project.collapsed.clone();
        let filter = self.frame.filter.clone();
        cx.notify();
        let task = cx
            .background_spawn(async move { ProjectRows::new(&snapshot, lang, collapsed, &filter) });
        cx.spawn(async move |view, cx| {
            let prepared = task.await;
            view.update(cx, |view, cx| {
                if view.project.generation != generation {
                    cx.background_spawn(async move { drop(prepared) }).detach();
                    return;
                }
                let reported = view.project.snapshot.report.is_some();
                let rows = match prepared {
                    Ok(rows) => rows,
                    Err(reason) => {
                        view.project.notice = Some(reason.labels());
                        ProjectRows::default()
                    }
                };
                let rows = Rc::new(rows);
                view.project.hidden = rows.hidden;
                view.project.files = reported.then(|| rows.files.clone());
                view.project.tree.update(cx, |tree, cx| {
                    tree.set_empty_label(
                        view.lang
                            .label(PROJECT_NO_TEST_FILES.0, PROJECT_NO_TEST_FILES.1),
                        cx,
                    );
                    tree.set_source(rows.clone(), cx);
                });
                let old = std::mem::replace(&mut view.project.rows, rows);
                let retired = Rc::try_unwrap(old).ok();
                cx.background_spawn(async move { drop(retired) }).detach();
                cx.notify();
            })
            .ok();
        })
        .detach();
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
            return Err(ProblemsError::unavailable(
                "Analysis belongs to another document",
                "이 문서의 분석이 아님",
            ));
        }
        let snapshot = self
            .services
            .documents
            .read(cx)
            .snapshot(document)
            .ok_or_else(|| ProblemsError::unavailable("Document closed", "문서가 닫힘"))?;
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
        self.prepare_rows(false, cx)
    }
    /// Makes the open documents' rows again. With `relabel` (only the window's language
    /// changed), why a finding could not be reached stays the line above the rows (review I9).
    fn prepare_rows(&mut self, relabel: bool, cx: &mut Context<Self>) {
        self.generation += 1;
        let generation = self.generation;
        let lang = self.lang;
        let kept = relabel && matches!(self.message, Some(Message::Unreached(_)));
        // The rows shown stay until the new ones are made: the panel does not blink to one line
        // at each keystroke, and `낡음` says what they are (FR-UXA-49).
        let had_files = self.frame.files.is_some();
        if !kept {
            let stale = had_files || self.message == Some(Message::Stale);
            self.set_message(if stale {
                Message::Stale
            } else {
                Message::Searching
            });
        }
        cx.notify();
        let inputs = self.inputs.clone();
        let root = self.services.analysis.read(cx).project_root(cx);
        let collapsed = self.collapsed.clone();
        let filter = self.frame.filter.clone();
        let task =
            cx.background_spawn(async move { Rows::new(&inputs, lang, root, collapsed, &filter) });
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
                        view.hidden = rows.hidden;
                        view.rows = rows;
                        let retired = Rc::try_unwrap(old_rows).ok();
                        cx.background_spawn(async move { drop((old_files, retired)) })
                            .detach();
                        if !kept {
                            view.message = None;
                        }
                    }
                    Err(reason) => {
                        view.set_message(Message::Refusal(reason.labels()));
                        view.frame.files = None;
                        view.hidden = 0;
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
                    self.set_message(Message::Stale);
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
        if let TreeEvent::ToggleRequested { id, expand } = event
            && let Some(document) = self.rows.file_header(id)
        {
            if *expand {
                self.collapsed.remove(&document);
            } else {
                self.collapsed.insert(document);
            }
            self.prepare(cx);
            return;
        }
        if let TreeEvent::Activated { id } = event
            && self.rows.needs_dut_profile(id)
        {
            cx.emit(ProblemsEvent::PickDutProfile);
            return;
        }
        if let TreeEvent::Activated { id } = event
            && let Some((document, row)) = self.rows.finding(id)
            && let Err(e) = self.go_to(document, row, cx)
        {
            self.set_message(Message::Unreached(e.labels()));
            cx.notify();
        }
    }
    /// The context menu of the row `id` of the open documents' tree, or of the project's tree
    /// with `project` (package UXR-TEST, `ux.md` 2.1.3 [출발점]): a finding's `그 줄로 가기`, a
    /// layer's next action `DUT 프로필 고르기`. Each is the row's own activation (Enter); a row
    /// without one has no menu.
    pub fn row_menu(&self, id: &str, project: bool) -> Vec<hbs_ui::menu::MenuEntry> {
        let (dut, finding) = if project {
            (
                self.project.rows.needs_dut_profile(id),
                self.project.rows.finding(id).is_some(),
            )
        } else {
            (
                self.rows.needs_dut_profile(id),
                self.rows.finding(id).is_some(),
            )
        };
        let label = if dut {
            ("Choose DUT profile", "DUT 프로필 고르기")
        } else if finding {
            ("Go to line", "그 줄로 가기")
        } else {
            return Vec::new();
        };
        vec![hbs_ui::menu::MenuEntry::new(label.1).with_english(Some(label.0.into()))]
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
                ProblemsError::unavailable("File could not be found", "파일을 찾을 수 없음")
            })?;
        let finding = file.rows.get(row).ok_or_else(|| {
            ProblemsError::unavailable("Finding could not be found", "발견을 찾을 수 없음")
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
    /// The tree of the scope shown.
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.shown_tree().focus_handle(cx)
    }
}
struct ProblemsTools {
    panel: Entity<ProblemsView>,
    _updated: Subscription,
}
impl Render for ProblemsTools {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.panel.update(cx, |v, cx| v.toolbar(cx))
    }
}
impl ProblemsView {
    pub fn header_tools(&mut self, cx: &mut Context<Self>) -> gpui::AnyView {
        self.docked_tools = true;
        let panel = cx.entity();
        cx.notify();
        cx.new(|cx| ProblemsTools {
            _updated: cx.observe(&panel, |_, _, cx| cx.notify()),
            panel,
        })
        .into()
    }
    fn toolbar(&self, cx: &Context<Self>) -> gpui::Div {
        let style = self.appearance.read(cx).snapshot();
        let lang = style.language;
        let scope = self.frame.scope;
        let snapshot = &self.project.snapshot;
        let report = snapshot.report.as_ref();
        // The header says the scope shown (FX-PRJ judgment 3): `열린 문서`, or the project with
        // its number of files; each is a button that shows it, and the last asks for a check.
        let scope_button = |id: &'static str, label: String, shown: ProblemsScope, focus| {
            let this = cx.weak_entity();
            hbs_ui::Button::new(id, label, focus, self.appearance.clone())
                .kind(hbs_ui::ButtonKind::Segment)
                .selected(scope == shown)
                .on_activate(move |window, cx| {
                    let _ = this.update(cx, |view, cx| view.set_scope(shown, window, cx));
                })
        };
        let open_button = scope_button(
            "problems-open-documents",
            lang.label(OPEN_DOCUMENTS.0, OPEN_DOCUMENTS.1).to_owned(),
            ProblemsScope::OpenDocuments,
            &self.project.buttons[0],
        );
        let project_button = scope_button(
            "problems-project",
            project_header_in(lang, report.map(|r| r.files.len())),
            ProblemsScope::Project,
            &self.project.buttons[1],
        );
        let freshness = snapshot.freshness.and_then(|freshness| {
            let ((icon, tone), word) = match freshness {
                Freshness::Current => (
                    hbs_ui::DERIVED_STYLES.1,
                    hbs_schema::language::StatusWord::Current,
                ),
                Freshness::Stale => (
                    hbs_ui::DERIVED_STYLES.2,
                    hbs_schema::language::StatusWord::Stale,
                ),
            };
            hbs_ui::StatusLabel::new(
                word.label_with(lang.labels()),
                icon,
                tone,
                self.appearance.clone(),
            )
            .ok()
        });
        let this = cx.weak_entity();
        let check_button = hbs_ui::Button::new(
            "problems-check-project",
            lang.label(CHECK_PROJECT.0, CHECK_PROJECT.1),
            &self.project.buttons[2],
            self.appearance.clone(),
        )
        .on_activate(move |window, cx| {
            // A refusal is the section's line (`project_message`).
            let _ = this.update(cx, |view, cx| view.check_project(window, cx));
        });
        div()
            .flex()
            .items_center()
            .gap(px(style.metrics.space()))
            .child(
                style
                    .segment_group()
                    .child(open_button)
                    .child(project_button),
            )
            .when(scope == ProblemsScope::Project, |el| el.children(freshness))
            .child(check_button)
    }
}
impl ProblemsView {
    /// The filter's row (package UXR-FLOW): the text field, then one button per severity that
    /// shows or hides its findings; and while the filter is on, the line that says so with the
    /// number of findings it hides in the scope shown.
    fn filter_bar(&self, cx: &Context<Self>) -> gpui::Div {
        let style = self.appearance.read(cx).snapshot();
        let lang = style.language;
        let filter = &self.frame.filter;
        let mut severities = style.segment_group();
        for (index, focus) in self.severity_buttons.iter().enumerate() {
            let shown = filter.shows(index);
            let this = cx.weak_entity();
            severities = severities.child(
                hbs_ui::Button::new(
                    SharedString::from(format!("problems-severity-{index}")),
                    crate::labels::severity_name(index, lang),
                    focus,
                    self.appearance.clone(),
                )
                .kind(hbs_ui::ButtonKind::Segment)
                .selected(shown)
                .on_activate(move |_, cx| {
                    let _ = this.update(cx, |view, cx| view.set_severity_shown(index, !shown, cx));
                }),
            );
        }
        let hidden = match self.frame.scope {
            ProblemsScope::OpenDocuments => self.hidden,
            ProblemsScope::Project => self.project.hidden,
        };
        div()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .child(
                style.panel_inset().child(
                    div()
                        .flex()
                        .items_center()
                        .gap(style.metrics.gap(hbs_ui::metrics::Space::Gap))
                        .child(div().flex_1().min_w_0().child(self.filter_input.clone()))
                        .child(severities),
                ),
            )
            .when(filter.is_on(), |el| {
                el.child(
                    style
                        .status_line()
                        .debug_selector(|| "problems-filter-line".into())
                        .child(filter_line_in(lang, hidden)),
                )
            })
    }
}

impl Render for ProblemsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let lang = style.language;
        let scope = self.frame.scope;
        let filter_bar = self.filter_bar(cx);
        let status = |label: SharedString, kind: MessageKind| {
            let (icon, tone) = message_style(kind);
            hbs_ui::StatusLabel::new(label, icon, tone, self.appearance.clone()).ok()
        };
        let report = self.project.snapshot.report.as_ref();
        let body = match scope {
            // The open documents' live rows, as before the project check.
            ProblemsScope::OpenDocuments => div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .children(
                    self.message
                        .as_ref()
                        .and_then(|m| status(m.text(self.lang), m.kind())),
                )
                .when(self.frame.files.is_some(), |el| {
                    el.child(div().flex_1().min_h_0().child(self.tree.clone()))
                }),
            // The project check's report: the input generations it was made with, its state
            // line and its rows.
            ProblemsScope::Project => div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .children(
                    report.map(|r| hbs_ui::painted_text(project_generations_in(lang, &r.key))),
                )
                // What the check left out by declaration, and why (FX-UI3).
                .children(
                    report
                        .and_then(|r| left_out_text_in(lang, &r.left_out))
                        .map(hbs_ui::painted_text),
                )
                .children(
                    self.project_message()
                        .and_then(|(kind, label)| status(label, kind)),
                )
                .when(report.is_some(), |el| {
                    el.child(div().flex_1().min_h_0().child(self.project.tree.clone()))
                }),
        };
        focus_scope("problems", &self.shown_tree().focus_handle(cx), style)
            .size_full()
            .flex()
            .flex_col()
            .min_h_0()
            .when(!self.docked_tools, |el| {
                el.child(
                    div()
                        .flex_shrink_0()
                        .border_b_1()
                        .border_color(style.theme.color(hbs_ui::theme::Token::Border))
                        .child(self.toolbar(cx)),
                )
            })
            .child(filter_bar)
            .child(body)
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
