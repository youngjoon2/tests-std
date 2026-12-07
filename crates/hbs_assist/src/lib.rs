//! Conversation and review state shared by the two panels (contract 42).
mod closed;
mod display;
mod review;
mod review_state;
pub use review_state::{
    DiffLine, DiffSide, EntryKey, NewFileRow, Remaining, ReviewFile, ReviewRow, ReviewSummary,
    RowChanges, refusal_message,
};
pub mod bench_attachment;
pub mod operate;
pub mod profile_attachment;
pub mod proposal;
pub mod step_attachment;
pub mod unopened;
pub use closed::{
    CLOSED_CONVERSATIONS_KEPT, ClosedCard, ClosedCardState, ClosedConversation,
    ClosedConversations, utc_text,
};
pub use review::Fragment;
mod session;
pub use display::{Caption, ConversationRow};
pub use hbs_schema::language::{Language, StatusWord, unavailable};
mod host_message;
use gpui::{Context, EventEmitter, SharedString};
pub use hbs_agent::launch_line::{
    Agent, CodexPaths, Inputs as AgentInputs, Line, Unavailable as LaunchUnavailable,
};
pub use hbs_agent::{AttachmentId, Proposal, acp};
pub use host_message::HostMessage;
pub use session::{Choice, PermissionCard, Turn};
use std::collections::VecDeque;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct LaunchPreview {
    line: Arc<Line>,
    pub agent_name: &'static str,
    pub executable: SharedString,
    pub arguments: Arc<[SharedString]>,
    pub options: Arc<[SharedString]>,
}
impl LaunchPreview {
    pub fn agent(&self) -> Agent {
        self.line.details.agent
    }
    pub fn matches_launch(&self, line: &Line) -> bool {
        self.line.executable == line.executable
            && self.line.args == line.args
            && self.line.environment == line.environment
            && self.line.details.agent == line.details.agent
    }
}
impl From<Line> for LaunchPreview {
    fn from(line: Line) -> Self {
        Self {
            agent_name: line.details.agent_name,
            executable: line.executable.display().to_string().into(),
            arguments: line
                .args
                .iter()
                .map(|arg| SharedString::from(arg.to_string_lossy().into_owned()))
                .collect(),
            options: line
                .isolation_options
                .iter()
                .cloned()
                .map(SharedString::from)
                .collect(),
            line: Arc::new(line),
        }
    }
}
/// An approval belongs to one showing of the pre-launch dialog.
#[derive(Clone, Debug)]
pub struct LaunchTicket(Arc<()>, &'static str);
#[derive(Clone, Debug)]
pub enum Phase {
    Closed,
    Confirm {
        ticket: LaunchTicket,
        preview: LaunchPreview,
    },
    Opening(Agent),
    Closing,
    Ready(Agent),
    Prompt(Agent),
    Cancelling(Agent),
    Unavailable(HostMessage),
}
#[derive(Clone, Debug)]
pub struct ConversationSnapshot {
    pub phase: Phase,
    pub rows: Arc<VecDeque<ConversationRow>>,
    pub permissions: Arc<Vec<PermissionCard>>,
    pub config: Option<Arc<[acp::ConfigOption]>>,
    pub dropped_rows: u64,
    retained_bytes: usize,
    message_turn: u64,
    pub usage: Option<SharedString>,
}
impl ConversationSnapshot {
    /// The number of requests begun in this conversation: after a request begins, its own
    /// number, counted from 1 (package FX-AI2: the turn whose copy the next request carries).
    /// A new conversation starts again from 0.
    pub fn turns(&self) -> u64 {
        self.message_turn
    }
}
/// Attribution from the confirmed launch and the request that supplied the proposal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ReviewOrigin {
    pub agent_name: &'static str,
    pub turn: u64,
}
#[derive(Clone, Debug, Default)]
pub struct ReviewSnapshot {
    /// Origin of the compared attachments; imported new files retain their own origins.
    pub origin: Option<ReviewOrigin>,
    pub bulk_available: bool,
    pub files: Arc<[ReviewFile]>,
    pub rows: Arc<[ReviewRow]>,
    /// The new files AI operations propose (contract 59, 4.4 (b)), after the rows in the
    /// review's order: the row index `rows.len() + j` is `new_files[j]`. The model keeps them
    /// across the turns' reviews; whatever review is published, the model's list is the one
    /// shown.
    pub new_files: Arc<[NewFileRow]>,
}
#[derive(Clone, Debug)]
pub enum AssistEvent {
    ConversationChanged,
    ReviewChanged,
    /// A new file of the operation card `card` was proposed: the assembly analyses it as it
    /// analyses a review (`Assist::assess_new_file`).
    NewFileProposed {
        card: u64,
    },
}

pub struct Assist {
    availability: [Option<HostMessage>; 3],
    session: Option<LaunchTicket>,
    turn: Option<Turn>,
    conversation: Arc<ConversationSnapshot>,
    review: Arc<ReviewSnapshot>,
    operate: Arc<operate::OperateSnapshot>,
    operating: operate::Operating,
    /// The agent and the start (seconds since 1970 UTC) of the conversation shown, from its
    /// confirmed launch until the next one: what its closed copy is named by (ADR 0072).
    started: Option<(&'static str, i64)>,
    /// The conversations closed in this run of the app (ADR 0072): memory only.
    closed: closed::Kept,
}
impl EventEmitter<AssistEvent> for Assist {}
impl EventEmitter<operate::OperateEvent> for Assist {}
impl Assist {
    pub fn new(_: &mut Context<Self>) -> Self {
        Self {
            availability: Default::default(),
            session: None,
            turn: None,
            conversation: Arc::new(ConversationSnapshot::closed()),
            review: Arc::default(),
            operate: Arc::new(operate::OperateSnapshot::closed()),
            operating: operate::Operating::new(false),
            started: None,
            closed: closed::Kept::default(),
        }
    }
    /// The conversations closed in this run of the app, newest first, and how many the bound
    /// dropped (ADR 0072, `CLOSED_CONVERSATIONS_KEPT`).
    pub fn closed_conversations(&self) -> ClosedConversations {
        self.closed.snapshot()
    }
    /// The conversation shown becomes a closed one when it drew anything: its rows and cards as
    /// drawn, with the agent and the start of its launch. Called when a new conversation is
    /// launched; the copy holds no value the panel did not draw.
    fn keep_closed(&mut self) {
        let Some((agent, started)) = self.started.take() else {
            return;
        };
        if self.conversation.rows.is_empty()
            && self.operate.cards.is_empty()
            && self.conversation.dropped_rows == 0
        {
            return;
        }
        self.closed.keep(ClosedConversation::new(
            agent,
            started,
            &self.conversation,
            &self.operate,
        ));
    }
    /// Contract 59: the conversation's operation channel and cards.
    pub fn operations(&self) -> Arc<operate::OperateSnapshot> {
        self.operate.clone()
    }
    pub fn set_agent_availability(
        &mut self,
        values: [Option<HostMessage>; 3],
        cx: &mut Context<Self>,
    ) {
        if self.availability != values {
            self.availability = values;
            cx.emit(AssistEvent::ConversationChanged);
            cx.notify();
        }
    }
    pub fn unavailable_agent(&self, agent: Agent) -> Option<&HostMessage> {
        self.availability[agent as usize].as_ref()
    }
    pub fn conversation(&self) -> Arc<ConversationSnapshot> {
        self.conversation.clone()
    }
    pub fn review(&self) -> Arc<ReviewSnapshot> {
        self.review.clone()
    }
    fn phase(&mut self, phase: Phase, cx: &mut Context<Self>) {
        Arc::make_mut(&mut self.conversation).phase = phase;
        cx.emit(AssistEvent::ConversationChanged);
        cx.notify();
    }
    pub fn ask_to_launch(&mut self, line: Line, cx: &mut Context<Self>) -> Option<LaunchTicket> {
        if !matches!(
            self.conversation.phase,
            Phase::Closed | Phase::Unavailable(_) | Phase::Confirm { .. }
        ) {
            return None;
        }
        let ticket = LaunchTicket(Arc::new(()), line.details.agent_name);
        self.phase(
            Phase::Confirm {
                ticket: ticket.clone(),
                preview: line.into(),
            },
            cx,
        );
        Some(ticket)
    }
    pub fn accept_launch(
        &mut self,
        ticket: &LaunchTicket,
        cx: &mut Context<Self>,
    ) -> Option<Arc<Line>> {
        let Phase::Confirm {
            ticket: shown,
            preview,
        } = &self.conversation.phase
        else {
            return None;
        };
        if !Arc::ptr_eq(&shown.0, &ticket.0) {
            return None;
        }
        let line = preview.line.clone();
        self.session = Some(ticket.clone());
        // The conversation shown before is closed: it is kept, read-only, for this run of the
        // app (ADR 0072).
        self.keep_closed();
        self.started = Some((line.details.agent_name, closed::now_utc()));
        // A new conversation: its cards, channel, allowed list and new files are its own
        // (contract 59).
        self.clear_operations(cx);
        self.set_review(ReviewSnapshot::default(), cx);
        self.conversation = Arc::new(ConversationSnapshot::closed());
        self.phase(Phase::Opening(line.details.agent), cx);
        Some(line)
    }
    pub fn dismiss_launch(&mut self, cx: &mut Context<Self>) {
        if matches!(self.conversation.phase, Phase::Confirm { .. }) {
            self.phase(Phase::Closed, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{AppContext, TestAppContext};

    pub(super) fn preview(agent: Agent) -> Line {
        use hbs_agent::launch_line::{CodexPaths, Inputs};
        let root = std::path::Path::new(r"C:\EXAMPLE");
        agent
            .resolve(Inputs::<()> {
                claude: Ok(root.join("claude-adapter.exe")),
                copilot: Ok(root.join("copilot.exe")),
                codex: Ok(CodexPaths {
                    node: root.join("node.exe"),
                    entry: root.join("codex-acp.js"),
                    cli: root.join("codex.exe"),
                }),
                local_app_data: Ok(root.join("local")),
            })
            .unwrap()
    }

    /// FX-UI2d (the third rule of the one-language device): a host row holds its words in both
    /// languages and a transport fault is the raw text under a caption of both. Catches the
    /// transport's English `Display` (`write: Write: … [excerpt: …]`) in the Korean words, and a
    /// row whose Korean is read without its English pair.
    #[gpui::test]
    fn a_host_row_and_a_transport_fault_read_in_each_language(cx: &mut TestAppContext) {
        let fault = acp::TransportError {
            kind: acp::TransportErrorKind::Write,
            operation: "write".into(),
            detail: "EXAMPLE pipe".into(),
            path: None,
            excerpt: b"partial".to_vec(),
        };
        let message = HostMessage::transport(
            Caption::new(
                "Control message delivery failed",
                "제어 메시지를 보내지 못함",
            ),
            &fault,
        );
        assert_eq!(
            message.text(Language::English),
            "Control message delivery failed · Engine raw text: write · EXAMPLE pipe · partial"
        );
        assert_eq!(
            message.text(Language::Korean),
            "제어 메시지를 보내지 못함 · 엔진 원문: write · EXAMPLE pipe · partial"
        );
        let assist = cx.new(Assist::new);
        assist.update(cx, |model, cx| {
            model.host_note(Caption::new("Transport error", "통신 오류"), message, cx);
            model.host_note(
                Caption::new("Agent", "에이전트"),
                HostMessage::render(|_| r"C:\EXAMPLE".into()),
                cx,
            );
            let rows = model.conversation().rows.clone();
            let fault = &rows[rows.len() - 2];
            assert_eq!(
                fault.body_in(Language::Korean).as_ref(),
                "제어 메시지를 보내지 못함 · 엔진 원문: write · EXAMPLE pipe · partial"
            );
            assert_eq!(
                fault.body_in(Language::English).as_ref(),
                "Control message delivery failed · Engine raw text: write · EXAMPLE pipe · partial"
            );
            assert_eq!(fault.body, fault.body_in(Language::English).clone());
            let same = &rows[rows.len() - 1];
            for lang in [Language::English, Language::Korean] {
                assert_eq!(same.body_in(lang).as_ref(), r"C:\EXAMPLE");
            }
        });
    }

    #[gpui::test]
    fn a_replaced_dismissed_or_consumed_launch_ticket_cannot_open_a_session(
        cx: &mut TestAppContext,
    ) {
        let assist = cx.new(Assist::new);
        assist.update(cx, |model, cx| {
            let first = model.ask_to_launch(preview(Agent::Claude), cx).unwrap();
            let second = model.ask_to_launch(preview(Agent::Copilot), cx).unwrap();
            assert!(model.accept_launch(&first, cx).is_none());
            model.dismiss_launch(cx);
            assert!(model.accept_launch(&second, cx).is_none());
            let third = model.ask_to_launch(preview(Agent::Codex), cx).unwrap();
            let before = model.conversation();
            let approved = model.accept_launch(&third, cx).unwrap();
            let Phase::Confirm {
                preview: display, ..
            } = &before.phase
            else {
                panic!("expected launch confirmation");
            };
            assert!(Arc::ptr_eq(&approved, &display.line));
            assert_eq!(approved.details.agent, Agent::Codex);
            assert!(matches!(before.phase, Phase::Confirm { .. }));
            assert!(matches!(
                model.conversation().phase,
                Phase::Opening(Agent::Codex)
            ));
            assert!(model.accept_launch(&third, cx).is_none());
            assert!(model.ask_to_launch(preview(Agent::Claude), cx).is_none());
        });
    }
}

pub mod peer;
