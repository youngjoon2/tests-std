//! FX-SIMMON (FR judgment 97, FR-GAP-22): the monitor of a simulation run. The station's
//! snapshot is published by hand, as the station holds a run's batches (`hbs_station`'s
//! `RunMonitor`); the composition's facts of the run are given as the assembly gives them.
use super::*;
use gpui::{TestAppContext, VisualTestContext};
use hbs_schema::{ClockName, Nanos, Origin, Source, TimeInterval};
use hbs_station::monitor::{MonitorReading, MonitorShown, MonitorUpdate};
use hbs_ui::debug_display::StripSample;

const RUN: &str = "00000001";

fn reading(
    role: &str,
    reading: &str,
    field: &str,
    value: EvidenceValue,
    at: u64,
) -> MonitorReading {
    MonitorReading {
        role: role.into(),
        reading: reading.into(),
        field: field.into(),
        value: Some(value),
        origin: Known::Known(Origin::Measured),
        source: Known::Known(Source::Simulated),
        clock: Known::Known(ClockName::Virtual),
        interval: Some(TimeInterval {
            earliest: Some(Nanos(at)),
            latest: Nanos(at),
        }),
    }
}

/// Three batches of the run: two reads of the supply's level `current`, the console's line, and
/// a line of the simulator's connection.
fn run_batches() -> std::collections::VecDeque<Arc<MonitorUpdate>> {
    let batch = |sequence, at, readings, console: Vec<String>| {
        Arc::new(MonitorUpdate {
            session: MonitorSession::Run(RUN.into()),
            sequence,
            at: Nanos(at),
            clock: Known::Known(ClockName::Virtual),
            readings,
            device: None,
            console,
            issues: vec![],
            lost: 0,
        })
    };
    [
        batch(
            1,
            100,
            vec![reading(
                "main",
                "current",
                "current",
                EvidenceValue::Integer(2),
                100,
            )],
            vec![],
        ),
        batch(
            2,
            300,
            vec![reading(
                "uart",
                "line",
                "text",
                EvidenceValue::Text("READY".into()),
                300,
            )],
            vec!["hbs-sim: a note".into()],
        ),
        batch(
            3,
            400,
            vec![reading(
                "main",
                "current",
                "current",
                EvidenceValue::Integer(3),
                400,
            )],
            vec![],
        ),
    ]
    .into()
}

fn facts(generation: u64) -> RunFacts {
    let role = |name: &str, id: &str| {
        (
            hbs_schema::Name::new(name).unwrap(),
            hbs_schema::TypeId::parse(id).unwrap(),
        )
    };
    RunFacts {
        generation,
        run: RUN.into(),
        monitor_from: 1,
        roles: Some(Arc::from([
            role("main", "supply@1"),
            role("uart", "console@1"),
        ])),
        state: Some((
            hbs_schema::language::LocalizedText {
                english: "Finished".into(),
                korean: "끝남".into(),
            },
            Severity::Info,
        )),
    }
}

/// A station whose monitor shows the run of engine session 1 (the station's first run monitor),
/// without a bench connection.
fn station(cx: &mut TestAppContext) -> Entity<Station> {
    let station = cx.new(|cx| Station::new(None, cx));
    station.update(cx, |s, cx| {
        let mut state = (*s.snapshot()).clone();
        state.generation = 1;
        state.run_monitor = Some(Arc::new(RunMonitor {
            generation: 1,
            run: RUN.into(),
            monitor: Arc::new(MonitorSnapshot {
                session: Some(MonitorSession::Run(RUN.into())),
                batches: run_batches(),
                opened: 1,
                ..Default::default()
            }),
        }));
        state.monitor_shown = MonitorShown::Run;
        hbs_station::fixtures::publish(s, state, cx);
    });
    station
}

fn panel<'c>(
    cx: &'c mut TestAppContext,
    station: &Entity<Station>,
    facts: Option<RunFacts>,
) -> (Entity<MonitorPanel>, &'c mut VisualTestContext) {
    panel_in(cx, station, facts, hbs_ui::UiLanguage::Korean)
}

fn panel_in<'c>(
    cx: &'c mut TestAppContext,
    station: &Entity<Station>,
    facts: Option<RunFacts>,
    lang: hbs_ui::UiLanguage,
) -> (Entity<MonitorPanel>, &'c mut VisualTestContext) {
    let station = station.clone();
    let (panel, window) = cx.add_window_view(|w, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(w, cx));
        look.update(cx, |a, cx| {
            let font = hbs_ui::metrics::FontSize::new(14).unwrap();
            a.set_fonts(font, font, cx);
            a.set_language(lang, cx);
        });
        let mut p = MonitorPanel::new(look, 0, cx);
        p.bind(station, w, cx);
        p.set_inputs(
            Some(Arc::new(hbs_catalog::fixtures::std_snapshot())),
            Some(std::path::Path::new("C:/example/records").into()),
            w,
            cx,
        );
        p.set_visible(true, w, cx);
        p.set_run(facts, w, cx);
        p
    });
    window.run_until_parked();
    (panel, window)
}

fn row<'a>(rows: &'a [Row], start: &str) -> &'a Row {
    rows.iter()
        .find(|r| r.label.starts_with(start))
        .unwrap_or_else(|| panic!("no row {start}: {rows:#?}"))
}

/// Goals 1 and 2: the run's values with the source `시뮬레이션` and the virtual clock, the level
/// reading as a strip (its type is the plan's), the console's line and the simulator's line, and
/// the head names the run with its state. The slips: a run's reading labelled as a bench
/// driver's or with a verification level, a strip drawn without the type's declaration or none
/// with it, a head that names no session or the bench, the run's state left out.
#[gpui::test]
fn a_runs_values_are_shown_with_their_source_clock_and_the_runs_head(cx: &mut TestAppContext) {
    let station = station(cx);
    let (panel, window) = panel(cx, &station, Some(facts(1)));
    let (rows, head) = window.update(|_, cx| {
        let p = panel.read(cx);
        (p.rows(), p.head().cloned())
    });
    assert_eq!(
        head,
        Some(MonitorHead {
            text: "시뮬레이션 실행 00000001 · 끝남".into(),
            severity: Severity::Info,
        })
    );
    let current = row(
        &rows,
        "main.current.current · 3 · 측정 · 시뮬레이션 · 가상 시계",
    );
    assert!(!current.label.contains("검증 수준"), "{}", current.label);
    assert!(current.label.contains("나이 0 ns (가상 시계 400 ns 기준)"));
    assert_eq!(
        current.strip.as_ref().unwrap().samples(),
        &[StripSample::Level(2.), StripSample::Level(3.)]
    );
    let line = row(
        &rows,
        "uart.line.text · READY · 측정 · 시뮬레이션 · 가상 시계",
    );
    assert!(line.strip.is_none());
    row(&rows, "콘솔 · 가상 시계 300 ns · hbs-sim: a note");
    // The head is a status label: its icon and words.
    window.update(|w, cx| w.draw(cx).clear(cx));
    assert!(
        window
            .debug_bounds("status:info.svg:시뮬레이션 실행 00000001 · 끝남")
            .is_some()
    );
}

/// BB3-UI F1 (`ux.md` 4, J57): the chosen row's details, at most 30 % of the panel, scroll with
/// the kit's vertical bar over them when their words are taller; without a chosen row there are
/// no details and no bar. Catches the details that scrolled without a bar before.
#[gpui::test]
fn details_taller_than_their_place_show_the_kit_bar(cx: &mut TestAppContext) {
    let station = station(cx);
    let (panel, window) = panel(cx, &station, Some(facts(1)));
    window.update(|w, cx| w.draw(cx).clear(cx));
    assert!(
        window
            .update(|_, cx| panel.read(cx).details_bar.frame())
            .is_none()
    );
    let rows = window.update(|_, cx| panel.read(cx).rows());
    let index = rows
        .iter()
        .position(|r| r.label.starts_with("main.current.current"))
        .unwrap();
    window.update(|_, cx| {
        let list = panel.read(cx).list.clone();
        list.update(cx, |l, cx| l.select(index, cx).unwrap());
    });
    window.simulate_resize(gpui::size(gpui::px(220.), gpui::px(240.)));
    window.run_until_parked();
    window.update(|w, cx| w.draw(cx).clear(cx));
    let frame = window
        .update(|_, cx| panel.read(cx).details_bar.frame())
        .expect("long details scroll with a bar");
    let details = window.debug_bounds("monitor-details").unwrap();
    assert!(frame.content > frame.viewport, "{frame:?}");
    assert!(
        frame.track.top() >= details.top() && frame.track.bottom() <= details.bottom(),
        "{frame:?} outside {details:?}"
    );
    // The readings' list lower than its rows scrolls with its own bar: a window whose table
    // holds a part of the rows.
    window.simulate_resize(gpui::size(gpui::px(900.), gpui::px(170.)));
    window.run_until_parked();
    window.update(|w, cx| w.draw(cx).clear(cx));
    let list = window.update(|_, cx| panel.read(cx).list.read(cx).scrollbar_frame());
    let viewport = window.debug_bounds("monitor-viewport").unwrap();
    assert!(
        list.is_some_and(|bar| bar.content > bar.viewport),
        "{list:?} in {viewport:?}"
    );
}

/// Goal 3 and acceptance 2: in a simulation session the manual controls are off with the one
/// reason, in both languages, and a press of them sends nothing. The slips: the bench's reason
/// (`연결 안 됨`) shown for a run, a control left on, the label in one language.
#[gpui::test]
fn the_manual_controls_are_off_with_the_simulation_reason(cx: &mut TestAppContext) {
    let station = station(cx);
    let (panel, window) = panel(cx, &station, Some(facts(1)));
    let form = window.update(|_, cx| panel.read(cx).manual_form().unwrap());
    assert!(form.simulation);
    let reason = "쓸 수 없음(시뮬레이션 세션에는 수동 조작이 없음)";
    assert_eq!(form.unavailable.as_deref(), Some(reason));
    window.update(|w, cx| w.draw(cx).clear(cx));
    let selector = Box::leak(format!("manual-send-unavailable:{reason}").into_boxed_str());
    assert!(window.debug_bounds(selector).is_some());
    assert!(window.debug_bounds("manual-direct-icon").is_none());
    let entry = window.update(|_, cx| panel.read(cx).manual_limit_menu(cx).unwrap());
    assert_eq!(
        entry
            .reason_in(hbs_ui::UiLanguage::Korean)
            .map(|s| s.as_str()),
        Some(reason)
    );
    assert_eq!(
        entry
            .reason_in(hbs_ui::UiLanguage::English)
            .unwrap()
            .as_str(),
        "Unavailable (no manual operation in a simulation session)"
    );
    assert_eq!(
        entry.label_in(hbs_ui::UiLanguage::English).as_str(),
        "Enter manual session limit"
    );
    for mode in ["monitor-read-icon", "monitor-verb-icon"] {
        assert!(window.debug_bounds(mode).is_none(), "{mode}");
    }
    window.update(|w, cx| panel.update(cx, |p, cx| p.toggle_manual_limit(w, cx)));
    window.run_until_parked();
    assert!(window.update(|_, cx| panel.read(cx).picker(MonitorPick::Device).is_none()));
    let look = window.update(|_, cx| panel.read(cx).look.clone());
    window.update(|_, cx| look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::English, cx)));
    window.run_until_parked();
    let (form, head) = window.update(|_, cx| {
        let p = panel.read(cx);
        (p.manual_form().unwrap(), p.head().cloned())
    });
    assert_eq!(
        form.unavailable.as_deref(),
        Some("Unavailable (no manual operation in a simulation session)")
    );
    assert_eq!(
        head.map(|h| h.text),
        Some("Simulation run 00000001 · Finished".into())
    );
}

/// Judgment 4 (fix F2): the ended run's values keep its head with its end words and its strips
/// while the next run has started and sent nothing yet (paused before its first read), and the
/// next run's facts never go on them; the next run's first batch makes the monitor that run's.
/// The slips: the next run's start answer taking the end words or the strips off the ended
/// run's values, its state or plan put on them, the ended run's facts on the next run's values.
#[gpui::test]
fn an_ended_runs_head_and_strips_stay_until_the_next_runs_first_batch(cx: &mut TestAppContext) {
    let station = station(cx);
    let (panel, window) = panel(cx, &station, Some(facts(1)));
    let next = RunFacts {
        generation: 2,
        run: "00000002".into(),
        monitor_from: 2,
        roles: Some(Arc::from([])),
        state: Some((
            hbs_schema::language::LocalizedText {
                english: "Running".into(),
                korean: "실행 중".into(),
            },
            Severity::Info,
        )),
    };
    window.update(|w, cx| panel.update(cx, |p, cx| p.set_run(Some(next.clone()), w, cx)));
    window.run_until_parked();
    let (rows, head) = window.update(|_, cx| {
        let p = panel.read(cx);
        (p.rows(), p.head().cloned())
    });
    assert_eq!(
        head.map(|h| h.text),
        Some("시뮬레이션 실행 00000001 · 끝남".into())
    );
    assert_eq!(
        row(&rows, "main.current.current")
            .strip
            .as_ref()
            .unwrap()
            .samples(),
        &[StripSample::Level(2.), StripSample::Level(3.)]
    );
    // The next run's first batch: the monitor is that run's, with its facts, and the ended
    // run's rows are gone.
    window.update(|_, cx| {
        station.update(cx, |s, cx| {
            let mut state = (*s.snapshot()).clone();
            state.generation = 2;
            state.run_monitor = Some(Arc::new(RunMonitor {
                generation: 2,
                run: "00000002".into(),
                monitor: Arc::new(MonitorSnapshot {
                    session: Some(MonitorSession::Run("00000002".into())),
                    batches: [Arc::new(MonitorUpdate {
                        session: MonitorSession::Run("00000002".into()),
                        sequence: 1,
                        at: Nanos(50),
                        clock: Known::Known(ClockName::Virtual),
                        readings: vec![reading(
                            "main",
                            "current",
                            "current",
                            EvidenceValue::Integer(7),
                            50,
                        )],
                        device: None,
                        console: vec![],
                        issues: vec![],
                        lost: 0,
                    })]
                    .into(),
                    opened: 2,
                    ..Default::default()
                }),
            }));
            hbs_station::fixtures::publish(s, state, cx);
        })
    });
    window.run_until_parked();
    let (rows, head) = window.update(|_, cx| {
        let p = panel.read(cx);
        (p.rows(), p.head().cloned())
    });
    assert_eq!(
        head.map(|h| h.text),
        Some("시뮬레이션 실행 00000002 · 실행 중".into())
    );
    let current = row(&rows, "main.current.current · 7");
    assert!(current.strip.is_none(), "the next run's plan binds no type");
    assert!(!rows.iter().any(|r| r.label.contains(" 3 · ")), "{rows:#?}");
}

/// The station's monitor of the next run of [`RUN`]: engine session `generation`, the station's
/// run monitor `opened`, one batch of the supply's current `value`.
fn next_run_of_the_same_id(generation: u64, opened: u64, value: i128) -> Arc<RunMonitor> {
    Arc::new(RunMonitor {
        generation,
        run: RUN.into(),
        monitor: Arc::new(MonitorSnapshot {
            session: Some(MonitorSession::Run(RUN.into())),
            batches: [Arc::new(MonitorUpdate {
                session: MonitorSession::Run(RUN.into()),
                sequence: 1,
                at: Nanos(50),
                clock: Known::Known(ClockName::Virtual),
                readings: vec![reading(
                    "main",
                    "current",
                    "current",
                    EvidenceValue::Integer(value),
                    50,
                )],
                device: None,
                console: vec![],
                issues: vec![],
                lost: 0,
            })]
            .into(),
            opened,
            ..Default::default()
        }),
    })
}

/// The labels of the rows the panel holds and the value cells the window draws of `values`.
fn shown(
    window: &mut VisualTestContext,
    panel: &Entity<MonitorPanel>,
    values: &[&'static str],
) -> (Vec<String>, Vec<&'static str>) {
    window.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(800.)));
    window.update(|w, cx| w.draw(cx).clear(cx));
    let labels = window.update(|_, cx| {
        panel
            .read(cx)
            .rows()
            .iter()
            .map(|r| r.label.clone())
            .collect()
    });
    let drawn = values
        .iter()
        .copied()
        .filter(|v| {
            let selector = Box::leak(hbs_ui::text_selector(v).into_boxed_str());
            window.debug_bounds(selector).is_some()
        })
        .collect();
    (labels, drawn)
}

/// Acceptance 1 of MON-FIX (LOAD-3, J127): the next run has the ended run's id in another
/// engine session (run ids are `00000001` in each run folder's second). The frame its first batch
/// makes the monitor that run's, its head says the next run is running and its rows are being
/// made in the background: no row of the ended run is held or drawn under that head; the next
/// run's rows come once made. The slip (before MON-FIX): the rows were taken off only when the
/// session the batches name changed, and `Run("00000001")` is both runs', so the ended run's
/// values stood under the next run's head until the new rows were made.
#[gpui::test]
fn the_next_run_of_the_same_id_never_shows_the_ended_runs_rows(cx: &mut TestAppContext) {
    let station = station(cx);
    let (panel, window) = panel(cx, &station, Some(facts(1)));
    let (ended, drawn) = shown(window, &panel, &["3"]);
    assert!(
        ended
            .iter()
            .any(|l| l.starts_with("main.current.current · 3"))
    );
    assert_eq!(drawn, ["3"], "the ended run's value is drawn first");
    let next = RunFacts {
        generation: 2,
        monitor_from: 2,
        state: Some((
            hbs_schema::language::LocalizedText {
                english: "Running".into(),
                korean: "실행 중".into(),
            },
            Severity::Info,
        )),
        ..facts(2)
    };
    window.update(|w, cx| panel.update(cx, |p, cx| p.set_run(Some(next), w, cx)));
    // The next run's first batch; no task runs before the look (the rows are not made yet).
    window.update(|_, cx| {
        station.update(cx, |s, cx| {
            let mut state = (*s.snapshot()).clone();
            state.generation = 2;
            state.run_monitor = Some(next_run_of_the_same_id(2, 2, 7));
            hbs_station::fixtures::publish(s, state, cx);
        })
    });
    let head = window.update(|_, cx| panel.read(cx).head().cloned());
    assert_eq!(
        head.map(|h| h.text),
        Some("시뮬레이션 실행 00000001 · 실행 중".into())
    );
    let (labels, drawn) = shown(window, &panel, &["3"]);
    assert!(
        labels.iter().all(|l| !ended.contains(l)),
        "the ended run's rows under the next run's head: {labels:#?}"
    );
    assert!(drawn.is_empty(), "the ended run's values drawn: {drawn:?}");
    window.run_until_parked();
    let (labels, drawn) = shown(window, &panel, &["7", "3"]);
    assert!(
        labels
            .iter()
            .any(|l| l.starts_with("main.current.current · 7"))
    );
    assert!(labels.iter().all(|l| !ended.contains(l)), "{labels:#?}");
    assert_eq!(drawn, ["7"]);
}

/// MON-FIX: in one engine session the next run of the ended run's id has the station's next run
/// monitor (the engine said the first finished): from its first batch no row of the ended run
/// stays, before the next run's rows are made. The slip: rows kept because the engine session
/// and the run id are the ended run's.
#[gpui::test]
fn the_next_run_of_the_id_in_the_same_engine_session_takes_the_rows_off(cx: &mut TestAppContext) {
    let station = station(cx);
    let (panel, window) = panel(cx, &station, Some(facts(1)));
    let (ended, _) = shown(window, &panel, &[]);
    window.update(|_, cx| {
        station.update(cx, |s, cx| {
            let mut state = (*s.snapshot()).clone();
            state.run_monitor = Some(next_run_of_the_same_id(1, 2, 7));
            hbs_station::fixtures::publish(s, state, cx);
        })
    });
    let (labels, drawn) = shown(window, &panel, &["3"]);
    assert!(labels.iter().all(|l| !ended.contains(l)), "{labels:#?}");
    assert!(drawn.is_empty(), "{drawn:?}");
    window.run_until_parked();
    let (labels, _) = shown(window, &panel, &[]);
    assert!(
        labels
            .iter()
            .any(|l| l.starts_with("main.current.current · 7"))
    );
}

/// The head's words and the samples of the strip of `main.current.current`, if a row has it.
fn head_and_strip(
    window: &mut VisualTestContext,
    panel: &Entity<MonitorPanel>,
) -> (Option<SharedString>, Option<Vec<StripSample>>) {
    window.update(|_, cx| {
        let p = panel.read(cx);
        let strip = p
            .rows()
            .iter()
            .find(|r| r.label.starts_with("main.current.current"))
            .and_then(|r| r.strip.as_ref().map(|s| s.samples().to_vec()));
        (p.head().map(|h| h.text.clone()), strip)
    })
}

/// The facts the start answer of the next run of [`RUN`] in engine session 1 gives: asked to
/// start when the station's next run monitor number was 2, running, its plan binding no type.
fn next_facts() -> RunFacts {
    RunFacts {
        monitor_from: 2,
        roles: Some(Arc::from([])),
        state: Some((
            hbs_schema::language::LocalizedText {
                english: "Running".into(),
                korean: "실행 중".into(),
            },
            Severity::Info,
        )),
        ..facts(1)
    }
}

/// MON-FIX2 (J166): in one engine session the next run has the ended run's id. Its start answer
/// gives its facts (`실행 중`) before its first batch, while the station still shows the ended
/// run's monitor (number 1) of the same engine session and id. The head stays the ended run's with
/// its end word, and its rows and strips stay; nothing of the next run is put on them, in the
/// frame of the facts and after the pending work ran. The next run's first batch (number 2) makes
/// the head the next run's and takes the ended run's rows off before the next run's are made; its
/// rows have no strip (its plan binds no type). The slips: the next run's state over the ended
/// run's values because the engine session and the id are the same (before MON-FIX2), the next
/// run's plan taking the ended run's strips off, the ended run's plan on the next run's values.
#[gpui::test]
fn the_next_run_of_the_id_in_the_same_engine_session_heads_only_its_own_values(
    cx: &mut TestAppContext,
) {
    let station = station(cx);
    let (panel, window) = panel(cx, &station, Some(facts(1)));
    let (ended, drawn) = shown(window, &panel, &["3"]);
    assert_eq!(drawn, ["3"]);
    let ended_look = (
        Some(SharedString::from("시뮬레이션 실행 00000001 · 끝남")),
        Some(vec![StripSample::Level(2.), StripSample::Level(3.)]),
    );
    assert_eq!(head_and_strip(window, &panel), ended_look);
    window.update(|w, cx| panel.update(cx, |p, cx| p.set_run(Some(next_facts()), w, cx)));
    assert_eq!(head_and_strip(window, &panel), ended_look);
    window.run_until_parked();
    assert_eq!(head_and_strip(window, &panel), ended_look);
    let (labels, drawn) = shown(window, &panel, &["3"]);
    assert_eq!(labels, ended);
    assert_eq!(
        drawn,
        ["3"],
        "the ended run's values stay under its own head"
    );
    // The next run's first batch: the station's run monitor number 2 of the same engine session.
    window.update(|_, cx| {
        station.update(cx, |s, cx| {
            let mut state = (*s.snapshot()).clone();
            state.run_monitor = Some(next_run_of_the_same_id(1, 2, 7));
            hbs_station::fixtures::publish(s, state, cx);
        })
    });
    let (head, _) = head_and_strip(window, &panel);
    assert_eq!(head, Some("시뮬레이션 실행 00000001 · 실행 중".into()));
    let (labels, drawn) = shown(window, &panel, &["3"]);
    assert!(labels.iter().all(|l| !ended.contains(l)), "{labels:#?}");
    assert!(drawn.is_empty(), "{drawn:?}");
    window.run_until_parked();
    let (head, strip) = head_and_strip(window, &panel);
    assert_eq!(head, Some("시뮬레이션 실행 00000001 · 실행 중".into()));
    assert_eq!(strip, None, "the next run's plan binds no type");
    let (_, drawn) = shown(window, &panel, &["7", "3"]);
    assert_eq!(drawn, ["7"]);
}

/// MON-FIX2: the next run of the ended run's id in the same engine session sends its first batch
/// before the composition knows its facts (its start has no answer yet: the composition gives
/// none). The ended run's facts stay with the ended run's monitor only: the next run's values
/// (number 2) are headed by the run without a state and without the ended run's strips. The
/// slips: the ended run's end word and plan put on the next run's values because the engine
/// session and the id are the same.
#[gpui::test]
fn the_ended_runs_facts_stay_with_its_own_run_monitor(cx: &mut TestAppContext) {
    let station = station(cx);
    let (panel, window) = panel(cx, &station, Some(facts(1)));
    window.update(|w, cx| panel.update(cx, |p, cx| p.set_run(None, w, cx)));
    window.run_until_parked();
    assert_eq!(
        head_and_strip(window, &panel),
        (
            Some("시뮬레이션 실행 00000001 · 끝남".into()),
            Some(vec![StripSample::Level(2.), StripSample::Level(3.)])
        )
    );
    window.update(|_, cx| {
        station.update(cx, |s, cx| {
            let mut state = (*s.snapshot()).clone();
            state.run_monitor = Some(next_run_of_the_same_id(1, 2, 7));
            hbs_station::fixtures::publish(s, state, cx);
        })
    });
    window.run_until_parked();
    assert_eq!(
        head_and_strip(window, &panel),
        (Some("시뮬레이션 실행 00000001".into()), None)
    );
    // Its facts come: the head says its state.
    window.update(|w, cx| panel.update(cx, |p, cx| p.set_run(Some(next_facts()), w, cx)));
    window.run_until_parked();
    assert_eq!(
        head_and_strip(window, &panel),
        (Some("시뮬레이션 실행 00000001 · 실행 중".into()), None)
    );
}
/// MON-FIX: bench connection numbers start again in each engine session. A panel hidden while
/// the next engine session connected its connection of the same number shows no row of the
/// connection before when it is shown again, before the new rows are made. The slip: rows kept
/// because the session the batches name, `Bench(1)`, is both connections'.
#[gpui::test]
fn a_connection_of_the_same_number_in_the_next_engine_session_takes_the_rows_off(
    cx: &mut TestAppContext,
) {
    let station = cx.new(|cx| Station::new(None, cx));
    let publish = |station: &Entity<Station>, generation: u64, value: i128, cx: &mut App| {
        station.update(cx, |s, cx| {
            let mut state = (*s.snapshot()).clone();
            state.generation = generation;
            state.bench.connection = Some(1);
            state.bench.monitor = Arc::new(MonitorSnapshot {
                session: Some(MonitorSession::Bench(1)),
                batches: [Arc::new(MonitorUpdate {
                    session: MonitorSession::Bench(1),
                    sequence: 1,
                    at: Nanos(10),
                    clock: Known::Known(ClockName::Engine),
                    readings: vec![MonitorReading {
                        source: Known::Known(Source::Bench),
                        clock: Known::Known(ClockName::Engine),
                        ..reading(
                            "main",
                            "current",
                            "current",
                            EvidenceValue::Integer(value),
                            10,
                        )
                    }],
                    device: None,
                    console: vec![],
                    issues: vec![],
                    lost: 0,
                })]
                .into(),
                ..Default::default()
            });
            hbs_station::fixtures::publish(s, state, cx);
        })
    };
    cx.update(|cx| publish(&station, 1, 2, cx));
    let (panel, window) = panel(cx, &station, None);
    let (before, drawn) = shown(window, &panel, &["2"]);
    assert_eq!(drawn, ["2"]);
    window.update(|w, cx| panel.update(cx, |p, cx| p.set_visible(false, w, cx)));
    window.update(|_, cx| publish(&station, 2, 5, cx));
    window.update(|w, cx| panel.update(cx, |p, cx| p.set_visible(true, w, cx)));
    let (labels, drawn) = shown(window, &panel, &["2"]);
    assert!(labels.iter().all(|l| !before.contains(l)), "{labels:#?}");
    assert!(drawn.is_empty(), "{drawn:?}");
    window.run_until_parked();
    let (labels, _) = shown(window, &panel, &[]);
    assert!(
        labels
            .iter()
            .any(|l| l.starts_with("main.current.current · 5"))
    );
}

/// The facts of a run that was never shown do not apply to the values of another: the head
/// names the run shown without a state, and no strip is drawn without that run's types. The
/// slips: the newest run's state put on an older run's values, a strip from a plan that is not
/// the run's.
#[gpui::test]
fn the_facts_of_another_run_do_not_apply(cx: &mut TestAppContext) {
    let station = station(cx);
    let (panel, window) = panel(cx, &station, Some(facts(2)));
    let (rows, head) = window.update(|_, cx| {
        let p = panel.read(cx);
        (p.rows(), p.head().cloned())
    });
    assert_eq!(
        head.map(|h| h.text),
        Some("시뮬레이션 실행 00000001".into())
    );
    assert!(row(&rows, "main.current.current").strip.is_none());
}

/// A bench connection's values keep their head: the connection's number. The slip: a head that
/// calls a bench connection's values a run's, or none at all.
#[gpui::test]
fn a_bench_connections_values_are_headed_by_the_connection(cx: &mut TestAppContext) {
    let station = cx.new(|cx| Station::new(None, cx));
    station.update(cx, |s, cx| {
        let mut state = (*s.snapshot()).clone();
        state.bench.connection = Some(8);
        state.bench.monitor = Arc::new(MonitorSnapshot {
            session: Some(MonitorSession::Bench(8)),
            ..Default::default()
        });
        hbs_station::fixtures::publish(s, state, cx);
    });
    let (panel, window) = panel(cx, &station, None);
    let (head, form) = window.update(|_, cx| {
        let p = panel.read(cx);
        (p.head().cloned(), p.manual_form().unwrap())
    });
    assert_eq!(
        head,
        Some(MonitorHead {
            text: "벤치 연결 8".into(),
            severity: Severity::Info,
        })
    );
    assert!(!form.simulation);
}

/// FU-RUN: once the engine closed the connection whose values the monitor shows (the station's
/// connection is no longer it: its closed observation took it), the values stay and the head
/// says the connection is closed with the fixed word `연결 안 됨` / `Disconnected`, in both
/// languages; while the connection is open the head has no such word. The slips: a closed
/// connection's values headed as a live connection's, the word in one language only, an open
/// connection called disconnected, the closed connection's values dropped.
#[gpui::test]
fn a_closed_bench_connections_head_says_it_is_disconnected(cx: &mut TestAppContext) {
    let station = cx.new(|cx| Station::new(None, cx));
    let publish = |station: &Entity<Station>, connection: Option<u64>, cx: &mut App| {
        station.update(cx, |s, cx| {
            let mut state = (*s.snapshot()).clone();
            state.bench.connection = connection;
            state.bench.monitor = Arc::new(MonitorSnapshot {
                session: Some(MonitorSession::Bench(8)),
                batches: [Arc::new(MonitorUpdate {
                    session: MonitorSession::Bench(8),
                    sequence: 1,
                    at: Nanos(10),
                    clock: Known::Known(ClockName::Engine),
                    readings: vec![MonitorReading {
                        source: Known::Known(Source::Bench),
                        clock: Known::Known(ClockName::Engine),
                        ..reading("main", "current", "current", EvidenceValue::Integer(2), 10)
                    }],
                    device: None,
                    console: vec![],
                    issues: vec![],
                    lost: 0,
                })]
                .into(),
                ..Default::default()
            });
            hbs_station::fixtures::publish(s, state, cx);
        })
    };
    cx.update(|cx| publish(&station, Some(8), cx));
    let (panel, window) = panel(cx, &station, None);
    let head =
        |window: &mut VisualTestContext| window.update(|_, cx| panel.read(cx).head().cloned());
    assert_eq!(
        head(window),
        Some(MonitorHead {
            text: "벤치 연결 8".into(),
            severity: Severity::Info,
        })
    );
    window.update(|_, cx| publish(&station, None, cx));
    window.run_until_parked();
    assert_eq!(
        head(window),
        Some(MonitorHead {
            text: "벤치 연결 8 · 연결 안 됨".into(),
            severity: Severity::Info,
        })
    );
    let rows = window.update(|_, cx| panel.read(cx).rows());
    row(&rows, "main.current.current · 2 · 측정 · 벤치 드라이버");
    let look = window.update(|_, cx| panel.read(cx).look.clone());
    window.update(|_, cx| look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::English, cx)));
    window.run_until_parked();
    assert_eq!(
        head(window).map(|h| h.text),
        Some("Bench connection 8 · Disconnected".into())
    );
}

#[gpui::test]
fn measurement_headers_align_with_cells_and_details_show_full_evidence(cx: &mut TestAppContext) {
    use hbs_ui::theme::ThemeMode;
    let station = station(cx);
    for lang in [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean] {
        let (panel, w) = panel_in(cx, &station, Some(facts(1)), lang);
        w.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(800.)));
        w.update(|_, cx| {
            panel.update(cx, |panel, cx| {
                let mut snapshot = panel.snapshot().clone();
                let last = Arc::make_mut(Arc::make_mut(&mut snapshot).batches.back_mut().unwrap());
                last.at = Nanos(840_000_000);
                last.readings[0].interval = Some(TimeInterval {
                    earliest: Some(Nanos(800_000_000)),
                    latest: last.at,
                });
                panel.set_snapshot(snapshot, cx);
            })
        });
        for theme in [ThemeMode::Dark, ThemeMode::Light] {
            w.update(|_, cx| {
                panel
                    .read(cx)
                    .look
                    .clone()
                    .update(cx, |look, cx| look.set_mode(theme, cx));
            });
            w.run_until_parked();
            w.update(|w, cx| w.draw(cx).clear(cx));
            let columns = [
                (
                    lang.label("text:Role.read.field", "text:역할.읽기.필드"),
                    "text:main.current.current",
                ),
                (lang.label("text:Value", "text:값"), "text:3"),
                (
                    lang.label("text:Origin", "text:출처"),
                    lang.label("text:Measurement", "text:측정"),
                ),
                (
                    lang.label("text:Source", "text:원천"),
                    lang.label("text:Simulation", "text:시뮬레이션"),
                ),
                (
                    lang.label("text:Clock · Interval", "text:시계 · 구간"),
                    lang.label(
                        "text:Virtual · 800 ms..840 ms",
                        "text:가상 · 800 ms..840 ms",
                    ),
                ),
                (
                    lang.label("text:Age", "text:나이"),
                    lang.label("text:0 ns", "text:0 ns"),
                ),
                (lang.label("text:Strip", "text:띠"), "monitor-strip-0"),
            ];
            let mut right = gpui::px(0.);
            for (title, value) in columns {
                let header = w
                    .debug_bounds(title)
                    .unwrap_or_else(|| panic!("missing {title}"));
                let cell = w
                    .debug_bounds(value)
                    .unwrap_or_else(|| panic!("missing {value}"));
                assert!(
                    header.left() >= right && cell.size.width > gpui::px(0.),
                    "{title}: {cell:?}"
                );
                assert!(
                    (header.left() - cell.left()).abs() <= gpui::px(2.),
                    "{title}: {header:?}, {cell:?}"
                );
                if let Some(text) = value.strip_prefix("text:") {
                    let width = w.update(|window, cx| {
                        let style = panel.read(cx).look.read(cx).snapshot();
                        let run = gpui::TextRun {
                            len: text.len(),
                            font: gpui::font(hbs_ui::metrics::FONT_FAMILY),
                            ..Default::default()
                        };
                        window
                            .text_system()
                            .shape_line(
                                text.into(),
                                gpui::px(style.metrics.ui_font_size()),
                                &[run],
                                None,
                            )
                            .width()
                    });
                    assert!(
                        width <= cell.size.width,
                        "{title} truncates {text}: {width:?} > {:?}",
                        cell.size.width
                    );
                }
                right = header.right();
            }
            // The gallery docks Project and Command on either side of the monitor.
            // The complete trend must be visible at that center width before scrolling.
            w.simulate_resize(gpui::size(gpui::px(800.), gpui::px(640.)));
            w.update(|w, cx| w.draw(cx).clear(cx));
            let visible = w.debug_bounds("monitor-viewport").unwrap();
            let strip = w.debug_bounds("monitor-strip-0").unwrap();
            let heading = w.debug_bounds(lang.label("text:Strip", "text:띠")).unwrap();
            assert!(
                strip.size.width >= gpui::px(65.) && strip.right() <= visible.right(),
                "{visible:?}: {strip:?}"
            );
            assert!(
                heading.right() <= visible.right()
                    && (strip.left() - heading.left()).abs() <= gpui::px(2.),
                "{heading:?}: {strip:?}"
            );
            w.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(800.)));
            w.update(|window, cx| panel.read(cx).focus_handle(cx).focus(window, cx));
            w.simulate_keystrokes("home");
            w.run_until_parked();
            w.update(|w, cx| w.draw(cx).clear(cx));
            assert!(
                w.debug_bounds(lang.label("text:Details", "text:상세"))
                    .is_some()
            );
            let label = w.update(|_, cx| panel.read(cx).rows()[0].label.clone());
            assert!(
                w.debug_bounds(Box::leak(hbs_ui::text_selector(&label).into_boxed_str()))
                    .is_some()
            );
        }
    }
}

#[gpui::test]
fn inserting_an_earlier_series_clears_the_previous_measurement_selection(cx: &mut TestAppContext) {
    let station = station(cx);
    let (panel, w) = panel_in(cx, &station, Some(facts(1)), hbs_ui::UiLanguage::English);
    w.update(|win, cx| panel.read(cx).focus_handle(cx).focus(win, cx));
    w.simulate_keystrokes("home");
    w.run_until_parked();
    w.update(|_, cx| {
        let p = panel.read(cx);
        assert_eq!(p.list.read(cx).selected(), Some(0));
        let mut snapshot = (*p.snapshot).clone();
        let mut batch = (**snapshot.batches.back().unwrap()).clone();
        batch.sequence += 1;
        batch.readings = vec![reading(
            "aaa",
            "current",
            "current",
            EvidenceValue::Integer(7),
            400,
        )];
        snapshot.batches.push_back(Arc::new(batch));
        panel.update(cx, |p, cx| p.set_snapshot(Arc::new(snapshot), cx));
    });
    w.run_until_parked();
    w.update(|_, cx| {
        let p = panel.read(cx);
        assert!(p.rows()[0].label.contains("aaa.current.current"));
        assert!(p.list.read(cx).selected().is_none());
    });
}
