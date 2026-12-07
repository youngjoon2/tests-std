//! Package FU-RUN2: the assembly gives the run panel the registry it gives the monitor, so that a
//! bench halt's values name the verification level of their own capability. Windowless: the
//! scenario project with the std pack's registry of the scratch product place, a bench
//! connection held by the station's fixture peer (no device, no port), a hand bench halt in the
//! runs model. No sleep, no OS input.

use std::sync::Arc;

use gpui::TestAppContext;
use hbs_runs::{DebugState, Inspection, Known};
use hbs_schema::{ClockName, Nanos, Origin, Source, TimeInterval};
use hbs_station::{
    BenchChannel, BenchDevice, BenchEvidence, BenchObservation, BenchPhase, DeviceIdentity,
    DevicePhase, EvidenceKind, EvidenceSource, EvidenceSubject, EvidenceValue,
    fixtures::{BenchBarrier, attach_bench, publish},
    monitor::{MonitorReading, MonitorSession, MonitorSnapshot, MonitorUpdate},
};

use crate::{scenario::start_scenario, support::ScratchApp};

fn evidence(
    kind: EvidenceKind,
    role: Option<&str>,
    name: Option<&str>,
    value: &str,
) -> BenchEvidence {
    let role_type = kind == EvidenceKind::RoleType;
    BenchEvidence {
        kind: Known::Known(kind),
        source: Known::Known(if role_type {
            EvidenceSource::Profile
        } else {
            EvidenceSource::Engine
        }),
        subject: EvidenceSubject {
            role: role.map(str::to_owned),
            name: name.map(str::to_owned),
            ..Default::default()
        },
        unavailable: None,
        requested: role_type.then(|| EvidenceValue::Text(value.into())),
        observed: (!role_type).then(|| EvidenceValue::Text(value.into())),
        origin: None,
        clock: None,
        detail: None,
    }
}

fn reading(name: &str, field: &str, text: &str) -> MonitorReading {
    MonitorReading {
        role: "psu".into(),
        reading: name.into(),
        field: field.into(),
        value: Some(EvidenceValue::Text(text.into())),
        origin: Known::Known(Origin::Measured),
        source: Known::Known(Source::Bench),
        clock: Known::Known(ClockName::Engine),
        interval: Some(TimeInterval {
            earliest: Some(Nanos(100)),
            latest: Nanos(100),
        }),
    }
}

/// Acceptance 3: the run panel of the assembly knows the registry the monitor knows. At a bench
/// halt, `psu` is a `supply` (the std pack's type) wired to `rail`, whose base capability the
/// engine observed `declared` and `watchdog` `self_simulated`: `psu.output` (base) names
/// `선언됨`, `psu.watchdog_state` (`watchdog`) `자기 시뮬레이션과 일치`. The slip: the assembly not
/// giving the run panel the registry (both values `검증 수준 알 수 없음`, as before FU-RUN2).
#[gpui::test]
fn the_run_panel_knows_the_monitors_registry_and_names_each_bench_values_level(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("fu-run2-registry");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = start_scenario(cx, &scratch, None);
    let (station, runs, panel) = h.read(|a, _| {
        (
            a.models().station().unwrap().clone(),
            a.models().runs().unwrap().clone(),
            a.run_panel().unwrap(),
        )
    });
    let peer = BenchBarrier::default();
    station.update(&mut h.cx, |s, cx| {
        attach_bench(s, 7, peer.clone(), cx);
        let mut snapshot = (*s.snapshot()).clone();
        snapshot.bench.connection = Some(7);
        snapshot.bench.observing = Some(7);
        snapshot.bench.observation = Some(Arc::new(BenchObservation {
            session: 7,
            revision: Some(2),
            idle_time: None,
            closed: false,
            state: Known::Known(BenchPhase::Paused),
            fingerprint: Some("a".repeat(64)),
            devices: vec![BenchDevice {
                device: "rail".into(),
                connection: "bus".into(),
                state: Known::Known(DevicePhase::Connected),
                identity: Known::Known(DeviceIdentity::Matched),
                unreadable_protection: None,
                unverified_safety: None,
                evidence: vec![
                    evidence(
                        EvidenceKind::Verification,
                        None,
                        Some("watchdog"),
                        "self_simulated",
                    ),
                    evidence(EvidenceKind::Verification, None, Some("base"), "declared"),
                ],
            }],
            channels: vec![BenchChannel {
                device: "rail".into(),
                endpoint: "out".into(),
                channel: "1".into(),
                role: Some("psu".into()),
                outcome: None,
                detail: None,
            }],
            permit: None,
            evidence: vec![evidence(
                EvidenceKind::RoleType,
                Some("psu"),
                None,
                "supply",
            )],
            detail: None,
        }));
        snapshot.bench.monitor = Arc::new(MonitorSnapshot {
            session: Some(MonitorSession::Bench(7)),
            batches: [Arc::new(MonitorUpdate {
                session: MonitorSession::Bench(7),
                sequence: 1,
                at: Nanos(120),
                clock: Known::Known(ClockName::Engine),
                readings: vec![
                    reading("output", "on", "ON"),
                    reading("watchdog_state", "state", "ARMED"),
                ],
                device: None,
                console: vec![],
                issues: vec![],
                lost: 0,
            })]
            .into(),
            ..MonitorSnapshot::default()
        });
        publish(s, snapshot, cx);
    });
    // The hand bench halt of connection 7 with an inspection that holds nothing.
    let mut halt = hbs_runs::fixtures::paused_debug(true);
    {
        let run = Arc::make_mut(halt.current.as_mut().unwrap());
        let debug = Arc::make_mut(run.debug.as_mut().unwrap());
        debug.state = Known::Known(DebugState::Paused);
        debug.inspection = Some(Inspection {
            held: vec![],
            held_omitted: 0,
            targets: vec![],
            targets_omitted: 0,
            observers: vec![],
            observers_omitted: 0,
            bindings: None,
            stopped_by: None,
        });
    }
    runs.update(&mut h.cx, |r, cx| hbs_runs::fixtures::publish(r, halt, cx));
    h.settle();
    let rows: Vec<String> = panel
        .read_with(&h.cx, |p, _| p.inspection())
        .iter()
        .map(|(text, _)| text.to_string())
        .filter(|text| text.starts_with("역할 읽기 · "))
        .collect();
    assert_eq!(
        rows,
        [
            "역할 읽기 · psu.output.on · ON · 측정 · 벤치 드라이버 · 선언됨 · 나이 30 ns · 엔진 시계",
            "역할 읽기 · psu.watchdog_state.state · ARMED · 측정 · 벤치 드라이버 · 자기 시뮬레이션과 일치 · 나이 30 ns · 엔진 시계",
        ]
    );
    drop(h);
    scratch.finish();
}
