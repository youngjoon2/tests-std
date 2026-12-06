//! Review I9 (ACC-7.25, package UXR-L2): a message made at an event follows a language change at
//! once and none of the language before stays, painted or held. The panels with such a message
//! through the assembly: the pack manager's message line, the status bar's message item and
//! signals line, the notice list while it is open, and the idle limit's notice.

use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::TestAppContext;
use hbs_runs::Known;
use hbs_station::{BenchIdleTime, BenchObservation, BenchPhase, PackOperation, fixtures::publish};
use hbs_ui::icons::Icon;
use hbs_view_packs::fixtures as form;
use hbs_workspace::Language;

use super::{painted, set_language};
use crate::start::shell;
use crate::support::{AppHarness, ScratchApp};

/// The app with the screen language `language`.
fn start(cx: &mut TestAppContext, name: &str, language: &str) -> (ScratchApp, AppHarness) {
    let scratch = ScratchApp::new(name);
    let settings = format!("language = '{language}'\n");
    scratch.write(&scratch.settings_file(), settings.as_bytes());
    let mut h = AppHarness::start(cx, scratch.inputs_with_packs()).unwrap();
    h.settle();
    (scratch, h)
}

/// Shows the panel `id` in the main window and draws it.
fn show(h: &mut AppHarness, id: &str) {
    let shell = shell(h);
    let mut main = h.main_window();
    main.update(|window, cx| shell.update(cx, |s, cx| s.activate_panel(id, false, window, cx)))
        .unwrap();
    main.draw();
}

/// An armed bench whose engine sample leaves `left` of the idle limit.
fn armed(h: &mut AppHarness, left: Duration) {
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    station.update(&mut h.cx, |s, cx| {
        let mut snapshot = (*s.snapshot()).clone();
        snapshot.bench.connection = Some(7);
        snapshot.bench.idle_received = Some(Instant::now());
        snapshot.bench.observation = Some(Arc::new(BenchObservation {
            session: 7,
            revision: Some(1),
            idle_time: Some(BenchIdleTime {
                observed_ns: 1_000,
                deadline_ns: 1_000 + u64::try_from(left.as_nanos()).unwrap(),
            }),
            closed: false,
            state: Known::Known(BenchPhase::Armed),
            fingerprint: Some("a".repeat(64)),
            devices: vec![],
            channels: vec![],
            permit: None,
            evidence: vec![],
            detail: None,
        }));
        publish(s, snapshot, cx);
    });
    h.settle();
}

/// The pack manager's refusal of a request (nothing typed: no absolute folder) is drawn in
/// Korean; after the switch to English the line is the English refusal and the Korean one is
/// neither painted nor held, and back. Catches the manager storing the message string of the
/// event's language again (`message: Option<SharedString>` set from the language of the press).
#[gpui::test]
fn the_pack_managers_message_line_follows_a_language_change(cx: &mut TestAppContext) {
    let (scratch, mut h) = start(cx, "lang-switch-packs", "ko");
    show(&mut h, "hbstudio.panel.packs");
    let packs = h.read(|a, _| a.packs_panel().unwrap());
    h.cx.update(|cx| packs.update(cx, |p, cx| form::activate(p, PackOperation::Install, cx)));
    h.settle();
    let held = |h: &AppHarness| h.read(|_, cx| form::message(packs.read(cx), cx));
    let korean = held(&h).expect("the refusal is shown");
    set_language(&mut h, Language::English);
    let english = held(&h).expect("the refusal is still shown");
    assert_ne!(english, korean);
    let mut main = h.main_window();
    main.draw();
    assert!(painted(&mut main, &english), "{english}");
    assert!(!painted(&mut main, &korean), "{korean}");
    drop(main);
    set_language(&mut h, Language::Korean);
    assert_eq!(held(&h), Some(korean.clone()));
    let mut main = h.main_window();
    main.draw();
    assert!(painted(&mut main, &korean), "{korean}");
    assert!(!painted(&mut main, &english), "{english}");
    drop(main);
    drop(h);
    scratch.finish();
}

/// The idle limit within a minute of its end in a Korean window: its notice, the message item
/// and the signals line are Korean. After the switch to English each is English and holds no
/// Korean: the notice in the log, the message item's line, the signals line and the notice
/// list's row, painted. With the list open, a switch back words its rows in Korean at once.
/// Catches the idle notice made from the panel's text of the moment again (`move |_|
/// text.clone()`), a message item not made again from the log, and a notice list that keeps the
/// rows it made when it opened.
#[gpui::test]
fn the_idle_limit_notice_the_message_item_and_the_notice_list_follow_a_language_change(
    cx: &mut TestAppContext,
) {
    let (scratch, mut h) = start(cx, "lang-switch-notices", "ko");
    armed(&mut h, Duration::from_secs(30));
    let newest = |h: &AppHarness| {
        h.read(|a, _| {
            a.notices()
                .notices()
                .last()
                .map(|(notice, _)| notice.text.to_string())
        })
    };
    let notice = newest(&h).expect("the idle limit's notice");
    assert!(notice.starts_with("유휴 한계까지 약 "), "{notice}");
    let message = h.status().message.expect("the message item shows it");
    assert!(
        message.text.starts_with("유휴 한계까지 약 "),
        "{}",
        message.text
    );
    let signal = h.status().signals[0].text.to_string();
    assert!(signal.starts_with("유휴 한계까지 약 "), "{signal}");

    set_language(&mut h, Language::English);
    let notice = newest(&h).expect("the idle limit's notice");
    assert!(notice.starts_with("About "), "{notice}");
    assert!(
        notice.ends_with(" s until idle limit · Engine clock"),
        "{notice}"
    );
    let message = h.status().message.expect("the message item shows it");
    assert!(message.text.starts_with("About "), "{}", message.text);
    let signal = h.status().signals[0].text.to_string();
    assert!(signal.starts_with("About "), "{signal}");
    for text in [&notice, &message.text.to_string(), &signal] {
        assert!(!text.contains("유휴 한계"), "{text}");
    }

    // The notice list, opened in English, then the language changed while it is open.
    let shell = shell(&h);
    let mut main = h.main_window();
    let ran = main
        .update(|w, cx| shell.update(cx, |s, cx| s.run_command("hbstudio.view.notices", w, cx)));
    assert_eq!(ran, Ok(()));
    drop(main);
    h.settle();
    let list = h.read(|a, _| a.notice_list()).expect("the notice list");
    let first_row = |h: &AppHarness| h.read(|_, cx| list.read(cx).rows()[0].text.to_string());
    assert_eq!(first_row(&h), notice);
    let row = |text: &str| format!("status:{}:{text}", Icon::Warning.file_name());
    let mut main = h.main_window();
    main.draw();
    let english_row: &'static str = Box::leak(row(&notice).into_boxed_str());
    assert!(main.cx.debug_bounds(english_row).is_some(), "{english_row}");
    drop(main);
    set_language(&mut h, Language::Korean);
    let korean = first_row(&h);
    assert!(korean.starts_with("유휴 한계까지 약 "), "{korean}");
    let mut main = h.main_window();
    main.draw();
    let korean_row: &'static str = Box::leak(row(&korean).into_boxed_str());
    assert!(main.cx.debug_bounds(korean_row).is_some(), "{korean_row}");
    assert!(main.cx.debug_bounds(english_row).is_none(), "{english_row}");
    drop(main);
    drop(h);
    scratch.finish();
}
