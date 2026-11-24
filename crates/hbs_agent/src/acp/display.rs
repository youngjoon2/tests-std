//! Read-only presentation values. Decode on the caller's background event path.
use super::{Event, Invalid, UpdateKind};
use hbs_rpc::RawValue;
use hbs_wire::acp::names as acp_names;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct DisplayEvent {
    pub event: Arc<Event>,
    pub content: DisplayContent,
}
impl DisplayEvent {
    /// The original event is retained even when a known payload is malformed.
    pub fn decode(event: Arc<Event>) -> Self {
        let content = match event.as_ref() {
            Event::Update {
                kind: UpdateKind::Known(kind),
                message,
            } if kind == hbs_wire::acp::config::UPDATE => {
                super::wire::display(message).unwrap_or_else(DisplayContent::MalformedConfiguration)
            }
            Event::Update { message, .. } => {
                super::wire::display(message).unwrap_or_else(DisplayContent::Malformed)
            }
            Event::InvalidMessage { problem, .. } => DisplayContent::Malformed(problem.clone()),
            _ => DisplayContent::Event,
        };
        Self { event, content }
    }
}
#[derive(Clone, Debug)]
pub enum DisplayContent {
    MalformedConfiguration(Invalid),
    Configuration(Vec<super::ConfigOption>),
    Chunk(MessageChunk),
    ToolCall(ToolCall),
    Plan(Vec<PlanEntry>),
    Usage(Usage),
    Notice(Notice),
    /// Known but intentionally uninterpreted, or a future variant.
    Raw(UpdateKind),
    Malformed(Invalid),
    /// Non-update events keep their existing typed meaning.
    Event,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Speaker {
    User,
    Agent,
    Thought,
}
#[derive(Clone, Debug)]
pub struct MessageChunk {
    pub speaker: Speaker,
    pub message_id: Option<String>,
    pub content: ContentBlock,
}
#[derive(Clone, Debug)]
pub enum ContentBlock {
    Text(String),
    Other { kind: String, raw: Box<RawValue> },
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ToolKind {
    Read,
    Edit,
    Delete,
    Move,
    Search,
    Execute,
    Think,
    Fetch,
    SwitchMode,
    Other,
    Unknown(String),
}
impl ToolKind {
    pub(super) fn parse(v: &str) -> Self {
        match v {
            acp_names::READ => ToolKind::Read,
            acp_names::EDIT => ToolKind::Edit,
            acp_names::DELETE => ToolKind::Delete,
            acp_names::MOVE => ToolKind::Move,
            acp_names::SEARCH => ToolKind::Search,
            acp_names::EXECUTE => ToolKind::Execute,
            acp_names::THINK => ToolKind::Think,
            acp_names::FETCH => ToolKind::Fetch,
            acp_names::SWITCH_MODE => ToolKind::SwitchMode,
            acp_names::OTHER => ToolKind::Other,
            _ => ToolKind::Unknown(v.to_owned()),
        }
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ToolStatus {
    Pending,
    InProgress,
    Completed,
    Failed,
    Unknown(String),
}
#[derive(Clone, Debug)]
pub struct ToolCall {
    pub id: String,
    pub is_update: bool,
    pub title: Option<String>,
    pub kind: Option<ToolKind>,
    pub status: Option<ToolStatus>,
    pub content: Option<Vec<ToolContent>>,
    pub locations: Option<Vec<ToolLocation>>,
}
#[derive(Clone, Debug)]
pub enum ToolContent {
    Content(ContentBlock),
    Diff {
        path: String,
        old_text: OldText,
        new_text: String,
    },
    Terminal {
        id: String,
    },
    Unknown {
        kind: String,
        raw: Box<RawValue>,
    },
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OldText {
    NewFile,
    Text(String),
}
#[derive(Clone, Debug)]
pub struct ToolLocation {
    pub path: String,
    pub line: Option<u64>,
}
#[derive(Clone, Debug)]
pub struct PlanEntry {
    pub content: String,
    pub priority: String,
    pub status: String,
}
#[derive(Clone, Debug)]
pub struct Usage {
    pub used: u64,
    pub size: u64,
    pub cost: Option<Cost>,
}
#[derive(Clone, Debug)]
pub struct Cost {
    /// Exact JSON number, never rounded through floating point.
    pub amount: Box<RawValue>,
    pub currency: String,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Severity {
    Info,
    Warning,
    Error,
    Unknown(String),
}
#[derive(Clone, Debug)]
pub struct Notice {
    pub severity: Severity,
    pub title: String,
    pub description: Option<String>,
}
