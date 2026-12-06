//! Review I9 (ACC-7.25): a notice the panel said at an event follows the window's language.
use super::*;
use hbs_schema::language::{Language, unavailable};
use hbs_view_command::{CommandError, CommandEvent};
use std::cell::RefCell;
use std::rc::Rc;

/// A refused apply is the panel's message line and the assembly's notice; after the window's
/// language changes the line is still there, in the new language, and the notice carries both
/// languages. Catches the reason kept as the text of the language of the moment it came, and
/// the language observer's state line wiping the notice (`명령 줄 아님`, then `Not a command
/// line`).
#[gpui::test]
fn a_refused_apply_is_said_again_in_the_new_language(cx: &mut TestAppContext) {
    let mut harness = open(cx, b"test First\n  wait 1 s\n");
    publish(&mut harness, PlanAnswer::NotACommand);
    let notices = Rc::new(RefCell::new(Vec::new()));
    let sink = notices.clone();
    let view = harness.view.clone();
    let _notices = harness.cx.update(|_, cx| {
        cx.subscribe(&view, move |_, event: &CommandEvent, _| {
            let CommandEvent::Notice(text) = event;
            sink.borrow_mut().push(text.clone());
        })
    });
    let refused = harness.update(|view, window, cx| view.apply_field(0, window, cx));
    let Err(CommandError::Unavailable(reason)) = refused else {
        panic!("{refused:?}");
    };
    harness.draw();
    let said = |language| unavailable(language, reason.text(language));
    assert_ne!(said(Language::Korean), said(Language::English));
    let message = |harness: &mut Harness<CommandView>| {
        harness.frame(|view, cx| view.frame(cx).message.map(|m| m.to_string()))
    };
    assert_eq!(message(&mut harness), Some(said(Language::Korean)));
    let [notice] = notices
        .borrow()
        .clone()
        .try_into()
        .unwrap_or_else(|n: Vec<_>| panic!("{n:?}"));
    assert_eq!(notice.korean, said(Language::Korean));
    assert_eq!(notice.english, said(Language::English));
    harness.set_language(hbs_ui::UiLanguage::English);
    harness.draw();
    assert_eq!(message(&mut harness), Some(said(Language::English)));
    harness.finish();
}
