//! What the tests of this crate share: the reference transcripts the real simulator answers,
//! split into exchanges with the `hbs_rpc` message parser (contract 10); the input store; and
//! a simulator launched as `hbs.exe` launches it.
//!
//! Nothing in this crate writes a member name of a bundle-A body as text: the field names live
//! only in `hbs_wire` (design 11, rule 5). Requests are built as typed `hbs_wire` bodies and
//! encoded with its codec; replies are read with the same codec. The envelope (`params`,
//! `result`, `error`) is `hbs_rpc`'s.

pub mod sessions;

use futures::StreamExt;
use futures::executor::block_on;
use hbs_bench::fixtures::{
    TEXT_DUT_BOARD_A, TEXT_DUT_BOARD_A_FOREIGN, TEXT_SIM_BOARD_A, TEXT_SIM_BOARD_A_FOREIGN,
    digest_dut_board_a, digest_dut_board_a_foreign, digest_sim_board_a, digest_sim_board_a_foreign,
};
use hbs_catalog::fixtures::{TEXT_STD_SUPPLY, TEXT_SUPPLY_V1, digest_std_supply, digest_supply_v1};
use hbs_rpc::{
    Connection, DevicePolicy, Environment, Event, Intake, Lane, LaunchSpec, Message, MessageKind,
    RawValue, StderrCapture, Termination, connect_device_capturing_stderr, wait_until,
};
use hbs_schema::Digest;
use hbs_testkit::{Limits, Role, supervise};
use hbs_wire::device::{
    ArgValue, Body, DeviceOpen, ErrorKind, ErrorObject, Initialize, Invoke, MessageClass, Method,
    OpenMode, SafePlan, SafePlanEntry,
};
use hbs_wire::{Known, RawJson};
use std::ffi::OsString;
use std::fs;
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// The sessions `hbs-sim.exe` itself answers among the re-issued stage-1 scenarios
/// (`hbs_wire.md` 21.1, 21.3): the five real-simulator sessions and `a_sim_faults`, on the
/// stage-2 `supply.type.toml` and the stage-1 profiles. `a_peer_faults` and `a_sim_lost` are
/// answered by the replay peer. They replace the stage-1 references of `fixtures/s1/transcripts/`
/// in this crate's tests (plan W-5): the stage-1 `sim_faults` holds a `device.subscribe` that
/// is a method of bundle B now, and the type set of the stage-1 handshakes is not the product's
/// once the std pack grows (R-6).
pub const SIMULATOR: [(&str, &str); 6] = [
    (
        "a_pass",
        include_str!("../../../../fixtures/s2/transcripts/a_pass.transcript"),
    ),
    (
        "a_fail_current",
        include_str!("../../../../fixtures/s2/transcripts/a_fail_current.transcript"),
    ),
    (
        "a_fail_teardown",
        include_str!("../../../../fixtures/s2/transcripts/a_fail_teardown.transcript"),
    ),
    (
        "a_foreign_setpoint",
        include_str!("../../../../fixtures/s2/transcripts/a_foreign_setpoint.transcript"),
    ),
    (
        "a_no_verdict",
        include_str!("../../../../fixtures/s2/transcripts/a_no_verdict.transcript"),
    ),
    (
        "a_sim_faults",
        include_str!("../../../../fixtures/s2/transcripts/a_sim_faults.transcript"),
    ),
];

/// The text of one of the [`SIMULATOR`] sessions.
pub fn transcript(name: &str) -> &'static str {
    SIMULATOR
        .iter()
        .find(|(id, _)| *id == name)
        .map(|(_, text)| *text)
        .unwrap_or_else(|| panic!("no simulator transcript {name}"))
}

/// One request of a session and the reply line under it.
pub struct Exchange {
    /// `<file>:<line of the request>`, for messages.
    pub context: String,
    /// The method of the request, as the envelope gives it.
    pub method: String,
    pub request: Message,
    pub reply: Message,
}

impl Exchange {
    /// Whether the reply is an error reply (the envelope's kind, `hbs_rpc`).
    pub fn is_error(&self) -> bool {
        matches!(
            self.reply.kind,
            MessageKind::Response { is_error: true, .. }
        )
    }

    /// The `params` of the request.
    pub fn params(&self) -> Option<&RawValue> {
        self.request.field("params")
    }
}

/// The exchanges of one re-issued session, in order. Every request has exactly one reply
/// under it in the sessions the simulator answers. The format line is bundle B's, and the
/// session has no message of bundle B (`hbs_wire.md` 21.1 item 1).
pub fn exchanges(name: &str, text: &str) -> Vec<Exchange> {
    let mut lines = text.lines().enumerate();
    let format = lines.next().map(|(_, line)| line);
    assert_eq!(format, Some(sessions::FORMAT_B), "{name}");
    let mut all = Vec::new();
    while let Some((index, line)) = lines.next() {
        let context = format!("{name}:{}", index + 1);
        let request = line
            .strip_prefix("> ")
            .unwrap_or_else(|| panic!("{context}: a request line"));
        let Some((_, reply)) = lines.next() else {
            panic!("{context}: no reply under the request");
        };
        let reply = reply
            .strip_prefix("< ")
            .unwrap_or_else(|| panic!("{context}: a reply line under the request"));
        let request = Message::parse(request.as_bytes()).unwrap();
        let MessageKind::Request { method, .. } = &request.kind else {
            panic!("{context}: not a request");
        };
        let method = method.clone();
        let reply = Message::parse(reply.as_bytes()).unwrap();
        assert!(
            matches!(reply.kind, MessageKind::Response { .. }),
            "{context}: not a reply"
        );
        all.push(Exchange {
            context,
            method,
            request,
            reply,
        });
    }
    all
}

/// Limits of every supervised test of this crate. Test constants, generous: they only bound a
/// broken case, and nothing asserts on time (TS-14). A case may run a few dozen hosts in turn.
pub const LIMITS: Limits = Limits {
    case: Duration::from_secs(120),
    reap: Duration::from_secs(30),
};

/// Limits of one `hbs-sim.exe` run with `run_bounded` inside a worker.
pub const PROGRAM: Limits = Limits {
    case: Duration::from_secs(30),
    reap: Duration::from_secs(10),
};

/// Put this first in a test that starts a process; `name` is the test's full libtest name.
/// True on the supervising side: the test returns at once.
pub fn supervised(name: &str) -> bool {
    supervise(name, LIMITS) == Role::Supervisor
}

/// The simulator host under test.
pub fn program() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_hbs-sim"))
}

/// Runs `action`, which must panic, and returns its panic message.
pub fn panic_message(action: impl FnOnce()) -> String {
    let Err(payload) = panic::catch_unwind(AssertUnwindSafe(action)) else {
        panic!("the action was expected to panic");
    };
    match payload.downcast::<String>() {
        Ok(text) => *text,
        Err(_) => panic!("the panic's payload is not a String"),
    }
}

/// The worker's working folder: its case folder, removed by the supervisor when the case
/// passes.
pub fn case_folder() -> PathBuf {
    std::env::current_dir().unwrap()
}

/// Hand-written 29.2 expectation for open devices that have no saved plan.
pub fn eof_without_plans(devices: &[&str]) -> String {
    let mut lines = String::new();
    for device in devices {
        lines.push_str(&format!("hbs-sim: eof-safe {device} no plan\n"));
    }
    lines.push_str("hbs-sim: eof-safe end\n");
    lines
}

/// One input file of a run: the kind word of its argument group, its bytes, and the digest
/// the argument gives.
#[derive(Clone)]
pub struct Input {
    pub kind: &'static str,
    pub bytes: Vec<u8>,
    pub digest: Digest,
}

impl Input {
    /// A fixture file with its hand-made digest.
    pub fn fixture(kind: &'static str, text: &str, digest: Digest) -> Input {
        Input {
            kind,
            bytes: text.as_bytes().to_vec(),
            digest,
        }
    }

    /// A file a test writes or changes by hand. Its digest is computed by `hbs_files` (the
    /// crate `hbs.exe` digests its inputs with), not by the host under test.
    pub fn made(kind: &'static str, bytes: impl Into<Vec<u8>>) -> Input {
        let bytes = bytes.into();
        let digest = hbs_files::digest(&bytes);
        Input {
            kind,
            bytes,
            digest,
        }
    }

    /// The same bytes with another kind word.
    pub fn as_kind(&self, kind: &'static str) -> Input {
        Input {
            kind,
            ..self.clone()
        }
    }
}

/// The stage-1 type file `supply@1` (`TEXT_SUPPLY_V1`): no group, rating or event. The
/// hand-built cases of sections 21 and 22 run on it; its open answer is the stage-1 bytes
/// (section 21.2).
pub fn supply() -> Input {
    Input::fixture("type", TEXT_SUPPLY_V1, digest_supply_v1())
}

/// The stage-2 std type file `supply@1` (`TEXT_STD_SUPPLY`, the std pack): groups,
/// ratings and the event reading `trip` (`hbs_catalog.md` 17.2).
pub fn std_supply() -> Input {
    Input::fixture("type", TEXT_STD_SUPPLY, digest_std_supply())
}

/// The hand-built cases on `board_a`: the stage-1 type, the DUT profile and its model.
pub fn board_a() -> Vec<Input> {
    vec![
        supply(),
        Input::fixture("dut", TEXT_DUT_BOARD_A, digest_dut_board_a()),
        Input::fixture("sim", TEXT_SIM_BOARD_A, digest_sim_board_a()),
    ]
}

/// The inputs of the re-issued sessions run on `board_a` (`hbs_wire.md` 21.1): the stage-2
/// `supply.type.toml`, the DUT profile and its model.
pub fn board_a_stage_two() -> Vec<Input> {
    let mut inputs = board_a();
    inputs[0] = std_supply();
    inputs
}

/// The inputs of `a_foreign_setpoint` (`hbs_wire.md` 21.1): the stage-2 `supply.type.toml`,
/// `board_a_foreign` and its model.
pub fn board_a_foreign_stage_two() -> Vec<Input> {
    vec![
        std_supply(),
        Input::fixture(
            "dut",
            TEXT_DUT_BOARD_A_FOREIGN,
            digest_dut_board_a_foreign(),
        ),
        Input::fixture(
            "sim",
            TEXT_SIM_BOARD_A_FOREIGN,
            digest_sim_board_a_foreign(),
        ),
    ]
}

/// `text` with `from` replaced by `to` exactly once; the test fails if `from` is not there.
pub fn changed(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "{from:?} once in the text");
    text.replacen(from, to, 1)
}

/// Stores the inputs in a new folder `store` as the input store of a run does (file name: the
/// 64 hex digits of the digest the argument gives) and returns the argument vector that
/// passes them, in the given order.
pub fn store(store: &Path, inputs: &[Input]) -> Vec<OsString> {
    fs::create_dir(store).unwrap();
    let mut args = Vec::new();
    for input in inputs {
        let path = store.join(input.digest.hex());
        fs::write(&path, &input.bytes).unwrap();
        args.extend(argument(input.kind, &input.digest, path.into_os_string()));
    }
    args
}

/// The four arguments of one input group.
pub fn argument(kind: &str, digest: &Digest, path: OsString) -> [OsString; 4] {
    [
        OsString::from("--input"),
        OsString::from(kind),
        OsString::from(digest.as_str()),
        path,
    ]
}

/// The request lines of a session, each with its line end: what `hbs.exe` writes on the
/// simulator's stdin.
pub fn request_lines(exchanges: &[Exchange]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for exchange in exchanges {
        bytes.extend_from_slice(exchange.request.raw().as_bytes());
        bytes.push(b'\n');
    }
    bytes
}

/// The lines of what the simulator wrote on stdout, each masked as the reference transcripts
/// are (`hbs_wire.md` 9.3). Every line ends with a line end.
pub fn masked_lines(stdout: &[u8]) -> Vec<String> {
    let text = std::str::from_utf8(stdout).unwrap();
    assert!(
        text.is_empty() || text.ends_with('\n'),
        "stdout ends with a line end: {text:?}"
    );
    text.lines()
        .map(|line| hbs_wire::device::mask_transcript_line(line).unwrap())
        .collect()
}

/// The reply lines of the exchanges, as written in the transcript.
pub fn reply_lines(exchanges: &[Exchange]) -> Vec<String> {
    exchanges
        .iter()
        .map(|exchange| exchange.reply.raw().to_owned())
        .collect()
}

/// A running `hbs-sim.exe`, launched the way `hbs.exe` launches it (`hbs_cli.md`): through
/// `hbs_rpc::connect_device`, with an empty environment, cooperative termination and the case
/// folder as its working folder. A thread drains the connection's events while the test waits
/// for replies.
pub struct Simulator {
    connection: Connection,
    events: JoinHandle<Vec<Event>>,
    capture: StderrCapture,
}

/// The simulator's end: its exit code and every event of the connection.
pub struct Finished {
    pub code: Option<i64>,
    pub events: Vec<Event>,
    stderr: Vec<u8>,
}

impl Finished {
    /// The bytes the simulator wrote on stderr.
    pub fn stderr(&self) -> &[u8] {
        &self.stderr
    }

    /// Every event that is not stderr and not the end: a message the simulator sent on its own
    /// or a fault of its stdout. A simulator sends neither.
    pub fn unexpected(&self) -> Vec<&Event> {
        self.events
            .iter()
            .filter(|event| {
                !matches!(
                    event,
                    Event::Stderr(_) | Event::StderrDropped(_) | Event::Ended(_)
                )
            })
            .collect()
    }
}

impl Simulator {
    pub fn launch(cwd: &Path, args: Vec<OsString>) -> Simulator {
        let spec = LaunchSpec {
            executable: program().to_path_buf(),
            args,
            cwd: cwd.to_path_buf(),
            environment: Environment::ExplicitOnly(Vec::new()),
            termination: Termination::Cooperative,
        };
        // The simulator sends no request and no notification in bundle A.
        let policy = DevicePolicy {
            classify: |_| Intake::Normal,
            reserve: 0,
        };
        let (connection, events, capture) =
            block_on(connect_device_capturing_stderr(spec, policy)).unwrap();
        let events = thread::spawn(move || block_on(events.collect::<Vec<Event>>()));
        Simulator {
            connection,
            events,
            capture,
        }
    }

    /// Launches a simulator on the inputs, stored in a new folder `<cwd>\inputs`.
    pub fn on(cwd: &Path, inputs: &[Input]) -> Simulator {
        let args = store(&cwd.join("inputs"), inputs);
        Simulator::launch(cwd, args)
    }

    /// Sends one request, on the lane `hbs.exe` uses for its method, and waits for its reply.
    pub fn request(&mut self, method: &str, params: Option<&RawValue>) -> Message {
        let pending = self
            .connection
            .request_in(lane(method), method, params)
            .unwrap();
        block_on(pending).unwrap()
    }

    /// Sends one request whose params are `body`, encoded by `hbs_wire`.
    pub fn send<T: Body>(&mut self, method: Method, body: &T) -> Message {
        let params = body.encode().unwrap();
        self.request(method.as_str(), Some(&params))
    }

    /// Sends one request whose params are `body`, as [`Simulator::send`] does, and waits for
    /// its reply at most `limit`, as `hbs.exe` waits (`hbs_rpc::wait_until`). `None` when the
    /// limit passed first.
    pub fn send_within<T: Body>(
        &mut self,
        method: Method,
        body: &T,
        limit: Duration,
    ) -> Option<Message> {
        let params = body.encode().unwrap();
        let mut pending = self
            .connection
            .request_in(lane(method.as_str()), method.as_str(), Some(&params))
            .unwrap();
        wait_until(&mut pending, limit)
            .ok()
            .map(|reply| reply.unwrap())
    }

    /// Sends one notification and waits until it is written.
    pub fn notify(&mut self, method: &str, params: Option<&RawValue>) {
        block_on(self.connection.notify(method, params).unwrap()).unwrap();
    }

    /// The connection, for what a test sends besides requests and notifications.
    pub fn connection(&self) -> &Connection {
        &self.connection
    }

    /// Closes the simulator's stdin and waits for it to exit and for the last event.
    pub fn finish(self) -> Finished {
        self.connection.close_stdin();
        let exit = block_on(self.connection.wait()).unwrap();
        let events = self.events.join().unwrap();
        let stderr = block_on(self.capture).unwrap();
        assert_eq!(
            self.connection.stderr_loss(),
            hbs_rpc::StderrLoss::default()
        );
        Finished {
            code: exit.code,
            events,
            stderr,
        }
    }
}

/// The lane `hbs.exe` sends a request of this method on: the urgent lane for an urgent method
/// (`device.safe`), the normal lane for every other.
fn lane(method: &str) -> Lane {
    match Method::parse(method).map(|method| method.class()) {
        Some(MessageClass::Urgent) => Lane::Urgent,
        _ => Lane::Normal,
    }
}

/// The `result` of a reply, read with the codec. The reply must be a result.
pub fn result<T: Body>(reply: &Message) -> T {
    let Some(body) = reply.field("result") else {
        panic!("not a result: {}", reply.raw());
    };
    let received = T::decode(body).unwrap();
    assert!(received.unknown_fields.is_empty(), "{}", reply.raw());
    received.value
}

/// The error object of a reply, read with the codec. The reply must be an error reply.
pub fn error(reply: &Message) -> ErrorObject {
    let Some(body) = reply.field("error") else {
        panic!("not an error reply: {}", reply.raw());
    };
    let received = ErrorObject::decode(body).unwrap();
    assert!(received.unknown_fields.is_empty(), "{}", reply.raw());
    received.value
}

/// The reply is the error `kind`, with the code and the message of that kind. Section 22 of
/// `hbs_sim.md`: `rejected` has a `detail`, `unsupported` and `out_of_range` have none. Of a
/// refusal only its kind and that it has a `detail` are asserted (section 26).
pub fn assert_error(reply: &Message, kind: ErrorKind, case: &str) {
    let error = error(reply);
    assert_eq!(
        error.data.kind,
        Known::Known(kind),
        "{case}: {}",
        reply.raw()
    );
    assert_eq!(error.code, kind.code(), "{case}");
    assert_eq!(error.message, kind.as_str(), "{case}");
    match kind {
        ErrorKind::Rejected => assert!(
            error
                .data
                .detail
                .as_ref()
                .is_some_and(|detail| !detail.is_empty()),
            "{case}: a refusal says what it did not take: {}",
            reply.raw()
        ),
        _ => assert_eq!(error.data.detail, None, "{case}: {}", reply.raw()),
    }
}

pub fn assert_rejected(reply: &Message, case: &str) {
    assert_error(reply, ErrorKind::Rejected, case);
}

/// An opaque JSON member.
pub fn raw_json(text: &str) -> RawJson {
    RawJson::new(RawValue::from_string(text.to_owned()).unwrap())
}

/// The registry digest the re-issued sessions cite: the type set of the stage-2
/// `supply.type.toml` (`hbs_wire.md` 21.1 item 2), as `a_pass` writes it.
pub fn manifest() -> String {
    let first = &exchanges("a_pass", transcript("a_pass"))[0];
    let request: Initialize = Initialize::decode(first.params().unwrap()).unwrap().value;
    request.manifest_sha256
}

/// The deadline `hbs.exe` gives every call (`hbs_wire.md` 7). The simulator does not look at
/// it.
pub const DEADLINE_MS: u64 = 5000;

/// The limit `hbs.exe` waits for one reply (`HostLimits::PRODUCT.sim_reply`, `hbs_cli.md` 5),
/// written by hand: a simulator that answers later is taken for lost.
pub const SIM_REPLY: Duration = Duration::from_secs(10);

/// The `device.open` of role `instance` in a stage-1 simulation session (`hbs_wire.md` 7).
pub fn opening(instance: &str) -> DeviceOpen {
    DeviceOpen {
        instance: instance.to_owned(),
        driver: "sim".to_owned(),
        address: format!("sim:{instance}"),
        unit: None,
        settings: raw_json("{}"),
        target: None,
        mode: Known::Known(OpenMode::Normal),
        deadline_ms: DEADLINE_MS,
    }
}

/// A safe plan of the session shape: one entry per target, endpoint `twin`, channel `1`, no
/// delay, no grace.
pub fn plan(device: &str, revision: u64, targets: &[&str]) -> SafePlan {
    SafePlan {
        device: device.to_owned(),
        revision,
        plan: targets
            .iter()
            .map(|target| SafePlanEntry {
                endpoint: "twin".to_owned(),
                channel: "1".to_owned(),
                target: (*target).to_owned(),
                delay_ms: 0,
                grace_ms: 0,
                session_id: None,
            })
            .collect(),
    }
}

/// A `device.invoke` of the session shape. Each argument is (name, value, unit).
pub fn call(device: &str, member: &str, args: &[(&str, &str, Option<&str>)]) -> Invoke {
    Invoke {
        device: device.to_owned(),
        endpoint: "twin".to_owned(),
        call: "c1".to_owned(),
        verb: member.to_owned(),
        channel: Some("1".to_owned()),
        args: args
            .iter()
            .map(|(name, value, unit)| {
                (
                    (*name).to_owned(),
                    ArgValue {
                        // The values of these tests are plain ASCII without `"` or `\`, so
                        // the JSON string is the text in quotes.
                        value: raw_json(&format!("\"{value}\"")),
                        unit: unit.map(str::to_owned),
                        kind: None,
                    }
                    .into(),
                )
            })
            .collect(),
        deadline_ms: DEADLINE_MS,
        artifact_dir: None,
    }
}
