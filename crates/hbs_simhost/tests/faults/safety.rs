//! Safety order, confirmation, delayed messages and cancellation through the process boundary.

use super::*;
use crate::support::sessions::{Live, blocks, ecu_a, session};
use crate::support::{Input, call, opening};
use hbs_wire::{
    Known,
    device::{
        Body, Cancel, Close, Credit, DeviceOpened, Empty, Invoked, Safe, SafeDone, SafeReasonKind,
        SimAdvance, SimAdvanced, Subscribe, Subscribed,
    },
};

fn safe(device: &str) -> Safe {
    Safe {
        device: device.into(),
        deadline_ms: 5000,
    }
}

fn ask<T: Body>(live: &mut Live, method: Method, body: &T) -> hbs_rpc::Message {
    let id = live.send_body(method, body);
    live.answer(&id)
}

#[test]
fn delayed_plans_keep_original_reply_order_and_eof_orders_all_open_devices() {
    if supervised(
        "faults::safety::delayed_plans_keep_original_reply_order_and_eof_orders_all_open_devices",
    ) {
        return;
    }
    let case = case_folder();
    let copy = placed(
        &case,
        "layout",
        fault_program(),
        Some(
            "schema = 1\n[[fault]]\nrole = \"main\"\nmember = \"on\"\noccurrence = 1\nkind = \"reject\"\ndetail = \"on refused\"\n",
        ),
    );
    let mut live = Live::on_program(&case, &ecu_a(), &copy);
    for role in ["main", "ign", "uart", "probe", "bus"] {
        let _: DeviceOpened = result(&ask(&mut live, Method::DeviceOpen, &opening(role)));
    }
    let mut main = plan("d1", 1, &["on", "off"]);
    main.plan[0].delay_ms = u64::MAX;
    main.plan[0].grace_ms = u64::MAX;
    main.plan[1].delay_ms = 10;
    let mut ign = plan("d2", 1, &["close", "open"]);
    ign.plan[0].delay_ms = 10;
    ign.plan[1].delay_ms = 0;
    for plan in [&main, &ign, &plan("d4", 1, &[])] {
        let _: SafePlanStored = result(&ask(&mut live, Method::DeviceSafePlan, plan));
    }
    let _: Empty = result(&ask(
        &mut live,
        Method::DeviceClose,
        &Close {
            device: "d5".into(),
        },
    ));
    let answer: SafeDone = result(&ask(&mut live, Method::DeviceSafe, &safe("d1")));
    assert_eq!(
        answer
            .channels
            .iter()
            .map(|entry| entry.commanded)
            .collect::<Vec<_>>(),
        [false, true]
    );
    assert_eq!(
        answer.channels[0].reason.as_ref().unwrap().kind,
        Known::Known(SafeReasonKind::DeviceRejected)
    );
    let _: SafeDone = result(&ask(&mut live, Method::DeviceSafe, &safe("d2")));
    let _: SafeDone = result(&ask(&mut live, Method::DeviceSafe, &safe("d1")));
    let read: Invoked = result(&ask(
        &mut live,
        Method::DeviceInvoke,
        &call("d1", "output", &[]),
    ));
    assert_eq!(
        read.values[0].1.value.get(),
        "\"on\"",
        "the smaller delay ran off before on"
    );
    assert_eq!(
        read.values[0].1.t.latest.0, 0,
        "even u64::MAX delays do not advance virtual time"
    );
    let _: SafeDone = result(&ask(&mut live, Method::DeviceSafe, &safe("d1")));
    let end = live.finish();
    assert_eq!(end.code, Some(0));
    let expected = "hbs-sim: eof-safe d3 no plan\nhbs-sim: eof-safe d4 empty plan\nhbs-sim: eof-safe d2 2 open commanded; state: state=open\nhbs-sim: eof-safe d1 2 off commanded; output: output=off\nhbs-sim: eof-safe d2 1 close commanded; state: state=closed\nhbs-sim: eof-safe d1 1 on commanded; output: output=on\nhbs-sim: eof-safe end\n";
    end.stderr.assert_bytes(expected);
    assert_eq!(
        journal_details(&fs::read(hbs_simhost::journal_path(&copy)).unwrap()),
        expected.as_bytes()
    );
}

#[test]
fn no_plan_lines_follow_numeric_open_order_beyond_nine_devices() {
    if supervised("faults::safety::no_plan_lines_follow_numeric_open_order_beyond_nine_devices") {
        return;
    }
    let case = case_folder();
    let roles = (1..=12)
        .map(|index| format!("[role.r{index}]\ntype = \"supply\"\n"))
        .collect::<String>();
    let profile = format!("schema = 1\nname = \"many_roles\"\n{roles}");
    let inputs = vec![crate::support::std_supply(), Input::made("dut", profile)];
    let args = store(&case.join("inputs"), &inputs);
    let mut stdin = Vec::new();
    for index in 1..=12 {
        let line = request_line(Method::DeviceOpen, &opening(&format!("r{index}")));
        let message = hbs_rpc::Message::parse(line.strip_suffix(b"\n").unwrap()).unwrap();
        let MessageKind::Request {
            id: Id::String(id), ..
        } = &message.kind
        else {
            panic!("hand open request has a string id");
        };
        let line = changed(
            message.raw(),
            &format!("\"{id}\""),
            &format!("\"open:{index}\""),
        );
        stdin.extend_from_slice(line.as_bytes());
        stdin.push(b'\n');
    }
    // This checks every diagnostic byte, so use the supervisor's raw pipe capture.
    // RPC stderr is intentionally lossy and twelve lines can arrive before a waiter runs.
    let run = run_bounded(program(), &args, &case, &stdin, PROGRAM);
    let replies = written(&run.stdout);
    assert_eq!(replies.len(), 12);
    for (index, reply) in replies.iter().enumerate() {
        let opened: DeviceOpened = result(reply);
        let index = index + 1;
        assert_eq!(opened.device, format!("d{index}"));
    }
    assert_eq!(run.exit_code, Some(0));
    assert_eq!(
        stderr(&run),
        crate::support::eof_without_plans(&[
            "d1", "d2", "d3", "d4", "d5", "d6", "d7", "d8", "d9", "d10", "d11", "d12"
        ])
    );
}

fn notification<T: Body>(method: Method, body: &T) -> Vec<u8> {
    let all = blocks("sim_streams", session("sim_streams"));
    let template = all
        .iter()
        .find(|block| block.method() == Some(Method::DeviceCredit))
        .unwrap();
    let line = changed(
        template.host.raw(),
        template.host.field("params").unwrap().get(),
        body.encode().unwrap().get(),
    );
    let line = changed(&line, Method::DeviceCredit.as_str(), method.as_str());
    format!("{line}\n").into_bytes()
}

#[test]
fn cancellation_is_normal_lossless_validated_and_never_releases_a_late_answer() {
    if supervised(
        "faults::safety::cancellation_is_normal_lossless_validated_and_never_releases_a_late_answer",
    ) {
        return;
    }
    let case = case_folder();
    let args = store(&case.join("inputs"), &board_a_stage_two());
    let faults = "schema = 1\n[[fault]]\nrole = \"main\"\nmember = \"on\"\noccurrence = 1\nkind = \"late_reply\"\n";
    let copy = placed(&case, "layout", fault_program(), Some(faults));
    let mut stdin = first_of_a_pass(6).0;
    stdin.extend(notification(
        Method::DeviceCancel,
        &Cancel {
            call: "unknown-call".into(),
        },
    ));
    stdin.extend(notification(Method::DeviceCancel, &Empty {}));
    let run = run_bounded(&copy, &args, &case, &stdin, PROGRAM);
    assert_eq!(run.exit_code, Some(0));
    assert_eq!(
        masked_lines(&run.stdout),
        first_of_a_pass(5).1,
        "no notification releases the held answer"
    );
    assert_eq!(stderr(&run).lines().count(), 3);
    assert!(stderr(&run).starts_with("hbs-sim: a device.cancel is not taken:"));
    assert!(stderr(&run).ends_with(
        "hbs-sim: eof-safe d1 1 off commanded; output: output=off\nhbs-sim: eof-safe end\n"
    ));
}

#[test]
fn faulted_stream_messages_cost_credit_only_when_sent_and_waiting_ends_safely() {
    if supervised(
        "faults::safety::faulted_stream_messages_cost_credit_only_when_sent_and_waiting_ends_safely",
    ) {
        return;
    }
    let case = case_folder();
    for (index, kind, credit, release) in [
        (0, "no_reply", 1, false),
        (1, "late_reply", 0, true),
        (2, "late_reply", 0, false),
    ] {
        let folder = case.join(format!("case-{index}"));
        fs::create_dir(&folder).unwrap();
        let faults = format!(
            "schema = 1\n[[fault]]\nrole = \"main\"\nmember = \"on\"\noccurrence = 1\nkind = \"{kind}\"\n"
        );
        let copy = placed(&folder, "layout", fault_program(), Some(&faults));
        let mut inputs = board_a_stage_two();
        let text = String::from_utf8(inputs[0].bytes.clone()).unwrap();
        let text = changed(
            &text,
            "[twin.verb.on]\nset = { output = \"on\" }",
            "[twin.verb.on]\nset = { output = \"on\" }\nemit = { trip = { cause = \"ocp\" } }",
        );
        inputs[0] = Input::made("type", text);
        let mut live = Live::on_program(&folder, &inputs, &copy);
        let _: DeviceOpened = result(&ask(&mut live, Method::DeviceOpen, &opening("main")));
        let _: SafePlanStored = result(&ask(
            &mut live,
            Method::DeviceSafePlan,
            &plan("d1", 1, &["off"]),
        ));
        let subscription = Subscribe {
            device: "d1".into(),
            endpoint: "twin".into(),
            channel: Some("1".into()),
            stream: "trip".into(),
            credit,
        };
        let _: Subscribed = result(&ask(&mut live, Method::DeviceSubscribe, &subscription));
        let late = live.send_body(Method::DeviceInvoke, &call("d1", "on", &[]));
        let next = live.send_body(Method::SimAdvance, &SimAdvance { to_ns: 0 });
        if kind == "no_reply" {
            let _: SimAdvanced = result(&live.answer(&next));
            let again = live.send_body(Method::DeviceInvoke, &call("d1", "on", &[]));
            let message = live.message();
            let event = hbs_wire::device::Event::decode(message.field("params").unwrap())
                .unwrap()
                .value;
            assert_eq!(
                event.seq, 2,
                "the discarded message used a sequence but no credit"
            );
            let _: Invoked = result(&live.answer(&again));
        } else if release {
            live.notify_body(Method::DeviceCancel, &Cancel { call: "c1".into() });
            live.notify_body(
                Method::DeviceCredit,
                &Credit {
                    subscription: "u1".into(),
                    credit: 1,
                },
            );
            let _ = live.message();
            let _: Invoked = result(&live.answer(&late));
            let _: SimAdvanced = result(&live.answer(&next));
        }
        let end = live.finish();
        assert_eq!(end.code, Some(0), "{}", end.stderr);
        let expected =
            "hbs-sim: eof-safe d1 1 off commanded; output: output=off\nhbs-sim: eof-safe end\n";
        end.stderr.assert_bytes(expected);
        assert!(
            fs::read(hbs_simhost::journal_path(&copy))
                .unwrap()
                .ends_with(expected.as_bytes())
        );
    }
}
