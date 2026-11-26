//! FX-CREDIT goal 4 (the FX-START report's path read in the code): a person's pause given to a
//! simulation run at virtual speed while its `sim.advance` is outstanding, through the real
//! `hbs.exe engine` and `hbs-sim.exe`.
use crate::support;
use futures::{StreamExt, executor::block_on};
use hbs_rpc::{
    Connection, DevicePolicy, Environment, Event, Events, Intake, LaunchSpec, Message, MessageKind,
    Termination, wait_until,
};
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

/// The engine mode of an install, initialized as the app initializes it.
struct Engine {
    connection: Connection,
    events: Events,
    /// The engine's diagnostic bytes, for the messages of failed assertions.
    stderr: Vec<u8>,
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

    fn call(&mut self, method: c::Method, params: &hbs_rpc::RawValue) -> Message {
        let mut pending = self
            .connection
            .request(method.as_str(), Some(params))
            .unwrap();
        wait_until(&mut pending, LIMIT).unwrap().unwrap()
    }

    fn notify(&self, method: c::Method, body: &impl Body) {
        self.connection
            .notify(method.as_str(), Some(&body.encode().unwrap()))
            .unwrap();
    }

    /// The next notification; a heartbeat while the engine is quiet (the one real-time bound of
    /// a control owner), the engine's stderr kept.
    fn next(&mut self) -> Message {
        let until = Instant::now() + LIMIT;
        loop {
            assert!(
                Instant::now() < until,
                "no event within the limit: {}",
                self.said()
            );
            match wait_until(&mut self.events.next(), Duration::from_millis(500)) {
                Ok(Some(Event::Message(message))) => return message,
                Ok(Some(Event::Stderr(bytes))) => self.stderr.extend(bytes),
                Err(_) => self.notify(c::Method::Heartbeat, &c::Heartbeat {}),
                other => panic!("{other:?}: {}", self.said()),
            }
        }
    }

    fn credit(&self, run: &str) {
        self.notify(
            c::Method::Credit,
            &c::Credit {
                run: run.to_owned(),
            },
        );
    }
}

fn is(message: &Message, method: c::Method) -> bool {
    matches!(&message.kind, MessageKind::Notification { method: got } if got == method.as_str())
}

fn pin(project: &Path, relative: &str) -> c::InputFile {
    c::InputFile {
        path: relative.to_owned(),
        sha256: hbs_files::digest(&fs::read(project.join(relative)).unwrap())
            .hex()
            .to_owned(),
    }
}

fn changed(message: &Message) -> Option<c::DebugChanged> {
    is(message, c::Method::DebugChanged).then(|| {
        c::DebugChanged::decode(message.field("params").unwrap())
            .unwrap()
            .value
    })
}

fn control(run: &str, token: u64, operation: c::DebugOperation) -> c::DebugControl {
    c::DebugControl {
        run: run.to_owned(),
        token,
        operation: Known::Known(operation),
        breakpoints: None,
    }
}

/// An install with the real simulator and a copy of the regression project
/// `fixtures/s8/multi_profile`, with the test `tests/waits.hbt` written here: in its step `Hold`
/// nothing but waits of the virtual clock, more than the run can take before a pause comes.
fn layout() -> (PathBuf, PathBuf, PathBuf) {
    support::assert_user_place_holds_nothing();
    let folder = support::case_folder();
    let exe = support::install(&folder.join("install"), support::Simulator::Real);
    let project = folder.join("project");
    support::copy_tree(&support::in_repository("fixtures/s8/multi_profile"), &project);
    fs::write(
        project.join(WAITS),
        "uses supply main\n\ntest Many waits\n  id many_waits\n  main.off\n  step Hold\n    \
         repeat 1000000\n      wait 1 ms\n  expect main.output == off\n",
    )
    .unwrap();
    (exe, project, folder)
}

const WAITS: &str = "tests/waits.hbt";
const NOVA_A: [&str; 2] = ["duts/nova_a.dut.toml", "duts/nova_base.dut.toml"];

/// The debug start of [`WAITS`] on `nova_a` at virtual speed, pinned to the run input digest the
/// engine names when it refuses a placeholder.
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
        },
        breakpoints: Vec::new(),
        pause_on_failure: false,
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

#[test]
fn a_pause_among_waits_at_virtual_speed_holds_the_run() {
    if support::supervised("fx_credit::a_pause_among_waits_at_virtual_speed_holds_the_run") {
        return;
    }
    let (exe, project, folder) = layout();
    let mut engine = Engine::launch(&exe, &project);
    let started = debug_start(&mut engine, &project, &folder.join("runs"));
    // The run's reports until it says it is in the step `Hold`, the latest debug token kept.
    let mut token = None;
    loop {
        let message = engine.next();
        assert!(
            !is(&message, c::Method::Finished),
            "the run ended: {}",
            message.raw()
        );
        if let Some(report) = changed(&message) {
            token = Some(report.token);
        }
        if is(&message, c::Method::Progress) {
            engine.credit(&started.run);
            let progress = c::Progress::decode(message.field("params").unwrap())
                .unwrap()
                .value;
            if progress.frames.iter().any(|frame| frame.title == "Hold") && token.is_some() {
                break;
            }
        }
    }
    let answer = engine.call(
        c::Method::DebugControl,
        &control(&started.run, token.unwrap(), c::DebugOperation::Pause)
            .encode()
            .unwrap(),
    );
    assert!(answer.field("result").is_some(), "{}", answer.raw());
    let paused = loop {
        let message = engine.next();
        if is(&message, c::Method::Progress) {
            engine.credit(&started.run);
        }
        if is(&message, c::Method::Finished) {
            panic!(
                "the run ended instead of pausing: {}\n{}",
                message.raw(),
                engine.said()
            );
        }
        if let Some(report) = changed(&message)
            && report.state == Known::Known(c::DebugState::Paused)
        {
            break report;
        }
    };
    let answer = engine.call(
        c::Method::DebugControl,
        &control(&started.run, paused.token, c::DebugOperation::Stop)
            .encode()
            .unwrap(),
    );
    if answer.field("result").is_none() {
        let mut rest = Vec::new();
        while let Ok(Some(event)) = wait_until(&mut engine.events.next(), Duration::from_secs(2)) {
            match event {
                Event::Stderr(bytes) => engine.stderr.extend(bytes),
                Event::Message(message) => rest.push(message.raw().to_owned()),
                _ => {}
            }
        }
        panic!(
            "{}\npaused: {paused:?}\nlater: {rest:?}\nstderr: {}",
            answer.raw(),
            engine.said()
        );
    }
    loop {
        let message = engine.next();
        if is(&message, c::Method::Progress) {
            engine.credit(&started.run);
        }
        if is(&message, c::Method::Finished) {
            break;
        }
    }
    engine.connection.close_stdin();
    let _ = engine.connection.reap_within(LIMIT);
}
