//! The control side of the resident engine the bench cases talk to: the owner process
//! (`bench_run::interactive::control_owner`) over its stdio. Here, not in `bench_run`, because
//! the conformance cases of the app (`ahead::conformance`) are its users too (GATE-SPLIT).

use hbs_rpc::{Id, Message, MessageKind};
use hbs_testkit::Started;
use hbs_wire::{
    Known, control as c,
    device::{self, Body, PeerInfo},
};
use std::{path::Path, time::Duration};

/// The test that is the owner process of [`Client`], and the argument that makes it one.
const OWNER: &str = "bench_run::interactive::control_owner";
pub const OWNER_MARK: &str = "EXAMPLE_INTERACTIVE_OWNER";
/// How long [`Client::journal_line`] waits for its line: the bound of the owner process it
/// talks to (`support::PROGRAM`), half the case's supervision (`support::LIMITS`), so that a
/// line that never comes is named before the supervisor ends the case. A test constant: it only
/// bounds a broken case (TS-14).
const JOURNAL_WAIT: Duration = super::PROGRAM.case;

pub struct Client {
    pub child: Started,
    pub notices: Vec<c::BenchObservation>,
    pub monitor: Vec<c::MonitorUpdate>,
    pub finished: Vec<c::Finished>,
    pub debug: Vec<c::DebugChanged>,
    /// A halt's inspection again at its token (`run.debug_inspection`, FX-LIVE fix round 1).
    pub inspections: Vec<c::DebugInspection>,
    /// The person lines the engine asked and the ends of the askings (FX-ASK2).
    pub persons: Vec<c::PersonAsked>,
    pub person_ends: Vec<c::PersonEnded>,
    sequence: u32,
    next_heartbeat: std::time::Instant,
    pub credit_monitor: bool,
}
impl Client {
    pub fn start(folder: &Path) -> Self {
        let args = [
            "--exact",
            OWNER,
            "--nocapture",
            "--quiet",
            "--skip",
            OWNER_MARK,
        ]
        .map(std::ffi::OsString::from);
        Self {
            child: hbs_testkit::start_bounded(
                &std::env::current_exe().unwrap(),
                &args,
                folder,
                b"",
                super::PROGRAM,
            ),
            notices: Vec::new(),
            monitor: Vec::new(),
            credit_monitor: true,
            finished: Vec::new(),
            debug: Vec::new(),
            inspections: Vec::new(),
            persons: Vec::new(),
            person_ends: Vec::new(),
            sequence: 0,
            next_heartbeat: std::time::Instant::now() + Duration::from_millis(500),
        }
    }
    pub fn open(folder: &Path) -> Self {
        Self::open_beside(folder, &mut [])
    }
    /// [`Client::open`] while the sessions of `others` keep their leases ([`Client::read_beside`]).
    pub fn open_beside(folder: &Path, others: &mut [&mut Client]) -> Self {
        let mut client = Self::start(folder);
        let hello: c::Initialized = client.ok_beside(
            c::Method::Initialize,
            &c::Initialize {
                protocol: c::CONTROL_PROTOCOL,
                bench_control: Some(true),
                client: PeerInfo {
                    name: "hbstudio".into(),
                    version: "example".into(),
                },
            },
            others,
        );
        assert_eq!(
            hello.targets,
            vec![
                Known::Known(c::Target::Simulated),
                Known::Known(c::Target::Bench)
            ]
        );
        client
    }
    /// Sends the heartbeat when it is due at `now`; when the next one is due.
    pub fn keep(&mut self, now: std::time::Instant) -> std::time::Instant {
        if now >= self.next_heartbeat {
            self.child.write(include_bytes!(
                "../../../../fixtures/s4/control/heartbeat.notification"
            ));
            self.next_heartbeat = now + Duration::from_millis(500);
        }
        self.next_heartbeat
    }
    pub fn read(&mut self) -> Message {
        self.read_beside(&mut [])
    }
    /// [`Client::read`] while the sessions of `others` keep their leases: each gets its heartbeat
    /// when it is due, as the app sends one to each engine it holds. A case that talks to a second
    /// engine while the first holds an open bench needs it: the first's lease (3 s, the product's)
    /// does not wait for the second's start and answers (package LOAD). Only this client's
    /// output is read; the output of the others waits until they read again.
    pub fn read_beside(&mut self, others: &mut [&mut Client]) -> Message {
        loop {
            let now = std::time::Instant::now();
            let mut until = self.keep(now);
            for other in others.iter_mut() {
                until = until.min(other.keep(now));
            }
            let Some(line) = self.child.read_line_before(until) else {
                continue;
            };
            if !line.starts_with(b"{") {
                continue;
            }
            let message = Message::parse(&line).unwrap();
            if let MessageKind::Notification { method } = &message.kind {
                match c::Method::parse(method).unwrap() {
                    c::Method::BenchChanged => self.notices.push(
                        c::BenchObservation::decode(message.field("params").unwrap())
                            .unwrap()
                            .value,
                    ),
                    c::Method::MonitorChanged => {
                        let update = c::MonitorUpdate::decode(message.field("params").unwrap())
                            .unwrap()
                            .value;
                        if self.credit_monitor
                            && let c::MonitorSession::Bench(session) = update.session
                        {
                            self.monitor_credit(session, update.sequence);
                        }
                        self.monitor.push(update);
                    }
                    c::Method::DebugChanged => self.debug.push(
                        c::DebugChanged::decode(message.field("params").unwrap())
                            .unwrap()
                            .value,
                    ),
                    c::Method::DebugInspection => self.inspections.push(
                        c::DebugInspection::decode(message.field("params").unwrap())
                            .unwrap()
                            .value,
                    ),
                    c::Method::PersonAsked => self.persons.push(
                        c::PersonAsked::decode(message.field("params").unwrap())
                            .unwrap()
                            .value,
                    ),
                    c::Method::PersonEnded => self.person_ends.push(
                        c::PersonEnded::decode(message.field("params").unwrap())
                            .unwrap()
                            .value,
                    ),
                    c::Method::Finished => self.finished.push(
                        c::Finished::decode(message.field("params").unwrap())
                            .unwrap()
                            .value,
                    ),
                    c::Method::Progress => {
                        assert!(
                            !c::Progress::decode(message.field("params").unwrap())
                                .unwrap()
                                .value
                                .frames
                                .is_empty()
                        );
                    }
                    other => panic!("unexpected notification {other:?}"),
                }
            }
            return message;
        }
    }
    /// Waits for the journal line `matches` (`awaited` names it) at `path` while the control
    /// stays alive: a heartbeat each half second, as `read` and the app send them (FU3-ENG E2).
    /// The line is the event the case waits for; without the heartbeats a start slowed down by
    /// load ran out the engine's 3 s lease first and the case took another path. A line that
    /// never comes fails the case within [`JOURNAL_WAIT`], naming the journal and the line, before
    /// the supervisor's case limit ends it unnamed (review C-F8).
    pub fn journal_line(&mut self, path: &Path, awaited: &str, matches: impl Fn(&str) -> bool) {
        let until = std::time::Instant::now() + JOURNAL_WAIT;
        loop {
            match hbs_testkit::wait_for_journal_line(path, Duration::from_millis(500), &matches) {
                Ok(()) => return,
                Err(error) if error.kind() == std::io::ErrorKind::TimedOut => {
                    assert!(
                        std::time::Instant::now() < until,
                        "{}: no journal line {awaited} within {JOURNAL_WAIT:?}: {error}",
                        path.display()
                    );
                    self.child.write(include_bytes!(
                        "../../../../fixtures/s4/control/heartbeat.notification"
                    ));
                    self.next_heartbeat = std::time::Instant::now() + Duration::from_millis(500);
                }
                Err(error) => panic!(
                    "{}: waiting for the line {awaited}: {error}",
                    path.display()
                ),
            }
        }
    }
    /// Waits until `peer` received `count` bytes while the control stays alive (FU3-ENG F3): the
    /// wait goes on its own thread, whose end closes a channel, and a heartbeat goes each half
    /// second meanwhile, as `read` sends them. Before, the wait sent none: a bench or a run held
    /// by an engine slowed past 3 s lost its control first. The peer comes back, its wait done.
    pub fn received(
        &mut self,
        peer: hbs_testkit::LoopbackPeer,
        count: usize,
    ) -> hbs_testkit::LoopbackPeer {
        let (done, ended) = std::sync::mpsc::channel::<()>();
        let waiting = std::thread::spawn(move || {
            let _done = done;
            peer.wait_received(count);
            peer
        });
        loop {
            let now = std::time::Instant::now();
            let due = self.keep(now);
            match ended.recv_timeout(due.saturating_duration_since(now)) {
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                Ok(()) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }
        waiting
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    }
    /// Reads until the engine says the bench session ended itself (an observation that it
    /// closed): from then on it holds no open bench (J73).
    pub fn until_closed(&mut self) {
        while !self.notices.iter().any(|notice| notice.closed) {
            self.read();
        }
    }
    pub fn monitor_credit(&mut self, session: u64, sequence: u64) {
        let hand = include_str!("../../../../fixtures/s5/control/monitor-credit.notification")
            .replace("SESSION", &session.to_string())
            .replace("SEQUENCE", &sequence.to_string());
        self.child.write(hand.as_bytes());
    }
    pub fn send(&mut self, method: c::Method, body: &impl Body) -> u32 {
        self.send_raw(method, body.encode().unwrap().get())
    }
    /// [`Client::send`] of hand-written params: a body this program's codec does not write.
    pub fn send_raw(&mut self, method: c::Method, params: &str) -> u32 {
        self.sequence += 1;
        let id = self.sequence;
        let request = include_str!("../../../../fixtures/s4/control/interactive.request")
            .replace("REQUEST_ID", &id.to_string())
            .replace("REQUEST_METHOD", method.as_str())
            .replace("REQUEST_PARAMS", params);
        self.child.write(request.as_bytes());
        id
    }
    pub fn call(&mut self, method: c::Method, body: &impl Body) -> Message {
        self.call_beside(method, body, &mut [])
    }
    /// [`Client::call`] while the sessions of `others` keep their leases ([`Client::read_beside`]).
    pub fn call_beside(
        &mut self,
        method: c::Method,
        body: &impl Body,
        others: &mut [&mut Client],
    ) -> Message {
        let id = self.send(method, body);
        self.response_beside(id, others)
    }
    pub fn response(&mut self, id: u32) -> Message {
        self.response_beside(id, &mut [])
    }
    pub fn response_beside(&mut self, id: u32, others: &mut [&mut Client]) -> Message {
        loop {
            let msg = self.read_beside(others);
            if let MessageKind::Response {
                id: Id::Number(number),
                ..
            } = &msg.kind
            {
                assert_eq!(number, &id.to_string());
                return msg;
            }
        }
    }
    pub fn ok<T: Body>(&mut self, method: c::Method, body: &impl Body) -> T {
        self.ok_beside(method, body, &mut [])
    }
    /// [`Client::ok`] while the sessions of `others` keep their leases ([`Client::read_beside`]).
    pub fn ok_beside<T: Body>(
        &mut self,
        method: c::Method,
        body: &impl Body,
        others: &mut [&mut Client],
    ) -> T {
        let msg = self.call_beside(method, body, others);
        let raw = msg
            .field("result")
            .unwrap_or_else(|| panic!("unexpected rejection for {method:?}: {}", msg.raw()));
        T::decode(raw).unwrap().value
    }
    pub fn refused(&mut self, method: c::Method, body: &impl Body) -> c::ErrorObject {
        self.refused_beside(method, body, &mut [])
    }
    /// [`Client::refused`] while the sessions of `others` keep their leases
    /// ([`Client::read_beside`]).
    pub fn refused_beside(
        &mut self,
        method: c::Method,
        body: &impl Body,
        others: &mut [&mut Client],
    ) -> c::ErrorObject {
        let msg = self.call_beside(method, body, others);
        c::ErrorObject::decode(
            msg.field("error")
                .unwrap_or_else(|| panic!("expected refusal: {}", msg.raw())),
        )
        .unwrap()
        .value
    }
}

/// The device method a journal line requests.
pub fn method_of(line: &str) -> Option<device::Method> {
    let MessageKind::Request { method, .. } = Message::parse(line.as_bytes()).ok()?.kind else {
        return None;
    };
    device::Method::parse(&method)
}
