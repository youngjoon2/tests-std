//! The order of the safing of a run that stops while the simulator runs (`hbs_cli.md` 20.7, the
//! row "6.1절의 안전화", 20.19 item 11, 20.15 item 15; S2-C decisions 51, F2): the opened roles
//! the profile's `safe_order` names come first, in its order, then the other opened roles in the
//! order they were opened, the order of the safe plan the engine stored (`hbs_engine.md` 16.12).
//! The run is `s1_boot` through `run`, against the replay peer, stopped as `lost` stops it: a
//! message of an empty subscription under `rpc:16` loses the port, the fault line cannot be
//! stored, and the abort path awaits the outstanding answer and then safes. The run opens
//! `main`, `ign` and `uart` in that order (`d1`, `d2`, `d3`); the peer's journal shows the
//! `device.safe` requests in the order the host sent them.
//!
//! - The profile as the example project writes it, `safe_order = ["ign", "main"]`: `ign`,
//!   `main`, `uart` (not the open order).
//! - The same profile declaring `safe_order = ["uart", "main"]`: `uart`, `main`, then `ign`, the
//!   opened role the order leaves out (a warning of the plan, `safe-order-incomplete`).
//!
//! Each `device.safe` gets the reply of its own device, and every channel is confirmed: no line
//! of an unknown end state. The slips these catch: the safing in open order (an empty order or
//! none given to the abort path, as `the_safing_of_an_aborted_run_follows_the_stored_safe_plan`
//! alone could not see), in reverse open order, in an order written in the host instead of the
//! profile's, a role the order names safed twice, and a role it leaves out not safed.

use std::fs;
use std::path::Path;

use hbs_cli::{CliError, HostLimits};
use hbs_rpc::{Message, MessageKind};
use hbs_run_store::StoreError;
use hbs_wire::WireError;
use hbs_wire::device::{Body, DeviceOpen, DeviceOpened, Method, Safe};

use super::lost::{Lost, UNDER, line_with, lost_edited, renumbered, until_the_message};
use super::{S1_BOOT, journal, sent};
use crate::support::supervised;

/// The line of the example project's `ecu_a.dut.toml` that declares its safe order.
const DECLARED: &str = "safe_order = [\"ign\", \"main\"]";

/// The requests of `method` among `lines` (each a request or a reply line, prefix removed).
fn requests(lines: &[String], method: Method) -> Vec<Message> {
    lines
        .iter()
        .map(|line| Message::parse(line.as_bytes()).unwrap())
        .filter(|message| {
            matches!(&message.kind, MessageKind::Request { method: name, .. }
                if Method::parse(name) == Some(method))
        })
        .collect()
}

/// The params of `message` as `T`.
fn params<T: Body>(message: &Message) -> T {
    T::decode(message.field("params").unwrap()).unwrap().value
}

/// The device the session's reply gives each role it opens, from the reference transcript: the
/// role of each `device.open` request and the device of the reply under it.
fn devices() -> Vec<(String, String)> {
    let lines: Vec<&str> = S1_BOOT.lines().collect();
    lines
        .windows(2)
        .filter_map(|pair| {
            let request = Message::parse(pair[0].strip_prefix("> ")?.as_bytes()).ok()?;
            let MessageKind::Request { method, .. } = &request.kind else {
                return None;
            };
            if Method::parse(method) != Some(Method::DeviceOpen) {
                return None;
            }
            let reply = Message::parse(pair[1].strip_prefix("< ")?.as_bytes()).unwrap();
            let opened = DeviceOpened::decode(reply.field("result").unwrap())
                .unwrap()
                .value
                .device;
            Some((params::<DeviceOpen>(&request).instance, opened))
        })
        .collect()
}

/// The role the session opened as `device`.
fn role_of(device: &str) -> String {
    let opened = devices();
    let Some((role, _)) = opened.iter().find(|(_, given)| given == device) else {
        panic!("{device} is no device the session opened: {opened:?}");
    };
    role.clone()
}

/// The request id of the reference session's `device.safe` of `role` (the engine's end safing,
/// which answers each device with its own channel).
fn safe_of(role: &str) -> u32 {
    let (_, device) = devices()
        .into_iter()
        .find(|(opened, _)| opened == role)
        .unwrap();
    let all: Vec<String> = sent(S1_BOOT);
    let found: Vec<u32> = requests(&all, Method::DeviceSafe)
        .iter()
        .filter(|request| params::<Safe>(request).device == device)
        .map(|request| {
            let id = request.field("id").unwrap().get();
            id.trim_matches('"')
                .strip_prefix("rpc:")
                .unwrap()
                .parse()
                .unwrap()
        })
        .collect();
    let [id] = found.as_slice() else {
        panic!("{role}: {found:?}");
    };
    *id
}

/// `s1_boot` stopped on the abort path with the profile changed by `edit`, the outstanding
/// answer coming at once and the `device.safe` requests answered in the order `safing`, then
/// `device.close` of `d1`, `d2`, `d3` and `shutdown`. The run stopped on the store error of the
/// fault line, every channel was confirmed, and the roles the journal's `device.safe` requests
/// name are returned in the order they were sent, with the roles of the opens.
fn safed(edit: &dyn Fn(&Path), safing: &[&str]) -> (Vec<String>, Vec<String>) {
    let mut script = until_the_message() + &line_with("< ", UNDER);
    let mut next = 17;
    for role in safing {
        let id = safe_of(role);
        script += &renumbered("> ", id, next);
        script += &renumbered("< ", id, next);
        next += 1;
    }
    for id in 33..=36 {
        script += &renumbered("> ", id, next);
        script += &renumbered("< ", id, next);
        next += 1;
    }
    let ran: Lost = lost_edited(&script, &HostLimits::PRODUCT, edit);
    let Err(CliError::Store(StoreError::Line {
        error: WireError::Unencodable { .. },
        ..
    })) = &ran.result
    else {
        panic!("{:?}\n{:?}", ran.result, ran.said);
    };
    // The lost port, the store error and the line that the record is incomplete, after the
    // user place: no end state unknown, and no reply of another device's channel.
    assert_eq!(ran.said.len(), 4, "{:?}", ran.said);
    let journal = journal(&ran.install);
    let opened = requests(&journal, Method::DeviceOpen)
        .iter()
        .map(|request| params::<DeviceOpen>(request).instance)
        .collect();
    let safed = requests(&journal, Method::DeviceSafe)
        .iter()
        .map(|request| role_of(&params::<Safe>(request).device))
        .collect();
    // Nothing after `shutdown`: the requests of the script, each once.
    assert_eq!(
        requests(&journal, Method::Shutdown).len(),
        1,
        "{journal:#?}"
    );
    assert_eq!(journal.len(), sent(&script).len(), "{journal:#?}");
    (opened, safed)
}

#[test]
fn the_safing_of_a_stopped_run_takes_the_roles_of_the_profile_s_safe_order_first() {
    if supervised(
        "streams::safe_order::the_safing_of_a_stopped_run_takes_the_roles_of_the_profile_s_safe_order_first",
    ) {
        return;
    }
    let (opened, safed) = safed(
        &|project| {
            let text = fs::read_to_string(project.join("duts").join("ecu_a.dut.toml")).unwrap();
            assert_eq!(text.matches(DECLARED).count(), 1, "{text}");
        },
        &["ign", "main", "uart"],
    );
    assert_eq!(opened, ["main", "ign", "uart"]);
    assert_eq!(safed, ["ign", "main", "uart"]);
}

#[test]
fn the_safing_of_a_stopped_run_follows_the_order_the_profile_declares() {
    if supervised(
        "streams::safe_order::the_safing_of_a_stopped_run_follows_the_order_the_profile_declares",
    ) {
        return;
    }
    let (opened, safed) = safed(
        &|project| {
            let file = project.join("duts").join("ecu_a.dut.toml");
            let text = fs::read_to_string(&file).unwrap();
            assert_eq!(text.matches(DECLARED).count(), 1, "{text}");
            let declared = text.replace(DECLARED, "safe_order = [\"uart\", \"main\"]");
            fs::write(&file, declared).unwrap();
        },
        &["uart", "main", "ign"],
    );
    assert_eq!(opened, ["main", "ign", "uart"]);
    assert_eq!(safed, ["uart", "main", "ign"]);
}

/// N4: the replay reports uart on main's device. The selected profile names ign and main,
/// but this mixed connection also requires uart. Only the opens and graceful closes are sent.
#[test]
fn partial_safe_order_is_a_recorded_preflight_refusal_before_the_first_plan() {
    if supervised(
        "streams::safe_order::partial_safe_order_is_a_recorded_preflight_refusal_before_the_first_plan",
    ) {
        return;
    }
    let mut script = String::from("hbs-transcript 1 bundle B\n");
    for id in 1..=4 {
        script += &renumbered("> ", id, id);
        script += &renumbered("< ", id, id).replace("\"d3\"", "\"d1\"");
    }
    for (from, to) in (33..=36).zip(5..=8) {
        script += &renumbered("> ", from, to).replace("\"d3\"", "\"d1\"");
        script += &renumbered("< ", from, to);
    }
    let ran = super::run_reference(
        &super::S1_BOOT_RUN,
        crate::support::Simulator::Peer(&script),
        &|_| {},
    );
    assert_eq!(ran.code, Some(2), "{:?}", ran.stderr);
    // FX-ENG1's request 2: the record keeps the engine's English text; the console adds what to
    // do in its language.
    let subject = "role uart of device d1 on connection simulator is not in safe_order, which names other roles of that connection";
    assert!(
        ran.stderr.contains(&format!(
            "hbs: [사전 점검] safe_order_incomplete: {subject} · 이 실행이 여는 역할을 모두 safe_order에 적는다. 한 장비의 역할은 붙여 적는다"
        )),
        "{:?}",
        ran.stderr
    );
    let record = hbs_run_store::read_run(&ran.folder).unwrap();
    let bodies: Vec<_> = record.events.iter().map(|e| &e.body).collect();
    use hbs_record::{EventBody, PreflightRefusal, RefusalStage};
    let [
        EventBody::Header(_),
        EventBody::Refused(refused),
        EventBody::Tail,
    ] = bodies.as_slice()
    else {
        panic!("unexpected record {bodies:?}");
    };
    assert_eq!(refused.stage, RefusalStage::Preflight);
    assert!(refused.diagnostics.is_empty());
    assert_eq!(
        refused.preflight,
        [PreflightRefusal {
            kind: "safe_order_incomplete".into(),
            subject: subject.into(),
            place: None,
        }]
    );
    assert_eq!(journal(&ran.install), sent(&script));
}
