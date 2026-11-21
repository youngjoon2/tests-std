//! The twins of contract 24 as the host serves them (`hbs_sim.md` 21.2, 22; S2-C decisions 33
//! item 5 and 34 item 1; H39): the open answer carries what each twin declares, a device whose
//! type has no channels is called on the one channel named by its endpoint id, and the host
//! takes the world's events after building the world and after every call, so the events of
//! the choice at time 0 reach no subscription and the world's event queue stays under its bound
//! however many events a session's calls produce. Requests are typed `hbs_wire` bodies sent one
//! by one; a refusal is asserted by its kind and whether it has a `detail` (section 26).
//!
//! Where a test rests on what the world does (`hbs_sim`), a premise built with `hbs_sim` itself
//! shows it first, so that the host's answer is not vacuous.

use hbs_bench::decode_sim_model;
use hbs_catalog::DeviceType;
use hbs_catalog::fixtures::{
    demo_fan_v1, std_can_v1, std_console_v1, std_debugger_v1, std_relay_v1, std_supply_v1,
    supply_v1,
};
use hbs_files::parse_toml;
use hbs_rpc::Message;
use hbs_schema::{Name, Nanos, UnitTable};
use hbs_sim::{SimError, SimRole, World};
use hbs_wire::Known;
use hbs_wire::device::{
    DeviceOpened, Endpoint, ErrorKind, Invoked, Mark, Marked, Method, Outcome, Safe, SafeChannel,
    SafeDone, SafePlan, SafePlanEntry, SafePlanStored, SimAdvance, SimAdvanced, Subscribe,
    Subscribed, ratings_to_wire,
};

use crate::support::sessions::{ecu_a, ecu_a_with_model, rig_a};
use crate::support::{
    DEADLINE_MS, Input, SIM_REPLY, Simulator, assert_error, assert_rejected, board_a, call,
    case_folder, opening, result, supervised,
};

/// The endpoint the open answer of a role carries: id `twin`, the role's type, the twin's
/// groups (the table of `hbs_wire.md` 20.2, written by hand), its one channel, and its ratings
/// as `ratings_to_wire` writes the `twin.rating` of the hand-made type `declared` (`{}` when it
/// declares none, `hbs_wire.md` 17.3).
fn endpoint(declared: &DeviceType, groups: &[&str], channel: &str) -> Endpoint {
    let rating = declared
        .twin
        .as_ref()
        .map(|twin| twin.rating.clone())
        .unwrap();
    let ratings = ratings_to_wire(&rating).unwrap();
    if rating.is_empty() {
        assert_eq!(ratings.get(), "{}", "{}", declared.id);
    }
    Endpoint {
        id: "twin".to_owned(),
        type_id: declared.id.to_string(),
        groups: groups.iter().map(|group| (*group).to_owned()).collect(),
        channels: vec![channel.to_owned()],
        ratings,
    }
}

/// Opens each role in turn and gives the one endpoint of each open answer, after checking the
/// device ids `d1`, `d2`, ... in that order.
fn endpoints(simulator: &mut Simulator, roles: &[&str]) -> Vec<Endpoint> {
    let mut all = Vec::new();
    for (index, role) in roles.iter().enumerate() {
        let opened: DeviceOpened = result(&simulator.send(Method::DeviceOpen, &opening(role)));
        assert_eq!(opened.device, format!("d{}", index + 1), "{role}");
        assert_eq!(opened.identity, None, "{role}");
        assert!(opened.sent.is_empty(), "{role}");
        let [endpoint] = <[Endpoint; 1]>::try_from(opened.endpoints).ok().unwrap();
        all.push(endpoint);
    }
    all
}

/// The open answer carries what each twin declares (21.2, `World::opened`): its groups in its
/// order, its ratings written by `ratings_to_wire` (`{}` without one), and one channel, `1` for
/// a type with channels and the endpoint id `twin` for one without (`per_channel = false`,
/// H39). On `ecu_a` the five std types, on `rig_a` the pack type `demo.fan` with its rating in
/// the pack unit `rpm`, and on the stage-1 `supply@1` (no group, no rating) the stage-1 answer.
/// The groups and channels are the table of `hbs_wire.md` 20.2, written by hand; the ratings
/// are the hand-made types' `twin.rating` as `ratings_to_wire` writes them. The slips: an endpoint
/// emptied of the twin's groups or ratings, groups the twin does not declare (the type's
/// `ramp` and `telemetry` of `supply@1`), a made-up channel `1` for a type without channels,
/// no channel for it, or a stage-1 type answered with members it does not declare.
#[test]
fn the_open_answer_carries_what_each_twin_declares_and_its_one_channel() {
    if supervised("twins::the_open_answer_carries_what_each_twin_declares_and_its_one_channel") {
        return;
    }
    let case = case_folder();
    let supply = std_supply_v1();
    let supply_groups = ["protection", "watchdog", "remote_sense"];
    for (folder, inputs, roles, expected) in [
        (
            "ecu_a",
            ecu_a(),
            vec!["main", "ign", "probe", "uart", "bus"],
            vec![
                endpoint(&supply, &supply_groups, "1"),
                endpoint(&std_relay_v1(), &["readback", "pulse"], "1"),
                endpoint(&std_debugger_v1(), &["flash", "symbols"], "twin"),
                endpoint(&std_console_v1(), &[], "twin"),
                endpoint(&std_can_v1(), &[], "twin"),
            ],
        ),
        (
            "rig_a",
            rig_a(),
            vec!["cooler", "main"],
            vec![
                endpoint(&demo_fan_v1(), &[], "twin"),
                endpoint(&supply, &supply_groups, "1"),
            ],
        ),
        (
            "board_a",
            board_a(),
            vec!["main"],
            vec![endpoint(&supply_v1(), &[], "1")],
        ),
    ] {
        let cwd = case.join(folder);
        std::fs::create_dir(&cwd).unwrap();
        let mut simulator = Simulator::on(&cwd, &inputs);
        assert_eq!(endpoints(&mut simulator, &roles), expected, "{folder}");
        let finished = simulator.finish();
        assert_eq!(finished.code, Some(0), "{folder}");
        assert!(finished.stderr().is_empty(), "{folder}");
        assert!(finished.unexpected().is_empty(), "{folder}");
    }
}

/// A safe plan of one entry per target on `channel`.
fn plan_on(device: &str, revision: u64, targets: &[&str], channel: &str) -> SafePlan {
    SafePlan {
        device: device.to_owned(),
        revision,
        plan: targets
            .iter()
            .map(|target| SafePlanEntry {
                endpoint: "twin".to_owned(),
                channel: channel.to_owned(),
                target: (*target).to_owned(),
                delay_ms: 0,
                grace_ms: 0,
            })
            .collect(),
    }
}

/// `uart.line` on `device`, on `channel` (or none), with credit 0.
fn line_on(device: &str, channel: Option<&str>) -> Subscribe {
    Subscribe {
        device: device.to_owned(),
        endpoint: "twin".to_owned(),
        stream: "line".to_owned(),
        channel: channel.map(str::to_owned),
        credit: 0,
    }
}

fn done(reply: &Message, case: &str) {
    let invoked: Invoked = result(reply);
    assert_eq!(invoked.outcome, Known::Known(Outcome::Done), "{case}");
}

/// A device whose type has no channels (`console@1`, `per_channel = false`) has one channel,
/// named by its endpoint id `twin` (S2-C decisions 34 item 1, H23, H39), in every place a
/// channel stands: the safe plan's entries, `device.invoke`, `device.subscribe` and the answer
/// of `device.safe`. Channel `1`, which a device with channels has, or no channel is refused
/// there, and `twin` is refused on the device with channels (`main`, `supply@1`). The refusals
/// change nothing: the plan of revision 1 with `twin` is stored after them, and the subscription
/// after them is `u1`. A call of the event reading `line` is `unsupported` (H7). The slips: a
/// made-up channel `1` taken or answered for such a device, a missing channel taken, a channel
/// of one device taken on another, an event reading answered as a call.
#[test]
fn a_device_without_channels_is_called_on_the_channel_its_endpoint_names() {
    if supervised("twins::a_device_without_channels_is_called_on_the_channel_its_endpoint_names") {
        return;
    }
    let case = case_folder();
    let mut simulator = Simulator::on(&case, &ecu_a());
    let _ = endpoints(&mut simulator, &["main", "uart"]);
    let reply = simulator.send(Method::DeviceSafePlan, &plan_on("d2", 1, &["close"], "1"));
    assert_rejected(&reply, "a safe plan of uart on channel 1");
    let reply = simulator.send(Method::DeviceSafePlan, &plan_on("d1", 1, &["off"], "twin"));
    assert_rejected(&reply, "a safe plan of main on channel twin");
    let stored: SafePlanStored = result(&simulator.send(
        Method::DeviceSafePlan,
        &plan_on("d2", 1, &["close"], "twin"),
    ));
    assert_eq!(stored.stored, 1);

    let send_line = |channel: Option<&str>| {
        let mut request = call("d2", "send_line", &[("text", "hello", None)]);
        request.channel = channel.map(str::to_owned);
        request
    };
    for (case, channel) in [("channel 1", Some("1")), ("no channel", None)] {
        let reply = simulator.send(Method::DeviceInvoke, &send_line(channel));
        assert_rejected(&reply, &format!("uart.send_line on {case}"));
    }
    done(
        &simulator.send(Method::DeviceInvoke, &send_line(Some("twin"))),
        "uart.send_line on channel twin",
    );
    let mut on_twin = call("d1", "output", &[]);
    on_twin.channel = Some("twin".to_owned());
    let reply = simulator.send(Method::DeviceInvoke, &on_twin);
    assert_rejected(&reply, "main.output on channel twin");

    for (case, channel) in [("channel 1", Some("1")), ("no channel", None)] {
        let reply = simulator.send(Method::DeviceSubscribe, &line_on("d2", channel));
        assert_rejected(&reply, &format!("uart.line on {case}"));
    }
    let subscribed: Subscribed =
        result(&simulator.send(Method::DeviceSubscribe, &line_on("d2", Some("twin"))));
    assert_eq!(subscribed.subscription, "u1");

    let done_safe: SafeDone = result(&simulator.send(
        Method::DeviceSafe,
        &Safe {
            device: "d2".to_owned(),
            deadline_ms: DEADLINE_MS,
        },
    ));
    assert_eq!(
        done_safe.channels,
        vec![SafeChannel {
            endpoint: "twin".to_owned(),
            channel: "twin".to_owned(),
            commanded: true,
        }]
    );
    let mut state = call("d2", "state", &[]);
    state.channel = Some("twin".to_owned());
    let invoked: Invoked = result(&simulator.send(Method::DeviceInvoke, &state));
    assert_eq!(invoked.values[0].1.value.get(), "\"closed\"");
    // An event reading is subscribed to, not called: the world answers `Unsupported` (H7).
    let mut line = call("d2", "line", &[]);
    line.channel = Some("twin".to_owned());
    let reply = simulator.send(Method::DeviceInvoke, &line);
    assert_error(
        &reply,
        ErrorKind::Unsupported,
        "a call of the event reading uart.line",
    );
    let finished = simulator.finish();
    assert_eq!(finished.code, Some(0));
    assert!(
        finished.unexpected().is_empty(),
        "no message without credit"
    );
}

/// An `ecu_a` model whose one rule has no condition and no delay, so it emits a line of `uart`
/// in the choice at time 0, while the world is built.
const AT_ZERO_MODEL: &str = "schema = 1\n\n[[rule]]\nwhen = []\nafter = \"0 s\"\nemit = { role = \"uart\", line = \"AT ZERO\" }\n";

fn model(text: &str) -> hbs_bench::SimModel {
    let tree = parse_toml(text.as_bytes()).unwrap();
    decode_sim_model(&tree, &UnitTable::product())
        .value
        .unwrap()
}

/// The events of the choice at time 0, produced while the world is built (S2-C decisions 33
/// item 5), are taken and dropped by the host before it serves (21.2, B5): a subscription made
/// after reaches no item of them, `device.mark` answers `mark_seq` 0, and `sim.advance` to 1 s
/// with that subscription live is not stopped by them and answers 1 s. Premise: the world
/// built with that model holds one event. The slips: a host that keeps the world's first
/// events and gives them to the first subscription, stops an advance on them, or does not
/// take them (the world would keep them until its bound).
#[test]
fn the_events_of_the_choice_at_time_0_reach_no_subscription() {
    if supervised("twins::the_events_of_the_choice_at_time_0_reach_no_subscription") {
        return;
    }
    let uart = Name::new("uart").unwrap();
    let console = std_console_v1();
    let world = World::new(
        &[SimRole {
            role: &uart,
            device_type: &console,
        }],
        Some(&model(AT_ZERO_MODEL)),
        &UnitTable::product(),
    )
    .unwrap();
    assert_eq!(world.pending_events(), 1, "the premise: an event at time 0");

    let case = case_folder();
    let mut simulator = Simulator::on(&case, &ecu_a_with_model(Input::made("sim", AT_ZERO_MODEL)));
    let _ = endpoints(&mut simulator, &["main", "uart"]);
    let mut subscribe = line_on("d2", Some("twin"));
    subscribe.credit = 1;
    let subscribed: Subscribed = result(&simulator.send(Method::DeviceSubscribe, &subscribe));
    let mark = Mark {
        subscription: subscribed.subscription,
    };
    let marked: Marked = result(&simulator.send(Method::DeviceMark, &mark));
    assert_eq!(marked.mark_seq, 0);
    let advanced: SimAdvanced = result(&simulator.send(
        Method::SimAdvance,
        &SimAdvance {
            to_ns: 1_000_000_000,
        },
    ));
    assert_eq!(advanced.delivered_through_ns, 1_000_000_000);
    let marked: Marked = result(&simulator.send(Method::DeviceMark, &mark));
    assert_eq!(marked.mark_seq, 0);
    let finished = simulator.finish();
    assert_eq!(finished.code, Some(0));
    assert!(
        finished.unexpected().is_empty(),
        "no message: {:?}",
        finished.unexpected()
    );
}

/// An `ecu_a` model with `rules` rules that each re-arm 1 ns after they activate and emit one
/// line of `uart` when they do: `main` is on from the start and every rule's draw makes the
/// rules' condition false, so every nanosecond is a change instant with `rules` events.
fn ticking_model(rules: usize) -> String {
    let mut text = String::from("schema = 1\n\n[initial.main]\noutput = \"on\"\n");
    for _ in 0..rules {
        text.push_str("\n[[rule]]\nwhen = [\"main.current < 100 mA\"]\nafter = \"1 ns\"\ndraw = { role = \"main\", current = \"250 mA\" }\nemit = { role = \"uart\", line = \"TICK\" }\n");
    }
    text
}

/// The change instants of one advance below the world's bound on them (`hbs_sim.md` 6.3,
/// `MAX_ACTIVATIONS` = 10 000): an advance of this many nanoseconds passes this many instants.
const INSTANTS: u64 = 9_999;

/// How many advances of [`INSTANTS`] events of one rule fill the world's event queue past its
/// bound when nobody takes them (`hbs_sim.md` 3.1, `MAX_PENDING_EVENTS` = 65 536): seven
/// advances give 69 993 events.
const ADVANCES_PAST_THE_BOUND: u64 = 7;

/// The host takes the world's events after every call (21.2, H30, S2-C decisions 33 item 5), so
/// the world's event queue holds at most what one call produces and stays under its bound:
/// eight advances of 9 999 events each are all answered `to_ns`, where the same world, never
/// emptied, refuses the seventh with `EventOverflow` (premise, with `hbs_sim`). One call that
/// produces more than the bound by itself (seven such rules, 69 993 events in one advance) is
/// the world's `EventOverflow` and so `rejected` (section 22), within the limit `hbs.exe` waits,
/// and the clock and the world stay where they were: the current of `main` is read at the
/// time before it, and a shorter advance is then taken. The slips: a host that leaves the
/// events in the world (the seventh advance is refused), that drops them only when a
/// subscription is live, that answers an overflowing call other than `rejected`, or that keeps
/// what the refused call did.
#[test]
fn the_host_takes_the_events_of_every_call_so_the_event_queue_stays_under_its_bound() {
    if supervised(
        "twins::the_host_takes_the_events_of_every_call_so_the_event_queue_stays_under_its_bound",
    ) {
        return;
    }
    // The premise: the world alone, its events never taken.
    let main = Name::new("main").unwrap();
    let uart = Name::new("uart").unwrap();
    let supply = std_supply_v1();
    let console = std_console_v1();
    let roles = [
        SimRole {
            role: &main,
            device_type: &supply,
        },
        SimRole {
            role: &uart,
            device_type: &console,
        },
    ];
    let one = ticking_model(1);
    let mut world = World::new(&roles, Some(&model(&one)), &UnitTable::product()).unwrap();
    for advance in 1..ADVANCES_PAST_THE_BOUND {
        world.advance(Nanos(advance * INSTANTS)).unwrap();
    }
    assert_eq!(
        u64::try_from(world.pending_events()).unwrap(),
        (ADVANCES_PAST_THE_BOUND - 1) * INSTANTS
    );
    assert!(matches!(
        world.advance(Nanos(ADVANCES_PAST_THE_BOUND * INSTANTS)),
        Err(SimError::EventOverflow { .. })
    ));
    let seven = ticking_model(7);
    let mut world = World::new(&roles, Some(&model(&seven)), &UnitTable::product()).unwrap();
    assert!(matches!(
        world.advance(Nanos(INSTANTS)),
        Err(SimError::EventOverflow { .. })
    ));

    let case = case_folder();
    let cwd = case.join("one");
    std::fs::create_dir(&cwd).unwrap();
    let mut simulator = Simulator::on(&cwd, &ecu_a_with_model(Input::made("sim", one)));
    let _ = endpoints(&mut simulator, &["main", "uart"]);
    for advance in 1..=ADVANCES_PAST_THE_BOUND + 1 {
        let to_ns = advance * INSTANTS;
        let Some(reply) =
            simulator.send_within(Method::SimAdvance, &SimAdvance { to_ns }, SIM_REPLY)
        else {
            panic!("no answer to the advance to {to_ns} ns within {SIM_REPLY:?}");
        };
        let advanced: SimAdvanced = result(&reply);
        assert_eq!(advanced.delivered_through_ns, to_ns);
    }
    let finished = simulator.finish();
    assert_eq!(finished.code, Some(0));
    assert!(finished.unexpected().is_empty());

    let cwd = case.join("seven");
    std::fs::create_dir(&cwd).unwrap();
    let mut simulator = Simulator::on(&cwd, &ecu_a_with_model(Input::made("sim", seven)));
    let _ = endpoints(&mut simulator, &["main", "uart"]);
    let Some(reply) = simulator.send_within(
        Method::SimAdvance,
        &SimAdvance { to_ns: INSTANTS },
        SIM_REPLY,
    ) else {
        panic!("no answer to the overflowing advance within {SIM_REPLY:?}");
    };
    assert_rejected(&reply, "an advance whose events pass the world's bound");
    let current: Invoked =
        result(&simulator.send(Method::DeviceInvoke, &call("d1", "current", &[])));
    let (_, value) = &current.values[0];
    assert_eq!(value.value.get(), "\"0\"");
    assert_eq!(
        value.t.latest,
        Nanos(0),
        "the refused advance did not move the clock"
    );
    let advanced: SimAdvanced =
        result(&simulator.send(Method::SimAdvance, &SimAdvance { to_ns: 1_000 }));
    assert_eq!(advanced.delivered_through_ns, 1_000);
    let finished = simulator.finish();
    assert_eq!(finished.code, Some(0));
    assert!(finished.unexpected().is_empty());
}
