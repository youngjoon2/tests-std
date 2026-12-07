use super::*;
use gpui::{
    EntityInputHandler, KeyDownEvent, Keystroke, PlatformInput, TestAppContext, VisualTestContext,
    px, size,
};
use hbs_assist::{AgentInputs, CodexPaths};
use std::{cell::RefCell, path::Path, rc::Rc};

/// Binds the conversation's default keys as the assembly's apply function builds them
/// (contract change KEY-C).
fn install_keymap(cx: &mut App) {
    let bindings: Vec<gpui::KeyBinding> = CONVERSATION_KEYS
        .iter()
        .map(|(id, keys, _)| key_binding(id, keys, CONTEXT, cx).unwrap())
        .collect();
    cx.bind_keys(bindings);
}
pub(crate) fn key(cx: &mut VisualTestContext, key: &'static str) {
    cx.update(|window, cx| {
        window.dispatch_event(
            PlatformInput::KeyDown(KeyDownEvent {
                keystroke: Keystroke::parse(key).unwrap(),
                is_held: false,
                prefer_character_input: false,
            }),
            cx,
        );
    });
    cx.run_until_parked();
}

#[test]
fn korean_composition_enter_and_shift_enter_leave_only_the_explicit_submit() {
    let mut app = TestAppContext::single();
    app.update(|cx| {
        hbs_ui::install_text_input_keymap(cx).unwrap();
        install_keymap(cx);
    });
    let model = app.new(Assist::new);
    let root = Path::new(r"C:\EXAMPLE");
    let line = Agent::Claude
        .resolve(AgentInputs::<()> {
            claude: Ok(root.join("example.exe")),
            copilot: Err(()),
            codex: Err::<CodexPaths, _>(()),
            local_app_data: Err(()),
        })
        .unwrap();
    model.update(&mut app, |a, cx| {
        let t = a.ask_to_launch(line, cx).unwrap();
        a.accept_launch(&t, cx).unwrap();
        assert!(a.opened(&t, cx));
    });
    let sender = model.clone();
    let window = app.open_window(size(px(620.), px(720.)), move |w, cx| {
        let appearance = cx.new(|cx| UiAppearance::defaults(w, cx));
        appearance.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        ConversationPanel::new(sender, appearance, w, cx)
    });
    let panel = window.root(&mut app).unwrap();
    let mut cx = VisualTestContext::from_window(window.into(), &app);
    for (lang, expected) in [
        (hbs_ui::UiLanguage::English, "Usage · Unknown"),
        (hbs_ui::UiLanguage::Korean, "사용량 · 알 수 없음"),
    ] {
        cx.update(|w, cx| {
            let appearance = panel.read(cx).appearance.clone();
            appearance.update(cx, |a, cx| {
                let font = hbs_ui::metrics::FontSize::new(14).unwrap();
                a.set_fonts(font, font, cx);
                a.set_language(lang, cx);
            });
            panel.update(cx, |_, cx| cx.notify());
            w.refresh();
        });
        cx.run_until_parked();
        cx.update(|w, cx| {
            w.draw(cx).clear(cx);
            assert!(
                panel
                    .read(cx)
                    .painted_text()
                    .iter()
                    .any(|s| s.as_ref() == expected)
            );
        });
        assert!(cx.debug_bounds(HISTORY_SELECTOR).unwrap().size.height > px(0.));
    }
    // Submit a multiline edit to the actual attachment picker's text input.
    let refused = Rc::new(RefCell::new(Vec::new()));
    let seen_refusal = refused.clone();
    cx.update(|w, cx| {
        let watched = panel.clone();
        panel.update(cx, |p, cx| {
            cx.subscribe(&watched, move |_, _, event: &ConversationAction, _| {
                if let ConversationAction::Rejected(reason) = event {
                    seen_refusal.borrow_mut().push(reason.host_message());
                }
            })
            .detach();
            p.attachment_choices(Arc::from([]), w, cx);
        });
        let picker = panel
            .read(cx)
            .attachment_picker
            .as_ref()
            .unwrap()
            .picker
            .clone();
        let query = picker.read(cx).input();
        query.update(cx, |v, cx| {
            v.replace_text_in_range(None, "two\nlines", w, cx)
        });
    });
    cx.run_until_parked();
    let reasons = refused.borrow();
    assert_eq!(reasons.len(), 1);
    assert_eq!(
        reasons[0].text(hbs_assist::Language::English),
        "Input requires a single line"
    );
    assert_eq!(
        reasons[0].text(hbs_assist::Language::Korean),
        "줄바꿈은 넣을 수 없음"
    );
    key(&mut cx, "escape");
    let sent = Rc::new(RefCell::new(Vec::<SharedString>::new()));
    let seen = sent.clone();
    let input = cx.update(|window, cx| {
        let input = panel.read(cx).input();
        let watched = panel.clone();
        panel.update(cx, |_, cx| {
            cx.subscribe(&watched, move |_, _, event: &ConversationAction, _| {
                if let ConversationAction::Submit(text) = event {
                    seen.borrow_mut().push(text.clone());
                }
            })
            .detach()
        });
        input.read(cx).focus_handle(cx).focus(window, cx);
        input.update(cx, |a, cx| {
            a.replace_and_mark_text_in_range(None, "한", None, window, cx)
        });
        input
    });
    cx.run_until_parked();
    cx.update(|w, cx| w.draw(cx).clear(cx));
    key(&mut cx, "enter");
    assert!(sent.borrow().is_empty());
    cx.update(|w, cx| {
        assert_eq!(input.read(cx).value(), "");
        assert_eq!(input.read(cx).composition(), Some("한"));
        // The native IME owns Enter during preedit, then commits via this platform callback.
        input.update(cx, |a, cx| a.replace_text_in_range(None, "한", w, cx));
        assert_eq!(input.read(cx).value(), "한");
        assert!(input.read(cx).composition().is_none());
    });
    key(&mut cx, "shift-enter");
    assert!(sent.borrow().is_empty());
    key(&mut cx, "enter");
    assert_eq!(sent.borrow().as_slice(), &[SharedString::from("한\n")]);
}

#[test]
fn unavailable_paths_and_vendor_login_have_a_painted_reason_in_both_languages() {
    use hbs_assist::{Caption, HostMessage};
    let mut app = TestAppContext::single();
    let model = app.new(Assist::new);
    model.update(&mut app, |m, cx| {
        m.set_agent_availability(
            [
                Some(HostMessage::new(Caption::new(
                    "agent path is empty",
                    "에이전트 경로가 비어 있음",
                ))),
                None,
                None,
            ],
            cx,
        );
        m.unavailable(HostMessage::login(Agent::Codex, None), cx);
    });
    let window = app.open_window(size(px(820.), px(720.)), move |w, cx| {
        let appearance = cx.new(|cx| UiAppearance::defaults(w, cx));
        ConversationPanel::new(model, appearance, w, cx)
    });
    let panel = window.root(&mut app).unwrap();
    let mut cx = VisualTestContext::from_window(window.into(), &app);
    for (lang, missing, login) in [
        (
            hbs_ui::UiLanguage::English,
            "Unavailable (agent path is empty)",
            "Unavailable (vendor CLI login required)",
        ),
        (
            hbs_ui::UiLanguage::Korean,
            "쓸 수 없음(에이전트 경로가 비어 있음)",
            "쓸 수 없음(벤더 CLI에서 로그인 필요)",
        ),
    ] {
        cx.update(|w, cx| {
            let appearance = panel.read(cx).appearance.clone();
            appearance.update(cx, |a, cx| a.set_language(lang, cx));
            panel.update(cx, |_, cx| cx.notify());
            w.refresh();
        });
        cx.run_until_parked();
        cx.update(|w, cx| {
            w.draw(cx).clear(cx);
            let drawn = panel.read(cx).painted_text();
            for required in [missing, login] {
                assert!(drawn.iter().any(|t| t.as_ref() == required), "{drawn:?}");
            }
        });
    }
}

#[test]
fn permission_keys_use_the_focused_card_when_two_requests_are_pending() {
    let mut app = TestAppContext::single();
    app.update(install_keymap);
    let model = app.new(Assist::new);
    let line = Agent::Claude
        .resolve(AgentInputs::<()> {
            claude: Ok(Path::new(r"C:\EXAMPLE\example.exe").into()),
            codex: Err(()),
            copilot: Err(()),
            local_app_data: Err(()),
        })
        .unwrap();
    let (first, second) = model.update(&mut app, |m, cx| {
        let ticket = m.ask_to_launch(line, cx).unwrap();
        m.accept_launch(&ticket, cx).unwrap();
        m.opened(&ticket, cx);
        let turn = m.begin_prompt("example".into(), cx).unwrap();
        let mut decoder = hbs_assist::acp::ReplayDecoder::new("example".into());
        let requests = include_str!("../../../fixtures/s6/acp/two-cards.jsonl");
        for request in requests.lines() {
            let event = decoder.event(request).unwrap();
            m.observe_turn(
                &turn,
                &hbs_assist::acp::DisplayEvent::decode(Arc::new(event)),
                cx,
            );
        }
        let frame = m.conversation();
        (frame.permissions[0].token, frame.permissions[1].token)
    });
    let window = app.open_window(size(px(640.), px(720.)), move |w, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(w, cx));
        ConversationPanel::new(model, look, w, cx)
    });
    let panel = window.root(&mut app).unwrap();
    let mut cx = VisualTestContext::from_window(window.into(), &app);
    let decisions = Rc::new(RefCell::new(Vec::new()));
    cx.update(|w, cx| {
        let out = decisions.clone();
        panel.update(cx, |_, cx| {
            cx.subscribe(
                &panel,
                move |_, _, event: &ConversationAction, _| match event {
                    ConversationAction::Reject(token) => out.borrow_mut().push((*token, None)),
                    ConversationAction::Select(token, id) => {
                        out.borrow_mut().push((*token, Some(id.clone())))
                    }
                    _ => (),
                },
            )
            .detach()
        });
        panel.read(cx).permission_focus[&second][0]
            .clone()
            .focus(w, cx);
    });
    key(&mut cx, "shift-alt-a");
    cx.update(|w, cx| {
        panel.read(cx).permission_focus[&first][0]
            .clone()
            .focus(w, cx)
    });
    key(&mut cx, "shift-alt-x");
    assert_eq!(
        *decisions.borrow(),
        [(second, Some("yes".into())), (first, None)]
    );
}

/// The panel's model in the Ready phase and a window drawing the panel, in Korean.
pub(crate) fn ready_panel() -> (
    TestAppContext,
    gpui::Entity<Assist>,
    gpui::Entity<ConversationPanel>,
    VisualTestContext,
) {
    let mut app = TestAppContext::single();
    app.update(|cx| {
        hbs_ui::install_text_input_keymap(cx).unwrap();
        install_keymap(cx);
    });
    let model = app.new(Assist::new);
    let line = Agent::Claude
        .resolve(AgentInputs::<()> {
            claude: Ok(Path::new(r"C:\EXAMPLE").join("example.exe")),
            copilot: Err(()),
            codex: Err::<CodexPaths, _>(()),
            local_app_data: Err(()),
        })
        .unwrap();
    model.update(&mut app, |a, cx| {
        let t = a.ask_to_launch(line, cx).unwrap();
        a.accept_launch(&t, cx).unwrap();
        assert!(a.opened(&t, cx));
    });
    let sender = model.clone();
    let window = app.open_window(size(px(620.), px(720.)), move |w, cx| {
        let appearance = cx.new(|cx| UiAppearance::defaults(w, cx));
        appearance.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        ConversationPanel::new(sender, appearance, w, cx)
    });
    let panel = window.root(&mut app).unwrap();
    let mut cx = VisualTestContext::from_window(window.into(), &app);
    cx.update(|w, cx| w.draw(cx).clear(cx));
    (app, model, panel, cx)
}
fn note(app: &mut TestAppContext, model: &gpui::Entity<Assist>, text: String) {
    model.update(app, |a, cx| {
        a.host_note(
            hbs_assist::Caption::new("Agent", "에이전트"),
            hbs_assist::HostMessage::render(move |_| text.clone()),
            cx,
        )
    });
}
pub(crate) fn drawn(cx: &mut VisualTestContext, text: &str) -> bool {
    cx.run_until_parked();
    cx.update(|w, cx| w.draw(cx).clear(cx));
    let selector: &'static str = Box::leak(hbs_ui::text_selector(text).into_boxed_str());
    cx.debug_bounds(selector).is_some()
}

/// FR-ALL-14, FR-GAP-8, FR-UXB-3: every line of a long answer can be reached and read, a
/// line longer than a row goes on in the next rows, and the history follows the newest row
/// unless the person scrolled up.
#[test]
fn a_long_answer_is_read_to_its_last_line_and_the_history_follows_the_newest_row() {
    let (mut app, model, panel, mut cx) = ready_panel();
    let answer = (1..=60)
        .map(|n| format!("answer line {n:02}"))
        .chain(std::iter::once(format!("{}{}", "x".repeat(72), "TAIL")))
        .collect::<Vec<_>>()
        .join("\n");
    note(&mut app, &model, answer);
    // The history follows the newest row: the answer's end is drawn, its start is not.
    assert!(drawn(&mut cx, &format!("{}TAIL", "x".repeat(72))));
    assert!(drawn(&mut cx, "answer line 60"));
    assert!(!drawn(&mut cx, "answer line 01"));
    // The logical line stays intact and wraps within the visible history width.
    let tail = cx
        .debug_bounds(
            "text:xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxTAIL",
        )
        .unwrap();
    let viewport = cx.debug_bounds(HISTORY_SELECTOR).unwrap();
    assert!(tail.size.width <= viewport.size.width);
    // From the keyboard: the first row, then page by page to the end.
    let history = cx.update(|_, cx| panel.read(cx).history_focus.clone());
    cx.update(|w, cx| w.focus(&history, cx));
    key(&mut cx, "home");
    // The host note keeps its own caption while Claude is the selected provider.
    assert!(drawn(&mut cx, "에이전트"));
    assert!(drawn(&mut cx, "answer line 01"));
    assert!(!drawn(&mut cx, &format!("{}TAIL", "x".repeat(72))));
    for _ in 0..3 {
        key(&mut cx, "pagedown");
    }
    assert!(drawn(&mut cx, "answer line 31"));
    // Scrolled up: a new row does not pull the view away from what the person reads.
    note(&mut app, &model, "a later note".into());
    assert!(drawn(&mut cx, "answer line 31"));
    assert!(!drawn(&mut cx, "a later note"));
    key(&mut cx, "end");
    assert!(drawn(&mut cx, "a later note"));
    // At the end again: the next row is followed.
    note(&mut app, &model, "the newest note".into());
    assert!(drawn(&mut cx, "the newest note"));
}

/// The model's turn in the panel of `ready_panel`, with the hand ACP messages `messages` seen.
pub(crate) fn observe(app: &mut TestAppContext, model: &gpui::Entity<Assist>, messages: &[String]) {
    model.update(app, |m, cx| {
        let turn = m.begin_prompt("example".into(), cx).unwrap();
        let mut decoder = hbs_assist::acp::ReplayDecoder::new("example".into());
        for message in messages {
            let event = decoder.event(message).unwrap();
            m.observe_turn(
                &turn,
                &hbs_assist::acp::DisplayEvent::decode(Arc::new(event)),
                cx,
            );
        }
    });
}
pub(crate) fn painted(
    cx: &mut VisualTestContext,
    panel: &gpui::Entity<ConversationPanel>,
) -> Vec<String> {
    cx.run_until_parked();
    cx.update(|w, cx| w.draw(cx).clear(cx));
    panel.read_with(cx, |p, _| {
        p.painted_text().iter().map(|t| t.to_string()).collect()
    })
}

/// FR-UXB-16: a permission card says what the tool is and what it acts on: its title, its
/// kind and each location, then its call id. What the agent did not say is said to be unsaid.
/// Catches a card of a bare `toolu_…` id. The cards are rows of the history, so each is read
/// where it is: the last at the history's end, the first from its start.
#[test]
fn a_permission_card_shows_the_tool_title_kind_and_targets() {
    let (mut app, model, panel, mut cx) = ready_panel();
    observe(
        &mut app,
        &model,
        &[
            include_str!("../../../fixtures/s6/acp/titled-permission.json").to_owned(),
            include_str!("../../../fixtures/s6/acp/id-only-permission.json")
                .replace("sample", "example"),
        ],
    );
    let drawn = painted(&mut cx, &panel);
    assert!(drawn.iter().any(|s| s == "권한 요청 · Edit example.hbt"));
    let history = panel.read_with(&cx, |panel, _| panel.history.clone());
    let (targets, tooltip) = history
        .iter()
        .find_map(|line| match line {
            HistoryLine::Card {
                targets, tooltip, ..
            } => Some((targets, tooltip)),
            _ => None,
        })
        .unwrap();
    assert_eq!(
        targets.as_str(),
        r"C:\EXAMPLE\copies\example.hbt, C:\EXAMPLE\copies\example.dut.toml"
    );
    assert!(tooltip.contains("종류 · edit") && tooltip.contains("도구 호출 · toolu_EXAMPLE"));
}

/// ux 8.1 and FR-UXB-16 (its second part): a pending permission card is drawn in the history at
/// its tool's place, right after the rows that report its tool call and before what came later,
/// inside the history region; its choices are buttons there. Once decided, it leaves the
/// history. Catches the card drawn under the history, apart from its tool.
#[test]
fn a_permission_card_is_drawn_in_the_history_at_its_tools_place() {
    let (mut app, model, panel, mut cx) = ready_panel();
    observe(
        &mut app,
        &model,
        &[
            include_str!("../../../fixtures/s6/acp/titled-tool-call.json").to_owned(),
            include_str!("../../../fixtures/s6/acp/titled-permission.json").to_owned(),
        ],
    );
    note(&mut app, &model, "a later note".into());
    cx.run_until_parked();
    cx.update(|w, cx| w.draw(cx).clear(cx));
    // In the history's rows: after the tool's last row (its request), before the later note.
    let lines = panel.read_with(&cx, |p, _| p.history.clone());
    let is_text = |line: &HistoryLine, words: &str| matches!(line, HistoryLine::Text { text, .. } if text.as_ref() == words);
    let tool = lines
        .iter()
        .position(|line| is_text(line, "toolu_EXAMPLE · Edit example.hbt"))
        .expect("the tool report precedes its card");
    let card = lines
        .iter()
        .position(|l| matches!(l, HistoryLine::Card { .. }))
        .unwrap_or_else(|| panic!("the card is not a row of the history: {lines:?}"));
    let later = lines
        .iter()
        .position(|l| is_text(l, "a later note"))
        .unwrap_or_else(|| panic!("no later row: {lines:?}"));
    assert!(tool < card && card < later, "{lines:?}");
    assert!(
        lines[card..later]
            .iter()
            .any(|l| matches!(l, HistoryLine::Card { count: 2, .. }))
    );
    // Drawn inside the history region, above the later note.
    let region = cx
        .debug_bounds(HISTORY_SELECTOR)
        .unwrap_or_else(|| panic!("the history region was not drawn"));
    let kind = cx
        .debug_bounds("text:권한 요청 · Edit example.hbt")
        .unwrap_or_else(|| panic!("the card's kind line was not drawn"));
    let note = cx
        .debug_bounds("text:a later note")
        .unwrap_or_else(|| panic!("the later note was not drawn"));
    assert!(
        kind.top() >= region.top() && kind.bottom() <= region.bottom(),
        "{kind:?} outside {region:?}"
    );
    assert!(kind.bottom() <= note.top(), "{kind:?} not above {note:?}");
    // Its choices are buttons with the agent's names, in the history too.
    let drawn = painted(&mut cx, &panel);
    assert!(
        drawn.iter().any(|t| t == "권한 요청 · Edit example.hbt"),
        "{drawn:?}"
    );
    for choice in ["text:Allow once", "text:Reject once"] {
        let button = cx
            .debug_bounds(choice)
            .unwrap_or_else(|| panic!("{choice} was not drawn"));
        assert!(
            button.top() >= region.top() && button.bottom() <= region.bottom(),
            "{choice}: {button:?} outside {region:?}"
        );
    }
    // Decided, the card leaves the history; the request row stays as the record.
    let token = model.read_with(&cx, |m, _| m.conversation().permissions[0].token);
    model.update(&mut app, |m, cx| {
        let turn = m.active_turn().unwrap();
        assert!(m.decide(&turn, token, "a", cx).is_some());
    });
    cx.run_until_parked();
    let lines = panel.read_with(&cx, |p, _| p.history.clone());
    assert!(
        !lines.iter().any(|l| matches!(l, HistoryLine::Card { .. })),
        "{lines:?}"
    );
    assert!(lines.iter().any(|l| is_text(l, "권한")));
}

/// ux 8.1 and FR-UXB-17 (its third part): once a turn left proposed changes, the bar right
/// above the input says what they change and opens their review; a file whose change could not
/// be compared is named apart, its lines not counted, and once nothing is proposed there is no
/// bar. Catches an input without the bar, and a refused file counted as changing 0 lines.
#[test]
fn the_change_summary_bar_counts_the_proposal_and_opens_its_review() {
    use hbs_assist::{
        AttachmentId, ReviewFile, ReviewSnapshot, ReviewSummary, proposal::ReviewRefusal,
    };
    let (mut app, model, panel, mut cx) = ready_panel();
    assert!(cx.debug_bounds("open-change-review-label").is_none());
    let review = ReviewSnapshot::prepare(vec![ReviewFile {
        id: AttachmentId(1),
        name: "example.hbt".into(),
        comparison: Err(ReviewRefusal::Stale),
    }]);
    model.update(&mut app, |m, cx| {
        let turn = m.begin_prompt("review".into(), cx).unwrap();
        assert!(m.finish_reviewed_turn(&turn, &hbs_assist::acp::StopReason::EndTurn, review, cx));
    });
    cx.simulate_resize(size(px(260.), px(720.)));
    cx.run_until_parked();
    cx.update(|w, cx| w.draw(cx).clear(cx));
    let action = cx.debug_bounds("open-change-review-label").unwrap();
    let input = cx.debug_bounds("text:메시지를 입력하세요…").unwrap();
    assert!(
        (action.left() - input.left()).abs() <= px(1.) && action.right() <= input.right(),
        "summary label {action:?}, message input border {input:?}"
    );
    let opened = Rc::new(RefCell::new(0));
    let seen = opened.clone();
    cx.update(|w, cx| {
        panel.update(cx, |_, cx| {
            cx.subscribe(&panel, move |_, _, e: &ConversationAction, _| {
                if matches!(e, ConversationAction::Review) {
                    *seen.borrow_mut() += 1;
                }
            })
            .detach()
        });
        panel.read(cx).buttons[4].clone().focus(w, cx);
    });
    key(&mut cx, "enter");
    assert_eq!(
        *opened.borrow(),
        1,
        "the bar's button did not open the review"
    );
    // The counted words, in both languages.
    let counted = ReviewSummary {
        files: 2,
        removed: 1,
        added: 2,
        uncounted: 1,
    };
    assert_eq!(
        summary_text(hbs_ui::UiLanguage::Korean, &counted),
        "변경 제안 · 파일 2개 · 줄 −1 +2 · 비교하지 못한 파일 1개(줄 수 세지 않음)"
    );
    assert_eq!(
        summary_text(hbs_ui::UiLanguage::English, &counted),
        "Proposed changes · 2 files · Lines −1 +2 · 1 file not compared (lines not counted)"
    );
    // Nothing proposed any more: no bar.
    model.update(&mut app, |m, cx| {
        let basis = m.review();
        assert!(m.reject_review(&basis, None, cx));
    });
    cx.update(|w, cx| w.draw(cx).clear(cx));
    assert!(cx.debug_bounds("open-change-review-label").is_none());
}

/// FR-UXB-10: the session's state words are drawn with an icon. Catches `에이전트 세션 닫힘`
/// and `에이전트 세션 여는 중` drawn as bare words.
#[test]
fn the_session_state_words_have_an_icon() {
    let mut app = TestAppContext::single();
    let model = app.new(Assist::new);
    let sender = model.clone();
    let window = app.open_window(size(px(620.), px(720.)), move |w, cx| {
        let appearance = cx.new(|cx| UiAppearance::defaults(w, cx));
        appearance.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        ConversationPanel::new(sender, appearance, w, cx)
    });
    let _panel = window.root(&mut app).unwrap();
    let mut cx = VisualTestContext::from_window(window.into(), &app);
    cx.run_until_parked();
    cx.update(|w, cx| w.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("status:info.svg:에이전트 세션 닫힘")
            .is_some(),
        "closed"
    );
    let line = Agent::Claude
        .resolve(AgentInputs::<()> {
            claude: Ok(Path::new(r"C:\EXAMPLE").join("example.exe")),
            copilot: Err(()),
            codex: Err::<CodexPaths, _>(()),
            local_app_data: Err(()),
        })
        .unwrap();
    model.update(&mut app, |a, cx| {
        let t = a.ask_to_launch(line, cx).unwrap();
        a.accept_launch(&t, cx).unwrap();
    });
    cx.run_until_parked();
    cx.update(|w, cx| w.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("status:refresh-cw.svg:에이전트 세션 여는 중")
            .is_some(),
        "opening"
    );
}

/// FR-UXB-32: the chip of a redacted copy names the fields it hides, in one word for one
/// thing (`가린`), and says when they could not be read. Catches `보호된 필드 생략` with no
/// field named, and `보호 필드 가림` in the list beside it.
#[test]
fn a_redacted_chip_names_its_hidden_fields() {
    let (_app, _model, panel, mut cx) = ready_panel();
    let chip = |hidden: Option<Arc<[SharedString]>>, redacted| AttachmentChoice {
        id: hbs_assist::AttachmentId(1),
        name: "example.dut.toml".into(),
        redacted,
        selected: true,
        revision: None,
        hidden,
        step: None,
        unopened: None,
        stale: false,
        carried: None,
    };
    let keys: Arc<[SharedString]> = Arc::from(["role".into(), "identify".into()]);
    assert_eq!(
        chip(Some(keys.clone()), true).hidden_text(hbs_ui::UiLanguage::Korean),
        Some("가린 필드 · role, identify".into())
    );
    assert_eq!(
        chip(Some(keys.clone()), true).hidden_text(hbs_ui::UiLanguage::English),
        Some("Hidden fields · role, identify".into())
    );
    assert_eq!(
        chip(None, true).hidden_text(hbs_ui::UiLanguage::Korean),
        Some("가린 필드 · 알 수 없음".into())
    );
    assert_eq!(
        chip(Some(Arc::from([])), false).hidden_text(hbs_ui::UiLanguage::Korean),
        None
    );
    cx.update(|_, cx| {
        panel.update(cx, |p, cx| {
            p.attachment_labels(vec![chip(Some(keys), true)], cx)
        })
    });
    assert!(drawn(&mut cx, "가린 필드 · role, identify"));
}

/// FR-GAP-18 (UC-6.2 flow 1, package FX-AI): a step range chip names its file, its test, its
/// step and its lines and its base revision; an unopened file's chip says it is read from disk
/// and where; a chip whose source changed shows `낡음` with its icon. The picker's list says
/// the same. Catches a step range drawn as `파일 전체`, a chip without its lines or its base,
/// an unopened file drawn as an open one, and a stale chip drawn as current.
#[test]
fn a_step_range_chip_shows_its_range_and_base_and_a_stale_one_says_so() {
    let (_app, _model, panel, mut cx) = ready_panel();
    let step = AttachmentChoice {
        id: hbs_assist::AttachmentId(1),
        name: "example.hbt".into(),
        redacted: false,
        selected: true,
        revision: Some("7".into()),
        hidden: Some(Arc::from([])),
        step: Some(StepLabel {
            test: "Review".into(),
            step: Some("Delay".into()),
            first: 4,
            last: 5,
        }),
        unopened: None,
        stale: false,
        carried: None,
    };
    let unopened = AttachmentChoice {
        id: hbs_assist::AttachmentId(2),
        name: "other.hbt".into(),
        step: None,
        unopened: Some("tests".into()),
        revision: Some("sha256:0123456789ab…".into()),
        selected: false,
        ..step.clone()
    };
    for (lang, range, file) in [
        (
            hbs_ui::UiLanguage::Korean,
            "step 범위 · test Review · step Delay · 4–5줄",
            "열지 않은 파일 · tests",
        ),
        (
            hbs_ui::UiLanguage::English,
            "Step range · test Review · step Delay · lines 4–5",
            "Unopened file · tests",
        ),
    ] {
        assert_eq!(step.step_text(lang).as_deref(), Some(range));
        assert_eq!(unopened.unopened_text(lang).as_deref(), Some(file));
        assert_eq!(unopened.step_text(lang), None);
        assert_eq!(step.unopened_text(lang), None);
    }
    let untitled = AttachmentChoice {
        step: Some(StepLabel {
            test: "Review".into(),
            step: None,
            first: 9,
            last: 9,
        }),
        ..step.clone()
    };
    assert_eq!(
        untitled.step_text(hbs_ui::UiLanguage::Korean).as_deref(),
        Some("step 범위 · test Review · step (제목 없음) · 9줄")
    );
    cx.update(|_, cx| {
        panel.update(cx, |p, cx| {
            p.attachment_labels(vec![step.clone(), unopened.clone()], cx)
        })
    });
    assert!(drawn(
        &mut cx,
        "step 범위 · test Review · step Delay · 4–5줄"
    ));
    assert!(drawn(&mut cx, "기준 판 7"));
    assert!(drawn(&mut cx, "열지 않은 파일 · tests"));
    assert!(drawn(&mut cx, "기준 판 sha256:0123456789ab…"));
    assert!(
        cx.debug_bounds(status_selector(hbs_ui::icons::Icon::Refresh, "낡음"))
            .is_none()
    );
    let stale = AttachmentChoice {
        stale: true,
        ..step.clone()
    };
    cx.update(|_, cx| panel.update(cx, |p, cx| p.attachment_labels(vec![stale.clone()], cx)));
    assert!(drawn(
        &mut cx,
        "step 범위 · test Review · step Delay · 4–5줄"
    ));
    assert!(
        cx.debug_bounds(status_selector(hbs_ui::icons::Icon::Refresh, "낡음"))
            .is_some()
    );
    // The list of the picker says the same of each row.
    cx.update(|w, cx| {
        panel.update(cx, |p, cx| {
            p.attachment_choices(Arc::from([stale, unopened]), w, cx)
        })
    });
    cx.run_until_parked();
    let details = cx.update(|_, cx| {
        let p = panel.read(cx);
        let picker = p.attachment_picker.as_ref().unwrap().picker.read(cx);
        picker
            .items()
            .iter()
            .map(|item| item.detail.as_ref().map(|d| d.to_string()))
            .collect::<Vec<_>>()
    });
    assert_eq!(
        details,
        [
            Some(
                "첨부됨 · 선택하여 제거 · step 범위 · test Review · step Delay · 4–5줄 · 낡음"
                    .to_owned()
            ),
            Some("열지 않은 파일 · tests".to_owned()),
        ]
    );
}

/// Package FX-AI2: a chip whose next request carries on with an earlier turn's copy says which
/// turn's copy it is beside its base revision, and `낡음` with its icon once the document
/// changed under that copy. Catches a carried copy drawn as a fresh one (no turn), the turn's
/// words in one language, and a stale carried copy drawn as current.
#[test]
fn a_chip_names_the_earlier_turns_copy_it_carries_and_says_when_it_is_stale() {
    let (_app, _model, panel, mut cx) = ready_panel();
    let whole = AttachmentChoice {
        id: hbs_assist::AttachmentId(1),
        name: "example.hbt".into(),
        redacted: false,
        selected: true,
        revision: Some("4".into()),
        hidden: Some(Arc::from([])),
        step: None,
        unopened: None,
        stale: false,
        carried: Some(CarriedCopy {
            turn: 2,
            stale: false,
        }),
    };
    assert_eq!(
        whole.carried_text(hbs_ui::UiLanguage::Korean).as_deref(),
        Some("2턴의 사본")
    );
    assert_eq!(
        whole.carried_text(hbs_ui::UiLanguage::English).as_deref(),
        Some("Copy of turn 2")
    );
    let fresh = AttachmentChoice {
        carried: None,
        ..whole.clone()
    };
    assert_eq!(fresh.carried_text(hbs_ui::UiLanguage::Korean), None);
    cx.update(|_, cx| panel.update(cx, |p, cx| p.attachment_labels(vec![whole.clone()], cx)));
    assert!(drawn(&mut cx, "2턴의 사본"));
    assert!(drawn(&mut cx, "기준 판 4"));
    assert!(
        cx.debug_bounds(status_selector(hbs_ui::icons::Icon::Refresh, "낡음"))
            .is_none()
    );
    let stale = AttachmentChoice {
        carried: Some(CarriedCopy {
            turn: 2,
            stale: true,
        }),
        ..whole
    };
    cx.update(|_, cx| panel.update(cx, |p, cx| p.attachment_labels(vec![stale], cx)));
    assert!(drawn(&mut cx, "2턴의 사본"));
    assert!(
        cx.debug_bounds(status_selector(hbs_ui::icons::Icon::Refresh, "낡음"))
            .is_some()
    );
    cx.update(|_, cx| panel.update(cx, |p, cx| p.attachment_labels(vec![fresh], cx)));
    assert!(!drawn(&mut cx, "2턴의 사본"));
}

/// The kit's status selector of a state line with `icon` and `words`.
pub(crate) fn status_selector(icon: hbs_ui::icons::Icon, words: &str) -> &'static str {
    Box::leak(format!("status:{}:{words}", icon.file_name()).into_boxed_str())
}

/// The index of the first history row of `panel` that `matches`.
pub(crate) fn history_row(
    cx: &mut VisualTestContext,
    panel: &gpui::Entity<ConversationPanel>,
    matches: impl Fn(&HistoryLine) -> bool,
) -> usize {
    panel.read_with(cx, |p, _| {
        p.history
            .iter()
            .position(&matches)
            .unwrap_or_else(|| panic!("no such history row: {:?}", p.history))
    })
}
pub(crate) fn clipboard(cx: &mut VisualTestContext) -> Option<String> {
    cx.read_from_clipboard().and_then(|item| item.text())
}

/// FX-UI2d (FR-UXB-13, the view's share): Ctrl+C copies the words of the chosen history row.
/// A row chosen with the keys or a click gives the whole body of its message, not the piece of
/// a line the row draws; a permission card's row gives the card's lines; with no row chosen
/// nothing is copied. Catches a history whose text cannot be copied (before FX-UI2d the
/// clipboard kept what it had).
#[test]
fn ctrl_c_copies_the_message_or_card_of_the_chosen_history_row() {
    let (mut app, model, panel, mut cx) = ready_panel();
    let answer = format!("first line\n{}TAIL", "x".repeat(72));
    note(&mut app, &model, answer.clone());
    note(&mut app, &model, "a later note".into());
    let history = cx.update(|_, cx| panel.read(cx).history_focus.clone());
    cx.update(|w, cx| w.focus(&history, cx));
    cx.write_to_clipboard(gpui::ClipboardItem::new_string("before".into()));
    key(&mut cx, "ctrl-c");
    assert_eq!(clipboard(&mut cx).as_deref(), Some("before"));
    // The keys choose the row of the over-long line's second piece, which the view follows.
    let tail = history_row(
        &mut cx,
        &panel,
        |l| matches!(l, HistoryLine::Text { text, .. } if text.ends_with("TAIL")),
    );
    key(&mut cx, "home");
    for _ in 0..tail {
        key(&mut cx, "down");
    }
    assert!(drawn(&mut cx, &format!("{}TAIL", "x".repeat(72))));
    assert!(cx.debug_bounds(HISTORY_CHOSEN_SELECTOR).is_some());
    key(&mut cx, "ctrl-c");
    assert_eq!(clipboard(&mut cx).as_deref(), Some(answer.as_str()));
    // A click chooses the row it lands on.
    assert!(drawn(&mut cx, "a later note"));
    let selector: &'static str = Box::leak(hbs_ui::text_selector("a later note").into_boxed_str());
    let bounds = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("the later note is drawn"));
    cx.simulate_click(bounds.center(), gpui::Modifiers::none());
    key(&mut cx, "ctrl-c");
    assert_eq!(clipboard(&mut cx).as_deref(), Some("a later note"));
    // A permission card's row gives the card.
    observe(
        &mut app,
        &model,
        &[include_str!("../../../fixtures/s6/acp/titled-permission.json").to_owned()],
    );
    painted(&mut cx, &panel);
    let card = history_row(&mut cx, &panel, |l| matches!(l, HistoryLine::Card { .. }));
    cx.update(|w, cx| w.focus(&history, cx));
    key(&mut cx, "home");
    for _ in 0..card {
        key(&mut cx, "down");
    }
    key(&mut cx, "ctrl-c");
    let expected = [
        "Edit example.hbt",
        "종류 · edit",
        r"대상 · C:\EXAMPLE\copies\example.hbt",
        r"대상 · C:\EXAMPLE\copies\example.dut.toml",
        "도구 호출 · toolu_EXAMPLE",
    ]
    .join("\n");
    assert_eq!(clipboard(&mut cx), Some(expected));
}

/// A ready panel alone in a window `height` pixels high with a history longer than any of these
/// windows, drawn: the bounds of its history and the height of one of its rows.
fn history_in_window_of(height: f32) -> (gpui::Bounds<gpui::Pixels>, gpui::Pixels) {
    let mut app = TestAppContext::single();
    app.update(|cx| {
        hbs_ui::install_text_input_keymap(cx).unwrap();
        install_keymap(cx);
    });
    let model = app.new(Assist::new);
    let line = Agent::Claude
        .resolve(AgentInputs::<()> {
            claude: Ok(Path::new(r"C:\EXAMPLE").join("example.exe")),
            copilot: Err(()),
            codex: Err::<CodexPaths, _>(()),
            local_app_data: Err(()),
        })
        .unwrap();
    model.update(&mut app, |a, cx| {
        let t = a.ask_to_launch(line, cx).unwrap();
        a.accept_launch(&t, cx).unwrap();
        assert!(a.opened(&t, cx));
    });
    for k in 0..60 {
        note(&mut app, &model, format!("note {k}"));
    }
    let sender = model.clone();
    let window = app.open_window(size(px(620.), px(height)), move |w, cx| {
        let appearance = cx.new(|cx| UiAppearance::defaults(w, cx));
        ConversationPanel::new(sender, appearance, w, cx)
    });
    let panel = window.root(&mut app).unwrap();
    let mut cx = VisualTestContext::from_window(window.into(), &app);
    cx.run_until_parked();
    cx.update(|w, cx| w.draw(cx).clear(cx));
    let row = cx.update(|_, cx| history_row_height(&panel.read(cx).appearance.read(cx).snapshot()));
    let bounds = cx
        .debug_bounds(HISTORY_SELECTOR)
        .unwrap_or_else(|| panic!("the history was not drawn at {height} px"));
    (bounds, row)
}

/// FX-UI3 (FR judgment 96 on the FX-AI request 2): the history takes the height its region
/// leaves after the panel's other rows, not a fixed 320 px: in a higher region it is higher by
/// exactly the difference, and the rows under it stay in the region; in a region too low for
/// them it keeps `HISTORY_ROWS_MIN` rows. Catches the fixed height of before FX-UI3 (the same
/// 320 px at every height, more than the auxiliary region's default 12rem holds) and a history
/// that takes the whole region over the rows under it.
#[test]
fn the_history_fills_the_height_its_region_leaves() {
    let (low, _) = history_in_window_of(400.);
    let (high, row) = history_in_window_of(900.);
    assert_eq!(
        high.size.height - low.size.height,
        px(500.),
        "{low:?} {high:?}"
    );
    assert!(high.size.height > px(320.), "{high:?}");
    assert!(low.size.height < px(320.), "{low:?}");
    assert!(high.bottom() < px(900.), "{high:?}");
    let (least, _) = history_in_window_of(60.);
    assert_eq!(
        least.size.height,
        row * HISTORY_ROWS_MIN as f32,
        "{least:?}"
    );
}

#[test]
fn attachment_overflow_paints_a_horizontal_thumb_and_only_the_visible_chips() {
    let (_app, _model, panel, mut view) = ready_panel();
    let copies = (0..160)
        .map(|i| AttachmentChoice {
            id: hbs_assist::AttachmentId(i),
            name: format!("document-{i}.hbt").into(),
            redacted: false,
            selected: true,
            revision: None,
            hidden: None,
            step: None,
            unopened: None,
            stale: false,
            carried: None,
        })
        .collect();
    view.update(|_, cx| panel.update(cx, |p, cx| p.attachment_labels(copies, cx)));
    assert!(drawn(&mut view, "document-0.hbt"));
    assert!(!drawn(&mut view, "document-159.hbt"));
    let thumb = view
        .update(|window, cx| {
            let style = panel.read(cx).appearance.read(cx).snapshot();
            window
                .painted_quads()
                .iter()
                .find(|quad| {
                    quad.background
                        == gpui::solid_background(
                            style
                                .theme
                                .color(hbs_ui::theme::Token::ScrollbarThumbBackground),
                        )
                        && quad.bounds.size.width > quad.bounds.size.height
                })
                .map(|quad| {
                    gpui::point(
                        px(quad.bounds.origin.x.0 / window.scale_factor() + 2.),
                        px(quad.bounds.origin.y.0 / window.scale_factor() - 3.),
                    )
                })
        })
        .expect("the attachment strip has a horizontal scroll thumb");
    view.simulate_event(gpui::ScrollEvent {
        position: thumb,
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(-1_000_000.), px(0.))),
        ..Default::default()
    });
    assert!(drawn(&mut view, "document-159.hbt"));
    assert!(!drawn(&mut view, "document-0.hbt"));
}

/// B-F3 and C-F17 of the independent review of FU3 (BB2-FIX-UI F13: the strip is measured again
/// when the attachments, the language or the size change): the attachment strip keeps its chips
/// in the frames drawn while it measures them again, and after a change of the language or the
/// size the chips are in the new language and as wide as their words. Catches a strip emptied
/// while it measures (no chip in the frame drawn right after a change), chip words left in the
/// language before, and chips that keep their width after a zoom (the first chip's words then
/// reach into the second).
#[test]
fn the_attachment_strip_keeps_its_chips_and_follows_the_language_and_the_size() {
    let (_app, _model, panel, mut view) = ready_panel();
    let copy = |i, name: &str, revision: Option<&str>| AttachmentChoice {
        id: hbs_assist::AttachmentId(i),
        name: name.to_owned().into(),
        redacted: false,
        selected: true,
        revision: revision.map(|r| r.to_owned().into()),
        hidden: None,
        step: None,
        unopened: None,
        stale: false,
        carried: None,
    };
    let copies = vec![copy(0, "a.hbt", Some("r7")), copy(1, "b.hbt", None)];
    view.update(|_, cx| panel.update(cx, |p, cx| p.attachment_labels(copies, cx)));
    assert!(drawn(&mut view, "기준 판 r7"));
    // The frame drawn right after a change, before the work that measures the chips runs.
    let at_once = |view: &mut VisualTestContext, text: &str| {
        view.update(|w, cx| w.draw(cx).clear(cx));
        let selector: &'static str = Box::leak(hbs_ui::text_selector(text).into_boxed_str());
        view.debug_bounds(selector).is_some()
    };
    let appearance = view.update(|_, cx| panel.read(cx).appearance.clone());
    view.update(|_, cx| {
        appearance.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::English, cx))
    });
    assert!(
        at_once(&mut view, "a.hbt"),
        "the chips while they are measured"
    );
    assert!(drawn(&mut view, "Base revision r7"));
    assert!(!drawn(&mut view, "기준 판 r7"));
    let size = |n| hbs_ui::metrics::FontSize::new(n).unwrap();
    view.update(|_, cx| appearance.update(cx, |a, cx| a.set_fonts(size(20), size(20), cx)));
    assert!(
        at_once(&mut view, "a.hbt"),
        "the chips while they are measured"
    );
    assert!(drawn(&mut view, "b.hbt"));
    let first = view.debug_bounds("text:Base revision r7").unwrap();
    let second = view.debug_bounds("text:b.hbt").unwrap();
    assert!(
        first.right() <= second.left(),
        "the first chip's words {first:?} reach the second chip's {second:?}"
    );
}

/// BB3-UI F8 (honesty 6: the strip is the attachments): the first attachment's chip is in the
/// frame drawn right after it is attached, before any background work runs; a chip removed from
/// three leaves in that frame and the two kept stay in it, side by side; a fourth and a fifth
/// attached at once are drawn at once too. Catches the empty strip until the measurement ended
/// and the removed chip left until the strip was measured again.
#[test]
fn the_attachment_strip_is_the_attachments_in_the_frame_after_a_change() {
    let (_app, _model, panel, mut view) = ready_panel();
    let copy = |i, name: &str| AttachmentChoice {
        id: hbs_assist::AttachmentId(i),
        name: name.to_owned().into(),
        redacted: false,
        selected: true,
        revision: None,
        hidden: None,
        step: None,
        unopened: None,
        stale: false,
        carried: None,
    };
    let at_once = |view: &mut VisualTestContext, text: &str| {
        view.update(|w, cx| w.draw(cx).clear(cx));
        let selector: &'static str = Box::leak(hbs_ui::text_selector(text).into_boxed_str());
        view.debug_bounds(selector)
    };
    let attach = |view: &mut VisualTestContext, copies: Vec<AttachmentChoice>| {
        view.update(|_, cx| panel.update(cx, |p, cx| p.attachment_labels(copies, cx)));
    };
    attach(&mut view, vec![copy(0, "first.hbt")]);
    assert!(
        at_once(&mut view, "first.hbt").is_some(),
        "the first chip at once"
    );
    attach(
        &mut view,
        vec![
            copy(0, "first.hbt"),
            copy(1, "second.hbt"),
            copy(2, "third.hbt"),
        ],
    );
    assert!(at_once(&mut view, "third.hbt").is_some());
    attach(&mut view, vec![copy(0, "first.hbt"), copy(2, "third.hbt")]);
    assert!(
        at_once(&mut view, "second.hbt").is_none(),
        "the removed chip left at once"
    );
    let first = at_once(&mut view, "first.hbt").expect("a kept chip");
    let third = at_once(&mut view, "third.hbt").expect("a kept chip");
    assert!(first.right() <= third.left(), "{first:?} {third:?}");
    attach(
        &mut view,
        vec![
            copy(0, "first.hbt"),
            copy(2, "third.hbt"),
            copy(3, "fourth.hbt"),
            copy(4, "fifth.hbt"),
        ],
    );
    assert!(at_once(&mut view, "fifth.hbt").is_some());
}

/// Package FU3-UI (owner check 3, the mock's `.permcard`: `padding: 8px 10px; gap: 8px`): a
/// pending permission card has its title, its targets and its buttons 8 DIP apart, 8 DIP in from
/// its top and 10 DIP from its side. Catches the 3.5 DIP gaps and the 7 DIP padding of before
/// (the buttons close under the text).
#[test]
fn a_permission_cards_lines_and_buttons_keep_the_mocks_spacing() {
    let (mut app, model, panel, mut cx) = ready_panel();
    observe(
        &mut app,
        &model,
        &[include_str!("../../../fixtures/s6/acp/titled-permission.json").to_owned()],
    );
    cx.run_until_parked();
    cx.update(|w, cx| w.draw(cx).clear(cx));
    let index = panel
        .read_with(&cx, |p, _| {
            p.history
                .iter()
                .position(|l| matches!(l, HistoryLine::Card { .. }))
        })
        .unwrap();
    let selector =
        |name: &str| -> &'static str { Box::leak(format!("{name}-{index}").into_boxed_str()) };
    let card = cx.debug_bounds(selector("permission-card")).unwrap();
    let title = cx
        .debug_bounds("text:권한 요청 · Edit example.hbt")
        .unwrap();
    let targets = cx.debug_bounds(selector("permission-targets")).unwrap();
    let choices = cx.debug_bounds(selector("permission-choices")).unwrap();
    let near = |a: gpui::Pixels, b: f32| (a - px(b)).abs() <= px(0.5);
    assert!(
        near(title.top() - card.top(), 8. + 1.),
        "{title:?} in {card:?}"
    );
    // The card's side inset is the inset step (package UXR-VIS).
    assert!(
        near(title.left() - card.left(), 12. + 1.),
        "{title:?} in {card:?}"
    );
    assert!(
        near(targets.top() - title.bottom(), 8.),
        "{targets:?} under {title:?}"
    );
    assert!(
        near(choices.top() - targets.bottom(), 8.),
        "{choices:?} under {targets:?}"
    );
}

mod uxr_w3n;
