use super::opening::Fault;
use super::*;
use hbs_wire::device;

// RPC ids route replies. A retry with a fresh id is still the same equipment operation.
fn requested(line: &str) -> Option<String> {
    let msg = Message::parse(line.as_bytes()).ok()?;
    let MessageKind::Request { method, .. } = &msg.kind else {
        return None;
    };
    if device::Method::parse(method) != Some(device::Method::DeviceInvoke) {
        return Some(method.clone());
    }
    let call = device::Invoke::decode(msg.field("params").unwrap())
        .unwrap()
        .value;
    let mut operation = call.verb;
    for (field, value) in call.args {
        let value = value.value().unwrap();
        operation.push_str(&format!(
            " {field}={}{}",
            value.value.get().trim_matches('"'),
            value.unit.as_deref().unwrap_or("")
        ));
    }
    Some(operation)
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
    let base = include_str!("../../../../../fixtures/s5/control/arming-recovery.peer")
        .replace("PACK_DIGEST", key.digest.hex());
    let ordered = [
        "initialize",
        "device.open",
        "device.safe_plan",
        device::Method::DeviceHealth.as_str(),
        "protection_state",
        "set_ovp voltage=16V",
        "protection_state",
        "protection_state",
        "set_ocp current=3A",
        "protection_state",
        "watchdog_state",
        "arm period=2s",
        "watchdog_state",
    ];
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
    let expected = ordered[rpc - 1];
    let target_id = Id::String(format!("rpc:{rpc}"));
    client.journal_line(&log, &format!("the request rpc:{rpc} {expected}"), |line| {
        Message::parse(line.as_bytes())
            .is_ok_and(|m| matches!(m.kind, MessageKind::Request { id, .. } if id == target_id))
            && requested(line).as_deref() == Some(expected)
    });
    if fault != Fault::ControlEof {
        let message = client.response(id);
        let report = c::BenchObservation::decode(
            message
                .field("result")
                .unwrap_or_else(|| panic!("{fault:?} {}: {}", expected, message.raw())),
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
            assert_eq!(
                report.detail.as_deref(),
                Some(if target == 0 {
                    "health_unconfirmed"
                } else {
                    "protection_unconfirmed"
                }),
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
    // Never armed, but the bench is still connected when the input ends.
    client.child.close_input();
    let exit = client.child.finish();
    assert_eq!(
        exit.exit_code,
        LOST_WHILE_HELD,
        "{fault:?}: {}",
        String::from_utf8_lossy(&exit.stderr)
    );
    let journal = fs::read_to_string(log).unwrap();
    let actual: Vec<_> = journal.lines().filter_map(requested).collect();
    assert_eq!(
        actual[..rpc],
        ordered[..rpc],
        "{fault:?} {target}: {actual:?}"
    );
    let equipment: Vec<_> = actual[rpc..]
        .iter()
        .map(String::as_str)
        .filter(|m| {
            ![
                device::Method::DeviceSafe.as_str(),
                device::Method::DeviceClose.as_str(),
                device::Method::DeviceCancel.as_str(),
            ]
            .contains(m)
        })
        .collect();
    let recovery = match (fault, target) {
        (Fault::Refused, 2..=4) => vec!["set_ovp voltage=12V"],
        (Fault::Refused, 5..=7) => vec!["set_ocp current=2A"],
        (Fault::Refused, 8..=9) => vec!["arm period=2s"],
        _ => Vec::new(),
    };
    assert_eq!(equipment, recovery, "{fault:?} {target}: {actual:?}");
    assert!(journal.lines().filter_map(|line| Message::parse(line.as_bytes()).ok()).all(|msg|
        !matches!(&msg.kind, MessageKind::Notification {method} if device::Method::parse(method)==Some(device::Method::DeviceKick))
    ));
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
