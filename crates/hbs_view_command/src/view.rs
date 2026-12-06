use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, SharedString,
    Subscription, Window, div, prelude::*,
};
use hbs_plan::{FieldLimit, WrittenArgument};
use hbs_schema::language::LocalizedText;
use hbs_schema::{Severity, Unit, Value, ValueType};
use hbs_text::{LineId, Patch};
use hbs_ui::{TextInput, UiAppearance, focus_handle, focus_scope};
pub use hbs_workspace::DerivedState;
use hbs_workspace::{
    Analysis, AnalysisEvent, AnalysisKey, DocumentAnalysis, DocumentEvent, DocumentId, Documents,
    FormAnswer, FormHelp, FormRequest, Freshness, Navigator, NavigatorEvent, Now, freshness,
};

#[derive(Clone)]
pub struct CommandServices {
    documents: Entity<Documents>,
    navigator: Entity<Navigator>,
    analysis: Entity<Analysis>,
}
impl CommandServices {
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
pub enum CommandTarget {
    NoSelection,
    NotACommand,
    Pending {
        document: DocumentId,
        line: LineId,
    },
    Command {
        document: DocumentId,
        line: LineId,
        resolved: bool,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldKind {
    Typed {
        value_type: ValueType,
        units: Arc<[Unit]>,
    },
    Raw,
    /// A duration of the engine on a keyword line (`within`, `wait`, `timeout`, the hold
    /// `for D`; package FX-AUTH, `hbs_view_command.md` 4.1): a quantity of time in one of `units`
    /// that is a whole number of nanoseconds and not below zero, the planner's rule.
    Duration {
        units: Arc<[Unit]>,
    },
    /// The title of a `test` or `step` line (FX-AUTH): the text to the end of the line, read
    /// back by the parser as that same title; not a value token.
    Title,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RangeNote {
    pub declared: Option<(Value, Value)>,
    pub limit: Option<FieldLimit>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldState {
    Set,
    NotSet,
    Refused(Arc<str>),
    Diagnosed { kind: Arc<str>, severity: Severity },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldRecord {
    pub name: Option<Arc<str>>,
    pub kind: FieldKind,
    pub range: Option<RangeNote>,
    pub required: bool,
    pub default: Option<Value>,
    pub written: Option<WrittenArgument>,
    pub text: Arc<str>,
    pub preview: Option<Arc<str>>,
    pub state: FieldState,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandFrame {
    pub target: CommandTarget,
    pub state: DerivedState,
    pub key: Option<AnalysisKey>,
    pub request: Option<FormRequest>,
    pub help: Option<Arc<FormHelp>>,
    pub fields: Arc<[FieldRecord]>,
    pub vendor_specific: bool,
    pub rows_built: usize,
    pub rows: Arc<[CommandRowFrame]>,
    pub layer: Option<SharedString>,
    pub message: Option<SharedString>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandRowFrame {
    pub label: SharedString,
    pub icon: Option<hbs_ui::icons::Icon>,
}
/// Why the view could not do something, with its reason in both languages (review I9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandError {
    Unavailable(LocalizedText),
}
/// What the view tells the assembly.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandEvent {
    /// `쓸 수 없음(이유)` in both languages (review I9): the notice follows the window's
    /// language.
    Notice(LocalizedText),
}
pub struct CommandView {
    pub(crate) services: CommandServices,
    pub(crate) appearance: Entity<UiAppearance>,
    pub(crate) language: hbs_ui::UiLanguage,
    pub(crate) focus: FocusHandle,
    pub(crate) list: Entity<hbs_ui::list::VirtualList>,
    pub(crate) frame: CommandFrame,
    pub(crate) rows: Arc<[crate::rows::Row]>,
    pages: crate::rows::Pages,
    pub(crate) editing: bool,
    form_focus: FocusHandle,
    pub(crate) painted: std::rc::Rc<std::cell::RefCell<HashMap<usize, CommandRowFrame>>>,
    pub(crate) mounted: HashMap<usize, crate::interaction::Mounted>,
    pub(crate) cleanup_scheduled: bool,
    pub(crate) tab_index: isize,
    pub(crate) analysis: Option<Arc<DocumentAnalysis>>,
    pub(crate) answer: Option<Arc<FormAnswer>>,
    pub(crate) now: Option<Now>,
    pub(crate) expected: Option<(FormRequest, AnalysisKey, LineId)>,
    pub(crate) selected: Option<(DocumentId, LineId)>,
    pub(crate) generation: u64,
    pub(crate) busy: bool,
    pub(crate) pending: VecDeque<crate::interaction::Change>,
    pub(crate) patches: HashMap<usize, Arc<[Patch]>>,
    /// The last notice in both languages: the message line says it in the view's language
    /// until the state is said again (review I9).
    notice: Option<LocalizedText>,
    _subscriptions: Vec<Subscription>,
}
pub fn create_command(
    services: CommandServices,
    appearance: Entity<UiAppearance>,
    tab_index: isize,
    window: &mut Window,
    cx: &mut App,
) -> Entity<CommandView> {
    let lang = appearance.read(cx).snapshot().language;
    cx.new(|cx: &mut Context<CommandView>| {
        let weak = cx.entity().downgrade();
        let list = cx.new(|cx| {
            let mut list = hbs_ui::list::VirtualList::new(
                0,
                "",
                appearance.clone(),
                tab_index,
                move |index, style, window, cx| {
                    weak.update(cx, |view, cx| {
                        view.row(index + view.summary_prefix(), style, window, cx)
                    })
                    .unwrap_or_else(|_| div().into_any_element())
                },
                cx,
            );
            list.set_scrollbar(true, cx);
            list
        });
        let subscriptions = vec![
            cx.observe(&appearance, |view: &mut CommandView, appearance, cx| {
                let language = appearance.read(cx).snapshot().language;
                if view.language != language {
                    view.language = language;
                    // Only the language changed: a notice stays, in the new language (review I9).
                    view.say_state();
                    view.frame.layer = view.layer_line();
                    if view.answer.is_some() {
                        // A refused value's reason is made again in the new language (FR-UXA-10).
                        let refused: Vec<_> = view
                            .frame
                            .fields
                            .iter()
                            .enumerate()
                            .filter(|(_, field)| matches!(field.state, FieldState::Refused(_)))
                            .map(|(index, field)| {
                                crate::interaction::Change::Field(index, field.text.clone())
                            })
                            .collect();
                        view.pending.extend(refused);
                        view.pending.push_back(crate::interaction::Change::Findings);
                        view.start_change(cx);
                    }
                    cx.notify();
                }
            }),
            cx.subscribe_in(&services.navigator, window, CommandView::navigator_event),
            cx.subscribe_in(&services.analysis, window, CommandView::analysis_event),
            cx.subscribe_in(&services.documents, window, CommandView::document_event),
        ];
        let mut view = CommandView {
            services,
            language: lang,
            appearance,
            focus: focus_handle(tab_index, cx),
            list,
            frame: CommandFrame {
                target: CommandTarget::NoSelection,
                state: DerivedState::Searching,
                key: None,
                request: None,
                help: None,
                fields: Arc::from([]),
                vendor_specific: false,
                rows_built: 0,
                rows: Arc::from([]),
                layer: None,
                message: Some(
                    hbs_schema::language::StatusWord::NoSelection
                        .label_with(lang.labels())
                        .into(),
                ),
            },
            rows: Arc::from([]),
            pages: Default::default(),
            editing: false,
            form_focus: focus_handle(tab_index.saturating_add(isize::MAX / 2), cx),
            painted: Default::default(),
            mounted: HashMap::new(),
            cleanup_scheduled: false,
            tab_index,
            analysis: None,
            answer: None,
            now: None,
            expected: None,
            selected: None,
            generation: 0,
            busy: false,
            pending: VecDeque::new(),
            patches: HashMap::new(),
            notice: None,
            _subscriptions: subscriptions,
        };
        view.follow_selection(window, cx);
        view
    })
}
impl CommandView {
    pub(crate) fn summary_prefix(&self) -> usize {
        if !self.editing
            && matches!(
                self.rows.as_ref(),
                [crate::rows::Row::Heading(..), crate::rows::Row::Text(_), ..]
            )
        {
            2
        } else {
            0
        }
    }
    pub fn frame(&self, cx: &App) -> CommandFrame {
        let mut frame = self.frame.clone();
        let list = self.list.read(cx).frame();
        frame.rows_built = list.constructed;
        frame.message = self.message_line();
        let painted = self.painted.borrow();
        frame.rows = (0..self.summary_prefix())
            .chain(list.painted.iter().map(|(i, _)| i + self.summary_prefix()))
            .filter_map(|i| painted.get(&i).cloned())
            .collect();
        frame
    }
    /// Keyword or qualified command shown as the shell panel subtitle.
    pub fn header_subtitle(&self) -> Option<gpui::SharedString> {
        match self.pages.summary.first()? {
            crate::rows::Row::Heading(title, _, _) => Some(title.clone()),
            _ => None,
        }
    }
    pub fn services(&self) -> &CommandServices {
        &self.services
    }
    pub fn expect_form(
        &mut self,
        request: FormRequest,
        key: AnalysisKey,
        line: LineId,
        cx: &mut Context<Self>,
    ) -> Result<(), CommandError> {
        let lang = self.language;
        if self
            .services
            .documents
            .read(cx)
            .snapshot(key.document)
            .is_none_or(|snapshot| {
                snapshot.revision != key.revision || snapshot.text.line(line).is_none()
            })
        {
            return self.refuse(
                "current text analysis required",
                "현재 텍스트 분석이 필요함",
                cx,
            );
        }
        let same = self.targets(key.document, line);
        self.invalidate_keeping(same, cx);
        self.frame.target = CommandTarget::Pending {
            document: key.document,
            line,
        };
        self.expected = Some((request, key, line));
        self.frame.request = Some(request);
        self.frame.key = Some(key);
        self.frame.state = DerivedState::Searching;
        self.say(lang.label("Searching", "찾는 중").into());
        cx.notify();
        Ok(())
    }
    pub fn set_form(
        &mut self,
        answer: Arc<FormAnswer>,
        now: Now,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), CommandError> {
        let lang = self.language;
        if self.expected != Some((answer.request, answer.key, answer.line))
            || freshness(&answer.key, &now).contains(&Freshness::Stale)
            || self
                .services
                .documents
                .read(cx)
                .snapshot(answer.key.document)
                .is_none_or(|snapshot| snapshot.revision != answer.key.revision)
            || self
                .selected
                .is_some_and(|selected| selected != (answer.key.document, answer.line))
        {
            return Ok(());
        }
        let same = self.targets(answer.key.document, answer.line);
        self.invalidate_keeping(same, cx);
        self.now = Some(now);
        self.frame.state = DerivedState::Searching;
        self.say(lang.label("Searching", "찾는 중").into());
        self.frame.key = Some(answer.key);
        self.frame.request = Some(answer.request);
        if let Err(error) = &answer.value {
            self.frame.state = DerivedState::Unavailable(Arc::from(match error {
                hbs_plan::FormError::FileUnknown { file } => hbs_ui::ui_format!(
                    lang,
                    "File {file} is missing from the plan",
                    "계획에 파일 {file} 없음"
                ),
                hbs_plan::FormError::LineUnknown { .. } => lang
                    .label("Selected source line missing", "선택한 원문 줄이 없음")
                    .to_owned(),
                hbs_plan::FormError::SourceMismatch { .. } => lang
                    .label(
                        "Argument range does not match the source",
                        "분석한 인자 범위와 원문이 다름",
                    )
                    .to_owned(),
            }));
            self.say(
                self.frame
                    .state
                    .label_in(crate::model_language(lang))
                    .into(),
            );
            cx.notify();
            return Ok(());
        }
        let document = self
            .services
            .documents()
            .read(cx)
            .snapshot(answer.key.document);
        self.answer = Some(answer.clone());
        self.frame.help = answer.help.clone();
        let analysis = self
            .analysis
            .clone()
            .filter(|analysis| analysis.key == answer.key);
        let generation = self.generation;
        self.busy = true;
        let task = cx.background_spawn(async move {
            let (target, mut fields, vendor) = crate::rows::fields(&answer);
            crate::rows::diagnose(Arc::make_mut(&mut fields), analysis.as_deref());
            let rows = crate::rows::build(
                lang,
                &answer,
                &fields,
                analysis.as_deref(),
                document.as_deref(),
            );
            (target, fields, vendor, rows)
        });
        cx.spawn(async move |view, cx| {
            let (target, fields, vendor, rows) = task.await;
            view.update(cx, |view, cx| {
                if generation != view.generation {
                    cx.background_spawn(async move {
                        drop((fields, rows));
                    })
                    .detach();
                    return;
                }
                view.frame.target = target;
                view.frame.vendor_specific = vendor;
                view.replace_fields(fields, rows, cx);
                view.busy = false;
                view.refresh_state();
                view.start_change(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
        Ok(())
    }
    pub fn set_analysis(
        &mut self,
        analysis: Option<Arc<DocumentAnalysis>>,
        now: Option<Now>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), CommandError> {
        if let Some(analysis) = &analysis
            && (self
                .selected
                .is_some_and(|(document, _)| document != analysis.key.document)
                || self
                    .expected
                    .is_some_and(|(_, key, _)| key.document != analysis.key.document))
        {
            return Ok(());
        }
        let old = std::mem::replace(&mut self.analysis, analysis);
        cx.background_spawn(async move {
            drop(old);
        })
        .detach();
        self.now = now;
        self.frame.layer = self.layer_line();
        self.refresh_state();
        if self
            .answer
            .as_ref()
            .zip(self.analysis.as_ref())
            .is_some_and(|(answer, analysis)| answer.key == analysis.key)
        {
            self.pending.push_back(crate::interaction::Change::Findings);
            self.start_change(cx);
        }
        cx.notify();
        Ok(())
    }
    pub fn input(&self, index: usize) -> Option<Entity<TextInput>> {
        self.mounted
            .get(&index)
            .map(|mounted| mounted.input.clone())
    }
    /// The line of the DUT profile and bench layer of the analysis, in the view's language.
    fn layer_line(&self) -> Option<SharedString> {
        let lang = self.language;
        self.analysis.as_ref().and_then(|a| match &a.layers[2] {
            hbs_workspace::LayerState::Unavailable(reason)
                if !matches!(reason, hbs_workspace::LayerReason::NotThisKind)
                    && a.layers[..2]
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
        })
    }
    /// The message line says the state `text`; a notice goes.
    pub(crate) fn say(&mut self, text: SharedString) {
        self.frame.message = Some(text);
        self.notice = None;
    }
    /// The message line in the view's language: the last notice, else the state.
    fn message_line(&self) -> Option<SharedString> {
        match &self.notice {
            Some(notice) => Some(
                notice
                    .text(crate::model_language(self.language))
                    .to_owned()
                    .into(),
            ),
            None => self.frame.message.clone(),
        }
    }
    /// The state again, and the message line says it; a notice goes.
    pub(crate) fn refresh_state(&mut self) {
        self.notice = None;
        self.say_state();
    }
    /// The state again in the view's language; the message line says it unless a notice is
    /// there.
    fn say_state(&mut self) {
        let lang = self.language;
        self.frame.state = crate::state::state(lang, self.analysis.as_deref(), self.now.as_ref());
        if self
            .answer
            .as_ref()
            .zip(self.now.as_ref())
            .is_some_and(|(answer, now)| freshness(&answer.key, now).contains(&Freshness::Stale))
        {
            self.frame.state = DerivedState::Stale;
        }
        if matches!(self.frame.target, CommandTarget::Pending { .. })
            && matches!(
                self.frame.state,
                DerivedState::Current | DerivedState::Stale
            )
        {
            self.frame.state = DerivedState::Searching;
        }
        self.frame.message = Some(match self.frame.target {
            CommandTarget::NoSelection => hbs_schema::language::StatusWord::NoSelection
                .label_with(lang.labels())
                .into(),
            CommandTarget::NotACommand => hbs_schema::language::StatusWord::NotACommandLine
                .label_with(lang.labels())
                .into(),
            CommandTarget::Pending { .. } | CommandTarget::Command { .. } => self
                .frame
                .state
                .label_in(crate::model_language(lang))
                .into(),
        });
    }
    pub(crate) fn invalidate(&mut self, cx: &mut Context<Self>) {
        self.invalidate_keeping(false, cx);
    }
    /// Whether the panel shows or waits for the form of `line` of `document`.
    fn targets(&self, document: DocumentId, line: LineId) -> bool {
        matches!(
            self.frame.target,
            CommandTarget::Pending { document: d, line: l }
            | CommandTarget::Command { document: d, line: l, .. }
                if d == document && l == line
        )
    }
    /// Drops the form and its requests. With `keep_inputs` (a new form of the same line, as
    /// after an applied value) the field inputs, their focus and the rows on screen stay until
    /// the new rows replace them, so Tab goes on from the field it left (FR-UXA-9); a value a
    /// field holds that the new form does not is kept as a draft.
    pub(crate) fn invalidate_keeping(&mut self, keep_inputs: bool, cx: &mut Context<Self>) {
        self.generation += 1;
        self.busy = false;
        self.pending.clear();
        self.patches.clear();
        if !keep_inputs {
            self.editing = false;
            self.pages = Default::default();
            self.mounted.clear();
        }
        self.frame.vendor_specific = false;
        let rows = if keep_inputs {
            self.rows.clone()
        } else {
            Arc::from([])
        };
        let old = (
            std::mem::replace(&mut self.frame.fields, Arc::from([])),
            std::mem::replace(&mut self.rows, rows),
            self.answer.take(),
            self.frame.help.take(),
        );
        cx.background_spawn(async move {
            drop(old);
        })
        .detach();
        if !keep_inputs {
            self.list.update(cx, |list, cx| {
                list.clear_selection(cx);
                list.set_count(0, cx);
            });
        }
    }
    pub(crate) fn replace_fields(
        &mut self,
        fields: Arc<[FieldRecord]>,
        pages: crate::rows::Pages,
        cx: &mut Context<Self>,
    ) {
        let rows = if self.editing {
            pages.editor.clone()
        } else {
            pages.summary.clone()
        };
        self.pages = pages;
        let old = (
            std::mem::replace(&mut self.frame.fields, fields),
            std::mem::replace(&mut self.rows, rows),
        );
        self.list.update(cx, |list, cx| {
            list.set_count(self.rows.len() - self.summary_prefix(), cx)
        });
        cx.background_spawn(async move {
            drop(old);
        })
        .detach();
    }
    /// Refuses with a reason of the kit's words, `english` and `korean`.
    pub(crate) fn refuse<T>(
        &mut self,
        english: &str,
        korean: &str,
        cx: &mut Context<Self>,
    ) -> Result<T, CommandError> {
        self.refuse_with(
            LocalizedText {
                english: english.to_owned(),
                korean: korean.to_owned(),
            },
            cx,
        )
    }
    /// Refuses with `reason`: the notice says it.
    pub(crate) fn refuse_with<T>(
        &mut self,
        reason: LocalizedText,
        cx: &mut Context<Self>,
    ) -> Result<T, CommandError> {
        let error = CommandError::Unavailable(reason);
        self.notice(error.clone(), cx);
        Err(error)
    }
    /// `쓸 수 없음(이유)` of `error` in both languages: the message line until the state is
    /// said again, and the assembly's notice.
    pub(crate) fn notice(&mut self, error: CommandError, cx: &mut Context<Self>) {
        let CommandError::Unavailable(reason) = error;
        let message = LocalizedText::render(|language| {
            hbs_schema::language::unavailable(language, reason.text(language))
        });
        self.notice = Some(message.clone());
        cx.emit(CommandEvent::Notice(message));
        cx.notify();
    }
    fn follow_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let selection = self.services.navigator.read(cx).selection();
        let selected = selection
            .as_ref()
            .map(|selection| (selection.document, selection.line));
        if selected == self.selected {
            return;
        }
        self.selected = selected;
        self.expected = None;
        self.invalidate(cx);
        self.analysis = None;
        self.frame.layer = None;
        self.now = None;
        self.frame.key = None;
        self.frame.request = None;
        self.frame.target = selected.map_or(CommandTarget::NoSelection, |(document, line)| {
            CommandTarget::Pending { document, line }
        });
        self.refresh_state();
        self.request_current(window, cx);
        cx.notify();
    }
    fn request_current(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let lang = self.language;
        let Some((document, line)) = self.selected else {
            return;
        };
        let analysis = self.services.analysis.read(cx).snapshot(document);
        let now = self.services.analysis.read(cx).now(document);
        let Some(key) = analysis.as_ref().map(|analysis| analysis.key) else {
            return;
        };
        let _ = self.set_analysis(analysis, now, window, cx);
        if now.is_none_or(|now| freshness(&key, &now).contains(&Freshness::Stale))
            || self.expected.is_some_and(|(_, expected, expected_line)| {
                expected == key && expected_line == line
            })
        {
            return;
        }
        match self.services.analysis.update(cx, |analysis, cx| {
            analysis.form(document, key.revision, line, cx)
        }) {
            Ok(request) => {
                let _ = self.expect_form(request, key, line, cx);
            }
            Err(error) => {
                self.invalidate(cx);
                self.expected = None;
                self.frame.request = None;
                self.frame.state = match error {
                    hbs_workspace::AnalysisError::AnalysisPending => DerivedState::Searching,
                    hbs_workspace::AnalysisError::Unavailable(reason) => {
                        DerivedState::Unavailable(Arc::from(hbs_workspace::layer_reason_text_in(
                            &reason,
                            crate::model_language(lang),
                        )))
                    }
                    hbs_workspace::AnalysisError::UnknownDocument => DerivedState::Unavailable(
                        Arc::from(lang.label("Document closed", "문서가 닫힘")),
                    ),
                    hbs_workspace::AnalysisError::StaleBase { .. } => DerivedState::Stale,
                    other => DerivedState::Unavailable(Arc::from(hbs_ui::ui_format!(
                        lang,
                        "Value unknown to this version {other:?}",
                        "이 버전이 모르는 값 {other:?}"
                    ))),
                };
                self.say(
                    self.frame
                        .state
                        .label_in(crate::model_language(lang))
                        .into(),
                );
                cx.notify();
            }
        }
    }
    fn navigator_event(
        &mut self,
        _: &Entity<Navigator>,
        _: &NavigatorEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.follow_selection(window, cx);
    }
    fn analysis_event(
        &mut self,
        _: &Entity<Analysis>,
        event: &AnalysisEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            AnalysisEvent::Form(answer) => {
                if let Some(now) = self.services.analysis.read(cx).now(answer.key.document) {
                    let _ = self.set_form(answer.clone(), now, window, cx);
                }
            }
            AnalysisEvent::Updated { id, analysis }
                if self.selected.is_some_and(|selected| selected.0 == *id) =>
            {
                let now = self.services.analysis.read(cx).now(*id);
                let _ = self.set_analysis(Some(analysis.clone()), now, window, cx);
                self.request_current(window, cx);
            }
            AnalysisEvent::Stale { id }
                if self.selected.is_some_and(|selected| selected.0 == *id) =>
            {
                self.now = self.services.analysis.read(cx).now(*id);
                self.refresh_state();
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
        let lang = self.language;
        match event {
            DocumentEvent::Changed { id, snapshot }
                if self.frame.key.is_some_and(|key| key.document == *id) =>
            {
                if let Some(now) = &mut self.now {
                    now.revision = snapshot.revision;
                }
                self.patches.clear();
                self.frame.state = DerivedState::Stale;
                self.say(
                    hbs_schema::language::StatusWord::Stale
                        .label_with(lang.labels())
                        .into(),
                );
                cx.notify();
            }
            DocumentEvent::Closed { id }
                if self.frame.key.is_some_and(|key| key.document == *id)
                    || self.selected.is_some_and(|selected| selected.0 == *id) =>
            {
                self.selected = None;
                self.expected = None;
                self.analysis = None;
                self.frame.layer = None;
                self.now = None;
                self.invalidate(cx);
                self.frame.target = CommandTarget::NoSelection;
                self.frame.key = None;
                self.frame.request = None;
                self.frame.vendor_specific = false;
                self.frame.state = DerivedState::Unavailable(Arc::from(
                    lang.label("Document closed", "문서가 닫힘"),
                ));
                self.say(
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
impl EventEmitter<CommandEvent> for CommandView {}
impl Focusable for CommandView {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.list.focus_handle(cx)
    }
}
impl Render for CommandView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.language;
        let (label, icon, tone) = match &self.frame.target {
            CommandTarget::NoSelection if self.frame.state == DerivedState::Searching => (
                hbs_schema::language::StatusWord::NoSelection
                    .label_with(lang.labels())
                    .to_owned(),
                hbs_ui::icons::Icon::Info,
                hbs_ui::StatusTone::Hint,
            ),
            CommandTarget::NotACommand if self.frame.state == DerivedState::Current => (
                hbs_schema::language::StatusWord::NotACommandLine
                    .label_with(lang.labels())
                    .to_owned(),
                hbs_ui::icons::Icon::Info,
                hbs_ui::StatusTone::Hint,
            ),
            _ => {
                let (icon, tone) = self.frame.state.style(hbs_ui::DERIVED_STYLES);
                (
                    self.frame.state.label_in(crate::model_language(lang)),
                    icon,
                    tone,
                )
            }
        };
        let current_command = matches!(self.frame.target, CommandTarget::Command { .. })
            && self.frame.state == DerivedState::Current;
        let badge = (!current_command)
            .then(|| {
                hbs_ui::StatusLabel::new(label.clone(), icon, tone, self.appearance.clone()).ok()
            })
            .flatten();
        let notice = self
            .message_line()
            .filter(|m| m.as_ref() != label)
            .and_then(|s| {
                hbs_ui::StatusLabel::new(
                    s,
                    hbs_ui::icons::Icon::Warning,
                    hbs_ui::StatusTone::Warning,
                    self.appearance.clone(),
                )
                .ok()
            });
        let layer = self.frame.layer.clone().and_then(|s| {
            hbs_ui::StatusLabel::new(
                s,
                hbs_ui::icons::Icon::Warning,
                hbs_ui::StatusTone::Warning,
                self.appearance.clone(),
            )
            .ok()
        });
        let metrics = self.appearance.read(cx).snapshot().metrics;
        // The mock's Command panel (`.help { padding: 12px 14px }`, package FU3-UI).
        focus_scope("command", &self.focus, self.appearance.read(cx).snapshot())
            .debug_selector(|| "command-panel".into())
            .size_full()
            .flex()
            .flex_col()
            .min_h_0()
            .px(metrics.start_line())
            .py(metrics.gap(hbs_ui::metrics::Space::Inset))
            .children(badge)
            .children(notice)
            .children(layer)
            .when(self.summary_prefix() == 2, |d| {
                let style = self.appearance.read(cx).snapshot();
                let heading = self.row(0, style, window, cx);
                let Some(crate::rows::Row::Text(help)) = self.rows.get(1) else {
                    return d;
                };
                self.painted.borrow_mut().insert(
                    1,
                    crate::CommandRowFrame {
                        label: help.clone(),
                        icon: None,
                    },
                );
                d.child(
                    div()
                        .w_full()
                        .h(gpui::px(style.metrics.row_height()))
                        .child(heading),
                )
                .child(
                    div()
                        .w_full()
                        .py(gpui::px(style.metrics.space()))
                        .whitespace_normal()
                        .child(help.clone()),
                )
            })
            .child(
                div()
                    .self_stretch()
                    .mx(-metrics.start_line())
                    .h(gpui::px(
                        2. * metrics.line()
                            + self.appearance.read(cx).snapshot().metrics.row_height()
                                * (self.rows.len() - self.summary_prefix()) as f32,
                    ))
                    .mb(metrics.gap(hbs_ui::metrics::Space::Gap))
                    .min_h_0()
                    .child(self.list.clone()),
            )
            .items_start()
            .when(!self.frame.fields.is_empty(), |d| {
                let view = cx.weak_entity();
                d.child(
                    hbs_ui::Button::new(
                        "command-form-toggle",
                        if self.editing {
                            lang.label("Close argument form", "인자 폼 닫기")
                        } else {
                            lang.label("Open argument form", "인자 폼 열기")
                        },
                        &self.form_focus,
                        self.appearance.clone(),
                    )
                    .on_activate(move |window, cx| {
                        let _ = view.update(cx, |v, cx| {
                            v.editing = !v.editing;
                            v.rows = if v.editing {
                                v.pages.editor.clone()
                            } else {
                                v.pages.summary.clone()
                            };
                            v.list.update(cx, |l, cx| {
                                l.clear_selection(cx);
                                l.set_count(v.rows.len() - v.summary_prefix(), cx);
                            });
                            v.mounted.clear();
                            window.focus(&v.list.focus_handle(cx), cx);
                            cx.notify();
                        });
                    }),
                )
            })
    }
}
