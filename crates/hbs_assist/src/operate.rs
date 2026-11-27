//! AI operations of the open conversation (contract 59, `hbs_assist.md` 「AI 조작」, ADR 0045):
//! the conversation's operation channel, one card per operation the agent asks for, the
//! person's answer on a card, setting 11 and the conversation's allowed kinds.
//!
//! The model judges the approval and the turn; it performs nothing. An approved operation is
//! an [`OperateEvent::Perform`] for the assembly, which runs it on the person's path and gives
//! the outcome back with [`crate::Assist::finish_operation`]. The model reaches no engine
//! (contract 42 as before).
//!
//! Skeleton of the contract package AIC-C: the answers return `NotInThisStage`; package A of
//! the AIC-C plan writes them. The public fields of the snapshot are the whole set: package A
//! adds none (a view's test builds the snapshot by hand).

use crate::HostMessage;
use gpui::SharedString;
pub use hbs_control_mcp::host::ChannelEnd;
pub use hbs_wire::operate::{Approval, Grade, Operation, Outcome, Refusal, Words};
/// The argument types of [`Operation`] and the operation table, for the conversation view that
/// draws a card's title and arguments and for the tests that build operations (AIC-V fix round
/// 1; the view's layer does not reach `hbs_wire`).
pub use hbs_wire::operate::{
    BenchStart, DebugAction, LookSetting, OPERATIONS, OperationSpec, RecordFormat, RunTargetChoice,
    SettingInput, SimulationStart, spec_named,
};
use std::sync::Arc;

/// One operation's card (4.1): its number in the conversation (from 1), the turn it came in,
/// the operation and its state.
#[derive(Clone, Debug)]
pub struct OperationCard {
    pub number: u64,
    pub turn: u64,
    pub operation: Arc<Operation>,
    pub state: CardState,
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
    /// The file's bytes (the converted `.hbt`).
    pub bytes: Arc<str>,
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
    /// The operations of this contract are not written yet (package A).
    NotInThisStage,
    /// No card of that number in this conversation.
    UnknownCard(u64),
    /// The card is not in the state the call answers.
    NotAwaiting(u64),
    /// The operation is not in the conversation's allowed list (`revoke_allowed`).
    NotAllowed(String),
}
