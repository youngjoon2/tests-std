use super::opening::Fault;
use super::*;
use hbs_wire::device;

fn requested(line: &str) -> Option<(String, String)> {
    let msg = Message::parse(line.as_bytes()).ok()?;
    let MessageKind::Request {
        method,
        id: Id::String(id),
    } = &msg.kind
    else {
        return None;
    };
    let member = if device::Method::parse(method) == Some(device::Method::DeviceInvoke) {
        device::Invoke::decode(msg.field("params")?)
            .ok()?
            .value
            .verb
    } else {
        method.clone()
    };
    Some((id.clone(), member))
}

fn exercise(target: usize, fault: Fault) {
    let folder = support::case_folder().join(format!("{fault:?}"));
    fs::create_dir(&folder).unwrap();
    let case = Case::new(&folder);
    let files = super::protection::protected(&case, 1);
    let exe = case.install.driver_std();
    fs::copy(support::built("hbs-peer.exe"), exe).unwrap();
    let trust = hbs_machine_store::read::TrustReader::open(case.root.clone())
        .unwrap()
        .read_trust()
        .unwrap();
    let key = trust
        .entries
        .iter()
        .find(|entry| entry.pack == type_name("example.protected"))
        .unwrap();
    let base = include_str!("../../../../../fixtures/s4/control/protection.peer")
        .replace("PACK_DIGEST", key.digest.hex());
    let ordered: Vec<_> = base
        .lines()
        .skip(1)
        .step_by(2)
        .map(|m| m.strip_prefix("> ").unwrap())
        .collect();
    let rpc = target + 4;
    let mut script = base.lines().take(2 * rpc).collect::<Vec<_>>().join("\n") + "\n";
    match fault {
        Fault::Silent | Fault::ControlEof => script.push_str("! hold\n"),
        Fault::ChildExit => script.push_str("! exit 19\n"),
        Fault::Refused => {
            let refusal = include_str!("../../../../../fixtures/s4/control/opening-fault.peer")
                .lines()
                .nth(4)
                .unwrap();
            script.push_str(&refusal.replace("rpc:2", &format!("rpc:{rpc}")));
            for next in 1..=3 {
                script.push_str("\n> subsequent exchange\n");
                script.push_str(
                    &refusal
                        .replace("rpc:2", &format!("rpc:{}", rpc + next))
                        .replace("EXAMPLE_REFUSAL", "EXAMPLE_RESTORE_REFUSAL"),
                );
            }
            script.push_str("\n! hold\n");
        }
    }
    fs::write(hbs_testkit::peer::script_path(exe), script).unwrap();
    let log = hbs_testkit::peer::journal_path(exe);
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    let mut client = Client::open(&folder);
    let open: c::BenchObservation = client.ok(c::Method::Connect, &files);
    let lock = store.device_locks().unwrap();
    assert_eq!(lock.len(), 1);
    let mut approval = approve(&open);
    approval.unverified_safety = vec!["psu".into()];
    let id = client.send(c::Method::Arm, &approval);
    let expected = (format!("rpc:{rpc}"), ordered[rpc - 1].to_owned());
    hbs_testkit::wait_for_journal_line(&log, Duration::from_secs(10), |line| {
        requested(line).as_ref() == Some(&expected)
    })
    .unwrap();
    if fault != Fault::ControlEof {
        let message = client.response(id);
        let report = c::BenchObservation::decode(
            message
                .field("result")
                .unwrap_or_else(|| panic!("{fault:?} {}: {}", expected.1, message.raw())),
        )
        .unwrap()
        .value;
        assert_eq!(report.session, open.session);
        super::opening::assert_first_failure(&report, fault, "psu");
        assert_eq!(report.channels.len(), 1);
        let channel = &report.channels[0];
        assert_eq!(
            (
                channel.device.as_str(),
                channel.role.as_deref(),
                channel.endpoint.as_str(),
                channel.channel.as_str()
            ),
            ("psu", Some("main"), "ep1", "1")
        );
        assert!(
            channel.outcome.is_none(),
            "{fault:?}: refusal preceded the end-state check: {channel:?}"
        );
        assert_ne!(
            report.state,
            Known::Known(c::BenchPhase::Armed),
            "{report:?}"
        );
        assert!(
            report.idle_time.is_none() && report.permit.is_none() && report.detail.is_some(),
            "{report:?}"
        );
        if fault == Fault::Refused {
            assert!(
                report
                    .detail
                    .as_deref()
                    .is_some_and(|d| d.contains(if target == 0 {
                        "health_unconfirmed"
                    } else {
                        "protection_unconfirmed"
                    }) || d.contains("restoration_failed")),
                "{report:?}"
            );
        }
        let why = client.refused(
            c::Method::Keep,
            &c::BenchConnection {
                session: open.session,
            },
        );
        assert!(why.data.detail.is_some());
    }
    client.child.close_input();
    let exit = client.child.finish();
    assert_eq!(
        exit.exit_code,
        Some(0),
        "{fault:?}: {}",
        String::from_utf8_lossy(&exit.stderr)
    );
    let journal = fs::read_to_string(log).unwrap();
    let actual: Vec<_> = journal.lines().filter_map(requested).collect();
    assert_eq!(
        actual[..rpc]
            .iter()
            .map(|x| x.1.as_str())
            .collect::<Vec<_>>(),
        ordered[..rpc]
    );
    assert_eq!(actual.iter().filter(|p| *p == &expected).count(), 1);
    assert!(!actual.iter().any(|(_, member)| member == "on"));
    assert!(journal.lines().filter_map(|line| Message::parse(line.as_bytes()).ok()).all(|msg|
        !matches!(&msg.kind, MessageKind::Notification {method} if device::Method::parse(method)==Some(device::Method::DeviceKick))
    ));
    if target >= 2 && fault == Fault::Refused {
        // The first bounded restoration must address the last touched setting.
        assert_eq!(
            actual[rpc].1,
            if target >= 8 {
                "arm"
            } else if target >= 5 {
                "set_ocp"
            } else {
                "set_ovp"
            },
            "{actual:?}"
        );
    }
    assert!(store.device_locks().unwrap().is_empty() && store.survivors().unwrap().is_empty());
}

macro_rules! arming_case {
    ($test:ident,$position:expr) => {
        #[test]
        fn $test() {
            if support::supervised(concat!(
                "bench_run::interactive::protection_faults::",
                stringify!($test)
            )) {
                return;
            }
            for fault in [
                Fault::Refused,
                Fault::Silent,
                Fault::ChildExit,
                Fault::ControlEof,
            ] {
                exercise($position, fault);
            }
        }
    };
}
arming_case!(health_exchange_faults_never_arm, 0);
arming_case!(ovp_prior_read_faults_never_arm, 1);
arming_case!(ovp_write_faults_never_arm, 2);
arming_case!(ovp_readback_faults_never_arm, 3);
arming_case!(ocp_prior_read_faults_never_arm, 4);
arming_case!(ocp_write_faults_never_arm, 5);
arming_case!(ocp_readback_faults_never_arm, 6);
arming_case!(watchdog_prior_read_faults_never_arm, 7);
arming_case!(watchdog_write_faults_never_arm, 8);
arming_case!(watchdog_readback_faults_never_arm, 9);
