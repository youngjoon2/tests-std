#![cfg(test)]

use crate::support;
use futures::executor::block_on;
use hbs_cli::{MachineLocks, MachineProcesses, OrphanRecovery, SystemProcesses};
use hbs_machine_store::{fixtures as f, read::StoreRoot, write as m};
use hbs_rpc::{Connection, DevicePolicy, Environment, Intake, LaunchSpec, Termination};
use hbs_schema::Nanos;
use hbs_wire::device::{self, Body};
use std::{fs, os::windows::fs::OpenOptionsExt, path::Path, time::Duration};

const LIMIT: Duration = Duration::from_secs(15);

fn peer(folder: &Path, file: &str, script: &str) -> (Connection, hbs_rpc::Events) {
    let executable = folder.join(file);
    fs::copy(support::built("hbs-peer.exe"), &executable).unwrap();
    fs::write(hbs_testkit::peer::script_path(&executable), script).unwrap();
    block_on(hbs_rpc::connect_device(
        LaunchSpec {
            executable,
            args: Vec::new(),
            cwd: folder.to_path_buf(),
            environment: Environment::ExplicitOnly(Vec::new()),
            termination: Termination::SafeOnEof,
        },
        DevicePolicy {
            classify: |_| Intake::Normal,
            reserve: 1,
        },
    ))
    .unwrap()
}

fn identity(connection: &Connection) -> m::ProcessIdentity {
    let stamp = connection.stamp().unwrap();
    m::ProcessIdentity {
        pid: stamp.pid,
        created: stamp.created,
    }
}

fn held_file(folder: &Path) {
    assert!(
        fs::OpenOptions::new()
            .read(true)
            .write(true)
            .share_mode(0)
            .open(folder.join("example_port.lock"))
            .is_err()
    );
}

fn exercise(kind: &str, product: bool) {
    let folder = support::case_folder().join(kind);
    fs::create_dir(&folder).unwrap();
    let (engine, _engine_events) = peer(
        &folder,
        "owner.exe",
        "hbs-transcript 1 gate owner\n! hold\n",
    );
    let script = fs::read_to_string(support::in_repository(&format!(
        "fixtures/s3/gate/orphan_{kind}.script"
    )))
    .unwrap();
    let (mut adapter, mut adapter_events) = peer(&folder, "adapter.exe", &script);
    let mut health = adapter
        .request(
            device::Method::DeviceHealth.as_str(),
            Some(
                &device::Health {
                    device: "d1".into(),
                }
                .encode()
                .unwrap(),
            ),
        )
        .unwrap();
    let reply = hbs_rpc::wait_until(&mut health, LIMIT)
        .unwrap()
        .unwrap_or_else(|error| {
            use futures::StreamExt;
            let mut diagnostic = Vec::new();
            while let Some(event) = hbs_rpc::wait_until(&mut adapter_events.next(), LIMIT).unwrap()
            {
                if let hbs_rpc::Event::Stderr(bytes) = event {
                    diagnostic.extend(bytes);
                }
            }
            panic!(
                "{kind} health failed: {error:?}; {}",
                String::from_utf8_lossy(&diagnostic)
            );
        });
    assert_eq!(
        device::HealthDone::decode(reply.field("result").unwrap())
            .unwrap()
            .value
            .status,
        hbs_wire::Known::Known(device::HealthStatus::Healthy)
    );
    let port = (kind == "port").then(|| {
        fs::read_to_string(hbs_testkit::peer::journal_path(&folder.join("adapter.exe")))
            .unwrap()
            .lines()
            .find_map(|line| line.strip_prefix("# port "))
            .unwrap()
            .parse::<u16>()
            .unwrap()
    });
    let assert_held = || {
        if let Some(port) = port {
            let error = hbs_testkit::probe_loopback_port(port).unwrap_err();
            assert!(
                matches!(
                    error.kind(),
                    std::io::ErrorKind::AddrInUse | std::io::ErrorKind::PermissionDenied
                ),
                "{error}"
            );
        } else {
            held_file(&folder);
        }
    };
    let root = StoreRoot::new(folder.join("machine")).unwrap();
    let store = m::MachineStore::open_writer(root.clone()).unwrap();
    let owner = m::Owner {
        session: "EXAMPLE_ORPHAN".into(),
        engine: identity(&engine),
        adapters: vec![m::AdapterOwner {
            process: identity(&adapter),
            eof_finish_millis: Some(if product { 20 } else { 5000 }),
        }],
    };
    store
        .acquire_device(f::device_key(), owner.clone(), &[])
        .unwrap();
    store
        .record_intent(
            f::channel(),
            &owner,
            m::IntentKind::Energize,
            Some(f::recovery_plan()),
        )
        .unwrap();
    store
        .record_intent(f::channel(), &owner, m::IntentKind::ImageChange, None)
        .unwrap();
    let mut processes = SystemProcesses;
    assert_eq!(processes.observe(owner.engine), m::ProcessLife::Alive);
    engine.close_stdin();
    assert!(matches!(
        engine.reap_within(LIMIT),
        hbs_rpc::Reaped::Exited(_)
    ));
    adapter.close_stdin();
    assert_eq!(processes.observe(owner.engine), m::ProcessLife::Gone);
    assert_eq!(
        processes.observe(owner.adapters[0].process),
        m::ProcessLife::Alive
    );
    assert_held();
    let next = hbs_cli::machine_owner("EXAMPLE_NEXT".into()).unwrap();
    assert!(
        MachineLocks::acquire(&root, &[f::device_key()], next.clone(), &mut processes).is_err()
    );
    if product {
        let bench = folder.join("example.bench.toml");
        fs::write(&bench, "schema=1\nname='example'\n[device.spare]\ndriver='demo.fan_ascii'\naddress='tcp:127.0.0.1:1'\n").unwrap();
        let mut out = Vec::new();
        let mut err = Vec::new();
        let result = hbs_cli::safe(
            &hbs_cli::SafeRequest { bench },
            &hbs_cli::Install::beside(&folder.join("hbs.exe")),
            &root,
            &mut out,
            &mut err,
        );
        let err = String::from_utf8(err).unwrap();
        assert_eq!(result, Ok(hbs_cli::SafeCode::Confirmed), "{err}");
        assert!(
            err.contains("example_bench supply output 1 main")
                && err.contains("이미지 상태 알 수 없음")
                && err.contains("hbs safe --bench <파일>"),
            "{err}"
        );
        assert!(err.contains("고아 종료 확인"), "{err}");
    } else {
        let mut recovery = OrphanRecovery::default();
        recovery
            .inspect(&root, Nanos(30_000_000_000), &mut processes)
            .unwrap();
        recovery
            .inspect(&root, Nanos(34_999_999_999), &mut processes)
            .unwrap();
        assert_eq!(
            processes.observe(owner.adapters[0].process),
            m::ProcessLife::Alive
        );
        assert_held();
        let findings = recovery
            .inspect(&root, Nanos(35_000_000_000), &mut processes)
            .unwrap();
        assert_eq!(findings.len(), 1);
        assert!(
            findings[0].detail.contains("고아 종료 확인"),
            "{findings:?}"
        );
    }
    assert!(matches!(
        adapter.reap_within(LIMIT),
        hbs_rpc::Reaped::Exited(_)
    ));
    assert_eq!(
        processes.observe(owner.adapters[0].process),
        m::ProcessLife::Gone
    );
    if let Some(port) = port {
        hbs_testkit::probe_loopback_port(port).unwrap();
    } else {
        fs::OpenOptions::new()
            .read(true)
            .write(true)
            .share_mode(0)
            .open(folder.join("example_port.lock"))
            .unwrap();
    }
    let survivors = store.survivors().unwrap();
    assert_eq!(survivors.len(), 2);
    assert!(
        survivors
            .iter()
            .all(|entry| entry.channel == f::channel() && entry.owner == owner)
    );
    assert!(
        survivors
            .iter()
            .any(|entry| entry.intent == m::IntentKind::ImageChange)
    );
    MachineLocks::acquire(&root, &[f::device_key()], next, &mut processes)
        .unwrap()
        .release()
        .unwrap();
    assert!(store.device_locks().unwrap().is_empty());
    let journal =
        fs::read_to_string(hbs_testkit::peer::journal_path(&folder.join("adapter.exe"))).unwrap();
    assert_eq!(
        journal
            .lines()
            .filter(|line| !line.starts_with('#'))
            .count(),
        1,
        "health is never retried"
    );
}

#[test]
fn real_orphan_keeps_file_and_lock_until_full_first_seen_deadline_and_preserves_intents() {
    if support::supervised(
        "gate::orphans::real_orphan_keeps_file_and_lock_until_full_first_seen_deadline_and_preserves_intents",
    ) {
        return;
    }
    exercise("file", false);
    exercise("port", false);
}

#[test]
fn standalone_safe_reaps_only_the_recorded_orphan_and_reports_both_intents_before_locks() {
    if support::supervised(
        "gate::orphans::standalone_safe_reaps_only_the_recorded_orphan_and_reports_both_intents_before_locks",
    ) {
        return;
    }
    exercise("file", true);
}
