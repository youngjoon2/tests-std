#![cfg(test)]
use hbs_cli::{
    DeviceEvidence, MachineLocks, MachineProcesses, OrphanRecovery, SystemProcesses,
    session_evidence,
};
use hbs_machine_store::{fixtures as f, read::StoreRoot, write as m};
use hbs_record::{Capability, VerificationLevel};
use hbs_schema::{Digest, Name, Nanos};
fn name(value: &str) -> Name {
    Name::new(value).unwrap()
}
fn root(label: &str) -> StoreRoot {
    StoreRoot::new(hbs_testkit::scratch_dir(label).join("machine")).unwrap()
}

struct Processes {
    engine: m::ProcessIdentity,
    alive: bool,
    unknown: bool,
    ended: Vec<m::ProcessIdentity>,
}
impl MachineProcesses for Processes {
    fn observe(&mut self, process: m::ProcessIdentity) -> m::ProcessLife {
        if self.unknown {
            m::ProcessLife::Unknown {
                detail: "fixture observation failed".into(),
            }
        } else if self.ended.contains(&process) || process == self.engine && !self.alive {
            m::ProcessLife::Gone
        } else {
            m::ProcessLife::Alive
        }
    }
    fn end(&mut self, process: m::ProcessIdentity) -> Result<hbs_rpc::Recorded, String> {
        self.ended.push(process);
        Ok(hbs_rpc::Recorded::Ended)
    }
}

#[test]
fn live_adapter_holds_the_lock_until_the_first_observed_orphan_deadline() {
    let root = root("n6-orphans");
    let store = m::MachineStore::open_writer(root.clone()).unwrap();
    let owner = f::owner();
    store
        .acquire_device(f::device_key(), owner.clone(), &[])
        .unwrap();
    let mut processes = Processes {
        engine: owner.engine,
        alive: true,
        unknown: false,
        ended: Vec::new(),
    };
    let mut recovery = OrphanRecovery::default();
    recovery.inspect(&root, Nanos(0), &mut processes).unwrap();
    processes.alive = false;
    recovery
        .inspect(&root, Nanos(20_000_000_000), &mut processes)
        .unwrap();
    recovery
        .inspect(&root, Nanos(24_999_999_999), &mut processes)
        .unwrap();
    assert!(processes.ended.is_empty());
    let mut next = owner.clone();
    next.session = "NEXT".into();
    next.engine.created += 1;
    next.adapters.clear();
    let error = MachineLocks::acquire(&root, &[f::device_key()], next.clone(), &mut processes)
        .err()
        .unwrap();
    assert!(format!("{error:?}").contains("EXAMPLE_SESSION"));
    recovery
        .inspect(&root, Nanos(25_000_000_000), &mut processes)
        .unwrap();
    assert_eq!(processes.ended, [owner.adapters[0].process]);
    MachineLocks::acquire(&root, &[f::device_key()], next, &mut processes)
        .unwrap()
        .release()
        .unwrap();
    assert!(store.device_locks().unwrap().is_empty());
}

#[test]
fn unknown_liveness_or_eof_bound_cannot_authorize_orphan_termination() {
    let root = root("n6-unknown-life");
    let store = m::MachineStore::open_writer(root.clone()).unwrap();
    let mut owner = f::owner();
    owner.adapters[0].eof_finish_millis = None;
    store
        .acquire_device(f::device_key(), owner.clone(), &[])
        .unwrap();
    let mut processes = Processes {
        engine: owner.engine,
        alive: false,
        unknown: true,
        ended: Vec::new(),
    };
    let mut recovery = OrphanRecovery::default();
    recovery.inspect(&root, Nanos(1), &mut processes).unwrap();
    processes.unknown = false;
    recovery
        .inspect(&root, Nanos(u64::MAX), &mut processes)
        .unwrap();
    assert!(processes.ended.is_empty());
}

#[test]
fn session_evidence_preserves_permit_bindings_and_downgrades_changed_or_missing_evidence() {
    let root = root("n6-evidence");
    let mut saved = f::conformance();
    saved.capabilities = vec![
        m::CapabilityLevel {
            capability: name("base"),
            level: m::ConformanceLevel::SelfSimulation,
        },
        m::CapabilityLevel {
            capability: name("group_base"),
            level: m::ConformanceLevel::SelfSimulation,
        },
    ];
    let store = m::MachineStore::open_writer(root.clone()).unwrap();
    store.record_conformance(saved.clone()).unwrap();
    let permit = f::permit();
    f::write_permit(&root, &permit).unwrap();
    let mut session = hbs_engine::SessionDescription {
        bench: permit.binding.bench.clone(),
        profile: permit.binding.profile.clone(),
        fingerprint: permit.binding.safety_digest.clone(),
        test_bundle: None,
        connections: Vec::new(),
        devices: vec![hbs_engine::SessionDevice {
            name: name("supply"),
            connection: name("c"),
            endpoint: name("output"),
            roles: Vec::new(),
            expected: Vec::new(),
            reported: hbs_bench::ReportedIdentity::NoQuery,
            declared_groups: vec![name("base")],
            pack_state: hbs_catalog::PackState::Enabled,
            verification: Vec::new(),
            protection_readback: false,
        }],
    };
    let mut sources = vec![DeviceEvidence {
        device: name("supply"),
        key: saved.key,
    }];
    let loaded = session_evidence(&root, &mut session, &sources, Some(&permit.id))
        .unwrap()
        .unwrap();
    assert_eq!(loaded.expires_utc, permit.expires_utc);
    assert_eq!(loaded.binding.fingerprint, permit.binding.safety_digest);
    assert_eq!(
        loaded.binding.identities[0].reported,
        permit.binding.identities[0].reported
    );
    assert_eq!(
        session.devices[0]
            .verification
            .iter()
            .map(|value| (&value.capability, value.level))
            .collect::<Vec<_>>(),
        vec![
            (&Capability::Base, VerificationLevel::SelfSimulated),
            (&Capability::SafetyEof, VerificationLevel::Declared),
            (
                &Capability::Group(name("base")),
                VerificationLevel::SelfSimulated
            )
        ]
    );
    sources[0].key.pack_digest = Digest::new(&format!("sha256:{}", "f".repeat(64))).unwrap();
    assert!(
        session_evidence(&root, &mut session, &sources, Some(&name("missing")))
            .unwrap()
            .is_none()
    );
    assert!(
        session.devices[0]
            .verification
            .iter()
            .all(|value| value.level == VerificationLevel::Declared)
    );
    sources.clear();
    assert!(session_evidence(&root, &mut session, &sources, None).is_err());
}

#[test]
fn read_only_process_observation_checks_creation_marker_and_probe_obeys_busy_then_gate() {
    let owner = hbs_cli::machine_owner("EXAMPLE_ACTIVE".into()).unwrap();
    let mut processes = SystemProcesses;
    assert_eq!(processes.observe(owner.engine), m::ProcessLife::Alive);
    let mut wrong = owner.engine;
    wrong.created ^= 1;
    assert_eq!(processes.observe(wrong), m::ProcessLife::Gone);
    let root = root("n6-probe");
    let file = root.as_path().parent().unwrap().join("example.bench.toml");
    std::fs::write(&file, b"schema = 1\nname = \"example\"\n[device.supply]\ndriver = \"example.driver\"\naddress = \"tcp:192.0.2.1:1234\"\n").unwrap();
    let store = m::MachineStore::open_writer(root.clone()).unwrap();
    let lock = store.acquire_device(f::device_key(), owner, &[]).unwrap();
    let install = hbs_cli::Install::beside(&file.with_file_name("hbs.exe"));
    let request = hbs_cli::ProbeRequest { bench: file };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert!(hbs_cli::probe(&request, &install, &root, &mut out, &mut err).is_err());
    assert!(
        String::from_utf8(err.clone())
            .unwrap()
            .contains("EXAMPLE_ACTIVE")
    );
    store.release_device(&lock).unwrap();
    err.clear();
    assert_eq!(
        hbs_cli::probe(&request, &install, &root, &mut out, &mut err),
        Err(hbs_cli::CliError::SafetyGate { operation: "probe" })
    );
    assert!(String::from_utf8(err).unwrap().contains("안전 관문 전"));
    assert!(out.is_empty());
    assert!(store.device_locks().unwrap().is_empty());
}
