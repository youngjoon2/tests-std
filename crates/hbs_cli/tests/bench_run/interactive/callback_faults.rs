use super::super::commands::{COMMAND, MANIFEST, install_pack};
use super::*;
use hbs_files::executable_pack::Files;
use hbs_record::EventBody;
use hbs_wire::device;
const BASE: &str = include_str!("../../../../../fixtures/s5/control/bench-command.transcript");
const FAULT: &str = include_str!("../../../../../fixtures/s5/control/command-peer-faults.lines");
const EQUIPMENT: &str = include_str!("../../../../../fixtures/s4/control/late-body.peer");
fn line(key: &str) -> &str {
    FAULT
        .lines()
        .skip(1)
        .filter_map(|s| s.split_once('|'))
        .find(|(k, _)| *k == key)
        .unwrap()
        .1
}
fn with_registry(case: &Case, run: &BenchRunRequest, session: u64) -> c::Start {
    let mut req = super::safety::run_request(case, run, session);
    let project = case.project.join(".hbstudio/packs");
    let selected = [
        ("std", "0.7.1", case.install.packs().join("std")),
        ("demo", "0.2.0", project.join("demo")),
        ("sample", "1.0.0", project.join("sample")),
    ]
    .map(|(pack, version, folder)| {
        (
            type_name(pack),
            version.to_owned(),
            Files::for_install(&folder).unwrap().digest,
        )
    });
    let content = hbs_files::registry_content_digest(&selected, &[(type_name("demo.fan"), 1)]);
    let bound = format!(
        "test sha256:{}\ndut sha256:{}\nregistry {}\n",
        req.tests[0].sha256,
        req.profile_chain[0].sha256,
        content.as_str()
    );
    req.input_sha256 = Some(hbs_files::digest(bound.as_bytes()).hex().to_owned());
    req
}
fn exercise(fault: &str) {
    let folder = support::case_folder();
    let case = Case::new(&folder);
    let pack_log = install_pack(&case, MANIFEST, "1200");
    let sample = case.project.join(".hbstudio/packs/sample");
    let pack_hash = Files::for_install(&sample).unwrap().digest;
    let signal = hbs_testkit::TestSignal::new().unwrap();
    let mut script = BASE.lines().take(4).collect::<Vec<_>>().join("\n") + "\n";
    match fault {
        "record" => {
            script += line("record");
            script += &format!(
                "\n! event before {}\n> failed record\n! hold\n",
                signal.name()
            );
        }
        "child" => {
            script += line("read");
            script += &format!("\n! event after {}\n! exit 19\n", signal.name());
        }
        "late" => {
            script = BASE.replace("@SPEED@", "10");
            script += line("late");
            script += "\n> stale callback refusal\n! hold\n";
        }
        _ => {
            script += line("read");
            script += "\n> terminal response\n! hold\n";
        }
    }
    fs::write(
        hbs_testkit::peer::script_path(&sample.join("sample.exe")),
        script.replace("@HASH@", pack_hash.hex()),
    )
    .unwrap();
    let exe = case.install.driver_std();
    fs::copy(support::built("hbs-peer.exe"), exe).unwrap();
    let device_script = match fault {
        "adapter_exit" => {
            EQUIPMENT.lines().take(8).collect::<Vec<_>>().join("\n") + "\n! exit 19\n"
        }
        "device_declined" => {
            let body =
                include_str!("../../../../../fixtures/s5/control/manual-device-faults.lines")
                    .lines()
                    .find_map(|s| s.strip_prefix("adapter_reject|"))
                    .unwrap();
            EQUIPMENT
                .lines()
                .take(8)
                .chain([body])
                .chain(EQUIPMENT.lines().skip(11))
                .collect::<Vec<_>>()
                .join("\n")
                + "\n"
        }
        "deadline" => EQUIPMENT.lines().take(8).collect::<Vec<_>>().join("\n") + "\n! hold\n",
        "record" => {
            EQUIPMENT
                .lines()
                .take(7)
                .chain(EQUIPMENT.lines().skip(11))
                .collect::<Vec<_>>()
                .join("\n")
                .replace("rpc:5", "rpc:4")
                .replace("rpc:6", "rpc:5")
                .replace("rpc:7", "rpc:6")
                .replace("rpc:8", "rpc:7")
                .replace("rpc:9", "rpc:8")
                .replace("rpc:10", "rpc:9")
                + "\n"
        }
        "late" => {
            EQUIPMENT
                .lines()
                .take(9)
                .chain(EQUIPMENT.lines().skip(11))
                .collect::<Vec<_>>()
                .join("\n")
                + "\n"
        }
        _ => EQUIPMENT.into(),
    };
    fs::write(
        hbs_testkit::peer::script_path(exe),
        device_script.replace("PACK_DIGEST", f::trust_demo_v2().entries[0].digest.hex()),
    )
    .unwrap();
    let device_log = hbs_testkit::peer::journal_path(exe);
    let selection = COMMAND.replace("1100 rpm .. 1300 rpm", "1 rpm .. 1300 rpm") + "  wait 60 s\n";
    let req = case.request(1, &selection, "runs");
    let files = inputs(&case, req.bench.clone());
    let mut client = Client::open(&folder);
    let opened: c::BenchObservation = client.ok(c::Method::Connect, &files);
    let armed: c::BenchObservation = client.ok(c::Method::Arm, &approve(&opened));
    let start = with_registry(&case, &req, armed.session);
    let response: c::StartReply = client.ok(c::Method::Start, &start);
    let c::StartReply::Started(run) = response else {
        panic!("{response:?}")
    };
    let dir = Path::new(&run.directory);
    let mut locked = None;
    match fault {
        "record" => {
            client.journal_line(&pack_log, "naming sample.spin_sample", |l| {
                l.contains("sample.spin_sample")
            });
            let file = fs::File::options()
                .read(true)
                .write(true)
                .open(dir.join("run.jsonl"))
                .unwrap();
            file.try_lock().unwrap();
            locked = Some(file);
            signal.set().unwrap();
        }
        "late" => {
            client.journal_line(&pack_log, "the late answer (late-next)", |l| {
                let hand = include_str!("../../../../../fixtures/s5/control/command.transcript")
                    .lines()
                    .last()
                    .unwrap()
                    .strip_prefix("> ")
                    .unwrap();
                l == hand.replace("rpc:4", "late-next")
            });
            let _: c::BenchObservation = client.ok(
                c::Method::MakeSafe,
                &c::BenchConnection {
                    session: armed.session,
                },
            );
        }
        _ => {
            client.journal_line(&device_log, "naming speed", |l| l.contains("speed"));
            if fault == "child" {
                signal.set().unwrap();
            }
            if fault == "device_declined" {
                client.journal_line(&pack_log, "naming inner and EXAMPLE_REFUSAL", |s| {
                    s.contains("inner") && s.contains("EXAMPLE_REFUSAL")
                });
                let _: c::BenchObservation = client.ok(
                    c::Method::MakeSafe,
                    &c::BenchConnection {
                        session: armed.session,
                    },
                );
            }
            if fault == "eof" {
                client.child.close_input();
            }
        }
    }
    if fault != "eof" {
        while client.finished.is_empty() {
            client.read();
        }
        assert_eq!(client.finished[0].run, run.run);
        assert_eq!(
            client.finished[0].complete,
            fault != "record",
            "{fault}: {:?}",
            client.finished
        );
    }
    // The input ends while the bench is still connected (and, for `eof`, while the run goes):
    // not the control side's close (J73). A record that cannot be written ends the bench session
    // itself; once its end is observed, the end of the input finds nothing held (0), whichever
    // came first being an event, not a race (FU3-ENG F1, as `debug_faults` and `manual` do).
    let code = if fault == "record" {
        client.until_closed();
        Some(0)
    } else {
        LOST_WHILE_HELD
    };
    let ended = client.child.finish();
    drop(locked);
    assert_eq!(
        ended.exit_code,
        code,
        "{fault}: {}",
        String::from_utf8_lossy(&ended.stderr)
    );
    let pack_lines = fs::read_to_string(pack_log).unwrap();
    match fault {
        "deadline" | "adapter_exit" => assert!(
            pack_lines
                .lines()
                .any(|l| l.contains("inner") && l.contains("outcome_unknown")),
            "{pack_lines}"
        ),
        "record" => assert!(
            pack_lines.lines().any(|l| l.contains("annotation")
                && l.contains("not_sent")
                && l.contains("record_failed")),
            "{pack_lines}"
        ),
        _ => {}
    }
    let journal = fs::read_to_string(device_log).unwrap();
    let calls:Vec<_>=journal.lines().filter_map(|l|{
        let msg=Message::parse(l.as_bytes()).ok()?;
        if !matches!(&msg.kind,MessageKind::Request{method,..} if method==device::Method::DeviceInvoke.as_str()){return None;}
        Some(device::Invoke::decode(msg.field("params").unwrap()).unwrap().value.verb)
    }).collect();
    assert_eq!(
        calls.iter().filter(|v| v.as_str() == "speed").count(),
        usize::from(fault != "record"),
        "{fault}: {journal}"
    );
    assert!(
        calls.iter().all(|v| v == "speed" || v == "state"),
        "{calls:?}"
    );
    let record = hbs_run_store::read_run(dir).unwrap();
    if fault == "record" {
        assert!(
            !record
                .events
                .iter()
                .any(|e| matches!(e.body, EventBody::CommandValue(_) | EventBody::Tail))
        );
        assert!(
            journal
                .lines()
                .any(|l| super::opening::method_of(l) == Some(device::Method::DeviceSafe))
        );
    } else {
        assert!(record.events.iter().any(|e|matches!(&e.body,EventBody::EndState(end) if end.role.as_str()=="cooler" && end.state==if matches!(fault,"deadline"|"adapter_exit") {hbs_record::EndState::Unknown} else {hbs_record::EndState::Confirmed})),"{fault}: {record:?}");
        assert!(
            !support::record_lines(dir)
                .iter()
                .any(|l| l.contains("passed")),
            "{fault}: {record:?}"
        );
        if fault == "eof" {
            assert!(record.events.iter().any(|e|matches!(&e.body,EventBody::ControlLost(c) if c.reason==hbs_record::ControlLoss::Eof)));
        }
        if fault == "child" {
            assert!(
                support::record_lines(dir)
                    .iter()
                    .any(|l| l.contains("reply_lost")),
                "{record:?}"
            );
        }
    }
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    assert!(store.device_locks().unwrap().is_empty() && store.survivors().unwrap().is_empty());
}
macro_rules! at_callback {
    ($name:ident,$fault:literal) => {
        #[test]
        fn $name() {
            if !support::supervised(concat!(
                "bench_run::interactive::callback_faults::",
                stringify!($name)
            )) {
                exercise($fault);
            }
        }
    };
}
at_callback!(callback_device_deadline_returns_unknown_once, "deadline");
at_callback!(
    pack_exit_while_the_callback_is_on_the_device_safes_the_recorded_run,
    "child"
);
at_callback!(
    control_eof_with_a_pending_callback_runs_the_saved_plan,
    "eof"
);
at_callback!(
    an_unwritable_host_record_refuses_the_annotation_before_pack_success,
    "record"
);
at_callback!(
    a_callback_after_the_parent_result_cannot_issue_a_second_read,
    "late"
);

at_callback!(
    adapter_exit_during_a_callback_reports_unknown_and_leaves_the_channel_unconfirmed,
    "adapter_exit"
);
at_callback!(
    a_refused_callback_read_returns_the_adapter_reason_without_replaying,
    "device_declined"
);
