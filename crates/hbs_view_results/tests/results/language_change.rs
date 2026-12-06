//! Review I9 (ACC-7.25): a message the view said at an event follows the window's language.
use super::{Probe, draw, navigation::refused, show, with_input};
use gpui::{TestAppContext, VisualTestContext};
use hbs_view_results::ResultsEvent;
use std::{cell::RefCell, fs, rc::Rc};

/// A refused line answer is the message line, kept while the record is shown; after the
/// window's language changes it is said in the new language, and the assembly's notice carries
/// both. Catches the reason kept as the text of the language of the moment it came (the Korean
/// line still shown in English), and the language observer's remaking of the record's rows
/// wiping the line (`찾는 중`, then nothing).
#[gpui::test]
fn a_refused_line_answer_is_said_again_in_the_new_language(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-language");
    let file = root.join("source.hbt");
    let old = "첫 줄\n준비\n검사\n끝\n";
    fs::write(&file, old).unwrap_or_else(|e| panic!("{e}"));
    let (mut v, view, services, look) =
        crate::support::open_looking(cx, hbs_ui::UiLanguage::Korean);
    let probe = Probe::new(services.navigator(), &mut v);
    let notices = Rc::new(RefCell::new(Vec::new()));
    let sink = notices.clone();
    let _notices = v.update(|_, cx| {
        cx.subscribe(&view, move |_, event: &ResultsEvent, _| {
            let ResultsEvent::Notice(text) = event;
            sink.borrow_mut().push(text.clone());
        })
    });
    show(&mut v, &view, with_input(&file, old));
    v.update(|w, cx| view.update(cx, |r, cx| r.go_to(0, w, cx)))
        .unwrap_or_else(|e| panic!("{e:?}"));
    let number = probe.requests.borrow()[0].number;
    let reason = refused("Unavailable (open failed)", "쓸 수 없음(열기 실패)");
    probe.answer(number, Err(reason.clone()), &mut v);
    draw(&mut v);
    let message = |v: &mut VisualTestContext| {
        v.update(|_, cx| view.read(cx).frame().message.map(|m| m.to_string()))
    };
    assert_eq!(message(&mut v).as_deref(), Some("쓸 수 없음(열기 실패)"));
    assert_eq!(notices.borrow().as_slice(), [reason]);
    v.update(|_, cx| look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::English, cx)));
    draw(&mut v);
    assert_eq!(
        message(&mut v).as_deref(),
        Some("Unavailable (open failed)")
    );
    let painted = |v: &mut VisualTestContext, text: &str| {
        v.debug_bounds(Box::leak(hbs_ui::text_selector(text).into_boxed_str()))
            .is_some()
    };
    assert!(painted(&mut v, "Unavailable (open failed)"));
    assert!(!painted(&mut v, "쓸 수 없음(열기 실패)"));
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}
