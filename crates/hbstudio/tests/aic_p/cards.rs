//! `refused.operate`, `kind-allowed.operate`, `turn-cancel.operate`, `withdrawn.operate`,
//! `channel-closed.operate` (ACC-7.10, ACC-7.13): the person's answers in the conversation panel
//! reach the model's answer and revoke, the turn bounds the operations, the agent's cancel
//! withdraws a waiting card, and the conversation's close ends its cards and its channel.
use super::{hand, masked_eq, operated, reference, tool_calls, tool_results};
use gpui::TestAppContext;
use hbs_assist::operate::{Approval, CardAnswer, CardState, Operation, Outcome, Refusal};
use std::fs;

/// `refused.operate` and `kind-allowed.operate`: [거부] saves nothing; [이 대화에서 늘 허용] saves
/// and lets the next save through without waiting; [거두기] in the panel's allowed list takes it
/// back and the save after waits again. The answers are the references'. Catches a refused card
/// that saves, an allowed kind not taken on the next card or kept after its revoke, and the
/// panel's answer and revoke swapped or sent to one method (the model answers each with its own
/// refusal otherwise).
#[gpui::test]
async fn the_persons_answers_and_revoke_reach_the_model(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "aic_p::cards::the_persons_answers_and_revoke_reach_the_model",
        super::LIMITS,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let mut o = operated(cx, "aic-p-cards", b"language = 'ko'\n", None).await;
    let welcome = o.project.join("welcome.hbt");
    let written = fs::metadata(&welcome).unwrap().modified().unwrap();
    let refused = reference("refused.operate");
    o.server
        .write(format!("{}\n", tool_calls(&refused)[0]).as_bytes());
    o.until(1, |s| matches!(s, CardState::AwaitingApproval))
        .await;
    o.answer(1, CardAnswer::Refuse);
    let (outcome, answered) = o.ended(1).await;
    assert!(
        matches!(
            outcome,
            Outcome::Refused {
                by: Refusal::Person,
                ..
            }
        ),
        "{outcome:?}"
    );
    assert!(
        masked_eq(tool_results(&refused)[0], &answered),
        "{answered}"
    );
    assert_eq!(fs::metadata(&welcome).unwrap().modified().unwrap(), written);
    assert_eq!(fs::read(&welcome).unwrap(), super::WELCOME);

    // `kind-allowed.operate` after the refused card: its lines renumbered by one.
    o.send(&hand("c-save-3", &[]));
    o.until(2, |s| matches!(s, CardState::AwaitingApproval))
        .await;
    o.answer(2, CardAnswer::AllowInConversation);
    let (outcome, answered) = o.ended(2).await;
    assert!(
        matches!(
            outcome,
            Outcome::Performed {
                approval: Approval::KindAllowed,
                ..
            }
        ),
        "{outcome:?}"
    );
    assert!(masked_eq(&hand("r-save-3", &[]), &answered), "{answered}");
    o.send(&hand("c-save-4", &[]));
    let (outcome, answered) = o.ended(3).await;
    assert!(
        matches!(
            outcome,
            Outcome::Performed {
                approval: Approval::KindAllowed,
                ..
            }
        ),
        "{outcome:?}"
    );
    assert!(masked_eq(&hand("r-save-4", &[]), &answered), "{answered}");
    let kind = Operation::SaveDocument {
        path: String::new(),
    }
    .name();
    let panel = o.h.read(|a, _| a.conversation_panel().unwrap());
    panel.update(&mut o.h.cx, |_, cx| {
        cx.emit(hbs_view_conversation::ConversationAction::RevokeAllowed(
            kind,
        ))
    });
    o.h.settle();
    let allowed = o
        .model
        .read_with(&o.h.cx, |m, _| m.operations().allowed.clone());
    assert!(allowed.is_empty(), "{allowed:?}");
    o.send(&hand("c-save-5", &[]));
    o.until(4, |s| matches!(s, CardState::AwaitingApproval))
        .await;
    o.answer(4, CardAnswer::Refuse);
    let (outcome, _) = o.ended(4).await;
    assert!(matches!(outcome, Outcome::Refused { .. }), "{outcome:?}");
    o.finish();
}

/// `turn-cancel.operate`: the turn's cancel refuses the card that waits for approval and the
/// turn's next operation; after the turn's end an operation is outside a turn. No run starts.
/// Catches a card left waiting after the cancel (the person could still allow it), a look card
/// of the cancelled turn performed, and an operation taken outside a turn.
#[gpui::test]
async fn a_cancelled_turn_refuses_its_operations(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "aic_p::cards::a_cancelled_turn_refuses_its_operations",
        super::LIMITS,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let mut o = operated(cx, "aic-p-turn", b"language = 'ko'\n", None).await;
    let reference = reference("turn-cancel.operate");
    let agent = tool_calls(&reference);
    let answers = tool_results(&reference);
    o.server.write(format!("{}\n", agent[0]).as_bytes());
    o.until(1, |s| matches!(s, CardState::AwaitingApproval))
        .await;
    let turn = o.model.read_with(&o.h.cx, |m, _| m.active_turn().unwrap());
    o.model
        .update(&mut o.h.cx, |m, cx| assert!(m.request_cancel(&turn, cx)));
    let (outcome, answered) = o.ended(1).await;
    assert!(
        matches!(
            outcome,
            Outcome::Refused {
                by: Refusal::TurnCancelled,
                ..
            }
        ),
        "{outcome:?}"
    );
    assert!(masked_eq(answers[0], &answered), "{answered}");
    o.server.write(format!("{}\n", agent[1]).as_bytes());
    let (_, answered) = o.ended(2).await;
    assert!(masked_eq(answers[1], &answered), "{answered}");
    o.model.update(&mut o.h.cx, |m, cx| {
        assert!(m.finish_turn(&turn, &hbs_assist::acp::StopReason::Cancelled, cx))
    });
    o.h.settle();
    o.server.write(format!("{}\n", agent[2]).as_bytes());
    let (_, answered) = o.ended(3).await;
    assert!(masked_eq(answers[2], &answered), "{answered}");
    let runs =
        o.h.read(|a, cx| a.models().runs().unwrap().read(cx).snapshot());
    assert!(runs.current.is_none(), "no run starts");
    o.finish();
}

/// A line without its digits: a reference's line and the same line of another card number.
fn digitless(line: &str) -> String {
    line.chars().filter(|c| !c.is_ascii_digit()).collect()
}

/// `withdrawn.operate`, its first card: the agent's cancel of a call whose card waits for
/// approval withdraws the card, no run starts, and the server answers the cancelled call not at
/// all (its next line is the answer of the next call, a `get_state` as in `look.operate`). The
/// second card (a cancel while performing) is not played here: the app ends a save before a
/// cancel the server reads later could reach it. Catches a withdrawn card left waiting (the
/// person could still allow it), a start after the withdrawal, and an answer to a cancelled call.
#[gpui::test]
async fn a_withdrawn_call_ends_its_waiting_card(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "aic_p::cards::a_withdrawn_call_ends_its_waiting_card",
        super::LIMITS,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let mut o = operated(cx, "aic-p-withdrawn", b"language = 'ko'\n", None).await;
    let withdrawn = reference("withdrawn.operate");
    let agent = tool_calls(&withdrawn);
    o.send(agent[0]);
    o.until(1, |s| matches!(s, CardState::AwaitingApproval))
        .await;
    o.send(agent[1]);
    o.until(1, |s| matches!(s, CardState::Ended(_))).await;
    assert!(
        matches!(o.card(1), Some(CardState::Ended(outcome)) if matches!(*outcome, Outcome::Withdrawn { card: 1 })),
        "{:?}",
        o.card(1)
    );
    let runs =
        o.h.read(|a, cx| a.models().runs().unwrap().read(cx).snapshot());
    assert!(runs.current.is_none(), "no run starts");
    // The next line is the answer of the next call: none was written for the cancelled one.
    let turn = reference("turn-cancel.operate");
    o.send(tool_calls(&turn)[1]);
    let (outcome, answered) = o.ended(2).await;
    assert!(matches!(outcome, Outcome::Performed { .. }), "{outcome:?}");
    let look = reference("look.operate");
    assert!(
        masked_eq(&digitless(tool_results(&look)[1]), &digitless(&answered)),
        "{answered}"
    );
    o.finish();
}

/// `channel-closed.operate`: the person closes the conversation while a card waits; the card is
/// refused `대화 닫힘` and the server answers it so, and the call after that is the server's own
/// `channel_closed` (the app closed the pipe). Catches a close that leaves the card waiting, a
/// pipe left open after the close, and a card answered otherwise than refused.
#[gpui::test]
async fn closing_the_conversation_refuses_its_card_and_closes_the_channel(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "aic_p::cards::closing_the_conversation_refuses_its_card_and_closes_the_channel",
        super::LIMITS,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let mut o = operated(cx, "aic-p-closed", b"language = 'ko'\n", None).await;
    let closed = reference("channel-closed.operate");
    let agent = tool_calls(&closed);
    let answers = tool_results(&closed);
    o.send(agent[0]);
    o.until(1, |s| matches!(s, CardState::AwaitingApproval))
        .await;
    let panel = o.h.read(|a, _| a.conversation_panel().unwrap());
    panel.update(&mut o.h.cx, |_, cx| {
        cx.emit(hbs_view_conversation::ConversationAction::Close)
    });
    o.h.settle();
    // The conversation without an agent program closes at once: its cards go with it, and the
    // card's answer is the server's line.
    let answered = super::next_line(&mut o.server);
    assert!(masked_eq(answers[0], &answered), "{answered}");
    o.send(agent[1]);
    let answered = super::next_line(&mut o.server);
    assert!(masked_eq(answers[1], &answered), "{answered}");
    let runs =
        o.h.read(|a, cx| a.models().runs().unwrap().read(cx).snapshot());
    assert!(runs.current.is_none(), "no run starts");
    o.finish();
}
