//! Package P3-N2S: the simulator host runs the sessions and the aggregate readings of bundle E
//! (`hbs_wire.md`, "P3-C2" and its V7 and V8; `hbs_sim.md`, "P3-N2S") on one role `bus` of the
//! hand type `rig.bus@1`, or on that type with a few lines more.

use hbs_catalog::fixtures::TEXT_RIG_BUS;
use hbs_catalog::session::SessionState;
use hbs_files::{digest, registry_digest};
use hbs_rpc::{Message, MessageKind};
use hbs_schema::{ClockName, Name, Nanos, TimeInterval, TypeId};
use hbs_testkit::run_bounded;
use hbs_wire::Known;
use hbs_wire::device::{
    ArgValue, Body, Close, DeviceOpened, Empty, ErrorKind, Event, Invoke, Invoked, Method, Outcome,
    Safe, SafeDone, SafePlan, SafePlanEntry, SafePlanStored, SimAdvance, SimAdvanced, Subscribe,
    ValueKind,
};
use hbs_wire::session::{
    ArgSlot, SafeSession, SecretMarker, SessionEvent, SessionRead, SessionReply, SessionStart,
    SessionStop, SessionUpdate,
};

use crate::support::sessions::{
    Credits, adapter_lines, blocks, replay, request_line, request_line_in, written,
};
use crate::support::{
    DEADLINE_MS, Input, PROGRAM, Simulator, assert_error, assert_rejected, case_folder, changed,
    opening, program, raw_json, result, store, supervised,
};

/// The hand session of bundle E (`hbs_wire.md`, "P3-C2").
const TRANSCRIPT: &str = include_str!("../../../../fixtures/s15/bundle_e/session.transcript");

const PROFILE: &str = "schema = 1\nname = \"rig\"\n\n[role.bus]\ntype = \"rig.bus\"\n";

/// The inputs of a run on one role `bus` of the type file `text`, without a model.
fn rig(text: &str) -> Vec<Input> {
    vec![Input::made("type", text), Input::made("dut", PROFILE)]
}

/// The hand type with more lines: the twin also serves the session the device keeps going
/// (`profile`, 100 ms long) and the verb that stops it, and `burst` takes an update.
fn device_rig() -> String {
    let text = changed(
        TEXT_RIG_BUS,
        "max_live = 2\n",
        "max_live = 2\nupdate = [\"period\"]\n",
    );
    let text = changed(
        &text,
        "groups = [\"cyclic\", \"stats\"]",
        "groups = [\"cyclic\", \"replay\", \"stats\"]",
    );
    format!(
        "{text}\n[twin.verb.replay_abort]\nset = {{}}\n[twin.session.profile]\nlasts = \"100 ms\"\n"
    )
}

fn value(text: &str, unit: Option<&str>, kind: Option<ValueKind>) -> ArgSlot {
    ArgSlot::Value(ArgValue {
        value: raw_json(&format!("\"{text}\"")),
        unit: unit.map(str::to_owned),
        kind: kind.map(Known::Known),
    })
}

fn int(value_text: &str) -> ArgSlot {
    value(value_text, None, Some(ValueKind::Int))
}

fn ms(value_text: &str) -> ArgSlot {
    value(value_text, Some("ms"), None)
}

type Args<'a> = &'a [(&'a str, ArgSlot)];

fn named(args: Args<'_>) -> Vec<(String, ArgSlot)> {
    args.iter()
        .map(|(name, value)| ((*name).to_owned(), value.clone()))
        .collect()
}

fn start(session: &str, id: &str, args: Args<'_>) -> SessionStart {
    SessionStart {
        device: "d1".to_owned(),
        endpoint: "twin".to_owned(),
        call: "c1".to_owned(),
        session: session.to_owned(),
        session_id: id.to_owned(),
        channel: Some("twin".to_owned()),
        args: named(args),
        deadline_ms: DEADLINE_MS,
        artifact_dir: None,
    }
}

fn periodic(id: &str, frame: &str, period: &str) -> SessionStart {
    start(
        "periodic",
        id,
        &[
            ("id", int(frame)),
            ("data", value("01", None, Some(ValueKind::Bytes))),
            ("period", ms(period)),
        ],
    )
}

fn burst(id: &str, period: &str, length: &str) -> SessionStart {
    start(
        "burst",
        id,
        &[
            ("id", int("1")),
            ("period", ms(period)),
            ("length", ms(length)),
        ],
    )
}

fn profile(id: &str) -> SessionStart {
    start(
        "profile",
        id,
        &[("file", value("ramp.csv", None, Some(ValueKind::Path)))],
    )
}

fn update(id: &str, args: Args<'_>) -> SessionUpdate {
    SessionUpdate {
        device: "d1".to_owned(),
        call: "c1".to_owned(),
        session_id: id.to_owned(),
        args: named(args),
        deadline_ms: DEADLINE_MS,
    }
}

fn read(id: &str) -> SessionRead {
    SessionRead {
        device: "d1".to_owned(),
        call: "c1".to_owned(),
        session_id: id.to_owned(),
        deadline_ms: DEADLINE_MS,
    }
}

fn stop(id: &str) -> SessionStop {
    SessionStop {
        device: "d1".to_owned(),
        call: "c1".to_owned(),
        session_id: id.to_owned(),
        deadline_ms: DEADLINE_MS,
    }
}

fn invoke(member: &str, args: Args<'_>) -> Invoke {
    Invoke {
        device: "d1".to_owned(),
        endpoint: "twin".to_owned(),
        call: "c1".to_owned(),
        verb: member.to_owned(),
        channel: Some("twin".to_owned()),
        args: named(args),
        deadline_ms: DEADLINE_MS,
        artifact_dir: None,
    }
}

/// A plan of these entries: (target, the id of a session entry, the delay).
fn plan(revision: u64, entries: &[(&str, Option<&str>, u64)]) -> SafePlan {
    SafePlan {
        device: "d1".to_owned(),
        revision,
        plan: entries
            .iter()
            .map(|(target, session, delay_ms)| SafePlanEntry {
                endpoint: "twin".to_owned(),
                channel: "twin".to_owned(),
                target: (*target).to_owned(),
                delay_ms: *delay_ms,
                grace_ms: 0,
                session_id: session.map(str::to_owned),
            })
            .collect(),
    }
}

fn safe() -> Safe {
    Safe {
        device: "d1".to_owned(),
        deadline_ms: DEADLINE_MS,
    }
}

/// The reply of a call that ended in this state and gave no field.
fn ended(state: SessionState) -> SessionReply {
    SessionReply {
        outcome: Known::Known(Outcome::Done),
        state: Known::Known(state),
        values: None,
        artifacts: None,
    }
}

fn state_of(reply: &Message) -> Known<SessionState> {
    let reply: SessionReply = result(reply);
    assert_eq!(reply.outcome, Known::Known(Outcome::Done));
    reply.state
}

fn safe_session(id: &str, commanded: bool, state: SessionState) -> SafeSession {
    SafeSession {
        session_id: id.to_owned(),
        commanded,
        state: Known::Known(state),
        reason: None,
    }
}

/// `device.safe`: what it answered for each verb entry and each session entry.
fn made_safe(simulator: &mut Simulator) -> (Vec<bool>, Option<Vec<SafeSession>>) {
    let done: SafeDone = result(&simulator.send(Method::DeviceSafe, &safe()));
    for channel in &done.channels {
        assert_eq!(
            (channel.endpoint.as_str(), channel.channel.as_str()),
            ("twin", "twin")
        );
        assert_eq!(channel.reason, None);
    }
    (
        done.channels.iter().map(|entry| entry.commanded).collect(),
        done.sessions,
    )
}

/// A simulator on `text` whose `bus` is open as `d1`.
fn opened(text: &str) -> Simulator {
    let mut simulator = Simulator::on(&case_folder(), &rig(text));
    let _: DeviceOpened = result(&simulator.send(Method::DeviceOpen, &opening("bus")));
    simulator
}

fn advance(simulator: &mut Simulator, to_ns: u64) -> u64 {
    let advanced: SimAdvanced = result(&simulator.send(Method::SimAdvance, &SimAdvance { to_ns }));
    advanced.delivered_through_ns
}

const MS: u64 = 1_000_000;

/// The hand session, line by line. Catches any byte of a session's answers, of an aggregate's
/// basis, of the event of a session that ends by itself and the early stop of that advance, of
/// the answer of a safe that stops a session, and a plan with a session entry refused.
#[test]
fn the_hand_session_of_bundle_e() {
    if supervised("bundle_e::sessions::the_hand_session_of_bundle_e") {
        return;
    }
    let types = [(
        TypeId::parse("rig.bus@1").unwrap(),
        digest(TEXT_RIG_BUS.as_bytes()),
    )];
    let text = TRANSCRIPT.replace("@HASH@", registry_digest(&types).hex());
    let ended = replay(
        "session",
        &text,
        &rig(TEXT_RIG_BUS),
        &case_folder(),
        Credits::AsWritten,
    );
    assert_eq!(ended.code, Some(0), "{}", ended.stderr);
    ended.stderr.assert_bytes("");
    assert_eq!(ended.received, adapter_lines(&blocks("session", &text)));
}

/// Two sessions end by themselves at 12 ms, where a third ticks and its frame is subscribed. The
/// advance stops there and the lines on stdout are the two events in the order of the starts, the
/// frame, the answer (V7, V8). The next advance tells none of it again; the requests that come
/// after answer the end, the update too. Catches an advance that passes an end, an end told twice
/// or at another time, an event after the frame of its instant or after the answer, an event that
/// waits for a subscription's credit (there is credit for one message), and a late update answered
/// with the twin's refusal.
#[test]
fn sessions_that_end_by_themselves_are_told_once_at_that_instant_before_its_stream() {
    if supervised(
        "bundle_e::sessions::sessions_that_end_by_themselves_are_told_once_at_that_instant_before_its_stream",
    ) {
        return;
    }
    let stdin = [
        line(Method::DeviceOpen, &opening("bus")),
        line(Method::DeviceSessionStart, &burst("r1", "5", "12")),
        line(Method::DeviceSessionStart, &periodic("r2", "2", "12")),
        line(Method::DeviceSessionStart, &burst("r3", "4", "12")),
        line(Method::SimAdvance, &SimAdvance { to_ns: 11 * MS }),
        request_line(
            Method::DeviceSubscribe,
            &Subscribe {
                device: "d1".to_owned(),
                endpoint: "twin".to_owned(),
                stream: "frame".to_owned(),
                channel: Some("twin".to_owned()),
                credit: 1,
            },
        ),
        line(Method::SimAdvance, &SimAdvance { to_ns: 1000 * MS }),
        line(Method::SimAdvance, &SimAdvance { to_ns: 20 * MS }),
        line(
            Method::DeviceSessionUpdate,
            &update("r1", &[("period", ms("6"))]),
        ),
        line(
            Method::DeviceSessionUpdate,
            &update("r1", &[("length", ms("6"))]),
        ),
        line(Method::DeviceSessionRead, &read("r3")),
        line(Method::DeviceSessionStop, &stop("r3")),
        line(Method::DeviceSessionRead, &read("r2")),
    ]
    .concat();
    let cwd = case_folder();
    let args = store(&cwd.join("inputs"), &rig(&device_rig()));
    let run = run_bounded(program(), &args, &cwd, &stdin, PROGRAM);
    assert_eq!(run.exit_code, Some(0));
    let lines = written(&run.stdout);
    let kinds: Vec<String> = lines
        .iter()
        .map(|line| match &line.kind {
            MessageKind::Notification { method } => method.clone(),
            MessageKind::Response { is_error, .. } => format!("error {is_error}"),
            MessageKind::Request { method, .. } => panic!("a request {method}"),
        })
        .collect();
    let answer = "error false".to_owned();
    let told = Method::DeviceSessionEvent.as_str().to_owned();
    let mut expected = vec![answer.clone(); 6];
    expected.extend([
        told.clone(),
        told,
        Method::DeviceEvent.as_str().to_owned(),
        answer.clone(),
        answer.clone(),
        answer.clone(),
        "error true".to_owned(),
        answer.clone(),
        answer.clone(),
        answer,
    ]);
    assert_eq!(kinds, expected);
    let end = TimeInterval {
        earliest: Some(Nanos(12 * MS)),
        latest: Nanos(12 * MS),
    };
    for (line, id) in lines[6..8].iter().zip(["r1", "r3"]) {
        let event = SessionEvent::decode(line.field("params").unwrap()).unwrap();
        assert!(event.unknown_fields.is_empty());
        assert_eq!(
            event.value,
            SessionEvent {
                device: "d1".to_owned(),
                session_id: id.to_owned(),
                seq: 1,
                state: Known::Known(SessionState::Finished),
                t: end,
                clock: Known::Known(ClockName::Virtual),
                detail: None,
            }
        );
    }
    let frame = Event::decode(lines[8].field("params").unwrap()).unwrap();
    assert_eq!(frame.value.items.len(), 1, "the ended sessions do not tick");
    assert_eq!(frame.value.items[0].t, end);
    for (line, through) in [(4, 11), (9, 12), (10, 20)] {
        let advanced: SimAdvanced = result(&lines[line]);
        assert_eq!(advanced.delivered_through_ns, through * MS, "line {line}");
    }
    let finished = ended(SessionState::Finished);
    assert_eq!(result::<SessionReply>(&lines[11]), finished, "the update");
    assert_rejected(&lines[12], "an update of what the session does not update");
    assert_eq!(result::<SessionReply>(&lines[13]), finished, "the read");
    assert_eq!(result::<SessionReply>(&lines[14]), finished, "the stop");
    assert_eq!(state_of(&lines[15]), Known::Known(SessionState::Running));
}

/// A request line of a method the hand session holds.
fn line<T: Body>(method: Method, body: &T) -> Vec<u8> {
    request_line_in(&blocks("session", TRANSCRIPT), method, body)
}

/// A safe stops what the plan names and runs, the sessions first (the verb that stops the
/// device's sessions would leave `profile` nothing to command), and answers for each: an id no
/// start gave is `unknown`, an ended one its end. The channel with two verb entries stands twice.
/// After it nothing ticks or ends by itself, and the stop of a session that was stopped answers
/// so. A plan with another delay runs in the order of the delays and answers in its own. Catches
/// a session left running, a made-up `stopped`, a channel folded into one element, sessions or
/// channels answered in the order they ran, and a stopped session that still sends its event.
#[test]
fn a_safe_stops_the_sessions_of_its_plan_and_answers_for_every_entry() {
    if supervised(
        "bundle_e::sessions::a_safe_stops_the_sessions_of_its_plan_and_answers_for_every_entry",
    ) {
        return;
    }
    let mut simulator = opened(&device_rig());
    let entries = [
        ("profile", Some("r1"), 0),
        ("burst", Some("r9"), 0),
        ("periodic", Some("r2"), 0),
        ("replay_abort", None, 0),
        ("bus_off", None, 0),
    ];
    let stored: SafePlanStored =
        result(&simulator.send(Method::DeviceSafePlan, &plan(1, &entries)));
    assert_eq!(stored.stored, 1, "before any of its sessions is started");
    for started in [profile("r1"), periodic("r2", "2", "10")] {
        let reply = simulator.send(Method::DeviceSessionStart, &started);
        assert_eq!(state_of(&reply), Known::Known(SessionState::Running));
    }
    assert_eq!(advance(&mut simulator, 15 * MS), 15 * MS);
    let (unknown, stopped) = (SessionState::Unknown, SessionState::Stopped);
    assert_eq!(
        made_safe(&mut simulator),
        (
            vec![true, true],
            Some(vec![
                safe_session("r1", true, stopped),
                safe_session("r9", false, unknown),
                safe_session("r2", true, stopped),
            ])
        )
    );
    assert_eq!(
        made_safe(&mut simulator),
        (
            vec![true, true],
            Some(vec![
                safe_session("r1", false, stopped),
                safe_session("r9", false, unknown),
                safe_session("r2", false, stopped),
            ])
        )
    );
    assert_eq!(advance(&mut simulator, 200 * MS), 200 * MS);
    let frames: Invoked = result(&simulator.send(
        Method::DeviceInvoke,
        &invoke("rate", &[("id", int("2")), ("window", ms("200"))]),
    ));
    assert_eq!(frames.basis.unwrap().samples, 1, "the tick at 10 ms");
    for id in ["r1", "r2"] {
        let reply: SessionReply = result(&simulator.send(Method::DeviceSessionStop, &stop(id)));
        assert_eq!(reply, ended(stopped), "{id}");
    }

    // The verb runs first here, so it is what stops the session.
    let _: SafePlanStored = result(&simulator.send(
        Method::DeviceSafePlan,
        &plan(2, &[("profile", Some("r3"), 10), ("replay_abort", None, 0)]),
    ));
    let reply = simulator.send(Method::DeviceSessionStart, &profile("r3"));
    assert_eq!(state_of(&reply), Known::Known(SessionState::Running));
    assert_eq!(
        made_safe(&mut simulator),
        (vec![true], Some(vec![safe_session("r3", false, stopped)]))
    );
    let _: SafePlanStored =
        result(&simulator.send(Method::DeviceSafePlan, &plan(3, &[("bus_off", None, 0)])));
    assert_eq!(made_safe(&mut simulator), (vec![true], None));
    assert!(simulator.finish().unexpected().is_empty());
}

/// At the end of stdin the stored plan stops the sessions, and each session entry has its line.
/// Catches a session entry left out of the lines, or taken for a verb.
#[test]
fn the_end_of_stdin_stops_the_sessions_of_the_stored_plan() {
    if supervised("bundle_e::sessions::the_end_of_stdin_stops_the_sessions_of_the_stored_plan") {
        return;
    }
    let mut simulator = opened(&device_rig());
    let entries = [
        ("periodic", Some("r1"), 0),
        ("burst", Some("r2"), 0),
        ("periodic", Some("r3"), 0),
        ("profile", Some("r4"), 0),
        ("replay_abort", None, 0),
        ("bus_off", None, 0),
    ];
    let _: SafePlanStored = result(&simulator.send(Method::DeviceSafePlan, &plan(1, &entries)));
    for started in [
        periodic("r1", "1", "10"),
        burst("r2", "5", "12"),
        profile("r4"),
    ] {
        let reply = simulator.send(Method::DeviceSessionStart, &started);
        assert_eq!(state_of(&reply), Known::Known(SessionState::Running));
    }
    assert_eq!(advance(&mut simulator, 50 * MS), 12 * MS);
    let finished = simulator.finish();
    assert_eq!(finished.code, Some(0));
    assert_eq!(
        String::from_utf8_lossy(finished.stderr()),
        "hbs-sim: eof-safe d1 1 session r1 stopped\n\
         hbs-sim: eof-safe d1 2 session r2 not live finished\n\
         hbs-sim: eof-safe d1 3 session r3 not live unknown\n\
         hbs-sim: eof-safe d1 4 session r4 stopped\n\
         hbs-sim: eof-safe d1 5 replay_abort commanded\n\
         hbs-sim: eof-safe d1 6 bus_off commanded; state: state=off\n\
         hbs-sim: eof-safe end\n"
    );
}

/// The verb that stops the device's sessions stops them without an event (a request did it), and
/// closing a device stops its sessions: their end is not told and stops no advance. Catches an
/// event after a close, which loses the host its connection (`hbs_link.md`, "P3-C2A", SE4).
#[test]
fn a_stopping_verb_and_a_close_end_sessions_without_an_event() {
    if supervised("bundle_e::sessions::a_stopping_verb_and_a_close_end_sessions_without_an_event") {
        return;
    }
    let mut simulator = opened(&device_rig());
    for started in [profile("r1"), burst("r2", "5", "12")] {
        let reply = simulator.send(Method::DeviceSessionStart, &started);
        assert_eq!(state_of(&reply), Known::Known(SessionState::Running));
    }
    let _: Invoked = result(&simulator.send(Method::DeviceInvoke, &invoke("replay_abort", &[])));
    let reply: SessionReply = result(&simulator.send(Method::DeviceSessionRead, &read("r1")));
    assert_eq!(reply, ended(SessionState::Stopped));
    let close = Close {
        device: "d1".to_owned(),
    };
    let _: Empty = result(&simulator.send(Method::DeviceClose, &close));
    assert_eq!(advance(&mut simulator, 500 * MS), 500 * MS);
    assert!(simulator.finish().unexpected().is_empty());
}

/// What is refused before a session is touched: an undeclared session and one the twin does not
/// serve (`unsupported`), another endpoint, channel or a folder, an id of this device started
/// before (ended or not), arguments that do not fit, one session more than may live, and an id
/// that is not known. A plan whose session entry names no session is not stored. Catches a
/// session started under a name that is taken, and a refusal that starts or changes something.
#[test]
fn what_no_session_takes_is_refused_and_changes_nothing() {
    if supervised("bundle_e::sessions::what_no_session_takes_is_refused_and_changes_nothing") {
        return;
    }
    let mut simulator = opened(TEXT_RIG_BUS);
    for session in ["nothing", "send", "Not a name"] {
        let reply = simulator.send(Method::DeviceSessionStart, &start(session, "r1", &[]));
        assert_error(&reply, ErrorKind::Unsupported, session);
    }
    let reply = simulator.send(Method::DeviceSessionStart, &profile("r1"));
    assert_error(&reply, ErrorKind::Unsupported, "the twin does not serve it");
    let good = periodic("r1", "1", "10");
    let mut endpoint = good.clone();
    endpoint.endpoint = "e1".to_owned();
    let mut channel = good.clone();
    channel.channel = None;
    let mut folder = good.clone();
    folder.artifact_dir = Some(r"C:\EXAMPLE\c1".to_owned());
    let mut marker = good.clone();
    marker.args[0].1 = ArgSlot::Marker(SecretMarker::Stored(Name::new("diag_key").unwrap()));
    let mut missing = good.clone();
    missing.args.pop();
    let outside = periodic("r1", "1", "20000");
    for refused in [endpoint, channel, folder, marker, missing, outside] {
        let reply = simulator.send(Method::DeviceSessionStart, &refused);
        assert_rejected(&reply, &format!("{refused:?}"));
    }
    // No refusal took the id.
    let reply = simulator.send(Method::DeviceSessionStart, &good);
    assert_eq!(state_of(&reply), Known::Known(SessionState::Running));
    let reply = simulator.send(Method::DeviceSessionStart, &good);
    assert_rejected(&reply, "an id that runs");
    for id in ["b1", "b2"] {
        let reply = simulator.send(Method::DeviceSessionStart, &burst(id, "5", "12"));
        assert_eq!(state_of(&reply), Known::Known(SessionState::Running));
    }
    let reply = simulator.send(Method::DeviceSessionStart, &burst("b3", "5", "12"));
    assert_rejected(&reply, "as many as may live run");
    for (args, case) in [
        ([("id", int("2"))], "not updated"),
        ([("period", ms("20000"))], "outside its range"),
        ([("nothing", ms("1"))], "no argument"),
    ] {
        let reply = simulator.send(Method::DeviceSessionUpdate, &update("r1", &args));
        assert_rejected(&reply, case);
    }
    let reply = simulator.send(Method::DeviceSessionUpdate, &update("b3", &[]));
    assert_rejected(&reply, "an unknown id is not updated");
    let reply = simulator.send(Method::DeviceSessionRead, &read("b3"));
    assert_rejected(&reply, "an unknown id is not read");
    let reply = simulator.send(Method::DeviceSessionStop, &stop("b3"));
    assert_rejected(&reply, "an unknown id is not stopped");
    let reply = simulator.send(Method::DeviceSessionStop, &stop("r1"));
    assert_eq!(state_of(&reply), Known::Known(SessionState::Stopped));
    let reply = simulator.send(Method::DeviceSessionStart, &good);
    assert_rejected(&reply, "an id that ended");
    for target in ["bus_off", "nothing", "Not a name"] {
        let refused = plan(1, &[(target, Some("r1"), 0)]);
        assert_rejected(&simulator.send(Method::DeviceSafePlan, &refused), target);
    }
    let refused = plan(1, &[("periodic", None, 0)]);
    let reply = simulator.send(Method::DeviceSafePlan, &refused);
    assert_rejected(&reply, "a session is no verb");
    assert_rejected(&simulator.send(Method::DeviceSafe, &safe()), "no plan");
    assert_eq!(simulator.finish().code, Some(0));
}

/// A verb's secret argument is taken by its marker, whichever of the two it is; it is needed, and
/// a value in its place is refused without being repeated. Catches a marker refused, a secret
/// left out, and the letters of a value in an error answer.
#[test]
fn a_verb_takes_a_secret_by_its_marker_only() {
    if supervised("bundle_e::sessions::a_verb_takes_a_secret_by_its_marker_only") {
        return;
    }
    let text = format!("{TEXT_RIG_BUS}\n[twin.verb.unlock]\nset = {{}}\n");
    let mut simulator = opened(&text);
    for marker in [
        SecretMarker::Stored(Name::new("diag_key").unwrap()),
        SecretMarker::Sensitive {
            role: Name::new("bus").unwrap(),
            reading: Name::new("seed").unwrap(),
        },
    ] {
        let call = invoke("unlock", &[("key", ArgSlot::Marker(marker))]);
        let done: Invoked = result(&simulator.send(Method::DeviceInvoke, &call));
        assert_eq!(done.outcome, Known::Known(Outcome::Done));
    }
    let reply = simulator.send(Method::DeviceInvoke, &invoke("unlock", &[]));
    assert_rejected(&reply, "no secret");
    let letters = value("EXAMPLE-KEY-0001", None, Some(ValueKind::Text));
    let reply = simulator.send(Method::DeviceInvoke, &invoke("unlock", &[("key", letters)]));
    assert_rejected(&reply, "a secret's value");
    assert!(!reply.raw().contains("EXAMPLE"), "{}", reply.raw());
    assert_eq!(simulator.finish().code, Some(0));
}

/// An aggregate whose values cannot be compared (they are too far apart for exact arithmetic) is
/// `failed`, with no value and no basis; one the twin refuses (a window outside its range) is an
/// error. Catches a value made up for it and the failure told as a refusal.
#[test]
fn an_aggregate_the_world_cannot_compute_is_failed_without_a_value() {
    if supervised(
        "bundle_e::sessions::an_aggregate_the_world_cannot_compute_is_failed_without_a_value",
    ) {
        return;
    }
    let text = changed(
        TEXT_RIG_BUS,
        "[verb.bus_off]\n",
        "[verb.drive]\neffect = \"stimulate\"\n[verb.drive.param.id]\ntype = \"int\"\n[verb.drive.param.level]\ntype = \"frequency\"\n\n[verb.bus_off]\n",
    );
    let text = changed(
        &text,
        "[reading.frame.field.dlc]\ntype = \"int\"\n",
        "[reading.frame.field.dlc]\ntype = \"int\"\n[reading.frame.field.level]\nunit = \"kHz\"\n",
    );
    let text = changed(
        &text,
        "[group.stats.reading.rate.field.max_dlc]\ntype = \"int\"\n",
        "[group.stats.reading.rate.field.max_dlc]\nunit = \"kHz\"\n",
    );
    let text = changed(&text, "field = \"dlc\" }", "field = \"level\" }");
    let text = changed(
        &text,
        "[twin.verb.bus_off]\n",
        "[twin.verb.drive]\nset = {}\nemit = { frame = { id = \"{id}\", level = \"{level}\" } }\n[twin.verb.bus_off]\n",
    );
    let mut simulator = opened(&text);
    let rate = |window: &str| invoke("rate", &[("id", int("1")), ("window", ms(window))]);
    let drive = |text: &str| {
        let level = value(text, Some("kHz"), None);
        invoke("drive", &[("id", int("1")), ("level", level)])
    };
    let _: Invoked = result(&simulator.send(Method::DeviceInvoke, &drive("1")));
    let one: Invoked = result(&simulator.send(Method::DeviceInvoke, &rate("10")));
    assert_eq!(one.outcome, Known::Known(Outcome::Done));
    assert_eq!(one.basis.unwrap().samples, 1);
    let most = i128::MAX.to_string();
    let _: Invoked = result(&simulator.send(Method::DeviceInvoke, &drive(&most)));
    let failed: Invoked = result(&simulator.send(Method::DeviceInvoke, &rate("10")));
    assert_eq!(
        failed,
        Invoked {
            outcome: Known::Known(Outcome::Failed),
            values: Vec::new(),
            basis: None,
            artifacts: None,
        }
    );
    let reply = simulator.send(Method::DeviceInvoke, &rate("1"));
    assert_rejected(&reply, "a window outside its range");
    assert_eq!(simulator.finish().code, Some(0));
}
