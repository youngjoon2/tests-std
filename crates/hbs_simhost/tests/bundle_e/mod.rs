//! Bundle E (`hbs_wire.md`, "P3-C2") on a type that declares none of it, `supply@1`: every request
//! of a session is refused with the contract's error, a safe plan with a session entry is refused
//! whole, and a call with a secret's marker or a folder for artifacts is not carried out. No
//! refusal changes the world or the stored plan. What the host runs is in `sessions`.

mod sessions;

use hbs_rpc::RawValue;
use hbs_schema::Name;
use hbs_wire::Known;
use hbs_wire::device::{
    Body, DeviceOpened, ErrorKind, Invoked, Method, Outcome, Safe, SafeChannel, SafeDone, SafePlan,
    SafePlanStored,
};
use hbs_wire::session::{
    ArgSlot, SecretMarker, SessionRead, SessionStart, SessionStop, SessionUpdate,
};

use crate::support::{
    DEADLINE_MS, Simulator, assert_error, assert_rejected, board_a, call, case_folder, opening,
    plan, result, supervised,
};

const SESSIONS: [Method; 4] = [
    Method::DeviceSessionStart,
    Method::DeviceSessionUpdate,
    Method::DeviceSessionRead,
    Method::DeviceSessionStop,
];

/// The request `method` of a session of `device`, on its endpoint and channel.
fn request(method: Method, device: &str) -> Box<RawValue> {
    let (device, call, session_id) = (device.to_owned(), "c1".to_owned(), "r1".to_owned());
    let deadline_ms = DEADLINE_MS;
    let body = match method {
        Method::DeviceSessionStart => SessionStart {
            device,
            endpoint: "twin".to_owned(),
            call,
            session: "periodic".to_owned(),
            session_id,
            channel: Some("1".to_owned()),
            args: Vec::new(),
            deadline_ms,
            artifact_dir: None,
        }
        .encode(),
        Method::DeviceSessionUpdate => SessionUpdate {
            device,
            call,
            session_id,
            args: Vec::new(),
            deadline_ms,
        }
        .encode(),
        Method::DeviceSessionRead => SessionRead {
            device,
            call,
            session_id,
            deadline_ms,
        }
        .encode(),
        Method::DeviceSessionStop => SessionStop {
            device,
            call,
            session_id,
            deadline_ms,
        }
        .encode(),
        other => panic!("not a request of a session: {other:?}"),
    };
    body.unwrap()
}

/// The word the twin gives for its output.
fn output(simulator: &mut Simulator) -> String {
    let invoked: Invoked =
        result(&simulator.send(Method::DeviceInvoke, &call("d1", "output", &[])));
    assert_eq!(invoked.outcome, Known::Known(Outcome::Done));
    invoked.values[0].1.value.get().to_owned()
}

fn verb(simulator: &mut Simulator, verb: &str, args: &[(&str, &str, Option<&str>)]) {
    let invoked: Invoked = result(&simulator.send(Method::DeviceInvoke, &call("d1", verb, args)));
    assert_eq!(invoked.outcome, Known::Known(Outcome::Done), "{verb}");
}

/// A start is `unsupported` (the type declares no session), an update, a read and a stop of a session
/// it does not know are `rejected`, and so is each on a device that is not open and each whose
/// params do not read. The adapter's event is no request. Catches a start answered `done`, a stop
/// of nothing answered `stopped`, and a request left without an answer.
#[test]
fn every_request_of_a_session_is_refused() {
    if supervised("bundle_e::every_request_of_a_session_is_refused") {
        return;
    }
    let case = case_folder();
    let mut simulator = Simulator::on(&case, &board_a());
    for method in SESSIONS {
        let reply = simulator.request(method.as_str(), Some(&request(method, "d1")));
        assert_rejected(&reply, "before the device is open");
    }
    let _: DeviceOpened = result(&simulator.send(Method::DeviceOpen, &opening("main")));
    for method in SESSIONS {
        let reply = simulator.request(method.as_str(), Some(&request(method, "d1")));
        let kind = if method == Method::DeviceSessionStart {
            ErrorKind::Unsupported
        } else {
            ErrorKind::Rejected
        };
        assert_error(&reply, kind, method.as_str());
        let empty = RawValue::from_string("{}".to_owned()).unwrap();
        for params in [None, Some(&*empty)] {
            let reply = simulator.request(method.as_str(), params);
            assert_rejected(&reply, method.as_str());
        }
    }
    let reply = simulator.request(Method::DeviceSessionEvent.as_str(), None);
    assert_error(&reply, ErrorKind::Unsupported, "the event is no request");
    assert_eq!(simulator.finish().code, Some(0));
}

/// A plan with an entry of a session the type does not declare is refused whole, wherever the
/// entry stands and also when its
/// target is the name of a verb, and the plan stored before stays: `device.safe` carries out that
/// plan, answers for its one channel and for no session. Catches a session entry taken for a verb
/// entry (here it would switch the output on), one left out of a plan that is then stored, and a
/// refused plan that takes the revision or the old plan's place.
#[test]
fn a_safe_plan_that_stops_a_session_is_refused_and_the_stored_plan_stays() {
    if supervised("bundle_e::a_safe_plan_that_stops_a_session_is_refused_and_the_stored_plan_stays")
    {
        return;
    }
    let case = case_folder();
    let mut simulator = Simulator::on(&case, &board_a());
    let _: DeviceOpened = result(&simulator.send(Method::DeviceOpen, &opening("main")));
    let stored: SafePlanStored =
        result(&simulator.send(Method::DeviceSafePlan, &plan("d1", 1, &["off"])));
    assert_eq!(stored.stored, 1);
    let sessions = |targets: &[&str], of_session: usize| -> SafePlan {
        let mut plan = plan("d1", 2, targets);
        plan.plan[of_session].session_id = Some("r1".to_owned());
        plan
    };
    for refused in [
        sessions(&["on"], 0),
        sessions(&["periodic"], 0),
        sessions(&["periodic", "off"], 0),
        sessions(&["on", "off"], 0),
        sessions(&["off", "on"], 1),
    ] {
        let reply = simulator.send(Method::DeviceSafePlan, &refused);
        assert_rejected(&reply, &format!("{refused:?}"));
    }
    verb(
        &mut simulator,
        "set",
        &[("voltage", "12", Some("V")), ("limit", "2", Some("A"))],
    );
    verb(&mut simulator, "on", &[]);
    assert_eq!(output(&mut simulator), "\"on\"");
    let done: SafeDone = result(&simulator.send(
        Method::DeviceSafe,
        &Safe {
            device: "d1".to_owned(),
            deadline_ms: DEADLINE_MS,
        },
    ));
    assert_eq!(
        done,
        SafeDone {
            channels: vec![SafeChannel {
                endpoint: "twin".to_owned(),
                channel: "1".to_owned(),
                commanded: true,
                reason: None,
            }],
            sessions: None,
        }
    );
    assert_eq!(output(&mut simulator), "\"off\"");
    // No refusal took revision 2.
    let stored: SafePlanStored =
        result(&simulator.send(Method::DeviceSafePlan, &plan("d1", 2, &["off"])));
    assert_eq!(stored.stored, 2);
    assert_eq!(simulator.finish().code, Some(0));
}

/// A call with a folder for artifacts, or with a secret's marker in place of an argument, is
/// refused and nothing is done. Catches the folder ignored (the call would seem to have made no
/// artifact) and the marker dropped or taken for a value.
#[test]
fn a_call_with_a_folder_or_a_marker_is_refused_and_nothing_is_done() {
    if supervised("bundle_e::a_call_with_a_folder_or_a_marker_is_refused_and_nothing_is_done") {
        return;
    }
    let case = case_folder();
    let mut simulator = Simulator::on(&case, &board_a());
    let _: DeviceOpened = result(&simulator.send(Method::DeviceOpen, &opening("main")));
    let set = [("voltage", "12", Some("V")), ("limit", "2", Some("A"))];
    verb(&mut simulator, "set", &set);
    let mut folder = call("d1", "on", &[]);
    folder.artifact_dir = Some(r"C:\EXAMPLE\c1".to_owned());
    let mut marker = call("d1", "set", &set);
    marker.args[0].1 = ArgSlot::Marker(SecretMarker::Stored(Name::new("diag_key").unwrap()));
    let mut sensitive = call("d1", "on", &[]);
    sensitive.args.push((
        "key".to_owned(),
        ArgSlot::Marker(SecretMarker::Sensitive {
            role: Name::new("bus").unwrap(),
            reading: Name::new("seed").unwrap(),
        }),
    ));
    for refused in [folder, marker, sensitive] {
        let reply = simulator.send(Method::DeviceInvoke, &refused);
        assert_rejected(&reply, &format!("{refused:?}"));
    }
    assert_eq!(output(&mut simulator), "\"off\"");
    assert_eq!(simulator.finish().code, Some(0));
}
