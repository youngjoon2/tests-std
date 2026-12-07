//! UXR-C4 (ACC-7.46, `ux.md` 7.2 「수동 결과」): the manual results under the monitor's manual line.
use super::*;
use crate::{MonitorPanel, series::ReadingInfo};
use gpui::{AppContext, Entity, TestAppContext, VisualTestContext};
use hbs_schema::{ClockName, Detail, Nanos, Origin, Source, TimeInterval};
use hbs_station::{
    BenchObservation, BenchPhase, EvidenceValue, Station,
    monitor::{
        ManualAt, ManualRequest, ManualResult, MonitorReading, MonitorSession, MonitorShown,
        MonitorSnapshot, RunMonitor, manual_argument,
    },
};
use hbs_ui::UiAppearance;
use std::sync::Arc;

fn entry(
    kind: ManualKind,
    member: &str,
    number: u64,
    outcome: ManualCompletion,
    readings: Option<Vec<MonitorReading>>,
) -> ManualEntry {
    ManualEntry {
        request: ManualRequest {
            session: 8,
            revision: 3,
            at: ManualAt::Idle {
                output_parent: "example/runs".into(),
            },
            target: ManualTarget::Role("main".into()),
            kind: Known::Known(kind),
            member: member.into(),
            args: vec![],
            values: (kind == ManualKind::Read).then_some(true),
        },
        result: ManualResult {
            session: 8,
            directory: format!("example/runs/{number}"),
            number,
            outcome: Known::Known(outcome),
            detail: None,
            readings,
        },
    }
}

fn reading(field: &str, value: EvidenceValue, origin: Origin) -> MonitorReading {
    MonitorReading {
        role: "main".into(),
        reading: "output".into(),
        field: field.into(),
        value: Some(value),
        origin: Known::Known(origin),
        source: Known::Known(Source::Bench),
        clock: Known::Known(ClockName::Engine),
        interval: Some(TimeInterval {
            earliest: Some(Nanos(1_000_000)),
            latest: Nanos(3_000_000),
        }),
    }
}

fn results(kept: impl IntoIterator<Item = ManualEntry>, dropped: u64) -> ManualResults {
    ManualResults {
        kept: kept.into_iter().map(Arc::new).collect(),
        dropped,
    }
}

fn volts(value: i128) -> EvidenceValue {
    EvidenceValue::Quantity {
        value: hbs_schema::Decimal::from_parts(value, 0).unwrap(),
        unit: "V".into(),
    }
}

fn cells(rows: &[ManualRow]) -> Vec<Vec<String>> {
    rows.iter()
        .map(|r| match &r.cells {
            Some(cells) => cells.iter().map(|c| c.to_string()).collect(),
            None => vec![r.label.to_string()],
        })
        .collect()
}

/// The newest result first. A read's row says the request, its outcome word and its event (its
/// folder in the row's whole words), and each field it read has its value, origin, source with the
/// driver's level, clock and interval. A read the device refused and a verb have their outcome in
/// the value's place and no value: not a zero and not the 12 V of the read before. A `done` read
/// whose answer held no values says they are unknown, one of a reading without fields that it
/// read none. The slips: the oldest first, a field without its origin, source or clock, the last
/// values standing in for a refusal, a missing answer shown as an empty or zero value.
#[test]
fn a_result_shows_its_request_outcome_event_and_only_the_values_it_read() {
    let levels = Levels::from([(
        ("main".to_owned(), "output".to_owned()),
        ReadingInfo {
            level: true,
            verification: Some(EvidenceValue::Text("declared".into())),
        },
    )]);
    let mut refused = entry(
        ManualKind::Read,
        "output",
        5,
        ManualCompletion::DeviceRejected,
        None,
    );
    refused.result.detail = Some(Detail {
        kind: "rejected".into(),
        text: Some("EXAMPLE_REFUSAL".into()),
    });
    let mut verb = entry(
        ManualKind::Invoke,
        "set",
        6,
        ManualCompletion::GuardRefused,
        None,
    );
    let argument = |value: &hbs_schema::Value| manual_argument(value).unwrap();
    verb.request.args = vec![
        (
            "voltage".into(),
            argument(&hbs_schema::Value::Quantity(
                hbs_schema::Quantity::parse("48 V", &hbs_schema::UnitTable::product()).unwrap(),
            )),
        ),
        (
            "note".into(),
            argument(&hbs_schema::Value::Text("slow".into())),
        ),
        ("count".into(), argument(&hbs_schema::Value::Int(3))),
    ];
    let read = entry(
        ManualKind::Read,
        "output",
        4,
        ManualCompletion::Done,
        Some(vec![
            reading("voltage", volts(12), Origin::Measured),
            reading(
                "mode",
                EvidenceValue::Text("CV".into()),
                Origin::SetpointReadback,
            ),
        ]),
    );
    let told_none = entry(ManualKind::Read, "output", 7, ManualCompletion::Done, None);
    let no_fields = entry(
        ManualKind::Read,
        "output",
        8,
        ManualCompletion::Done,
        Some(vec![]),
    );
    let all = results([read, refused, verb, told_none, no_fields], 0);
    let korean = rows(UiLanguage::Korean, &all, &levels);
    assert_eq!(
        cells(&korean),
        [
            vec!["읽기 · main.output", "응답 확인", "", "", "", "사건 8"],
            vec!["main.output · 읽은 필드 없음"],
            vec!["읽기 · main.output", "응답 확인", "", "", "", "사건 7"],
            vec!["main.output · 알 수 없음(엔진이 읽은 값을 알리지 않음)"],
            vec![
                "동사 · main.set · voltage 48 V · note \"slow\" · count 3",
                "쓸 수 없음(가드 거부)",
                "",
                "",
                "",
                "사건 6"
            ],
            vec![
                "읽기 · main.output",
                "쓸 수 없음(장비 거부) · rejected · EXAMPLE_REFUSAL",
                "",
                "",
                "",
                "사건 5"
            ],
            vec!["읽기 · main.output", "응답 확인", "", "", "", "사건 4"],
            vec![
                "main.output.voltage",
                "12 V",
                "측정",
                "벤치 드라이버 · 선언됨",
                "엔진 · 1 ms..3 ms",
                ""
            ],
            vec![
                "main.output.mode",
                "\"CV\"",
                "설정값 되읽기",
                "벤치 드라이버 · 선언됨",
                "엔진 · 1 ms..3 ms",
                ""
            ],
        ]
    );
    assert!(
        korean[6].label.ends_with(" · 사건 4 · example/runs/4"),
        "{}",
        korean[6].label
    );
    assert_eq!(
        korean[7].label,
        "main.output.voltage · 12 V · 측정 · 벤치 드라이버 · 선언됨 · 엔진 시계 1000000..3000000 ns"
    );
    let english = rows(UiLanguage::English, &all, &levels);
    assert_eq!(
        cells(&english)
            .into_iter()
            .map(|c| c[..c.len().min(2)].join(" | "))
            .collect::<Vec<_>>(),
        [
            "Read · main.output | Acknowledged",
            "main.output · No fields read",
            "Read · main.output | Acknowledged",
            "main.output · Unknown (the engine reported no values read)",
            "Verb · main.set · voltage 48 V · note \"slow\" · count 3 | Unavailable (guard refused)",
            "Read · main.output | Unavailable (device refused) · rejected · EXAMPLE_REFUSAL",
            "Read · main.output | Acknowledged",
            "main.output.voltage | 12 V",
            "main.output.mode | \"CV\"",
        ]
    );
}

/// The results past the bound are one last line with their number, in each language's form of one
/// and of more; without them there is no such line. The slips: the line missing or first, zero
/// counted, the English plural of one.
#[test]
fn the_results_past_the_bound_are_counted_in_one_line() {
    let last = |lang, dropped| {
        rows(
            lang,
            &results(
                [entry(
                    ManualKind::Invoke,
                    "off",
                    9,
                    ManualCompletion::Done,
                    None,
                )],
                dropped,
            ),
            &Levels::new(),
        )
        .last()
        .unwrap()
        .label
        .to_string()
    };
    assert_eq!(
        last(UiLanguage::Korean, 1),
        "앞의 수동 결과 1건 · 기록에 있음"
    );
    assert_eq!(
        last(UiLanguage::English, 1),
        "1 earlier manual result · in the record"
    );
    assert_eq!(
        last(UiLanguage::Korean, 12),
        "앞의 수동 결과 12건 · 기록에 있음"
    );
    assert_eq!(
        last(UiLanguage::English, 12),
        "12 earlier manual results · in the record"
    );
    assert!(last(UiLanguage::English, 0).starts_with("Verb · main.off"));
}

fn connected(state: &mut hbs_station::StationSnapshot, session: u64) {
    state.generation = 1;
    state.bench.connection = Some(session);
    state.bench.observing = Some(session);
    state.bench.observation = Some(Arc::new(BenchObservation {
        session,
        revision: Some(3),
        closed: false,
        idle_time: None,
        state: Known::Known(BenchPhase::Armed),
        fingerprint: None,
        devices: vec![],
        channels: vec![],
        permit: None,
        detail: None,
        evidence: vec![],
    }));
}

fn publish(
    v: &mut VisualTestContext,
    station: &Entity<Station>,
    change: impl FnOnce(&mut hbs_station::StationSnapshot),
) {
    v.update(|_, cx| {
        station.update(cx, |s, cx| {
            let mut state = (*s.snapshot()).clone();
            change(&mut state);
            hbs_station::fixtures::publish(s, state, cx);
        })
    });
    draw(v);
}

fn draw(v: &mut VisualTestContext) {
    v.run_until_parked();
    v.update(|w, cx| w.draw(cx).clear(cx));
    v.run_until_parked();
}

fn drawn(v: &mut VisualTestContext, text: &str) -> Option<gpui::Bounds<gpui::Pixels>> {
    v.debug_bounds(Box::leak(hbs_ui::text_selector(text).into_boxed_str()))
}

/// The panel draws the connection's results under the manual line, the newest first and the
/// field read under its read; more rows than its place are in a list that draws those in view.
/// Another connection begins with nothing drawn, the window's language words the rows again, and a
/// simulation run's values with no connection stand without the results of the connection that is
/// gone. The slips: a result drawn above the form or not at all, every row drawn, the results
/// of one connection under another or under a simulation run, the rows left in the language before.
#[gpui::test]
fn the_panel_draws_the_results_of_the_connection_it_has(cx: &mut TestAppContext) {
    let station = cx.new(|cx| Station::new(None, cx));
    let bound = station.clone();
    let mut look = None;
    let (panel, v) = cx.add_window_view(|w, cx| {
        let appearance = cx.new(|cx| UiAppearance::defaults(w, cx));
        appearance.update(cx, |a, cx| a.set_language(UiLanguage::Korean, cx));
        look = Some(appearance.clone());
        let mut p = MonitorPanel::new(appearance, 0, cx);
        p.bind(bound, w, cx);
        p.set_visible(true, w, cx);
        p
    });
    let look = look.unwrap();
    v.simulate_resize(gpui::size(gpui::px(1200.), gpui::px(700.)));
    publish(v, &station, |state| connected(state, 8));
    assert!(v.debug_bounds("manual-results").is_none());
    let read = entry(
        ManualKind::Read,
        "output",
        4,
        ManualCompletion::Done,
        Some(vec![reading("voltage", volts(12), Origin::Measured)]),
    );
    let off = entry(ManualKind::Invoke, "off", 2, ManualCompletion::Done, None);
    let kept = results([off, read.clone()], 0);
    publish(v, &station, |state| {
        state.bench.manual_results = Arc::new(kept.clone())
    });
    let form = drawn(v, "수동 조작").expect("the manual line");
    let first = drawn(v, "읽기 · main.output").expect("the newest result");
    let value = drawn(v, "12 V").expect("the value read");
    let second = drawn(v, "동사 · main.off").expect("the result before it");
    assert!(
        form.top() < first.top() && first.top() < value.top() && value.top() < second.top(),
        "{form:?} {first:?} {value:?} {second:?}"
    );
    v.update(|_, cx| look.update(cx, |a, cx| a.set_language(UiLanguage::English, cx)));
    draw(v);
    assert!(drawn(v, "Read · main.output").is_some());
    let mut many: Vec<_> = (1..=15)
        .map(|n| entry(ManualKind::Invoke, "off", n, ManualCompletion::Done, None))
        .collect();
    many.push(read);
    publish(v, &station, |state| {
        state.bench.manual_results = Arc::new(results(many, 3))
    });
    let (count, painted) = v.update(|_, cx| {
        let list = panel.read(cx).manual_list().read(cx);
        (list.count(), list.frame().painted.len())
    });
    assert_eq!(count, 18);
    assert!((1..=7).contains(&painted), "{painted}");
    // Another connection: the station begins an empty list.
    publish(v, &station, |state| {
        connected(state, 9);
        state.bench.manual_results = Arc::default();
    });
    assert!(v.debug_bounds("manual-results").is_none());
    assert!(v.update(|_, cx| panel.read(cx).manual_rows().is_empty()));
    // A simulation run's values while no bench is connected.
    publish(v, &station, |state| {
        state.bench.manual_results = Arc::new(kept);
    });
    assert!(v.debug_bounds("manual-results").is_some());
    publish(v, &station, |state| {
        state.bench.connection = None;
        state.run_monitor = Some(Arc::new(RunMonitor {
            generation: 1,
            run: "00000001".into(),
            monitor: Arc::new(MonitorSnapshot {
                session: Some(MonitorSession::Run("00000001".into())),
                opened: 1,
                ..Default::default()
            }),
        }));
        state.monitor_shown = MonitorShown::Run;
    });
    assert!(v.debug_bounds("manual-results").is_none());
}
