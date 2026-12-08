#![cfg(test)]
mod commands;
mod interactive;
mod loss;
use crate::support;
use hbs_cli::{BenchRunRequest, Install, ProbeCode, SafeCode};
use hbs_machine_store::{fixtures as f, read::StoreRoot, write as m};
use hbs_record::ExitCode;
use hbs_schema::fixtures::{name, type_id, type_name};
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

pub(crate) struct Case {
    pub(crate) folder: PathBuf,
    pub(crate) project: PathBuf,
    pub(crate) install: Install,
    pub(crate) root: StoreRoot,
}
impl Case {
    pub(crate) fn new(folder: &Path) -> Self {
        let install = folder.join("install");
        support::product_packs(&install);
        let install = Install::beside(&install.join("hbs.exe"));
        let project = folder.join("project");
        support::copy_tree(&support::in_repository("fixtures/s3/demo"), &project);
        let root = StoreRoot::new(folder.join("machine")).unwrap();
        f::write_trust(&root, &f::trust_demo_v2()).unwrap();
        fs::write(
            project.join("duts/rig_a.dut.toml"),
            "schema=1
name='rig_a'
[role.cooler]
type='demo.fan'
",
        )
        .unwrap();
        Self {
            folder: folder.into(),
            install,
            project,
            root,
        }
    }
    pub(crate) fn driver(&self) {
        fs::copy(
            support::built("hbs-driver-std.exe"),
            self.install.driver_std(),
        )
        .unwrap();
    }
    /// [`Case::driver`] with the demo pack's reply deadline raised from 200 ms to 30 s (the call
    /// deadline of 5 s then bounds each exchange) and the changed pack allowed again (FU3-ENG
    /// E2). The 200 ms bound the driver's whole exchange, its write included: on a loaded machine
    /// a driver thread that stalled that long failed its write (`not_sent write: Timeout`) before
    /// any byte reached the peer, which answers each request as it comes. With this bound only
    /// the peer's answers decide the case.
    pub(crate) fn patient_driver(&self) {
        self.driver();
        let pack = self.project.join(".hbstudio/packs/demo");
        let descriptor = pack.join("fan.driver.toml");
        let text = fs::read_to_string(&descriptor).unwrap();
        fs::write(&descriptor, patient(&text)).unwrap();
        let mut said = Vec::new();
        assert_eq!(
            hbs_cli::pack_enable(
                &hbs_cli::PackEnableRequest {
                    folder: pack,
                    interpreter: None,
                },
                &self.install,
                &self.root,
                &mut &b"demo\n"[..],
                &mut Vec::new(),
                &mut said,
            ),
            Ok(hbs_cli::PackEnableCode::Enabled),
            "{}",
            String::from_utf8_lossy(&said)
        );
    }
    pub(crate) fn bench(&self, port: u16) -> PathBuf {
        let file = self.project.join("example.bench.toml");
        fs::write(
            &file,
            format!(
                "schema=1
name='example'
[device.fan]
driver='demo.fan_ascii'
address='tcp:127.0.0.1:{port}'
expect={{serial='EXAMPLE0001'}}
[wiring]
cooler='fan'
"
            ),
        )
        .unwrap();
        file
    }
    pub(crate) fn request(&self, port: u16, test: &str, label: &str) -> BenchRunRequest {
        let file = self.project.join("tests/selected.hbt");
        fs::write(&file, test).unwrap();
        let mut run = support::request(
            &file,
            &self.project.join("duts/rig_a.dut.toml"),
            &self.folder.join(label),
        );
        run.target = hbs_engine::RunTarget::Bench;
        BenchRunRequest {
            run,
            bench: self.bench(port),
            permit: name("example_permit"),
        }
    }
    pub(crate) fn run(&self, req: &BenchRunRequest, code: ExitCode) -> (String, String) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let value = hbs_cli::run_bench(
            req,
            &self.install,
            &self.root,
            "example",
            &mut out,
            &mut err,
        );
        let out = String::from_utf8(out).unwrap();
        let err = String::from_utf8(err).unwrap();
        assert_eq!(value, Ok(code), "stdout={out} stderr={err}");
        (out, err)
    }
    pub(crate) fn peer(&self, label: &str, extra: &[(usize, &[u8])]) -> hbs_testkit::LoopbackPeer {
        let mut steps = vec![hbs_testkit::Exchange {
            receive: 4,
            reply: b"DEMO,EXAMPLE0001
"
            .to_vec(),
        }];
        steps.extend(extra.iter().map(|(n, bytes)| hbs_testkit::Exchange {
            receive: *n,
            reply: bytes.to_vec(),
        }));
        hbs_testkit::loopback_peer(steps, &self.folder.join(label), Duration::from_secs(30))
    }
    /// The trust record of the case's store as it stands: [`f::trust_demo_v2`] as
    /// [`Case::new`] wrote it, or with the demo pack of [`Case::patient_driver`] admitted in its
    /// place. A test that admits another pack beside the demo pack starts from it.
    pub(crate) fn trust(&self) -> hbs_machine_store::read::TrustRecord {
        hbs_machine_store::read::TrustReader::open(self.root.clone())
            .unwrap()
            .read_trust()
            .unwrap()
    }
    /// Records the self-simulation of `safety_eof` for the demo pack the store admits (the
    /// patient one after [`Case::patient_driver`]).
    fn verify_safety(&self) {
        let store = m::MachineStore::open_writer(self.root.clone()).unwrap();
        let mut demo = self
            .trust()
            .entries
            .into_iter()
            .filter(|entry| entry.pack == type_name("demo"));
        let (Some(trust), None) = (demo.next(), demo.next()) else {
            panic!("the store admits one demo pack");
        };
        store
            .record_conformance(m::ConformanceResult {
                key: m::ConformanceKey {
                    pack: trust.pack,
                    version: trust.version,
                    pack_digest: trust.digest,
                    driver: type_name("demo.fan_ascii"),
                },
                capabilities: vec![m::CapabilityLevel {
                    capability: name("safety_eof"),
                    level: m::ConformanceLevel::SelfSimulation,
                }],
            })
            .unwrap();
    }
    pub(crate) fn permit(&self) {
        self.permit_with_watchdog_exception(true);
    }
    fn permit_with_watchdog_exception(&self, without_watchdog: bool) {
        self.verify_safety();
        let mut permit = f::permit();
        permit.without_watchdog = without_watchdog;
        permit.binding = m::PermitBinding {
            safety_digest: hbs_files::digest(FINGERPRINT.as_bytes()),
            bench: name("example"),
            profile: name("rig_a"),
            identities: vec![m::PermitIdentity {
                device: name("fan"),
                state: hbs_bench::IdentityState::Matched,
                reported: hbs_bench::ReportedIdentity::Fields(vec![(
                    "serial".into(),
                    "EXAMPLE0001".into(),
                )]),
            }],
            test_bundle: None,
        };
        f::write_permit(&self.root, &permit).unwrap();
    }
}
/// The demo pack's driver descriptor `text` with its one reply deadline raised from 200 ms to
/// 30 s ([`Case::patient_driver`]): the call deadline (5 s, the product's) then bounds each
/// exchange, and the peer's answers decide the case instead of how soon a loaded machine runs the
/// driver and the peer (packages FU3-ENG E2, LOAD, LOAD-2).
pub(crate) fn patient(text: &str) -> String {
    let fast = "reply_timeout = \"200 ms\"";
    assert_eq!(text.matches(fast).count(), 1, "{text}");
    text.replace(fast, "reply_timeout = \"30 s\"")
}
const FINGERPRINT: &str = r#"hbs-safety 1
allow_unguarded -
identity fan state="matched" reported="{\"serial\":\"EXAMPLE0001\"}"
idle_limit -
pause_limit -
role cooler type=demo.fan needs=- feeds=- switches=- safe=- limits=- flash_regions=-
safe_order -
wire cooler fan ep1 -
"#;
const START: &str = "uses demo.fan cooler

test Spin
  cooler.start
";
#[test]
fn preflight_needs_equipment_and_verified_evidence_before_any_launch() {
    let folder = hbs_testkit::scratch_dir("on-preflight");
    let case = Case::new(&folder);
    let req = case.request(
        1,
        "test Time
  wait 1ms
",
        "no_devices",
    );
    let (_, err) = case.run(&req, ExitCode::Errored);
    assert!(err.contains("이 선택이 벤치에서 열 장비가 없음"), "{err}");
    let folder = support::run_folder(&req.run.out);
    assert!(
        support::record_lines(&folder)
            .iter()
            .any(|l| l.contains("no-bench-devices"))
    );
    let mut req = case.request(1, START, "verified");
    req.run.require = Some(hbs_cli::RunRequirement::Verified);
    let (_, err) = case.run(&req, ExitCode::Errored);
    assert!(err.contains("verification-unavailable"), "{err}");
    assert!(
        m::MachineStore::open_writer(case.root)
            .unwrap()
            .device_locks()
            .unwrap()
            .is_empty()
    );
    assert!(!case.install.driver_std().exists());
}
#[test]
fn loopback_probe_keeps_raw_bytes_identity_and_live_owner_separate() {
    if support::supervised(
        "bench_run::loopback_probe_keeps_raw_bytes_identity_and_live_owner_separate",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    // The peer answers every request in full: the call deadline (5 s, the product's) bounds each
    // exchange, not the demo pack's 200 ms (package LOAD-6).
    case.patient_driver();
    let peer = case.peer("probe.bytes", &[]);
    let request = hbs_cli::ProbeRequest {
        redacted: false,
        bench: case.bench(peer.port()),
    };
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    store
        .record_intent(f::channel(), &f::owner(), m::IntentKind::ImageChange, None)
        .unwrap();
    let key = m::DeviceKey::for_address(&hbs_bench::Address {
        transport: name("tcp"),
        rest: format!("127.0.0.1:{}", peer.port()),
    })
    .unwrap();
    let lock = store
        .acquire_device(
            key,
            hbs_cli::machine_owner("EXAMPLE_ACTIVE".into()).unwrap(),
            &[],
        )
        .unwrap();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert!(hbs_cli::probe(&request, &case.install, &case.root, &mut out, &mut err).is_err());
    assert!(
        String::from_utf8_lossy(&err).contains("EXAMPLE_ACTIVE"),
        "{}",
        String::from_utf8_lossy(&err)
    );
    store.release_device(&lock).unwrap();
    err.clear();
    assert_eq!(
        hbs_cli::probe(&request, &case.install, &case.root, &mut out, &mut err),
        Ok(ProbeCode::Answered),
        "{}",
        String::from_utf8_lossy(&err)
    );
    assert!(String::from_utf8_lossy(&err).contains("fan 열기 효과: control_lines"));
    assert!(
        String::from_utf8_lossy(&err)
            .contains("example_bench supply output 1 main: 이미지 상태 알 수 없음")
    );
    let out = String::from_utf8(out).unwrap();
    assert!(
        out.contains("44454d4f2c4558414d504c45303030310a")
            && out.contains("어댑터 신원 객체")
            && out.contains("신원: 일치"),
        "{out}"
    );
    peer.finish();
    assert_eq!(
        fs::read_to_string(case.folder.join("probe.bytes"))
            .unwrap()
            .lines()
            .skip(1)
            .collect::<Vec<_>>(),
        ["ID?"]
    );
}
#[test]
fn scratch_permit_runs_real_guard_and_reports_unconfirmed_readback() {
    if support::supervised(
        "bench_run::scratch_permit_runs_real_guard_and_reports_unconfirmed_readback",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    // The peer answers every request in full: the call deadline (5 s, the product's) bounds each
    // exchange, not the demo pack's 200 ms (package LOAD-6).
    case.patient_driver();
    case.permit();
    let peer = case.peer(
        "run.bytes",
        &[(
            23,
            b"RUNNING
",
        )],
    );
    let req = case.request(peer.port(), START, "run");
    let (out, _) = case.run(&req, ExitCode::Unconfirmed);
    peer.finish();
    let folder = support::run_folder(&req.run.out);
    let record = hbs_run_store::fold_run(&folder).unwrap();
    assert_eq!(record.header.target, hbs_schema::Source::Bench);
    assert!(record.result.arm_refusal.is_none(), "{out}");
    assert_eq!(record.result.tests.len(), 1, "{out}");
    assert!(record.result.complete);
    assert_eq!(record.result.end_states.len(), 1);
    assert_eq!(
        record.result.end_states[0].state,
        hbs_record::EndState::Unknown
    );
    // The ladder ended the running adapter after its read reported RUNNING. The
    // one-connection peer cannot be reopened, so no live handle remains for EOF.
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    assert!(
        store
            .survivors()
            .unwrap()
            .iter()
            .any(|s| s.channel.role.as_str() == "cooler")
    );
    let bytes = fs::read_to_string(case.folder.join("run.bytes")).unwrap();
    assert_eq!(
        bytes.lines().skip(1).collect::<Vec<_>>(),
        ["ID?", "START", "STOP", "STOP", "STATE?"]
    );
}

#[test]
fn a_confirmed_channel_closes_without_replaying_its_stored_plan() {
    if support::supervised(
        "bench_run::a_confirmed_channel_closes_without_replaying_its_stored_plan",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    m::MachineStore::open_writer(case.root.clone())
        .unwrap()
        .record_intent(f::channel(), &f::owner(), m::IntentKind::ImageChange, None)
        .unwrap();
    // The peer answers every request in full: the call deadline (5 s, the product's) bounds each
    // exchange, not the demo pack's 200 ms (package LOAD-6).
    case.patient_driver();
    case.permit();
    let peer = case.peer("confirmed.bytes", &[(23, b"STOPPED\n")]);
    let req = case.request(peer.port(), START, "run");
    let (_, err) = case.run(&req, ExitCode::Clean);
    assert!(
        err.contains("fan 열기 효과: control_lines")
            && err.contains("example_bench supply output 1 main: 이미지 상태 알 수 없음"),
        "{err}"
    );
    peer.finish();
    let folder = support::run_folder(&req.run.out);
    let result = hbs_run_store::fold_run(&folder).unwrap().result;
    assert!(result.complete);
    assert_eq!(result.end_states.len(), 1);
    assert_eq!(result.end_states[0].state, hbs_record::EndState::Confirmed);
    let bytes = fs::read_to_string(case.folder.join("confirmed.bytes")).unwrap();
    assert_eq!(
        bytes.lines().skip(1).collect::<Vec<_>>(),
        ["ID?", "START", "STOP", "STOP", "STATE?"]
    );
}

#[test]
fn a_fatal_bench_loop_error_leaves_the_adapter_plan_for_eof() {
    if support::supervised("bench_run::a_fatal_bench_loop_error_leaves_the_adapter_plan_for_eof") {
        return;
    }
    let case = Case::new(&support::case_folder());
    // The peer answers every request in full: the call deadline (5 s, the product's) bounds each
    // exchange, not the demo pack's 200 ms (package LOAD-6).
    case.patient_driver();
    case.permit();
    // After the first START, the second stimulus opens its alarm window. A malformed
    // stream line triggers a real driver diagnostic while the fan may be running.
    let peer = case.peer("fatal.bytes", &[(21, b"INVALID STREAM FRAME\n")]);
    let req = case.request(peer.port(), "uses demo.fan cooler\n\ntest Spin\n  cooler.start\n  cooler.start\n    within 30 s\n      expect cooler.alarm.code == 7\n", "fatal");
    struct DiagnosticFailure {
        triggered: bool,
        output: Vec<u8>,
    }
    impl std::io::Write for DiagnosticFailure {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            if bytes
                .windows(b"unmatched stream line".len())
                .any(|w| w == b"unmatched stream line")
            {
                self.triggered = true;
                return Err(std::io::Error::other("diagnostic sink closed"));
            }
            self.output.extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut err = DiagnosticFailure {
        triggered: false,
        output: Vec::new(),
    };
    let result = hbs_cli::run_bench(
        &req,
        &case.install,
        &case.root,
        "example",
        &mut Vec::new(),
        &mut err,
    );
    assert!(err.triggered, "{}", String::from_utf8_lossy(&err.output));
    assert_eq!(result.unwrap_err().exit_code(), ExitCode::Unconfirmed);
    peer.finish();
    let folder = support::run_folder(&req.run.out);
    let record = hbs_run_store::fold_run(&folder).unwrap();
    assert!(!record.result.complete);
    assert!(record.result.end_states.is_empty());
    let bytes = fs::read_to_string(case.folder.join("fatal.bytes")).unwrap();
    let commands: Vec<_> = bytes.lines().skip(1).collect();
    assert_eq!(&commands[..4], &["ID?", "START", "ALARM ON", "START"]);
    assert_eq!(
        commands.iter().filter(|s| **s == "STOP").count(),
        1,
        "{commands:?}"
    );
    assert!(String::from_utf8_lossy(&err.output).contains("기록이 미완"));
    let store = m::MachineStore::open_writer(case.root).unwrap();
    assert!(
        store
            .survivors()
            .unwrap()
            .iter()
            .any(|s| s.channel.role.as_str() == "cooler")
    );
}

fn safe_result(case: &Case, file: PathBuf, code: SafeCode) -> String {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(
        hbs_cli::safe(
            &hbs_cli::SafeRequest { bench: file },
            &case.install,
            &case.root,
            &mut out,
            &mut err
        ),
        Ok(code),
        "{}",
        String::from_utf8_lossy(&err)
    );
    format!(
        "{}{}",
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap()
    )
}

fn survivor(
    case: &Case,
    port: u16,
    driver: &str,
    serial: &str,
) -> (m::ChannelKey, m::RecoveryPlan) {
    survivor_of(case, "previous", port, driver, serial)
}

/// An energize intent the earlier session `bench` recorded for the device at `port`.
fn survivor_of(
    case: &Case,
    bench: &str,
    port: u16,
    driver: &str,
    serial: &str,
) -> (m::ChannelKey, m::RecoveryPlan) {
    let channel = m::ChannelKey {
        bench: name(bench),
        device: name(&format!("original_{port}")),
        endpoint: name("ep1"),
        role: name("cooler"),
        channel: "ep1".into(),
    };
    let plan = m::RecoveryPlan {
        address: m::DeviceKey::for_address(&hbs_bench::Address {
            transport: name("tcp"),
            rest: format!("127.0.0.1:{port}"),
        })
        .unwrap(),
        unit: None,
        type_id: type_id("demo.fan", 1),
        position: None,
        open_target: vec![],
        driver: type_name(driver),
        profile: name("rig_a"),
        revision: 3,
        expected: vec![(name("serial"), serial.into())],
        actions: vec![m::RecoveryAction {
            order: 0,
            target: name("stop"),
            delay_ms: 0,
            grace_ms: 0,
        }],
    };
    m::MachineStore::open_writer(case.root.clone())
        .unwrap()
        .record_intent(
            channel.clone(),
            &f::owner(),
            m::IntentKind::Energize,
            Some(plan.clone()),
        )
        .unwrap();
    (channel, plan)
}

#[test]
fn standalone_safe_uses_only_surviving_addresses_and_preserves_every_refusal() {
    if support::supervised(
        "bench_run::standalone_safe_uses_only_surviving_addresses_and_preserves_every_refusal",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    assert!(safe_result(&case, case.bench(1), SafeCode::Confirmed).contains("항목 없음"));
    survivor(&case, 2, "example.different", "EXAMPLE0001");
    assert!(safe_result(&case, case.bench(1), SafeCode::Confirmed).contains("항목 없음"));
    assert!(safe_result(&case, case.bench(2), SafeCode::Unconfirmed).contains("드라이버가 다름"));
    // The peer answers every request in full: the call deadline (5 s, the product's) bounds each
    // exchange, not the demo pack's 200 ms (package LOAD-6).
    case.patient_driver();
    let wrong = case.peer("wrong.bytes", &[]);
    survivor(&case, wrong.port(), "demo.fan_ascii", "EXAMPLE0002");
    assert!(
        safe_result(&case, case.bench(wrong.port()), SafeCode::Unconfirmed).contains("신원 불일치")
    );
    wrong.finish();
    assert_eq!(
        fs::read_to_string(case.folder.join("wrong.bytes"))
            .unwrap()
            .lines()
            .skip(1)
            .collect::<Vec<_>>(),
        ["ID?"]
    );
    let right = case.peer("recover.bytes", &[(12, b"STOPPED\n")]);
    let (key, plan) = survivor(&case, right.port(), "demo.fan_ascii", "EXAMPLE0001");
    let out = safe_result(&case, case.bench(right.port()), SafeCode::Confirmed);
    assert!(
        out.contains("fan ep1 ep1 확인됨") && out.contains("fan 열기 효과: control_lines"),
        "{out}"
    );
    right.finish();
    assert_eq!(
        fs::read_to_string(case.folder.join("recover.bytes"))
            .unwrap()
            .lines()
            .skip(1)
            .collect::<Vec<_>>(),
        ["ID?", "STOP", "STATE?"]
    );
    let store = m::MachineStore::open_writer(case.root).unwrap();
    // Same role can remain in another bench's independent journal.
    assert!(
        store
            .survivors()
            .unwrap()
            .iter()
            .all(|e| e.channel != key || e.recovery.as_ref().unwrap().address != plan.address)
    );
}

#[test]
fn standalone_safe_keeps_the_plan_for_eof_after_a_failed_confirmation() {
    if support::supervised(
        "bench_run::standalone_safe_keeps_the_plan_for_eof_after_a_failed_confirmation",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    // The peer answers every request in full: the call deadline (5 s, the product's) bounds each
    // exchange, not the demo pack's 200 ms (package LOAD-6).
    case.patient_driver();
    let peer = case.peer("failed-confirm.bytes", &[(12, b"RUNNING\n")]);
    let (key, _) = survivor(&case, peer.port(), "demo.fan_ascii", "EXAMPLE0001");
    let out = safe_result(&case, case.bench(peer.port()), SafeCode::Unconfirmed);
    assert!(out.contains("fan ep1 ep1 실패"), "{out}");
    peer.finish();
    let journal = fs::read_to_string(case.folder.join("failed-confirm.bytes")).unwrap();
    // Closing the device would erase its plan before EOF could send the second STOP.
    assert_eq!(
        journal.lines().skip(1).collect::<Vec<_>>(),
        ["ID?", "STOP", "STATE?", "STOP"]
    );
    let store = m::MachineStore::open_writer(case.root).unwrap();
    assert!(store.survivors().unwrap().iter().any(|s| s.channel == key));
}

#[test]
fn unreadable_equipment_registry_names_each_unconfirmed_channel() {
    if support::supervised(
        "bench_run::unreadable_equipment_registry_names_each_unconfirmed_channel",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    let (key, _) = survivor(&case, 2, "demo.fan_ascii", "EXAMPLE0001");
    fs::write(case.project.join(hbs_files::PROJECT_FILE), b"[bad").unwrap();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let request = hbs_cli::SafeRequest {
        bench: case.bench(2),
    };
    let result = hbs_cli::safe(&request, &case.install, &case.root, &mut out, &mut err);
    assert_eq!(result, Ok(SafeCode::Unconfirmed));
    let out = String::from_utf8(out).unwrap();
    assert!(out.contains("fan ep1 ep1"), "{out}");
    assert!(out.contains(hbs_files::PROJECT_FILE), "{out}");
    assert!(!err.is_empty());
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    assert!(store.survivors().unwrap().iter().any(|s| s.channel == key));
}

#[test]
fn required_target_is_checked_before_open_and_saved_substitution_is_replayed() {
    if support::supervised(
        "bench_run::required_target_is_checked_before_open_and_saved_substitution_is_replayed",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    let pack = case.project.join(".hbstudio/packs/demo");
    let file = pack.join("fan.driver.toml");
    let original = fs::read_to_string(&file).unwrap();
    // The recovery's STOP and its STATE? confirmation are bounded by the call deadline, not by
    // the demo pack's 200 ms: on a loaded machine that ran out before the peer's STOPPED was read,
    // and the safe ended unconfirmed (package LOAD-2).
    let descriptor = patient(&original)
        .replace(
            "framing =",
            "target = { node = { type = \"int\", range = \"1 .. 9\" } }\nframing =",
        )
        .replace("send = \"STOP\"", "send = \"STOP {node}\"");
    fs::write(file, descriptor).unwrap();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(
        hbs_cli::pack_enable(
            &hbs_cli::PackEnableRequest {
                folder: pack,
                interpreter: None
            },
            &case.install,
            &case.root,
            &mut &b"demo\n"[..],
            &mut out,
            &mut err
        ),
        Ok(hbs_cli::PackEnableCode::Enabled),
        "{}",
        String::from_utf8_lossy(&err)
    );
    let req = case.request(1, START, "mismatch");
    let profile = case.project.join("duts/rig_a.dut.toml");
    fs::write(&profile,"schema=1\nname='rig_a'\n[role.cooler]\ntype='demo.fan'\n[role.cooler.target]\nnode=3\n[role.other]\ntype='demo.fan'\n[role.other.target]\nnode=7\n").unwrap();
    let mut bench = fs::read_to_string(&req.bench).unwrap();
    bench.push_str("other='fan'\n");
    fs::write(&req.bench, bench).unwrap();
    let (_, diagnostics) = case.run(&req, ExitCode::Errored);
    for word in ["fan", "cooler", "other", "node"] {
        assert!(diagnostics.contains(word), "{diagnostics}");
    }
    out.clear();
    err.clear();
    assert!(
        hbs_cli::probe(
            &hbs_cli::ProbeRequest {
                redacted: false,
                bench: req.bench
            },
            &case.install,
            &case.root,
            &mut out,
            &mut err
        )
        .is_err()
    );
    assert!(
        String::from_utf8_lossy(&err).contains("node"),
        "{}",
        String::from_utf8_lossy(&err)
    );
    assert!(!case.install.driver_std().exists());
    case.driver();
    let peer = case.peer("target.bytes", &[(14, b"STOPPED\n")]);
    let address = hbs_bench::Address {
        transport: name("tcp"),
        rest: format!("127.0.0.1:{}", peer.port()),
    };
    let bench_file = case.bench(peer.port());
    let bench = hbs_bench::decode_bench(
        &hbs_files::parse_toml(&fs::read(&bench_file).unwrap()).unwrap(),
        Some("example"),
    )
    .value
    .unwrap();
    assert_eq!(
        bench.devices[0].address.as_ref().map(|a| &a.value),
        Some(&address)
    );
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    hbs_cli::persist_journal(
        &store,
        &f::owner(),
        &bench,
        &name("rig_a"),
        &[(name("node"), "7".into())],
        hbs_engine::SessionChannel {
            device: name("fan"),
            endpoint: name("ep1"),
            role: name("cooler"),
            channel: "ep1".into(),
        },
        hbs_engine::JournalChange::Intend(hbs_engine::JournalIntent::Energize(
            hbs_engine::JournalPlan {
                revision: 4,
                type_id: type_id("demo.fan", 1),
                position: None,
                entries: vec![(
                    2,
                    hbs_record::SafePlanLine {
                        channel: "ep1".into(),
                        target: name("stop"),
                        delay_ms: 0,
                        grace_ms: 0,
                        session_id: None,
                    },
                )],
            },
        )),
    )
    .unwrap();
    let saved = store.survivors().unwrap().remove(0).recovery.unwrap();
    assert_eq!(saved.open_target, vec![(name("node"), "7".into())]);
    assert_eq!(saved.actions[0].order, 2);
    fs::remove_file(&profile).unwrap();
    safe_result(&case, bench_file, SafeCode::Confirmed);
    peer.finish();
    assert_eq!(
        fs::read_to_string(case.folder.join("target.bytes"))
            .unwrap()
            .lines()
            .skip(1)
            .collect::<Vec<_>>(),
        ["ID?", "STOP 7", "STATE?"]
    );
    assert!(store.survivors().unwrap().is_empty());
}

#[test]
fn two_units_on_one_port_are_refused_by_name_before_opening() {
    let case = Case::new(&hbs_testkit::scratch_dir("same-port-units"));
    let req = case.request(
        1,
        "uses demo.fan cooler\nuses demo.fan other\n\ntest Spin\n  cooler.start\n  other.start\n",
        "run",
    );
    fs::write(
        case.project.join("duts/rig_a.dut.toml"),
        "schema=1\nname='rig_a'\n[role.cooler]\ntype='demo.fan'\n[role.other]\ntype='demo.fan'\n",
    )
    .unwrap();
    fs::write(&req.bench, "schema=1\nname='example'\n[device.first]\ndriver='demo.fan_ascii'\naddress='serial:COM99'\nunit=1\n[device.second]\ndriver='demo.fan_ascii'\naddress='serial:COM99'\nunit=2\n[wiring]\ncooler='first'\nother='second'\n").unwrap();
    let message = |text: &str| {
        text.contains("같은 포트")
            && text.contains("COM99")
            && text.contains("first")
            && text.contains("second")
    };
    let (_, err) = case.run(&req, ExitCode::Errored);
    assert!(message(&err), "{err}");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert!(
        hbs_cli::probe(
            &hbs_cli::ProbeRequest {
                redacted: false,
                bench: req.bench.clone()
            },
            &case.install,
            &case.root,
            &mut out,
            &mut err
        )
        .is_err()
    );
    assert!(message(&String::from_utf8(err).unwrap()));
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    for (name_value, unit) in [("first", 1), ("second", 2)] {
        let mut key = f::channel();
        key.device = name(name_value);
        let mut plan = f::recovery_plan();
        plan.address = m::DeviceKey::for_address(&hbs_bench::Address {
            transport: name("serial"),
            rest: "COM99".into(),
        })
        .unwrap();
        plan.unit = Some(unit);
        store
            .record_intent(key, &f::owner(), m::IntentKind::Energize, Some(plan))
            .unwrap();
    }
    let out = safe_result(&case, req.bench, SafeCode::Unconfirmed);
    assert!(message(&out), "{out}");
    assert!(!case.install.driver_std().exists());
    assert!(store.device_locks().unwrap().is_empty());
}

#[test]
fn a_preopen_effect_must_reach_the_output_before_identification_io() {
    if support::supervised(
        "bench_run::a_preopen_effect_must_reach_the_output_before_identification_io",
    ) {
        return;
    }
    #[derive(Default)]
    struct ClosedOutput(Vec<u8>);
    impl std::io::Write for ClosedOutput {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Err(std::io::Error::other("fixture effect output unavailable"))
        }
    }
    let case = Case::new(&support::case_folder());
    // The peer answers every request in full: the call deadline (5 s, the product's) bounds each
    // exchange, not the demo pack's 200 ms (package LOAD-6).
    case.patient_driver();
    let peer = case.peer("effects.bytes", &[]);
    let req = hbs_cli::ProbeRequest {
        redacted: false,
        bench: case.bench(peer.port()),
    };
    let mut err = ClosedOutput::default();
    assert_eq!(
        hbs_cli::probe(&req, &case.install, &case.root, &mut Vec::new(), &mut err),
        Ok(ProbeCode::Unanswered)
    );
    assert!(
        String::from_utf8(err.0)
            .unwrap()
            .contains("fan 열기 효과: control_lines")
    );
    assert_eq!(
        fs::read_to_string(case.folder.join("effects.bytes"))
            .unwrap()
            .lines()
            .count(),
        1
    );
    assert_eq!(
        hbs_cli::probe(
            &req,
            &case.install,
            &case.root,
            &mut Vec::new(),
            &mut Vec::new()
        ),
        Ok(ProbeCode::Answered)
    );
    peer.finish();
    assert_eq!(
        fs::read_to_string(case.folder.join("effects.bytes"))
            .unwrap()
            .lines()
            .nth(1),
        Some("ID?")
    );
}

#[test]
fn development_pack_refuses_the_unattended_bench_before_open_and_records_the_pin() {
    use hbs_record::{EventBody, PackItem, RunFlag};
    let folder = hbs_testkit::scratch_dir("development-unattended");
    let case = Case::new(&folder);
    let mut trust = f::trust_demo_v2();
    trust.entries[0].development_folder =
        Some(hbs_files::project_pack_place(&case.project).join("demo"));
    let digest = trust.entries[0].digest.clone();
    f::write_trust(&case.root, &trust).unwrap();
    case.permit();
    let req = case.request(1, START, "runs");
    let (_, err) = case.run(&req, ExitCode::Errored);
    assert!(err.contains("개발 중"), "{err}");
    let directory = support::run_folder(&req.run.out);
    let r = hbs_run_store::read_run(&directory).unwrap();
    let EventBody::Header(header) = &r.events[0].body else {
        panic!("missing header")
    };
    assert!(
        header
            .flags
            .iter()
            .any(|f| f == RunFlag::DevelopmentPack.as_str())
    );
    assert!(header.packs.iter().any(|p|matches!(p,PackItem::Pack(item) if item.id.as_str()=="demo" && item.state=="development" && item.digest==digest)));
    assert!(r.events.iter().any(|e|matches!(&e.body,EventBody::Refused(r) if r.preflight.iter().any(|e|e.kind=="pack-not-allowed"))));
    assert!(matches!(r.events.last().unwrap().body, EventBody::Tail));
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    assert!(store.device_locks().unwrap().is_empty());
    assert!(store.survivors().unwrap().is_empty());
    fs::remove_dir_all(folder).unwrap();
}

/// FR-FNB-11: a permit id the PC store does not hold refuses the bench run at preflight
/// before any lock or open, and the record's header names no permit. Before the fix the
/// missing permit became "no permit", the devices were opened, arming was refused and the
/// header said `arming.permit = "example_permit"`.
#[test]
fn an_unknown_permit_is_refused_before_any_open_and_is_not_recorded() {
    use hbs_record::EventBody;
    assert_eq!(
        hbs_cli::presentation::select(hbs_schema::language::Language::Korean),
        Ok(()),
        "Korean library transcript"
    );
    let folder = hbs_testkit::scratch_dir("permit-missing");
    let case = Case::new(&folder);
    let req = case.request(1, START, "runs");
    let (_, err) = case.run(&req, ExitCode::Errored);
    assert!(
        err.contains("hbs: [사전 점검] permit-missing: 허가 example_permit 없음"),
        "{err}"
    );
    let directory = support::run_folder(&req.run.out);
    let r = hbs_run_store::read_run(&directory).unwrap();
    let EventBody::Header(header) = &r.events[0].body else {
        panic!("missing header")
    };
    assert!(header.arming.is_none(), "{:?}", header.arming);
    assert!(
        r.events
            .iter()
            .any(|e| matches!(&e.body, EventBody::Refused(r)
        if r.preflight.iter().any(|e| e.kind == "permit-missing")))
    );
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    assert!(store.device_locks().unwrap().is_empty());
    assert!(!case.install.driver_std().exists());
    fs::remove_dir_all(folder).unwrap();
}

/// FR-FNB-4: a simulation run given this PC's store reads the trust record of its project
/// pack: the header names the pack in development and flags it. Before the fix a simulation
/// run read no trust record and the pack was `not_enabled` without the flag. The run starts the
/// real simulator and waits for its answers, so the case runs in a supervised worker (TS-11, the
/// same form as review C-F1).
#[test]
fn a_simulation_run_records_the_trusted_state_of_its_packs() {
    if support::supervised("bench_run::a_simulation_run_records_the_trusted_state_of_its_packs") {
        return;
    }
    use hbs_record::{EventBody, PackItem, RunFlag};
    let folder = support::case_folder();
    let case = Case::new(&folder);
    let mut trust = f::trust_demo_v2();
    trust.entries[0].development_folder =
        Some(hbs_files::project_pack_place(&case.project).join("demo"));
    f::write_trust(&case.root, &trust).unwrap();
    fs::copy(support::built("hbs-sim.exe"), case.install.sim_host()).unwrap();
    let test = case.project.join("tests/selected.hbt");
    fs::write(&test, START).unwrap();
    let mut request = support::request(
        &test,
        &case.project.join("duts/rig_a.dut.toml"),
        &folder.join("runs"),
    );
    request.target = hbs_engine::RunTarget::Simulated;
    let install = case.install.clone().with_machine_root(case.root.clone());
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = hbs_cli::run(
        &request,
        &install,
        &hbs_cli::HostLimits::PRODUCT,
        "example",
        &mut out,
        &mut err,
    );
    assert!(code.is_ok(), "{code:?}: {}", String::from_utf8_lossy(&err));
    let r = hbs_run_store::read_run(&support::run_folder(&request.out)).unwrap();
    let EventBody::Header(header) = &r.events[0].body else {
        panic!("missing header")
    };
    assert!(
        header.packs.iter().any(|p| matches!(p, PackItem::Pack(item)
            if item.id.as_str() == "demo" && item.state == "development")),
        "{:?}",
        header.packs
    );
    assert!(
        header
            .flags
            .iter()
            .any(|f| f == RunFlag::DevelopmentPack.as_str())
    );
}
