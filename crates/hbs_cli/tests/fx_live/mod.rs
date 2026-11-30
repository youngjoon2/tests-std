//! FX-LIVE (FR-GAP-5, FR-UXB-1; design 8 "실시간 들여다보기"): the inspection of a debug halt
//! through the real `hbs.exe engine` and `hbs-sim.exe`. The engine half of the hand transcript
//! `fixtures/s9/live/inspection.transcript`: the halt at the failure of the project of that
//! folder carries what the test holds, the watch armed and no target, as the transcript's bytes;
//! no other observation carries one; a start that did not ask gets none, with the same record.
use crate::support;
use futures::{StreamExt, executor::block_on};
use hbs_rpc::{
    Connection, DevicePolicy, Environment, Event, Events, Intake, LaunchSpec, Message, MessageKind,
    Termination, wait_until,
};
use hbs_wire::{Known, control as c, device::Body};
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

const SCRIPT: &str = include_str!("../../../../fixtures/s9/live/inspection.transcript");
const LIMIT: Duration = Duration::from_secs(30);
/// The app's heartbeat interval (`hbs_cli.md` 22.5: the lease is 3 s).
const HEARTBEAT: Duration = Duration::from_millis(500);
/// The test file's digest in the transcript's lines: a placeholder (hand-written bytes do not
/// pin the file's).
const PLACEHOLDER: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

/// The transcript's line whose method (a request's or a notification's) is `method`.
fn line_of(prefix: &str, method: c::Method) -> &'static str {
    SCRIPT
        .lines()
        .filter_map(|line| line.strip_prefix(prefix))
        .find(|line| match Message::parse(line.as_bytes()).unwrap().kind {
            MessageKind::Request { method: name, .. }
            | MessageKind::Notification { method: name } => name == method.as_str(),
            _ => false,
        })
        .unwrap_or_else(|| panic!("the transcript has no {method:?}"))
}

fn sent(method: c::Method) -> Message {
    Message::parse(line_of("> ", method).as_bytes()).unwrap()
}

struct Engine {
    connection: Connection,
    events: Events,
    stderr: Vec<u8>,
    /// When the next heartbeat is due.
    heartbeat: Instant,
}

impl Engine {
    fn launch(executable: &Path, project: &Path) -> Self {
        let (connection, events) = block_on(hbs_rpc::connect_device(
            LaunchSpec {
                executable: executable.to_owned(),
                args: vec!["engine".into()],
                cwd: project.to_owned(),
                environment: Environment::ExplicitOnly(Vec::new()),
                termination: Termination::SafeOnEof,
            },
            DevicePolicy {
                classify: |_| Intake::Normal,
                reserve: 1,
            },
        ))
        .unwrap();
        Self {
            connection,
            events,
            stderr: Vec::new(),
            heartbeat: Instant::now(),
        }
    }

    /// Sends the heartbeat when it is due, whatever else the engine writes: the control owner's
    /// one real-time bound, at the app's interval, so a run slowed by load keeps its lease
    /// (FU3-ENG F3; before, a heartbeat went only after a quiet half second, and none while
    /// progress kept coming or an answer was awaited). The time until the next one.
    fn keep(&mut self) -> Duration {
        let now = Instant::now();
        if now >= self.heartbeat {
            self.connection
                .notify(
                    c::Method::Heartbeat.as_str(),
                    Some(&c::Heartbeat {}.encode().unwrap()),
                )
                .unwrap();
            self.heartbeat = now + HEARTBEAT;
        }
        self.heartbeat.saturating_duration_since(now)
    }

    /// A request and its answer, the lease kept while the answer is awaited.
    fn call(&mut self, method: c::Method, params: &hbs_rpc::RawValue) -> Message {
        let mut pending = self
            .connection
            .request(method.as_str(), Some(params))
            .unwrap();
        let until = Instant::now() + LIMIT;
        loop {
            assert!(
                Instant::now() < until,
                "no answer within the limit: {}",
                String::from_utf8_lossy(&self.stderr)
            );
            let slice = self.keep();
            if let Ok(answer) = wait_until(&mut pending, slice) {
                return answer.unwrap();
            }
        }
    }

    /// The next notification, the engine kept alive by heartbeats meanwhile.
    fn next(&mut self) -> Message {
        let until = Instant::now() + LIMIT;
        loop {
            assert!(
                Instant::now() < until,
                "no notification before the limit: {}",
                String::from_utf8_lossy(&self.stderr)
            );
            let slice = self.keep();
            match wait_until(&mut self.events.next(), slice) {
                Ok(Some(Event::Message(message))) => return message,
                Ok(Some(Event::Stderr(bytes))) => self.stderr.extend(bytes),
                Err(_) => {}
                other => panic!("{other:?}: {}", String::from_utf8_lossy(&self.stderr)),
            }
        }
    }

    fn shutdown(mut self) {
        let reply = self.call(c::Method::Shutdown, &c::Shutdown {}.encode().unwrap());
        assert!(reply.field("result").is_some(), "{}", reply.raw());
        self.connection.close_stdin();
        assert!(matches!(
            self.connection.reap_within(LIMIT),
            hbs_rpc::Reaped::Exited(hbs_rpc::Exit { code: Some(0) })
        ));
    }
}

fn pin(project: &Path, relative: &str) -> c::InputFile {
    c::InputFile {
        path: relative.to_owned(),
        sha256: hbs_files::digest(&std::fs::read(project.join(relative)).unwrap())
            .hex()
            .to_owned(),
    }
}

/// The transcript's debug start of `project`'s files into `output`, with `inspect` as given,
/// pinned to the run input digest the engine names when it refuses the transcript's placeholder.
fn start(engine: &mut Engine, project: &Path, output: &Path, inspect: Option<bool>) -> c::Started {
    let mut debug = c::DebugStart::decode(sent(c::Method::DebugStart).field("params").unwrap())
        .unwrap()
        .value;
    debug.start.tests = vec![pin(project, "tests/live.hbt")];
    debug.start.profile_chain = vec![pin(project, "duts/board_l.dut.toml")];
    debug.start.output_parent = output.to_str().unwrap().to_owned();
    debug.inspect = inspect;
    let reply = |message: Message| {
        c::StartReply::decode(message.field("result").unwrap())
            .unwrap()
            .value
    };
    let c::StartReply::NotStarted(refused) =
        reply(engine.call(c::Method::DebugStart, &debug.encode().unwrap()))
    else {
        panic!("the placeholder run input digest started a run");
    };
    let c::RefusalData::DigestMismatch {
        path: None, actual, ..
    } = refused.reason
    else {
        panic!("{:?}", refused.reason);
    };
    debug.start.input_sha256 = Some(actual);
    let answer = engine.call(c::Method::DebugStart, &debug.encode().unwrap());
    let c::StartReply::Started(started) = reply(answer) else {
        panic!("the pinned start did not start");
    };
    started
}

/// One debug observation the engine sent: its value, and its line masked with the test file's
/// digest written as the transcript's placeholder.
struct Seen {
    changed: c::DebugChanged,
    line: String,
}

/// What the engine says of the debug run until its end. At the first halt the run is stopped
/// with that observation's token, and the stop's answer is the transcript's (its last line).
fn observations(engine: &mut Engine, started: &c::Started, test: &str) -> Vec<Seen> {
    let mut seen = Vec::new();
    let mut stopped = false;
    loop {
        let message = engine.next();
        let MessageKind::Notification { method } = &message.kind else {
            panic!("{}", message.raw());
        };
        match c::Method::parse(method) {
            Some(c::Method::Progress) => continue,
            Some(c::Method::DebugChanged) => {
                let changed = c::DebugChanged::decode(message.field("params").unwrap())
                    .unwrap()
                    .value;
                assert_eq!(changed.run, started.run);
                let halted = matches!(&changed.state, Known::Known(state) if state.is_halt());
                let token = changed.token;
                seen.push(Seen {
                    changed,
                    line: c::mask_transcript_line(message.raw())
                        .unwrap()
                        .replace(test, PLACEHOLDER),
                });
                if halted && !stopped {
                    stopped = true;
                    let stop = c::DebugControl {
                        run: started.run.clone(),
                        token,
                        operation: Known::Known(c::DebugOperation::Stop),
                        breakpoints: None,
                    };
                    let answer = engine.call(c::Method::DebugControl, &stop.encode().unwrap());
                    let expected = SCRIPT.lines().last().and_then(|l| l.strip_prefix("< "));
                    let result = |line: &str| {
                        Message::parse(line.as_bytes())
                            .unwrap()
                            .field("result")
                            .unwrap()
                            .get()
                            .to_owned()
                    };
                    assert_eq!(Some(result(answer.raw())), expected.map(result));
                }
            }
            Some(c::Method::Finished) => return seen,
            other => panic!("{other:?}: {}", message.raw()),
        }
    }
}

fn case() -> (PathBuf, PathBuf, PathBuf) {
    support::assert_user_place_holds_nothing();
    let folder = support::case_folder();
    let executable = support::install(&folder.join("install"), support::Simulator::Real);
    let project = folder.join("project");
    support::copy_tree(
        &support::in_repository("fixtures/s9/live/project"),
        &project,
    );
    (executable, project, folder.join("runs"))
}

/// Acceptance 1 and 2, the engine half: a debug start that asks for it gets, at the run's
/// failure (the current 0.25 A after 500 ms, outside 0.5 A .. 1 A), the observation of the hand
/// transcript: the supply's output pair the test's setup took at line 8, the handle `log` of
/// `uart.capture` from line 9, the test's `watch never` armed at 0 ns, no target (the run has no
/// debugger role). Every other observation (running, the stop, the end) carries none. The run's
/// record is the record of the same run that did not ask: the engine read nothing for it. The
/// slips: an inspection lost, on the wrong halt or on a running run, a holding, a line or the
/// watch missing or misplaced, a target made up, a read made to inspect, a start that did not ask
/// getting one.
#[test]
fn a_halt_carries_the_hand_transcripts_inspection_and_reads_nothing_for_it() {
    if support::supervised(
        "fx_live::a_halt_carries_the_hand_transcripts_inspection_and_reads_nothing_for_it",
    ) {
        return;
    }
    let (executable, project, output) = case();
    let test = pin(&project, "tests/live.hbt").sha256;
    let mut engine = Engine::launch(&executable, &project);
    let hello = engine.call(
        c::Method::Initialize,
        sent(c::Method::Initialize).field("params").unwrap(),
    );
    assert!(hello.field("result").is_some(), "{}", hello.raw());
    let expected = line_of("< ", c::Method::DebugChanged);
    let held_at = |seen: &Seen| {
        seen.changed.state == Known::Known(c::DebugState::AtFailure)
            && seen.changed.inspection.is_some()
    };
    let mut records = Vec::new();
    for inspect in [Some(true), None] {
        let started = start(&mut engine, &project, &output, inspect);
        let seen = observations(&mut engine, &started, &test);
        let halts: Vec<_> = seen
            .iter()
            .filter(|s| s.changed.state == Known::Known(c::DebugState::AtFailure))
            .collect();
        assert_eq!(
            halts.len(),
            1,
            "{:#?}",
            seen.iter().map(|s| &s.line).collect::<Vec<_>>()
        );
        match inspect {
            Some(true) => assert_eq!(
                halts[0].line.as_str(),
                expected,
                "{}",
                String::from_utf8_lossy(&engine.stderr)
            ),
            // The same halt, without the member: the observation of before (bundle D's bytes).
            _ => {
                let mut without = c::DebugChanged::decode(
                    Message::parse(expected.as_bytes())
                        .unwrap()
                        .field("params")
                        .unwrap(),
                )
                .unwrap()
                .value;
                without.inspection = None;
                let got = c::DebugChanged::decode(
                    Message::parse(halts[0].line.as_bytes())
                        .unwrap()
                        .field("params")
                        .unwrap(),
                )
                .unwrap()
                .value;
                assert_eq!(got, without);
            }
        }
        for other in seen.iter().filter(|s| !held_at(s)) {
            assert_eq!(other.changed.inspection, None, "{}", other.line);
        }
        let folder = Path::new(&started.directory);
        records.push(
            support::record_lines(folder)
                .into_iter()
                .map(|line| hbs_wire::record::mask_header(&line).unwrap())
                .collect::<Vec<_>>(),
        );
    }
    assert_eq!(records[0], records[1]);
    engine.shutdown();
}
