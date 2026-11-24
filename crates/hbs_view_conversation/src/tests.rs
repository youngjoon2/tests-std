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
