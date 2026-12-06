//! AI operations of the open conversation (contract 59, `hbs_assist.md` 「AI 조작」, ADR 0045):
//! the conversation's operation channel, one card per operation the agent asks for, the
//! person's answer on a card, setting 11 and the conversation's allowed kinds.
//!
//! The model judges the approval and the turn; it performs nothing. An approved operation is
//! an [`OperateEvent::Perform`] for the assembly, which runs it on the person's path and gives
//! the outcome back with [`crate::Assist::finish_operation`]. The model reaches no engine
//! (contract 42 as before).
//!
//! The channel (`hbs_control_mcp::host::Channel`) is made by the peer when it opens the
//! conversation with the operation server ([`crate::peer::Peer::start_with_control`]) and
//! reaches the model through a [`Link`] ([`crate::Assist::attach_operations`]). A background
//! task drives it: it hands its events to the model and the model's answers to a thread of the
//! channel that writes them, so no answer is written on the foreground or holds an executor's
//! thread (an answer waits until the server reads the pipe). The conversation's close does not
//! wait for the server: the task ends an answer that waits (contract 59, 5 and 10).
//!
//! The public fields of the snapshot are the whole set (a view's test builds the snapshot by
//! hand).

mod cards;
pub(crate) mod link;
mod new_file;
#[cfg(test)]
mod tests;

use crate::HostMessage;
use gpui::SharedString;
/// The app's end of a conversation's channel, for a channel made outside the peer
/// ([`Link::ready`]: a test that plays the server's part on the pipe).
pub use hbs_control_mcp::host::Channel;
pub use hbs_control_mcp::host::ChannelEnd;
/// Who started a run, for the start an operation asks for (`RunChoices::started_by`, AIC-P
/// round 2, P2): the types `hbs_wire::control` re-exports.
pub use hbs_wire::control::{AgentApproval, AgentName, StartedBy};
pub use hbs_wire::operate::{Approval, Grade, Operation, Outcome, Refusal, Words};
/// The facts of a performed operation and their typed inputs, for the assembly that builds the
/// answer of an operation it performed (AIC-P round 2, P1; the assembly's layer does not reach
/// `hbs_wire`). The codec's own error is `FactsError` here: `OperateError` is this module's.
pub use hbs_wire::operate::{
    Arming, Basis, BenchFact, BenchState, BenchesFacts, Choice, DeviceFact, DiagnosticFact,
    DiagnosticScope, DiagnosticsFacts, DocumentState, EndState, Fact, Facts, Frame, Freshness,
    Halt, OperateError as FactsError, PackFact, PackPlace, PacksFacts, PersonLineKind,
    PersonQuestion, PlanFacts, PreflightProblem, ProfileFact, ProfilesFacts, RecordEntry,
    RecordFacts, RecordTest, RecordsFacts, RunFacts, RunSelection, RunStarted, SafeVia, Severity,
    StateFacts, TestEntry, TestFile, TestFileTests, TestListPage, TestsFacts, Text, TimeLeft,
    Unreadable, VerdictCount, Word, performed,
};
/// The argument types of [`Operation`] and the operation table, for the conversation view that
/// draws a card's title and arguments and for the tests that build operations (AIC-V fix round
/// 1; the view's layer does not reach `hbs_wire`).
pub use hbs_wire::operate::{
    BenchStart, DebugAction, LookSetting, OPERATIONS, OperationSpec, RecordFormat, RunTargetChoice,
    SettingInput, SimulationStart, spec_named,
};
pub(crate) use link::{Command, Delivery};
pub use link::{Link, channel_end_in};
use std::sync::Arc;

/// One operation's card (4.1): its number in the conversation (from 1), the turn it came in,
/// the operation and its state.
#[derive(Clone, Debug)]
pub struct OperationCard {
    pub number: u64,
    pub turn: u64,
    pub operation: Arc<Operation>,
    pub state: CardState,
    /// A screen clause when a standalone protocol refusal uses different grammar.
    pub unavailable_clause: Option<Words>,
}

/// Where a card is (4.1, 4.3, 5): one word of `ux.md` 3's "AI 조작" axis per state. The
/// approval a performing or waiting card carries is the second axis ("AI 조작 승인") and is
/// shown after the state (`수행 중 · 허용됨`); `Approval::None` shows no approval word.
#[derive(Clone, Debug)]
pub enum CardState {
    /// `가용성 확인 중`: the assembly checks the operation's availability
    /// (`OperateEvent::Check`).
    Checking,
    /// `허용 기다림`: a change, run or bench operation waits for the person.
    AwaitingApproval,
    /// `수행 중`, with the approval it was performed with.
    Performing(Approval),
    /// `무장 확인 기다림`: the arming dialog of an unarmed bench waits for the person (4.3).
    AwaitingArming(Approval),
    /// `벤치 실행 확인 기다림`: the person's confirmation of this bench run on an armed bench
    /// waits (4.3). No approval and no setting skips it.
    AwaitingBenchRun(Approval),
    /// `실행 전 확인 기다림`: the confirmation of accepted review lines waits (4.3).
    AwaitingPreRun(Approval),
    /// `마법사 기다림`: the new project wizard the operation opened waits for the person to
    /// create the project or close the wizard (3.2).
    AwaitingWizard(Approval),
    /// The outcome the app answered: `수행함`, `수행하지 못함(이유)`, `쓸 수 없음(이유)`,
    /// `거부됨(이유)` or `철회됨`.
    Ended(Arc<Outcome>),
}

/// The person's answer on a card (4.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardAnswer {
    /// [허용]
    Allow,
    /// [이 대화에서 늘 허용]: this operation, for this conversation.
    AllowInConversation,
    /// [거부]
    Refuse,
}

/// A window the person answers while a card is performing (4.3, 3.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardWait {
    /// The arming dialog of an unarmed bench.
    Arming,
    /// The confirmation of one bench run on an armed bench.
    BenchRun,
    /// The confirmation of accepted review lines before the next run.
    PreRun,
    /// The new project wizard.
    Wizard,
}

/// A new file an operation proposes in the review (4.4: `import_test` writes no file). The
/// person accepts or rejects it there; accepting writes it as a new file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewFileProposal {
    /// The card of the operation that proposed it.
    pub card: u64,
    /// The project path of the new file, as the operation gave it.
    pub target: String,
    /// The file's text (the converted `.hbt`).
    pub text: Arc<hbs_text::TextDocument>,
    /// Where the bytes came from, as the operation gave it (the CSV's path).
    pub source: String,
}

/// The conversation's operation channel.
#[derive(Clone, Debug)]
pub enum ChannelState {
    /// No conversation, or it opened without the operation server.
    NotOpened,
    /// The pipe is made; the server has not greeted yet.
    AwaitingServer,
    /// The server greeted with the ticket's secret.
    Open { server_version: SharedString },
    /// The channel ended (`AI 조작 · 쓸 수 없음(이유)` while the conversation lasts).
    Ended(ChannelEnd),
    /// The channel could not be made (`AI 조작 · 쓸 수 없음(이유)`).
    Unavailable(HostMessage),
}

/// The operations of the conversation, an immutable snapshot (`Assist::operations`).
#[derive(Clone, Debug)]
pub struct OperateSnapshot {
    pub channel: ChannelState,
    /// The cards in their order. Kept with the conversation's rows' bound.
    pub cards: Arc<[OperationCard]>,
    /// The cards that bound dropped, oldest first (as `ConversationSnapshot::dropped_rows`).
    pub dropped: u64,
    /// Setting 11 as the assembly last gave it.
    pub without_approval: bool,
    /// The operations the person allowed for this conversation (tool names), in the order the
    /// person allowed them. The conversation shows them and the person revokes each (4.1).
    pub allowed: Arc<[&'static str]>,
}

impl OperateSnapshot {
    /// No conversation: no channel, no card, setting 11 off.
    pub fn closed() -> OperateSnapshot {
        OperateSnapshot {
            channel: ChannelState::NotOpened,
            cards: Arc::from([]),
            dropped: 0,
            without_approval: false,
            allowed: Arc::from([]),
        }
    }
}

/// What the model asks the assembly to do.
#[derive(Clone, Debug)]
pub enum OperateEvent {
    /// Check the new card's availability on the person's path: answer an unavailable one with
    /// `finish_operation(Unavailable)` (no approval is asked), an available one with
    /// `card_available`.
    Check {
        card: u64,
        operation: Arc<Operation>,
    },
    /// Perform the card's operation on the person's path, with this approval. Check the
    /// availability again right before (as the palette asks again before it runs).
    Perform {
        card: u64,
        operation: Arc<Operation>,
        approval: Approval,
    },
    /// The model ended a card the assembly was performing or waiting on (the turn was
    /// cancelled, the conversation closed): go no further with it. A window only that card
    /// opened (the bench run confirmation, the pre-run confirmation) closes; the arming dialog
    /// and the wizard stay the person's, and the operation's run does not start (4.3).
    Ended { card: u64 },
}

/// Why a card call was not taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OperateError {
    /// No card of that number in this conversation (a card the bound dropped is not known).
    UnknownCard(u64),
    /// The card is not in the state the call answers: an answer on a card that does not wait
    /// for approval, a wait or a resume of a card that does not perform or wait, an outcome the
    /// card does not wait for (another card's, another approval than the card's, a refusal or
    /// a withdrawal, which are the model's own).
    NotAwaiting(u64),
    /// The operation is not in the conversation's allowed list (`revoke_allowed`).
    NotAllowed(String),
    /// A new file's target that is no project path (`propose_new_file`, contract 59, 4.4: an
    /// absolute path, a drive, `\`, an empty, `.` or `..` name), as given.
    NotProjectPath(String),
    /// A new file's target that is no test file (`propose_new_file`: the proposal is a
    /// converted `.hbt`), as given.
    NotATestFile(String),
    /// The review already proposes a new file at that target (`propose_new_file`), as given.
    AlreadyProposed(String),
}

/// The model's state of the conversation's operations: the cards the snapshot shows and what it
/// does not (the request the open card answers, the link to the channel).
pub(crate) struct Operating {
    pub(crate) cards: Vec<OperationCard>,
    pub(crate) dropped: u64,
    /// The number of the last card made (cards count from 1).
    pub(crate) made: u64,
    /// The card that has not ended and the request it answers. There is at most one: a request
    /// that comes while a card is open is refused at once (`busy`, 5).
    pub(crate) open: Option<(u64, hbs_wire::operate::RequestId)>,
    pub(crate) allowed: Vec<&'static str>,
    pub(crate) without_approval: bool,
    pub(crate) channel: ChannelState,
    /// The answers and the close for the task that owns the channel; dropping it (after the
    /// conversation's last answer, `Command::Close`, when there is one) closes the channel
    /// without waiting for the server.
    pub(crate) link: Option<futures::channel::mpsc::UnboundedSender<Command>>,
    /// The channel the deliveries are taken from: one up for each channel attached.
    pub(crate) generation: u64,
    /// The new files the conversation's operations proposed, in the order they came
    /// (`ReviewSnapshot::new_files`).
    pub(crate) proposals: Vec<crate::NewFileRow>,
}

impl Operating {
    /// No conversation: no channel and no card; setting 11 as the assembly last gave it.
    pub(crate) fn new(without_approval: bool) -> Operating {
        Operating {
            cards: Vec::new(),
            dropped: 0,
            made: 0,
            open: None,
            allowed: Vec::new(),
            without_approval,
            channel: ChannelState::NotOpened,
            link: None,
            generation: 0,
            proposals: Vec::new(),
        }
    }

    /// The snapshot of this state.
    pub(crate) fn snapshot(&self) -> OperateSnapshot {
        OperateSnapshot {
            channel: self.channel.clone(),
            cards: self.cards.iter().cloned().collect(),
            dropped: self.dropped,
            without_approval: self.without_approval,
            allowed: self.allowed.iter().copied().collect(),
        }
    }
}
