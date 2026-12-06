//! The palette's reasons of the debug commands, the answers of the way from a verdict row to
//! the source, the five buttons that name an operation, and the kit's and the shell's fixed
//! words against the declared pairs of `ux.md` 3.

use std::path::Path;
use std::sync::Arc;

use gpui::TestAppContext;
use hbs_schema::language::{StatusWord, unavailable};
use hbs_text::TextDocument;
use hbs_workspace::{Language, NavLineEvent};

use super::{assert_painted, hover, painted, painted_at, set_language};
use crate::scenario::{palette_query, shell, start_scenario};
use crate::support::{AppHarness, ScratchApp, WindowDriver};

/// The palette's line of a disabled row: `Unavailable (reason)`, from the declared pair.
fn reason_line(language: Language, reason: &str) -> String {
    unavailable(language, reason)
}

/// Catches a reason of a debug command in the palette drawn in Korean only (no source test
/// tab, no record position, not possible at the current debug position).
#[gpui::test]
fn the_palette_gives_the_debug_reasons_in_the_window_language(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("lang-palette-debug");
    let mut h = start_scenario(cx, &scratch, None);
    let breakpoint = hbs_shell::DEBUG_COMMANDS[2].2;
    let continue_ = hbs_shell::DEBUG_COMMANDS[0].2;
    let reasons = [
        [
            "no source test tab",
            "not possible at the current debug position",
            "no record position to step to",
        ],
        [
            "원문 테스트 탭 없음",
            "현재 디버그 위치에서 할 수 없는 동작",
            "진행할 기록 위치 없음",
        ],
    ];
    for (index, (language, kit)) in super::LANGUAGES.into_iter().enumerate() {
        let other = super::LANGUAGES[1 - index].0;
        set_language(&mut h, language);
        for (title, reason) in [breakpoint, continue_].into_iter().zip(0..) {
            palette_query(&mut h, title.text(kit));
            let mut main = h.main_window();
            main.draw();
            assert_painted(
                &mut main,
                &[&reason_line(language, reasons[index][reason])],
                &[&reason_line(other, reasons[1 - index][reason])],
            );
            main.key("escape");
        }
    }
    // With the results panel focused the step commands walk a stored record.
    for (index, (language, kit)) in super::LANGUAGES.into_iter().enumerate() {
        let other = super::LANGUAGES[1 - index].0;
        set_language(&mut h, language);
        let shell = shell(&h);
        let mut main = h.main_window();
        main.update(|window, cx| {
            shell.update(cx, |s, cx| {
                s.activate_panel(hbstudio::PANEL_RESULTS, true, window, cx)
            })
        })
        .unwrap();
        main.draw();
        drop(main);
        palette_query(&mut h, continue_.text(kit));
        let mut main = h.main_window();
        main.draw();
        assert_painted(
            &mut main,
            &[&reason_line(language, reasons[index][2])],
            &[&reason_line(other, reasons[1 - index][2])],
        );
        main.key("escape");
    }
    drop(h);
    scratch.finish();
}

/// One numbered request of the navigator for line `line` of the record `old` of `path`, and
/// its answer.
fn request(
    h: &mut AppHarness,
    path: &Path,
    old: &str,
    line: u32,
    language: Language,
) -> Result<(), Arc<str>> {
    let old = Arc::new(TextDocument::parse(old.as_bytes()).unwrap());
    let nav = h.read(|app, _| app.models().navigator().clone());
    let replies = h.record::<_, NavLineEvent>(&nav);
    let number = nav.update(&mut h.cx, |nav, cx| {
        nav.request_line(Arc::from(path), old, line, cx)
    });
    h.settle();
    let answers = replies.take();
    answers
        .iter()
        .find_map(|event| match event {
            NavLineEvent::Answered { number: id, result } if *id == number => Some(
                result
                    .clone()
                    .map(|_| ())
                    .map_err(|e| Arc::from(e.text(language))),
            ),
            _ => None,
        })
        .expect("an answer")
}

/// Catches an answer of the way from a verdict row to the source in Korean only: the line
/// is gone, the record has no such line, the comparison is over its limit, a newer request.
#[gpui::test]
fn the_way_from_a_verdict_to_the_source_answers_in_the_window_language(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("lang-verdict-source");
    let mut h = start_scenario(cx, &scratch, None);
    let changed = scratch.project_path("changed.hbt");
    scratch.write(&changed, b"kept\n");
    let large = scratch.project_path("large.hbt");
    scratch.write(&large, "a\n".repeat(2049).as_bytes());
    let no_line = ["The record has no such line", "기록에 해당 줄이 없음"];
    let limit = ["Comparison limit", "비교 한도"];
    for (index, (language, _)) in super::LANGUAGES.into_iter().enumerate() {
        set_language(&mut h, language);
        assert_eq!(
            request(&mut h, &changed, "gone\nkept\n", 1, language)
                .unwrap_err()
                .as_ref(),
            StatusWord::Gone.text(language)
        );
        assert_eq!(
            request(&mut h, &changed, "kept\n", 0, language)
                .unwrap_err()
                .as_ref(),
            no_line[index]
        );
        let over = request(&mut h, &large, &"b\n".repeat(2049), 1, language).unwrap_err();
        assert!(
            over.starts_with(&unavailable(language, limit[index])),
            "{over}"
        );
    }
    drop(h);
    scratch.finish();
}

fn monitor_more(main: &mut WindowDriver) {
    let trigger = main
        .cx
        .debug_bounds("shell-panel-menu-hbstudio.panel.monitor")
        .unwrap();
    main.cx
        .simulate_click(trigger.center(), gpui::Modifiers::none());
    main.draw();
}

fn check_manual_limit_menu(h: &mut AppHarness, language: Language, label: &str, other: &str) {
    use hbs_station::monitor::{MonitorSession, MonitorShown, MonitorSnapshot, RunMonitor};
    let panel = h.read(|a, _| a.monitor_panel().unwrap());
    let direct_open = |h: &AppHarness| {
        h.read(|_, cx| {
            panel
                .read(cx)
                .picker(hbs_view_monitor::MonitorPick::Device)
                .is_some()
        })
    };
    let mut main = h.main_window();
    assert!(!direct_open(h));
    assert!(main.cx.debug_bounds("manual-direct-icon").is_none());

    // The popup returns focus to its trigger. Open it again by keyboard and
    // choose the real action, then toggle the same form closed with the mouse.
    monitor_more(&mut main);
    assert_painted(&mut main, &[label], &[other]);
    main.key("escape");
    main.key("enter");
    assert!(main.cx.debug_bounds("menu-popup").is_some());
    main.key("home");
    main.key("enter");
    h.settle();
    assert!(
        direct_open(h),
        "the header action must open the device picker"
    );

    monitor_more(&mut main);
    let at = painted_at(&mut main, label).unwrap();
    main.cx.simulate_click(at.center(), gpui::Modifiers::none());
    main.draw();
    assert!(!direct_open(h), "the same action must close the picker");

    // A run's simulation monitor has no manual operations. Reopening the
    // same header must fetch the new reason without changing the form.
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    let original = h.read(|_, cx| station.read(cx).snapshot());
    station.update(&mut h.cx, |s, cx| {
        let mut state = (*original).clone();
        state.run_monitor = Some(Arc::new(RunMonitor {
            generation: state.generation,
            run: "00000001".into(),
            monitor: Arc::new(MonitorSnapshot {
                session: Some(MonitorSession::Run("00000001".into())),
                ..Default::default()
            }),
        }));
        state.monitor_shown = MonitorShown::Run;
        hbs_station::fixtures::publish(s, state, cx);
    });
    h.settle();
    let reason = unavailable(
        language,
        language.label(
            "no manual operation in a simulation session",
            "시뮬레이션 세션에는 수동 조작이 없음",
        ),
    );
    monitor_more(&mut main);
    let popup = main.cx.debug_bounds("menu-popup").unwrap();
    let right = Box::leak(format!("menu-note:{label}:{reason}").into_boxed_str());
    let note = main
        .cx
        .debug_bounds(right)
        .expect("reason in the header menu");
    assert!(popup.contains(&note.center()), "{label}: {reason}");
    let at = painted_at(&mut main, label).unwrap();
    main.cx.simulate_click(at.center(), gpui::Modifiers::none());
    main.draw();
    assert!(main.cx.debug_bounds("menu-popup").is_some());
    assert!(!direct_open(h), "the disabled action opened the form");
    main.key("escape");
    station.update(&mut h.cx, |s, cx| {
        hbs_station::fixtures::publish(s, (*original).clone(), cx);
    });
    h.settle();
}

/// Catches a button that names a state instead of its operation (ux.md 3, 7.1): the debug
/// toolbar's pause, the bench panel's preflight and the monitor's manual session limit. The
/// run settings' confirm button is checked in `hbs_view_run`.
#[gpui::test]
fn the_five_buttons_name_their_operation(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("lang-operation-buttons");
    let mut h = start_scenario(cx, &scratch, None);
    let runs = h.read(|a, _| a.models().runs().unwrap().clone());
    runs.update(&mut h.cx, |r, cx| {
        hbs_runs::fixtures::publish(r, hbs_runs::fixtures::paused_debug(false), cx)
    });
    h.settle();
    let shell = shell(&h);
    let show = |h: &mut AppHarness, panel: &str| {
        let shell = shell.clone();
        let mut main = h.main_window();
        main.update(|window, cx| {
            shell.update(cx, |s, cx| s.activate_panel(panel, false, window, cx))
        })
        .unwrap();
        main.draw();
    };
    let words = [
        ["Pause", "Run preflight", "Enter manual session limit"],
        ["일시 정지", "사전 점검 시작", "수동 세션 한계 입력"],
    ];
    for (index, (language, _)) in super::LANGUAGES.into_iter().enumerate() {
        set_language(&mut h, language);
        // The pause of a paused run is unavailable: its reason follows the operation's name.
        show(&mut h, hbstudio::PANEL_RUN);
        let panel = h.read(|a, _| a.run_panel().unwrap());
        let pause =
            h.cx.read(|cx| panel.read(cx).frame().debug.unwrap().actions[1].clone());
        let hbs_view_run::ActionState::Unavailable(reason) = pause else {
            panic!("the pause of a paused run is available");
        };
        let unavailable = unavailable(language, &reason);
        let tooltip = format!("{}  F6 · {unavailable}", words[index][0]);
        let mut main = h.main_window();
        let disabled = Box::leak(format!("debug-pause-unavailable:{unavailable}").into_boxed_str());
        assert!(main.cx.debug_bounds(disabled).is_some());
        hover(&mut main, "debug-pause-icon");
        assert!(painted(&mut main, &tooltip), "{tooltip}");
        assert!(painted(
            &mut main,
            StatusWord::PausedBreakpoint.text(language)
        ));
        drop(main);
        show(&mut h, "hbstudio.panel.bench");
        let mut main = h.main_window();
        let more = main
            .cx
            .debug_bounds("shell-panel-menu-hbstudio.panel.bench")
            .unwrap();
        main.cx
            .simulate_click(more.center(), gpui::Modifiers::none());
        main.draw();
        assert_painted(&mut main, &[words[index][1]], &[words[1 - index][1]]);
        main.key("escape");
        drop(main);
        show(&mut h, "hbstudio.panel.monitor");
        check_manual_limit_menu(&mut h, language, words[index][2], words[1 - index][2]);
    }
    drop(h);
    scratch.finish();
}

/// Catches a fixed word of the kit or the shell that is not its declared pair of `ux.md` 3
/// (decisions 86.12, 91.5): the kit and the shell do not depend on the schema crate, so the
/// pair is compared here, where both are known.
#[test]
fn the_kit_and_shell_fixed_words_are_the_declared_pairs() {
    use hbs_ui::editor::{
        FIND_UNAVAILABLE_NO_MATCH, FIND_UNAVAILABLE_NO_QUERY, FIND_UNAVAILABLE_SEARCHING,
        MARK_STALE_LABEL,
    };
    for (language, kit) in super::LANGUAGES {
        assert_eq!(MARK_STALE_LABEL.text(kit), StatusWord::Stale.text(language));
        assert_eq!(
            hbs_ui::tabs::TAB_DIRTY_TOOLTIP.text(kit),
            StatusWord::Unsaved.text(language)
        );
        for (phrase, reason) in [
            (
                FIND_UNAVAILABLE_NO_MATCH,
                kit.label("no matches", "일치 없음"),
            ),
            (
                FIND_UNAVAILABLE_SEARCHING,
                kit.label("searching", "찾는 중"),
            ),
            (
                FIND_UNAVAILABLE_NO_QUERY,
                kit.label("no search text", "검색어 없음"),
            ),
        ] {
            assert_eq!(phrase.text(kit), unavailable(language, reason));
        }
    }
}

/// Package UXR-VIS fix 1: the run panel's More menu holds the header's Stop and Rerun last (a
/// narrow header hides them there), and while they cannot run each is off with the words its
/// header button gives. Catches an entry that looks on and gives its reason only after a press.
#[gpui::test]
fn the_run_more_menu_gives_stop_and_rerun_the_buttons_reasons(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("uxr-run-more-reasons");
    let mut h = start_scenario(cx, &scratch, None);
    let shell = shell(&h);
    let mut main = h.main_window();
    main.update(|w, cx| {
        shell.update(cx, |s, cx| {
            s.activate_panel(hbstudio::PANEL_RUN, false, w, cx)
        })
    })
    .unwrap();
    main.draw();
    let panel = h.read(|a, _| a.run_panel()).unwrap();
    let frame = h.read(|_, cx| panel.read(cx).frame());
    let lang = hbs_ui::UiLanguage::English;
    let reasons = [
        ("Stop", "run-stop", frame.stop.as_ref()),
        ("Rerun last", "run-rerun", frame.rerun.as_ref()),
    ]
    .map(|(label, id, state)| {
        let reason =
            hbs_view_run::action_reason(lang, state).expect("no run: stop and rerun cannot run");
        // The header button is off with these words.
        let button = Box::leak(format!("{id}-unavailable:{reason}").into_boxed_str());
        assert!(main.cx.debug_bounds(button).is_some(), "{button}");
        (label, reason)
    });
    let trigger = main
        .cx
        .debug_bounds("shell-panel-menu-hbstudio.panel.run")
        .unwrap();
    main.cx
        .simulate_click(trigger.center(), gpui::Modifiers::none());
    main.draw();
    let popup = main.cx.debug_bounds("menu-popup").expect("the More menu");
    for (label, reason) in reasons {
        let note = Box::leak(format!("menu-note:{label}:{reason}").into_boxed_str());
        let note = main
            .cx
            .debug_bounds(note)
            .unwrap_or_else(|| panic!("{label} off with {reason}"));
        assert!(popup.contains(&note.center()), "{label}");
    }
    main.key("escape");
    drop(main);
    drop(h);
    scratch.finish();
}
