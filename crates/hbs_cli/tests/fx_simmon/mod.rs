//! FX-SIMMON (FR judgment 97, FR-GAP-22): the monitor of a simulation run, through the real
//! `hbs.exe engine` and `hbs-sim.exe`. The engine half of the hand transcript
//! `fixtures/s9/sim_monitor/run-monitor.transcript`: the batches the engine sends of the
//! project of that folder are the transcript's bytes, every one before `run.finished`, and the
//! run's record is the record of the same run without the monitor.
use crate::support;
use futures::{StreamExt, executor::block_on};
use hbs_rpc::{
    Connection, DevicePolicy, Environment, Event, Events, Intake, LaunchSpec, Message, MessageKind,
    Termination, wait_until,
};
use hbs_wire::{control as c, device::Body};
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

const SCRIPT: &str = include_str!("../../../../fixtures/s9/sim_monitor/run-monitor.transcript");
const LIMIT: Duration = Duration::from_secs(30);
/// The app's heartbeat interval (`hbs_cli.md` 22.5: the lease is 3 s).
const HEARTBEAT: Duration = Duration::from_millis(500);

/// The params of the transcript's `> ` line of `method`.
fn sent(method: c::Method) -> Message {
    SCRIPT
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .map(|line| Message::parse(line.as_bytes()).unwrap())
        .find(|message| {
            matches!(&message.kind, MessageKind::Request { method: name, .. } if name == method.as_str())
        })
        .unwrap_or_else(|| panic!("the transcript sends no {method:?}"))
}

/// The transcript's `< ` lines the engine sends of a run: its batches and its end, in order.
fn received_of_the_run() -> Vec<&'static str> {
    SCRIPT
        .lines()
        .filter_map(|line| line.strip_prefix("< "))
        .filter(|line| {
            let message = Message::parse(line.as_bytes()).unwrap();
            matches!(
                &message.kind,
                MessageKind::Notification { method }
                    if matches!(
                        c::Method::parse(method),
                        Some(c::Method::RunMonitorChanged | c::Method::Finished)
                    )
            )
        })
        .collect()
}

struct Engine {
    connection: Connection,
    events: Events,
    /// The engine's diagnostic bytes, kept for the messages of failed assertions.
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

    fn notify(&mut self, method: c::Method, body: &impl Body) {
        wait_until(
            &mut self
                .connection
                .notify(method.as_str(), Some(&body.encode().unwrap()))
                .unwrap(),
            LIMIT,
        )
        .unwrap()
        .unwrap();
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

/// The transcript's start of `project`'s files into `output`, with `monitor` as given, pinned
/// to the run input digest the engine names when it refuses the transcript's placeholder.
fn start(engine: &mut Engine, project: &Path, output: &Path, monitor: Option<bool>) -> c::Started {
    let mut start = c::Start::decode(sent(c::Method::Start).field("params").unwrap())
        .unwrap()
        .value;
    start.tests = vec![pin(project, "tests/monitor.hbt")];
    start.profile_chain = vec![pin(project, "duts/board_m.dut.toml")];
    start.output_parent = output.to_str().unwrap().to_owned();
    start.monitor = monitor;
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
    let answer = engine.call(c::Method::Start, &start.encode().unwrap());
    // The reply's result, masked, is the transcript's (its request id is the engine's count of
    // this connection's requests, one more for the refused start).
    let result = |line: &str| {
        Message::parse(line.as_bytes())
            .unwrap()
            .field("result")
            .unwrap()
            .get()
            .to_owned()
    };
    let expected = SCRIPT
        .lines()
        .filter_map(|line| line.strip_prefix("< "))
        .find(|line| {
            Message::parse(line.as_bytes())
                .unwrap()
                .field("result")
                .and_then(|result| c::StartReply::decode(result).ok())
                .is_some_and(|reply| matches!(reply.value, c::StartReply::Started(_)))
        })
        .unwrap();
    assert_eq!(
        result(&c::mask_transcript_line(answer.raw()).unwrap()),
        result(expected)
    );
    let c::StartReply::Started(started) = reply(answer) else {
        panic!("the pinned start did not start");
    };
    started
}

/// What the engine sends of the run until its end: the batches (each credited at once with the
/// run's id), masked, and the end, masked; the progress notes are not of the monitor.
fn run_lines(engine: &mut Engine, started: &c::Started) -> Vec<String> {
    let mut lines = Vec::new();
    loop {
        let message = engine.next();
        let MessageKind::Notification { method } = &message.kind else {
            panic!("{}", message.raw());
        };
        match c::Method::parse(method) {
            Some(c::Method::Progress) => continue,
            Some(c::Method::RunMonitorChanged) => {
                let batch = c::MonitorUpdate::decode(message.field("params").unwrap())
                    .unwrap()
                    .value;
                assert_eq!(batch.session, c::MonitorSession::Run(started.run.clone()));
                lines.push(c::mask_transcript_line(message.raw()).unwrap());
                engine.notify(
                    c::Method::RunMonitorCredit,
                    &c::MonitorCredit {
                        session: batch.session,
                        sequence: batch.sequence,
                    },
                );
            }
            Some(c::Method::Finished) => {
                lines.push(c::mask_transcript_line(message.raw()).unwrap());
                return lines;
            }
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
        &support::in_repository("fixtures/s9/sim_monitor/project"),
        &project,
    );
    (executable, project, folder.join("runs"))
}

/// Acceptance 3, the engine half: a simulated start that subscribes its run's monitor gets the
/// run's batches as the hand transcript has them (the projection of a bench connection's, with
/// the source `simulated` and the virtual clock), every one before `run.finished`, whatever the
/// moment of the credits. The slips: the bench's source or the engine clock on a run's batch, a
/// batch sent after the end or lost at it, a batch of a read or a line the record does not have.
#[test]
fn a_subscribed_runs_batches_are_the_hand_transcripts_and_come_before_its_end() {
    if support::supervised(
        "fx_simmon::a_subscribed_runs_batches_are_the_hand_transcripts_and_come_before_its_end",
    ) {
        return;
    }
    let (executable, project, output) = case();
    let mut engine = Engine::launch(&executable, &project);
    let hello = engine.call(
        c::Method::Initialize,
        sent(c::Method::Initialize).field("params").unwrap(),
    );
    assert!(hello.field("result").is_some(), "{}", hello.raw());
    let started = start(&mut engine, &project, &output, Some(true));
    let lines = run_lines(&mut engine, &started);
    assert_eq!(
        lines,
        received_of_the_run(),
        "{}",
        String::from_utf8_lossy(&engine.stderr)
    );
    engine.shutdown();
}

/// Acceptance 4 and judgment 5: the monitor is not the record. The same run with and without
/// the subscription writes the same record lines (the header's run, start time and input paths
/// masked), with the same end; a start without the subscription gets no batch. The slips: a
/// record line written for the monitor, a monitored run that ends otherwise, batches sent to a
/// client that did not ask for them.
#[test]
fn the_record_of_a_monitored_run_is_the_record_without_the_monitor() {
    if support::supervised(
        "fx_simmon::the_record_of_a_monitored_run_is_the_record_without_the_monitor",
    ) {
        return;
    }
    let (executable, project, output) = case();
    let mut engine = Engine::launch(&executable, &project);
    let hello = engine.call(
        c::Method::Initialize,
        sent(c::Method::Initialize).field("params").unwrap(),
    );
    assert!(hello.field("result").is_some(), "{}", hello.raw());
    let mut records = Vec::new();
    for monitor in [None, Some(true)] {
        let started = start(&mut engine, &project, &output, monitor);
        let lines = run_lines(&mut engine, &started);
        let batches = lines
            .iter()
            .filter(|line| line.contains(c::Method::RunMonitorChanged.as_str()))
            .count();
        assert_eq!(batches, if monitor.is_some() { 5 } else { 0 });
        assert_eq!(
            lines.last().map(String::as_str),
            received_of_the_run().last().copied()
        );
        let folder = Path::new(&started.directory);
        let record: Vec<String> = support::record_lines(folder)
            .into_iter()
            .map(|line| hbs_wire::record::mask_header(&line).unwrap())
            .collect();
        records.push(record);
    }
    assert_eq!(records[0], records[1]);
    engine.shutdown();
}
