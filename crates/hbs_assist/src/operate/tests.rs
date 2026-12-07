//! The cards of the model against the hand references `fixtures/s10/control/*.operate`
//! (contract 59, 9: the app's end and the model): the `p>` lines are the channel's events, the
//! `! card` lines the order of the states and approvals, the `p<` lines the answers the model
//! hands to the channel's task. The test plays the assembly's part (`card_available`,
//! `card_waits`, `card_resumes`, `finish_operation`) where a `! card` line moves a card the
//! model does not move, and the person's (`! person`, `! turn`, `! setting`).
use super::*;
use crate::{Agent, Assist, LaunchTicket, Turn, acp};
use futures::channel::mpsc;
use gpui::{AppContext, Context, Entity, TestAppContext};
use hbs_wire::operate::{
    ChannelMessage, ChannelReply, RequestId, decode_channel_line, decode_reply_line, encode_outcome,
};
use std::{cell::RefCell, rc::Rc};

/// The hand references the model sees (contract 59, 9: the files of "A" but the greeting's
/// three refusals, which are the channel's), by name.
const REFERENCES: [&str; 14] = [
    "look",
    "allowed-simulation",
    "refused",
    "unavailable",
    "bench-arming",
    "bench-armed",
    "without-approval",
    "kind-allowed",
    "turn-cancel",
    "withdrawn",
    "busy",
    "channel-closed",
    "new-project",
    "import-proposal",
];

/// The text of the hand reference `name`.
fn reference(name: &str) -> &'static str {
    match name {
        "look" => include_str!("../../../../fixtures/s10/control/look.operate"),
        "allowed-simulation" => {
            include_str!("../../../../fixtures/s10/control/allowed-simulation.operate")
        }
        "refused" => include_str!("../../../../fixtures/s10/control/refused.operate"),
        "unavailable" => include_str!("../../../../fixtures/s10/control/unavailable.operate"),
        "bench-arming" => include_str!("../../../../fixtures/s10/control/bench-arming.operate"),
        "bench-armed" => include_str!("../../../../fixtures/s10/control/bench-armed.operate"),
        "without-approval" => {
            include_str!("../../../../fixtures/s10/control/without-approval.operate")
        }
        "kind-allowed" => include_str!("../../../../fixtures/s10/control/kind-allowed.operate"),
        "turn-cancel" => include_str!("../../../../fixtures/s10/control/turn-cancel.operate"),
        "withdrawn" => include_str!("../../../../fixtures/s10/control/withdrawn.operate"),
        "busy" => include_str!("../../../../fixtures/s10/control/busy.operate"),
        "channel-closed" => include_str!("../../../../fixtures/s10/control/channel-closed.operate"),
        "new-project" => include_str!("../../../../fixtures/s10/control/new-project.operate"),
        "import-proposal" => {
            include_str!("../../../../fixtures/s10/control/import-proposal.operate")
        }
        other => panic!("no hand reference {other}"),
    }
}

/// The words of a card's state and approval as a `! card` line writes them (`ux.md` 3, the
/// two axes; the Korean words).
fn words(state: &CardState) -> String {
    fn with(word: &str, approval: &Approval) -> String {
        match approval {
            Approval::None => word.to_owned(),
            Approval::Asked => format!("{word} · 허용됨"),
            Approval::KindAllowed => format!("{word} · 늘 허용(이 대화)"),
            Approval::WithoutApproval => format!("{word} · 승인 없이 진행"),
        }
    }
    match state {
        CardState::Checking => "가용성 확인 중".to_owned(),
        CardState::AwaitingApproval => "허용 기다림".to_owned(),
        CardState::Performing(a) => with("수행 중", a),
        CardState::AwaitingArming(a) => with("무장 확인 기다림", a),
        CardState::AwaitingBenchRun(a) => with("벤치 실행 확인 기다림", a),
        CardState::AwaitingPreRun(a) => with("실행 전 확인 기다림", a),
        CardState::AwaitingWizard(a) => with("마법사 기다림", a),
        CardState::Ended(outcome) => match outcome.as_ref() {
            Outcome::Performed { approval, .. } => with("수행함", approval),
            Outcome::CouldNotPerform {
                approval, reason, ..
            } => with(&format!("수행하지 못함({})", reason.ko), approval),
            Outcome::Unavailable { reason, .. } => format!("쓸 수 없음({})", reason.ko),
            Outcome::Refused { by, .. } => format!(
                "거부됨({})",
                match by {
                    Refusal::Person => "사람",
                    Refusal::TurnCancelled => "턴 취소",
                    Refusal::NoTurn => "진행 중인 턴 없음",
                    Refusal::Busy => "앞 조작이 끝나지 않음",
                    Refusal::ConversationClosed => "대화 닫힘",
                }
            ),
            Outcome::Withdrawn { .. } => "철회됨".to_owned(),
        },
    }
}

/// A model with an opened conversation whose channel's task is the test: the answers come to
/// `commands`, the deliveries go in by hand.
struct Play {
    model: Entity<Assist>,
    ticket: LaunchTicket,
    commands: mpsc::UnboundedReceiver<Command>,
    events: Rc<RefCell<Vec<OperateEvent>>>,
    turn: Option<Turn>,
}

impl Play {
    fn new(cx: &mut TestAppContext) -> Play {
        let model = cx.new(Assist::new);
        let events = Rc::new(RefCell::new(Vec::new()));
        let seen = events.clone();
        cx.update(|cx| {
            cx.subscribe(&model, move |_, event: &OperateEvent, _| {
                seen.borrow_mut().push(event.clone())
            })
            .detach()
        });
        let (ticket, commands) = model.update(cx, |m, cx| {
            let ticket = m
                .ask_to_launch(crate::tests::preview(Agent::Claude), cx)
                .unwrap();
            m.accept_launch(&ticket, cx).unwrap();
            assert!(m.opened(&ticket, cx));
            let (link, commands) = mpsc::unbounded();
            m.operating.generation += 1;
            m.operating.link = Some(link);
            m.operating.channel = ChannelState::AwaitingServer;
            m.publish_operations(cx);
            (ticket, commands)
        });
        Play {
            model,
            ticket,
            commands,
            events,
            turn: None,
        }
    }

    fn deliver(&mut self, cx: &mut TestAppContext, event: hbs_control_mcp::host::ChannelEvent) {
        self.model.update(cx, |m, cx| {
            let generation = m.operating.generation;
            m.delivered(generation, Delivery::Event(event), cx)
        });
    }

    /// The next answer handed to the channel (the conversation's last one goes with the close):
    /// the request it answers and the outcome.
    fn answer(&mut self) -> Option<(RequestId, Outcome)> {
        match self.commands.try_recv() {
            Ok(Command::Reply { card, id, outcome } | Command::Close { card, id, outcome }) => {
                assert_eq!(outcome.card(), card);
                Some((id, outcome))
            }
            Err(_) => None,
        }
    }

    /// The next answer as its channel line.
    fn answer_line(&mut self) -> Option<String> {
        self.answer()
            .map(|(id, outcome)| encode_outcome(&id, &outcome).unwrap())
    }

    fn snapshot(&self, cx: &mut TestAppContext) -> Arc<OperateSnapshot> {
        self.model.read_with(cx, |m, _| m.operations())
    }

    fn card(&self, cx: &mut TestAppContext, number: u64) -> OperationCard {
        self.snapshot(cx)
            .cards
            .iter()
            .find(|card| card.number == number)
            .cloned()
            .unwrap_or_else(|| panic!("no card {number}"))
    }

    fn request(&mut self, cx: &mut TestAppContext, n: u64, operation: Operation) {
        self.deliver(
            cx,
            hbs_control_mcp::host::ChannelEvent::Request {
                id: RequestId(format!("op:{n}")),
                operation,
            },
        );
    }

    fn begin(&mut self, cx: &mut TestAppContext) {
        let turn = self
            .model
            .update(cx, |m, cx| m.begin_prompt("operate".into(), cx))
            .unwrap();
        self.turn = Some(turn);
    }

    fn end_turn(&mut self, cx: &mut TestAppContext, reason: acp::StopReason) {
        let turn = self.turn.take().unwrap();
        assert!(
            self.model
                .update(cx, |m, cx| m.finish_turn(&turn, &reason, cx))
        );
    }

    fn cancel(&mut self, cx: &mut TestAppContext) {
        let turn = self.turn.clone().unwrap();
        assert!(self.model.update(cx, |m, cx| m.request_cancel(&turn, cx)));
    }

    fn taken(&self) -> Vec<OperateEvent> {
        std::mem::take(&mut *self.events.borrow_mut())
    }
}

/// The outcome of the first `p<` line after `at` that answers card `card`.
fn answer_of(lines: &[&str], at: usize, card: u64) -> Outcome {
    lines[at..]
        .iter()
        .filter_map(|line| line.strip_prefix("p< "))
        .find_map(|line| match decode_reply_line(line.as_bytes()) {
            Ok(ChannelReply::Answered { outcome, .. }) if outcome.card() == card => Some(outcome),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no answer of card {card} after line {at}"))
}

/// Plays one hand reference through the model; gives the operate events it emitted.
fn play(cx: &mut TestAppContext, name: &str, text: &str) -> Vec<OperateEvent> {
    let mut play = Play::new(cx);
    let lines: Vec<&str> = text.lines().collect();
    // The greeting's answer is the channel's own (`host::Channel`), not the model's.
    let mut greeted = false;
    for (at, line) in lines.iter().enumerate() {
        let place = format!("{name}.operate line {}", at + 1);
        if let Some(sent) = line.strip_prefix("p> ") {
            match decode_channel_line(sent.as_bytes()).unwrap() {
                ChannelMessage::Hello { hello, .. } => {
                    greeted = true;
                    play.deliver(
                        cx,
                        hbs_control_mcp::host::ChannelEvent::Connected {
                            server_version: hello.server_version,
                        },
                    );
                }
                ChannelMessage::Request { id, operation } => play.deliver(
                    cx,
                    hbs_control_mcp::host::ChannelEvent::Request { id, operation },
                ),
                ChannelMessage::Withdraw { request } => play.deliver(
                    cx,
                    hbs_control_mcp::host::ChannelEvent::Withdrawn { id: request },
                ),
            }
        } else if let Some(answered) = line.strip_prefix("p< ") {
            if std::mem::take(&mut greeted) {
                continue;
            }
            assert_eq!(play.answer_line().as_deref(), Some(answered), "{place}");
        } else if let Some(said) = line.strip_prefix("! card ") {
            let (number, expected) = said.split_once(' ').unwrap();
            let number: u64 = number.parse().unwrap();
            let current = play.card(cx, number);
            if words(&current.state) != expected {
                let wait = [
                    ("무장 확인 기다림", CardWait::Arming),
                    ("벤치 실행 확인 기다림", CardWait::BenchRun),
                    ("실행 전 확인 기다림", CardWait::PreRun),
                    ("마법사 기다림", CardWait::Wizard),
                ]
                .into_iter()
                .find(|(word, _)| expected.starts_with(word));
                let ends = ["수행함", "수행하지 못함", "쓸 수 없음"]
                    .iter()
                    .any(|word| expected.starts_with(word));
                play.model
                    .update(cx, |m, cx| match (&current.state, wait) {
                        (CardState::Checking, _) if !ends => m.card_available(number, cx),
                        (CardState::Performing(_), Some((_, wait))) => {
                            m.card_waits(number, wait, cx)
                        }
                        (_, _) if ends => {
                            m.finish_operation(number, answer_of(&lines, at, number), cx)
                        }
                        (_, _) if expected.starts_with("수행 중") => m.card_resumes(number, cx),
                        (state, _) => panic!("{place}: nothing moves {state:?} to {expected}"),
                    })
                    .unwrap_or_else(|error| panic!("{place}: {error:?}"));
            }
            assert_eq!(words(&play.card(cx, number).state), expected, "{place}");
        } else if let Some(said) = line.strip_prefix("! person ") {
            let answer = |rest: &str, answer| {
                rest.parse::<u64>()
                    .ok()
                    .map(|card| (card, answer))
                    .unwrap_or_else(|| panic!("{place}: {rest}"))
            };
            let answered = [
                ("allow in conversation ", CardAnswer::AllowInConversation),
                ("allow ", CardAnswer::Allow),
                ("refuse ", CardAnswer::Refuse),
            ]
            .into_iter()
            .find_map(|(word, kind)| said.strip_prefix(word).map(|rest| answer(rest, kind)));
            if let Some((card, answer)) = answered {
                play.model
                    .update(cx, |m, cx| m.answer_card(card, answer, cx))
                    .unwrap_or_else(|error| panic!("{place}: {error:?}"));
            } else if let Some(name) = said.strip_prefix("revoke ") {
                play.model
                    .update(cx, |m, cx| m.revoke_allowed(name, cx))
                    .unwrap();
            } else if said.starts_with("close conversation") {
                play.model.update(cx, |m, cx| m.closing(cx));
            }
            // The rest is the person's answer in a window of the assembly; the next card
            // line moves the card.
        } else if let Some(said) = line.strip_prefix("! turn ") {
            if said.ends_with(" started") {
                play.begin(cx);
            } else if said.contains(" ended") {
                let reason = if said.contains("cancelled") {
                    acp::StopReason::Cancelled
                } else {
                    acp::StopReason::EndTurn
                };
                play.end_turn(cx, reason);
            } else if said.contains(" cancel ") {
                play.cancel(cx);
            }
        } else if *line == "! setting 11 on" {
            play.model
                .update(cx, |m, cx| m.set_operations_without_approval(true, cx))
                .unwrap();
        } else if let Some(allowed) = line.strip_prefix("! allowed ") {
            let expected: Vec<&str> = match allowed {
                "none" => vec![],
                name => vec![name],
            };
            assert_eq!(play.snapshot(cx).allowed.to_vec(), expected, "{place}");
        } else if *line == "! channel open" {
            assert!(
                matches!(play.snapshot(cx).channel, ChannelState::Open { .. }),
                "{place}"
            );
        } else if line.starts_with("! channel closed by the app") {
            assert!(
                matches!(
                    play.snapshot(cx).channel,
                    ChannelState::Ended(ChannelEnd::Closed)
                ),
                "{place}"
            );
        }
    }
    assert_eq!(
        play.answer(),
        None,
        "{name}: an answer the reference does not hold"
    );
    play.taken()
}

/// AC 3: every hand reference the model sees (contract 59, 9: the files of "A") gives, from its
/// `p>` lines and the person's and the assembly's part, the reference's card states and
/// approvals in order and its answers byte for byte, each once and when the reference has it.
/// (The greeting and its three refusals are the channel's: `tests/operate.rs`.) Catches a
/// state skipped or added, an approval that changes on a card, an answer missing, sent twice,
/// sent early or to another request, a busy, no-turn or turn-cancelled refusal that is checked
/// first, and a withdrawal that ends a performing card.
#[gpui::test]
fn the_references_give_their_card_states_and_answers(cx: &mut TestAppContext) {
    for name in REFERENCES {
        let text = reference(name);
        let events = play(cx, name, text);
        // AC 5: what the person or the model refused, and what was withdrawn, never performs:
        // every card that performed is one the reference has performing, with its approval.
        let references_performing: Vec<(u64, String)> = text
            .lines()
            .filter_map(|line| line.strip_prefix("! card "))
            .filter_map(|said| {
                let (number, words) = said.split_once(' ')?;
                words
                    .starts_with("수행 중")
                    .then(|| (number.parse().unwrap(), words.to_owned()))
            })
            .collect();
        for event in &events {
            if let OperateEvent::Perform { card, .. } = event {
                assert!(
                    references_performing.iter().any(|(n, _)| n == card),
                    "{name}: card {card} performed"
                );
            }
        }
        let performed: Vec<u64> = events
            .iter()
            .filter_map(|event| match event {
                OperateEvent::Perform { card, .. } => Some(*card),
                _ => None,
            })
            .collect();
        let mut first: Vec<u64> = references_performing.iter().map(|(n, _)| *n).collect();
        first.dedup();
        assert_eq!(
            performed, first,
            "{name}: one Perform for each card that performs"
        );
    }
}

/// The facts of a performed answer of a hand reference (`kind-allowed.operate`'s first).
fn facts() -> hbs_wire::RawJson {
    let text = reference("kind-allowed");
    let lines: Vec<&str> = text.lines().collect();
    match answer_of(&lines, 0, 1) {
        Outcome::Performed { facts, .. } => facts,
        other => panic!("{other:?}"),
    }
}

/// The answer the model is expected to hand over: request `op:<n>`, `outcome`.
fn expected(n: u64, outcome: Outcome) -> Option<(RequestId, Outcome)> {
    Some((RequestId(format!("op:{n}")), outcome))
}

fn save() -> Operation {
    Operation::SaveDocument {
        path: "welcome.hbt".into(),
    }
}

fn bench_run() -> Operation {
    Operation::StartBenchRun(BenchStart {
        file: "welcome.hbt".into(),
        test: None,
        tag: None,
        debug: false,
    })
}

fn refused(card: u64, by: Refusal) -> CardState {
    CardState::Ended(Arc::new(Outcome::Refused { card, by }))
}

fn same(left: &CardState, right: &CardState) -> bool {
    words(left) == words(right)
}

/// AC 4: the turn's cancel refuses the card that waits for a person's window and the card that
/// is checked (`turn_cancelled`), and the assembly hears `Ended` for each, as it held them; a
/// card that waits for approval is refused without it; the turn's next request is refused at
/// once, unchecked; after the turn's end a request is `no_turn`. A card that performs goes on.
/// Catches a cancel that leaves a waiting card, an `Ended` missing or told for a card the
/// assembly did not hold, and a later request that is checked.
#[gpui::test]
fn a_cancelled_turn_refuses_its_cards_that_have_not_performed(cx: &mut TestAppContext) {
    let mut play = Play::new(cx);
    play.begin(cx);
    play.request(cx, 2, bench_run());
    play.model.update(cx, |m, cx| {
        m.card_available(1, cx).unwrap();
        m.answer_card(1, CardAnswer::Allow, cx).unwrap();
        m.card_waits(1, CardWait::Arming, cx).unwrap();
    });
    play.taken();
    play.cancel(cx);
    assert!(same(
        &play.card(cx, 1).state,
        &refused(1, Refusal::TurnCancelled)
    ));
    assert_eq!(
        play.answer(),
        expected(
            2,
            Outcome::Refused {
                card: 1,
                by: Refusal::TurnCancelled
            }
        )
    );
    assert!(matches!(
        play.taken()[..],
        [OperateEvent::Ended { card: 1 }]
    ));
    play.request(cx, 3, Operation::GetState);
    assert!(same(
        &play.card(cx, 2).state,
        &refused(2, Refusal::TurnCancelled)
    ));
    assert!(play.answer().is_some());
    assert!(
        play.taken().is_empty(),
        "the turn's later request is not checked"
    );
    play.end_turn(cx, acp::StopReason::Cancelled);
    play.request(cx, 4, Operation::GetState);
    assert!(same(&play.card(cx, 3).state, &refused(3, Refusal::NoTurn)));
    assert!(play.answer().is_some());

    // A checked card: refused and `Ended`.
    play.begin(cx);
    play.request(cx, 5, Operation::GetState);
    assert!(matches!(
        play.taken()[..],
        [OperateEvent::Check { card: 4, .. }]
    ));
    play.cancel(cx);
    assert!(same(
        &play.card(cx, 4).state,
        &refused(4, Refusal::TurnCancelled)
    ));
    assert!(matches!(
        play.taken()[..],
        [OperateEvent::Ended { card: 4 }]
    ));
    assert!(play.answer().is_some());
    play.end_turn(cx, acp::StopReason::Cancelled);

    // A performing card goes on through the cancel and ends with its outcome.
    play.begin(cx);
    play.request(cx, 6, save());
    play.model.update(cx, |m, cx| {
        m.card_available(5, cx).unwrap();
        m.answer_card(5, CardAnswer::Allow, cx).unwrap();
    });
    play.taken();
    play.cancel(cx);
    assert!(matches!(
        play.card(cx, 5).state,
        CardState::Performing(Approval::Asked)
    ));
    assert!(play.taken().is_empty());
    assert_eq!(play.answer(), None);
    play.model
        .update(cx, |m, cx| {
            m.finish_operation(
                5,
                Outcome::Performed {
                    card: 5,
                    approval: Approval::Asked,
                    facts: facts(),
                },
                cx,
            )
        })
        .unwrap();
    assert!(play.answer().is_some());
    assert!(play.taken().is_empty(), "the assembly ended it itself");
}

/// AC 4 (the conversation's end): a performing card is refused `conversation_closed` and
/// answered before the channel closes, the assembly hears `Ended`, the channel is `Ended(Closed)`,
/// the allowed list is forgotten and the link to the channel's task is dropped (its close comes
/// after the answer). The answer is the channel's last line: it goes with the close
/// (`Command::Close`, AIC-CLOSE), not as an answer the task would wait to write. The closed
/// conversation keeps its cards and the channel's end for its history (ADR 0072, package
/// UXR-W3N); the next launch clears them, and a new conversation starts from card 1 with its own
/// allowed list. Catches a card left open at the close, an answer after the close, the close's
/// answer handed as one that may wait, an allowed kind that outlives its conversation, and a
/// closed history emptied before the next conversation.
#[gpui::test]
fn the_conversations_end_refuses_its_open_card_and_closes_the_channel(cx: &mut TestAppContext) {
    let mut play = Play::new(cx);
    play.begin(cx);
    play.request(cx, 2, save());
    play.model.update(cx, |m, cx| {
        m.card_available(1, cx).unwrap();
        m.answer_card(1, CardAnswer::AllowInConversation, cx)
            .unwrap();
    });
    assert_eq!(play.snapshot(cx).allowed.to_vec(), [save().name()]);
    play.taken();
    play.model.update(cx, |m, cx| m.closing(cx));
    assert!(same(
        &play.card(cx, 1).state,
        &refused(1, Refusal::ConversationClosed)
    ));
    assert!(matches!(
        play.taken()[..],
        [OperateEvent::Ended { card: 1 }]
    ));
    let snapshot = play.snapshot(cx);
    assert!(matches!(
        snapshot.channel,
        ChannelState::Ended(ChannelEnd::Closed)
    ));
    assert!(snapshot.allowed.is_empty());
    let last = match play.commands.try_recv() {
        Ok(Command::Close { card, id, outcome }) => {
            assert_eq!(card, 1);
            Some((id, outcome))
        }
        Ok(Command::Reply { card, .. }) => panic!("card {card}'s answer may wait at the close"),
        Err(error) => panic!("no answer at the close: {error:?}"),
    };
    assert_eq!(
        last,
        expected(
            2,
            Outcome::Refused {
                card: 1,
                by: Refusal::ConversationClosed
            }
        )
    );
    // The link is dropped: the task sees the end of its commands after that answer.
    assert!(matches!(
        play.commands.try_recv(),
        Err(mpsc::TryRecvError::Closed)
    ));
    play.model.update(cx, |m, cx| m.close(cx));
    let kept = play.snapshot(cx);
    assert_eq!(kept.cards.len(), 1);
    assert!(same(
        &kept.cards[0].state,
        &refused(1, Refusal::ConversationClosed)
    ));
    assert!(matches!(
        kept.channel,
        ChannelState::Ended(ChannelEnd::Closed)
    ));
    play.model.update(cx, |m, cx| {
        let ticket = m
            .ask_to_launch(crate::tests::preview(Agent::Claude), cx)
            .unwrap();
        m.accept_launch(&ticket, cx).unwrap();
    });
    let cleared = play.snapshot(cx);
    assert!(cleared.cards.is_empty());
    assert!(matches!(cleared.channel, ChannelState::NotOpened));

    let mut again = Play::new(cx);
    again.begin(cx);
    again.request(cx, 2, save());
    again
        .model
        .update(cx, |m, cx| m.card_available(1, cx))
        .unwrap();
    assert!(matches!(
        again.card(cx, 1).state,
        CardState::AwaitingApproval
    ));
}

/// AC 5: a withdrawal ends a card that is checked (`Ended` for the assembly) or waits for
/// approval, and answers it; a card that waits for a person's window goes on; a withdrawal of a
/// request already answered or of no request does nothing (6.4: the server may send one for a
/// request just answered). The person's [거부] and a withdrawal make no `Perform`. Catches a
/// withdrawal that ends a card past its approval, a second answer, and a withdrawn card that
/// performs.
#[gpui::test]
fn a_withdrawal_ends_only_a_card_that_has_not_performed(cx: &mut TestAppContext) {
    let mut play = Play::new(cx);
    play.begin(cx);
    play.request(cx, 2, save());
    play.taken();
    play.deliver(
        cx,
        hbs_control_mcp::host::ChannelEvent::Withdrawn {
            id: RequestId("op:2".into()),
        },
    );
    assert_eq!(words(&play.card(cx, 1).state), "철회됨");
    assert!(matches!(
        play.taken()[..],
        [OperateEvent::Ended { card: 1 }]
    ));
    assert!(play.answer().is_some());
    play.deliver(
        cx,
        hbs_control_mcp::host::ChannelEvent::Withdrawn {
            id: RequestId("op:2".into()),
        },
    );
    play.deliver(
        cx,
        hbs_control_mcp::host::ChannelEvent::Withdrawn {
            id: RequestId("op:9".into()),
        },
    );
    assert_eq!(play.answer(), None);
    assert!(play.taken().is_empty());

    play.request(cx, 3, bench_run());
    play.model.update(cx, |m, cx| {
        m.card_available(2, cx).unwrap();
        m.answer_card(2, CardAnswer::Allow, cx).unwrap();
        m.card_waits(2, CardWait::BenchRun, cx).unwrap();
    });
    play.taken();
    play.deliver(
        cx,
        hbs_control_mcp::host::ChannelEvent::Withdrawn {
            id: RequestId("op:3".into()),
        },
    );
    assert!(matches!(
        play.card(cx, 2).state,
        CardState::AwaitingBenchRun(Approval::Asked)
    ));
    assert_eq!(play.answer(), None);

    play.model.update(cx, |m, cx| {
        m.finish_operation(
            2,
            Outcome::CouldNotPerform {
                card: 2,
                approval: Approval::Asked,
                reason: Words {
                    en: "Bench run confirmation cancelled".into(),
                    ko: "벤치 실행 확인 취소".into(),
                },
            },
            cx,
        )
        .unwrap()
    });
    assert!(play.answer().is_some());
    play.request(cx, 4, save());
    play.model.update(cx, |m, cx| {
        m.card_available(3, cx).unwrap();
        m.answer_card(3, CardAnswer::Refuse, cx).unwrap();
    });
    assert!(
        !play
            .taken()
            .iter()
            .any(|event| matches!(event, OperateEvent::Perform { card: 3, .. }))
    );
    assert!(same(&play.card(cx, 3).state, &refused(3, Refusal::Person)));
}

/// AC 4 (setting 11 and the allowed list): with setting 11 on a change, run or bench card
/// performs `WithoutApproval` and a look or safe-side card `None`; a card already waiting for
/// approval waits on when setting 11 comes on; an allowed operation is that one operation only,
/// in that conversation only, and once revoked its next card waits; revoking what is not
/// allowed is `NotAllowed`. Catches setting 11 read at the wrong time, an allowed kind that
/// covers other operations or another conversation, and a revoke that leaves it.
#[gpui::test]
fn setting_11_and_the_allowed_list_decide_only_what_they_cover(cx: &mut TestAppContext) {
    let mut play = Play::new(cx);
    play.begin(cx);
    let mut next = 1;
    let mut card = |play: &mut Play, cx: &mut TestAppContext, operation: Operation| {
        next += 1;
        play.request(cx, next, operation);
        let number = next - 1;
        play.model
            .update(cx, |m, cx| m.card_available(number, cx))
            .unwrap();
        let state = play.card(cx, number).state;
        (number, state)
    };
    let (n, state) = card(&mut play, cx, save());
    assert!(matches!(state, CardState::AwaitingApproval));
    play.model
        .update(cx, |m, cx| m.set_operations_without_approval(true, cx))
        .unwrap();
    assert!(matches!(
        play.card(cx, n).state,
        CardState::AwaitingApproval
    ));
    play.model
        .update(cx, |m, cx| m.answer_card(n, CardAnswer::Refuse, cx))
        .unwrap();
    assert!(play.snapshot(cx).without_approval);
    for (operation, approval) in [
        (save(), Approval::WithoutApproval),
        (bench_run(), Approval::WithoutApproval),
        (Operation::GetState, Approval::None),
        (Operation::StopRun, Approval::None),
    ] {
        let (n, state) = card(&mut play, cx, operation);
        assert!(same(&state, &CardState::Performing(approval)), "{state:?}");
        play.model.update(cx, |m, cx| {
            m.finish_operation(
                n,
                Outcome::Unavailable {
                    card: n,
                    reason: Words {
                        en: "EXAMPLE".into(),
                        ko: "EXAMPLE".into(),
                    },
                },
                cx,
            )
            .unwrap()
        });
    }
    play.model
        .update(cx, |m, cx| m.set_operations_without_approval(false, cx))
        .unwrap();
    let (n, _) = card(&mut play, cx, save());
    play.model
        .update(cx, |m, cx| {
            m.answer_card(n, CardAnswer::AllowInConversation, cx)
        })
        .unwrap();
    assert!(same(
        &play.card(cx, n).state,
        &CardState::Performing(Approval::KindAllowed)
    ));
    let close = |play: &mut Play, cx: &mut TestAppContext, n: u64, approval| {
        play.model.update(cx, |m, cx| {
            m.finish_operation(
                n,
                Outcome::Performed {
                    card: n,
                    approval,
                    facts: facts(),
                },
                cx,
            )
            .unwrap()
        })
    };
    close(&mut play, cx, n, Approval::KindAllowed);
    let (n, state) = card(&mut play, cx, save());
    assert!(same(&state, &CardState::Performing(Approval::KindAllowed)));
    close(&mut play, cx, n, Approval::KindAllowed);
    let new_test = Operation::NewTest {
        path: "tests/new.hbt".into(),
    };
    let (n, state) = card(&mut play, cx, new_test.clone());
    assert!(
        matches!(state, CardState::AwaitingApproval),
        "another operation"
    );
    play.model
        .update(cx, |m, cx| m.answer_card(n, CardAnswer::Refuse, cx))
        .unwrap();
    assert_eq!(
        play.model
            .update(cx, |m, cx| m.revoke_allowed(new_test.name(), cx)),
        Err(OperateError::NotAllowed(new_test.name().into()))
    );
    play.model
        .update(cx, |m, cx| m.revoke_allowed(save().name(), cx))
        .unwrap();
    assert!(play.snapshot(cx).allowed.is_empty());
    let (_, state) = card(&mut play, cx, save());
    assert!(matches!(state, CardState::AwaitingApproval));

    // Another conversation of the same model starts without it.
    let other = Play::new(cx);
    assert!(other.snapshot(cx).allowed.is_empty());
}

/// A call of the assembly on the model.
type Call = dyn Fn(&mut Assist, &mut Context<Assist>) -> Result<(), OperateError>;

/// The calls the assembly makes are taken only on a card in their state: an unknown card is
/// `UnknownCard`, an answer on a card that does not wait for approval, a wait or a resume out of
/// place and an outcome that is not the card's (another card, another approval, a refusal) are
/// `NotAwaiting`, and none changes the card. Catches a call that moves a card past its state or
/// changes its approval.
#[gpui::test]
fn a_call_out_of_the_cards_state_is_refused(cx: &mut TestAppContext) {
    let mut play = Play::new(cx);
    play.begin(cx);
    play.request(cx, 2, save());
    let calls: [(&str, &Call); 3] = [
        ("answer", &|m, cx| m.answer_card(1, CardAnswer::Allow, cx)),
        ("wait", &|m, cx| m.card_waits(1, CardWait::Arming, cx)),
        ("resume", &|m, cx| m.card_resumes(1, cx)),
    ];
    for (what, call) in calls {
        assert_eq!(
            play.model.update(cx, |m, cx| call(m, cx)),
            Err(OperateError::NotAwaiting(1)),
            "{what}"
        );
    }
    assert_eq!(
        play.model.update(cx, |m, cx| m.card_available(7, cx)),
        Err(OperateError::UnknownCard(7))
    );
    play.model
        .update(cx, |m, cx| m.card_available(1, cx))
        .unwrap();
    play.model
        .update(cx, |m, cx| m.answer_card(1, CardAnswer::Allow, cx))
        .unwrap();

    for outcome in [
        Outcome::Performed {
            card: 1,
            approval: Approval::KindAllowed,
            facts: facts(),
        },
        Outcome::Performed {
            card: 2,
            approval: Approval::Asked,
            facts: facts(),
        },
        Outcome::Refused {
            card: 1,
            by: Refusal::Person,
        },
        Outcome::Withdrawn { card: 1 },
    ] {
        assert_eq!(
            play.model
                .update(cx, |m, cx| m.finish_operation(1, outcome, cx)),
            Err(OperateError::NotAwaiting(1))
        );
    }
    assert!(matches!(
        play.card(cx, 1).state,
        CardState::Performing(Approval::Asked)
    ));
    assert_eq!(
        play.model.update(cx, |m, cx| m.card_available(1, cx)),
        Err(OperateError::NotAwaiting(1))
    );
    assert_eq!(play.answer(), None);
}

/// The card bound (`hbs_assist.md`: the conversation's history rows' bound): beyond it the
/// oldest ended cards go and are counted in `dropped`; the open card stays and can still be
/// answered. Catches an unbounded list, a count that is not the cards dropped, and a bound that
/// drops the card that waits.
#[gpui::test]
fn the_card_bound_keeps_the_open_card(cx: &mut TestAppContext) {
    let mut play = Play::new(cx);
    play.begin(cx);
    play.request(cx, 2, save());
    play.model
        .update(cx, |m, cx| m.card_available(1, cx))
        .unwrap();
    let busy = CARDS_BOUND + 44;
    for n in 0..busy {
        play.request(cx, 3 + n as u64, Operation::GetState);
    }
    let snapshot = play.snapshot(cx);
    assert_eq!(snapshot.cards.len(), CARDS_BOUND);
    assert_eq!(snapshot.dropped, 45);
    assert_eq!(snapshot.cards[0].number, 1);
    assert_eq!(snapshot.cards[1].number, 47);
    assert_eq!(
        snapshot.cards.last().map(|c| c.number),
        Some(busy as u64 + 1)
    );
    for _ in 0..busy {
        assert!(play.answer().is_some());
    }
    play.model
        .update(cx, |m, cx| m.answer_card(1, CardAnswer::Refuse, cx))
        .unwrap();
    assert_eq!(
        play.answer(),
        expected(
            2,
            Outcome::Refused {
                card: 1,
                by: Refusal::Person
            }
        )
    );
}

/// The bound the test expects, from `hbs_assist.md` (the history's 256 rows).
const CARDS_BOUND: usize = 256;

/// A delivery of an earlier channel is dropped: a new conversation's cards are not made from
/// the requests of the one before. Catches a delivery taken without its channel.
#[gpui::test]
fn a_delivery_of_an_earlier_channel_is_dropped(cx: &mut TestAppContext) {
    let mut play = Play::new(cx);
    play.begin(cx);
    let earlier = play.model.read_with(cx, |m, _| m.operating.generation);
    play.model.update(cx, |m, cx| {
        m.operating.generation += 1;
        m.delivered(
            earlier,
            Delivery::Event(hbs_control_mcp::host::ChannelEvent::Request {
                id: RequestId("op:2".into()),
                operation: Operation::GetState,
            }),
            cx,
        )
    });
    assert!(play.snapshot(cx).cards.is_empty());
    assert!(play.taken().is_empty());
    let _ = &play.ticket;
}

/// An answer the channel's task could not write while the channel had not ended is a row of
/// the conversation in both languages with its card and the system's text; the channel's end
/// keeps its reason against a later `Closed` and takes a later failure. Catches a failed answer
/// swallowed and an end that loses its reason at the close.
#[gpui::test]
fn an_answer_not_written_is_told_and_an_end_keeps_its_reason(cx: &mut TestAppContext) {
    let mut play = Play::new(cx);
    play.model.update(cx, |m, cx| {
        let generation = m.operating.generation;
        m.delivered(
            generation,
            Delivery::NotAnswered {
                card: 3,
                error: hbs_control_mcp::host::ChannelError::Io("EXAMPLE pipe fault".into()),
            },
            cx,
        )
    });
    let row = play
        .model
        .read_with(cx, |m, _| m.conversation().rows.back().cloned())
        .unwrap();
    assert_eq!(
        (row.caption.english, row.caption.korean),
        ("AI operation answer not sent", "AI 조작의 답을 보내지 못함")
    );
    assert_eq!(
        row.body_in(crate::Language::English).as_ref(),
        "card 3 · OS raw text: EXAMPLE pipe fault"
    );
    // The system's text after the marker of each language (package UXR-FIN).
    assert_eq!(
        row.body_in(crate::Language::Korean).as_ref(),
        "카드 3 · 운영체제 원문: EXAMPLE pipe fault"
    );
    let end = |play: &mut Play, cx: &mut TestAppContext, end: ChannelEnd| {
        play.deliver(cx, hbs_control_mcp::host::ChannelEvent::Ended(end));
        play.snapshot(cx).channel.clone()
    };
    assert!(matches!(
        end(&mut play, cx, ChannelEnd::TicketRefused),
        ChannelState::Ended(ChannelEnd::TicketRefused)
    ));
    assert!(matches!(
        end(&mut play, cx, ChannelEnd::Closed),
        ChannelState::Ended(ChannelEnd::TicketRefused)
    ));
    play.model.update(cx, |m, cx| m.closing(cx));
    assert!(matches!(
        play.snapshot(cx).channel,
        ChannelState::Ended(ChannelEnd::TicketRefused)
    ));
    assert!(matches!(
        end(&mut play, cx, ChannelEnd::Io("EXAMPLE close".into())),
        ChannelState::Ended(ChannelEnd::Io(_))
    ));
}

/// A3 (contract 59, 5): a turn that ends without a cancel refuses its card that is checked
/// (with `Ended`, the assembly held it) or waits for approval (`no_turn`, answered); a card
/// that waits for a person's window goes on. A failed turn is the same. When the channel ends,
/// the card that waits for approval is `쓸 수 없음(통로가 닫힘)` with no answer and cannot be
/// allowed afterwards. Catches a turn's end that leaves a card to be allowed outside any turn,
/// one that ends a card past its approval, and a card allowed after its channel ended.
#[gpui::test]
fn a_turns_end_and_a_channels_end_end_the_cards_not_begun(cx: &mut TestAppContext) {
    let mut play = Play::new(cx);
    let no_turn = |n| refused(n, Refusal::NoTurn);
    // Waiting for approval when the turn ends.
    play.begin(cx);
    play.request(cx, 2, save());
    play.model
        .update(cx, |m, cx| m.card_available(1, cx))
        .unwrap();
    play.taken();
    play.end_turn(cx, acp::StopReason::EndTurn);
    assert!(same(&play.card(cx, 1).state, &no_turn(1)));
    assert_eq!(
        play.answer(),
        expected(
            2,
            Outcome::Refused {
                card: 1,
                by: Refusal::NoTurn
            }
        )
    );
    assert!(play.taken().is_empty(), "the assembly did not hold it");
    // Checked when the turn fails.
    play.begin(cx);
    play.request(cx, 3, Operation::GetState);
    play.taken();
    let turn = play.turn.take().unwrap();
    play.model.update(cx, |m, cx| {
        m.failed_host_turn(&turn, crate::HostMessage::render(|_| "EXAMPLE".into()), cx)
    });
    assert!(same(&play.card(cx, 2).state, &no_turn(2)));
    assert!(matches!(
        play.taken()[..],
        [OperateEvent::Ended { card: 2 }]
    ));
    assert!(play.answer().is_some());
    // Waiting for the arming dialog: it goes on past the turn's end.
    play.begin(cx);
    play.request(cx, 4, bench_run());
    play.model.update(cx, |m, cx| {
        m.card_available(3, cx).unwrap();
        m.answer_card(3, CardAnswer::Allow, cx).unwrap();
        m.card_waits(3, CardWait::Arming, cx).unwrap();
    });
    play.end_turn(cx, acp::StopReason::EndTurn);
    assert!(matches!(
        play.card(cx, 3).state,
        CardState::AwaitingArming(Approval::Asked)
    ));
    assert_eq!(play.answer(), None);
    play.model
        .update(cx, |m, cx| {
            m.finish_operation(
                3,
                Outcome::CouldNotPerform {
                    card: 3,
                    approval: Approval::Asked,
                    reason: Words {
                        en: "Arming cancelled".into(),
                        ko: "무장 확인 취소".into(),
                    },
                },
                cx,
            )
        })
        .unwrap();
    assert!(play.answer().is_some());

    // The channel ends while a card waits for approval.
    play.begin(cx);
    play.request(cx, 5, save());
    play.model
        .update(cx, |m, cx| m.card_available(4, cx))
        .unwrap();
    play.taken();
    play.deliver(
        cx,
        hbs_control_mcp::host::ChannelEvent::Ended(ChannelEnd::Closed),
    );
    assert_eq!(words(&play.card(cx, 4).state), "쓸 수 없음(통로가 닫힘)");
    assert_eq!(play.answer(), None, "no one to answer");
    assert!(play.taken().is_empty());
    assert_eq!(
        play.model
            .update(cx, |m, cx| m.answer_card(4, CardAnswer::Allow, cx)),
        Err(OperateError::NotAwaiting(4))
    );
    assert!(
        play.taken().is_empty(),
        "no Perform after the channel ended"
    );
}

/// A checked card when the channel ends is `쓸 수 없음(통로가 닫힘)` and `Ended` for the
/// assembly; a performing card goes on and its outcome is taken, its answer dropped. Catches a
/// channel's end that leaves the check running, ends a performing card, or sends an answer.
#[gpui::test]
fn a_channels_end_ends_a_checked_card_and_lets_a_performing_one_finish(cx: &mut TestAppContext) {
    let mut play = Play::new(cx);
    play.begin(cx);
    play.request(cx, 2, Operation::GetState);
    play.taken();
    play.deliver(
        cx,
        hbs_control_mcp::host::ChannelEvent::Ended(ChannelEnd::Io("EXAMPLE".into())),
    );
    assert_eq!(words(&play.card(cx, 1).state), "쓸 수 없음(통로가 닫힘)");
    assert!(matches!(
        play.taken()[..],
        [OperateEvent::Ended { card: 1 }]
    ));

    let mut play = Play::new(cx);
    play.begin(cx);
    play.request(cx, 2, save());
    play.model.update(cx, |m, cx| {
        m.card_available(1, cx).unwrap();
        m.answer_card(1, CardAnswer::Allow, cx).unwrap();
    });
    play.taken();
    play.deliver(
        cx,
        hbs_control_mcp::host::ChannelEvent::Ended(ChannelEnd::Closed),
    );
    assert!(matches!(
        play.card(cx, 1).state,
        CardState::Performing(Approval::Asked)
    ));
    assert!(play.taken().is_empty());
    play.model
        .update(cx, |m, cx| {
            m.finish_operation(
                1,
                Outcome::Performed {
                    card: 1,
                    approval: Approval::Asked,
                    facts: facts(),
                },
                cx,
            )
        })
        .unwrap();
    assert_eq!(words(&play.card(cx, 1).state), "수행함 · 허용됨");
    assert_eq!(play.answer(), None, "the answer is dropped");
}

/// The card of an `import_test` the test performs (requested, available, allowed).
fn importing(play: &mut Play, cx: &mut TestAppContext, n: u64, target: &str) -> u64 {
    play.request(
        cx,
        n,
        Operation::ImportTest {
            source: "legacy/old.csv".into(),
            target: target.into(),
        },
    );
    let card = n - 1;
    play.model.update(cx, |m, cx| {
        m.card_available(card, cx).unwrap();
        m.answer_card(card, CardAnswer::Allow, cx).unwrap();
    });
    card
}

fn proposal(card: u64, target: &str) -> NewFileProposal {
    NewFileProposal {
        card,
        target: target.into(),
        text: Arc::new(
            hbs_text::TextDocument::parse(b"test Old\n  step Power\n    main.on\n").unwrap(),
        ),
        source: "legacy/old.csv".into(),
    }
}

/// A2 (contract 59, 4.4 (b)): the performing `import_test` card's new file is a row of the
/// review after the rows, not acceptable until the assembly's analysis came (the note of a row
/// without analysis, never risk-free), and the assembly is told to analyse it. The analysis
/// makes it acceptable (and part of "모두 수락"), or needs the person's own confirmation for a
/// risk (out of "모두 수락"), or refuses it with its cause. It stays through the next turn's
/// review; rejecting it, accepting it (the assembly wrote it) and clearing the conversation take
/// it away. The three refusals of `propose_new_file` name their cause. Catches a proposal shown
/// as risk-free before its analysis, a risky one in "모두 수락", a proposal lost at a turn's end,
/// and a duplicate or a path outside the project taken.
#[gpui::test]
fn a_new_file_proposal_is_a_review_row_that_its_analysis_makes_acceptable(cx: &mut TestAppContext) {
    let mut play = Play::new(cx);
    let told = Rc::new(RefCell::new(Vec::new()));
    let seen = told.clone();
    cx.update(|cx| {
        cx.subscribe(&play.model, move |_, event: &crate::AssistEvent, _| {
            if let crate::AssistEvent::NewFileProposed { card } = event {
                seen.borrow_mut().push(*card);
            }
        })
        .detach()
    });
    play.begin(cx);
    let card = importing(&mut play, cx, 2, "tests/old.hbt");
    // Not the card's own target: not this card's proposal.
    assert_eq!(
        play.model.update(cx, |m, cx| m
            .propose_new_file(proposal(card, "tests/other.hbt"), cx)),
        Err(OperateError::NotAwaiting(card))
    );
    assert_eq!(
        play.model.update(cx, |m, cx| m
            .propose_new_file(proposal(9, "tests/old.hbt"), cx)),
        Err(OperateError::UnknownCard(9))
    );
    play.model
        .update(cx, |m, cx| {
            m.propose_new_file(proposal(card, "tests/old.hbt"), cx)
        })
        .unwrap();
    assert_eq!(*told.borrow(), [card]);
    let review = play.model.read_with(cx, |m, _| m.review());
    assert_eq!(review.entries(), 1);
    let file = &review.new_files[0];
    assert_eq!(
        (file.target.as_ref(), file.source.as_ref(), file.card),
        ("tests/old.hbt", "legacy/old.csv", card)
    );
    assert!(!file.analysed && !file.selectable && !review.bulk_available);
    assert_eq!(
        file.notes[0].0.korean, "쓸 수 없음(검사할 수 없음)",
        "a row without analysis"
    );
    let changes = review.new_file_changes(0).unwrap();
    assert_eq!((changes.before, changes.after), (None, Some((1, 3))));
    assert!(
        changes
            .lines
            .iter()
            .all(|l| l.side == crate::DiffSide::Added)
    );
    play.model
        .update(cx, |m, cx| {
            m.finish_operation(
                card,
                Outcome::Performed {
                    card,
                    approval: Approval::Asked,
                    facts: facts(),
                },
                cx,
            )
        })
        .unwrap();

    // The three refusals.
    for (n, target, error) in [
        (
            3,
            r"..\old.hbt",
            OperateError::NotProjectPath(r"..\old.hbt".into()),
        ),
        (
            4,
            "tests/old.csv",
            OperateError::NotATestFile("tests/old.csv".into()),
        ),
        (
            5,
            "TESTS/OLD.hbt",
            OperateError::AlreadyProposed("TESTS/OLD.hbt".into()),
        ),
    ] {
        let card = importing(&mut play, cx, n, target);
        assert_eq!(
            play.model
                .update(cx, |m, cx| m.propose_new_file(proposal(card, target), cx)),
            Err(error)
        );
        play.model
            .update(cx, |m, cx| {
                m.finish_operation(
                    card,
                    Outcome::Unavailable {
                        card,
                        reason: Words {
                            en: "EXAMPLE".into(),
                            ko: "EXAMPLE".into(),
                        },
                    },
                    cx,
                )
            })
            .unwrap();
    }

    // The analysis: no risk, a risk, a refusal.
    let entry = |play: &Play, cx: &mut TestAppContext| {
        play.model.read_with(cx, |m, _| {
            let review = m.review();
            let file = review.new_files[0].clone();
            (file, review.bulk_available)
        })
    };
    assert!(play.model.update(cx, |m, cx| m.assess_new_file(
        card,
        Ok(crate::proposal::Assessment::default()),
        cx
    )));
    let (file, bulk) = entry(&play, cx);
    assert!(file.analysed && file.selectable && !file.individual && bulk);
    assert!(file.notes.is_empty());
    let energize = crate::proposal::Assessment {
        risks: vec![hbs_plan::impact::Impact {
            kind: hbs_plan::impact::ImpactKind::Energize,
            subject: hbs_schema::language::LocalizedText::raw("main".to_owned()),
            before: None,
            after: None,
        }],
        unresolved: vec![],
    };
    play.model
        .update(cx, |m, cx| m.assess_new_file(card, Ok(energize), cx));
    let (file, bulk) = entry(&play, cx);
    assert!(file.selectable && file.individual && !bulk);
    assert_eq!(file.notes[0].0.korean, "전원 넣는 동작 증가");
    play.model.update(cx, |m, cx| {
        m.assess_new_file(
            card,
            Err(crate::proposal::ReviewRefusal::Explained(
                crate::Caption::new("File already exists", "파일이 이미 있음"),
                "tests/old.hbt".into(),
            )),
            cx,
        )
    });
    let (file, bulk) = entry(&play, cx);
    assert!(!file.selectable && !bulk);
    assert_eq!(file.notes[0].0.korean, "파일이 이미 있음");
    assert!(!play.model.update(cx, |m, cx| m.assess_new_file(
        99,
        Ok(crate::proposal::Assessment::default()),
        cx
    )));

    // It stays through the next turn's review and goes when rejected.
    play.end_turn(cx, acp::StopReason::EndTurn);
    play.begin(cx);
    let review = play.model.read_with(cx, |m, _| m.review());
    assert_eq!(review.new_files.len(), 1);
    let origin = review.new_files[0]
        .origin
        .expect("the proposing operation has a known source");
    assert_eq!(
        origin.turn, 1,
        "the next turn must not relabel a retained proposal"
    );
    let shown = review.clone();
    assert!(play.model.update(cx, |m, cx| m.publish_review(
        &shown,
        crate::ReviewSnapshot::default(),
        cx
    )));
    let review = play.model.read_with(cx, |m, _| m.review());
    assert_eq!(review.new_files.len(), 1, "the model's list is shown");
    assert!(
        play.model
            .update(cx, |m, cx| m.reject_review(&review, Some(0), cx))
    );
    assert!(
        play.model
            .read_with(cx, |m, _| m.review())
            .new_files
            .is_empty()
    );

    // Accepted (the assembly wrote it), and a cleared conversation.
    let card = importing(&mut play, cx, 6, "tests/next.hbt");
    play.model
        .update(cx, |m, cx| {
            m.propose_new_file(proposal(card, "tests/next.hbt"), cx)
        })
        .unwrap();
    assert!(play.model.update(cx, |m, cx| m.accepted_new_file(card, cx)));
    assert!(!play.model.update(cx, |m, cx| m.accepted_new_file(card, cx)));
    assert!(
        play.model
            .read_with(cx, |m, _| m.review())
            .new_files
            .is_empty()
    );
    play.model
        .update(cx, |m, cx| {
            m.propose_new_file(proposal(card, "tests/next.hbt"), cx)
        })
        .unwrap();
    play.model.update(cx, |m, cx| m.close(cx));
    assert!(
        play.model
            .read_with(cx, |m, _| m.review())
            .new_files
            .is_empty()
    );
}

/// Package AIC-STALE: once what a new file's analysis read changes, its row is `낡음`: the notes
/// of the analysis it shows stay, but it cannot be accepted and leaves "모두 수락" (a row with no
/// analysis yet has none to be stale). The next analysis makes it current with that analysis's
/// notes. A row shows an analysis only when it is current and the analysis gives its very notes
/// and acceptance. Catches a stale row left acceptable or in "모두 수락", a stale row that drops
/// the notes of the analysis it shows, a next analysis that leaves the row stale, and an accept
/// taken for the row's when its analysis has another risk, no risk or a refusal.
#[gpui::test]
fn a_new_file_row_is_stale_until_its_next_analysis_and_shows_only_its_own(cx: &mut TestAppContext) {
    use crate::proposal::{Assessment, ReviewRefusal};
    let mut play = Play::new(cx);
    play.begin(cx);
    let card = importing(&mut play, cx, 2, "tests/quiet.hbt");
    play.model
        .update(cx, |m, cx| {
            m.propose_new_file(proposal(card, "tests/quiet.hbt"), cx)
        })
        .unwrap();
    let row = |play: &Play, cx: &mut TestAppContext| {
        play.model.read_with(cx, |m, _| {
            let review = m.review();
            (review.new_files[0].clone(), review.bulk_available)
        })
    };
    // Nothing shown yet: nothing to be stale.
    assert!(!play.model.update(cx, |m, cx| m.new_file_stale(card, cx)));
    assert!(!row(&play, cx).0.stale);
    assert!(!play.model.update(cx, |m, cx| m.new_file_stale(9, cx)));

    let quiet = Ok(Assessment::default());
    play.model
        .update(cx, |m, cx| m.assess_new_file(card, quiet.clone(), cx));
    let (file, bulk) = row(&play, cx);
    assert!(file.selectable && !file.individual && !file.stale && bulk);
    assert!(file.shows(&quiet));
    let energize = Ok(Assessment {
        risks: vec![hbs_plan::impact::Impact {
            kind: hbs_plan::impact::ImpactKind::Energize,
            subject: hbs_schema::language::LocalizedText::raw("main".to_owned()),
            before: None,
            after: None,
        }],
        unresolved: vec![],
    });
    let there = Err(ReviewRefusal::Explained(
        crate::Caption::new("File already exists", "파일이 이미 있음"),
        "tests/quiet.hbt".into(),
    ));
    assert!(!file.shows(&energize), "a risk the row did not show");
    assert!(!file.shows(&there), "a refusal the row did not show");

    // What it read changed: stale, its notes kept, out of "모두 수락".
    play.model
        .update(cx, |m, cx| m.assess_new_file(card, energize.clone(), cx));
    let (shown, _) = row(&play, cx);
    assert!(shown.shows(&energize) && !shown.shows(&quiet));
    assert!(play.model.update(cx, |m, cx| m.new_file_stale(card, cx)));
    let (file, bulk) = row(&play, cx);
    assert!(file.stale && !file.selectable && !file.individual && !bulk);
    assert_eq!(file.notes, shown.notes, "the analysis it shows stays");
    assert_eq!(file.notes[0].0.korean, "전원 넣는 동작 증가");
    assert!(
        !file.shows(&energize),
        "a stale row shows no current analysis"
    );
    assert!(
        !play.model.update(cx, |m, cx| m.new_file_stale(card, cx)),
        "stale already"
    );

    // The next analysis: current, with its own notes.
    play.model
        .update(cx, |m, cx| m.assess_new_file(card, quiet.clone(), cx));
    let (file, bulk) = row(&play, cx);
    assert!(!file.stale && file.selectable && !file.individual && bulk);
    assert!(file.notes.is_empty());
    // A refused row goes stale too, and its next analysis is current.
    play.model
        .update(cx, |m, cx| m.assess_new_file(card, there.clone(), cx));
    assert!(row(&play, cx).0.shows(&there));
    assert!(play.model.update(cx, |m, cx| m.new_file_stale(card, cx)));
    assert!(row(&play, cx).0.stale);
    play.model
        .update(cx, |m, cx| m.assess_new_file(card, there.clone(), cx));
    let (file, _) = row(&play, cx);
    assert!(!file.stale && !file.selectable && file.shows(&there));
}

/// Package UXR-W3N (ADR 0072, `hbs_view_conversation.md` 「끊긴 세션의 기록」, 「닫은 대화」): a
/// conversation whose session closed keeps its rows and its cards until the next launch, which
/// keeps it as a closed conversation of this run: its agent, its requests, its rows and its cards
/// as drawn. A performed card keeps its approval and not the facts the operation answered with,
/// so the copy cannot show them. Catches a close that empties the history, a launch that keeps no
/// closed copy, and a closed copy that carries the operation's facts.
#[gpui::test]
fn a_closed_conversation_keeps_what_was_drawn_and_not_the_facts(cx: &mut TestAppContext) {
    let mut play = Play::new(cx);
    play.begin(cx);
    play.request(cx, 2, save());
    play.model
        .update(cx, |m, cx| {
            m.card_available(1, cx)?;
            m.answer_card(1, CardAnswer::Allow, cx)?;
            m.finish_operation(
                1,
                Outcome::Performed {
                    card: 1,
                    approval: Approval::Asked,
                    facts: facts(),
                },
                cx,
            )
        })
        .unwrap();
    play.model.update(cx, |m, cx| m.close(cx));
    let rows = play
        .model
        .read_with(cx, |m, _| m.conversation().rows.clone());
    assert_eq!(rows.len(), 1, "the person's request stays after the close");
    assert_eq!(play.snapshot(cx).cards.len(), 1);
    assert!(
        play.model
            .read_with(cx, |m, _| m.closed_conversations())
            .conversations
            .is_empty()
    );
    play.model.update(cx, |m, cx| {
        let ticket = m
            .ask_to_launch(crate::tests::preview(Agent::Claude), cx)
            .unwrap();
        m.accept_launch(&ticket, cx).unwrap();
    });
    let list = play.model.read_with(cx, |m, _| m.closed_conversations());
    assert_eq!(list.conversations.len(), 1);
    let closed = &list.conversations[0];
    assert_eq!((closed.agent, closed.turns), ("Claude", 1));
    assert!(Arc::ptr_eq(&closed.rows, &rows));
    assert!(matches!(
        closed.cards[..],
        [crate::ClosedCard {
            number: 1,
            state: crate::ClosedCardState::Performed(Approval::Asked),
            ..
        }]
    ));
    let held = format!("{closed:?}");
    assert!(!held.contains(facts().get()), "{held}");
    // The new conversation starts empty.
    assert!(
        play.model
            .read_with(cx, |m, _| m.conversation().rows.is_empty())
    );
    assert!(play.snapshot(cx).cards.is_empty());
}
