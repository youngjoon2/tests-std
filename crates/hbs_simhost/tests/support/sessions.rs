//! What the bundle-B tests share (`hbs_sim.md` 26.1): the reference sessions of contract 29 split
//! into blocks (a line the host writes and the lines the simulator writes before it reads the
//! next one, `hbs_wire.md` 20.2), the inputs of the example project, and a simulator driven line
//! by line whose connection events are read on the test's own thread, so that a message is seen
//! in the order the simulator wrote it.
//!
//! Requests and notifications are sent with `hbs_rpc` as `hbs.exe` sends them; bodies are read
//! with the `hbs_wire` codec. No member name of a body is written here (design 11, rule 5).

use futures::executor::block_on;
use futures::{FutureExt, StreamExt};
use hbs_bench::fixtures::{
    TEXT_DUT_ECU_A, TEXT_DUT_RIG_A, TEXT_SIM_ECU_A, TEXT_SIM_RIG_A, digest_dut_ecu_a,
    digest_dut_rig_a, digest_sim_ecu_a, digest_sim_rig_a,
};
use hbs_catalog::fixtures::{
    TEXT_DEMO_FAN_TYPE, TEXT_STD_CAN, TEXT_STD_CONSOLE, TEXT_STD_DEBUGGER, TEXT_STD_RELAY,
    TEXT_STD_SUPPLY, digest_demo_fan_type, digest_std_can, digest_std_console, digest_std_debugger,
    digest_std_relay, digest_std_supply,
};
use hbs_rpc::{
    Connection, DevicePolicy, EndReason, Environment, Event, Events, Id, Intake, Lane, LaunchSpec,
    Message, MessageKind, PendingResponse, RawValue, Termination, connect_device,
};
use hbs_wire::Known;
use hbs_wire::device::{
    Body, Credit, ErrorKind, ErrorObject, MessageClass, Method, Subscribed, mask_transcript_line,
};
use std::collections::BTreeMap;
use std::path::Path;

use crate::support::{Input, changed, program, store};

/// The format line of a session of contract 29 (`hbs_wire.md` 20).
pub const FORMAT_B: &str = "hbs-transcript 1 bundle B";

/// How the format line of a session of bundle E starts (`hbs_wire.md`, "P3-C2"); what the session
/// shows follows.
const FORMAT_E: &str = "hbs-transcript 1 bundle E ";

/// The stage-2 sessions the simulator answers on the example project's `ecu_a`
/// (`hbs_wire.md` 20.1).
pub const ECU_A_SESSIONS: [(&str, &str); 6] = [
    (
        "sim_streams",
        include_str!("../../../../fixtures/s2/transcripts/sim_streams.transcript"),
    ),
    (
        "s1_boot",
        include_str!("../../../../fixtures/s2/transcripts/s1_boot.transcript"),
    ),
    (
        "s2_flash",
        include_str!("../../../../fixtures/s2/transcripts/s2_flash.transcript"),
    ),
    (
        "s3_cycle",
        include_str!("../../../../fixtures/s2/transcripts/s3_cycle.transcript"),
    ),
    (
        "suite",
        include_str!("../../../../fixtures/s2/transcripts/suite.transcript"),
    ),
    (
        "pair",
        include_str!("../../../../fixtures/s2/transcripts/pair.transcript"),
    ),
];

/// `demo_fan`, the session of the demo project (`hbs_wire.md` 20.1): a pack type with a pack
/// unit, so its run gives the simulator a units input (`hbs_sim.md` 18.1).
pub const DEMO_FAN: &str =
    include_str!("../../../../fixtures/s2/demo/transcripts/demo_fan.transcript");

/// The text of one of the [`ECU_A_SESSIONS`] or of [`DEMO_FAN`].
pub fn session(name: &str) -> &'static str {
    if name == "demo_fan" {
        return DEMO_FAN;
    }
    ECU_A_SESSIONS
        .iter()
        .find(|(id, _)| *id == name)
        .map(|(_, text)| *text)
        .unwrap_or_else(|| panic!("no stage-2 session {name}"))
}

/// The inputs of the run of a stage-2 session: [`rig_a`] for `demo_fan`, [`ecu_a`] for the
/// others (`hbs_wire.md` 20.1).
pub fn inputs_of(name: &str) -> Vec<Input> {
    if name == "demo_fan" { rig_a() } else { ecu_a() }
}

/// The units input of a run of the demo project (`hbs_wire.md` 20.1, 19.2): the one pack unit
/// declaration of the selected packs, `rpm` of pack `demo`, written by hand in the spelling of
/// the record header's `units`, as `encode_units` writes it, with its one line end.
pub const DEMO_UNITS: &str =
    "[{\"pack\":\"demo\",\"symbol\":\"rpm\",\"dimension\":\"demo.rotation\",\"factor\":\"1\"}]\n";

/// [`DEMO_UNITS`] as an input of kind `units`.
pub fn demo_units() -> Input {
    Input::made("units", DEMO_UNITS)
}

/// The inputs of a run on the demo project's `rig_a` (`hbs_wire.md` 20.1): one type file per
/// type its roles use (the pack type `demo.fan` and std `supply`, in the order of the roles),
/// the units input, the profile and its model.
pub fn rig_a() -> Vec<Input> {
    rig_a_with_units(Some(demo_units()))
}

/// [`rig_a`] with another units input, or none.
pub fn rig_a_with_units(units: Option<Input>) -> Vec<Input> {
    let mut inputs = vec![
        Input::fixture("type", TEXT_DEMO_FAN_TYPE, digest_demo_fan_type()),
        Input::fixture("type", TEXT_STD_SUPPLY, digest_std_supply()),
    ];
    inputs.extend(units);
    inputs.push(Input::fixture("dut", TEXT_DUT_RIG_A, digest_dut_rig_a()));
    inputs.push(Input::fixture("sim", TEXT_SIM_RIG_A, digest_sim_rig_a()));
    inputs
}

/// The inputs of a run on `ecu_a` (`hbs_wire.md` 20.1): one type file per type its roles use
/// (std `supply`, `relay`, `debugger`, `console`, `can`, in the order of the roles), the profile
/// and its model.
pub fn ecu_a() -> Vec<Input> {
    ecu_a_with_model(Input::fixture("sim", TEXT_SIM_ECU_A, digest_sim_ecu_a()))
}

/// [`ecu_a`] with another model file; the profile still names a model.
pub fn ecu_a_with_model(model: Input) -> Vec<Input> {
    vec![
        Input::fixture("type", TEXT_STD_SUPPLY, digest_std_supply()),
        Input::fixture("type", TEXT_STD_RELAY, digest_std_relay()),
        Input::fixture("type", TEXT_STD_DEBUGGER, digest_std_debugger()),
        Input::fixture("type", TEXT_STD_CONSOLE, digest_std_console()),
        Input::fixture("type", TEXT_STD_CAN, digest_std_can()),
        Input::fixture("dut", TEXT_DUT_ECU_A, digest_dut_ecu_a()),
        model,
    ]
}

/// One line a host writes and the lines the simulator writes after reading it and before
/// reading the next (`hbs_wire.md` 20.2, "끼어듦").
pub struct Block {
    /// `<file>:<line>` of the host's line.
    pub context: String,
    pub host: Message,
    /// Each with its `<file>:<line>`.
    pub adapter: Vec<(String, Message)>,
}

impl Block {
    /// The method of the host's line.
    pub fn method(&self) -> Option<Method> {
        match &self.host.kind {
            MessageKind::Request { method, .. } | MessageKind::Notification { method } => {
                Method::parse(method)
            }
            MessageKind::Response { .. } => None,
        }
    }

    /// Whether the host's line is a request.
    pub fn is_request(&self) -> bool {
        matches!(self.host.kind, MessageKind::Request { .. })
    }
}

/// The blocks of a session of bundle B or E, in order.
pub fn blocks(name: &str, text: &str) -> Vec<Block> {
    let mut lines = text.lines().enumerate();
    let format = lines.next().map(|(_, line)| line);
    assert!(
        format.is_some_and(|line| line == FORMAT_B || line.starts_with(FORMAT_E)),
        "{name}: {format:?}"
    );
    let mut all: Vec<Block> = Vec::new();
    for (index, line) in lines {
        let context = format!("{name}:{}", index + 1);
        if let Some(host) = line.strip_prefix("> ") {
            all.push(Block {
                context,
                host: Message::parse(host.as_bytes()).unwrap(),
                adapter: Vec::new(),
            });
        } else if let Some(adapter) = line.strip_prefix("< ") {
            let Some(block) = all.last_mut() else {
                panic!("{context}: a simulator line before any host line");
            };
            block
                .adapter
                .push((context, Message::parse(adapter.as_bytes()).unwrap()));
        } else {
            panic!("{context}: neither a host nor a simulator line");
        }
    }
    all
}

/// The host's lines of `blocks`, each with its line end: what a parent writes on stdin.
pub fn host_lines<'a>(blocks: impl IntoIterator<Item = &'a Block>) -> Vec<u8> {
    let mut bytes = Vec::new();
    for block in blocks {
        bytes.extend_from_slice(block.host.raw().as_bytes());
        bytes.push(b'\n');
    }
    bytes
}

/// The block of `blocks` whose host's line is the request with id `rpc:<n>`.
pub fn request(blocks: &[Block], n: u64) -> &Block {
    let id = Id::String(format!("rpc:{n}"));
    blocks
        .iter()
        .find(|block| matches!(&block.host.kind, MessageKind::Request { id: found, .. } if *found == id))
        .unwrap_or_else(|| panic!("no request rpc:{n}"))
}

/// The error kind of a reply that is an error answer.
fn error_kind(reply: &Message) -> Option<ErrorKind> {
    let body = reply.field("error")?;
    let error = ErrorObject::decode(body).unwrap().value;
    match error.data.kind {
        Known::Known(kind) => Some(kind),
        Known::Unrecognized(_) => None,
    }
}

/// Compares a line the simulator wrote with the line a reference session has there. Every
/// line is compared byte for byte after the mask (`hbs_wire.md` 9.3), except a `rejected`
/// error: its `detail` is not part of the contract (`hbs_sim.md` 22), so it is compared by its
/// id, code, message and kind, and its `detail` must be a text that is not empty (`hbs_wire.md`
/// 20.6, 20.11 item 6).
pub fn assert_line(got: &Message, expected: &Message, context: &str) {
    if error_kind(expected) == Some(ErrorKind::Rejected) {
        let (MessageKind::Response { id: got_id, .. }, MessageKind::Response { id, .. }) =
            (&got.kind, &expected.kind)
        else {
            panic!("{context}: not an answer: {}", got.raw());
        };
        assert_eq!(got_id, id, "{context}: {}", got.raw());
        let decoded = |message: &Message| {
            let Some(body) = message.field("error") else {
                panic!("{context}: not an error answer: {}", message.raw());
            };
            let received = ErrorObject::decode(body).unwrap();
            assert!(received.unknown_fields.is_empty(), "{context}");
            received.value
        };
        let (got_error, error) = (decoded(got), decoded(expected));
        assert_eq!(got_error.code, error.code, "{context}: {}", got.raw());
        assert_eq!(got_error.message, error.message, "{context}");
        assert_eq!(got_error.data.kind, error.data.kind, "{context}");
        for (which, detail) in [
            ("got", &got_error.data.detail),
            ("reference", &error.data.detail),
        ] {
            assert!(
                detail.as_ref().is_some_and(|detail| !detail.is_empty()),
                "{context}: the {which} refusal says what it did not take"
            );
        }
    } else {
        assert_eq!(
            mask_transcript_line(got.raw()).unwrap(),
            expected.raw(),
            "{context}"
        );
    }
}

/// How the replay grants credit.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Credits {
    /// Every host line as the session writes it, the credit lines included.
    AsWritten,
    /// The session's credit lines are left out; right after each subscription is answered,
    /// one `device.credit` grants it this much credit, more than the session uses. The lines
    /// the simulator writes under a left-out line then come under the host line before it.
    Ahead(u64),
}

/// A running `hbs-sim.exe` driven line by line, launched as `hbs.exe` launches it
/// (`hbs_rpc::connect_device`, an empty environment, `Cooperative`). Its connection events are
/// read on this thread, in the order they came: a stream message comes before the answer it
/// was written before (`hbs_rpc.md`, "받는 차례").
pub struct Live {
    connection: Connection,
    events: Events,
    /// Requests sent and not answered yet, by id.
    pending: BTreeMap<Id, PendingResponse>,
    /// How many requests were sent.
    sent: u64,
    /// The request `shutdown`, once it is sent.
    shutdown: Option<Id>,
    /// Whether `shutdown` was answered with its result: the simulator ends by itself from then
    /// on (`hbs_sim.md` 23).
    shut_down: bool,
    stderr: hbs_testkit::StreamedStderr,
    /// Every message the simulator wrote, masked, in the order they came.
    pub received: Vec<String>,
}

/// The end of a [`Live`] simulator.
pub struct Ended {
    pub code: Option<i64>,
    pub stderr: hbs_testkit::StreamedStderr,
    /// Every message the simulator wrote, masked, in the order they came.
    pub received: Vec<String>,
}

impl Live {
    /// Launches a simulator on the inputs, stored in a new folder `<cwd>\inputs`.
    pub fn on(cwd: &Path, inputs: &[Input]) -> Live {
        Self::on_program(cwd, inputs, program())
    }

    pub fn on_program(cwd: &Path, inputs: &[Input], executable: &Path) -> Live {
        let args = store(&cwd.join("inputs"), inputs);
        let spec = LaunchSpec {
            executable: executable.to_path_buf(),
            args,
            cwd: cwd.to_path_buf(),
            environment: Environment::ExplicitOnly(Vec::new()),
            termination: Termination::Cooperative,
        };
        // Nothing the simulator writes is dropped here: the test sees all of it.
        let policy = DevicePolicy {
            classify: |_| Intake::Normal,
            reserve: 0,
        };
        let (connection, events) = block_on(connect_device(spec, policy)).unwrap();
        Live {
            connection,
            events,
            pending: BTreeMap::new(),
            sent: 0,
            shutdown: None,
            shut_down: false,
            stderr: hbs_testkit::StreamedStderr::default(),
            received: Vec::new(),
        }
    }

    /// Sends a request with its method and params on the lane `hbs.exe` uses for it, and keeps
    /// its answer to wait for. The connection numbers the requests `rpc:1`, `rpc:2`, ... as a
    /// session does; the id is returned.
    pub fn send(&mut self, method: &str, params: Option<&RawValue>) -> Id {
        let pending = self
            .connection
            .request_in(lane(method), method, params)
            .unwrap();
        self.sent += 1;
        let id = Id::String(format!("rpc:{}", self.sent));
        if Method::parse(method) == Some(Method::Shutdown) {
            self.shutdown = Some(id.clone());
        }
        self.pending.insert(id.clone(), pending);
        id
    }

    /// Sends a request whose params are `body`.
    pub fn send_body<T: Body>(&mut self, method: Method, body: &T) -> Id {
        let params = body.encode().unwrap();
        self.send(method.as_str(), Some(&params))
    }

    /// Sends a notification on the lane `hbs.exe` uses for it and waits until it is written.
    pub fn notify(&mut self, method: &str, params: Option<&RawValue>) {
        block_on(
            self.connection
                .notify_in(lane(method), method, params)
                .unwrap(),
        )
        .unwrap();
    }

    /// Sends a notification whose params are `body`.
    pub fn notify_body<T: Body>(&mut self, method: Method, body: &T) {
        let params = body.encode().unwrap();
        self.notify(method.as_str(), Some(&params));
    }

    /// The answer to the request `id`, waited for.
    pub fn answer(&mut self, id: &Id) -> Message {
        let Some(pending) = self.pending.remove(id) else {
            panic!("no request {id:?} waits for its answer");
        };
        let reply = block_on(pending).unwrap();
        self.answered(id, &reply);
        reply
    }

    /// The answer to the request `id`, waited for at most `limit` as `hbs.exe` waits
    /// (`hbs_rpc::wait_until`). `None` when the limit passed first.
    pub fn answer_within(&mut self, id: &Id, limit: std::time::Duration) -> Option<Message> {
        let Some(mut pending) = self.pending.remove(id) else {
            panic!("no request {id:?} waits for its answer");
        };
        let reply = hbs_rpc::wait_until(&mut pending, limit).ok()?.unwrap();
        self.answered(id, &reply);
        Some(reply)
    }

    /// Keeps `reply`, the answer to the request `id`.
    fn answered(&mut self, id: &Id, reply: &Message) {
        self.received
            .push(mask_transcript_line(reply.raw()).unwrap());
        if self.shutdown.as_ref() == Some(id) && reply.field("result").is_some() {
            self.shut_down = true;
        }
    }

    /// The next message the simulator wrote on its own (a notification), waited for.
    pub fn message(&mut self) -> Message {
        loop {
            match block_on(self.events.next()) {
                Some(Event::Message(message)) => {
                    self.received
                        .push(mask_transcript_line(message.raw()).unwrap());
                    return message;
                }
                Some(event) => self.other(event),
                None => panic!("the connection ended before a message came"),
            }
        }
    }

    /// Takes the events that came without waiting, after an answer. A message among them fails:
    /// the simulator wrote it before the answer just received, where the session has none. The
    /// end of the connection fails too.
    ///
    /// After the answer to `shutdown` the simulator ends by itself (`hbs_sim.md` 23), so the end
    /// of its stdout may be among them or still come (GATE-TEST): it is waited for, and a message
    /// before it or any other end fails.
    pub fn settled(&mut self, context: &str) {
        loop {
            let next = self.events.next();
            let event = if self.shut_down {
                block_on(next)
            } else {
                match next.now_or_never() {
                    Some(event) => event,
                    None => return,
                }
            };
            match event {
                Some(Event::Message(message)) => {
                    panic!(
                        "{context}: a message the session does not have: {}",
                        message.raw()
                    )
                }
                Some(Event::Ended(EndReason::StdoutClosed)) if self.shut_down => {}
                Some(event) => self.other(event),
                None if self.shut_down => return,
                None => panic!("{context}: the connection ended"),
            }
        }
    }

    /// Closes the simulator's stdin: the end of the input, without `shutdown`.
    pub fn close_input(&self) {
        self.connection.close_stdin();
    }

    /// Waits until the simulator has exited and its end is among the connection's events.
    pub fn exited(&self) {
        block_on(self.connection.wait()).unwrap();
    }

    /// Waits until the simulator has written `count` stderr lines.
    pub fn stderr_lines(&mut self, count: usize) -> &[u8] {
        while self
            .stderr
            .uninterrupted_bytes()
            .iter()
            .filter(|byte| **byte == b'\n')
            .count()
            < count
        {
            match block_on(self.events.next()) {
                Some(Event::Message(message)) => {
                    panic!(
                        "a message while stderr lines were awaited: {}",
                        message.raw()
                    )
                }
                Some(event) => self.other(event),
                None => panic!("the connection ended before {count} stderr lines came"),
            }
        }
        self.stderr.uninterrupted_bytes()
    }

    /// A connection event that is not a message: stderr is kept, every other event fails.
    fn other(&mut self, event: Event) {
        match event {
            Event::Stderr(chunk) => self.stderr.push(&chunk),
            Event::StderrDropped(loss) => {
                assert!(!loss.overflowed);
                self.stderr.dropped(loss.bytes);
            }
            other => panic!("an event the simulator does not cause: {other:?}"),
        }
    }

    /// Closes the simulator's stdin and waits for it to exit and for every last event. The
    /// requests still waiting got no answer.
    pub fn finish(mut self) -> Ended {
        self.connection.close_stdin();
        while let Some(event) = block_on(self.events.next()) {
            match event {
                Event::Message(message) => self
                    .received
                    .push(mask_transcript_line(message.raw()).unwrap()),
                Event::Ended(_) => {}
                other => self.other(other),
            }
        }
        let exit = block_on(self.connection.wait()).unwrap();
        let loss = self.connection.stderr_loss();
        self.stderr.finish(loss.bytes, loss.overflowed);
        Ended {
            code: exit.code,
            stderr: self.stderr,
            received: self.received,
        }
    }
}

/// The lane `hbs.exe` sends a message of this method on (`hbs_wire.md` 17.1): `device.safe` on
/// the urgent lane, `device.credit` on the flow lane, every other on the normal lane.
fn lane(method: &str) -> Lane {
    match Method::parse(method).map(|method| method.class()) {
        Some(MessageClass::Urgent) => Lane::Urgent,
        Some(MessageClass::Flow) => Lane::Flow,
        _ => Lane::Normal,
    }
}

/// Replays a session line by line on a simulator launched on `inputs` (`hbs_sim.md` 26.1): each
/// host line is sent as a request or a notification, and the simulator lines under it are
/// awaited in their order and compared ([`assert_line`]); after an answer nothing else may wait
/// ([`Live::settled`]: after the answer to `shutdown`, nothing but the simulator's end).
/// A request whose answer comes under a later line (the simulator waits for credit, V4) is
/// answered there. Returns the simulator's end; every request was answered.
pub fn replay(name: &str, text: &str, inputs: &[Input], cwd: &Path, credits: Credits) -> Ended {
    let mut live = Live::on(cwd, inputs);
    let mut grouped: Vec<(&Block, Vec<&(String, Message)>)> = Vec::new();
    let all = blocks(name, text);
    for block in &all {
        let left_out =
            matches!(credits, Credits::Ahead(_)) && block.method() == Some(Method::DeviceCredit);
        match grouped.last_mut() {
            Some((_, adapter)) if left_out => adapter.extend(&block.adapter),
            _ if left_out => panic!("{}: a credit line before any request", block.context),
            _ => grouped.push((block, block.adapter.iter().collect())),
        }
    }
    for (block, adapter) in grouped {
        let params = block.host.field("params");
        let (MessageKind::Request { method, .. } | MessageKind::Notification { method }) =
            &block.host.kind
        else {
            panic!(
                "{}: a host line is a request or a notification",
                block.context
            );
        };
        if block.is_request() {
            live.send(method, params);
        } else {
            live.notify(method, params);
        }
        for (context, expected) in adapter {
            match &expected.kind {
                MessageKind::Response { id, .. } => {
                    let got = live.answer(id);
                    assert_line(&got, expected, context);
                    live.settled(context);
                    if let Credits::Ahead(credit) = credits
                        && block.method() == Some(Method::DeviceSubscribe)
                        && let Some(body) = got.field("result")
                    {
                        let subscribed: Subscribed = Subscribed::decode(body).unwrap().value;
                        live.notify_body(
                            Method::DeviceCredit,
                            &Credit {
                                subscription: subscribed.subscription,
                                credit,
                            },
                        );
                    }
                }
                _ => {
                    let got = live.message();
                    assert_line(&got, expected, context);
                }
            }
        }
    }
    assert!(live.pending.is_empty(), "{name}: every request is answered");
    live.finish()
}

/// One request line as `hbs.exe` writes it, with its line end: the first request of `method`
/// in `s3_cycle`, whose `params` are replaced by `body` as `hbs_wire` encodes it. The id stays
/// the one of that line: the envelope is `hbs_rpc`'s and is not written by hand here (design
/// 11, rule 5). The simulator answers with the id it got and looks at nothing else of it.
pub fn request_line<T: Body>(method: Method, body: &T) -> Vec<u8> {
    request_line_in(&blocks("s3_cycle", session("s3_cycle")), method, body)
}

/// [`request_line`], with the line taken from this session.
pub fn request_line_in<T: Body>(all: &[Block], method: Method, body: &T) -> Vec<u8> {
    let Some(template) = all
        .iter()
        .find(|block| block.is_request() && block.method() == Some(method))
    else {
        panic!("the session has no request {}", method.as_str());
    };
    let params = template.host.field("params").unwrap();
    let encoded = body.encode().unwrap();
    let mut line = changed(template.host.raw(), params.get(), encoded.get()).into_bytes();
    line.push(b'\n');
    line
}

/// The lines a simulator wrote on stdout, each parsed with `hbs_rpc`. Every line ends with a
/// line end.
pub fn written(stdout: &[u8]) -> Vec<Message> {
    let text = std::str::from_utf8(stdout).unwrap();
    assert!(
        text.is_empty() || text.ends_with('\n'),
        "stdout ends with a line end: {text:?}"
    );
    text.lines()
        .map(|line| Message::parse(line.as_bytes()).unwrap())
        .collect()
}

/// The simulator lines of a session, in their order.
pub fn adapter_lines(blocks: &[Block]) -> Vec<String> {
    blocks
        .iter()
        .flat_map(|block| block.adapter.iter().map(|(_, line)| line.raw().to_owned()))
        .collect()
}
