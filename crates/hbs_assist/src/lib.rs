//! Conversation and review state shared by the two panels (contract 42).
mod display;
mod review;
mod review_state;
pub use review_state::{
    DiffLine, DiffSide, ReviewFile, ReviewRow, ReviewSummary, RowChanges, refusal_message,
};
pub mod bench_attachment;
pub mod profile_attachment;
pub mod proposal;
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
pub struct LaunchTicket(Arc<()>);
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
#[derive(Clone, Debug, Default)]
pub struct ReviewSnapshot {
    pub bulk_available: bool,
    pub files: Arc<[ReviewFile]>,
    pub rows: Arc<[ReviewRow]>,
}
#[derive(Clone, Debug)]
pub enum AssistEvent {
    ConversationChanged,
    ReviewChanged,
}

pub struct Assist {
    availability: [Option<HostMessage>; 3],
    session: Option<LaunchTicket>,
    turn: Option<Turn>,
    conversation: Arc<ConversationSnapshot>,
    review: Arc<ReviewSnapshot>,
}
impl EventEmitter<AssistEvent> for Assist {}
impl Assist {
    pub fn new(_: &mut Context<Self>) -> Self {
        Self {
            availability: Default::default(),
            session: None,
            turn: None,
            conversation: Arc::new(ConversationSnapshot::closed()),
            review: Arc::default(),
        }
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
        let ticket = LaunchTicket(Arc::new(()));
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
        self.review = Arc::default();
        cx.emit(AssistEvent::ReviewChanged);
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
