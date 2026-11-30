//! FX-PAUSE (FX-CREDIT goal 4): a person's pause and stop given to a simulation run at virtual
//! speed while the `sim.advance` of one of its waits is outstanding, through the real
//! `hbs.exe engine` and `hbs-sim.exe` (the path the app takes). The test `tests/waits.hbt`
//! written here does nothing but wait in its step `Hold` (`repeat` of `wait 1 ms`), so the
//! engine gives one wait after another, and their advances follow each other.
//!
//! The session holds such a signal until the advance's answer went to the engine as the time
//! reached and applies it at the next wait's start, before that wait's advance is sent: the run
//! holds or stops at the instant the simulator is at, and its record ends with its tail. Before
//! the fix a pause withdrew the engine's wait while its advance was outstanding and the answer
//! then went to the engine as the time reached of a wait it no longer had: the run ended as an
//! internal error (`no wait is outstanding`, exit 4, a record without its tail), and a stop left
//! the simulator one wait ahead of the engine.
//!
//! The simulator's instant is read from the record: after a stop no virtual time runs (calls,
//! the safing and its confirmation take none), so the instant the twin gives its value of the
//! end safing's confirming read is the instant the simulator was at when the run held or
//! stopped. Every step waits for an event (a reply, a notification, an exit), never sleeps.
//!
//! Between two advances the run also writes its record lines, so a signal from here may come
//! while one is outstanding or just before the next one is sent; the PC decides. Before the fix
//! every signal of this test was applied under an advance (the session took signals nowhere
//! else in such a step), so these tests always failed there. The point where a signal comes is
//! fixed by `session::deferred` in `src/session.rs`, whose replay peer gives it under an advance.
use crate::support;
use futures::{StreamExt, executor::block_on};
use hbs_record::{EventBody, PauseAction, ReadCause, StopKind};
use hbs_rpc::{
    Connection, DevicePolicy, Environment, Event, Events, Intake, LaunchSpec, Message, MessageKind,
    Termination, wait_until,
};
use hbs_schema::{ClockName, Nanos, TimeInterval, TimeSpan};
use hbs_wire::{Known, control as c, device::Body};
use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

/// The handshake of a client that takes the debug and bench control (the app's).
const ENGINE_TRANSCRIPT: &str = include_str!("../../../../fixtures/s4/control/engine.transcript");
const LIMIT: Duration = Duration::from_secs(60);
/// The app's heartbeat interval (`hbs_cli.md` 22.5: the lease is 3 s).
const HEARTBEAT: Duration = Duration::from_millis(500);

/// The engine mode of an install, initialized as the app initializes it.
struct Engine {
    connection: Connection,
    events: Events,
    /// The engine's diagnostic bytes, for the messages of failed assertions.
    stderr: Vec<u8>,
    /// When the next heartbeat is due.
    heartbeat: Instant,
}

impl Engine {
    fn launch(executable: &Path, project: &Path) -> Self {
        let (connection, events) = block_on(hbs_rpc::connect_device(
            LaunchSpec {
                executable: executable.to_path_buf(),
                args: vec![OsString::from("engine")],
                cwd: project.to_path_buf(),
                environment: Environment::ExplicitOnly(Vec::new()),
                termination: Termination::SafeOnEof,
            },
            DevicePolicy {
                classify: |_| Intake::Normal,
                reserve: 1,
            },
        ))
        .unwrap();
        let mut engine = Self {
            connection,
            events,
            stderr: Vec::new(),
            heartbeat: Instant::now(),
        };
        let initialize = ENGINE_TRANSCRIPT
            .lines()
            .filter_map(|line| line.strip_prefix("> "))
            .map(|line| Message::parse(line.as_bytes()).unwrap())
            .next()
            .unwrap();
        let answer = engine.call(c::Method::Initialize, initialize.field("params").unwrap());
        assert!(answer.field("result").is_some(), "{}", answer.raw());
        engine
    }

    fn said(&self) -> String {
        String::from_utf8_lossy(&self.stderr).into_owned()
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

    fn notify(&self, method: c::Method, body: &impl Body) {
        self.connection
            .notify(method.as_str(), Some(&body.encode().unwrap()))
            .unwrap();
    }

    /// The next notification, a credit given back for each progress; a heartbeat while the
    /// engine is quiet (the one real-time bound of a control owner), the engine's stderr kept.
    fn next(&mut self, run: &str) -> Message {
        let until = Instant::now() + LIMIT;
        loop {
            assert!(
                Instant::now() < until,
                "no event within the limit: {}",
                self.said()
            );
            let slice = self.keep();
            match wait_until(&mut self.events.next(), slice) {
                Ok(Some(Event::Message(message))) => {
                    if is(&message, c::Method::Progress) {
                        self.notify(
                            c::Method::Credit,
                            &c::Credit {
                                run: run.to_owned(),
                            },
                        );
                    }
                    return message;
                }
                Ok(Some(Event::Stderr(bytes))) => self.stderr.extend(bytes),
                Err(_) => {}
                other => panic!("{other:?}: {}", self.said()),
            }
        }
    }

    /// A debug operation the engine takes.
    fn control(&mut self, run: &str, token: u64, operation: c::DebugOperation) {
        let request = c::DebugControl {
            run: run.to_owned(),
            token,
            operation: Known::Known(operation),
            breakpoints: None,
        };
        let answer = self.call(c::Method::DebugControl, &request.encode().unwrap());
        assert!(
            answer.field("result").is_some(),
            "{operation:?}: {}: {}",
            answer.raw(),
            self.said()
        );
    }

    /// The run's reports until it says it is in `state`, which must come within the limit and
    /// before the run ends (the waits' progress keeps coming while it runs).
    fn until(&mut self, run: &str, state: c::DebugState) -> c::DebugChanged {
        let limit = Instant::now() + LIMIT;
        loop {
            assert!(
                Instant::now() < limit,
                "no {state:?} within the limit: {}",
                self.said()
            );
            let message = self.next(run);
            assert!(
                !is(&message, c::Method::Finished),
                "the run ended before {state:?}: {}\n{}",
                message.raw(),
                self.said()
            );
            if let Some(report) = changed(&message)
                && report.state == Known::Known(state)
            {
                return report;
            }
        }
    }

    /// The run's reports until it says it is in the step `Hold`: the latest debug token.
    fn in_hold(&mut self, run: &str) -> u64 {
        let mut token = None;
        loop {
            let message = self.next(run);
            assert!(
                !is(&message, c::Method::Finished),
                "the run ended: {}\n{}",
                message.raw(),
                self.said()
            );
            if let Some(report) = changed(&message) {
                token = Some(report.token);
            }
            if is(&message, c::Method::Progress) {
                let progress = c::Progress::decode(message.field("params").unwrap())
                    .unwrap()
                    .value;
                if let Some(token) = token
                    && progress.frames.iter().any(|frame| frame.title == "Hold")
                {
                    return token;
                }
            }
        }
    }

    /// The notifications until `run.finished`.
    fn finished(&mut self, run: &str) -> c::Finished {
        loop {
            let message = self.next(run);
            if is(&message, c::Method::Finished) {
                return c::Finished::decode(message.field("params").unwrap())
                    .unwrap()
                    .value;
            }
        }
    }

    fn close(self) {
        self.connection.close_stdin();
        let reaped = self.connection.reap_within(LIMIT);
        assert!(
            matches!(
                reaped,
                hbs_rpc::Reaped::Exited(hbs_rpc::Exit { code: Some(0) })
            ),
            "{reaped:?}"
        );
    }
}

fn is(message: &Message, method: c::Method) -> bool {
    matches!(&message.kind, MessageKind::Notification { method: got } if got == method.as_str())
}

fn changed(message: &Message) -> Option<c::DebugChanged> {
    is(message, c::Method::DebugChanged).then(|| {
        c::DebugChanged::decode(message.field("params").unwrap())
            .unwrap()
            .value
    })
}

/// The saved file `relative` of `project` with its digest.
fn pin(project: &Path, relative: &str) -> c::InputFile {
    c::InputFile {
        path: relative.to_owned(),
        sha256: hbs_files::digest(&fs::read(project.join(relative)).unwrap())
            .hex()
            .to_owned(),
    }
}

const WAITS: &str = "tests/waits.hbt";
const NOVA_A: [&str; 2] = ["duts/nova_a.dut.toml", "duts/nova_base.dut.toml"];

/// An install with the real simulator and a copy of the regression project
/// `fixtures/s8/multi_profile`, with [`WAITS`] written here: in its step `Hold` nothing but waits
/// of the virtual clock, many more than the run takes before the test stops it. The install's
/// `hbs.exe`, the project and the case folder.
fn layout() -> (PathBuf, PathBuf, PathBuf) {
    support::assert_user_place_holds_nothing();
    let folder = support::case_folder();
    let exe = support::install(&folder.join("install"), support::Simulator::Real);
    let project = folder.join("project");
    support::copy_tree(
        &support::in_repository("fixtures/s8/multi_profile"),
        &project,
    );
    fs::write(
        project.join(WAITS),
        "uses supply main\n\ntest Many waits\n  id many_waits\n  main.off\n  step Hold\n    \
         repeat 1000000\n      wait 1 ms\n  expect main.output == off\n",
    )
    .unwrap();
    (exe, project, folder)
}

/// The debug start of [`WAITS`] on `nova_a` at virtual speed into `out`, pinned to the run input
/// digest the engine names when it refuses a placeholder.
fn debug_start(engine: &mut Engine, project: &Path, out: &Path) -> c::Started {
    let mut debug = c::DebugStart {
        start: c::Start {
            bench_session: None,
            tests: vec![pin(project, WAITS)],
            profile_chain: NOVA_A.iter().map(|dut| pin(project, dut)).collect(),
            input_sha256: Some("0".repeat(64)),
            test_inputs: Vec::new(),
            target: Known::Known(c::Target::Simulated),
            selection: c::Selection {
                tests: Vec::new(),
                tags: Vec::new(),
            },
            output_parent: out.to_str().unwrap().to_owned(),
            monitor: None,
            images: Vec::new(),
            real_time: None,
            requested_by: None,
        },
        breakpoints: Vec::new(),
        pause_on_failure: false,
        inspect: None,
    };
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
    match reply(engine.call(c::Method::DebugStart, &debug.encode().unwrap())) {
        c::StartReply::Started(started) => started,
        other => panic!("{other:?}: {}", engine.said()),
    }
}

/// The instant of a report on the virtual clock.
fn instant(report: &c::DebugChanged) -> Nanos {
    match report.at {
        Some((Known::Known(ClockName::Virtual), at)) => at,
        ref other => panic!("a report without its instant of the virtual clock: {other:?}"),
    }
}

/// What the record of a finished run says of where it held and stopped: its pause lines, its
/// stop lines, and the end safing's confirming reads.
struct Record {
    pauses: Vec<(PauseAction, Nanos, ClockName)>,
    stops: Vec<(StopKind, Nanos, ClockName)>,
    confirms: Vec<Confirm>,
    /// The record, line by line, for the messages of failed assertions.
    lines: Vec<String>,
}

/// A confirming read of the end safing: the engine's interval of the read, and the instants of
/// the simulator's clock its values carry.
struct Confirm {
    engine: Option<TimeSpan>,
    values: Vec<TimeInterval>,
}

fn record(finished: &c::Finished) -> Record {
    let folder = Path::new(&finished.directory);
    let lines = support::record_lines(folder);
    let read = hbs_run_store::read_run(folder).unwrap();
    assert!(
        matches!(
            read.events.last().map(|event| &event.body),
            Some(EventBody::Tail)
        ),
        "a record without its tail: {lines:#?}"
    );
    let mut record = Record {
        pauses: Vec::new(),
        stops: Vec::new(),
        confirms: Vec::new(),
        lines,
    };
    for event in &read.events {
        match &event.body {
            EventBody::Pause(pause) => record.pauses.push((pause.action, pause.at, pause.clock)),
            EventBody::Stop(stop) => record.stops.push((stop.kind, stop.at, stop.clock)),
            EventBody::Read(read) if read.cause == ReadCause::SafeConfirm => {
                record.confirms.push(Confirm {
                    engine: read.t,
                    values: read
                        .values
                        .iter()
                        .map(|value| {
                            assert_eq!(value.clock, ClockName::Virtual, "{value:?}");
                            value.t
                        })
                        .collect(),
                });
            }
            _ => {}
        }
    }
    record
}

impl Record {
    /// The end safing confirmed the safe state with one read at `at` on the engine's clock,
    /// whose values the simulator gave at `at` on its own: the simulator was where the engine
    /// was.
    fn confirmed_at(&self, at: Nanos) {
        assert!(
            !self.confirms.is_empty(),
            "no confirming read: {:#?}",
            self.lines
        );
        for confirm in &self.confirms {
            assert_eq!(
                confirm.engine,
                Some(TimeSpan { start: at, end: at }),
                "{:#?}",
                self.lines
            );
            assert!(!confirm.values.is_empty(), "{:#?}", self.lines);
            for value in &confirm.values {
                assert_eq!(
                    *value,
                    TimeInterval {
                        earliest: Some(at),
                        latest: at
                    },
                    "the simulator's instant is not the engine's {at:?}: {:#?}",
                    self.lines
                );
            }
        }
    }
}

/// Acceptance 1 and 2: a pause among the waits holds the run (`Paused`), at the instant the
/// simulator is at; [Continue] goes on from there and a second pause among the waits holds it
/// again; a stop at that pause is taken, and the run ends complete (`run.finished` complete, the
/// stopped run's 2, a record with its tail). The record holds the pause, its resume at the same
/// instant (the virtual clock does not run while paused), the second pause, the stop there, and
/// the end safing's confirming read at that instant on both clocks. The slips: the advance's
/// answer given to the engine after the pause withdrew its wait (the run ends as an internal
/// error, exit 4, no tail), the answer dropped and the pause held at the wait's start (the
/// simulator one wait ahead: the confirming read's values at another instant than the engine's),
/// the signal lost (no `Paused`) or applied twice (a second pause line, or the pause refused).
#[test]
fn a_pause_among_waits_holds_the_run_where_the_simulator_is() {
    if support::supervised("fx_pause::a_pause_among_waits_holds_the_run_where_the_simulator_is") {
        return;
    }
    let (exe, project, folder) = layout();
    let mut engine = Engine::launch(&exe, &project);
    let started = debug_start(&mut engine, &project, &folder.join("runs"));
    let run = started.run.as_str();
    let token = engine.in_hold(run);
    engine.control(run, token, c::DebugOperation::Pause);
    let first = engine.until(run, c::DebugState::Paused);
    assert_eq!(
        first.frames.last().map(|frame| frame.title.as_str()),
        Some("Hold"),
        "{first:?}"
    );
    let held = instant(&first);
    engine.control(run, first.token, c::DebugOperation::Continue);
    let running = engine.until(run, c::DebugState::Running);
    engine.control(run, running.token, c::DebugOperation::Pause);
    let second = engine.until(run, c::DebugState::Paused);
    let stopped = instant(&second);
    assert!(stopped >= held, "{first:?}, {second:?}");
    engine.control(run, second.token, c::DebugOperation::Stop);
    let finished = engine.finished(run);
    assert!(finished.complete, "{finished:?}: {}", engine.said());
    assert_eq!(finished.exit_code, 2, "{}", engine.said());
    let record = record(&finished);
    assert_eq!(
        record.pauses,
        [
            (PauseAction::Paused, held, ClockName::Virtual),
            (PauseAction::Resumed, held, ClockName::Virtual),
            (PauseAction::Paused, stopped, ClockName::Virtual),
        ],
        "{:#?}",
        record.lines
    );
    assert_eq!(
        record.stops,
        [(StopKind::Stop, stopped, ClockName::Virtual)],
        "{:#?}",
        record.lines
    );
    record.confirmed_at(stopped);
    engine.close();
}

/// Acceptance 3: a debug stop among the waits (the run not paused) is taken at the next wait's
/// start, after the outstanding advance's answer reached the engine: the run ends complete with
/// the stopped run's 2 and a record with its tail, the stop line at the instant the simulator is
/// at, and the end safing's confirming read at that instant on both clocks. The slip: the stop
/// applied while the advance is outstanding (the engine stops at the wait's start, the answer
/// dropped, the safing sent while the advance is still outstanding: the simulator's instant of
/// the confirming read is one wait after the engine's).
#[test]
fn a_stop_among_waits_stops_the_run_where_the_simulator_is() {
    if support::supervised("fx_pause::a_stop_among_waits_stops_the_run_where_the_simulator_is") {
        return;
    }
    let (exe, project, folder) = layout();
    let mut engine = Engine::launch(&exe, &project);
    let started = debug_start(&mut engine, &project, &folder.join("runs"));
    let run = started.run.as_str();
    let token = engine.in_hold(run);
    engine.control(run, token, c::DebugOperation::Stop);
    let finished = engine.finished(run);
    assert!(finished.complete, "{finished:?}: {}", engine.said());
    assert_eq!(finished.exit_code, 2, "{}", engine.said());
    let record = record(&finished);
    let [(StopKind::Stop, at, ClockName::Virtual)] = record.stops[..] else {
        panic!("{:?}: {:#?}", record.stops, record.lines);
    };
    record.confirmed_at(at);
    engine.close();
}
