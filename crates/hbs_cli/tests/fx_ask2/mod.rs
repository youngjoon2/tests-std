//! FX-ASK2 (ADR 0043, GEN-R-21): the person lines of a run of the engine mode through the real
//! `hbs.exe engine` and `hbs-sim.exe`. The engine half of the hand transcript
//! `fixtures/s9/operator/person.transcript`: each `ask` and `operator` of
//! `fixtures/s9/operator/project/tests/answered.hbt` is asked of the client's person as the
//! transcript's bytes, takes the answer the transcript gives, ends before the next asking and
//! before the run's end; the record holds the answers as the hand record
//! `fixtures/s9/operator/answered.run.jsonl`. An answer of another asking, of another line or
//! `none` is refused; a stop while a person is asked ends the asking and the run.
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

mod started_by;

const SCRIPT: &str = include_str!("../../../../fixtures/s9/operator/person.transcript");
const RECORD: &str = include_str!("../../../../fixtures/s9/operator/answered.run.jsonl");
const TEST: &str = include_str!("../../../../fixtures/s9/operator/project/tests/answered.hbt");
const LIMIT: Duration = Duration::from_secs(30);
/// The app's heartbeat interval (`hbs_cli.md` 22.5: the lease is 3 s).
const HEARTBEAT: Duration = Duration::from_millis(500);
/// The test file's digest in the transcript's lines: a placeholder (hand-written bytes do not
/// pin the file's).
const PLACEHOLDER: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn method_of(line: &str) -> Option<String> {
    match Message::parse(line.as_bytes()).unwrap().kind {
        MessageKind::Request { method, .. } | MessageKind::Notification { method } => Some(method),
        _ => None,
    }
}

/// The transcript's lines after `prefix` whose method is `method`, in order.
fn lines_of(prefix: &str, method: c::Method) -> Vec<&'static str> {
    SCRIPT
        .lines()
        .filter_map(|line| line.strip_prefix(prefix))
        .filter(|line| method_of(line).as_deref() == Some(method.as_str()))
        .collect()
}

fn sent(method: c::Method) -> Message {
    Message::parse(lines_of("> ", method)[0].as_bytes()).unwrap()
}

/// `line` masked as a reference line is (`hbs_wire.md` 25.4), the test file's digest written as
/// the transcript's placeholder.
fn masked(line: &str, test: &str) -> String {
    c::mask_transcript_line(line)
        .unwrap()
        .replace(test, PLACEHOLDER)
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

    /// The next notification other than progress, the engine kept alive by heartbeats meanwhile.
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
                Ok(Some(Event::Message(message)))
                    if method_of(message.raw()).as_deref()
                        == Some(c::Method::Progress.as_str()) => {}
                Ok(Some(Event::Message(message))) => return message,
                Ok(Some(Event::Stderr(bytes))) => self.stderr.extend(bytes),
                Err(_) => {}
                other => panic!("{other:?}: {}", String::from_utf8_lossy(&self.stderr)),
            }
        }
    }

    /// The answer `answer` to the asking `token` of `run`: the engine's reply.
    fn answer(&mut self, run: &str, token: u64, answer: c::PersonReply) -> Message {
        let body = c::PersonAnswer {
            run: run.to_owned(),
            token,
            answer: Known::Known(answer),
        };
        self.call(c::Method::PersonAnswer, &body.encode().unwrap())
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

/// The transcript's start of `project`'s files into `output`, pinned to the run input digest the
/// engine names when it refuses the transcript's placeholder.
fn start(engine: &mut Engine, project: &Path, output: &Path) -> c::Started {
    let mut start = c::Start::decode(sent(c::Method::Start).field("params").unwrap())
        .unwrap()
        .value;
    start.tests = vec![pin(project, "tests/answered.hbt")];
    start.profile_chain = vec![pin(project, "duts/board_a.dut.toml")];
    start.output_parent = output.to_str().unwrap().to_owned();
    let reply = |message: Message| {
        c::StartReply::decode(message.field("result").unwrap())
            .unwrap()
            .value
    };
    let c::StartReply::NotStarted(refused) =
        reply(engine.call(c::Method::Start, &start.encode().unwrap()))
    else {
        panic!("the placeholder run input digest started a run");
    };
    let c::RefusalData::DigestMismatch {
        path: None, actual, ..
    } = refused.reason
    else {
        panic!("{:?}", refused.reason);
    };
    start.input_sha256 = Some(actual);
    let c::StartReply::Started(started) =
        reply(engine.call(c::Method::Start, &start.encode().unwrap()))
    else {
        panic!("the pinned start did not start");
    };
    started
}

/// The kind and detail of an error reply.
fn refusal(reply: &Message) -> (Known<c::ErrorKind>, Option<String>) {
    let error = c::ErrorObject::decode(
        reply
            .field("error")
            .unwrap_or_else(|| panic!("not refused: {}", reply.raw())),
    )
    .unwrap()
    .value;
    (error.data.kind, error.data.detail)
}

fn result(line: &str) -> String {
    Message::parse(line.as_bytes())
        .unwrap()
        .field("result")
        .unwrap_or_else(|| panic!("no result: {line}"))
        .get()
        .to_owned()
}

fn case() -> (PathBuf, PathBuf, PathBuf) {
    support::assert_user_place_holds_nothing();
    let folder = support::case_folder();
    let executable = support::install(&folder.join("install"), support::Simulator::Real);
    let project = folder.join("project");
    std::fs::create_dir_all(project.join("tests")).unwrap();
    std::fs::write(project.join("tests/answered.hbt"), TEST).unwrap();
    std::fs::create_dir_all(project.join("duts")).unwrap();
    for name in ["board_a.dut.toml", "board_a.sim.toml"] {
        std::fs::copy(
            support::in_repository(&format!("fixtures/s1/project/duts/{name}")),
            project.join("duts").join(name),
        )
        .unwrap();
    }
    (executable, project, folder.join("runs"))
}

fn hello(engine: &mut Engine) {
    let hello = engine.call(
        c::Method::Initialize,
        sent(c::Method::Initialize).field("params").unwrap(),
    );
    assert!(hello.field("result").is_some(), "{}", hello.raw());
}

/// Acceptance 1 and 2, the engine half: every person line of the run is asked of the client's
/// person as the transcript's bytes (its kind, step, text, the limit, the engine's instant and the
/// wait's end on the virtual clock), takes the transcript's answer (`yes`, `confirmed`, `no`, the
/// client's `timeout`) with the transcript's reply, and ends as the transcript says before the
/// next asking; the run ends as the transcript's; the record holds those answers as the hand
/// record. Before its answer the first asking refuses an answer of the next token, `confirmed`
/// (an `operator`'s) and `none` (the engine's own when no person is there), and after its end
/// its own token. The slips: a host that answers `none` itself or waits for nothing, an asking
/// with another member, a token reused, an end missing or out of order, an answer taken for the
/// wrong line or after its asking ended, virtual time that runs while a person answers, an
/// answer lost on the way to the record.
#[test]
fn the_engine_asks_the_clients_person_each_line_as_the_hand_transcript() {
    if support::supervised(
        "fx_ask2::the_engine_asks_the_clients_person_each_line_as_the_hand_transcript",
    ) {
        return;
    }
    let (executable, project, output) = case();
    let test = pin(&project, "tests/answered.hbt").sha256;
    let mut engine = Engine::launch(&executable, &project);
    hello(&mut engine);
    let started = start(&mut engine, &project, &output);
    let asks = lines_of("< ", c::Method::PersonAsked);
    let ends = lines_of("< ", c::Method::PersonEnded);
    let answers = lines_of("> ", c::Method::PersonAnswer);
    // The engine's reply to each answer: the response with the answer's id.
    let id_of = |line: &str| match Message::parse(line.as_bytes()).unwrap().kind {
        MessageKind::Request { id, .. } | MessageKind::Response { id, .. } => Some(id),
        _ => None,
    };
    let replies: Vec<&str> = answers
        .iter()
        .map(|answer| {
            let id = id_of(answer);
            SCRIPT
                .lines()
                .filter_map(|line| line.strip_prefix("< "))
                .find(|line| {
                    matches!(
                        Message::parse(line.as_bytes()).unwrap().kind,
                        MessageKind::Response { .. }
                    ) && id_of(line) == id
                })
                .unwrap_or_else(|| panic!("no reply to {answer}"))
        })
        .collect();
    assert_eq!(
        (asks.len(), ends.len(), answers.len(), replies.len()),
        (4, 4, 4, 4)
    );
    for (n, ((asked, ended), (answer, reply))) in asks
        .iter()
        .zip(&ends)
        .zip(answers.iter().zip(&replies))
        .enumerate()
    {
        let message = engine.next();
        assert_eq!(
            masked(message.raw(), &test),
            masked(asked, &test),
            "asking {}: {}",
            n + 1,
            String::from_utf8_lossy(&engine.stderr)
        );
        let given = c::PersonAnswer::decode(
            Message::parse(answer.as_bytes())
                .unwrap()
                .field("params")
                .unwrap(),
        )
        .unwrap()
        .value;
        let Known::Known(reply_word) = given.answer.clone() else {
            panic!("{answer}");
        };
        if n == 0 {
            let invalid = Known::Known(c::ErrorKind::InvalidRequest);
            for (token, word, detail) in [
                (2, c::PersonReply::Yes, "no_person_asking"),
                (1, c::PersonReply::Confirmed, "answer_unfit"),
                (1, c::PersonReply::NoOperator, "answer_unfit"),
            ] {
                let refused = engine.answer(&started.run, token, word);
                assert_eq!(
                    refusal(&refused),
                    (invalid.clone(), Some(detail.to_owned())),
                    "{token} {word:?}"
                );
            }
        }
        let taken = engine.answer(&started.run, given.token, reply_word);
        assert_eq!(result(taken.raw()), result(reply));
        let message = engine.next();
        assert_eq!(masked(message.raw(), &test), masked(ended, &test));
        if n == 0 {
            let again = engine.answer(&started.run, 1, c::PersonReply::No);
            assert_eq!(
                refusal(&again),
                (
                    Known::Known(c::ErrorKind::InvalidRequest),
                    Some("no_person_asking".to_owned())
                )
            );
        }
    }
    let finished = engine.next();
    assert_eq!(
        masked(finished.raw(), &test),
        masked(lines_of("< ", c::Method::Finished)[0], &test)
    );
    // The record's lines after its header are the hand record's, byte for byte.
    let record = support::record_lines(Path::new(&started.directory));
    let expected = support::lf_lines(RECORD);
    assert_eq!(record.len(), expected.len());
    for (n, (line, hand)) in record.iter().zip(&expected).enumerate().skip(1) {
        assert_eq!(line, hand, "record line {n}");
    }
    engine.shutdown();
}

/// A stop while a person is asked: the engine does not wait for the answer, the asking ends, and
/// the run ends after it; the record has no answer of the line (no `ask` line) and nothing more
/// is asked. An answer of the ended asking is refused. The slips: an asking left open past the
/// stop (the client shows a question nobody asks), the stop waiting for a person, the end of the
/// asking after `run.finished`.
#[test]
fn a_stop_while_a_person_is_asked_ends_the_asking_and_the_run() {
    if support::supervised("fx_ask2::a_stop_while_a_person_is_asked_ends_the_asking_and_the_run") {
        return;
    }
    let (executable, project, output) = case();
    let mut engine = Engine::launch(&executable, &project);
    hello(&mut engine);
    let started = start(&mut engine, &project, &output);
    let asked = engine.next();
    let asked = c::PersonAsked::decode(asked.field("params").unwrap())
        .unwrap()
        .value;
    assert_eq!(asked.token, 1);
    let stop = engine.call(
        c::Method::Stop,
        &c::Stop {
            run: started.run.clone(),
        }
        .encode()
        .unwrap(),
    );
    assert!(stop.field("result").is_some(), "{}", stop.raw());
    let ended = engine.next();
    assert_eq!(
        method_of(ended.raw()).as_deref(),
        Some(c::Method::PersonEnded.as_str()),
        "{}",
        ended.raw()
    );
    let ended = c::PersonEnded::decode(ended.field("params").unwrap())
        .unwrap()
        .value;
    assert_eq!((ended.run.as_str(), ended.token), (started.run.as_str(), 1));
    let late = engine.answer(&started.run, 1, c::PersonReply::Yes);
    assert_eq!(
        refusal(&late).1.as_deref(),
        Some("no_person_asking"),
        "{}",
        late.raw()
    );
    let finished = engine.next();
    assert_eq!(
        method_of(finished.raw()).as_deref(),
        Some(c::Method::Finished.as_str()),
        "{}",
        finished.raw()
    );
    let record = hbs_run_store::read_run(Path::new(&started.directory)).unwrap();
    assert!(
        !record
            .events
            .iter()
            .any(|e| matches!(e.body, hbs_record::EventBody::Ask(_))),
        "{:?}",
        record.events
    );
    engine.shutdown();
}

/// The notifications until the first one with `method`, that one last.
fn until(engine: &mut Engine, method: c::Method) -> Vec<Message> {
    let mut seen = Vec::new();
    loop {
        let message = engine.next();
        let done = method_of(message.raw()).as_deref() == Some(method.as_str());
        seen.push(message);
        if done {
            return seen;
        }
    }
}

/// The last `run.debug_changed` among `seen`.
fn last_debug(seen: &[Message]) -> Option<c::DebugChanged> {
    seen.iter()
        .rev()
        .find(|m| method_of(m.raw()).as_deref() == Some(c::Method::DebugChanged.as_str()))
        .map(|m| {
            c::DebugChanged::decode(m.field("params").unwrap())
                .unwrap()
                .value
        })
}

fn asking(message: &Message) -> c::PersonAsked {
    c::PersonAsked::decode(message.field("params").unwrap())
        .unwrap()
        .value
}

/// FX-ASK3 (C1, the behaviour the lead took): a debug pause while a person is asked withdraws the
/// asking (its end comes, with no answer of the engine's), and after the resume the same line is
/// asked again with a new token, the same instant of asking and the same end of its wait on the
/// virtual clock: the wait left is the whole limit again, which the client measures afresh (the
/// virtual clock stood, and the engine knows no real time). The slips: the asking left open over
/// the pause, the line not asked again, an end of the wait moved by the pause, a resumed asking
/// that gives the client less than the limit to measure while virtual time stood.
#[test]
fn a_simulated_line_asked_again_after_a_pause_has_its_whole_limit_left() {
    if support::supervised(
        "fx_ask2::a_simulated_line_asked_again_after_a_pause_has_its_whole_limit_left",
    ) {
        return;
    }
    let (executable, project, output) = case();
    let mut engine = Engine::launch(&executable, &project);
    // A debug start needs the controls of a client that asked for them in its handshake.
    let mut init = c::Initialize::decode(sent(c::Method::Initialize).field("params").unwrap())
        .unwrap()
        .value;
    init.bench_control = Some(true);
    let hello = engine.call(c::Method::Initialize, &init.encode().unwrap());
    assert!(hello.field("result").is_some(), "{}", hello.raw());
    // The transcript's start, pinned as `start` pins it, as a debug start.
    let mut start = c::Start::decode(sent(c::Method::Start).field("params").unwrap())
        .unwrap()
        .value;
    start.tests = vec![pin(&project, "tests/answered.hbt")];
    start.profile_chain = vec![pin(&project, "duts/board_a.dut.toml")];
    start.output_parent = output.to_str().unwrap().to_owned();
    let reply = |message: Message| {
        c::StartReply::decode(
            message
                .field("result")
                .unwrap_or_else(|| panic!("no result: {}", message.raw())),
        )
        .unwrap()
        .value
    };
    let c::StartReply::NotStarted(refused) =
        reply(engine.call(c::Method::Start, &start.encode().unwrap()))
    else {
        panic!("the placeholder run input digest started a run");
    };
    let c::RefusalData::DigestMismatch { actual, .. } = refused.reason else {
        panic!("{:?}", refused.reason);
    };
    start.input_sha256 = Some(actual);
    let debug = c::DebugStart {
        start,
        breakpoints: Vec::new(),
        pause_on_failure: false,
        inspect: None,
    };
    let c::StartReply::Started(started) =
        reply(engine.call(c::Method::DebugStart, &debug.encode().unwrap()))
    else {
        panic!("the debug start did not start");
    };
    let seen = until(&mut engine, c::Method::PersonAsked);
    let first = asking(seen.last().unwrap());
    let running = last_debug(&seen).unwrap_or_else(|| panic!("no debug observation"));
    let control = |token, operation| c::DebugControl {
        run: started.run.clone(),
        token,
        operation: Known::Known(operation),
        breakpoints: None,
    };
    let paused = engine.call(
        c::Method::DebugControl,
        &control(running.token, c::DebugOperation::Pause)
            .encode()
            .unwrap(),
    );
    assert!(paused.field("result").is_some(), "{}", paused.raw());
    // The pause withdraws the asking: its end, without an answer of the engine's.
    let mut seen = until(&mut engine, c::Method::PersonEnded);
    let ended = c::PersonEnded::decode(seen.last().unwrap().field("params").unwrap())
        .unwrap()
        .value;
    assert_eq!((ended.token, ended.answer), (first.token, None));
    let held = loop {
        if let Some(debug) =
            last_debug(&seen).filter(|d| d.state == Known::Known(c::DebugState::Paused))
        {
            break debug;
        }
        seen = until(&mut engine, c::Method::DebugChanged);
    };
    let resumed = engine.call(
        c::Method::DebugControl,
        &control(held.token, c::DebugOperation::Continue)
            .encode()
            .unwrap(),
    );
    assert!(resumed.field("result").is_some(), "{}", resumed.raw());
    let again = asking(until(&mut engine, c::Method::PersonAsked).last().unwrap());
    assert_eq!(
        (again.token, again.step.clone(), again.text.clone()),
        (first.token + 1, first.step.clone(), first.text.clone())
    );
    assert_eq!(
        (again.at.clone(), again.until),
        (first.at.clone(), first.until)
    );
    assert_eq!(again.until.0 - again.at.1.0, again.limit_ms * 1_000_000);
    // The rest of the run is not this test's: a stop ends it.
    let stop = engine.call(
        c::Method::Stop,
        &c::Stop {
            run: started.run.clone(),
        }
        .encode()
        .unwrap(),
    );
    assert!(stop.field("result").is_some(), "{}", stop.raw());
    until(&mut engine, c::Method::Finished);
    engine.shutdown();
}
