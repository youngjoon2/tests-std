#![cfg(test)]
use super::*;
use hbs_catalog::PackPlace;
use hbs_machine_store::read::TrustEntry;

pub(super) const COMMAND: &str = "uses demo.fan cooler\n\ntest External sample\n  expect call sample.spin_sample fan=cooler delay=2ms in 1100 rpm .. 1300 rpm\n";
pub(super) const MANIFEST: &str = r#"id = "sample"
version = "1.0.0"
host_api = "^1"
license = "MIT"
files = ["pack.toml", "sample.exe"]

[[command]]
id = "sample.spin_sample@1"
run = { program = "sample.exe" }
params = { delay = { type = "duration" } }
outputs = { speed = { unit = "rpm", origin = "measured", class = "level" } }
roles = { fan = "demo.fan" }
effects = ["observe"]
sim = "host_only"
"#;

pub(super) fn install_pack(case: &Case, manifest: &str, reported: &str) -> PathBuf {
    let folder = case.project.join(".hbstudio/packs/sample");
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("pack.toml"), manifest).unwrap();
    let exe = folder.join("sample.exe");
    fs::copy(support::built("hbs-peer.exe"), &exe).unwrap();
    let digest = hbs_files::pack_digest(&[
        ("pack.toml".into(), hbs_files::digest(manifest.as_bytes())),
        (
            "sample.exe".into(),
            hbs_files::digest(&fs::read(&exe).unwrap()),
        ),
    ]);
    // The demo pack as the case admitted it (the patient one after `Case::patient_driver`).
    let mut trust = case.trust();
    trust.entries.push(TrustEntry {
        pack: type_name("sample"),
        version: hbs_bench::Version {
            major: 1,
            minor: 0,
            patch: 0,
        },
        place: PackPlace::Project,
        digest: digest.clone(),
        development_folder: None,
        listed_files: None,
        interpreter: None,
    });
    f::write_trust(&case.root, &trust).unwrap();
    let project = case.project.join("hbstudio.toml");
    let config = fs::read_to_string(&project).unwrap();
    fs::write(
        project,
        config.replace("[pack]", "[pack]\nsample = '=1.0.0'"),
    )
    .unwrap();
    // Opposite directions deliberately reuse rpc:1 and rpc:2. The peer's journal
    // records the actual host line for every placeholder input in this script.
    let script = include_str!("../../../../fixtures/s5/control/bench-command.transcript");
    fs::write(
        hbs_testkit::peer::script_path(&exe),
        script
            .replace("@HASH@", digest.hex())
            .replace("@SPEED@", reported),
    )
    .unwrap();
    let journal = hbs_testkit::peer::journal_path(&exe);
    warm(&exe, &journal);
    journal
}

/// Runs the pack's freshly copied executable once with no input, before the run that launches
/// it, and removes the journal of that run (package LOAD-10). The product starts the pack's
/// process inside the deadline of the command's invocation (the call deadline, 5 s, from the
/// launch: `hbs_link`'s `PackProcess::open`). On a loaded PC that start took most of the 5 s, and
/// the first start of an executable file just written took longer than a later one. This start
/// is that first one, outside the deadline; the run's own start stays inside it, so this narrows
/// the exposure and does not remove it (`hbs_cli.md`, "꾸러미 LOAD-10"). The peer writes nothing
/// and reads end of input at once: its exit is 0 and its journal is empty.
fn warm(exe: &Path, journal: &Path) {
    let started = hbs_testkit::run_bounded(exe, &[], exe.parent().unwrap(), b"", support::PROGRAM);
    assert_eq!(started.exit_code, Some(0), "{started:?}");
    assert!(started.stdout.is_empty(), "{started:?}");
    assert_eq!(fs::read(journal).unwrap(), b"");
    fs::remove_file(journal).unwrap();
}
fn compare(reported: &str, expected: ExitCode) {
    let case = Case::new(&support::case_folder());
    // The peer answers every request in full: the call deadline (5 s, the product's) bounds each
    // exchange, not the demo pack's 200 ms (package LOAD-6).
    case.patient_driver();
    case.permit_with_watchdog_exception(false);
    let journal = install_pack(&case, MANIFEST, reported);
    let peer = case.peer("command.bytes", &[(7, b"1200\n"), (12, b"STOPPED\n")]);
    let req = case.request(peer.port(), COMMAND, "command-run");
    let (_, err) = case.run(&req, expected);
    peer.finish();
    let lines = support::record_lines(&support::run_folder(&req.run.out));
    let annotations = lines
        .iter()
        .filter(|l| {
            l.contains(support::command_sample("command-value"))
                && l.contains(support::command_sample("annotation"))
        })
        .collect::<Vec<_>>();
    assert_eq!(annotations.len(), 1, "{lines:?} {err}");
    assert!(
        !annotations[0].contains(support::command_sample("origin-present"))
            && annotations[0].contains(support::command_sample("bench"))
    );
    let outputs = lines
        .iter()
        .filter(|l| {
            l.contains(support::command_sample("command-value"))
                && l.contains(support::command_sample("output"))
        })
        .collect::<Vec<_>>();
    if expected == ExitCode::Clean {
        assert_eq!(outputs.len(), 1, "{lines:?}");
        assert!(
            outputs[0].contains(support::command_sample("measured"))
                && outputs[0].contains(support::command_sample("rpm"))
                && outputs[0].contains(support::command_sample("speed"))
        );
        assert!(
            lines
                .iter()
                .any(|l| l.contains(support::command_sample("passed")))
        );
    } else {
        assert!(outputs.is_empty(), "{lines:?}");
        assert!(
            lines
                .iter()
                .any(|l| l.contains("matching callback evidence")),
            "{lines:?}"
        );
    }
    let received = fs::read_to_string(journal).unwrap();
    let mut rows = received.lines();
    let script = include_str!("../../../../fixtures/s5/control/bench-command.transcript");
    let mut expected = script.lines().filter_map(|l| l.strip_prefix("> "));
    let manifest = case.project.join(".hbstudio/packs/sample");
    let digest = hbs_files::executable_pack::Files::for_install(&manifest)
        .unwrap()
        .digest;
    let init = hbs_wire::device::mask_transcript_line(rows.next().unwrap()).unwrap();
    assert_eq!(
        init,
        expected.next().unwrap().replace("@HASH@", digest.hex())
    );
    let run = rows.next().unwrap();
    let msg = hbs_rpc::Message::parse(run.as_bytes()).unwrap();
    let body =
        <hbs_wire::command::Run as hbs_wire::device::Body>::decode(msg.field("params").unwrap())
            .unwrap()
            .value;
    assert!((1..=hbs_cli::CALL_DEADLINE_MS).contains(&body.deadline_ms));
    assert_eq!(
        run,
        expected
            .next()
            .unwrap()
            .replace("@REMAINING_MS@", &body.deadline_ms.to_string())
    );
    let invoke = rows.next().unwrap();
    let msg = hbs_rpc::Message::parse(invoke.as_bytes()).unwrap();
    let value =
        <hbs_wire::device::Invoked as hbs_wire::device::Body>::decode(msg.field("result").unwrap())
            .unwrap()
            .value;
    let sample = &value.values[0].1;
    let lower = sample.t.earliest.unwrap();
    assert!(lower <= sample.t.latest);
    let wanted = expected
        .next()
        .unwrap()
        .replace("@EARLIEST@", &lower.0.to_string())
        .replace("@LATEST@", &sample.t.latest.0.to_string());
    assert_eq!(invoke, wanted);
    assert_eq!(rows.collect::<Vec<_>>(), expected.collect::<Vec<_>>());
    let bytes = fs::read_to_string(case.folder.join("command.bytes")).unwrap();
    assert_eq!(
        bytes.lines().skip(1).collect::<Vec<_>>(),
        ["ID?", "SPEED?", "STOP", "STATE?"]
    );
}
#[test]
fn bench_process_routes_each_callback_and_preserves_the_measurement_source() {
    if support::supervised(
        "bench_run::commands::bench_process_routes_each_callback_and_preserves_the_measurement_source",
    ) {
        return;
    }
    compare("1200", ExitCode::Clean);
}
#[test]
fn a_command_cannot_promote_an_unobserved_value_to_a_measurement() {
    if support::supervised(
        "bench_run::commands::a_command_cannot_promote_an_unobserved_value_to_a_measurement",
    ) {
        return;
    }
    compare("1201", ExitCode::Errored);
}

#[test]
fn redacted_probe_keeps_results_and_removes_identifiers_from_every_output() {
    if support::supervised(
        "bench_run::commands::redacted_probe_keeps_results_and_removes_identifiers_from_every_output",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    // The peer answers every request in full: the call deadline (5 s, the product's) bounds each
    // exchange, not the demo pack's 200 ms (package LOAD-6).
    case.patient_driver();
    case.permit();
    let peer = case.peer("probe-share.bytes", &[]);
    let request = hbs_cli::ProbeRequest {
        bench: case.bench(peer.port()),
        redacted: true,
    };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(
        hbs_cli::probe(&request, &case.install, &case.root, &mut out, &mut err),
        Ok(ProbeCode::Answered)
    );
    peer.finish();
    let out = String::from_utf8(out).unwrap();
    assert!(
        out.contains("장비 1 · 신원 일치 · 응답 필드 수신 · 원문 가림")
            && out.contains("안전 계획과 EOF")
            && out.contains("탐침 종료 코드 0"),
        "{out}"
    );
    assert!(err.is_empty(), "{err:?}");
    for leaked in [
        "EXAMPLE0001",
        "44454d4f",
        "127.0.0.1",
        "example.bench",
        "demo.fan",
        "control_lines",
    ] {
        assert!(!out.contains(leaked), "{out}");
    }
    let request = hbs_cli::ProbeRequest {
        bench: case.folder.join("EXAMPLE_PRIVATE.bench.toml"),
        redacted: true,
    };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let failure =
        hbs_cli::probe(&request, &case.install, &case.root, &mut out, &mut err).unwrap_err();
    let all = format!(
        "{failure:?} {} {}",
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap()
    );
    assert!(
        all.contains("탐침 종료 코드 2") && !all.contains("EXAMPLE_PRIVATE"),
        "{all}"
    );
}

#[test]
fn native_probe_requires_current_pack_trust_and_opens_the_peer_in_safe_only_mode() {
    use hbs_wire::device::{Method, OpenMode};
    if support::supervised(
        "bench_run::commands::native_probe_requires_current_pack_trust_and_opens_the_peer_in_safe_only_mode",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    let manifest = include_bytes!("../../../../fixtures/s5/debugger/native-rsp/pack.toml");
    let folder = case.project.join(".hbstudio/packs/example.rsp");
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("pack.toml"), manifest).unwrap();
    let exe = folder.join("debugger.exe");
    fs::copy(support::built("hbs-peer.exe"), &exe).unwrap();
    let bytes = fs::read(&exe).unwrap();
    let layout = include_bytes!("../../../../fixtures/s5/debugger/target-layout.toml");
    fs::write(folder.join("target.toml"), layout).unwrap();
    let digest = hbs_files::pack_digest(&[
        ("pack.toml".into(), hbs_files::digest(manifest)),
        ("debugger.exe".into(), hbs_files::digest(&bytes)),
        ("target.toml".into(), hbs_files::digest(layout)),
    ]);
    let proj = case.project.join("hbstudio.toml");
    fs::write(
        &proj,
        fs::read_to_string(&proj)
            .unwrap()
            .replace("[pack]", "[pack]\n'example.rsp' = '=1.0.0'"),
    )
    .unwrap();
    let bench = case.project.join("example.bench.toml");
    fs::write(&bench,"schema=1\nname='example'\n[device.probe]\ndriver='example.rsp'\naddress='tcp:127.0.0.1:4308'\n[wiring]\nprobe='probe'\n").unwrap();
    let script = include_str!("../../../../fixtures/s5/debugger/native-probe.transcript");
    fs::write(
        hbs_testkit::peer::script_path(&exe),
        script.replace("@HASH@", digest.hex()),
    )
    .unwrap();
    let journal = hbs_testkit::peer::journal_path(&exe);
    let request = hbs_cli::ProbeRequest {
        bench,
        redacted: true,
    };
    let probe = || {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let answer = hbs_cli::probe(&request, &case.install, &case.root, &mut out, &mut err);
        let shown = format!(
            "{} {}",
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap()
        );
        assert!(
            !shown.contains("127.0.0.1") && !shown.contains("example.rsp"),
            "{shown}"
        );
        (answer, shown)
    };
    let (refused, why) = probe();
    assert!(refused.is_err() && !journal.exists(), "{refused:?} {why}");
    let mut trust = f::trust_demo_v2();
    trust.entries.push(TrustEntry {
        pack: type_name("example.rsp"),
        version: hbs_bench::Version::parse("1.0.0").unwrap(),
        place: PackPlace::Project,
        digest,
        development_folder: None,
        listed_files: None,
        interpreter: None,
    });
    f::write_trust(&case.root, &trust).unwrap();
    let (result, shown) = probe();
    assert_eq!(result, Ok(ProbeCode::Answered), "{shown}");
    assert!(shown.contains("탐침 종료 코드 0"), "{shown}");
    let observed = fs::read_to_string(&journal).unwrap();
    let lines = observed.lines().collect::<Vec<_>>();
    assert_eq!(lines.len(), 3, "{observed}");
    for (line, method) in
        lines
            .iter()
            .zip([Method::Initialize, Method::DeviceOpen, Method::DeviceClose])
    {
        let msg = hbs_rpc::Message::parse(line.as_bytes()).unwrap();
        assert!(
            matches!(msg.kind,hbs_rpc::MessageKind::Request{method:ref got,..} if got==method.as_str()),
            "{line}"
        );
    }
    assert!(lines[1].contains(OpenMode::SafeOnly.as_str()), "{observed}");
    let mut changed = bytes;
    changed.push(0);
    fs::write(&exe, changed).unwrap();
    let (refused, why) = probe();
    assert!(refused.is_err(), "{refused:?} {why}");
    assert_eq!(fs::read_to_string(&journal).unwrap(), observed);
}

/// The output form of a command can invoke any bound role within its declared
/// effects. Without its watchdog or explicit exception, stop before command.run.
#[test]
fn a_callback_capable_of_energizing_the_bound_role_requires_its_watchdog() {
    if support::supervised(
        "bench_run::commands::a_callback_capable_of_energizing_the_bound_role_requires_its_watchdog",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    // The peer answers every request in full: the call deadline (5 s, the product's) bounds each
    // exchange, not the demo pack's 200 ms (package LOAD-6).
    case.patient_driver();
    case.permit_with_watchdog_exception(false);
    let manifest = MANIFEST.replace(r#"["observe"]"#, r#"["observe", "energize"]"#);
    let journal = install_pack(&case, &manifest, "1200");
    let peer = case.peer("guarded-command.bytes", &[]);
    let req = case.request(peer.port(), COMMAND, "guarded-command");
    case.run(&req, ExitCode::Errored);
    peer.finish();
    let record = hbs_run_store::fold_run(&support::run_folder(&req.run.out)).unwrap();
    let refusal = record.result.arm_refusal.unwrap();
    let reason = refusal.reason.unwrap();
    assert_eq!(reason.kind, "permit_watchdog_missing");
    assert_eq!(reason.text.as_deref(), Some("cooler: fan"));
    assert!(record.result.tests.is_empty());
    assert!(
        !journal.exists(),
        "command subprocess received a request before arming"
    );
    let bytes = fs::read_to_string(case.folder.join("guarded-command.bytes")).unwrap();
    assert!(
        bytes
            .lines()
            .skip(1)
            .all(|line| matches!(line, "ID?" | "STOP" | "STATE?")),
        "{bytes}"
    );
}

/// The template's normal open writes O. The CLI probe must select safe_only before the real driver is opened.
#[test]
fn descriptor_probe_selects_safe_only_and_writes_no_bus_on_bytes() {
    if support::supervised(
        "bench_run::commands::descriptor_probe_selects_safe_only_and_writes_no_bus_on_bytes",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    case.driver();
    install_loopback_can(&case);
    let journal = case.folder.join("can-probe.bytes");
    let peer = hbs_testkit::loopback_peer(
        vec![hbs_testkit::Exchange {
            receive: 2,
            reply: b"\r".to_vec(),
        }],
        &journal,
        Duration::from_secs(15),
    );
    let bench = can_bench(&case, peer.port());
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let result = hbs_cli::probe(
        &hbs_cli::ProbeRequest {
            bench,
            redacted: false,
        },
        &case.install,
        &case.root,
        &mut out,
        &mut err,
    );
    assert_eq!(
        result,
        Ok(ProbeCode::Answered),
        "{}",
        String::from_utf8_lossy(&err)
    );
    let header = format!("# port {}\n", peer.port());
    peer.finish();
    assert_eq!(fs::read(&journal).unwrap(), header.as_bytes());
}

pub(super) fn install_loopback_can(case: &Case) -> hbs_schema::Digest {
    let source = support::in_repository("templates/slcan_can");
    let folder = case.project.join(".hbstudio/packs/example.slcan_can");
    let manifest = fs::read_to_string(source.join("pack.toml"))
        .unwrap()
        .replace("transports = [\"serial\"]", "transports = [\"tcp\"]");
    let descriptor = fs::read_to_string(source.join("can.driver.toml")).unwrap();
    let descriptor = descriptor
        .lines()
        .map(|l| {
            if l.starts_with("transport = ") {
                "transport = { kind = \"tcp\" }"
            } else {
                l
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    // The peers answer every exchange in full, or hold a reply until the test releases it: the
    // reply deadline is raised from 250 ms to 30 s, so that the call deadline (5 s, the
    // product's) bounds each exchange and the peer's bytes decide (package LOAD-6).
    let fast = "reply_timeout = \"250 ms\"";
    assert_eq!(descriptor.matches(fast).count(), 1, "{descriptor}");
    let descriptor = descriptor.replace(fast, "reply_timeout = \"30 s\"");
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("pack.toml"), &manifest).unwrap();
    fs::write(folder.join("can.driver.toml"), &descriptor).unwrap();
    let digest = hbs_files::pack_digest(&[
        ("pack.toml".into(), hbs_files::digest(manifest.as_bytes())),
        (
            "can.driver.toml".into(),
            hbs_files::digest(descriptor.as_bytes()),
        ),
    ]);
    let mut trust = f::trust_demo_v2();
    trust.entries.push(TrustEntry {
        pack: type_name("example.slcan_can"),
        version: hbs_bench::Version::parse("0.3.1").unwrap(),
        place: PackPlace::Project,
        digest: digest.clone(),
        development_folder: None,
        listed_files: None,
        interpreter: None,
    });
    f::write_trust(&case.root, &trust).unwrap();
    let project = case.project.join("hbstudio.toml");
    fs::write(
        &project,
        fs::read_to_string(&project)
            .unwrap()
            .replace("[pack]", "[pack]\n'example.slcan_can' = '=0.3.1'"),
    )
    .unwrap();
    digest
}
pub(super) fn can_bench(case: &Case, port: u16) -> PathBuf {
    let bench = case.project.join("example.bench.toml");
    fs::write(&bench,format!("schema=1\nname='example'\n[device.controller]\ndriver='example.slcan_can'\naddress='tcp:127.0.0.1:{}'\n[wiring]\nbus='controller'\n",port)).unwrap();
    bench
}

#[test]
fn a_callback_identity_mismatch_refuses_the_pack_and_only_end_safety_reaches_the_board() {
    if support::supervised(
        "bench_run::commands::a_callback_identity_mismatch_refuses_the_pack_and_only_end_safety_reaches_the_board",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    case.driver();
    let device_pack = case.project.join(".hbstudio/packs/demo");
    let kind = device_pack.join("types/fan.type.toml");
    let input = fs::read_to_string(&kind).unwrap();
    fs::write(
        &kind,
        input
            .replace("effect = \"setpoint\"", "effect = \"destructive\"")
            .replace("limit = \"speed\"\n", ""),
    )
    .unwrap();
    // The peer answers every request in full: the call deadline (5 s, the product's) bounds each
    // exchange, not the demo pack's 200 ms. The pack's digest below is of these bytes (package
    // LOAD-6).
    let descriptor = device_pack.join("fan.driver.toml");
    fs::write(
        &descriptor,
        patient(&fs::read_to_string(&descriptor).unwrap()),
    )
    .unwrap();
    let profile = case.project.join("duts/rig_a.dut.toml");
    let mut dut = fs::read_to_string(&profile).unwrap();
    dut.push_str("\n[identify]\ncheck = ['cooler.speed == 100 rpm']\n");
    fs::write(&profile, dut).unwrap();
    case.permit();
    let manifest = MANIFEST.replace(
        "effects = [\"observe\"]",
        "effects = [\"destructive\", \"energize\", \"observe\"]",
    );
    let journal = install_pack(&case, &manifest, "1200");
    let command_pack = journal.parent().unwrap();
    let command_hash = hbs_files::executable_pack::Files::for_install(command_pack)
        .unwrap()
        .digest;
    let device_hash = hbs_files::executable_pack::Files::for_install(&device_pack)
        .unwrap()
        .digest;
    let mut trust = hbs_machine_store::read::TrustReader::open(case.root.clone())
        .unwrap()
        .read_trust()
        .unwrap();
    let entry = trust
        .entries
        .iter_mut()
        .find(|e| e.pack == type_name("demo"))
        .unwrap();
    entry.digest = device_hash;
    let evidence = m::ConformanceResult {
        key: m::ConformanceKey {
            pack: entry.pack.clone(),
            version: entry.version,
            pack_digest: entry.digest.clone(),
            driver: type_name("demo.fan_ascii"),
        },
        capabilities: vec![m::CapabilityLevel {
            capability: name("safety_eof"),
            level: m::ConformanceLevel::SelfSimulation,
        }],
    };
    f::write_trust(&case.root, &trust).unwrap();
    m::MachineStore::open_writer(case.root.clone())
        .unwrap()
        .record_conformance(evidence)
        .unwrap();
    fs::write(
        hbs_testkit::peer::script_path(&command_pack.join("sample.exe")),
        include_str!("../../../../fixtures/s5/control/callback-identity.peer")
            .replace("@HASH@", command_hash.hex()),
    )
    .unwrap();
    let bytes = case.folder.join("callback-identity.bytes");
    let peer = hbs_testkit::loopback_lines(
        vec![
            ("ID?\n", "DEMO,EXAMPLE0001\n"),
            ("SPEED?\n", "200\n"),
            ("STOP\n", ""),
            ("STATE?\n", "STOPPED\n"),
        ],
        "KICK\n",
        &bytes,
        Duration::from_secs(30),
    );
    let req = case.request(
        peer.port(),
        &format!("{COMMAND}  cooler.start\n\ntest Next\n  cooler.start\n"),
        "callback-identity",
    );
    let (_, err) = case.run(&req, ExitCode::Errored);
    peer.finish();
    assert_eq!(
        fs::read_to_string(bytes)
            .unwrap()
            .lines()
            .skip(1)
            .collect::<Vec<_>>(),
        ["ID?", "SPEED?", "STOP", "STATE?"],
        "{err}"
    );
    let lines = support::record_lines(&support::run_folder(&req.run.out));
    assert!(
        lines.iter().any(|l| l.contains("identity_mismatch")
            && l.contains("set_speed")
            && l.contains("100")
            && l.contains("200")),
        "{lines:#?}"
    );
    assert!(
        lines
            .iter()
            .any(|l| l.contains("identity_mismatch") && l.contains("fault")),
        "{lines:#?}"
    );
    assert!(
        lines
            .iter()
            .any(|l| l.contains("end_state") && l.contains("cooler") && l.contains("confirmed")),
        "{lines:#?}"
    );
    assert!(
        lines.iter().any(|l| l.contains("stopped_on_error")),
        "{lines:#?}"
    );
    assert!(
        !lines
            .iter()
            .any(|l| l.contains("Next") && l.contains("enter")),
        "{lines:#?}"
    );
    let peer_log = fs::read_to_string(journal).unwrap();
    assert!(
        peer_log.lines().any(|l| l.contains("check")
            && l.contains("rejected")
            && l.contains("identity_mismatch")),
        "{peer_log}"
    );
}
