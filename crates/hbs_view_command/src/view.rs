use std::fmt;
use std::sync::Arc;

use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, SharedString,
    Window, div, prelude::*,
};
use hbs_plan::{FieldLimit, WrittenArgument};
use hbs_schema::{Severity, Unit, Value, ValueType};
use hbs_text::LineId;
use hbs_ui::{TextInput, UiAppearance, focus_handle, focus_scope};
pub use hbs_workspace::DerivedState;
use hbs_workspace::{
    Analysis, AnalysisKey, DocumentAnalysis, DocumentId, Documents, FormAnswer, FormHelp,
    FormRequest, Navigator, Now,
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
    pub message: Option<SharedString>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandError {
    NotInThisStage,
    Unavailable(SharedString),
}
impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotInThisStage => f.write_str("쓸 수 없음(이 단계에 없음)"),
            Self::Unavailable(reason) => write!(f, "쓸 수 없음({reason})"),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandEvent {
    Notice(SharedString),
}
pub struct CommandView {
    services: CommandServices,
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    frame: CommandFrame,
}
pub fn create_command(
    services: CommandServices,
    appearance: Entity<UiAppearance>,
    tab_index: isize,
    _window: &mut Window,
    cx: &mut App,
) -> Entity<CommandView> {
    cx.new(|cx| CommandView {
        services,
        appearance,
        focus: focus_handle(tab_index, cx),
        frame: CommandFrame {
            target: CommandTarget::NoSelection,
            state: DerivedState::Searching,
            key: None,
            request: None,
            help: None,
            fields: Arc::from([]),
            vendor_specific: false,
            rows_built: 0,
            message: None,
        },
    })
}
impl CommandView {
    pub fn frame(&self, _cx: &App) -> CommandFrame {
        self.frame.clone()
    }
    pub fn services(&self) -> &CommandServices {
        &self.services
    }
    /// Register the request this selected line awaits. Replies must match it and its key.
    pub fn expect_form(
        &mut self,
        _request: FormRequest,
        _key: AnalysisKey,
        _line: LineId,
        _cx: &mut Context<Self>,
    ) -> Result<(), CommandError> {
        Err(CommandError::NotInThisStage)
    }
    pub fn set_form(
        &mut self,
        _answer: Arc<FormAnswer>,
        _now: Now,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), CommandError> {
        Err(CommandError::NotInThisStage)
    }
    pub fn set_analysis(
        &mut self,
        _analysis: Option<Arc<DocumentAnalysis>>,
        _now: Option<Now>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), CommandError> {
        Err(CommandError::NotInThisStage)
    }
    /// Preview only. No document edit is made until apply_field.
    pub fn set_field(
        &mut self,
        _index: usize,
        _text: &str,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), CommandError> {
        Err(CommandError::NotInThisStage)
    }
    pub fn apply_field(
        &mut self,
        _index: usize,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), CommandError> {
        Err(CommandError::NotInThisStage)
    }
    /// A visible field's kit input, for focus and native IME adapters. None if not mounted.
    pub fn input(&self, _index: usize) -> Option<Entity<TextInput>> {
        None
    }
}
impl EventEmitter<CommandEvent> for CommandView {}
impl Focusable for CommandView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus.clone()
    }
}
impl Render for CommandView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let message: SharedString = CommandError::NotInThisStage.to_string().into();
        self.frame.message = Some(message.clone());
        focus_scope("command", &self.focus, self.appearance.read(cx).snapshot())
            .size_full()
            .child(div().child(message))
    }
}
