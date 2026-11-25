use super::*;
use gpui::{
    EntityInputHandler, KeyDownEvent, Keystroke, PlatformInput, TestAppContext, VisualTestContext,
    px, size,
};
use hbs_assist::{AgentInputs, CodexPaths};
use std::{cell::RefCell, path::Path, rc::Rc};
fn key(cx: &mut VisualTestContext, key: &'static str) {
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
        (hbs_ui::UiLanguage::English, "Unknown"),
        (hbs_ui::UiLanguage::Korean, "알 수 없음"),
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
            assert!(
                panel
                    .read(cx)
                    .painted_text()
                    .iter()
                    .any(|s| s.as_ref() == expected)
            );
        });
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
fn ready_panel() -> (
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
fn drawn(cx: &mut VisualTestContext, text: &str) -> bool {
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
    assert!(drawn(&mut cx, "TAIL"));
    assert!(drawn(&mut cx, "answer line 60"));
    assert!(!drawn(&mut cx, "answer line 01"));
    // The over-long line went on in a second row of its own.
    assert!(drawn(&mut cx, &"x".repeat(72)));
    // From the keyboard: the first row, then page by page to the end.
    let history = cx.update(|_, cx| panel.read(cx).history_focus.clone());
    cx.update(|w, cx| w.focus(&history, cx));
    key(&mut cx, "home");
    assert!(drawn(&mut cx, "에이전트"));
    assert!(drawn(&mut cx, "answer line 01"));
    assert!(!drawn(&mut cx, "TAIL"));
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

/// FR-UXB-16: a permission card says what the tool is and what it acts on: its title, its
/// kind and each location, then its call id. What the agent did not say is said to be unsaid.
/// Catches a card of a bare `toolu_…` id.
#[test]
fn a_permission_card_shows_the_tool_title_kind_and_targets() {
    let (mut app, model, panel, mut cx) = ready_panel();
    model.update(&mut app, |m, cx| {
        let turn = m.begin_prompt("example".into(), cx).unwrap();
        let mut decoder = hbs_assist::acp::ReplayDecoder::new("example".into());
        for request in [
            include_str!("../../../fixtures/s6/acp/titled-permission.json").to_owned(),
            include_str!("../../../fixtures/s6/acp/id-only-permission.json")
                .replace("sample", "example"),
        ] {
            let event = decoder.event(&request).unwrap();
            m.observe_turn(
                &turn,
                &hbs_assist::acp::DisplayEvent::decode(Arc::new(event)),
                cx,
            );
        }
    });
    cx.update(|w, cx| {
        panel.update(cx, |_, cx| cx.notify());
        w.refresh();
    });
    cx.run_until_parked();
    cx.update(|w, cx| w.draw(cx).clear(cx));
    let drawn = panel.read_with(&cx, |p, _| p.painted_text());
    for line in [
        "Edit example.hbt",
        "종류 · edit",
        r"대상 · C:\EXAMPLE\copies\example.hbt",
        r"대상 · C:\EXAMPLE\copies\example.dut.toml",
        "도구 호출 · toolu_EXAMPLE",
        "종류 · 에이전트가 알리지 않음",
        "대상 · 에이전트가 알리지 않음",
        "도구 호출 · example",
    ] {
        assert!(
            drawn.iter().any(|t| t.as_ref() == line),
            "{line}: {drawn:?}"
        );
    }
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
