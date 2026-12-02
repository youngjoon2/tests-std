//! Package FX-SIMMON (FR judgment 97, FR-GAP-22) through the assembly: the monitor of a
//! simulation run. The real `hbs.exe` and `hbs-sim.exe` run a debug run of a test of the
//! example's board under the bounded supervisor, as `fx_brk::debug` does; the monitor shows the
//! run's twins' values, keeps them at the breakpoint, names the run and, at its end, the run's
//! end word, and its manual controls are off with their reason.
use crate::{
    scenario as editor,
    support::{AppHarness, ScratchApp},
};
use gpui::{Entity, TestAppContext};
use hbs_runs::{DebugChanged, DebugState, Known, Phase, RunsEvent};
use hbs_station::{SessionEnd, SessionState, StationEvent};
use hbs_ui::debug_display::StripSample;
use hbs_view_monitor::{MonitorHead, MonitorPanel, Row};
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

/// The example's board without its debugger: power, ignition, and the console's banner within
/// a second, then the current (as the example's `s1_boot`). Line 11 is the current's line.
const SCRIPT: &str = "uses supply main\nuses relay ign\nuses console uart\n\ntest Monitor values\n  main.set voltage=12V limit=2A\n  main.on\n  ign.close\n    within 1 s\n      expect uart.line contains \"BOOT OK\"\n  expect main.current in 0.1 A .. 0.5 A\n  teardown\n    ign.open\n    main.off\n";
const CURRENT_LINE: usize = 11;
/// The run's first line, before any read: `main.set`.
const FIRST_LINE: usize = 6;
const MONITOR: &str = "hbstudio.panel.monitor";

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

/// The assembly over `inputs` with the scratch project open, its main window drawn.
fn launch(cx: &mut TestAppContext, scratch: &ScratchApp, inputs: AppInputs) -> AppHarness {
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs)
        .unwrap_or_else(|error| panic!("starting assembly: {error:?}"));
    // The real engine holds the debug runs on a real-time lease, and a child that starts or ends
    // late keeps the test executor waiting without a deadlock (LOAD-3).
    h.keep_lease();
    h.pulse();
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

/// The first debug report of the run at a breakpoint. Fails on a run that ends first.
async fn at_breakpoint(events: &Events<RunsEvent>) -> Arc<DebugChanged> {
    loop {
        match events.next().await {
            RunsEvent::Changed(s) => {
                if let Some(run) = &s.current {
                    assert_ne!(run.phase, Phase::Ended, "ended early: {:?}", run.outcome);
                    if let Some(d) = &run.debug
                        && d.state == Known::Known(DebugState::AtBreakpoint)
                    {
                        return d.clone();
                    }
                }
            }
            RunsEvent::ControlError { detail, .. } => panic!("debug control: {detail:?}"),
            _ => {}
        }
    }
}

/// Waits for the station to hold `count` batches of the run's monitor, on its events.
async fn batches(h: &AppHarness, events: &Events<StationEvent>, count: usize) {
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    loop {
        let held = h.cx.read(|cx| {
            station
                .read(cx)
                .snapshot()
                .run_monitor
                .as_ref()
                .map_or(0, |run| run.monitor.batches.len())
        });
        if held >= count {
            return;
        }
        events.next().await;
    }
}

fn show_monitor(h: &mut AppHarness) -> Entity<MonitorPanel> {
    let shell = editor::shell(h);
    let mut main = h.main_window();
    main.update(|w, cx| shell.update(cx, |s, cx| s.activate_panel(MONITOR, true, w, cx)))
        .unwrap_or_else(|error| panic!("showing the monitor: {error:?}"));
    main.draw_now();
    h.read(|a, _| a.monitor_panel().unwrap())
}

fn row<'a>(rows: &'a [Row], start: &str) -> &'a Row {
    rows.iter()
        .find(|r| r.label.starts_with(start))
        .unwrap_or_else(|| panic!("no row {start}: {rows:#?}"))
}

// The monitor prepares table rows in the background after the station publishes a batch.
// A session change also clears the old rows. Wait for the new table's reading keys before
// checking their values, provenance, strip, and the actions available at this halt.
// LOAD-3: the two debug runs here are two engine sessions whose runs mostly have the same id
// (`00000001`), so the panel keeps the ended run's rows until the next run's rows are made;
// a reading key both runs have was found in the old rows while the new ones were still being
// prepared. The pending work runs to its end (the background preparation included) before each
// look at the rows, so the rows read are those of the panel's snapshot.
async fn await_readings(h: &AppHarness, panel: &Entity<MonitorPanel>, keys: &[&str]) {
    let session = h.read(|a, cx| {
        a.models()
            .station()
            .unwrap()
            .read(cx)
            .snapshot()
            .run_monitor
            .as_ref()
            .expect("a simulation monitor batch")
            .monitor
            .session
            .clone()
            .expect("the batch's session")
    });
    loop {
        h.cx.run_until_parked();
        let ready = h.cx.read(|cx| {
            let panel = panel.read(cx);
            let rows = panel.rows();
            panel.snapshot().session.as_ref() == Some(&session)
                && keys.iter().all(|key| {
                    rows.iter().any(|row| {
                        row.cells
                            .as_ref()
                            .is_some_and(|cells| cells[0].as_ref() == *key)
                    })
                })
        });
        if ready {
            return;
        }
        panel.next_notification(Duration::ZERO, &h.cx).await;
    }
}

/// Acceptance 1 and 2: the debug run's monitor shows the level reading (the supply's setpoint,
/// then its current) and the console's line with the source `시뮬레이션` and the virtual clock, a
/// strip for a level; at the breakpoint the values received stay; the head names the run while
/// it runs and with its end word once it ended; the manual controls are off with the simulation
/// reason. Then (fix F2) the next debug run, paused at its first line before any read: the ended
/// run's head keeps its end word and its strips; the next run's first batches make the monitor
/// that run's, with its state. The slips: the monitor `쓸 수 없음(현재 연결 없음)` without a bench
/// (as before the package), the run's values cleared at the pause or at the end, a bench source or
/// clock on them, a head without the run or its end, a manual control left on, the next run's
/// start answer taking the ended run's end word or strips, the ended run's values kept after the
/// next run's first batch.
#[gpui::test]
async fn the_monitor_shows_the_runs_twins_through_its_pause_and_names_its_end(
    cx: &mut TestAppContext,
) {
    // The real engine's 3 s lease decides the verdict: the worker runs while no other supervised
    // case of this test process runs (LOAD-3, as `run::events::supervisor_alone`).
    if hbs_testkit::supervise_alone(
        "fx_simmon::the_monitor_shows_the_runs_twins_through_its_pause_and_names_its_end",
        hbs_testkit::Limits {
            case: Duration::from_secs(90),
            reap: Duration::from_secs(30),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let scratch = ScratchApp::new("fx-simmon");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    scratch.write(&scratch.project_path(hand::TEST_PATH), SCRIPT.as_bytes());
    let mut h = launch(cx, &scratch, inputs);
    let doc = editor::open(&mut h, &scratch, hand::TEST_PATH, NavTarget::Start);
    choose_dut(&mut h);
    let text = editor::text(&h, doc);
    editor::focus_view(&mut h, doc);
    editor::caret_at(&mut h, doc, editor::line_start(&text, CURRENT_LINE));
    editor::press(&mut h, "f9");
    h.settle();
    let (runs, station) = h.read(|a, _| {
        (
            a.models().runs().unwrap().clone(),
            a.models().station().unwrap().clone(),
        )
    });
    let run = Events::<RunsEvent>::watch(&mut h, &runs);
    let session = Events::<StationEvent>::watch(&mut h, &station);
    crate::run::choices::start_debug(&mut h, false);
    let at = at_breakpoint(&run).await;
    assert_eq!(at.step.as_ref().map(|s| s.line), Some(11));
    // Before the breakpoint: the setpoint the supply's `on` read, and the console's banner.
    batches(&h, &session, 2).await;
    let id = h.cx.read(|cx| {
        runs.read(cx)
            .snapshot()
            .current
            .as_ref()
            .and_then(|r| r.engine_run.clone())
            .unwrap()
    });
    let panel = show_monitor(&mut h);
    await_readings(&h, &panel, &["main.setpoint.voltage", "uart.line.text"]).await;
    let (rows, head, form) = h.cx.read(|cx| {
        let p = panel.read(cx);
        (p.rows(), p.head().cloned(), p.manual_form().unwrap())
    });
    // F5 belongs to the shell in the focused monitor, too. Resume from the
    // captured pause without another window draw while the child waits.
    editor::press(&mut h, "f5");
    assert_eq!(
        head,
        Some(MonitorHead {
            text: format!("시뮬레이션 실행 {id} · 실행 중").into(),
            severity: hbs_station::Severity::Info,
        })
    );
    let setpoint = row(
        &rows,
        "main.setpoint.voltage · 12 V · 설정값 되읽기 · 시뮬레이션 · 가상 시계",
    );
    assert_eq!(
        setpoint.strip.as_ref().map(|s| s.samples().to_vec()),
        Some(vec![StripSample::Level(12.)])
    );
    row(
        &rows,
        "uart.line.text · BOOT OK · 측정 · 시뮬레이션 · 가상 시계",
    );
    assert!(
        rows.iter().all(|r| !r.label.contains("벤치 드라이버")),
        "{rows:#?}"
    );
    assert!(form.simulation);
    assert_eq!(
        form.unavailable.as_deref(),
        Some("쓸 수 없음(시뮬레이션 세션에는 수동 조작이 없음)")
    );
    // At the end the run's values stay and the head says it ended.
    loop {
        match run.next().await {
            RunsEvent::Changed(s) => {
                let Some(current) = &s.current else { continue };
                if current.phase == Phase::Ended {
                    break;
                }
            }
            RunsEvent::ControlError { detail, .. } => panic!("continue failed: {detail:?}"),
            _ => {}
        }
    }
    loop {
        if let StationEvent::Changed(s) = session.next().await
            && let SessionState::Ended(end) = &s.session
        {
            assert!(matches!(end, SessionEnd::Exited { .. }), "{end:?}");
            break;
        }
    }
    h.settle();
    h.main_window().draw();
    await_readings(&h, &panel, &["main.current.current", "uart.line.text"]).await;
    let (rows, head, form) = h.cx.read(|cx| {
        let p = panel.read(cx);
        (p.rows(), p.head().cloned(), p.manual_form().unwrap())
    });
    assert_eq!(
        head.map(|h| h.text),
        Some(format!("시뮬레이션 실행 {id} · 끝남").into())
    );
    let current = row(
        &rows,
        "main.current.current · 0.25 A · 측정 · 시뮬레이션 · 가상 시계",
    );
    assert_eq!(
        current.strip.as_ref().map(|s| s.samples().to_vec()),
        Some(vec![StripSample::Level(0.25)])
    );
    row(
        &rows,
        "uart.line.text · BOOT OK · 측정 · 시뮬레이션 · 가상 시계",
    );
    assert!(form.simulation);
    // Fix F2 (judgment 4): the next run, paused at its first line before any read, has sent no
    // batch; its start answer leaves the ended run's head with its end word and its strips.
    let ended =
        h.cx.read(|cx| runs.read(cx).snapshot().current.as_ref().unwrap().id);
    editor::focus_view(&mut h, doc);
    editor::caret_at(&mut h, doc, editor::line_start(&text, FIRST_LINE));
    editor::press(&mut h, "f9");
    h.settle();
    crate::run::choices::start_debug(&mut h, false);
    let (generation, next, token) = loop {
        match run.next().await {
            RunsEvent::Changed(s) => {
                let Some(current) = s.current.as_ref().filter(|r| r.id != ended) else {
                    continue;
                };
                assert_ne!(current.phase, Phase::Ended, "{:?}", current.outcome);
                if let Some(d) = &current.debug
                    && d.state == Known::Known(DebugState::AtBreakpoint)
                {
                    assert_eq!(d.step.as_ref().map(|s| s.line), Some(6));
                    break (
                        current.generation,
                        current.engine_run.clone().unwrap(),
                        d.token,
                    );
                }
            }
            RunsEvent::ControlError { detail, .. } => panic!("debug control: {detail:?}"),
            _ => {}
        }
    };
    // The station still shows the ended run's values: the next run sent none.
    assert!(h.cx.read(|cx| {
        station
            .read(cx)
            .snapshot()
            .run_monitor
            .as_ref()
            .is_some_and(|m| m.generation != generation && m.run == id)
    }));
    // The debug start brought the run panel forward in the dock; the monitor is shown again.
    let panel = show_monitor(&mut h);
    await_readings(&h, &panel, &["main.current.current"]).await;
    let (rows, head) = h.cx.read(|cx| {
        let p = panel.read(cx);
        (p.rows(), p.head().cloned())
    });
    editor::press(&mut h, "f5");
    assert_eq!(
        head.map(|h| h.text),
        Some(format!("시뮬레이션 실행 {id} · 끝남").into())
    );
    assert_eq!(
        row(&rows, "main.current.current · 0.25 A")
            .strip
            .as_ref()
            .map(|s| s.samples().to_vec()),
        Some(vec![StripSample::Level(0.25)])
    );
    // Its first batch makes the monitor the next run's, with its state.
    loop {
        match run.next().await {
            RunsEvent::Changed(s) => {
                let current = s.current.as_ref().unwrap();
                assert_ne!(current.phase, Phase::Ended, "{:?}", current.outcome);
                if let Some(d) = &current.debug
                    && d.token > token
                    && d.state == Known::Known(DebugState::AtBreakpoint)
                {
                    assert_eq!(d.step.as_ref().map(|s| s.line), Some(11));
                    break;
                }
            }
            RunsEvent::ControlError { detail, .. } => panic!("continue failed: {detail:?}"),
            _ => {}
        }
    }
    loop {
        let shown = h.cx.read(|cx| {
            station
                .read(cx)
                .snapshot()
                .run_monitor
                .as_ref()
                .is_some_and(|m| {
                    m.generation == generation && m.run == next && m.monitor.batches.len() >= 2
                })
        });
        if shown {
            break;
        }
        session.next().await;
    }
    let panel = show_monitor(&mut h);
    await_readings(&h, &panel, &["main.setpoint.voltage"]).await;
    let (rows, head) = h.cx.read(|cx| {
        let p = panel.read(cx);
        (p.rows(), p.head().cloned())
    });
    editor::press(&mut h, "f5");
    assert_eq!(
        head.map(|h| h.text),
        Some(format!("시뮬레이션 실행 {next} · 실행 중").into())
    );
    assert!(
        rows.iter().all(|r| !r.label.starts_with("main.current")),
        "the ended run's values are gone: {rows:#?}"
    );
    row(
        &rows,
        "main.setpoint.voltage · 12 V · 설정값 되읽기 · 시뮬레이션 · 가상 시계",
    );

    loop {
        match run.next().await {
            RunsEvent::Changed(s) => {
                if s.current.as_ref().is_some_and(|r| r.phase == Phase::Ended) {
                    break;
                }
            }
            RunsEvent::ControlError { detail, .. } => panic!("continue failed: {detail:?}"),
            _ => {}
        }
    }
    h.settle();
    drop(h);
    scratch.finish();
}
