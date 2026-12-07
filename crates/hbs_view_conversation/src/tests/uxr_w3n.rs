//! Package UXR-W3N (ADR 0072 decision 3, `hbs_view_conversation.md` 「계약 변경 UXR-C4」,
//! ACC-7.49): the way to the waiting card, the history of a session that ended, the closed
//! conversations read-only, and the discard line of a new conversation's launch.
use super::*;
use hbs_assist::operate::{
    CardState, ChannelState, OperateSnapshot, Operation, OperationCard, Outcome, Refusal,
};

/// The operations of a conversation with the cards `cards`, as a test builds them.
fn operations(cards: Vec<OperationCard>) -> Arc<OperateSnapshot> {
    Arc::new(OperateSnapshot {
        channel: ChannelState::Open {
            server_version: "1".into(),
        },
        cards: cards.into(),
        dropped: 0,
        without_approval: false,
        allowed: Arc::from([]),
    })
}

fn save_card(number: u64, state: CardState) -> OperationCard {
    OperationCard {
        number,
        turn: 1,
        operation: Arc::new(Operation::SaveDocument {
            path: "welcome.hbt".into(),
        }),
        state,
        unavailable_clause: None,
    }
}

/// Every action the panel emits.
fn emitted(
    cx: &mut VisualTestContext,
    panel: &Entity<ConversationPanel>,
) -> Rc<RefCell<Vec<ConversationAction>>> {
    let seen = Rc::new(RefCell::new(Vec::new()));
    cx.update(|_, cx| {
        let out = seen.clone();
        panel.update(cx, |_, cx| {
            cx.subscribe(panel, move |_, _, e: &ConversationAction, _| {
                out.borrow_mut().push(e.clone())
            })
            .detach()
        });
    });
    seen
}

fn focused(cx: &mut VisualTestContext, handle: &FocusHandle) -> bool {
    cx.update(|w, _| handle.is_focused(w))
}

/// ACC-7.49 (`대화: 기다리는 카드로 가기`): of a permission card and a newer operation card that
/// wait, the permission card waited longest: its reject-once choice takes the focus. With only
/// the operation card left, its [거부] takes it, never [허용]. No answer goes out, and with no
/// card waiting the way is refused. Catches a way that focuses [허용] or the allowing choice, the
/// newer card first, and a way that answers.
#[test]
fn the_way_to_the_waiting_card_focuses_the_oldest_refusal_and_answers_nothing() {
    let (mut app, model, panel, mut cx) = ready_panel();
    let seen = emitted(&mut cx, &panel);
    observe(
        &mut app,
        &model,
        &[include_str!("../../../../fixtures/s6/acp/permission-model.json").to_owned()],
    );
    cx.run_until_parked();
    cx.update(|w, cx| {
        panel.update(cx, |p, cx| {
            p.show_operations(
                operations(vec![save_card(6, CardState::AwaitingApproval)]),
                w,
                cx,
            )
        })
    });
    cx.update(|w, cx| w.draw(cx).clear(cx));
    let token = cx.update(|_, cx| model.read(cx).conversation().permissions[0].token);
    assert!(cx.update(|w, cx| panel.update(cx, |p, cx| p.focus_waiting_card(w, cx))));
    let reject = cx.update(|_, cx| panel.read(cx).permission_focus[&token][2].clone());
    let allow = cx.update(|_, cx| panel.read(cx).permission_focus[&token][0].clone());
    assert!(focused(&mut cx, &reject));
    assert!(!focused(&mut cx, &allow));
    assert!(seen.borrow().is_empty(), "{:?}", seen.borrow());
    // The permission card answered on the model: the operation card is the one that waits.
    model.update(&mut app, |m, cx| {
        let turn = m.active_turn().unwrap();
        assert!(m.decide(&turn, token, "a", cx).is_some());
    });
    cx.run_until_parked();
    // The model's change gave the panel the model's operations: the hand card again.
    cx.update(|w, cx| {
        panel.update(cx, |p, cx| {
            p.show_operations(
                operations(vec![save_card(6, CardState::AwaitingApproval)]),
                w,
                cx,
            )
        })
    });
    cx.update(|w, cx| w.draw(cx).clear(cx));
    assert!(cx.update(|w, cx| panel.update(cx, |p, cx| p.focus_waiting_card(w, cx))));
    let [allow, _, refuse] = cx.update(|_, cx| panel.read(cx).operation_focus[&6].clone());
    assert!(focused(&mut cx, &refuse));
    assert!(!focused(&mut cx, &allow));
    assert!(seen.borrow().is_empty(), "{:?}", seen.borrow());
    // The card ends: nothing waits, the way is refused.
    cx.update(|w, cx| {
        panel.update(cx, |p, cx| {
            p.show_operations(
                operations(vec![save_card(
                    6,
                    CardState::Ended(Arc::new(Outcome::Refused {
                        card: 6,
                        by: Refusal::Person,
                    })),
                )]),
                w,
                cx,
            )
        })
    });
    assert_eq!(cx.update(|_, cx| panel.read(cx).waiting_cards()), 0);
    assert!(!cx.update(|w, cx| panel.update(cx, |p, cx| p.focus_waiting_card(w, cx))));
    assert_eq!(NO_WAITING_CARD.korean, "기다리는 카드 없음");
}

/// ACC-7.49 (a session that ended): its rows stay drawn under the state line, and the send
/// button is off with `쓸 수 없음(에이전트 세션 닫힘)`. Catches a closed panel that empties the
/// history or draws only the agent buttons, and a send button left on.
#[test]
fn an_ended_session_keeps_its_rows_and_turns_off_the_input() {
    let (mut app, model, panel, mut cx) = ready_panel();
    note(&mut app, &model, "a row of the ended session".into());
    assert!(drawn(&mut cx, "a row of the ended session"));
    model.update(&mut app, |m, cx| m.close(cx));
    assert!(drawn(&mut cx, "a row of the ended session"));
    assert!(drawn(&mut cx, "a row of the ended session"));
    assert!(
        cx.debug_bounds(status_selector(
            hbs_ui::icons::Icon::Info,
            "에이전트 세션 닫힘"
        ))
        .is_some()
    );
    assert!(
        cx.debug_bounds("send-message-unavailable:쓸 수 없음(에이전트 세션 닫힘)")
            .is_some()
    );
    assert!(cx.update(|_, cx| panel.read(cx).input.read(cx).is_disabled()));
}

/// Launches a new conversation on `model` (the agent of `ready_panel`).
fn launch(app: &mut TestAppContext, model: &Entity<Assist>) {
    let line = Agent::Claude
        .resolve(AgentInputs::<()> {
            claude: Ok(Path::new(r"C:\EXAMPLE").join("example.exe")),
            copilot: Err(()),
            codex: Err::<CodexPaths, _>(()),
            local_app_data: Err(()),
        })
        .unwrap();
    model.update(app, |a, cx| {
        let t = a.ask_to_launch(line, cx).unwrap();
        a.accept_launch(&t, cx).unwrap();
        assert!(a.opened(&t, cx));
    });
}

/// ACC-7.49 (closed conversations): a conversation closed and followed by a new one is in the
/// list, newest first; read, it shows its head line with [지금 대화로] and its rows, and no input,
/// no send button, no answer: the keys of a permission card do nothing. [지금 대화로] comes back
/// to the current one. Nine closed conversations keep eight and the list says one was dropped.
/// Catches a closed conversation missing from the list, a read view with an input or an
/// answer, and a list that hides the count of the dropped.
#[test]
fn a_closed_conversation_is_read_only_from_the_list() {
    let (mut app, model, panel, mut cx) = ready_panel();
    let seen = emitted(&mut cx, &panel);
    note(&mut app, &model, "the first conversation".into());
    model.update(&mut app, |m, cx| m.close(cx));
    launch(&mut app, &model);
    // The current conversation has a permission card that waits.
    observe(
        &mut app,
        &model,
        &[include_str!("../../../../fixtures/s6/acp/permission-model.json").to_owned()],
    );
    cx.run_until_parked();
    assert!(cx.update(|w, cx| panel.update(cx, |p, cx| p.open_closed_list(w, cx))));
    let items = cx.update(|_, cx| {
        panel
            .read(cx)
            .closed_picker
            .as_ref()
            .unwrap()
            .picker
            .read(cx)
            .items()
            .to_vec()
    });
    let closed = cx.update(|_, cx| model.read(cx).closed_conversations());
    assert_eq!(items.len(), 1);
    assert_eq!(
        items[0].label.as_ref(),
        closed_row_text(hbs_ui::UiLanguage::Korean, &closed.conversations[0])
    );
    assert!(items[0].label.ends_with("UTC · 턴 0"), "{}", items[0].label);
    // The current conversation's redacted chip, drawn in the current view only.
    let keys: Arc<[SharedString]> = Arc::from(["address".into()]);
    cx.update(|_, cx| {
        panel.update(cx, |p, cx| {
            p.attachment_labels(
                vec![AttachmentChoice {
                    id: hbs_assist::AttachmentId(1),
                    name: "example.bench.toml".into(),
                    redacted: true,
                    selected: true,
                    revision: None,
                    hidden: Some(keys),
                    step: None,
                    unopened: None,
                    stale: false,
                    carried: None,
                }],
                cx,
            )
        })
    });
    assert!(drawn(&mut cx, "가린 필드 · address"));
    cx.update(|w, cx| {
        panel.update(cx, |p, cx| {
            p.show_closed(closed.conversations[0].clone(), w, cx)
        })
    });
    let head = reading_text(hbs_ui::UiLanguage::Korean, &closed.conversations[0]);
    assert!(
        head.starts_with("닫은 대화 · 읽기 전용 · Claude · "),
        "{head}"
    );
    assert!(drawn(&mut cx, "지금 대화로"));
    assert!(drawn(&mut cx, "the first conversation"));
    assert!(
        cx.debug_bounds(status_selector(hbs_ui::icons::Icon::Info, &head))
            .is_some()
    );
    assert!(
        cx.debug_bounds(status_selector(
            hbs_ui::icons::Icon::Warning,
            "지금 대화 · 사람의 답을 기다림 · 1건"
        ))
        .is_some()
    );
    assert!(cx.debug_bounds("text:보내기").is_none());
    assert!(cx.debug_bounds("text:가린 필드 · address").is_none());
    assert!(cx.debug_bounds("text:메시지를 입력하세요…").is_none());
    assert!(cx.debug_bounds("permission-card-0").is_none());
    key(&mut cx, "shift-alt-a");
    key(&mut cx, "shift-alt-x");
    assert!(seen.borrow().is_empty(), "{:?}", seen.borrow());
    // Back to the current conversation.
    cx.update(|w, cx| panel.update(cx, |p, cx| p.show_current(w, cx)));
    assert!(!drawn(&mut cx, "the first conversation"));
    assert!(cx.update(|_, cx| panel.read(cx).reading().is_none()));
    // Eight more closed: the first is dropped and counted.
    for n in 0..8 {
        note(&mut app, &model, format!("conversation {n}"));
        model.update(&mut app, |m, cx| m.close(cx));
        launch(&mut app, &model);
    }
    assert!(cx.update(|w, cx| panel.update(cx, |p, cx| p.open_closed_list(w, cx))));
    let items = cx.update(|_, cx| {
        panel
            .read(cx)
            .closed_picker
            .as_ref()
            .unwrap()
            .picker
            .read(cx)
            .items()
            .to_vec()
    });
    assert_eq!(items.len(), 9);
    assert_eq!(items[8].label.as_ref(), "버린 닫은 대화 1개");
    assert!(items[8].disabled_reason.is_some());
    assert_eq!(
        dropped_closed_text(hbs_ui::UiLanguage::English, 1),
        "1 closed conversation dropped"
    );
}

/// ACC-7.48 (the new conversation's launch): while the review still proposes something, the
/// launch confirmation says how many unreviewed proposals the launch discards; without one it
/// says nothing of it. Catches a launch that discards proposals without a word.
#[test]
fn the_launch_says_how_many_unreviewed_proposals_it_discards() {
    use hbs_assist::{AttachmentId, ReviewFile, ReviewSnapshot, proposal::ReviewRefusal};
    let (mut app, model, _panel, mut cx) = ready_panel();
    let line = || {
        Agent::Claude
            .resolve(AgentInputs::<()> {
                claude: Ok(Path::new(r"C:\EXAMPLE").join("example.exe")),
                copilot: Err(()),
                codex: Err::<CodexPaths, _>(()),
                local_app_data: Err(()),
            })
            .unwrap()
    };
    model.update(&mut app, |m, cx| {
        m.close(cx);
        m.ask_to_launch(line(), cx).unwrap();
    });
    let discard = status_selector(
        hbs_ui::icons::Icon::Warning,
        "검토하지 않은 제안 1개를 버림",
    );
    assert!(drawn(&mut cx, "띄우기"));
    assert!(cx.debug_bounds(discard).is_none());
    model.update(&mut app, |m, cx| {
        m.dismiss_launch(cx);
        let shown = m.review();
        let review = ReviewSnapshot::prepare(vec![ReviewFile {
            id: AttachmentId(1),
            name: "example.hbt".into(),
            comparison: Err(ReviewRefusal::Stale),
        }]);
        assert!(m.publish_review(&shown, review, cx));
        m.ask_to_launch(line(), cx).unwrap();
    });
    assert!(drawn(&mut cx, "띄우기"));
    assert!(cx.debug_bounds(discard).is_some());
    assert_eq!(
        discard_text(hbs_ui::UiLanguage::English, 2),
        "2 unreviewed proposals are discarded"
    );
    assert_eq!(
        discard_text(hbs_ui::UiLanguage::English, 1),
        "1 unreviewed proposal is discarded"
    );
}
