//! FX-LIVE (FR-GAP-5, FR-UXB-1; design 8 "실시간 들여다보기"): the run panel's inspection of a
//! debug halt, from the halt's observation and the run's monitor in the station. Hand values
//! of every kind the inspection carries, in both languages; nothing while the run goes on.
use super::*;
use hbs_runs::{
    DebugState, HeldBy, HeldEntry, HeldKind, Inspection, Known, ManualCompletion, ObserverEntry,
    ObserverMode, RunsSnapshot, TargetEntry,
};
use hbs_schema::{ClockName, Nanos, Origin, ScopeSeg, Source, StepRef, TimeInterval};
use hbs_station::{
    EngineUnavailable, EvidenceValue, StationSnapshot,
    monitor::{
        MonitorReading, MonitorSession, MonitorShown, MonitorSnapshot, MonitorUpdate, RunMonitor,
    },
};
use hbs_ui::{
    UiLanguage::{English, Korean},
    icons::Icon,
};

/// A line of the hand run's test file (`example.hbt`, the digest of `hbs_runs::fixtures`).
pub(super) fn line(line: u32) -> StepRef {
    StepRef {
        input: hbs_schema::fixtures::digest('a'),
        line,
        path: vec![ScopeSeg::File, ScopeSeg::Test(1)],
    }
}

fn reading(role: &str, name: &str, field: &str, text: &str, source: Source) -> MonitorReading {
    MonitorReading {
        role: role.into(),
        reading: name.into(),
        field: field.into(),
        value: Some(EvidenceValue::Text(text.into())),
        origin: Known::Known(Origin::Measured),
        source: Known::Known(source),
        clock: Known::Known(if source == Source::Bench {
            ClockName::Engine
        } else {
            ClockName::Virtual
        }),
        interval: Some(TimeInterval {
            earliest: Some(Nanos(100)),
            latest: Nanos(100),
        }),
    }
}

fn held(kind: HeldKind, role: &str, by: HeldBy, step: Option<u32>) -> HeldEntry {
    let some = |text: &str| Some(text.to_owned());
    let (pair, stream, handle, release) = match kind {
        HeldKind::Pair if role == "ign" => (some("contact"), None, None, some("open")),
        HeldKind::Pair => (some("output"), None, None, some("off")),
        HeldKind::Release => (None, None, None, some("power_off")),
        HeldKind::Handle => (None, some("capture"), some("log"), None),
    };
    HeldEntry {
        kind: Known::Known(kind),
        role: role.into(),
        pair,
        stream,
        handle,
        release,
        by: Known::Known(by),
        step: step.map(line),
    }
}

/// What the hand halt holds: a pair the test took, a handle the file scope took and a manual
/// holding; three targets (never read, unanswered, read); a watch and an event line armed before
/// its window, and two observers the engine counted past its bound.
fn inspection(source: Source) -> Inspection {
    Inspection {
        held: vec![
            held(HeldKind::Pair, "main", HeldBy::Test, Some(8)),
            held(HeldKind::Handle, "uart", HeldBy::File, Some(3)),
            held(HeldKind::Pair, "ign", HeldBy::Manual, None),
        ],
        held_omitted: 0,
        targets: vec![
            TargetEntry {
                role: "probe".into(),
                outcome: None,
                state: None,
            },
            TargetEntry {
                role: "jtag".into(),
                outcome: Some(Known::Known(ManualCompletion::Failed)),
                state: None,
            },
            TargetEntry {
                role: "swd".into(),
                outcome: Some(Known::Known(ManualCompletion::Done)),
                state: Some(reading("swd", "state", "state", "halted", source)),
            },
        ],
        targets_omitted: 0,
        observers: vec![
            ObserverEntry {
                mode: Known::Known(ObserverMode::WatchNever),
                role: "uart".into(),
                reading: "line".into(),
                step: line(5),
                from: Some(Nanos(0)),
            },
            ObserverEntry {
                mode: Known::Known(ObserverMode::Expect),
                role: "uart".into(),
                reading: "line".into(),
                step: line(9),
                from: None,
            },
        ],
        observers_omitted: 2,
        bindings: None,
        stopped_by: None,
    }
}

/// The hand halt of `hbs_runs::fixtures::paused_debug` with `inspection` and `state`.
pub(super) fn halted(
    bench: bool,
    state: DebugState,
    inspection: Option<Inspection>,
) -> RunsSnapshot {
    let mut snapshot = fixtures::paused_debug(bench);
    let run = Arc::make_mut(snapshot.current.as_mut().unwrap());
    let debug = Arc::make_mut(run.debug.as_mut().unwrap());
    debug.state = Known::Known(state);
    debug.inspection = inspection;
    snapshot
}

/// The station holding the run's monitor: a simulation run's by its engine session (1) and id
/// (`example`), or the bench connection 7's, with one batch at 120 ns.
pub(super) fn station(source: Source) -> StationSnapshot {
    let session = if source == Source::Bench {
        MonitorSession::Bench(7)
    } else {
        MonitorSession::Run("example".into())
    };
    let monitor = Arc::new(MonitorSnapshot {
        session: Some(session.clone()),
        batches: [Arc::new(MonitorUpdate {
            session,
            sequence: 1,
            at: Nanos(120),
            clock: Known::Known(if source == Source::Bench {
                ClockName::Engine
            } else {
                ClockName::Virtual
            }),
            readings: vec![reading("uart", "line", "text", "READY", source)],
            device: None,
            console: vec![],
            issues: vec![],
            lost: 0,
        })]
        .into(),
        ..MonitorSnapshot::default()
    });
    let mut bench = hbs_station::BenchSnapshot::default();
    let run_monitor = if source == Source::Bench {
        bench.monitor = monitor;
        None
    } else {
        Some(Arc::new(RunMonitor {
            generation: 1,
            run: "example".into(),
            monitor,
        }))
    };
    StationSnapshot {
        engine: Err(EngineUnavailable::NoPlace),
        session: SessionState::Ready,
        bench,
        generation: 1,
        run_monitor,
        monitor_shown: MonitorShown::Run,
    }
}

fn shown(
    cx: &mut TestAppContext,
    lang: hbs_ui::UiLanguage,
    station_state: StationSnapshot,
    runs: RunsSnapshot,
) -> Vec<(String, Icon)> {
    let (mut v, panel, s) = crate::support::open(cx, |_, s, a, w, c| {
        a.update(c, |a, c| a.set_language(lang, c));
        create_run_panel(s, a, 0, w, c)
    });
    v.update(|_, cx| {
        s.station().update(cx, |st, cx| {
            hbs_station::fixtures::publish(st, station_state, cx)
        });
        s.runs().update(cx, |r, cx| fixtures::publish(r, runs, cx));
    });
    draw(&mut v);
    v.update(|_, cx| panel.read(cx).inspection())
        .iter()
        .map(|(text, icon)| (text.to_string(), *icon))
        .collect()
}

/// The same paused observation in the default dock and in the narrower zoomed dock.
/// The status and the two parts of a timestamp retain whole words, while an inspection
/// that no longer fits can scroll to the named clock without shrinking its other cells.
#[gpui::test]
fn the_default_and_zoomed_halt_keep_status_words_and_readings_legible(cx: &mut TestAppContext) {
    use gpui::{ScrollDelta, ScrollEvent, TouchPhase, point, px, size};
    use hbs_ui::metrics::{FONT_FAMILY, FontSize, UiMetrics};
    for (base, width) in [(14, 840.), (18, 678.)] {
        let font = FontSize::new(base).unwrap();
        let metrics = UiMetrics::new(font, font);
        let (mut v, _, s) = crate::support::open(cx, |_, s, a, w, c| {
            a.update(c, |a, c| {
                a.set_language(English, c);
                a.set_fonts(font, font, c);
            });
            create_run_panel(s, a, 0, w, c)
        });
        v.simulate_resize(size(px(width), px(500.)));
        v.update(|_, cx| {
            s.station().update(cx, |st, cx| {
                hbs_station::fixtures::publish(st, station(Source::Simulated), cx)
            });
            s.runs().update(cx, |r, cx| {
                fixtures::publish(
                    r,
                    halted(
                        false,
                        DebugState::AtBreakpoint,
                        Some(inspection(Source::Simulated)),
                    ),
                    cx,
                )
            });
        });
        draw(&mut v);
        let bounds = |v: &mut VisualTestContext, text: &str| {
            v.debug_bounds(Box::leak(hbs_ui::text_selector(text).into_boxed_str()))
                .unwrap_or_else(|| panic!("font {base}: {text}"))
        };
        let summary = v.debug_bounds("run-summary-column").unwrap();
        for words in [
            "Simulation run",
            "Paused · Breakpoint",
            "130 ns",
            "· Virtual clock",
        ] {
            let actual = bounds(&mut v, words);
            let measured = v.update(|w, _| {
                w.text_system()
                    .shape_line(
                        words.into(),
                        px(metrics.body_size()),
                        &[gpui::TextRun {
                            len: words.len(),
                            font: gpui::font(FONT_FAMILY),
                            ..Default::default()
                        }],
                        None,
                    )
                    .width
            });
            assert!(
                actual.size.width + px(1.) >= measured
                    && actual.right() <= summary.right()
                    && actual.size.height <= px(metrics.rem_pixels(1.7)),
                "font {base}: {words} split or clipped, {actual:?} vs {measured:?}"
            );
        }
        let profile = bounds(&mut v, " · example");
        assert!(profile.right() <= summary.right() && profile.size.width >= metrics.scaled_px(40.));
        let reading = bounds(&mut v, "uart.line.text");
        let value = bounds(&mut v, "\"READY\"");
        assert!(
            value.left() - reading.right() >= metrics.scaled_px(8.) - px(1.),
            "font {base}: {reading:?} {value:?}"
        );
        let viewport = v.debug_bounds("inspect-readings").unwrap();
        let clock = "Virtual · 100 ns..100 ns";
        if base == 18 {
            assert!(
                v.debug_bounds(Box::leak(hbs_ui::text_selector(clock).into_boxed_str()))
                    .is_none_or(|b| b.right() > viewport.right())
            );
            v.simulate_event(ScrollEvent {
                position: viewport.center(),
                delta: ScrollDelta::Pixels(point(px(-1500.), px(0.))),
                modifiers: Default::default(),
                touch_phase: TouchPhase::Moved,
                source: Default::default(),
            });
            draw(&mut v);
        }
        let time = bounds(&mut v, clock);
        assert!(
            time.left() >= viewport.left() && time.right() <= viewport.right() + px(1.),
            "font {base}: {time:?} vs {viewport:?}"
        );
    }
}

/// Acceptance 1 and 3, the panel's share: at a simulation run's breakpoint the panel lists what
/// is held with its owner and line, each target's state or why it is not known, each armed
/// observer with the start of its interval or that its window is not open, the count the engine
/// left out, and the monitor's last value with its origin, the source `시뮬레이션` and its age at
/// the halt (130 ns, the value at 100 ns). In English the same rows. The slips: a held resource
/// without its line or its owner, a target never read shown as a state, an unanswered read shown
/// as no read, an observer's interval without its clock, a count past the bound dropped, a value
/// without its source or age, a word outside the fixed vocabulary for a state.
#[gpui::test]
fn the_panel_shows_the_halts_inspection_with_the_runs_monitor_values(cx: &mut TestAppContext) {
    let korean = shown(
        cx,
        Korean,
        station(Source::Simulated),
        halted(
            false,
            DebugState::AtBreakpoint,
            Some(inspection(Source::Simulated)),
        ),
    );
    let info = |text: &str| (text.to_owned(), Icon::Info);
    let warning = |text: &str| (text.to_owned(), Icon::Warning);
    assert_eq!(
        korean,
        [
            info(
                "잡고 있는 자원 · main · 상태 쌍 output · 놓는 동작 off · test · example.hbt · 8줄"
            ),
            info("잡고 있는 자원 · 핸들 log · uart.capture · 파일 범위 · example.hbt · 3줄"),
            info("잡고 있는 자원 · ign · 상태 쌍 contact · 놓는 동작 open · 수동 조작"),
            warning("타깃 상태 · probe · 알 수 없음 · 이 실행에서 읽지 않음"),
            warning("타깃 상태 · jtag · 알 수 없음 · 마지막 읽기 실패"),
            info("타깃 상태 · swd · halted · 측정 · 시뮬레이션 · 나이 30 ns · 가상 시계"),
            info(
                "준비된 관측자 · watch never · uart.line · example.hbt · 5줄 · 판정 구간 시작 0 ns · 가상 시계"
            ),
            info("준비된 관측자 · expect · uart.line · example.hbt · 9줄 · 판정 구간 시작 전"),
            info("준비된 관측자 · 그 밖에 2개"),
            warning("이름 · 알 수 없음(엔진이 이름의 값을 알리지 않음)"),
            info("역할 읽기 · uart.line.text · READY · 측정 · 시뮬레이션 · 나이 30 ns · 가상 시계"),
        ]
    );
    let english = shown(
        cx,
        English,
        station(Source::Simulated),
        halted(
            false,
            DebugState::AtFailure,
            Some(inspection(Source::Simulated)),
        ),
    );
    assert_eq!(
        english
            .iter()
            .map(|(text, _)| text.as_str())
            .collect::<Vec<_>>(),
        [
            "Held resource · main · state pair output · released by off · test · example.hbt · line 8",
            "Held resource · handle log · uart.capture · file scope · example.hbt · line 3",
            "Held resource · ign · state pair contact · released by open · manual operation",
            "Target state · probe · Unknown · not read in this run",
            "Target state · jtag · Unknown · last read Failed",
            "Target state · swd · halted · Measurement · Simulation · Age 30 ns · Virtual clock",
            "Armed observer · watch never · uart.line · example.hbt · line 5 · judged from 0 ns · Virtual clock",
            "Armed observer · expect · uart.line · example.hbt · line 9 · window not yet open",
            "Armed observer · 2 more",
            "Names · Unknown (the engine reported no names)",
            "Role reading · uart.line.text · READY · Measurement · Simulation · Age 30 ns · Virtual clock",
        ]
    );
}

/// A halt without anything held, no target and no monitor value says each, the target and the
/// values with `쓸 수 없음(이유)`; a bench run's value names its bench driver and that the panel
/// does not know its verification level (no registry is given here; with one, `fu_run2`). The
/// slips: an empty list drawn as nothing (absent
/// shown as clean), a run without a debugger shown with a made-up target, a bench value without
/// its source's level.
#[gpui::test]
fn what_a_halt_lacks_is_said_and_a_bench_value_names_its_driver(cx: &mut TestAppContext) {
    let empty = Inspection {
        held: vec![],
        held_omitted: 0,
        targets: vec![],
        targets_omitted: 0,
        observers: vec![],
        observers_omitted: 0,
        bindings: None,
        stopped_by: None,
    };
    let mut nothing = station(Source::Simulated);
    nothing.run_monitor = None;
    let rows = shown(
        cx,
        Korean,
        nothing,
        halted(false, DebugState::Paused, Some(empty.clone())),
    );
    assert_eq!(
        rows,
        [
            ("잡고 있는 자원 없음".to_owned(), Icon::Info),
            (
                "타깃 상태 · 쓸 수 없음(이 실행에 디버거 역할 없음)".to_owned(),
                Icon::Warning
            ),
            ("준비된 관측자 없음".to_owned(), Icon::Info),
            (
                "이름 · 알 수 없음(엔진이 이름의 값을 알리지 않음)".to_owned(),
                Icon::Warning
            ),
            (
                "역할 읽기 · 쓸 수 없음(이 실행의 모니터 값 없음)".to_owned(),
                Icon::Warning
            ),
        ]
    );
    let bench = shown(
        cx,
        Korean,
        station(Source::Bench),
        halted(true, DebugState::Paused, Some(empty)),
    );
    assert_eq!(
        bench.last().map(|(text, _)| text.as_str()),
        Some(
            "역할 읽기 · uart.line.text · READY · 측정 · 벤치 드라이버 · 검증 수준 알 수 없음 · 나이 30 ns · 엔진 시계"
        )
    );
}

/// MON-FIX2 (J166): in one engine session the next run has the ended run's id, and it halts at
/// its first line before its first batch (a breakpoint there). The station still holds the ended
/// run's monitor of that engine session and id (number 1, finished); the next run was asked to
/// start when the station's next run monitor number was 2. Its inspection says it has no monitor
/// values and its Output tab shows none of the ended run's console lines; its first batch (number
/// 2) makes the values and lines its own. The slip: the ended run's role readings and console
/// shown as the next run's because its engine session and id are the same.
#[gpui::test]
fn the_next_run_of_an_id_shows_none_of_the_ended_runs_values(cx: &mut TestAppContext) {
    let drawn = |v: &mut VisualTestContext, line: &str| {
        let selector = hbs_ui::text_selector(line);
        v.debug_bounds(Box::leak(selector.into_boxed_str()))
            .is_some()
    };
    let monitor_of = |state: &mut StationSnapshot, opened: u64, finished: bool, line: &str| {
        let held = Arc::make_mut(state.run_monitor.as_mut().unwrap());
        let monitor = Arc::make_mut(&mut held.monitor);
        monitor.opened = opened;
        monitor.finished = finished;
        Arc::make_mut(&mut monitor.batches[0]).console = vec![line.into()];
    };
    let mut ended = station(Source::Simulated);
    monitor_of(&mut ended, 1, true, "ended run");
    let empty = Inspection {
        held: vec![],
        held_omitted: 0,
        targets: vec![],
        targets_omitted: 0,
        observers: vec![],
        observers_omitted: 0,
        bindings: None,
        stopped_by: None,
    };
    let mut next = halted(false, DebugState::AtBreakpoint, Some(empty));
    Arc::make_mut(next.current.as_mut().unwrap()).monitor_from = 2;
    let (mut v, panel, s) = crate::support::open(cx, |_, s, a, w, c| {
        a.update(c, |a, c| a.set_language(Korean, c));
        create_run_panel(s, a, 0, w, c)
    });
    v.update(|_, cx| {
        panel.update(cx, |p, cx| p.select_tab(hbs_view_run::PanelTab::Output, cx));
        s.station().update(cx, |st, cx| {
            hbs_station::fixtures::publish(st, ended.clone(), cx)
        });
        s.runs().update(cx, |r, cx| fixtures::publish(r, next, cx));
    });
    let readings = |v: &mut VisualTestContext| -> Vec<String> {
        draw(v);
        v.update(|_, cx| panel.read(cx).inspection())
            .iter()
            .map(|(text, _)| text.to_string())
            .filter(|text| text.starts_with("역할 읽기"))
            .collect()
    };
    assert_eq!(
        readings(&mut v),
        ["역할 읽기 · 쓸 수 없음(이 실행의 모니터 값 없음)"]
    );
    assert!(!drawn(&mut v, "ended run"), "the ended run's console");
    // The next run's first batch opens the station's run monitor number 2.
    let mut first = ended;
    monitor_of(&mut first, 2, false, "next run");
    Arc::make_mut(
        &mut Arc::make_mut(&mut Arc::make_mut(first.run_monitor.as_mut().unwrap()).monitor).batches
            [0],
    )
    .readings = vec![reading("uart", "line", "text", "BOOT", Source::Simulated)];
    v.update(|_, cx| {
        s.station()
            .update(cx, |st, cx| hbs_station::fixtures::publish(st, first, cx))
    });
    assert_eq!(
        readings(&mut v),
        ["역할 읽기 · uart.line.text · BOOT · 측정 · 시뮬레이션 · 나이 30 ns · 가상 시계"]
    );
    assert!(drawn(&mut v, "next run"), "the next run's console");
}
/// Fix round 1 (the review's F2), the panel's share: a bench halt holds the fan's pair and an
/// unread target; at the same halt (its token, its receipt time) the run's inspection is the one
/// the engine sent again after the manual stop and read, and the panel's rows are the new ones:
/// no pair, the target's state from the bench driver. The slip: rows kept for the halt's token
/// (the pair the engine no longer holds shown as held).
#[gpui::test]
fn the_panel_shows_the_halts_inspection_now(cx: &mut TestAppContext) {
    let before = Inspection {
        held: vec![HeldEntry {
            kind: Known::Known(HeldKind::Pair),
            role: "cooler".into(),
            pair: Some("running".into()),
            stream: None,
            handle: None,
            release: Some("stop".into()),
            by: Known::Known(HeldBy::Test),
            step: Some(line(4)),
        }],
        held_omitted: 0,
        targets: vec![TargetEntry {
            role: "probe".into(),
            outcome: None,
            state: None,
        }],
        targets_omitted: 0,
        observers: vec![],
        observers_omitted: 0,
        bindings: None,
        stopped_by: None,
    };
    let after = Inspection {
        held: vec![],
        targets: vec![TargetEntry {
            role: "probe".into(),
            outcome: Some(Known::Known(ManualCompletion::Done)),
            state: Some(reading("probe", "state", "state", "halted", Source::Bench)),
        }],
        ..before.clone()
    };
    let (mut v, panel, s) = crate::support::open(cx, |_, s, a, w, c| {
        a.update(c, |a, c| a.set_language(Korean, c));
        create_run_panel(s, a, 0, w, c)
    });
    let halt = halted(true, DebugState::AtFailure, Some(before));
    let mut again = halt.clone();
    {
        let run = Arc::make_mut(again.current.as_mut().unwrap());
        Arc::make_mut(run.debug.as_mut().unwrap()).inspection = Some(after);
    }
    let rows = |v: &mut gpui::VisualTestContext| -> Vec<String> {
        draw(v);
        v.update(|_, cx| panel.read(cx).inspection())
            .iter()
            .map(|(text, _)| text.to_string())
            .filter(|text| !text.starts_with("역할 읽기"))
            .collect()
    };
    v.update(|_, cx| {
        s.station().update(cx, |st, cx| {
            hbs_station::fixtures::publish(st, station(Source::Bench), cx)
        });
        s.runs().update(cx, |r, cx| fixtures::publish(r, halt, cx));
    });
    assert_eq!(
        rows(&mut v),
        [
            "잡고 있는 자원 · cooler · 상태 쌍 running · 놓는 동작 stop · test · example.hbt · 4줄",
            "타깃 상태 · probe · 알 수 없음 · 이 실행에서 읽지 않음",
            "준비된 관측자 없음",
            "이름 · 알 수 없음(엔진이 이름의 값을 알리지 않음)",
        ]
    );
    v.update(|_, cx| s.runs().update(cx, |r, cx| fixtures::publish(r, again, cx)));
    assert_eq!(
        rows(&mut v),
        [
            "잡고 있는 자원 없음",
            "타깃 상태 · probe · halted · 측정 · 벤치 드라이버 · 검증 수준 알 수 없음 · 나이 30 ns · 엔진 시계",
            "준비된 관측자 없음",
            "이름 · 알 수 없음(엔진이 이름의 값을 알리지 않음)",
        ]
    );
}

/// FU-RUN: a role reading's and a read target's value, origin and source are the monitor's words
/// for the same value (`hbs_station::monitor::reading_text_in`, which the monitor's rows also
/// show), in both languages: values of several kinds, origins and sources, one of each unknown to
/// this version. A bench driver's value names no level: which capability a reading belongs to is
/// its type's declaration, and no registry is given here (with one, `fu_run2`). The slips: the
/// panel making words of
/// its own (a word the monitor would not show for the same value), a bench value given a level
/// the panel does not know, an unknown origin or source left out.
#[gpui::test]
fn a_values_words_are_the_monitors_words(cx: &mut TestAppContext) {
    let with = |role: &str, name: &str, field: &str, value, origin, source| MonitorReading {
        value: Some(value),
        origin,
        source,
        ..reading(role, name, field, "unused", Source::Bench)
    };
    let readings = vec![
        with(
            "fan",
            "speed",
            "level",
            EvidenceValue::Integer(1200),
            Known::Known(Origin::SetpointReadback),
            Known::Known(Source::Bench),
        ),
        with(
            "main",
            "output",
            "voltage",
            EvidenceValue::Quantity {
                value: hbs_schema::Decimal::parse("12.5").unwrap(),
                unit: "V".into(),
            },
            Known::Known(Origin::Commanded),
            Known::Known(Source::Bench),
        ),
        with(
            "relay",
            "state",
            "closed",
            EvidenceValue::Bool(true),
            Known::Unrecognized("estimated".into()),
            Known::Known(Source::Bench),
        ),
        with(
            "uart",
            "line",
            "text",
            EvidenceValue::List(vec!["READY".into(), "OK".into()]),
            Known::Known(Origin::Unknown),
            Known::Unrecognized("replayed".into()),
        ),
    ];
    let target = with(
        "swd",
        "state",
        "state",
        EvidenceValue::Bool(false),
        Known::Known(Origin::Measured),
        Known::Known(Source::Bench),
    );
    let halt = Inspection {
        held: vec![],
        held_omitted: 0,
        targets: vec![TargetEntry {
            role: "swd".into(),
            outcome: Some(Known::Known(ManualCompletion::Done)),
            state: Some(target.clone()),
        }],
        targets_omitted: 0,
        observers: vec![],
        observers_omitted: 0,
        bindings: None,
        stopped_by: None,
    };
    let mut state = station(Source::Bench);
    let batch = Arc::make_mut(&mut Arc::make_mut(&mut state.bench.monitor).batches[0]);
    batch.readings = readings.clone();
    for (lang, reading_head, target_head, age) in [
        (Korean, "역할 읽기", "타깃 상태", "나이 30 ns · 엔진 시계"),
        (
            English,
            "Role reading",
            "Target state",
            "Age 30 ns · Engine clock",
        ),
    ] {
        let rows: Vec<String> = shown(
            cx,
            lang,
            state.clone(),
            halted(true, DebugState::Paused, Some(halt.clone())),
        )
        .into_iter()
        .map(|(text, _)| text)
        .collect();
        let words = |r: &MonitorReading| {
            let model = lang.select(
                hbs_schema::language::Language::English,
                hbs_schema::language::Language::Korean,
            );
            hbs_station::monitor::reading_text_in(model, r, None)
        };
        let mut expected = vec![format!("{target_head} · swd · {} · {age}", words(&target))];
        expected.extend(readings.iter().map(|r| {
            format!(
                "{reading_head} · {}.{}.{} · {} · {age}",
                r.role,
                r.reading,
                r.field,
                words(r)
            )
        }));
        let shown: Vec<&String> = rows
            .iter()
            .filter(|row| row.starts_with(target_head) || row.starts_with(reading_head))
            .collect();
        assert_eq!(shown, expected.iter().collect::<Vec<_>>(), "{lang:?}");
    }
    // The words themselves, by hand: the ones both views showed before they shared them.
    let korean = shown(
        cx,
        Korean,
        state,
        halted(true, DebugState::Paused, Some(halt)),
    );
    let texts: Vec<&str> = korean.iter().map(|(text, _)| text.as_str()).collect();
    for row in [
        "타깃 상태 · swd · 아니요 · 측정 · 벤치 드라이버 · 검증 수준 알 수 없음 · 나이 30 ns · 엔진 시계",
        "역할 읽기 · fan.speed.level · 1200 · 설정값 되읽기 · 벤치 드라이버 · 검증 수준 알 수 없음 · 나이 30 ns · 엔진 시계",
        "역할 읽기 · main.output.voltage · 12.5 V · 지령 · 벤치 드라이버 · 검증 수준 알 수 없음 · 나이 30 ns · 엔진 시계",
        "역할 읽기 · relay.state.closed · 예 · 이 버전이 모르는 값 estimated · 벤치 드라이버 · 검증 수준 알 수 없음 · 나이 30 ns · 엔진 시계",
        "역할 읽기 · uart.line.text · READY · OK · 알 수 없음 · 이 버전이 모르는 값 replayed · 나이 30 ns · 엔진 시계",
    ] {
        assert!(texts.contains(&row), "{row}: {texts:#?}");
    }
}

/// Only a halt is inspected: a run that goes on, one whose stop was asked, and one that ended
/// show nothing, though their last observation carries an inspection (design 8: a value of a
/// running run could be stale). Past the panel's bound the rows are counted with the engine's.
/// The slips: a running run's inspection drawn, a halt's kept after the run went on, a long list
/// drawn whole or cut without a count.
#[gpui::test]
fn only_a_halt_is_inspected_and_a_long_list_is_counted(cx: &mut TestAppContext) {
    for state in [DebugState::Running, DebugState::StopRequested] {
        let rows = shown(
            cx,
            Korean,
            station(Source::Simulated),
            halted(false, state, Some(inspection(Source::Simulated))),
        );
        assert!(rows.is_empty(), "{state:?}: {rows:#?}");
    }
    let mut ended = halted(
        false,
        DebugState::AtFailure,
        Some(inspection(Source::Simulated)),
    );
    Arc::make_mut(ended.current.as_mut().unwrap()).phase = Phase::Ended;
    assert!(shown(cx, Korean, station(Source::Simulated), ended).is_empty());
    let mut many = inspection(Source::Simulated);
    many.held = (1..=hbs_view_run::INSPECTION_ROWS_MAX as u32 + 2)
        .map(|n| held(HeldKind::Pair, "main", HeldBy::Test, Some(n)))
        .collect();
    many.held_omitted = 5;
    let rows = shown(
        cx,
        Korean,
        station(Source::Simulated),
        halted(false, DebugState::Paused, Some(many)),
    );
    let held_rows: Vec<_> = rows
        .iter()
        .filter(|(text, _)| text.starts_with("잡고 있는 자원"))
        .map(|(text, _)| text.as_str())
        .collect();
    assert_eq!(held_rows.len(), hbs_view_run::INSPECTION_ROWS_MAX + 1);
    assert_eq!(held_rows.last(), Some(&"잡고 있는 자원 · 그 밖에 7개"));
}

/// Review L13 (package UXR-VIS): the readings table's reading, origin, source and clock columns
/// keep their place when a stop brings a longer value; only the value column takes the rest.
/// Catches the columns measured from the values of each stop, which moved at every stop.
#[gpui::test]
fn the_readings_columns_stay_put_when_a_value_grows(cx: &mut TestAppContext) {
    use gpui::{px, size};
    let (mut v, _, s) = crate::support::open(cx, |_, s, a, w, c| {
        a.update(c, |a, c| a.set_language(English, c));
        create_run_panel(s, a, 0, w, c)
    });
    v.simulate_resize(size(px(840.), px(500.)));
    v.update(|_, cx| {
        s.station().update(cx, |st, cx| {
            hbs_station::fixtures::publish(st, station(Source::Simulated), cx)
        });
    });
    let columns = |v: &mut VisualTestContext, value: &str| {
        let mut halt = inspection(Source::Simulated);
        halt.targets[2].state = Some(reading("swd", "state", "state", value, Source::Simulated));
        v.update(|_, cx| {
            s.runs().update(cx, |r, cx| {
                fixtures::publish(r, halted(false, DebugState::AtBreakpoint, Some(halt)), cx)
            })
        });
        draw(v);
        [0, 2, 3, 4].map(|j| {
            v.debug_bounds(Box::leak(format!("inspect-column-{j}").into_boxed_str()))
                .unwrap_or_else(|| panic!("column {j}"))
        })
    };
    let short = columns(&mut v, "halted");
    let long = columns(
        &mut v,
        "halted after a long run with a value that is far wider than its column",
    );
    for (before, after) in short.iter().zip(&long) {
        assert_eq!(before.left(), after.left());
        assert_eq!(before.size.width, after.size.width);
    }
}

/// UXR-W3J: a halt's names of every state and what stopped a halt at a failure (one verdict line),
/// by hand, for a start that asked for the values.
pub(super) fn named(source: Source) -> Inspection {
    use hbs_runs::{BindingEntry, BindingKind, BindingState, MissingWhy, StopCause, StoppedBy};
    use hbs_runs::{StoppedVerdict, fixtures::spelled};
    let volts = |text: &str, unit: &str| {
        spelled(&hbs_schema::Value::Quantity(hbs_schema::Quantity {
            value: hbs_schema::Decimal::parse(text).unwrap(),
            unit: hbs_schema::UnitTable::product()
                .lookup(unit)
                .unwrap()
                .clone(),
        }))
    };
    let name = |name: &str, kind: BindingKind, at: u32, state: BindingState| BindingEntry {
        kind: Known::Known(kind),
        name: name.into(),
        step: line(at),
        state: Known::Known(state),
        value: None,
        origin: None,
        computed_from: None,
        not_known: false,
        why: None,
    };
    let mut inspection = inspection(source);
    inspection.bindings = Some((
        vec![
            BindingEntry {
                value: Some(volts("3.30", "V")),
                origin: Some(Known::Known(Origin::Measured)),
                ..name("supply", BindingKind::Let, 6, BindingState::Value)
            },
            BindingEntry {
                value: Some(spelled(&hbs_schema::Value::Int(2))),
                ..name("channel", BindingKind::Loop, 7, BindingState::Value)
            },
            // A copy of the loop variable: a `let` value without an origin (fix round 2, F2).
            BindingEntry {
                value: Some(spelled(&hbs_schema::Value::Int(2))),
                ..name("copy", BindingKind::Let, 8, BindingState::Value)
            },
            name("current", BindingKind::Let, 10, BindingState::Empty),
            BindingEntry {
                why: Some(Known::Known(MissingWhy::Failed)),
                ..name("limit", BindingKind::Let, 14, BindingState::Missing)
            },
            BindingEntry {
                why: Some(Known::Known(MissingWhy::Errored)),
                ..name("reply", BindingKind::Let, 15, BindingState::Missing)
            },
            name("seed", BindingKind::Let, 16, BindingState::Sensitive),
            BindingEntry {
                value: Some(spelled(&hbs_schema::Value::Word(
                    hbs_schema::fixtures::name("unknown"),
                ))),
                origin: Some(Known::Known(Origin::SetpointReadback)),
                not_known: true,
                ..name("mode", BindingKind::Let, 17, BindingState::Value)
            },
        ],
        2,
    ));
    inspection.stopped_by = Some(StoppedBy {
        cause: Known::Known(StopCause::Failure),
        step: Some(line(11)),
        verdicts: vec![StoppedVerdict {
            step: line(11),
            mode: Known::Known(ObserverMode::Expect),
            verdict: Known::Known(hbs_schema::VerdictKind::Fail),
            reason: None,
            value: Some(volts("0.120", "A")),
            origin: Some(Known::Known(Origin::Measured)),
            evidence: Some(TimeInterval {
                earliest: Some(Nanos(400)),
                latest: Nanos(400),
            }),
            clock: Some(Known::Known(ClockName::Virtual)),
        }],
        verdicts_omitted: 0,
    });
    inspection
}

/// Acceptance ACC-7.44, the panel's share: at a failure the section `멈춘 까닭` heads the tab
/// (its cause and line, then the verdict line with the observed value, origin, source, clock
/// and interval), and the section `이름` lists each name with its kind, its value or why it has
/// none in the availability words, its origin (a loop variable's: the plan wrote it), the run's
/// source and its line, the sensitive one masked, the "not known" word beside `알 수 없음`, and
/// the engine's count past its bound. In English the same rows. The slips: a name without a
/// value drawn as 0 or an empty text, a loop variable's origin drawn as a measurement or a
/// command, a sensitive value shown, the cause below the other sections or missing, the
/// verdict's value recomputed.
#[gpui::test]
fn the_names_and_the_stop_cause_are_drawn_as_the_engine_gave_them(cx: &mut TestAppContext) {
    let pick = |rows: Vec<(String, Icon)>| -> Vec<String> {
        rows.into_iter()
            .map(|(text, _)| text)
            .filter(|text| {
                ["멈춘 까닭", "이름", "Stopped by", "Names"]
                    .iter()
                    .any(|head| text.starts_with(head))
            })
            .collect()
    };
    let at_failure = || halted(false, DebugState::AtFailure, Some(named(Source::Simulated)));
    let korean = shown(cx, Korean, station(Source::Simulated), at_failure());
    assert!(korean[0].0.starts_with("멈춘 까닭"), "{korean:#?}");
    assert_eq!(
        pick(korean),
        [
            "멈춘 까닭 · 실패 · example.hbt · 11줄",
            "멈춘 까닭 · 실패 · 기대 쓸 수 없음(실행한 바이트 없음) · 관측 0.120 A · 측정 · 시뮬레이션 · 가상 · 400 ns..400 ns · example.hbt · 11줄",
            "이름",
            "이름 · supply · let · 3.30 V · 측정 · 시뮬레이션 · example.hbt · 6줄",
            "이름 · channel · for each · 2 · 없음(계획이 적은 값) · 시뮬레이션 · example.hbt · 7줄",
            "이름 · copy · let · 2 · 없음(계획이 적은 값) · 시뮬레이션 · example.hbt · 8줄",
            "이름 · current · let · 쓸 수 없음(아직 닿지 않음) · 시뮬레이션 · example.hbt · 10줄",
            "이름 · limit · let · 쓸 수 없음(값을 내지 못함 · 실패) · 시뮬레이션 · example.hbt · 14줄",
            "이름 · reply · let · 쓸 수 없음(값을 내지 못함 · 오류) · 시뮬레이션 · example.hbt · 15줄",
            "이름 · seed · let · 쓸 수 없음(민감한 읽기 · 값 가림) · 시뮬레이션 · example.hbt · 16줄",
            "이름 · mode · let · unknown · 알 수 없음 · 설정값 되읽기 · 시뮬레이션 · example.hbt · 17줄",
            "이름 · 외 2개",
        ]
    );
    let english = shown(cx, English, station(Source::Simulated), at_failure());
    assert_eq!(
        pick(english),
        [
            "Stopped by · Failed · example.hbt · line 11",
            "Stopped by · Failed · expected Unavailable (executed bytes unavailable) · observed 0.120 A · Measurement · Simulation · Virtual · 400 ns..400 ns · example.hbt · line 11",
            "Names",
            "Names · supply · let · 3.30 V · Measurement · Simulation · example.hbt · line 6",
            "Names · channel · for each · 2 · None (written in the plan) · Simulation · example.hbt · line 7",
            "Names · copy · let · 2 · None (written in the plan) · Simulation · example.hbt · line 8",
            "Names · current · let · Unavailable (not reached yet) · Simulation · example.hbt · line 10",
            "Names · limit · let · Unavailable (gave no value · failed) · Simulation · example.hbt · line 14",
            "Names · reply · let · Unavailable (gave no value · error) · Simulation · example.hbt · line 15",
            "Names · seed · let · Unavailable (sensitive reading · value masked) · Simulation · example.hbt · line 16",
            "Names · mode · let · unknown · Unknown · Setpoint readback · Simulation · example.hbt · line 17",
            "Names · 2 more",
        ]
    );
}

/// What the engine did not give is `알 수 없음` where it would stand: a failure without a cause,
/// a halt of a start that did not ask for the names; an error's stop without a verdict line says
/// where its detail is; a halt with no names says so; a breakpoint has no cause; a run that goes
/// on has neither section. The slips: a missing cause drawn as none or as a pass, unasked names
/// drawn as an empty list, a cause at a breakpoint, a section of a running run.
#[gpui::test]
fn what_the_engine_did_not_give_is_unknown_and_a_running_run_has_no_section(
    cx: &mut TestAppContext,
) {
    use hbs_runs::{StopCause, StoppedBy};
    let first = |cx: &mut TestAppContext, state, inspection| {
        let rows = shown(
            cx,
            Korean,
            station(Source::Simulated),
            halted(false, state, Some(inspection)),
        );
        rows.into_iter().map(|(text, _)| text).collect::<Vec<_>>()
    };
    let mut untold = named(Source::Simulated);
    untold.stopped_by = None;
    let rows = first(cx, DebugState::AtFailure, untold);
    assert_eq!(rows[0], "멈춘 까닭 · 알 수 없음(엔진이 알리지 않음)");
    let mut errored = named(Source::Simulated);
    errored.stopped_by = Some(StoppedBy {
        cause: Known::Known(StopCause::Error),
        step: Some(line(19)),
        verdicts: Vec::new(),
        verdicts_omitted: 0,
    });
    let rows = first(cx, DebugState::AtFailure, errored);
    assert_eq!(
        rows[0],
        "멈춘 까닭 · 오류 · example.hbt · 19줄 · 세부는 결과의 그 줄에 있음"
    );
    assert!(!rows[1].starts_with("멈춘 까닭"), "{rows:#?}");
    let mut lineless = named(Source::Simulated);
    if let Some(stopped) = lineless.stopped_by.as_mut() {
        stopped.step = None;
    }
    let rows = first(cx, DebugState::AtFailure, lineless);
    assert_eq!(rows[0], "멈춘 까닭 · 실패 · 줄 알 수 없음");
    let rows = first(cx, DebugState::AtFailure, inspection(Source::Simulated));
    assert!(
        !rows.iter().any(|row| row.starts_with("멈춘 까닭")),
        "{rows:#?}"
    );
    assert!(rows.contains(&"이름 · 알 수 없음(엔진이 이름의 값을 알리지 않음)".to_owned()));
    let mut nameless = inspection(Source::Simulated);
    nameless.bindings = Some((Vec::new(), 0));
    let rows = first(cx, DebugState::AtBreakpoint, nameless);
    assert!(rows.contains(&"이름 없음".to_owned()), "{rows:#?}");
    assert!(!rows.iter().any(|row| row.starts_with("멈춘 까닭")));
    for state in [DebugState::Running, DebugState::StopRequested] {
        assert!(
            first(cx, state, named(Source::Simulated)).is_empty(),
            "{state:?}"
        );
    }
}
