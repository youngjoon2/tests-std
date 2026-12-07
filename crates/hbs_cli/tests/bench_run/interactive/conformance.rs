//! Package UXR-W3O (ADR 0072 decision 4, ACC-7.50): `pack.manage`'s `test` over the resident
//! engine. The drivers are the product's and the test peer's byte model over the conformance
//! tunnel: no port, device or network is opened.
use crate::{
    bench_run::Case,
    support::{self, Client},
};
use hbs_cli::{PackTestCode, PackTestRequest, pack_test};
use hbs_machine_store::read::StoreRoot;
use hbs_rpc::{Message, MessageKind};
use hbs_wire::{Known, control as c, device::Body};
use std::{
    fs,
    path::{Path, PathBuf},
};

fn ask(operation: c::PackOperation, folder: &Path, expected: Option<c::PackPin>) -> c::PackAction {
    c::PackAction {
        operation: Known::Known(operation),
        folder: folder.to_str().unwrap().into(),
        project: None,
        interpreter: None,
        expected,
        confirmation: None,
        revoke: None,
        expected_digest: None,
    }
}
/// A case whose install holds the product driver and the simulator, as an app folder does.
fn installed() -> Case {
    let case = Case::new(&support::case_folder());
    case.driver();
    fs::copy(support::built("hbs-sim.exe"), case.install.sim_host()).unwrap();
    case
}
fn pack(case: &Case, source: &str) -> PathBuf {
    let folder = case.folder.join(source.rsplit('/').next().unwrap());
    support::copy_tree(&support::in_repository(source), &folder);
    folder
}

/// The same hand packs through the app's request and through `hbs pack test`, each with a store
/// of its own: the same verdict, the same record of the PC store byte for byte, the same failures
/// (vector, step, cause, bytes) as the command's lines, and the levels of the answer are the
/// recorded ones. A request whose pin is not the folder's is refused before anything runs.
/// Catches another runner or a reduced vector set behind the request, a result not recorded, a
/// level above the pack's own simulation, a failure's fact dropped, and a stale pin tested.
#[test]
fn the_apps_conformance_test_finds_and_records_what_hbs_pack_test_does() {
    if support::supervised_alone(
        "ahead::conformance::the_apps_conformance_test_finds_and_records_what_hbs_pack_test_does",
    ) {
        return;
    }
    let case = installed();
    let mut client = Client::open(&case.folder);
    let alone = StoreRoot::new(case.folder.join("machine-alone")).unwrap();
    for (source, passes) in [
        ("templates/ascii_relay", true),
        ("fixtures/s3/conformance/wrong_sim", false),
    ] {
        let folder = pack(&case, source);
        let seen: c::PackReport = client.ok(
            c::Method::ManagePack,
            &ask(c::PackOperation::Inspect, &folder, None),
        );
        assert!(seen.conformance.is_none());
        let before = fs::read(case.root.as_path().join("conformance.json")).ok();
        let mut other = seen.pin.clone();
        other.digest = format!("sha256:{}", "e".repeat(64));
        client.refused(
            c::Method::ManagePack,
            &ask(c::PackOperation::Test, &folder, Some(other)),
        );
        client.refused(
            c::Method::ManagePack,
            &ask(c::PackOperation::Test, &folder, None),
        );
        assert_eq!(
            fs::read(case.root.as_path().join("conformance.json")).ok(),
            before
        );
        let tested: c::PackReport = client.ok(
            c::Method::ManagePack,
            &ask(c::PackOperation::Test, &folder, Some(seen.pin.clone())),
        );
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = pack_test(
            &PackTestRequest {
                folder: folder.clone(),
            },
            &case.install,
            &alone,
            &mut out,
            &mut err,
        )
        .unwrap();
        let lines = String::from_utf8(out).unwrap();
        let result = tested.conformance.as_ref().unwrap();
        let (verdict, expected) = if passes {
            (c::ConformanceVerdict::Passed, PackTestCode::Passed)
        } else {
            (c::ConformanceVerdict::Failed, PackTestCode::Failed)
        };
        assert_eq!(code, expected, "{source}: {lines}");
        assert_eq!(
            result.verdict,
            Known::Known(verdict),
            "{source}: {result:?}"
        );
        assert_eq!(
            String::from_utf8(fs::read(case.root.as_path().join("conformance.json")).unwrap()),
            String::from_utf8(fs::read(alone.as_path().join("conformance.json")).unwrap()),
            "{source}"
        );
        // Testing is no permission and changes no pack byte.
        assert_eq!(tested.pin, seen.pin);
        assert_eq!(tested.state, seen.state);
        assert!(tested.grant.is_none());
        // The levels are the recorded ones: what the command printed for each capability.
        for level in &tested.inspection.as_ref().unwrap().verification {
            let word = match &level.level {
                Known::Known(c::VerificationLevel::Declared) => "선언됨",
                Known::Known(c::VerificationLevel::SelfSimulation) => "자기 시뮬레이션과 일치",
                Known::Unrecognized(other) => panic!("{other}"),
            };
            let line = format!("{}: {word}", level.capability);
            assert!(lines.lines().any(|l| l == line), "{line}: {lines}");
        }
        // Each failure is one of the command's failure lines, in their order.
        let hex = |bytes: &Option<Vec<u8>>| {
            bytes
                .iter()
                .flatten()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>()
        };
        let failures = result
            .failures
            .iter()
            .map(|f| {
                format!(
                    "{} {} {} step {}: {} ({}); sent={}; received={}",
                    f.device_type,
                    f.capability,
                    f.vector,
                    f.step,
                    f.detail.kind,
                    f.detail.text.korean,
                    hex(&f.sent),
                    hex(&f.received)
                )
            })
            .collect::<Vec<_>>();
        let printed = lines
            .lines()
            .filter(|line| line.contains("; sent="))
            .collect::<Vec<_>>();
        assert_eq!(failures, printed, "{source}");
        assert_eq!(failures.is_empty(), passes, "{source}");
        assert_eq!(result.failures_omitted, 0);
        if !passes {
            let declared = result
                .failures
                .iter()
                .find(|f| f.vector == "declared_base")
                .unwrap();
            assert_eq!(declared.driver, "example.bad_sim");
            assert!(
                declared.detail.text.english.contains("independent twin")
                    && declared.detail.text.korean.contains("독립 쌍둥이"),
                "{declared:?}"
            );
            assert!(declared.sent.is_some() && declared.received.is_some());
        }
    }
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
}

/// While a conformance test runs, another pack request is answered `busy` at once, and a safing
/// request without a connection (`bench.recover`) is answered before the test ends: the test
/// holds back no safing. Catches the test run on the bench session's own thread (the recovery
/// would wait for its end), and a second pack request queued behind it.
#[test]
fn a_running_conformance_test_is_busy_for_packs_and_holds_back_no_safing() {
    if support::supervised_alone(
        "ahead::conformance::a_running_conformance_test_is_busy_for_packs_and_holds_back_no_safing",
    ) {
        return;
    }
    let case = installed();
    let folder = pack(&case, "templates/ascii_relay");
    let mut client = Client::open(&case.folder);
    let inspect = ask(c::PackOperation::Inspect, &folder, None);
    let seen: c::PackReport = client.ok(c::Method::ManagePack, &inspect);
    let test = client.send(
        c::Method::ManagePack,
        &ask(c::PackOperation::Test, &folder, Some(seen.pin)),
    );
    let error = |message: &Message| {
        c::ErrorObject::decode(
            message
                .field("error")
                .unwrap_or_else(|| panic!("expected refusal: {}", message.raw())),
        )
        .unwrap()
        .value
    };
    let second = client.send(c::Method::ManagePack, &inspect);
    let busy = client.response(second);
    assert_eq!(error(&busy).data.kind, Known::Known(c::ErrorKind::Busy));
    let recovery = client.send(
        c::Method::Recover,
        &c::BenchRecovery {
            bench: case
                .project
                .join("absent.bench.toml")
                .to_str()
                .unwrap()
                .into(),
        },
    );
    // `response` fails on an answer of another request: the test's has not come yet.
    let safing = client.response(recovery);
    assert_ne!(error(&safing).data.kind, Known::Known(c::ErrorKind::Busy));
    let answer = client.response(test);
    let report = c::PackReport::decode(answer.field("result").unwrap())
        .unwrap()
        .value;
    assert_eq!(
        report.conformance.unwrap().verdict,
        Known::Known(c::ConformanceVerdict::Passed)
    );
    let _: c::PackReport = client.ok(c::Method::ManagePack, &inspect);
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
}

/// What the test cannot run is refused with the host's reason in both languages and no record:
/// an executable driver without an independent peer, a pack without a driver, and the code of a
/// pack this PC does not permit (its program is not started: there is none). Catches a refusal
/// given as a failed test, a reason in one language, and code run without its permission.
#[test]
fn what_the_test_cannot_run_is_refused_with_its_reason() {
    if support::supervised(
        "ahead::conformance::what_the_test_cannot_run_is_refused_with_its_reason",
    ) {
        return;
    }
    let case = installed();
    let mut client = Client::open(&case.folder);
    let head = "version = \"0.1.0\"\nhost_api = \"^1\"\nlicense = \"MIT\"\n";
    let driver = "[[driver]]\nid = \"example.code\"\nimplements = [\"relay@1\"]\ntransports = [\"tcp\"]\nrun = { program = \"never-start.exe\" }\n";
    let peer = "[driver.test_peer]\nframing = { kind = \"ascii\", terminator = \"\\r\\n\", reply_timeout = \"200 ms\" }\nidentify = \"none\"\n[driver.test_peer.verb.close]\nsend = \"on\"\n[driver.test_peer.verb.open]\nsend = \"off\"\n";
    for (id, files, body, english, korean) in [
        (
            "example.code",
            "\"pack.toml\", \"never-start.exe\"",
            driver.to_owned(),
            "no independent conformance peer declared",
            "독립 적합성 상대 선언 없음",
        ),
        (
            "example.empty",
            "\"pack.toml\"",
            String::new(),
            "No descriptor driver to test",
            "시험할 기술 파일 드라이버 없음",
        ),
        (
            "example.code",
            "\"pack.toml\", \"never-start.exe\"",
            format!("{driver}{peer}"),
            "needs the permission record",
            "허용 기록이 필요함",
        ),
    ] {
        let folder = hbs_files::project_pack_place(&case.project).join(id);
        fs::create_dir_all(&folder).unwrap();
        fs::write(
            folder.join("pack.toml"),
            format!("id = \"{id}\"\n{head}files = [{files}]\n{body}"),
        )
        .unwrap();
        fs::write(folder.join("never-start.exe"), b"EXAMPLE").unwrap();
        let seen: c::PackReport = client.ok(
            c::Method::ManagePack,
            &ask(c::PackOperation::Inspect, &folder, None),
        );
        let refused = client.refused(
            c::Method::ManagePack,
            &ask(c::PackOperation::Test, &folder, Some(seen.pin)),
        );
        let reason = refused.data.reason.as_deref().unwrap();
        assert!(
            reason.english.contains(english) && reason.korean.contains(korean),
            "{id}: {reason:?}"
        );
        assert!(!case.root.as_path().join("conformance.json").exists());
    }
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
}

/// Fix round 1, L1: a session a person ends while a conformance test runs ends at once, as the
/// app ends one (`engine.shutdown`, refused while the test is in progress, then the end of the
/// input): the engine is gone before the test is through, and the next session takes a safing
/// request. The test's own record is the witness: it writes the PC store when it ends, and the
/// ended engine wrote none. Catches an engine that waits for its test before it ends (the app's
/// session stays `Ending` meanwhile and opens no other, so nothing can be made safe).
#[test]
fn a_session_ended_during_a_conformance_test_ends_before_the_test() {
    if support::supervised_alone(
        "ahead::conformance::a_session_ended_during_a_conformance_test_ends_before_the_test",
    ) {
        return;
    }
    let case = installed();
    let folder = pack(&case, "templates/ascii_relay");
    let mut client = Client::open(&case.folder);
    let inspect = ask(c::PackOperation::Inspect, &folder, None);
    let seen: c::PackReport = client.ok(c::Method::ManagePack, &inspect);
    client.send(
        c::Method::ManagePack,
        &ask(c::PackOperation::Test, &folder, Some(seen.pin)),
    );
    let busy = client.refused(c::Method::ManagePack, &inspect);
    assert_eq!(busy.data.kind, Known::Known(c::ErrorKind::Busy));
    let shutdown = client.refused(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(shutdown.data.kind, Known::Known(c::ErrorKind::Busy));
    // Closes the input and waits for the engine's end. Nothing was held: the session is closed.
    assert_eq!(client.child.finish().exit_code, Some(0));
    assert!(
        !case.root.as_path().join("conformance.json").exists(),
        "the engine waited for its conformance test"
    );
    let mut next = Client::open(&case.folder);
    let safing = next.refused(
        c::Method::Recover,
        &c::BenchRecovery {
            bench: case
                .project
                .join("absent.bench.toml")
                .to_str()
                .unwrap()
                .into(),
        },
    );
    assert_ne!(safing.data.kind, Known::Known(c::ErrorKind::Busy));
    let _: c::ShutdownAccepted = next.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(next.child.finish().exit_code, Some(0));
}

/// Fix round 1, L1: the programs of a conformance test cut by the session's end. The simulator is
/// the replay peer, which takes `initialize` and answers nothing: the product driver has opened
/// its tunnel and both run when the control ends. `Started::finish` fails unless the engine and
/// every process it started end by themselves; then neither program's file is in use. Catches a
/// driver or a simulator that outlives the engine that left its test.
#[test]
fn the_programs_of_a_conformance_test_cut_by_the_sessions_end_end_too() {
    if support::supervised_alone(
        "ahead::conformance::the_programs_of_a_conformance_test_cut_by_the_sessions_end_end_too",
    ) {
        return;
    }
    let case = installed();
    let simulator = case.install.sim_host();
    fs::copy(support::built("hbs-peer.exe"), simulator).unwrap();
    fs::write(
        hbs_testkit::peer::script_path(simulator),
        "hbs-transcript 1 a simulator that answers nothing\n! hold\n",
    )
    .unwrap();
    let folder = pack(&case, "templates/ascii_relay");
    let mut client = Client::open(&case.folder);
    let seen: c::PackReport = client.ok(
        c::Method::ManagePack,
        &ask(c::PackOperation::Inspect, &folder, None),
    );
    client.send(
        c::Method::ManagePack,
        &ask(c::PackOperation::Test, &folder, Some(seen.pin)),
    );
    client.journal_line(
        &hbs_testkit::peer::journal_path(simulator),
        "initialize",
        |line| support::method_of(line) == Some(hbs_wire::device::Method::Initialize),
    );
    let programs = [case.install.driver_std(), simulator];
    let free = |program: &Path| fs::OpenOptions::new().write(true).open(program).is_ok();
    for program in programs {
        assert!(!free(program), "not running: {}", program.display());
    }
    assert_eq!(client.child.finish().exit_code, Some(0));
    for program in programs {
        assert!(free(program), "still running: {}", program.display());
    }
}

/// Fix round 1, F2 (acceptance 2): what the app's conformance test opens. The driver of the test
/// is the replay peer, which journals every line it receives: the one device it is asked to open
/// is at the conformance tunnel, with no unit of a bus, and its command line holds only what the
/// pack declares. Catches a conformance test that opens another address beside the tunnel or in
/// its place (a port, a bench's device), and one that hands the driver an address to open.
#[test]
fn the_apps_conformance_test_opens_the_tunnel_and_nothing_else() {
    if support::supervised_alone(
        "ahead::conformance::the_apps_conformance_test_opens_the_tunnel_and_nothing_else",
    ) {
        return;
    }
    let case = installed();
    let folder = hbs_files::project_pack_place(&case.project).join("example.python_relay");
    support::copy_tree(&support::in_repository("templates/python_relay"), &folder);
    let driver = case.folder.join("fixture interpreter.exe");
    fs::copy(support::built("hbs-peer.exe"), &driver).unwrap();
    let mut said = Vec::new();
    assert_eq!(
        hbs_cli::pack_enable(
            &hbs_cli::PackEnableRequest {
                folder: folder.clone(),
                interpreter: Some(driver.clone()),
            },
            &case.install,
            &case.root,
            &mut &b"example.python_relay\n"[..],
            &mut Vec::new(),
            &mut said,
        ),
        Ok(hbs_cli::PackEnableCode::Enabled),
        "{}",
        String::from_utf8_lossy(&said)
    );
    let mut client = Client::open(&case.folder);
    let seen: c::PackReport = client.ok(
        c::Method::ManagePack,
        &ask(c::PackOperation::Inspect, &folder, None),
    );
    let hash = seen.pin.digest.strip_prefix("sha256:").unwrap();
    fs::write(
        hbs_testkit::peer::script_path(&driver),
        include_str!("../../../../../fixtures/s5/debugger/python-open-refused.transcript")
            .replace("@HASH@", hash),
    )
    .unwrap();
    let tested: c::PackReport = client.ok(
        c::Method::ManagePack,
        &ask(c::PackOperation::Test, &folder, Some(seen.pin)),
    );
    assert_eq!(
        tested.conformance.unwrap().verdict,
        Known::Known(c::ConformanceVerdict::Failed),
        "the peer refuses the open"
    );
    let journal = fs::read_to_string(hbs_testkit::peer::journal_path(&driver)).unwrap();
    let script = folder.join("adapter.py");
    let mut opened = 0;
    for line in journal.lines() {
        if let Some(argument) = line.strip_prefix(hbs_testkit::peer::JOURNAL_ARG_PREFIX) {
            assert!(
                ["-X", "utf8", "-u", "-B"].contains(&argument) || Path::new(argument) == script,
                "{argument}"
            );
            continue;
        }
        let Ok(message) = Message::parse(line.as_bytes()) else {
            continue;
        };
        if let MessageKind::Request { method, .. } = &message.kind
            && method == hbs_wire::device::Method::DeviceOpen.as_str()
        {
            let open = hbs_wire::device::DeviceOpen::decode(message.field("params").unwrap())
                .unwrap()
                .value;
            assert_eq!(open.address, "tunnel:conformance", "{line}");
            assert_eq!(open.unit, None, "{line}");
            opened += 1;
        }
    }
    assert!(opened > 0, "no open in the journal: {journal}");
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
}
