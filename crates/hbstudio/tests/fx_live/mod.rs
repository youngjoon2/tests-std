//! Package FX-LIVE (FR-GAP-5, FR-UXB-1; design 8 "실시간 들여다보기", UC-5.4 flow 2) through the
//! assembly. The real `hbs.exe` and `hbs-sim.exe` run a debug run of a test of the example's
//! board under the bounded supervisor, as `fx_simmon` does, with "pause before cleanup on
//! failure or error": the test holds the supply's output, the relay's contact and a capture
//! handle, keeps a `watch` and fails; held at the failure, the run panel shows what it holds with
//! the lines that took it, the watch armed, that the run has no target, and the role readings of
//! the run's monitor with the source `시뮬레이션`. While the run goes on, and once it ended, it
//! shows none of it.
use crate::{
    scenario as editor,
    support::{AppHarness, ScratchApp},
};
use gpui::{Entity, SharedString, TestAppContext};
use hbs_runs::{DebugState, Known, Phase, RunsEvent};
use hbs_station::StationEvent;
use hbs_ui::icons::Icon;
use hbs_workspace::NavTarget;
use hbstudio::{AppInputs, fixtures::part4 as hand};
use std::{
    cell::RefCell,
    collections::VecDeque,
    future::poll_fn,
    rc::Rc,
    sync::Arc,
    task::{Poll, Waker},
    time::Duration,
};

/// The example's board without its debugger: power, ignition and the console's banner within a
/// second, then the current (0.25 A) held against 0.5 A .. 1 A, which fails at line 14.
const SCRIPT: &str = "uses supply main\nuses relay ign\nuses console uart\n\ntest Live inspection\n  watch never uart.line contains \"PANIC\"\n  setup\n    main.set voltage=12V limit=2A\n    main.on\n  start uart.capture as log\n  ign.close\n    within 1 s\n      expect uart.line contains \"BOOT OK\"\n  expect main.current in 0.5 A .. 1 A\n  teardown\n    stop log\n    ign.open\n    main.off\n";
const FAILED_LINE: u32 = 14;

/// The events of an entity in order, awaited one at a time.
struct Events<E> {
    pending: Rc<RefCell<(VecDeque<E>, Option<Waker>)>>,
    _subscription: gpui::Subscription,
}
impl<E: Clone + 'static> Events<E> {
    fn watch<T: gpui::EventEmitter<E>>(h: &mut AppHarness, entity: &Entity<T>) -> Self {
        let pending = Rc::new(RefCell::new((VecDeque::new(), None::<Waker>)));
        let sink = pending.clone();
        let subscription = h.cx.update(|cx| {
            cx.subscribe(entity, move |_, event: &E, _| {
                let mut pending = sink.borrow_mut();
                pending.0.push_back(event.clone());
                if let Some(waker) = pending.1.take() {
                    waker.wake();
                }
            })
        });
        Self {
            pending,
            _subscription: subscription,
        }
    }
    async fn next(&self) -> E {
        poll_fn(|cx| {
            let mut pending = self.pending.borrow_mut();
            match pending.0.pop_front() {
                Some(event) => Poll::Ready(event),
                None => {
                    pending.1 = Some(cx.waker().clone());
                    Poll::Pending
                }
            }
        })
        .await
    }
}

// gpui advances virtual timers while parked; the real child's heartbeat needs them.
fn heartbeat(h: &mut AppHarness) {
    h.cx.executor()
        .advance_clock(Duration::from_millis(hbs_station::HEARTBEAT_INTERVAL_MS));
    h.settle();
}

fn launch(cx: &mut TestAppContext, scratch: &ScratchApp, inputs: AppInputs) -> AppHarness {
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs)
        .unwrap_or_else(|error| panic!("starting assembly: {error:?}"));
    h.settle();
    h.update(|a, cx| a.open_folder(scratch.project_root(), cx))
        .unwrap_or_else(|error| panic!("opening scratch project: {error:?}"));
    h.settle();
    h
}

/// Chooses the example's DUT profile from the palette, as a person does.
fn choose_dut(h: &mut AppHarness) {
    editor::run_title(h, "작업공간: DUT 프로필 고르기");
    h.main_window().draw();
    let shell = editor::shell(h);
    let picker = h.cx.read(|cx| {
        shell
            .read(cx)
            .finder()
            .unwrap_or_else(|| panic!("DUT picker did not open"))
    });
    crate::start::type_query(&mut h.main_window(), &picker, "ecu_a.dut.toml");
    editor::press(h, "enter");
    h.settle();
}

/// F4, the switch "pause before cleanup on failure or error" (the settings' last row, which
/// makes the run a debug run) and the confirmation.
fn start_held_on_failure(h: &mut AppHarness) {
    editor::press(h, "f4");
    h.main_window().draw();
    h.settle();
    editor::press(h, "home");
    editor::press(h, "enter");
    editor::press(h, "end");
    editor::press(h, "enter");
    let frame = h.read(|a, cx| a.run_settings().unwrap().read(cx).frame());
    assert!(frame.debug && frame.pause_on_failure);
    editor::press(h, "tab");
    editor::press(h, "enter");
}

fn inspection(h: &mut AppHarness) -> Arc<[(SharedString, Icon)]> {
    h.main_window().draw();
    h.read(|a, cx| a.run_panel().unwrap().read(cx).inspection())
}

fn texts(rows: &[(SharedString, Icon)]) -> Vec<String> {
    rows.iter().map(|(text, _)| text.to_string()).collect()
}

/// Whether the runs model's run is held now (the panel follows the model, and the test reads
/// the model's events after it).
fn halted_now(h: &AppHarness, runs: &Entity<hbs_runs::Runs>) -> bool {
    h.cx.read(|cx| {
        runs.read(cx).snapshot().current.as_ref().is_some_and(|r| {
            r.phase != Phase::Ended
                && r.debug
                    .as_deref()
                    .is_some_and(|d| matches!(&d.state, Known::Known(s) if s.is_halt()))
        })
    })
}

/// Acceptance 1 (the panel's share) and goal 3. The slips: a halt that shows only its place, a
/// held resource missing or without its line, the watch missing, a target made up for a run
/// without a debugger role, the run's values missing or with a bench source, an inspection drawn
/// while the run goes on or after it ended.
#[gpui::test]
async fn the_halt_shows_what_the_test_holds_its_watch_and_the_runs_values(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "fx_live::the_halt_shows_what_the_test_holds_its_watch_and_the_runs_values",
        hbs_testkit::Limits {
            case: Duration::from_secs(90),
            reap: Duration::from_secs(30),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let scratch = ScratchApp::new("fx-live");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    scratch.write(&scratch.project_path(hand::TEST_PATH), SCRIPT.as_bytes());
    let mut h = launch(cx, &scratch, inputs);
    let doc = editor::open(&mut h, &scratch, hand::TEST_PATH, NavTarget::Start);
    choose_dut(&mut h);
    let (runs, station) = h.read(|a, _| {
        (
            a.models().runs().unwrap().clone(),
            a.models().station().unwrap().clone(),
        )
    });
    let run = Events::<RunsEvent>::watch(&mut h, &runs);
    let session = Events::<StationEvent>::watch(&mut h, &station);
    start_held_on_failure(&mut h);
    // Until the failure: while the run runs the panel shows no inspection.
    let held = loop {
        match run.next().await {
            RunsEvent::Changed(s) => {
                heartbeat(&mut h);
                let Some(current) = &s.current else { continue };
                assert_ne!(
                    current.phase,
                    Phase::Ended,
                    "ended early: {:?}",
                    current.outcome
                );
                match current.debug.as_deref() {
                    Some(d) if d.state == Known::Known(DebugState::AtFailure) => break d.clone(),
                    // Drawing takes the events that came; the model is read after it.
                    _ => {
                        let rows = inspection(&mut h);
                        if !halted_now(&h, &runs) {
                            assert!(rows.is_empty(), "drawn while running: {rows:#?}");
                        }
                    }
                }
            }
            RunsEvent::ControlError { detail, .. } => panic!("debug control: {detail:?}"),
            _ => {}
        }
    };
    assert_eq!(held.step.as_ref().map(|s| s.line), Some(FAILED_LINE));
    assert!(
        held.inspection.is_some(),
        "the app's debug start asked for it"
    );
    // The failed read's value reaches the station's monitor of the run.
    loop {
        let has_current = h.cx.read(|cx| {
            station
                .read(cx)
                .snapshot()
                .run_monitor
                .as_ref()
                .is_some_and(|m| {
                    m.monitor
                        .last_readings()
                        .iter()
                        .any(|r| r.role == "main" && r.reading == "current")
                })
        });
        if has_current {
            break;
        }
        session.next().await;
        heartbeat(&mut h);
    }
    let rows = inspection(&mut h);
    let lines = texts(&rows);
    let file = "boot.hbt";
    for expected in [
        format!("잡고 있는 자원 · main · 상태 쌍 output · 놓는 동작 off · 테스트 · {file} · 줄 9"),
        format!("잡고 있는 자원 · 핸들 log · uart.capture · 테스트 · {file} · 줄 10"),
        format!(
            "잡고 있는 자원 · ign · 상태 쌍 contact · 놓는 동작 open · 테스트 · {file} · 줄 11"
        ),
        "타깃 상태 · 쓸 수 없음(이 실행에 디버거 역할 없음)".to_owned(),
        format!(
            "준비된 관측자 · watch never · uart.line · {file} · 줄 6 · 판정 구간 시작 0 ns · 가상 시계"
        ),
    ] {
        assert!(lines.contains(&expected), "{expected}\n{lines:#?}");
    }
    let reading = |start: &str| {
        lines
            .iter()
            .find(|line| line.starts_with(start))
            .unwrap_or_else(|| panic!("no {start}: {lines:#?}"))
            .clone()
    };
    let current = reading("역할 읽기 · main.current.current · 0.25 A · 측정 · 시뮬레이션 · 나이 ");
    assert!(current.ends_with(" · 가상 시계"), "{current}");
    reading("역할 읽기 · uart.line.text · BOOT OK · 측정 · 시뮬레이션 · 나이 ");
    assert!(
        lines.iter().all(|line| !line.contains("벤치 드라이버")),
        "{lines:#?}"
    );
    // The target line is unavailable with its reason: an icon and words (ux.md 3).
    assert!(
        rows.iter()
            .any(|(text, icon)| text.starts_with("타깃 상태") && *icon == Icon::Warning)
    );
    // Going on: the stop goes through cleanup; nothing is inspected any more.
    editor::focus_view(&mut h, doc);
    editor::press(&mut h, "shift-f5");
    loop {
        match run.next().await {
            RunsEvent::Changed(s) => {
                heartbeat(&mut h);
                let Some(current) = &s.current else { continue };
                if current.phase == Phase::Ended {
                    break;
                }
                let rows = inspection(&mut h);
                if !halted_now(&h, &runs) {
                    assert!(rows.is_empty(), "drawn after the halt: {rows:#?}");
                }
            }
            RunsEvent::ControlError { detail, .. } => panic!("stop failed: {detail:?}"),
            _ => {}
        }
    }
    h.settle();
    assert!(inspection(&mut h).is_empty(), "drawn after the end");
    drop(h);
    scratch.finish();
}
