//! The twins of contract 24 as the host serves them (`hbs_sim.md` 21.1, 21.2, 22; S2-C
//! decisions 33 item 5, 34 item 1 and 48 items 1 to 3; H39): the open answer carries what each
//! twin declares, a device whose type has no channels is called on the one channel named by its
//! endpoint id, a reading takes the arguments its parameters declare, and the host takes the
//! world's events after building the world, after every call and at every change instant of
//! every advance, so the events of the choice at time 0 reach no subscription, the world's
//! event queue stays under its bound however many events a session produces, and whether time
//! can pass does not depend on who listens. A call or a change instant that alone produces more
//! events than the world keeps is refused and changes nothing, except an entry of `device.safe`,
//! which is not commanded while the entries before it stay done. Requests are typed `hbs_wire`
//! bodies, sent one by one or written at once where the order of the lines on stdout matters; a
//! refusal is asserted by its kind and whether it has a `detail` (section 26).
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
use hbs_rpc::{Message, MessageKind};
use hbs_schema::fixtures::seconds;
use hbs_schema::{ClockName, Name, Nanos, TimeInterval, UnitTable, Value};
use hbs_sim::{SimError, SimRole, TwinReply, World};
use hbs_testkit::run_bounded;
use hbs_wire::Known;
use hbs_wire::device::{
    ArgValue, Body, DeviceOpened, Endpoint, ErrorKind, Event, Invoke, Invoked, Mark, Marked,
    Method, Outcome, Safe, SafeChannel, SafeDone, SafePlan, SafePlanEntry, SafePlanStored,
    SimAdvance, SimAdvanced, Subscribe, Subscribed, ValueKind, ratings_to_wire,
};

use crate::support::sessions::{ecu_a, ecu_a_with_model, request_line, rig_a, written};
use crate::support::{
    DEADLINE_MS, Input, PROGRAM, SIM_REPLY, Simulator, assert_error, assert_rejected, board_a,
    call, case_folder, opening, program, raw_json, result, store, supervised,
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
        let ids: Vec<String> = (1..=roles.len()).map(|index| format!("d{index}")).collect();
        assert_eq!(
            finished.stderr(),
            crate::support::eof_without_plans(&ids.iter().map(String::as_str).collect::<Vec<_>>())
                .as_bytes(),
            "{folder}"
        );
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
                session_id: None,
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
            reason: None,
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

/// One second of virtual time in nanoseconds.
const SECOND: u64 = 1_000_000_000;

fn name(text: &str) -> Name {
    Name::new(text).unwrap()
}

/// `[t, t]`.
fn at(t: u64) -> TimeInterval {
    TimeInterval {
        earliest: Some(Nanos(t)),
        latest: Nanos(t),
    }
}

/// The request on channel `twin`, the one channel of a device whose type has none.
fn on_twin(mut request: Invoke) -> Invoke {
    request.channel = Some("twin".to_owned());
    request
}

/// The `sim.advance` to `to_ns`, answered within the limit `hbs.exe` waits.
fn advance_within(simulator: &mut Simulator, to_ns: u64) -> Message {
    let Some(reply) = simulator.send_within(Method::SimAdvance, &SimAdvance { to_ns }, SIM_REPLY)
    else {
        panic!("no answer to the advance to {to_ns} ns within {SIM_REPLY:?}");
    };
    reply
}

/// The roles `main` (std `supply@1`), `ign` (`relay@1`), `probe` (`debugger@1`) and `uart`
/// (`console@1`) of `ecu_a`, for a world built with `hbs_sim` alone.
struct EcuRoles {
    names: [Name; 4],
    types: [DeviceType; 4],
}

impl EcuRoles {
    fn new() -> EcuRoles {
        EcuRoles {
            names: ["main", "ign", "probe", "uart"].map(name),
            types: [
                std_supply_v1(),
                std_relay_v1(),
                std_debugger_v1(),
                std_console_v1(),
            ],
        }
    }

    /// A world of these roles on the model `text`, built as the host builds it.
    fn world(&self, text: &str) -> World {
        let roles: Vec<SimRole<'_>> = self
            .names
            .iter()
            .zip(&self.types)
            .map(|(role, device_type)| SimRole { role, device_type })
            .collect();
        World::new(&roles, Some(&model(text)), &UnitTable::product()).unwrap()
    }
}

/// The host takes the world's events at every change instant of every `sim.advance`, whether or
/// not a subscription is live, and after every call (21.2, H30, S2-C decisions 33 item 5 and 48
/// item 1): so the world's event queue holds at most what one call or one change instant
/// produces, and whether time can pass does not depend on who listens. Premises, with
/// `hbs_sim`: the world of one such rule, never emptied, refuses the seventh advance of 9 999
/// events with `EventOverflow`, and one advance of seven such rules (69 993 events at 9 999
/// instants, seven at each) is `EventOverflow` by itself. The host answers eight advances of the
/// one rule `to_ns`; it answers the advance of the seven rules `to_ns` with no subscription
/// live, and the next one again with a live subscription that receives none of the events
/// (`main.trip`), each within the limit `hbs.exe` waits. The slips: a host that leaves the
/// events in the world (the seventh advance is refused), that takes them only at the end of an
/// advance when nobody listens (the seven rules are refused without the subscription and taken
/// with it, review question 1 of S2-N15), or that takes them only while a subscription is live.
#[test]
fn the_host_takes_the_events_of_every_change_instant_so_time_passes_whoever_listens() {
    if supervised(
        "twins::the_host_takes_the_events_of_every_change_instant_so_time_passes_whoever_listens",
    ) {
        return;
    }
    // The premise: the world alone, its events never taken.
    let main = name("main");
    let uart = name("uart");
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
        let advanced: SimAdvanced = result(&advance_within(&mut simulator, to_ns));
        assert_eq!(advanced.delivered_through_ns, to_ns);
    }
    let finished = simulator.finish();
    assert_eq!(finished.code, Some(0));
    assert!(finished.unexpected().is_empty());

    let cwd = case.join("seven");
    std::fs::create_dir(&cwd).unwrap();
    let mut simulator = Simulator::on(&cwd, &ecu_a_with_model(Input::made("sim", seven)));
    let _ = endpoints(&mut simulator, &["main", "uart"]);
    let advanced: SimAdvanced = result(&advance_within(&mut simulator, INSTANTS));
    assert_eq!(advanced.delivered_through_ns, INSTANTS, "nobody listens");
    let trip = Subscribe {
        device: "d1".to_owned(),
        endpoint: "twin".to_owned(),
        stream: "trip".to_owned(),
        channel: Some("1".to_owned()),
        credit: 1,
    };
    let subscribed: Subscribed = result(&simulator.send(Method::DeviceSubscribe, &trip));
    let advanced: SimAdvanced = result(&advance_within(&mut simulator, 2 * INSTANTS));
    assert_eq!(
        advanced.delivered_through_ns,
        2 * INSTANTS,
        "a subscription that receives none of the events is live"
    );
    let marked: Marked = result(&simulator.send(
        Method::DeviceMark,
        &Mark {
            subscription: subscribed.subscription,
        },
    ));
    assert_eq!(marked.mark_seq, 0);
    let finished = simulator.finish();
    assert_eq!(finished.code, Some(0));
    assert!(finished.unexpected().is_empty());
    assert_eq!(
        finished.stderr(),
        crate::support::eof_without_plans(&["d1", "d2"]).as_bytes()
    );
}

/// The bound on the events a world keeps waiting (`hbs_sim.md` 3.1, `MAX_PENDING_EVENTS`,
/// written by hand) and one more: the rules of [`flood_model`].
const FLOOD_RULES: usize = 65_536 + 1;

/// An `ecu_a` model of [`FLOOD_RULES`] rules, each emitting one line of `uart` the moment `ign`
/// is open while `probe` is running (no delay), and one rule more before them that draws
/// 250 mA from `main` 500 ms after `probe` runs. At time 0 `probe` is disconnected and no rule
/// holds; the call or the change instant that makes `ign` open while `probe` runs gives, by
/// itself, one event more than the world keeps.
fn flood_model() -> String {
    let rule = "\n[[rule]]\nwhen = [\"ign.state == open\", \"probe.state == running\"]\nafter = \"0 s\"\nemit = { role = \"uart\", line = \"FLOOD\" }\n";
    let mut text = String::with_capacity(256 + rule.len() * FLOOD_RULES);
    text.push_str("schema = 1\n\n[[rule]]\nwhen = [\"probe.state == running\"]\nafter = \"500 ms\"\ndraw = { role = \"main\", current = \"250 mA\" }\n");
    for _ in 0..FLOOD_RULES {
        text.push_str(rule);
    }
    text
}

/// The one value of a reading's answer is `expected` (the text of its JSON string); its time is
/// returned.
fn assert_read(reply: &Message, expected: &str, case: &str) -> TimeInterval {
    let invoked: Invoked = result(reply);
    let [(_, value)] = <[_; 1]>::try_from(invoked.values).ok().unwrap();
    assert_eq!(value.value.get(), format!("\"{expected}\""), "{case}");
    value.t
}

/// A change instant that alone gives more events than the world keeps is refused, whoever
/// listens (section 22, S2-C decisions 48 item 1): with `main` on, `ign.pulse(1 s)` closes
/// `ign` and opens it again at 1 s, and `probe.go` runs `probe` meanwhile; at 500 ms the draw
/// rule of [`flood_model`] comes, and at 1 s all its emitting rules hold. Premise, with
/// `hbs_sim`: the advance to 500 ms is taken, and the next one, to 1 s, is `EventOverflow`. The
/// host answers the `sim.advance` to 2 s `rejected` within the limit `hbs.exe` waits, with no
/// subscription live and again with one that receives the lines (`uart.line`). Each time the
/// clock and the world are where they were before it: `ign` closed and `main` drawing nothing
/// at [0, 0], so the step to 500 ms that came before the overflow is undone too; then, after
/// the advance to 500 ms is taken and `main` draws 250 mA, `ign` closed at 500 ms. No message
/// is sent (`mark_seq` 0). The slips: an overflowing instant answered otherwise than
/// `rejected`, a refused advance that keeps the time or the world it reached (the draw of
/// 500 ms kept, or the block of the pulse run, so `ign` open), a message from it, a refusal
/// that depends on who listens.
#[test]
fn a_change_instant_whose_events_pass_the_bound_alone_is_refused_whoever_listens() {
    if supervised(
        "twins::a_change_instant_whose_events_pass_the_bound_alone_is_refused_whoever_listens",
    ) {
        return;
    }
    let flood = flood_model();
    let mut world = EcuRoles::new().world(&flood);
    let width = [(name("width"), Value::Quantity(seconds(1, 0)))];
    for (role, member, args) in [
        ("main", "on", &[][..]),
        ("ign", "pulse", &width[..]),
        ("probe", "go", &[][..]),
    ] {
        assert!(
            matches!(
                world.invoke(&name(role), &name(member), args),
                Ok(TwinReply::Done { .. })
            ),
            "{role}.{member}"
        );
    }
    assert_eq!(world.pending_events(), 0);
    assert_eq!(
        world.next_event_time(Nanos(2 * SECOND)),
        Some(Nanos(SECOND / 2))
    );
    world.advance(Nanos(SECOND / 2)).unwrap();
    assert_eq!(
        world.next_event_time(Nanos(2 * SECOND)),
        Some(Nanos(SECOND))
    );
    assert!(matches!(
        world.advance(Nanos(SECOND)),
        Err(SimError::EventOverflow { .. })
    ));

    let case = case_folder();
    let mut simulator = Simulator::on(&case, &ecu_a_with_model(Input::made("sim", flood)));
    let _ = endpoints(&mut simulator, &["ign", "probe", "uart", "main"]);
    for (request, case) in [
        (call("d4", "on", &[]), "main.on"),
        (
            call("d1", "pulse", &[("width", "1", Some("s"))]),
            "ign.pulse(1 s)",
        ),
        (on_twin(call("d2", "go", &[])), "probe.go"),
    ] {
        done(&simulator.send(Method::DeviceInvoke, &request), case);
    }
    let state = call("d1", "state", &[]);
    let current = call("d4", "current", &[]);
    let reply = advance_within(&mut simulator, 2 * SECOND);
    assert_rejected(&reply, "an instant over the bound, nobody listens");
    let t = assert_read(
        &simulator.send(Method::DeviceInvoke, &state),
        "closed",
        "the refused advance did not run the block of the pulse",
    );
    assert_eq!(t, at(0), "the refused advance did not move the clock");
    assert_read(
        &simulator.send(Method::DeviceInvoke, &current),
        "0",
        "the step to 500 ms before the overflow is undone",
    );
    let advanced: SimAdvanced = result(&advance_within(&mut simulator, SECOND / 2));
    assert_eq!(advanced.delivered_through_ns, SECOND / 2);
    assert_read(
        &simulator.send(Method::DeviceInvoke, &current),
        "0.25",
        "the draw comes at 500 ms",
    );

    let mut lines = line_on("d3", Some("twin"));
    lines.credit = 1;
    let subscribed: Subscribed = result(&simulator.send(Method::DeviceSubscribe, &lines));
    let reply = advance_within(&mut simulator, 2 * SECOND);
    assert_rejected(&reply, "an instant over the bound, uart.line listens");
    let t = assert_read(
        &simulator.send(Method::DeviceInvoke, &state),
        "closed",
        "the refused advance did not run the block of the pulse",
    );
    assert_eq!(
        t,
        at(SECOND / 2),
        "the refused advance did not move the clock"
    );
    let marked: Marked = result(&simulator.send(
        Method::DeviceMark,
        &Mark {
            subscription: subscribed.subscription,
        },
    ));
    assert_eq!(marked.mark_seq, 0, "no message from a refused advance");
    let finished = simulator.finish();
    assert_eq!(finished.code, Some(0));
    assert!(
        finished.unexpected().is_empty(),
        "{:?}",
        finished.unexpected()
    );
    assert_eq!(
        finished.stderr(),
        crate::support::eof_without_plans(&["d1", "d2", "d3", "d4"]).as_bytes()
    );
}

/// An entry of `device.safe` that the world does not carry out, here because its call alone
/// gives more events than the world keeps, is not commanded, while the entries before it stay
/// done and their messages go before the answer (S2-C decisions 48 item 3, 21.2, V2; finding F1
/// of the S2-N15 review). The plan of `probe` is `halt`, then `go`. Premise, with `hbs_sim`:
/// `halt` is done and emits one `halted` event; then `go` is `EventOverflow`, and `probe` stays
/// halted. The lines are written at once and stdout is read as written: the open, the plan, the
/// subscription of `probe.halted` (credit 1), the message of the `halted` event of the first
/// entry, the answer of `device.safe` with the first entry commanded and the second not, and
/// `probe.state` halted. The same `go` by `device.invoke` is the error `rejected` (section 22)
/// and changes nothing: `probe.state` is still halted. The one stderr line is the reason of the
/// entry not commanded (H49). The slips: a `device.safe` refused as a whole, one that undoes the
/// first entry (no message, `probe` disconnected), the events of an entry not taken before the
/// answer (the message after it, or under a later answer), an answer written before its
/// messages, an entry not commanded without a line on stderr.
#[test]
fn a_safe_entry_that_overflows_is_not_commanded_and_the_entries_before_it_stay_done() {
    if supervised(
        "twins::a_safe_entry_that_overflows_is_not_commanded_and_the_entries_before_it_stay_done",
    ) {
        return;
    }
    let flood = flood_model();
    let mut world = EcuRoles::new().world(&flood);
    let probe = name("probe");
    assert!(matches!(
        world.invoke(&probe, &name("halt"), &[]),
        Ok(TwinReply::Done { .. })
    ));
    let halted = world.take_events(world.pending_events());
    assert_eq!(halted.len(), 1);
    assert_eq!(halted[0].reading, name("halted"));
    assert!(matches!(
        world.invoke(&probe, &name("go"), &[]),
        Err(SimError::EventOverflow { .. })
    ));
    assert_eq!(world.pending_events(), 0);
    let Ok(TwinReply::Done { values }) = world.invoke(&probe, &name("state"), &[]) else {
        panic!("the state of probe is read");
    };
    assert_eq!(values[0].value, Value::Word(name("halted")));

    let case = case_folder();
    let args = store(
        &case.join("inputs"),
        &ecu_a_with_model(Input::made("sim", flood)),
    );
    let state = on_twin(call("d1", "state", &[]));
    let stdin = [
        request_line(Method::DeviceOpen, &opening("probe")),
        request_line(
            Method::DeviceSafePlan,
            &plan_on("d1", 1, &["halt", "go"], "twin"),
        ),
        request_line(
            Method::DeviceSubscribe,
            &Subscribe {
                device: "d1".to_owned(),
                endpoint: "twin".to_owned(),
                stream: "halted".to_owned(),
                channel: Some("twin".to_owned()),
                credit: 1,
            },
        ),
        request_line(
            Method::DeviceSafe,
            &Safe {
                device: "d1".to_owned(),
                deadline_ms: DEADLINE_MS,
            },
        ),
        request_line(Method::DeviceInvoke, &state),
        request_line(Method::DeviceInvoke, &on_twin(call("d1", "go", &[]))),
        request_line(Method::DeviceInvoke, &state),
    ]
    .concat();
    let run = run_bounded(program(), &args, &case, &stdin, PROGRAM);
    let stderr = String::from_utf8_lossy(&run.stderr).into_owned();
    assert_eq!(run.exit_code, Some(0), "{stderr}");
    let lines = written(&run.stdout);
    let raw: Vec<&str> = lines.iter().map(Message::raw).collect();
    assert_eq!(lines.len(), 8, "{raw:#?}");
    let opened: DeviceOpened = result(&lines[0]);
    assert_eq!(opened.device, "d1");
    let stored: SafePlanStored = result(&lines[1]);
    assert_eq!(stored.stored, 1);
    let subscribed: Subscribed = result(&lines[2]);
    assert_eq!(subscribed.subscription, "u1");
    // The message of the first entry, before the answer of `device.safe`.
    assert!(
        matches!(&lines[3].kind, MessageKind::Notification { method } if method == Method::DeviceEvent.as_str()),
        "{raw:#?}"
    );
    let event = Event::decode(lines[3].field("params").unwrap()).unwrap();
    assert!(event.unknown_fields.is_empty());
    let event = event.value;
    assert_eq!((event.subscription.as_str(), event.seq), ("u1", 1));
    let [item] = <[_; 1]>::try_from(event.items).ok().unwrap();
    assert_eq!(item.t, at(0));
    assert_eq!(item.clock, Known::Known(ClockName::Virtual));
    let [(_, reason)] = <[_; 1]>::try_from(item.data).ok().unwrap();
    assert_eq!(reason.value.get(), "\"request\"");
    assert_eq!(event.through.map(|through| through.ns), Some(0));
    let done_safe: SafeDone = result(&lines[4]);
    let entry = |commanded: bool| SafeChannel {
        reason: None,
        endpoint: "twin".to_owned(),
        channel: "twin".to_owned(),
        commanded,
    };
    assert_eq!(done_safe.channels[0], entry(true));
    let mut failed = done_safe.channels[1].clone();
    let reason = failed.reason.take().unwrap();
    assert_eq!(failed, entry(false));
    assert_eq!(
        reason.kind,
        Known::Known(hbs_wire::device::SafeReasonKind::WorldError)
    );
    assert!(reason.detail.unwrap().contains("65536 events"));
    assert_read(&lines[5], "halted", "the first entry stays done");
    assert_rejected(&lines[6], "probe.go, whose events pass the bound");
    assert_read(&lines[7], "halted", "the refused call changed nothing");
    assert_eq!(stderr.lines().count(), 3, "{stderr}");
    assert!(
        stderr.starts_with("hbs-sim: eof-safe d1 1 halt commanded; state: state=halted\n"),
        "{stderr}"
    );
    assert!(
        stderr.contains("eof-safe d1 2 go not commanded (world_error):"),
        "{stderr}"
    );
    assert!(stderr.ends_with("hbs-sim: eof-safe end\n"));
}

/// One argument of a call: its name, its value's text and its `as`.
fn arg(name: &str, value: &str, kind: ValueKind) -> (String, ArgValue) {
    (
        name.to_owned(),
        ArgValue {
            value: raw_json(&format!("\"{value}\"")),
            unit: None,
            kind: Some(Known::Known(kind)),
        },
    )
}

/// The address of the identity word of the `ecu_a` model and that word, `0xEC0A0001`, as the
/// `s2_flash` reference reads them (written by hand).
const IDENTITY: (&str, &str) = ("536805376", "3960078337");

/// A reading's arguments are read as the parameters that reading declares, by the rule of a
/// verb's (`hbs_sim.md` 21.1 item 3, 5.5 item 1, S2-C decisions 48 item 2, the `s2_flash`
/// reference): `probe.read32` at the identity address of the `ecu_a` model with mask
/// `0xFFFFFFFF` answers the identity word, and with mask `0xFF` its low byte, so both arguments
/// reached the world. An argument that is not a parameter of the reading, a value the
/// parameter's type does not take, and an argument to a reading without parameters
/// (`probe.state`) are refused `rejected`. The slips: a reading's arguments refused as in
/// stage 1, an argument left out or read against another member, a name or a value the reading
/// does not declare taken.
#[test]
fn a_reading_takes_the_arguments_its_parameters_declare() {
    if supervised("twins::a_reading_takes_the_arguments_its_parameters_declare") {
        return;
    }
    let case = case_folder();
    let mut simulator = Simulator::on(&case, &ecu_a());
    let _ = endpoints(&mut simulator, &["probe"]);
    let read32 = |args: Vec<(String, ArgValue)>| {
        let mut request = on_twin(call("d1", "read32", &[]));
        request.args = args
            .into_iter()
            .map(|(name, value)| (name, value.into()))
            .collect();
        request
    };
    let addr = arg("addr", IDENTITY.0, ValueKind::Address);
    for (mask, expected) in [("4294967295", IDENTITY.1), ("255", "1")] {
        let request = read32(vec![addr.clone(), arg("mask", mask, ValueKind::Int)]);
        let invoked: Invoked = result(&simulator.send(Method::DeviceInvoke, &request));
        assert_eq!(invoked.outcome, Known::Known(Outcome::Done), "mask {mask}");
        let [(_, value)] = <[_; 1]>::try_from(invoked.values).ok().unwrap();
        assert_eq!(value.value.get(), format!("\"{expected}\""), "mask {mask}");
    }
    let mut state_with_mask = on_twin(call("d1", "state", &[]));
    let (name, mask) = arg("mask", "255", ValueKind::Int);
    state_with_mask.args = vec![(name, mask.into())];
    for (case, request) in [
        (
            "an argument that is not a parameter of the reading",
            read32(vec![addr.clone(), arg("size", "4", ValueKind::Int)]),
        ),
        (
            "a value the parameter's type does not take",
            read32(vec![arg("addr", "x", ValueKind::Address)]),
        ),
        (
            "an argument to a reading without parameters",
            state_with_mask,
        ),
    ] {
        let reply = simulator.send(Method::DeviceInvoke, &request);
        assert_rejected(&reply, case);
    }
    let finished = simulator.finish();
    assert_eq!(finished.code, Some(0));
    assert_eq!(
        finished.stderr(),
        crate::support::eof_without_plans(&["d1"]).as_bytes()
    );
}

#[test]
fn debugger_state_vector_checks_both_readings_and_closes_the_twin() {
    if supervised("twins::debugger_state_vector_checks_both_readings_and_closes_the_twin") {
        return;
    }
    let case = case_folder();
    let mut simulator = Simulator::on(&case, &ecu_a());
    let opened = endpoints(&mut simulator, &["probe"]);
    assert_eq!(opened[0].type_id, "debugger@1");
    let stored: SafePlanStored =
        result(&simulator.send(Method::DeviceSafePlan, &plan_on("d1", 1, &["halt"], "twin")));
    assert_eq!(stored.stored, 1);
    let vector = include_str!("../../../../conformance/debugger@1.vectors");
    // The file's first vector, debugger_state; the file goes on with the RSP template's hand
    // bytes (rsp_hand_bytes, contract change REV-DBG-C), which this case does not run.
    let (first, _) = vector.split_once("\nend\n").unwrap();
    let body = first
        .strip_prefix("hbs-vectors 1\nvector|debugger_state|debugger@1|base|*\nhandshake|1\nopen\ncheck-open\n")
        .unwrap()
        .strip_suffix("\nclose")
        .unwrap();
    for check in body.lines().collect::<Vec<_>>().chunks(3) {
        let [action, reading, "twin"] = check else {
            panic!("incomplete vector checkpoint: {check:?}")
        };
        let verb = action.strip_prefix("invoke|verb|").unwrap();
        let name = reading.strip_prefix("invoke|reading|").unwrap();
        assert_eq!(name, "state");
        done(
            &simulator.send(Method::DeviceInvoke, &on_twin(call("d1", verb, &[]))),
            verb,
        );
        let value: Invoked =
            result(&simulator.send(Method::DeviceInvoke, &on_twin(call("d1", name, &[]))));
        assert_eq!(value.outcome, Known::Known(Outcome::Done));
        assert_eq!(value.values.len(), 1);
        assert_eq!(value.values[0].0, name);
        assert_eq!(
            value.values[0].1.origin,
            Known::Known(hbs_schema::Origin::Measured)
        );
        assert_eq!(value.values[0].1.clock, Known::Known(ClockName::Virtual));
        assert_eq!(value.values[0].1.value.get(), "\"halted\"");
    }
    let _: hbs_wire::device::Empty = result(&simulator.send(
        Method::DeviceClose,
        &hbs_wire::device::Close {
            device: "d1".into(),
        },
    ));
    let finished = simulator.finish();
    assert_eq!(finished.code, Some(0));
    assert!(finished.unexpected().is_empty());
    assert_eq!(finished.stderr(), b"hbs-sim: eof-safe end\n");
}
