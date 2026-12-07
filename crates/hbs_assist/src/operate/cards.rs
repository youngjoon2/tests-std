//! The cards of the conversation's operations (contract 59, 4 and 5; `hbs_assist.md`
//! 「AI 조작」): the order of a card, its approval, the turn and the conversation's end, the
//! agent's withdrawal and the answer on the channel. The assembly's part (the availability on
//! the person's path, the performing, the person's windows) comes in through `card_available`,
//! `card_waits`, `card_resumes` and `finish_operation`.

use super::{
    CardAnswer, CardState, CardWait, ChannelState, Command, Delivery, Link, OperateError,
    OperateEvent, OperationCard, Words, link,
};
use crate::{Assist, AssistEvent, Caption, HostMessage, LaunchTicket, Phase};
use futures::StreamExt;
use gpui::{AppContext, AsyncApp, Context, WeakEntity};
use hbs_control_mcp::host::{ChannelEnd, ChannelEvent};
use hbs_wire::operate::{Approval, Operation, Outcome, Refusal, RequestId};
use std::sync::Arc;

/// The cards a conversation keeps: the bound of its history rows (`ConversationSnapshot`). The
/// oldest ended card goes first and is counted in `dropped`; the open card stays.
const CARDS_MAX: usize = crate::display::MAX_ROWS;

/// Who ends a card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ending {
    /// The assembly's outcome (`finish_operation`).
    Assembly,
    /// The model's refusal or withdrawal, answered on the channel.
    Model,
    /// The model's refusal at the conversation's close: answered as the channel's last line,
    /// which goes with the close (`Command::Close`).
    Closing,
    /// The model's, when the channel has ended: there is no one to answer.
    Unanswered,
}

/// Whether the assembly holds a card in this state: it checks, performs or waits on it, so a
/// card the model ends there is an `OperateEvent::Ended` for it (4.3, 5).
fn held(state: &CardState) -> bool {
    matches!(
        state,
        CardState::Checking
            | CardState::Performing(_)
            | CardState::AwaitingArming(_)
            | CardState::AwaitingBenchRun(_)
            | CardState::AwaitingPreRun(_)
            | CardState::AwaitingWizard(_)
    )
}

/// The approval of a card that performs or waits for a person's window.
fn performing(state: &CardState) -> Option<Approval> {
    match state {
        CardState::Performing(approval) => Some(*approval),
        _ => waiting(state),
    }
}

/// The approval of a card that waits for a person's window (4.3).
fn waiting(state: &CardState) -> Option<Approval> {
    match state {
        CardState::AwaitingArming(approval)
        | CardState::AwaitingBenchRun(approval)
        | CardState::AwaitingPreRun(approval)
        | CardState::AwaitingWizard(approval) => Some(*approval),
        _ => None,
    }
}

impl Assist {
    /// Contract 59 (6.1, 6.3): takes the conversation's channel when the peer has made it. Its
    /// events reach the model in their order; the model's answers are written by the task that
    /// owns the channel, never on the foreground. A link of another session than the current
    /// one is dropped (its channel is closed).
    pub fn attach_operations(&mut self, ticket: &LaunchTicket, link: Link, cx: &mut Context<Self>) {
        if !self.owns_session(ticket) {
            return;
        }
        self.close_link();
        self.operating.generation += 1;
        let generation = self.operating.generation;
        cx.spawn(async move |this: WeakEntity<Assist>, cx: &mut AsyncApp| {
            let opened = link.opened().await;
            // A model that went takes no channel: dropping the channel closes it.
            let _ = this.update(cx, |m, cx| m.linked(generation, opened, cx));
        })
        .detach();
    }

    /// The link's answer for the channel `generation`.
    fn linked(
        &mut self,
        generation: u64,
        opened: Option<Result<hbs_control_mcp::host::Channel, HostMessage>>,
        cx: &mut Context<Self>,
    ) {
        let current = generation == self.operating.generation
            && matches!(
                self.conversation.phase,
                Phase::Opening(_) | Phase::Ready(_) | Phase::Prompt(_) | Phase::Cancelling(_)
            );
        match opened {
            Some(Ok(channel)) if current => {
                let (commands, orders) = futures::channel::mpsc::unbounded();
                let (deliveries, mut delivered) = futures::channel::mpsc::channel(link::DELIVERIES);
                cx.background_spawn(link::drive(channel, orders, deliveries))
                    .detach();
                self.operating.link = Some(commands);
                self.operating.channel = ChannelState::AwaitingServer;
                cx.spawn(async move |this: WeakEntity<Assist>, cx: &mut AsyncApp| {
                    while let Some(delivery) = delivered.next().await {
                        if this
                            .update(cx, |m, cx| m.delivered(generation, delivery, cx))
                            .is_err()
                        {
                            break;
                        }
                    }
                })
                .detach();
            }
            // Closed off the foreground: the close joins the channel's reader.
            Some(Ok(channel)) => {
                cx.background_spawn(async move {
                    // The conversation has gone; there is no one to tell of a failed close.
                    let _ = channel.close();
                })
                .detach();
                return;
            }
            Some(Err(reason)) if current => {
                self.operating.channel = ChannelState::Unavailable(reason);
            }
            Some(Err(_)) | None => return,
        }
        self.publish_operations(cx);
    }

    /// One delivery of the channel `generation`; those of an earlier channel are dropped.
    pub(crate) fn delivered(
        &mut self,
        generation: u64,
        delivery: Delivery,
        cx: &mut Context<Self>,
    ) {
        if generation != self.operating.generation {
            return;
        }
        match delivery {
            Delivery::Event(ChannelEvent::Connected { server_version }) => {
                self.operating.channel = ChannelState::Open {
                    server_version: server_version.into(),
                };
                self.publish_operations(cx);
            }
            Delivery::Event(ChannelEvent::Request { id, operation }) => {
                self.requested(id, operation, cx)
            }
            Delivery::Event(ChannelEvent::Withdrawn { id }) => self.withdrawn(&id, cx),
            Delivery::Event(ChannelEvent::Ended(end)) => {
                // The app's own close is told as it was; a failed close tells more.
                if !matches!(
                    (&self.operating.channel, &end),
                    (ChannelState::Ended(_), ChannelEnd::Closed)
                ) {
                    self.operating.channel = ChannelState::Ended(end);
                    self.publish_operations(cx);
                }
                self.channel_ended(cx);
            }
            Delivery::NotAnswered { card, error } => {
                self.host_note(
                    Caption::new("AI operation answer not sent", "AI 조작의 답을 보내지 못함"),
                    HostMessage::render(|lang| {
                        let cause = link::channel_error_in(lang, &error);
                        hbs_schema::human_format!(
                            lang,
                            "card {card} · {cause}",
                            "카드 {card} · {cause}"
                        )
                    }),
                    cx,
                );
            }
        }
    }

    /// A new card for the request `id` (5): refused at once outside a turn, in a cancelled
    /// turn and while another card is open; else checked by the assembly.
    fn requested(&mut self, id: RequestId, operation: Operation, cx: &mut Context<Self>) {
        let in_turn = self.turn.is_some()
            && matches!(
                self.conversation.phase,
                Phase::Prompt(_) | Phase::Cancelling(_)
            );
        let refusal = if !in_turn {
            Some(Refusal::NoTurn)
        } else if matches!(self.conversation.phase, Phase::Cancelling(_)) {
            Some(Refusal::TurnCancelled)
        } else if self.operating.open.is_some() {
            Some(Refusal::Busy)
        } else {
            None
        };
        self.operating.made += 1;
        let number = self.operating.made;
        let operation = Arc::new(operation);
        let state = match refusal {
            Some(by) => {
                let outcome = Outcome::Refused { card: number, by };
                self.send(Command::Reply {
                    card: number,
                    id,
                    outcome: outcome.clone(),
                });
                CardState::Ended(Arc::new(outcome))
            }
            None => {
                self.operating.open = Some((number, id));
                CardState::Checking
            }
        };
        self.operating.cards.push(OperationCard {
            number,
            turn: self.conversation.turns(),
            operation: operation.clone(),
            state,
            unavailable_clause: None,
        });
        self.bound_cards();
        self.publish_operations(cx);
        if refusal.is_none() {
            cx.emit(OperateEvent::Check {
                card: number,
                operation,
            });
        }
    }

    /// The agent withdrew the request `id` (5): a card that is checked or waits for approval is
    /// withdrawn and answered; one that performs or waits for a person's window goes on. A
    /// request already answered (or never made) is nothing (the server's two threads may send
    /// the withdrawal of a request the app has just answered, 6.4).
    fn withdrawn(&mut self, id: &RequestId, cx: &mut Context<Self>) {
        let Some((card, _)) = self.operating.open.as_ref().filter(|(_, open)| open == id) else {
            return;
        };
        let card = *card;
        let Some(index) = self.card_index(card) else {
            return;
        };
        if matches!(
            self.operating.cards[index].state,
            CardState::Checking | CardState::AwaitingApproval
        ) {
            self.end_card(index, Outcome::Withdrawn { card }, Ending::Model, cx);
        }
    }

    /// Contract 59 (4.1): the assembly found the checked card available. A look or safe-side
    /// operation performs with no approval; the others perform when setting 11 is on
    /// (`WithoutApproval`) or the person allowed the operation in the conversation
    /// (`KindAllowed`), and else wait for the person. Setting 11 and the allowed list are read
    /// now, when the approval is decided.
    pub fn card_available(
        &mut self,
        card: u64,
        cx: &mut Context<Self>,
    ) -> Result<(), OperateError> {
        let index = self
            .card_index(card)
            .ok_or(OperateError::UnknownCard(card))?;
        if !matches!(self.operating.cards[index].state, CardState::Checking) {
            return Err(OperateError::NotAwaiting(card));
        }
        let operation = self.operating.cards[index].operation.clone();
        let approval = if !operation.grade().needs_approval() {
            Some(Approval::None)
        } else if self.operating.without_approval {
            Some(Approval::WithoutApproval)
        } else if self.operating.allowed.contains(&operation.name()) {
            Some(Approval::KindAllowed)
        } else {
            None
        };
        match approval {
            Some(approval) => self.perform(index, approval, cx),
            None => {
                self.operating.cards[index].state = CardState::AwaitingApproval;
                self.publish_operations(cx);
            }
        }
        Ok(())
    }

    /// Contract 59 (4.1): the person's answer on a card that waits for approval. [허용] and
    /// [이 대화에서 늘 허용] perform it (the second adds the operation to the allowed list);
    /// [거부] refuses it and answers.
    pub fn answer_card(
        &mut self,
        card: u64,
        answer: CardAnswer,
        cx: &mut Context<Self>,
    ) -> Result<(), OperateError> {
        let index = self
            .card_index(card)
            .ok_or(OperateError::UnknownCard(card))?;
        if !matches!(
            self.operating.cards[index].state,
            CardState::AwaitingApproval
        ) {
            return Err(OperateError::NotAwaiting(card));
        }
        match answer {
            CardAnswer::Allow => self.perform(index, Approval::Asked, cx),
            CardAnswer::AllowInConversation => {
                let name = self.operating.cards[index].operation.name();
                if !self.operating.allowed.contains(&name) {
                    self.operating.allowed.push(name);
                }
                self.perform(index, Approval::KindAllowed, cx);
            }
            CardAnswer::Refuse => self.end_card(
                index,
                Outcome::Refused {
                    card,
                    by: Refusal::Person,
                },
                Ending::Model,
                cx,
            ),
        }
        Ok(())
    }

    /// Contract 59 (4.3): the performing card waits for a window the person answers. The card
    /// keeps its approval; no setting and no allowed kind skips the window.
    pub fn card_waits(
        &mut self,
        card: u64,
        wait: CardWait,
        cx: &mut Context<Self>,
    ) -> Result<(), OperateError> {
        let index = self
            .card_index(card)
            .ok_or(OperateError::UnknownCard(card))?;
        let CardState::Performing(approval) = self.operating.cards[index].state else {
            return Err(OperateError::NotAwaiting(card));
        };
        self.operating.cards[index].state = match wait {
            CardWait::Arming => CardState::AwaitingArming(approval),
            CardWait::BenchRun => CardState::AwaitingBenchRun(approval),
            CardWait::PreRun => CardState::AwaitingPreRun(approval),
            CardWait::Wizard => CardState::AwaitingWizard(approval),
        };
        self.publish_operations(cx);
        Ok(())
    }

    /// Contract 59 (4.3): the person answered the window a waiting card waited for, so the
    /// assembly goes on performing it (`수행 중` again, with its approval).
    pub fn card_resumes(&mut self, card: u64, cx: &mut Context<Self>) -> Result<(), OperateError> {
        let index = self
            .card_index(card)
            .ok_or(OperateError::UnknownCard(card))?;
        let approval =
            waiting(&self.operating.cards[index].state).ok_or(OperateError::NotAwaiting(card))?;
        self.operating.cards[index].state = CardState::Performing(approval);
        self.publish_operations(cx);
        Ok(())
    }

    /// Contract 59 (6.4): the assembly's outcome of a card it holds, answered on the channel.
    /// A checked card ends `Unavailable` (no approval was asked); a performing card ends
    /// `Performed`, `CouldNotPerform` (with its approval) or `Unavailable` (the check again
    /// before performing); a card that waits for a person's window ends `Performed` or
    /// `CouldNotPerform`. Any other outcome is not the card's: `NotAwaiting`.
    pub fn finish_operation(
        &mut self,
        card: u64,
        outcome: Outcome,
        cx: &mut Context<Self>,
    ) -> Result<(), OperateError> {
        self.finish_card(card, outcome, None, cx)
    }

    /// Answers an unavailable operation with its protocol words and displays the clause supplied
    /// by the same availability judgment. The ended card retains the full protocol outcome.
    pub fn finish_unavailable(
        &mut self,
        card: u64,
        answer: Words,
        clause: Words,
        cx: &mut Context<Self>,
    ) -> Result<(), OperateError> {
        self.finish_card(
            card,
            Outcome::Unavailable {
                card,
                reason: answer,
            },
            Some(clause),
            cx,
        )
    }

    fn finish_card(
        &mut self,
        card: u64,
        outcome: Outcome,
        clause: Option<Words>,
        cx: &mut Context<Self>,
    ) -> Result<(), OperateError> {
        let index = self
            .card_index(card)
            .ok_or(OperateError::UnknownCard(card))?;
        let state = &self.operating.cards[index].state;
        let taken = outcome.card() == card
            && match &outcome {
                Outcome::Unavailable { .. } => {
                    matches!(state, CardState::Checking | CardState::Performing(_))
                }
                Outcome::Performed { approval, .. } | Outcome::CouldNotPerform { approval, .. } => {
                    performing(state) == Some(*approval)
                }
                Outcome::Refused { .. } | Outcome::Withdrawn { .. } => false,
            };
        if !taken {
            return Err(OperateError::NotAwaiting(card));
        }
        self.operating.cards[index].unavailable_clause = clause;
        self.end_card(index, outcome, Ending::Assembly, cx);
        Ok(())
    }

    /// Contract 59 (4.2): setting 11 as the workspace reads it; an invalid or unread value is
    /// off. It counts from the next approval the model decides: a card that waits for approval
    /// already waits on.
    pub fn set_operations_without_approval(
        &mut self,
        on: bool,
        cx: &mut Context<Self>,
    ) -> Result<(), OperateError> {
        if self.operating.without_approval != on {
            self.operating.without_approval = on;
            self.publish_operations(cx);
        }
        Ok(())
    }

    /// Contract 59 (4.1): the person takes an operation off the conversation's allowed list;
    /// its next card waits for approval again. A card that performs is not changed.
    pub fn revoke_allowed(
        &mut self,
        operation: &str,
        cx: &mut Context<Self>,
    ) -> Result<(), OperateError> {
        let index = self
            .operating
            .allowed
            .iter()
            .position(|allowed| *allowed == operation)
            .ok_or_else(|| OperateError::NotAllowed(operation.to_owned()))?;
        self.operating.allowed.remove(index);
        self.publish_operations(cx);
        Ok(())
    }

    /// The person cancelled the turn `turn` (5): its card that has not performed (checked,
    /// waiting for approval or for a person's window) is refused `turn_cancelled` and answered;
    /// one that performs goes on. Requests of the turn that come later are refused as they come.
    pub(crate) fn cancel_operations(&mut self, turn: u64, cx: &mut Context<Self>) {
        let Some(index) = self.open_index() else {
            return;
        };
        let card = &self.operating.cards[index];
        if card.turn == turn && !matches!(card.state, CardState::Performing(_)) {
            let number = card.number;
            self.end_card(
                index,
                Outcome::Refused {
                    card: number,
                    by: Refusal::TurnCancelled,
                },
                Ending::Model,
                cx,
            );
        }
    }

    /// The turn `turn` ended without a cancel (5): its card that has not begun to perform
    /// (checked or waiting for approval) is refused `no_turn` and answered; one that performs or
    /// waits for a person's window goes on to its end.
    pub(crate) fn end_turn_operations(&mut self, turn: u64, cx: &mut Context<Self>) {
        let Some(index) = self.open_index() else {
            return;
        };
        let card = &self.operating.cards[index];
        if card.turn == turn
            && matches!(
                card.state,
                CardState::Checking | CardState::AwaitingApproval
            )
        {
            let number = card.number;
            self.end_card(
                index,
                Outcome::Refused {
                    card: number,
                    by: Refusal::NoTurn,
                },
                Ending::Model,
                cx,
            );
        }
    }

    /// The channel ended (5): the card that has not begun to perform is `쓸 수 없음(통로가 닫힘)`
    /// and has no answer to send; the person cannot allow it afterwards. A card that performs
    /// or waits for a person's window goes on; its answer is dropped.
    fn channel_ended(&mut self, cx: &mut Context<Self>) {
        let Some(index) = self.open_index() else {
            return;
        };
        if !matches!(
            self.operating.cards[index].state,
            CardState::Checking | CardState::AwaitingApproval
        ) {
            return;
        }
        let card = self.operating.cards[index].number;
        let closed = hbs_schema::language::StatusWord::ChannelClosed.phrase();
        let [en, ko] =
            [crate::Language::English, crate::Language::Korean].map(|l| l.text(closed).to_owned());
        self.end_card(
            index,
            Outcome::Unavailable {
                card,
                reason: hbs_wire::operate::Words { en, ko },
            },
            Ending::Unanswered,
            cx,
        );
    }

    /// The conversation ends (5): its card that has not ended is refused
    /// `conversation_closed` and answered with the channel's last line, then the channel is
    /// closed and the allowed list is forgotten. The close does not wait for the server: the
    /// channel's task writes that answer only when it writes no other and the pipe takes it at
    /// once, and ends an answer that waits (`link`). The cards stay until the conversation is
    /// cleared.
    pub(crate) fn close_operations(&mut self, cx: &mut Context<Self>) {
        if let Some(index) = self.open_index() {
            let number = self.operating.cards[index].number;
            self.end_card(
                index,
                Outcome::Refused {
                    card: number,
                    by: Refusal::ConversationClosed,
                },
                Ending::Closing,
                cx,
            );
        }
        // A channel that ended keeps the reason it ended with.
        if self.close_link() && !matches!(self.operating.channel, ChannelState::Ended(_)) {
            self.operating.channel = ChannelState::Ended(ChannelEnd::Closed);
        }
        self.operating.allowed.clear();
        self.publish_operations(cx);
    }

    /// A new or cleared conversation: no channel, no card, no allowed operation. Setting 11
    /// stays; what an earlier channel still delivers is dropped.
    pub(crate) fn clear_operations(&mut self, cx: &mut Context<Self>) {
        self.close_link();
        let generation = self.operating.generation + 1;
        self.operating = super::Operating::new(self.operating.without_approval);
        self.operating.generation = generation;
        self.publish_operations(cx);
        // Its new files go with it.
        let review = (*self.review).clone();
        self.set_review(review, cx);
    }

    /// The conversation's session is over (`Assist::close`): its new files go, and what an
    /// earlier channel still delivers is dropped. The cards and the channel's end stay for the
    /// history the panel keeps showing (ADR 0072, `ux.md` 8.2 「끊긴 세션」).
    pub(crate) fn forget_proposals(&mut self, cx: &mut Context<Self>) {
        self.close_link();
        self.operating.generation += 1;
        self.operating.proposals.clear();
        self.publish_operations(cx);
        let review = (*self.review).clone();
        self.set_review(review, cx);
    }

    /// Drops the link: the task closes the channel without waiting for the server (an answer
    /// that waits ends, `link`). True when there was one.
    fn close_link(&mut self) -> bool {
        self.operating.link.take().is_some()
    }

    pub(super) fn card_index(&self, card: u64) -> Option<usize> {
        self.operating.cards.iter().position(|c| c.number == card)
    }

    fn open_index(&self) -> Option<usize> {
        let (card, _) = self.operating.open.as_ref()?;
        self.card_index(*card)
    }

    /// The card at `index` performs with `approval`: the assembly is told to.
    fn perform(&mut self, index: usize, approval: Approval, cx: &mut Context<Self>) {
        let card = &mut self.operating.cards[index];
        card.state = CardState::Performing(approval);
        let event = OperateEvent::Perform {
            card: card.number,
            operation: card.operation.clone(),
            approval,
        };
        self.publish_operations(cx);
        cx.emit(event);
    }

    /// Ends the card at `index` with `outcome` and answers its request (`Ending::Closing`: as
    /// the channel's last line; `Ending::Unanswered`: the channel has ended, there is no one to
    /// answer). A card the assembly held is also an `OperateEvent::Ended` when the model ends it
    /// (not when the assembly does).
    fn end_card(&mut self, index: usize, outcome: Outcome, by: Ending, cx: &mut Context<Self>) {
        let number = self.operating.cards[index].number;
        let told = by != Ending::Assembly && held(&self.operating.cards[index].state);
        self.operating.cards[index].state = CardState::Ended(Arc::new(outcome.clone()));
        if let Some((open, id)) = self.operating.open.take() {
            if open != number {
                self.operating.open = Some((open, id));
            } else if by == Ending::Closing {
                self.send(Command::Close {
                    card: number,
                    id,
                    outcome,
                });
            } else if by != Ending::Unanswered {
                self.send(Command::Reply {
                    card: number,
                    id,
                    outcome,
                });
            }
        }
        self.bound_cards();
        self.publish_operations(cx);
        if told {
            cx.emit(OperateEvent::Ended { card: number });
        }
    }

    /// Hands an answer to the channel's task. Without a channel (closed already) there is no one
    /// to answer.
    fn send(&mut self, command: Command) {
        // An ended channel takes no answer: it is dropped (5).
        if matches!(self.operating.channel, ChannelState::Ended(_)) {
            return;
        }
        if let Some(link) = &self.operating.link {
            // The task has ended only when the channel's close failed or the model went: the
            // answer has no channel then.
            let _ = link.unbounded_send(command);
        }
    }

    /// Drops the oldest ended cards beyond the bound.
    fn bound_cards(&mut self) {
        while self.operating.cards.len() > CARDS_MAX {
            let open = self.operating.open.as_ref().map(|(card, _)| *card);
            let Some(index) = self
                .operating
                .cards
                .iter()
                .position(|c| Some(c.number) != open)
            else {
                return;
            };
            self.operating.cards.remove(index);
            self.operating.dropped = self.operating.dropped.saturating_add(1);
        }
    }

    /// A new snapshot of the operations for the views.
    pub(crate) fn publish_operations(&mut self, cx: &mut Context<Self>) {
        self.operate = Arc::new(self.operating.snapshot());
        cx.emit(AssistEvent::ConversationChanged);
        cx.notify();
    }
}
