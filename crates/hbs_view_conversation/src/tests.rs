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
