//! The waiting and time signals of the status bar (package UXR-FLOW, review U4, U5, G14) and the
//! taskbar flash (ADR 0070 A.3): the idle limit, the pause limit and the waits for a person stay
//! in sight whichever panel is shown, a press goes to their panel and answers nothing, and the
//! flash is asked only while the main window is not active.

use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{Modifiers, TestAppContext};
use hbs_runs::{Known, PersonAsked, PersonLine, PersonWait};
use hbs_schema::{ClockName, Nanos, ScopeSeg, StepRef};
use hbs_shell::Region;
use hbs_station::{BenchIdleTime, BenchObservation, BenchPhase, fixtures::publish};
use hbstudio::{NextAction, StatusKind};

use crate::start::shell;
use crate::support::{AppHarness, ScratchApp};

fn start(cx: &mut TestAppContext, name: &str) -> (ScratchApp, AppHarness) {
    let scratch = ScratchApp::new(name);
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = AppHarness::start(cx, scratch.inputs_with_packs()).unwrap();
    h.settle();
    (scratch, h)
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

fn signals(h: &AppHarness) -> Vec<(StatusKind, String)> {
    h.status()
        .signals
        .iter()
        .map(|line| (line.kind, line.text.to_string()))
        .collect()
}

fn press(h: &mut AppHarness, selector: &'static str) {
    let mut main = h.main_window();
    main.draw();
    let bounds = main
        .cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is not drawn"));
    main.cx.simulate_click(bounds.center(), Modifiers::none());
    main.draw();
    drop(main);
    h.settle();
}

fn region(h: &AppHarness, region: Region) -> (bool, Option<String>) {
    let shell = shell(h);
    h.cx.read(|cx| {
        let state = &shell.read(cx).state().regions[region.index()];
        (state.open, state.active_panel.clone())
    })
}

/// An armed bench: the bench panel's countdown is the status bar's line too, and stays there
/// with the left area (the bench panel) closed; its press opens the bench panel. Within a minute
/// of the limit a notice says it once, with the bench panel as its next action. Catches a
/// countdown seen only in the bench panel, words of the status bar's own, a press that goes
/// elsewhere, and a warning repeated at each tick or never given.
#[gpui::test]
fn the_idle_limit_stays_in_the_status_bar_with_the_bench_panel_closed(cx: &mut TestAppContext) {
    let (scratch, mut h) = start(cx, "hbstudio-flow-idle");
    armed(&mut h, Duration::from_secs(300));
    let shown = signals(&h);
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert_eq!(shown[0].0, StatusKind::IdleLimit);
    let panel = h.read(|a, cx| {
        a.bench_panel()
            .unwrap()
            .read(cx)
            .countdown()
            .map(|c| c.text_in(hbs_ui::UiLanguage::Korean))
    });
    assert_eq!(Some(shown[0].1.clone()), panel);
    assert!(shown[0].1.starts_with("유휴 한계까지 약 "), "{shown:?}");
    let notices_before = h.read(|a, _| a.notices().len());
    let shell = shell(&h);
    h.main_window()
        .update(|w, cx| shell.update(cx, |s, cx| s.set_open(Region::Left, false, w, cx)));
    h.settle();
    assert!(!region(&h, Region::Left).0);
    assert_eq!(signals(&h).len(), 1, "the line stays with the panel closed");
    press(&mut h, "hbstudio-status-signals-line-0");
    assert_eq!(
        region(&h, Region::Left),
        (true, Some("hbstudio.panel.bench".to_owned()))
    );
    // Near the limit: one notice, with the bench panel as its next action.
    armed(&mut h, Duration::from_secs(30));
    armed(&mut h, Duration::from_secs(29));
    let notices: Vec<_> = h.read(|a, _| {
        a.notices()
            .notices()
            .skip(notices_before)
            .map(|(n, _)| (n.text.to_string(), n.action().cloned()))
            .collect()
    });
    assert_eq!(notices.len(), 1, "{notices:?}");
    assert!(
        notices[0].0.starts_with("유휴 한계까지 약 3"),
        "{notices:?}"
    );
    assert_eq!(notices[0].1, Some(NextAction::ShowBenchPanel));
    drop(h);
    scratch.finish();
}

/// A bench run held with its pause limit: the run panel's words are a line of the status bar,
/// whose press shows the run panel. Catches the warning seen only in the run panel.
#[gpui::test]
fn the_pause_limit_is_a_status_line_that_goes_to_the_run_panel(cx: &mut TestAppContext) {
    let (scratch, mut h) = start(cx, "hbstudio-flow-pause");
    let runs = h.read(|a, _| a.models().runs().unwrap().clone());
    let mut snapshot = hbs_runs::fixtures::paused_debug(true);
    Arc::make_mut(snapshot.current.as_mut().unwrap()).debug_received = Some(Instant::now());
    runs.update(&mut h.cx, |r, cx| {
        hbs_runs::fixtures::publish(r, snapshot, cx)
    });
    h.settle();
    let shown = signals(&h);
    let pause: Vec<_> = shown
        .iter()
        .filter(|(kind, _)| *kind == StatusKind::PauseLimit)
        .collect();
    assert_eq!(pause.len(), 1, "{shown:?}");
    assert!(
        pause[0]
            .1
            .starts_with("벤치 일시 정지 중 · 장비 전원 공급 중 · 일시 정지 한계"),
        "{shown:?}"
    );
    let at = shown
        .iter()
        .position(|(kind, _)| *kind == StatusKind::PauseLimit)
        .unwrap();
    let selector: &'static str =
        Box::leak(format!("hbstudio-status-signals-line-{at}").into_boxed_str());
    press(&mut h, selector);
    assert_eq!(
        region(&h, Region::Bottom),
        (true, Some(hbstudio::PANEL_RUN.to_owned()))
    );
    drop(h);
    scratch.finish();
}

/// The run's `ask` line waits for a person: the waiting line counts it and its press shows the
/// run panel, where the person answers; the press answers nothing (the wait stays, no answer is
/// sent). While the window is active no flash is asked; with the window inactive a new wait asks
/// one, and a run that ends asks one. Catches a wait shown only in its panel, a count that is not
/// the number of waits, a signal that answers, and a flash asked of an active window or not asked
/// of an inactive one.
#[gpui::test]
fn a_wait_for_a_person_is_counted_goes_to_its_panel_and_flashes_only_an_inactive_window(
    cx: &mut TestAppContext,
) {
    let (scratch, mut h) = start(cx, "hbstudio-flow-wait");
    let runs = h.read(|a, _| a.models().runs().unwrap().clone());
    let asking = |token: u64| {
        let mut snapshot = hbs_runs::fixtures::running();
        let run = Arc::make_mut(snapshot.current.as_mut().unwrap());
        let now = Instant::now();
        run.person = Some(Arc::new(PersonWait {
            asked: Arc::new(PersonAsked {
                run: "example".into(),
                token,
                line: Known::Known(PersonLine::Ask),
                step: StepRef {
                    input: hbs_schema::fixtures::digest('a'),
                    line: 8,
                    path: vec![ScopeSeg::File, ScopeSeg::Test(1)],
                },
                text: "Is the LED green?".into(),
                limit_ms: 60_000,
                at: (Known::Known(ClockName::Virtual), Nanos(0)),
                until: Nanos(60_000_000_000),
            }),
            received: now,
            deadline: Some(now + Duration::from_secs(60)),
            answering: None,
        }));
        snapshot
    };
    // Active window: the wait is shown and counted, no flash.
    h.main_window().update(|w, _| w.activate_window());
    h.settle();
    assert!(h.main_window().update(|w, _| w.is_window_active()));
    runs.update(&mut h.cx, |r, cx| {
        hbs_runs::fixtures::publish(r, asking(3), cx)
    });
    h.settle();
    let shown = signals(&h);
    let waiting: Vec<_> = shown
        .iter()
        .filter(|(kind, _)| *kind == StatusKind::Waiting)
        .collect();
    assert_eq!(waiting.len(), 1, "{shown:?}");
    assert_eq!(waiting[0].1, "사람의 답을 기다림 · 1건");
    assert_eq!(
        h.read(|a, _| a.taskbar_flashes()),
        0,
        "the window is active"
    );
    let at = shown
        .iter()
        .position(|(kind, _)| *kind == StatusKind::Waiting)
        .unwrap();
    let selector: &'static str =
        Box::leak(format!("hbstudio-status-signals-line-{at}").into_boxed_str());
    press(&mut h, selector);
    assert_eq!(
        region(&h, Region::Bottom),
        (true, Some(hbstudio::PANEL_RUN.to_owned()))
    );
    let still = runs.read_with(&h.cx, |r, _| {
        r.snapshot()
            .current
            .as_ref()
            .and_then(|run| run.person.clone())
            .map(|p| (p.asked.token, p.answering))
    });
    assert_eq!(still, Some((3, None)), "the signal answers nothing");
    // No wait, then a new one with the window inactive: one flash.
    runs.update(&mut h.cx, |r, cx| {
        hbs_runs::fixtures::publish(r, hbs_runs::fixtures::running(), cx)
    });
    h.settle();
    assert!(
        signals(&h)
            .iter()
            .all(|(kind, _)| *kind != StatusKind::Waiting)
    );
    h.main_window().cx.deactivate_window();
    runs.update(&mut h.cx, |r, cx| {
        hbs_runs::fixtures::publish(r, asking(4), cx)
    });
    h.settle();
    assert_eq!(h.read(|a, _| a.taskbar_flashes()), 1);
    // The run ends while the window is inactive: one more.
    runs.update(&mut h.cx, |r, cx| {
        hbs_runs::fixtures::publish(r, hbs_runs::fixtures::ended(), cx)
    });
    h.settle();
    assert_eq!(h.read(|a, _| a.taskbar_flashes()), 2);
    drop(h);
    scratch.finish();
}

/// Every state of judgment UXR-W 3 is a wait with its words and its panel, and the count is the
/// number of waits: the run's question, the five card states (허용 기다림, 무장 확인 기다림, 벤치
/// 실행 확인 기다림, 실행 전 확인 기다림, 마법사 기다림) and a permission card; a card that does
/// not wait (`수행 중`) is none. Catches a waiting state left out of the signal or counted twice.
#[test]
fn each_wait_for_a_person_is_a_signal_with_its_panel() {
    use hbs_assist::operate::{Approval, CardState};
    let cards = [
        CardState::AwaitingApproval,
        CardState::AwaitingArming(Approval::Asked),
        CardState::AwaitingBenchRun(Approval::Asked),
        CardState::AwaitingPreRun(Approval::Asked),
        CardState::AwaitingWizard(Approval::None),
        CardState::Performing(Approval::Asked),
    ];
    let waits = hbstudio::waits_in(
        hbs_ui::UiLanguage::Korean,
        Some("사람의 답을 기다림 · 질문"),
        cards.iter().enumerate().map(|(i, s)| (i as u64 + 1, s)),
        ["파일 쓰기"].into_iter(),
    );
    let conversation = "hbstudio.panel.conversation";
    assert_eq!(
        waits,
        vec![
            ("사람의 답을 기다림 · 질문".to_owned(), hbstudio::PANEL_RUN),
            ("조작 1 · 허용 기다림".to_owned(), conversation),
            ("조작 2 · 무장 확인 기다림".to_owned(), conversation),
            ("조작 3 · 벤치 실행 확인 기다림".to_owned(), conversation),
            ("조작 4 · 실행 전 확인 기다림".to_owned(), conversation),
            ("조작 5 · 마법사 기다림".to_owned(), conversation),
            ("권한 요청 · 파일 쓰기".to_owned(), conversation),
        ]
    );
    assert_eq!(
        hbstudio::waiting_text_in(hbs_ui::UiLanguage::Korean, waits.len()),
        "사람의 답을 기다림 · 7건"
    );
    assert_eq!(
        hbstudio::waiting_text_in(hbs_ui::UiLanguage::English, 1),
        "Awaiting operator answer · 1"
    );
}
