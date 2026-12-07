//! FU-RUN2: at a bench halt the run panel's role readings and read targets say the verification
//! level of each value's own capability, found by the station's one finder over the observation
//! of the run's connection and the registry the host gives (the std pack's, read by the
//! workspace's registry supply from a scratch product place). Hand observations and values, in
//! both languages; no registry, or an observation of another connection, says no level.
use super::*;
use hbs_runs::{DebugState, Inspection, Known, ManualCompletion, TargetEntry};
use hbs_schema::{ClockName, Nanos, Origin, Source, TimeInterval};
use hbs_station::{
    BenchChannel, BenchDevice, BenchEvidence, BenchObservation, BenchPhase, BenchSnapshot,
    DeviceIdentity, DevicePhase, EngineUnavailable, EvidenceKind, EvidenceSource, EvidenceSubject,
    EvidenceValue, StationSnapshot,
    monitor::{MonitorReading, MonitorSession, MonitorShown, MonitorSnapshot, MonitorUpdate},
};
use hbs_ui::UiLanguage::{English, Korean};
use hbs_workspace::{
    Documents, PackPlaceInputs, Project, Registries, RegistryState, ScanLimits,
    scenario_file::RegistrySnapshot,
};
use std::path::Path;

fn copy_folder(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_folder(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// The registry of the std pack in a scratch product place, as the workspace's supply reads it
/// (the registry the assembly gives the monitor and the run panel).
fn std_registry(cx: &mut TestAppContext) -> Arc<RegistrySnapshot> {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap();
    let product = hbs_testkit::scratch_dir("run-view-fu-run2").join("product");
    copy_folder(&repo.join("packs/std"), &product.join("std"));
    let docs = cx.new(Documents::new);
    let project = cx.new(|cx| Project::new(docs.clone(), ScanLimits::PRODUCT, cx));
    let registries = cx.new(|cx| {
        Registries::new(
            PackPlaceInputs::new(Arc::<Path>::from(product.as_path())),
            project,
            docs,
            cx,
        )
    });
    cx.run_until_parked();
    let state = registries.read_with(cx, |r, _| r.state());
    let RegistryState::Ready(ready) = &*state else {
        panic!("the std pack's registry is not ready: {state:?}")
    };
    Arc::new(ready.snapshot().clone())
}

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

fn device(name: &str, levels: &[(&str, &str)]) -> BenchDevice {
    BenchDevice {
        device: name.into(),
        connection: "bus".into(),
        state: Known::Known(DevicePhase::Connected),
        identity: Known::Known(DeviceIdentity::Matched),
        unreadable_protection: None,
        unverified_safety: None,
        evidence: levels
            .iter()
            .map(|(capability, level)| {
                evidence(EvidenceKind::Verification, None, Some(capability), level)
            })
            .collect(),
    }
}

fn channel(device: &str, role: &str) -> BenchChannel {
    BenchChannel {
        device: device.into(),
        endpoint: "out".into(),
        channel: "1".into(),
        role: Some(role.into()),
        outcome: None,
        detail: None,
    }
}

/// Connection `session`'s observation: `psu` is a `supply` wired to `rail` (its base capability
/// `declared`, `watchdog` `self_simulated`, no evidence for `protection`), `swd` a `debugger`
/// wired to `probe` (base `self_simulated`); `fan` has no type.
fn observation(session: u64) -> BenchObservation {
    BenchObservation {
        session,
        revision: Some(1),
        idle_time: None,
        closed: false,
        state: Known::Known(BenchPhase::Paused),
        fingerprint: None,
        devices: vec![
            device("probe", &[("base", "self_simulated")]),
            device(
                "rail",
                &[("watchdog", "self_simulated"), ("base", "declared")],
            ),
        ],
        channels: vec![channel("rail", "psu"), channel("probe", "swd")],
        permit: None,
        evidence: vec![
            evidence(EvidenceKind::RoleType, Some("psu"), None, "supply"),
            evidence(EvidenceKind::RoleType, Some("swd"), None, "debugger"),
        ],
        detail: None,
    }
}

fn reading(role: &str, name: &str, field: &str, text: &str) -> MonitorReading {
    MonitorReading {
        role: role.into(),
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

/// The station holding bench connection 7's monitor, one batch at 120 ns: two readings of `psu`
/// in two capabilities, one in a capability the device has no evidence for, one of an untyped
/// role; and `observed`, the observation of the connection it names.
fn station(observed: Option<u64>) -> StationSnapshot {
    let session = MonitorSession::Bench(7);
    let monitor = Arc::new(MonitorSnapshot {
        session: Some(session.clone()),
        batches: [Arc::new(MonitorUpdate {
            session,
            sequence: 1,
            at: Nanos(120),
            clock: Known::Known(ClockName::Engine),
            readings: vec![
                reading("psu", "output", "on", "ON"),
                reading("psu", "watchdog_state", "state", "ARMED"),
                reading("psu", "protection_state", "voltage", "OK"),
                reading("fan", "speed", "level", "1200"),
            ],
            device: None,
            console: vec![],
            issues: vec![],
            lost: 0,
        })]
        .into(),
        ..MonitorSnapshot::default()
    });
    let mut bench = BenchSnapshot::default();
    bench.connection = Some(7);
    bench.observation = observed.map(|n| Arc::new(observation(n)));
    bench.monitor = monitor;
    StationSnapshot {
        engine: Err(EngineUnavailable::NoPlace),
        session: SessionState::Ready,
        bench,
        generation: 1,
        run_monitor: None,
        monitor_shown: MonitorShown::Bench,
    }
}

/// The hand bench halt of `hbs_runs::fixtures::paused_debug` (connection 7) with a read target
/// `swd`.
fn halted() -> hbs_runs::RunsSnapshot {
    let mut snapshot = fixtures::paused_debug(true);
    let run = Arc::make_mut(snapshot.current.as_mut().unwrap());
    let debug = Arc::make_mut(run.debug.as_mut().unwrap());
    debug.state = Known::Known(DebugState::Paused);
    debug.inspection = Some(Inspection {
        held: vec![],
        held_omitted: 0,
        targets: vec![TargetEntry {
            role: "swd".into(),
            outcome: Some(Known::Known(ManualCompletion::Done)),
            state: Some(reading("swd", "state", "state", "halted")),
        }],
        targets_omitted: 0,
        observers: vec![],
        observers_omitted: 0,
        bindings: None,
        stopped_by: None,
    });
    snapshot
}

/// The panel's target and role reading rows at the halt, given `registry` by its host.
fn shown(
    cx: &mut TestAppContext,
    lang: hbs_ui::UiLanguage,
    registry: Option<Arc<RegistrySnapshot>>,
    observed: Option<u64>,
) -> Vec<String> {
    let (mut v, panel, s) = crate::support::open(cx, |_, s, a, w, c| {
        a.update(c, |a, c| a.set_language(lang, c));
        create_run_panel(s, a, 0, w, c)
    });
    v.update(|_, cx| {
        panel.update(cx, |p, cx| p.set_registry(registry, cx));
        s.station().update(cx, |st, cx| {
            hbs_station::fixtures::publish(st, station(observed), cx)
        });
        s.runs()
            .update(cx, |r, cx| fixtures::publish(r, halted(), cx));
    });
    draw(&mut v);
    v.update(|_, cx| panel.read(cx).inspection())
        .iter()
        .map(|(text, _)| text.to_string())
        .filter(|text| {
            [
                "타깃 상태 · ",
                "역할 읽기 · ",
                "Target state · ",
                "Role reading · ",
            ]
            .iter()
            .any(|head| text.starts_with(head))
        })
        .collect()
}

/// Acceptance 2: with the registry, each bench value names the level of its own capability on
/// its role's device: `psu.output` (base) `선언됨`, `psu.watchdog_state` (`watchdog`) `자기
/// 시뮬레이션과 일치`, the read target `swd.state` (base of its own device) `자기 시뮬레이션과 일치`;
/// a reading of a capability the device has no evidence for, and one of a role the observation
/// does not type, `검증 수준 알 수 없음`. In English the same levels. The slips: one level for
/// every reading of a role (the type's group not read), another role's device's level, a level
/// made up where the observation says none, the target's state without its level, a row in one
/// language only.
#[gpui::test]
fn each_bench_value_names_the_level_of_its_own_capability(cx: &mut TestAppContext) {
    let registry = std_registry(cx);
    assert_eq!(
        shown(cx, Korean, Some(registry.clone()), Some(7)),
        [
            "타깃 상태 · swd · halted · 측정 · 벤치 드라이버 · 자기 시뮬레이션과 일치 · 나이 30 ns · 엔진 시계",
            "역할 읽기 · fan.speed.level · 1200 · 측정 · 벤치 드라이버 · 검증 수준 알 수 없음 · 나이 30 ns · 엔진 시계",
            "역할 읽기 · psu.output.on · ON · 측정 · 벤치 드라이버 · 선언됨 · 나이 30 ns · 엔진 시계",
            "역할 읽기 · psu.protection_state.voltage · OK · 측정 · 벤치 드라이버 · 검증 수준 알 수 없음 · 나이 30 ns · 엔진 시계",
            "역할 읽기 · psu.watchdog_state.state · ARMED · 측정 · 벤치 드라이버 · 자기 시뮬레이션과 일치 · 나이 30 ns · 엔진 시계",
        ]
    );
    assert_eq!(
        shown(cx, English, Some(registry), Some(7)),
        [
            "Target state · swd · halted · Measurement · Bench driver · Matches own simulation · Age 30 ns · Engine clock",
            "Role reading · fan.speed.level · 1200 · Measurement · Bench driver · Verification level unknown · Age 30 ns · Engine clock",
            "Role reading · psu.output.on · ON · Measurement · Bench driver · Declared · Age 30 ns · Engine clock",
            "Role reading · psu.protection_state.voltage · OK · Measurement · Bench driver · Verification level unknown · Age 30 ns · Engine clock",
            "Role reading · psu.watchdog_state.state · ARMED · Measurement · Bench driver · Matches own simulation · Age 30 ns · Engine clock",
        ]
    );
}

/// Acceptance 2: without the registry the panel does not know which capability a reading
/// belongs to, and with an observation of another connection than the run's it knows no
/// evidence of the run's devices: every bench value says `검증 수준 알 수 없음`. The slips: a
/// level guessed without the registry (the device's `base` for every reading), a level taken
/// from another connection's devices.
#[gpui::test]
fn without_the_registry_or_the_runs_observation_no_level_is_named(cx: &mut TestAppContext) {
    let registry = std_registry(cx);
    for (lang, registry, observed, unknown) in [
        (Korean, None, Some(7), "검증 수준 알 수 없음"),
        (English, None, Some(7), "Verification level unknown"),
        (
            Korean,
            Some(registry.clone()),
            Some(8),
            "검증 수준 알 수 없음",
        ),
        (Korean, Some(registry), None, "검증 수준 알 수 없음"),
    ] {
        let rows = shown(cx, lang, registry.clone(), observed);
        assert_eq!(rows.len(), 5, "{rows:#?}");
        for row in &rows {
            assert!(
                row.contains(&format!(" · {unknown} · ")),
                "{lang:?} {observed:?} {}: {row}",
                registry.is_some()
            );
        }
    }
}
