//! The answer to each method and every refusal of `hbs_sim.md` sections 21 and 22, over one
//! session each, with requests built as typed `hbs_wire` bodies. A refusal is asserted by its
//! kind, its code and message, and whether it has a `detail` (section 26); after the
//! refusals, a request that succeeds shows that they changed nothing (section 22: no change of
//! the world, the time, the open devices, the stored plans or the next device number).

use hbs_bench::decode_sim_model;
use hbs_bench::fixtures::{TEXT_DUT_BOARD_A, digest_dut_board_a};
use hbs_catalog::decode_type;
use hbs_catalog::fixtures::{TEXT_SUPPLY_V1, std_supply_v1};
use hbs_files::parse_toml;
use hbs_rpc::{MAX_LINE_BYTES, Message, RawValue};
use hbs_schema::{ClockName, Nanos, Origin, TimeInterval, UnitTable};
use hbs_testkit::run_bounded;
use hbs_wire::device::{
    Body, Close, DeviceOpen, DeviceOpened, Empty, Endpoint, ErrorKind, Initialize, Initialized,
    Invoked, Method, OpenMode, Outcome, PeerInfo, Safe, SafeChannel, SafeDone, SafePlanStored,
    SimAdvance, SimAdvanced, ratings_to_wire,
};
use hbs_wire::session::ArgSlot;
use hbs_wire::{Known, PROTOCOL};

use crate::support::{
    DEADLINE_MS, Input, PROGRAM, SIM_REPLY, Simulator, assert_error, assert_rejected, board_a,
    board_a_stage_two, call, case_folder, changed, error, exchanges, manifest, masked_lines,
    opening, plan, program, raw_json, reply_lines, request_lines, result, store, supervised,
    supply, transcript,
};

/// `body` with one more member this version does not know.
fn with_unknown_member(body: &impl Body) -> Box<RawValue> {
    let text = body.encode().unwrap();
    let text = text.get();
    assert!(text.starts_with('{') && text.len() > 2, "{text}");
    RawValue::from_string(format!("{{\"extra\":1,{}", &text[1..])).unwrap()
}

fn raw(text: &str) -> Box<RawValue> {
    RawValue::from_string(text.to_owned()).unwrap()
}

/// Sends `params` (or no params) with `method`.
fn send_raw(simulator: &mut Simulator, method: Method, params: Option<&RawValue>) -> Message {
    simulator.request(method.as_str(), params)
}

fn safe(device: &str) -> Safe {
    Safe {
        device: device.to_owned(),
        deadline_ms: DEADLINE_MS,
    }
}

fn close(device: &str) -> Close {
    Close {
        device: device.to_owned(),
    }
}

fn advance(to_ns: u64) -> SimAdvance {
    SimAdvance { to_ns }
}

fn host(protocol: u32, manifest: &str) -> Initialize {
    Initialize {
        protocol,
        host: PeerInfo {
            name: "hbs".to_owned(),
            version: "*".to_owned(),
        },
        manifest_sha256: manifest.to_owned(),
    }
}

/// The values of a reading answer: field name, value text and unit, origin, time.
fn reading(reply: &Message) -> Vec<(String, String, Option<String>, Origin, TimeInterval)> {
    let invoked: Invoked = result(reply);
    assert_eq!(
        invoked.outcome,
        Known::Known(Outcome::Done),
        "{}",
        reply.raw()
    );
    invoked
        .values
        .into_iter()
        .map(|(name, value)| {
            assert_eq!(value.clock, Known::Known(ClockName::Virtual));
            let Known::Known(origin) = value.origin else {
                panic!("an origin this version knows: {}", reply.raw());
            };
            (
                name,
                value.value.get().to_owned(),
                value.unit,
                origin,
                value.t,
            )
        })
        .collect()
}

/// `[t, t]`.
fn at(t: u64) -> TimeInterval {
    TimeInterval {
        earliest: Some(Nanos(t)),
        latest: Nanos(t),
    }
}

/// A verb's answer: `done` with no value.
fn assert_done(reply: &Message, case: &str) {
    let invoked: Invoked = result(reply);
    assert_eq!(invoked.outcome, Known::Known(Outcome::Done), "{case}");
    assert!(invoked.values.is_empty(), "{case}: {}", reply.raw());
}

/// The quoted JSON text of a value.
fn quoted(text: &str) -> String {
    format!("\"{text}\"")
}

/// `initialize` takes only protocol 1 and the session's type set, `device.open` only the values
/// of a simulation session, and their refusals change nothing: the first open after them is
/// `d1`. The session is on the stage-2 `supply@1` (the inputs of the re-issued sessions), so the
/// open answer carries what its twin declares (21.2): its groups and its ratings written by
/// `ratings_to_wire`, and channel `1`. The slips: a refusal that takes a device number, an
/// endpoint without the twin's groups or ratings, or with another channel.
#[test]
fn initialize_and_open_take_only_the_stage_1_session_and_refusals_change_nothing() {
    if supervised(
        "session::initialize_and_open_take_only_the_stage_1_session_and_refusals_change_nothing",
    ) {
        return;
    }
    let case = case_folder();
    let mut simulator = Simulator::on(&case, &board_a_stage_two());
    let manifest = manifest();
    let reply = simulator.send(Method::Initialize, &host(PROTOCOL + 1, &manifest));
    assert_rejected(&reply, "another protocol");
    let reply = simulator.send(Method::Initialize, &host(PROTOCOL, &"0".repeat(64)));
    assert_rejected(&reply, "another registry digest");
    let reply = simulator.send(Method::Initialize, &host(PROTOCOL, &manifest));
    let initialized: Initialized = result(&reply);
    assert_eq!(initialized.protocol, PROTOCOL);
    assert_eq!(initialized.adapter.name, "hbs-sim");
    assert_eq!(initialized.adapter.version, env!("CARGO_PKG_VERSION"));
    assert_eq!(initialized.manifest_sha256, manifest);
    // `initialize` changes nothing, so it may come again.
    let reply = simulator.send(Method::Initialize, &host(PROTOCOL, &manifest));
    let _: Initialized = result(&reply);

    let changed = |change: fn(&mut DeviceOpen)| {
        let mut open = opening("main");
        change(&mut open);
        open
    };
    let refused: Vec<(&str, Option<Box<RawValue>>)> = vec![
        ("no params", None),
        ("empty params", Some(raw("{}"))),
        ("params that are an array", Some(raw("[]"))),
        (
            "a member this version does not know",
            Some(with_unknown_member(&opening("main"))),
        ),
        (
            "a mode this version does not know",
            Some(
                changed(|open| open.mode = Known::Unrecognized("standby".to_owned()))
                    .encode()
                    .unwrap(),
            ),
        ),
        (
            "mode safe_only",
            Some(
                changed(|open| open.mode = Known::Known(OpenMode::SafeOnly))
                    .encode()
                    .unwrap(),
            ),
        ),
        (
            "another driver",
            Some(
                changed(|open| open.driver = "std".to_owned())
                    .encode()
                    .unwrap(),
            ),
        ),
        (
            "another address",
            Some(
                changed(|open| open.address = "sim:aux".to_owned())
                    .encode()
                    .unwrap(),
            ),
        ),
        (
            "settings",
            Some(
                changed(|open| open.settings = raw_json("{\"x\":1}"))
                    .encode()
                    .unwrap(),
            ),
        ),
        (
            "a unit",
            Some(
                changed(|open| open.unit = Some("1".to_owned()))
                    .encode()
                    .unwrap(),
            ),
        ),
        (
            "a target",
            Some(
                changed(|open| open.target = Some(raw_json("{}")))
                    .encode()
                    .unwrap(),
            ),
        ),
        (
            "a role the profile does not have",
            Some(opening("aux").encode().unwrap()),
        ),
    ];
    for (name, params) in &refused {
        let reply = send_raw(&mut simulator, Method::DeviceOpen, params.as_deref());
        assert_rejected(&reply, name);
    }
    // White space inside the empty settings object is the empty object.
    let reply = simulator.send(
        Method::DeviceOpen,
        &changed(|open| open.settings = raw_json("{ }")),
    );
    let opened: DeviceOpened = result(&reply);
    // No refusal took a device number: the first open is `d1`.
    assert_eq!(
        opened,
        DeviceOpened {
            received: None,
            control_lines: None,
            device: "d1".to_owned(),
            identity: None,
            endpoints: vec![Endpoint {
                id: "twin".to_owned(),
                type_id: "supply@1".to_owned(),
                groups: vec![
                    "protection".to_owned(),
                    "watchdog".to_owned(),
                    "remote_sense".to_owned(),
                ],
                channels: vec!["1".to_owned()],
                // The hand-made type's `max` 30 V and 5 A, as `ratings_to_wire` writes them.
                ratings: ratings_to_wire(&std_supply_v1().twin.unwrap().rating).unwrap(),
            }],
            sent: Vec::new(),
        }
    );
    let reply = simulator.send(Method::DeviceOpen, &opening("main"));
    assert_rejected(&reply, "a role opened before");
    let finished = simulator.finish();
    assert_eq!(finished.code, Some(0));
}

#[test]
fn invoke_refuses_what_its_member_does_not_declare_and_refusals_change_nothing() {
    if supervised(
        "session::invoke_refuses_what_its_member_does_not_declare_and_refusals_change_nothing",
    ) {
        return;
    }
    let case = case_folder();
    let mut simulator = Simulator::on(&case, &board_a());
    let opened: DeviceOpened = result(&simulator.send(Method::DeviceOpen, &opening("main")));
    assert_eq!(opened.device, "d1");
    let set = |voltage: (&'static str, Option<&'static str>)| {
        vec![("voltage", voltage.0, voltage.1), ("limit", "2", Some("A"))]
    };
    let mut no_channel = call("d1", "output", &[]);
    no_channel.channel = None;
    let mut other_channel = call("d1", "output", &[]);
    other_channel.channel = Some("2".to_owned());
    let mut other_endpoint = call("d1", "output", &[]);
    other_endpoint.endpoint = "board".to_owned();
    let refused = [
        ("a device not open", call("d9", "output", &[])),
        ("another endpoint", other_endpoint),
        ("no channel", no_channel),
        ("another channel", other_channel),
        ("a member that is not a name", call("d1", "1x", &[])),
        (
            "an argument that is not a parameter",
            call(
                "d1",
                "set",
                &[
                    ("voltage", "12", Some("V")),
                    ("limit", "2", Some("A")),
                    ("ramp", "1", Some("s")),
                ],
            ),
        ),
        (
            "a unit of another dimension",
            call("d1", "set", &set(("12", Some("A")))),
        ),
        (
            "a quantity without unit",
            call("d1", "set", &set(("12", None))),
        ),
        (
            "a unit the unit table does not have",
            call("d1", "set", &set(("12", Some("Ms")))),
        ),
        (
            "not a number",
            call("d1", "set", &set(("twelve", Some("V")))),
        ),
        (
            "a required argument missing (the twin refuses)",
            call("d1", "set", &[("voltage", "12", Some("V"))]),
        ),
        (
            "an argument to a verb without parameters",
            call("d1", "on", &[("output", "on", None)]),
        ),
        (
            "an argument to a reading",
            call("d1", "output", &[("output", "on", None)]),
        ),
    ];
    for (name, request) in &refused {
        let reply = simulator.send(Method::DeviceInvoke, request);
        assert_rejected(&reply, name);
    }
    for (name, params) in [
        ("no params", None),
        ("empty params", Some(raw("{}"))),
        (
            "a member this version does not know",
            Some(with_unknown_member(&call("d1", "output", &[]))),
        ),
    ] {
        let reply = send_raw(&mut simulator, Method::DeviceInvoke, params.as_deref());
        assert_rejected(&reply, name);
    }
    // A member the type does not have is `unsupported`; its arguments are not looked at.
    for request in [
        call("d1", "trip", &[]),
        call("d1", "trip", &[("speed", "fast", Some("V"))]),
    ] {
        let reply = simulator.send(Method::DeviceInvoke, &request);
        assert_error(
            &reply,
            ErrorKind::Unsupported,
            "a member the type does not have",
        );
    }
    // Nothing above reached the twin: the setpoint is the type's start value.
    let setpoint = reading(&simulator.send(Method::DeviceInvoke, &call("d1", "setpoint", &[])));
    assert_eq!(
        setpoint,
        vec![
            (
                "voltage".to_owned(),
                quoted("0"),
                Some("V".to_owned()),
                Origin::SetpointReadback,
                at(0)
            ),
            (
                "limit".to_owned(),
                quoted("0"),
                Some("A".to_owned()),
                Origin::SetpointReadback,
                at(0)
            ),
        ]
    );
    // An argument reaches the world as received: 12000 mV is read back in the field's unit.
    let reply = simulator.send(
        Method::DeviceInvoke,
        &call("d1", "set", &set(("12000", Some("mV")))),
    );
    assert_done(&reply, "set");
    let setpoint = reading(&simulator.send(Method::DeviceInvoke, &call("d1", "setpoint", &[])));
    assert_eq!(setpoint[0].1, quoted("12"), "{setpoint:?}");
    let finished = simulator.finish();
    assert_eq!(finished.code, Some(0));
}

/// W-1 (`hbs_wire.md` 4 and 17.5): the refusal of an argument repeats it in the standard
/// escapes, so a stage-1 request that writes the argument with other escapes gets the same
/// answer as the one without them, as before the argument's value became `RawJson`.
#[test]
fn a_refused_argument_gets_the_same_answer_whatever_escapes_it_came_with() {
    if supervised("session::a_refused_argument_gets_the_same_answer_whatever_escapes_it_came_with")
    {
        return;
    }
    let case = case_folder();
    let mut simulator = Simulator::on(&case, &board_a());
    let opened: DeviceOpened = result(&simulator.send(Method::DeviceOpen, &opening("main")));
    assert_eq!(opened.device, "d1");
    let set = |voltage: &str| {
        let mut request = call(
            "d1",
            "set",
            &[("voltage", "", Some("V")), ("limit", "2", Some("A"))],
        );
        let ArgSlot::Value(value) = &mut request.args[0].1 else {
            panic!("a marker");
        };
        value.value = raw_json(voltage);
        request
    };
    for (plain, escaped) in [
        (r#""twelve""#, r#""\u0074welve""#),
        (r#""twelve""#, r#""tw\u0065lv\u0065""#),
        (r#""/twelve""#, r#""\/twelve""#),
    ] {
        let answer = simulator.send(Method::DeviceInvoke, &set(plain));
        assert_rejected(&answer, plain);
        let reply = simulator.send(Method::DeviceInvoke, &set(escaped));
        assert_rejected(&reply, escaped);
        assert_eq!(error(&reply), error(&answer), "{escaped}");
    }
    let finished = simulator.finish();
    assert_eq!(finished.code, Some(0));
}

#[test]
fn a_safe_plan_takes_only_the_stage_1_shape_and_safe_runs_the_stored_plan() {
    if supervised("session::a_safe_plan_takes_only_the_stage_1_shape_and_safe_runs_the_stored_plan")
    {
        return;
    }
    let case = case_folder();
    let mut simulator = Simulator::on(&case, &board_a());
    let _: DeviceOpened = result(&simulator.send(Method::DeviceOpen, &opening("main")));
    let reply = simulator.send(Method::DeviceSafe, &safe("d1"));
    assert_rejected(&reply, "safe without a stored plan");
    let entry = |change: fn(&mut hbs_wire::device::SafePlanEntry)| {
        let mut request = plan("d1", 1, &["off"]);
        change(&mut request.plan[0]);
        request
    };
    let refused = [
        ("a device not open", plan("d9", 1, &["off"])),
        (
            "another endpoint",
            entry(|e| e.endpoint = "board".to_owned()),
        ),
        ("another channel", entry(|e| e.channel = "2".to_owned())),
        ("a target the type does not have", plan("d1", 1, &["trip"])),
        ("a target that is a reading", plan("d1", 1, &["output"])),
        ("a target that is not a name", plan("d1", 1, &["1x"])),
    ];
    for (name, request) in &refused {
        let reply = simulator.send(Method::DeviceSafePlan, request);
        assert_rejected(&reply, name);
    }
    for (name, params) in [
        ("no params", None),
        ("empty params", Some(raw("{}"))),
        (
            "a member this version does not know",
            Some(with_unknown_member(&plan("d1", 1, &["off"]))),
        ),
    ] {
        let reply = send_raw(&mut simulator, Method::DeviceSafePlan, params.as_deref());
        assert_rejected(&reply, name);
    }
    // Without a stored plan any revision is taken.
    let stored: SafePlanStored =
        result(&simulator.send(Method::DeviceSafePlan, &plan("d1", 3, &["off"])));
    assert_eq!(stored.stored, 3);
    for revision in [3, 2, 0] {
        let reply = simulator.send(Method::DeviceSafePlan, &plan("d1", revision, &["on"]));
        assert_error(
            &reply,
            ErrorKind::OutOfRange,
            "a revision not above the stored one",
        );
    }
    // The shape is looked at before the revision.
    let reply = simulator.send(Method::DeviceSafePlan, &plan("d1", 3, &["trip"]));
    assert_rejected(
        &reply,
        "a stale revision with a target the type does not have",
    );
    // No refusal replaced the plan of revision 3: safe calls `off`, and the plan stays stored.
    assert_done(
        &simulator.send(Method::DeviceInvoke, &call("d1", "on", &[])),
        "on",
    );
    let channel = SafeChannel {
        reason: None,
        endpoint: "twin".to_owned(),
        channel: "1".to_owned(),
        commanded: true,
    };
    for _ in 0..2 {
        let done: SafeDone = result(&simulator.send(Method::DeviceSafe, &safe("d1")));
        assert_eq!(done.channels, vec![channel.clone()]);
        let output = reading(&simulator.send(Method::DeviceInvoke, &call("d1", "output", &[])));
        assert_eq!(output[0].1, quoted("off"));
    }
    // An empty plan is taken; safe then commands no channel.
    let stored: SafePlanStored =
        result(&simulator.send(Method::DeviceSafePlan, &plan("d1", 4, &[])));
    assert_eq!(stored.stored, 4);
    let done: SafeDone = result(&simulator.send(Method::DeviceSafe, &safe("d1")));
    assert!(done.channels.is_empty());
    // Every entry in order, each a call of its verb.
    let stored: SafePlanStored =
        result(&simulator.send(Method::DeviceSafePlan, &plan("d1", 5, &["off", "on"])));
    assert_eq!(stored.stored, 5);
    let done: SafeDone = result(&simulator.send(Method::DeviceSafe, &safe("d1")));
    assert_eq!(done.channels, vec![channel.clone(), channel]);
    let output = reading(&simulator.send(Method::DeviceInvoke, &call("d1", "output", &[])));
    assert_eq!(output[0].1, quoted("on"));
    let reply = send_raw(&mut simulator, Method::DeviceSafe, None);
    assert_rejected(&reply, "safe without params");
    let finished = simulator.finish();
    assert_eq!(finished.code, Some(0));
}

#[test]
fn advance_close_shutdown_and_methods_that_are_not_requests_of_the_host() {
    if supervised("session::advance_close_shutdown_and_methods_that_are_not_requests_of_the_host") {
        return;
    }
    let case = case_folder();
    let mut simulator = Simulator::on(&case, &board_a());
    let _: DeviceOpened = result(&simulator.send(Method::DeviceOpen, &opening("main")));
    for (name, params) in [
        ("no params", None),
        ("empty params", Some(raw("{}"))),
        (
            "a member this version does not know",
            Some(with_unknown_member(&advance(1))),
        ),
    ] {
        let reply = send_raw(&mut simulator, Method::SimAdvance, params.as_deref());
        assert_rejected(&reply, name);
    }
    let advanced: SimAdvanced = result(&simulator.send(Method::SimAdvance, &advance(100)));
    assert_eq!(advanced.delivered_through_ns, 100);
    let reply = simulator.send(Method::SimAdvance, &advance(99));
    assert_error(
        &reply,
        ErrorKind::OutOfRange,
        "a time before the current one",
    );
    // The current time itself is taken, and the refusal did not move the clock.
    let advanced: SimAdvanced = result(&simulator.send(Method::SimAdvance, &advance(100)));
    assert_eq!(advanced.delivered_through_ns, 100);
    let voltage = reading(&simulator.send(Method::DeviceInvoke, &call("d1", "voltage", &[])));
    assert_eq!(voltage[0].4, at(100));
    assert_eq!(voltage[0].3, Origin::Measured);

    // A method outside bundles A and B, and a notification method of bundle B sent as a
    // request, are `unsupported`; their params are not read (sections 21.2 and 22, H26). The
    // name of no bundle is the reserved one (`hbs_wire.md` 21.1).
    for method in [
        "fixture.no_such_method",
        Method::DeviceCredit.as_str(),
        Method::DeviceEvent.as_str(),
        Method::Log.as_str(),
        Method::DeviceCancel.as_str(),
        Method::DeviceKick.as_str(),
        Method::DeviceHealth.as_str(),
        Method::DriverDiscover.as_str(),
        Method::TunnelWrite.as_str(),
        Method::TunnelRead.as_str(),
    ] {
        for params in [None, Some(raw("[1]")), Some(raw("{}"))] {
            let reply = simulator.request(method, params.as_deref());
            assert_error(&reply, ErrorKind::Unsupported, method);
        }
    }

    let reply = simulator.send(Method::DeviceClose, &close("d9"));
    assert_rejected(&reply, "close of a device not open");
    let reply = send_raw(&mut simulator, Method::DeviceClose, None);
    assert_rejected(&reply, "close without params");
    let _: Empty = result(&simulator.send(Method::DeviceClose, &close("d1")));
    let reply = simulator.send(Method::DeviceClose, &close("d1"));
    assert_rejected(&reply, "close of a closed device");
    let reply = simulator.send(Method::DeviceInvoke, &call("d1", "output", &[]));
    assert_rejected(&reply, "invoke on a closed device");
    let reply = simulator.send(Method::DeviceOpen, &opening("main"));
    assert_rejected(&reply, "a role opened before and closed");

    for (name, params) in [
        ("no params", None),
        ("params that are an array", Some(raw("[]"))),
        ("a member", Some(raw("{\"x\":1}"))),
    ] {
        let reply = send_raw(&mut simulator, Method::Shutdown, params.as_deref());
        assert_rejected(&reply, name);
    }
    let _: Empty = result(&simulator.send(Method::Shutdown, &Empty {}));
    let finished = simulator.finish();
    assert_eq!(finished.code, Some(0));
}

/// `supply@1` with one more verb that its twin does not model.
fn supply_with_erase() -> Input {
    let mut text = TEXT_SUPPLY_V1.to_owned();
    text.push_str("\n[verb.erase]\neffect = \"destructive\"\n");
    Input::made("type", text)
}

/// The model of `hbs_sim.md` 13.5 row 25: the start value of `output` is a word outside the
/// field's words, so reading it is an error of the world.
const RUNNING_MODEL: &str = "[initial.main]\noutput = \"running\"\n";

/// The model of `hbs_sim.md` 13.5 row 24: at 300 ms the rules do not settle.
const FLIPPING_MODEL: &str = "[[rule]]\nwhen = [\"main.output == on\"]\nafter = \"300 ms\"\ndraw = { role = \"main\", current = \"250 mA\" }\n\n[[rule]]\nwhen = [\"main.current >= 0.1 A\"]\nafter = \"0 ms\"\ndraw = { role = \"main\", current = \"-250 mA\" }\n";

/// `board_a` with the model's bytes replaced: the profile still names a model.
fn board_a_with_model(model: &str) -> Vec<Input> {
    vec![
        supply(),
        Input::fixture("dut", TEXT_DUT_BOARD_A, digest_dut_board_a()),
        Input::made("sim", model),
    ]
}

#[test]
fn the_world_s_answers_that_are_not_done_become_unsupported_rejected_and_commanded_false() {
    if supervised(
        "session::the_world_s_answers_that_are_not_done_become_unsupported_rejected_and_commanded_false",
    ) {
        return;
    }
    // The hand-changed files are files of their kind.
    let units = UnitTable::product();
    let erase = supply_with_erase();
    let tree = |bytes: &[u8]| parse_toml(bytes).unwrap();
    assert!(decode_type(&tree(&erase.bytes), &units).value.is_some());
    for model in [RUNNING_MODEL, FLIPPING_MODEL] {
        assert!(
            decode_sim_model(&tree(model.as_bytes()), &units)
                .value
                .is_some(),
            "{model}"
        );
    }
    let case = case_folder();

    // A verb of the type that the twin does not model: `unsupported` for the call, and a safe
    // plan entry for it is not commanded.
    let folder = case.join("erase");
    std::fs::create_dir(&folder).unwrap();
    let mut inputs = board_a();
    inputs[0] = erase;
    let mut simulator = Simulator::on(&folder, &inputs);
    let _: DeviceOpened = result(&simulator.send(Method::DeviceOpen, &opening("main")));
    let reply = simulator.send(Method::DeviceInvoke, &call("d1", "erase", &[]));
    assert_error(
        &reply,
        ErrorKind::Unsupported,
        "a verb the twin does not model",
    );
    let _: SafePlanStored =
        result(&simulator.send(Method::DeviceSafePlan, &plan("d1", 1, &["erase", "off"])));
    assert_done(
        &simulator.send(Method::DeviceInvoke, &call("d1", "on", &[])),
        "on",
    );
    let done: SafeDone = result(&simulator.send(Method::DeviceSafe, &safe("d1")));
    let commanded: Vec<bool> = done
        .channels
        .iter()
        .map(|channel| channel.commanded)
        .collect();
    assert_eq!(commanded, [false, true]);
    assert_eq!(simulator.finish().code, Some(0));

    // An error of the world on a reading is `rejected`; the other readings still answer.
    let folder = case.join("running");
    std::fs::create_dir(&folder).unwrap();
    let mut simulator = Simulator::on(&folder, &board_a_with_model(RUNNING_MODEL));
    let _: DeviceOpened = result(&simulator.send(Method::DeviceOpen, &opening("main")));
    let reply = simulator.send(Method::DeviceInvoke, &call("d1", "output", &[]));
    assert_rejected(&reply, "a word outside the field's words");
    let voltage = reading(&simulator.send(Method::DeviceInvoke, &call("d1", "voltage", &[])));
    assert_eq!(voltage[0].1, quoted("0"));
    assert_eq!(simulator.finish().code, Some(0));

    // An error of the world on `sim.advance` is `rejected` and the clock stays where it was.
    let folder = case.join("flipping");
    std::fs::create_dir(&folder).unwrap();
    let mut simulator = Simulator::on(&folder, &board_a_with_model(FLIPPING_MODEL));
    let _: DeviceOpened = result(&simulator.send(Method::DeviceOpen, &opening("main")));
    assert_done(
        &simulator.send(Method::DeviceInvoke, &call("d1", "on", &[])),
        "on",
    );
    let reply = simulator.send(Method::SimAdvance, &advance(300_000_000));
    assert_rejected(&reply, "the rules do not settle");
    let advanced: SimAdvanced = result(&simulator.send(Method::SimAdvance, &advance(299_999_999)));
    assert_eq!(advanced.delivered_through_ns, 299_999_999);
    let current = reading(&simulator.send(Method::DeviceInvoke, &call("d1", "current", &[])));
    assert_eq!(current[0].1, quoted("0"));
    assert_eq!(current[0].4, at(299_999_999));
    assert_eq!(simulator.finish().code, Some(0));
}

/// A model whose one rule re-arms itself 1 ns after each activation (the world of the
/// `activations` tests of `hbs_sim`): the output of `main` is on from the start, and the rule's
/// draw makes its own condition false. An advance of 10 virtual seconds passes ten billion
/// activation times, far more than one advance of the twin passes.
const RE_ARMING_MODEL: &str = "[initial.main]\noutput = \"on\"\n\n[[rule]]\nwhen = [\"main.current < 100 mA\"]\nafter = \"1 ns\"\ndraw = { role = \"main\", current = \"250 mA\" }\n";

/// An advance over more rule activations than one advance of the twin passes (review finding
/// arch-1) is answered within the limit `hbs.exe` waits for one reply: `rejected` with a
/// detail, the clock where it was. The session goes on, and at the end of stdin the host exits
/// with 0. Since S2-N15f every `sim.advance` goes in steps (`hbs_sim.md` 21.2), so the refusal
/// is the host's step bound, of the same value as the twin's, and the clock is where it was
/// because the host puts the world back. The slips: no bound on the steps, which keeps the host
/// busy for hours (this test then fails at the limit and the supervisor ends the host), or a
/// refused advance that keeps the steps it took.
#[test]
fn an_advance_past_the_activation_bound_is_refused_in_time_and_the_host_ends_at_the_end_of_stdin() {
    if supervised(
        "session::an_advance_past_the_activation_bound_is_refused_in_time_and_the_host_ends_at_the_end_of_stdin",
    ) {
        return;
    }
    let units = UnitTable::product();
    let tree = parse_toml(RE_ARMING_MODEL.as_bytes()).unwrap();
    assert!(decode_sim_model(&tree, &units).value.is_some());
    let case = case_folder();
    let mut simulator = Simulator::on(&case, &board_a_with_model(RE_ARMING_MODEL));
    let _: DeviceOpened = result(&simulator.send(Method::DeviceOpen, &opening("main")));
    let Some(reply) =
        simulator.send_within(Method::SimAdvance, &advance(10_000_000_000), SIM_REPLY)
    else {
        panic!("no answer to the advance within {SIM_REPLY:?}, the limit hbs.exe waits");
    };
    assert_rejected(&reply, "an advance past the activation bound");
    let current = reading(&simulator.send(Method::DeviceInvoke, &call("d1", "current", &[])));
    assert_eq!(current[0].1, quoted("0"));
    assert_eq!(
        current[0].4,
        at(0),
        "the refused advance did not move the clock"
    );
    let advanced: SimAdvanced = result(&simulator.send(Method::SimAdvance, &advance(1_000)));
    assert_eq!(advanced.delivered_through_ns, 1_000);
    assert_eq!(simulator.finish().code, Some(0));
}

/// The notation of what a shortened `detail` leaves out: the count of the bytes left out
/// between these two texts (`LEFT_OUT_OPEN` and `LEFT_OUT_CLOSE` in the host's `text` module).
const LEFT_OUT: (&str, &str) = ("[... ", " bytes left out ...]");

/// The count of the bytes `detail` says it left out; `None` when it says it left out nothing.
fn left_out(detail: &str) -> Option<usize> {
    let (_, rest) = detail.split_once(LEFT_OUT.0)?;
    let (count, _) = rest.split_once(LEFT_OUT.1)?;
    Some(count.parse().unwrap())
}

/// `line` with the JSON string `from` (once in it) replaced by a string of `Z`s, `length` of
/// them, or as many as make the line exactly `MAX_LINE_BYTES` long. Returns the line and the
/// number of `Z`s. No word of the host's refusals and no digit of a digest is a `Z`, so the
/// `Z`s of a detail are the text of the request that it repeats.
fn with_zs(line: &str, from: &str, length: Option<usize>) -> (Vec<u8>, usize) {
    let length = length.unwrap_or(MAX_LINE_BYTES - (line.len() - from.len()) - 2);
    let line = changed(line, from, &quoted(&"Z".repeat(length)));
    assert!(line.len() <= MAX_LINE_BYTES);
    (line.into_bytes(), length)
}

/// A refusal whose `detail` repeats a text of the request as long as a line is still one
/// `rejected` answer inside the line limit, and serving goes on (`hbs_sim.md` sections 22 and
/// 25, guarantee 2; review F2 of S1-14). The requests are lines of `a_pass` with one text made
/// as long as the line limit takes: the registry digest of `initialize` (its answer line
/// would be about 100 bytes longer than the request line if the digest were repeated whole),
/// the instance and the address of `device.open`. Such a detail says that it is shortened and
/// by how many bytes, and the cut falls in the repeated text, so the host's words before and
/// after it stay. A short repeated text stays whole. After them the session's own requests
/// get their answers of the transcript.
///
/// The slip: an answer longer than the line limit (`hbs_rpc` refuses to write it, the request
/// gets no answer and the host ends with code 1); a cut that does not say so, says another
/// count, or cuts the host's own words; a short detail cut.
#[test]
fn a_refusal_that_repeats_a_request_text_as_long_as_a_line_is_one_answer_inside_the_limit() {
    if supervised(
        "session::a_refusal_that_repeats_a_request_text_as_long_as_a_line_is_one_answer_inside_the_limit",
    ) {
        return;
    }
    let case = case_folder();
    let args = store(&case.join("inputs"), &board_a_stage_two());
    let all = exchanges("a_pass", transcript("a_pass"));
    assert_eq!(Method::parse(&all[0].method), Some(Method::Initialize));
    assert_eq!(Method::parse(&all[1].method), Some(Method::DeviceOpen));
    let initialize = all[0].request.raw();
    let open = all[1].request.raw();
    let digest = quoted(&manifest());
    let cases = [
        (
            "initialize with a registry digest as long as a line",
            with_zs(initialize, &digest, None),
            true,
        ),
        (
            "device.open with an instance as long as a line",
            with_zs(open, &quoted("main"), None),
            true,
        ),
        (
            "device.open with an address as long as a line",
            with_zs(open, &quoted("sim:main"), None),
            true,
        ),
        (
            "device.open with a short instance",
            with_zs(open, &quoted("main"), Some(8)),
            false,
        ),
    ];
    let mut stdin = Vec::new();
    for (name, (line, _), shortened) in &cases {
        if *shortened {
            assert_eq!(line.len(), MAX_LINE_BYTES, "{name}");
        }
        stdin.extend_from_slice(line);
        stdin.push(b'\n');
    }
    stdin.extend_from_slice(&request_lines(&all[..2]));
    let run = run_bounded(program(), &args, &case, &stdin, PROGRAM);
    assert_eq!(
        run.exit_code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let stdout = std::str::from_utf8(&run.stdout).unwrap();
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), cases.len() + 2, "one answer for each request");
    for ((name, (_, repeated), shortened), line) in cases.iter().zip(&lines) {
        assert!(
            line.len() <= MAX_LINE_BYTES,
            "{name}: the answer is {} bytes",
            line.len()
        );
        let reply = Message::parse(line.as_bytes()).unwrap();
        assert_rejected(&reply, name);
        let detail = error(&reply).data.detail.unwrap();
        let kept = detail.matches('Z').count();
        match left_out(&detail) {
            Some(left) => {
                assert!(*shortened, "{name}: a short detail is whole: {detail}");
                assert!(kept < *repeated, "{name}: {detail}");
                assert_eq!(
                    kept + left,
                    *repeated,
                    "{name}: the count is the bytes of the repeated text left out: {detail}"
                );
            }
            None => {
                assert!(!*shortened, "{name}: the detail says it is shortened");
                assert_eq!(kept, *repeated, "{name}: {detail}");
            }
        }
    }
    // The refusals changed nothing: the session's `initialize` and its open of `d1`.
    assert_eq!(
        masked_lines(&run.stdout)[cases.len()..],
        reply_lines(&all[..2])[..]
    );
}
