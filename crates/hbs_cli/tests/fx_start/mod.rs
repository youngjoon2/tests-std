//! FX-START (FR judgment 96 wave 3; FR-GAP-10 (2), FR-GAP-14, FR-FNB-27; `hbs_wire.md`
//! 25.1.1): the start request's new members through the real `hbs.exe engine` and `hbs-sim.exe`,
//! the path the app takes.
//!
//! - Two test files and a tag in one start, each file with its own run digest: the record is the
//!   record of `hbs run` of the same inputs (header masked); each file's digest is the one `hbs
//!   run` of that file alone writes in its header; a wrong one is refused before any folder.
//! - An image override: the record is the one of `hbs run --image` (the header holds the hash
//!   of the file chosen); with the profile's pinned digest the other file is a preflight refusal.
//! - Real speed: the record is the record without it; the run takes at least its virtual waits
//!   on the wall clock (a lower bound, never an upper one); a debugger's pause lands inside a
//!   long wait and holds the run there.
//!
//! The projects are copies of the regression fixture `fixtures/s8/multi_profile` and of the
//! example `fixtures/s2/example`; the files written here are named in each test. Every process
//! test waits for events (a reply, a notification, an exit), never sleeps.
use crate::support;
use futures::{StreamExt, executor::block_on};
use hbs_record::{EventBody, Header};
use hbs_rpc::{
    Connection, DevicePolicy, Environment, Event, Events, Intake, LaunchSpec, Message, MessageKind,
    Termination, wait_until,
};
use hbs_schema::{ClockName, Nanos};
use hbs_wire::{Known, control as c, device::Body, record::mask_header};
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
            let slice = self.keep();
            match wait_until(&mut self.events.next(), slice) {
                Ok(Some(Event::Message(message))) => return message,
                Ok(Some(Event::Stderr(bytes))) => self.stderr.extend(bytes),
                Err(_) => {}
                other => panic!("{other:?}: {}", self.said()),
            }
        }
    }

    /// The reply of a start of `method`.
    fn start(&mut self, method: c::Method, params: &hbs_rpc::RawValue) -> c::StartReply {
        let answer = self.call(method, params);
        let Some(result) = answer.field("result") else {
            panic!("{}: {}", answer.raw(), self.said());
        };
        c::StartReply::decode(result).unwrap().value
    }

    /// A start that started.
    fn started(&mut self, method: c::Method, params: &hbs_rpc::RawValue) -> c::Started {
        match self.start(method, params) {
            c::StartReply::Started(started) => started,
            other => panic!("{other:?}: {}", self.said()),
        }
    }

    /// The notifications until `run.finished`, a credit given back for each progress.
    fn finished(&mut self, run: &str) -> c::Finished {
        loop {
            let message = self.next();
            if is(&message, c::Method::Progress) {
                self.credit(run);
            }
            if is(&message, c::Method::Finished) {
                return c::Finished::decode(message.field("params").unwrap())
                    .unwrap()
                    .value;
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

/// The saved file `relative` of `project` with its digest.
fn pin(project: &Path, relative: &str) -> c::InputFile {
    c::InputFile {
        path: relative.to_owned(),
        sha256: hbs_files::digest(&fs::read(project.join(relative)).unwrap())
            .hex()
            .to_owned(),
    }
}

/// The run folder of `hbs run <words> --out <out>` in `project` (a code of a run that wrote its
/// record: 0 to 4).
fn command_line(exe: &Path, project: &Path, words: &[&str], out: &Path) -> PathBuf {
    let mut all: Vec<OsString> = words.iter().map(OsString::from).collect();
    all.push(OsString::from("--out"));
    all.push(out.as_os_str().to_owned());
    let ran = support::run_hbs(exe, &all, project);
    assert!(
        matches!(ran.exit_code, Some(0..=4)),
        "{:?}: {}",
        ran.exit_code,
        String::from_utf8_lossy(&ran.stderr)
    );
    support::run_folder(out)
}

/// The lines of the record of `folder`, its header masked (`hbs_wire.md` 8).
fn masked(folder: &Path) -> Vec<String> {
    let mut lines = support::record_lines(folder);
    lines[0] = mask_header(&lines[0]).unwrap();
    lines
}

fn header(folder: &Path) -> Header {
    hbs_run_store::fold_run(folder).unwrap().header
}

/// An install with the real simulator and a copy of `fixture` as its project: `hbs.exe`, the
/// project and the case folder.
fn layout(fixture: &str) -> (PathBuf, PathBuf, PathBuf) {
    support::assert_user_place_holds_nothing();
    let folder = support::case_folder();
    let exe = support::install(&folder.join("install"), support::Simulator::Real);
    let project = folder.join("project");
    support::copy_tree(&support::in_repository(fixture), &project);
    (exe, project, folder)
}

/// A simulated start of `tests` on the profile chain `chain` into `out`, no selection, no
/// digest of the run yet.
fn start_of(project: &Path, tests: &[&str], chain: &[&str], out: &Path) -> c::Start {
    c::Start {
        bench_session: None,
        tests: tests.iter().map(|test| pin(project, test)).collect(),
        profile_chain: chain.iter().map(|dut| pin(project, dut)).collect(),
        input_sha256: None,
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
    }
}

const NOVA_A: [&str; 2] = ["duts/nova_a.dut.toml", "duts/nova_base.dut.toml"];

/// Acceptance 1, the first case, at the engine: two test files and a tag in one start, each file
/// with the run digest of a run of it alone (what the app's workspace makes of each file it
/// analyses). The run is `hbs run a b --tag smoke`'s: the same record, header masked, with both
/// files in its header. A start with the files' digests swapped is refused before any folder,
/// naming the first file's two digests. The slips: the second file dropped, the per-file digests
/// compared with the whole run's, the profiles a file lists (`nova_can.hbt`: `duts nova_a
/// nova_b`) counted in the other file's digest, a refusal after a folder was made.
#[test]
fn two_files_and_a_tag_are_the_command_lines_run() {
    if support::supervised("fx_start::two_files_and_a_tag_are_the_command_lines_run") {
        return;
    }
    let (exe, project, folder) = layout("fixtures/s8/multi_profile");
    let (a, b) = ("tests/all_boards.hbt", "tests/nova_can.hbt");
    let alone = |test: &str, out: &str| {
        let run = command_line(
            &exe,
            &project,
            &["run", test, "--dut", NOVA_A[0], "--simulated"],
            &folder.join(out),
        );
        header(&run).input_digest.hex().to_owned()
    };
    let (digest_a, digest_b) = (alone(a, "alone-a"), alone(b, "alone-b"));
    assert_ne!(digest_a, digest_b);
    let cli = command_line(
        &exe,
        &project,
        &[
            "run",
            a,
            b,
            "--dut",
            NOVA_A[0],
            "--simulated",
            "--tag",
            "smoke",
        ],
        &folder.join("cli"),
    );
    let mut engine = Engine::launch(&exe, &project);
    let out = folder.join("engine");
    let mut start = start_of(&project, &[a, b], &NOVA_A, &out);
    start.selection.tags = vec!["smoke".to_owned()];
    start.test_inputs = vec![digest_b.clone(), digest_a.clone()];
    let c::StartReply::NotStarted(refused) =
        engine.start(c::Method::Start, &start.encode().unwrap())
    else {
        panic!("a start with the files' digests swapped started");
    };
    assert_eq!(
        refused.reason,
        c::RefusalData::DigestMismatch {
            path: None,
            expected: digest_b.clone(),
            actual: digest_a.clone(),
        }
    );
    assert!(!out.exists());
    start.test_inputs = vec![digest_a, digest_b];
    let started = engine.started(c::Method::Start, &start.encode().unwrap());
    let finished = engine.finished(&started.run);
    assert!(finished.complete);
    let run = Path::new(&finished.directory);
    assert_eq!(masked(run), masked(&cli));
    let tests: Vec<String> = header(run)
        .inputs
        .iter()
        .filter(|input| input.kind == hbs_record::InputKind::Test)
        .map(|input| input.path.clone())
        .collect();
    assert_eq!(tests, [a, b]);
    engine.close();
}

/// Acceptance 1, the third case, at the engine (FR-FNB-27): an image override of a start is the
/// command line's `--image`: the record is the one of `hbs run --image` and its header holds the
/// hash of the file chosen, not of the profile's. With a copy of the profile that pins its own
/// file's digest (written here, `duts/ecu_pin.dut.toml`) the other file is the preflight refusal
/// `image-digest-mismatch` (design 7 "가드와 한계"), as on the command line. The slips: the
/// override dropped (the profile's file hashed), the override taken over a pin, another stage's
/// refusal.
#[test]
fn an_image_override_is_the_command_lines_and_a_pin_refuses_another_file() {
    if support::supervised(
        "fx_start::an_image_override_is_the_command_lines_and_a_pin_refuses_another_file",
    ) {
        return;
    }
    let (exe, project, folder) = layout("fixtures/s2/example");
    let profile = fs::read_to_string(project.join("duts/ecu_a.dut.toml")).unwrap();
    let own = hbs_files::digest(&fs::read(project.join("build/ecu_a/app.elf")).unwrap());
    let other = hbs_files::digest(&fs::read(project.join("build/ecu_b/app.elf")).unwrap());
    assert_ne!(own, other);
    let pinned = profile
        .replacen("name = \"ecu_a\"", "name = \"ecu_pin\"", 1)
        .replacen(
            "app = \"../build/ecu_a/app.elf\"",
            &format!(
                "app = {{ path = \"../build/ecu_a/app.elf\", sha256 = \"{}\" }}",
                own.as_str()
            ),
            1,
        );
    assert!(pinned.contains("ecu_pin") && pinned.contains(own.as_str()));
    fs::write(project.join("duts/ecu_pin.dut.toml"), pinned).unwrap();
    let test = "tests/s2_flash.hbt";
    let image = project.join("build/ecu_b/app.elf");
    let override_arg = format!("app={}", image.display());
    let mut engine = Engine::launch(&exe, &project);
    let mut records = Vec::new();
    for dut in ["duts/ecu_a.dut.toml", "duts/ecu_pin.dut.toml"] {
        let out = Path::new(dut)
            .file_stem()
            .unwrap()
            .to_str()
            .unwrap()
            .to_owned();
        let cli = command_line(
            &exe,
            &project,
            &[
                "run",
                test,
                "--dut",
                dut,
                "--simulated",
                "--image",
                &override_arg,
            ],
            &folder.join(format!("cli-{out}")),
        );
        let mut start = start_of(
            &project,
            &[test],
            &[dut],
            &folder.join(format!("engine-{out}")),
        );
        start.images = vec![c::ImageInput {
            name: "app".to_owned(),
            path: image.to_str().unwrap().to_owned(),
        }];
        start.input_sha256 = Some(header(&cli).input_digest.hex().to_owned());
        let started = engine.started(c::Method::Start, &start.encode().unwrap());
        let finished = engine.finished(&started.run);
        let run = Path::new(&finished.directory);
        assert_eq!(masked(run), masked(&cli), "{dut}");
        let images: Vec<(String, hbs_schema::Digest)> = header(run)
            .images
            .iter()
            .map(|image| (image.name.as_str().to_owned(), image.input.clone()))
            .collect();
        assert_eq!(images, [("app".to_owned(), other.clone())], "{dut}");
        let refusals: Vec<String> = hbs_run_store::read_run(run)
            .unwrap()
            .events
            .iter()
            .filter_map(|event| match &event.body {
                EventBody::Refused(refused) => Some(refused.preflight.clone()),
                _ => None,
            })
            .flatten()
            .map(|refusal| refusal.kind)
            .collect();
        records.push((finished.exit_code, refusals));
    }
    let [(code, refusals), (pinned_code, pinned_refusals)] = records.as_slice() else {
        panic!("two runs");
    };
    assert!(refusals.is_empty(), "{refusals:?}");
    assert_ne!(*code, 2);
    assert_eq!(*pinned_code, 2);
    assert_eq!(pinned_refusals, &["image-digest-mismatch"]);
    engine.close();
}

/// Acceptance 2 (judgment 1: real speed changes no record byte): the same start with and without
/// `real_time` writes the same record, header masked, the one of `hbs run` of the same inputs;
/// at real speed the run takes at least its virtual waits on the wall clock (`Boot and idle
/// current` waits 300 ms after its procedure): a lower bound only, so no load of the PC makes it
/// fail. The slips: a line written for the pacing, the steps' instants changing a verdict or a
/// sample, real speed that lets the simulation go ahead of the wall clock.
#[test]
fn real_speed_changes_no_byte_of_the_record_and_keeps_behind_the_wall_clock() {
    if support::supervised(
        "fx_start::real_speed_changes_no_byte_of_the_record_and_keeps_behind_the_wall_clock",
    ) {
        return;
    }
    let (exe, project, folder) = layout("fixtures/s8/multi_profile");
    let test = "tests/all_boards.hbt";
    let cli = command_line(
        &exe,
        &project,
        &[
            "run",
            test,
            "--dut",
            NOVA_A[0],
            "--simulated",
            "--tag",
            "smoke",
        ],
        &folder.join("cli"),
    );
    let mut engine = Engine::launch(&exe, &project);
    let mut records = Vec::new();
    for (real_time, out) in [(None, "virtual"), (Some(true), "real")] {
        let mut start = start_of(&project, &[test], &NOVA_A, &folder.join(out));
        start.selection.tags = vec!["smoke".to_owned()];
        start.input_sha256 = Some(header(&cli).input_digest.hex().to_owned());
        start.real_time = real_time;
        let began = Instant::now();
        let started = engine.started(c::Method::Start, &start.encode().unwrap());
        let finished = engine.finished(&started.run);
        let took = began.elapsed();
        assert!(finished.complete);
        if real_time.is_some() {
            assert!(took >= Duration::from_millis(300), "{took:?}");
        }
        records.push(masked(Path::new(&finished.directory)));
    }
    assert_eq!(records[0], records[1]);
    assert_eq!(records[0], masked(&cli));
    engine.close();
}

/// The test of `tests/long_wait.hbt` (written by the tests that use it): `main.off`, then a
/// wait of `seconds` of virtual time in the step `Hold` (line 6), then a check.
fn long_wait(project: &Path, seconds: u32) -> &'static str {
    let test = "tests/long_wait.hbt";
    fs::write(
        project.join(test),
        format!(
            "uses supply main\n\ntest Long wait\n  id long_wait\n  main.off\n  step Hold\n    \
             wait {seconds} s\n  expect main.output == off\n"
        ),
    )
    .unwrap();
    test
}

/// The line of the step `Hold` of [`long_wait`].
const HOLD_LINE: u32 = 6;

/// A debug start of `test` on `nova_a` at real speed, the run digest the one of `hbs run`'s
/// record of the same test.
fn debug_at_real_speed(
    engine: &mut Engine,
    exe: &Path,
    project: &Path,
    folder: &Path,
    test: &str,
) -> c::Started {
    let cli = command_line(
        exe,
        project,
        &["run", test, "--dut", NOVA_A[0], "--simulated"],
        &folder.join("cli"),
    );
    let mut start = start_of(project, &[test], &NOVA_A, &folder.join("engine"));
    start.input_sha256 = Some(header(&cli).input_digest.hex().to_owned());
    start.real_time = Some(true);
    let debug = c::DebugStart {
        start,
        breakpoints: Vec::new(),
        pause_on_failure: false,
        inspect: None,
    };
    engine.started(c::Method::DebugStart, &debug.encode().unwrap())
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

/// A pause sent once the run reports the step `Hold`: the report that the run is paused, which
/// names the step and the instant of the virtual clock it holds at.
fn pause_in_hold(engine: &mut Engine, run: &str) -> c::DebugChanged {
    // The run's reports until it says it is in the step `Hold`; the latest debug token kept.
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
            engine.credit(run);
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
        &control(run, token.unwrap(), c::DebugOperation::Pause)
            .encode()
            .unwrap(),
    );
    assert!(answer.field("result").is_some(), "{}", answer.raw());
    let paused = loop {
        let message = engine.next();
        assert!(
            !is(&message, c::Method::Finished),
            "the run ended instead of pausing: {}",
            message.raw()
        );
        if is(&message, c::Method::Progress) {
            engine.credit(run);
        }
        if let Some(report) = changed(&message)
            && report.state == Known::Known(c::DebugState::Paused)
        {
            break report;
        }
    };
    assert_eq!(
        paused
            .frames
            .last()
            .map(|frame| (frame.title.as_str(), frame.step.line)),
        Some(("Hold", HOLD_LINE)),
        "{paused:?}"
    );
    paused
}

/// The pause lines of the record of `finished`, with their instants and clocks.
fn pauses(finished: &c::Finished) -> Vec<(Nanos, ClockName)> {
    hbs_run_store::read_run(Path::new(&finished.directory))
        .unwrap()
        .events
        .iter()
        .filter_map(|event| match &event.body {
            EventBody::Pause(pause) => Some((pause.at, pause.clock)),
            _ => None,
        })
        .collect()
}

/// FR-GAP-14: at real speed a person's pause lands inside a long wait and holds the run there. A
/// debug start of a test that waits 30 s of virtual time in a step ([`long_wait`]); a pause sent
/// once the run reports that step: the run reports it is paused in that step, at the wait's start
/// on the virtual clock (no virtual instant of the wait is reached before the wall clock went as
/// far), and the record keeps the pause at that instant; a stop then ends it. Without real speed
/// the wait passes at once and the run ends before the pause (`debug_run_ended`). The slips: the
/// pause taken only after the wait (the simulation ahead of the wall clock), the paused instant
/// not the simulator's, the run going on while paused.
#[test]
fn a_pause_at_real_speed_lands_inside_a_long_wait() {
    if support::supervised("fx_start::a_pause_at_real_speed_lands_inside_a_long_wait") {
        return;
    }
    let (exe, project, folder) = layout("fixtures/s8/multi_profile");
    let test = long_wait(&project, 30);
    let mut engine = Engine::launch(&exe, &project);
    let started = debug_at_real_speed(&mut engine, &exe, &project, &folder, test);
    let paused = pause_in_hold(&mut engine, &started.run);
    let Some((clock, at)) = paused.at else {
        panic!("a pause without its instant: {paused:?}");
    };
    assert_eq!(clock, Known::Known(ClockName::Virtual));
    assert!(
        at < Nanos(30_000_000_000),
        "paused at {at:?}, after the wait's end"
    );
    let answer = engine.call(
        c::Method::DebugControl,
        &control(&started.run, paused.token, c::DebugOperation::Stop)
            .encode()
            .unwrap(),
    );
    assert!(answer.field("result").is_some(), "{}", answer.raw());
    let finished = engine.finished(&started.run);
    let pauses = pauses(&finished);
    assert_eq!(
        pauses.first(),
        Some(&(at, ClockName::Virtual)),
        "{pauses:?}"
    );
    engine.close();
}

/// FR-GAP-14, `fix.md` F4 (judgment: the time paused is not caught up): a wait paused at real
/// speed is waited whole after the run goes on. The debug start of [`long_wait`] with 2 s, paused
/// in the step `Hold` at the wait's start, then [Continue]: from the continue to the run's end the
/// wall clock goes at least the wait's 2 s, since no virtual instant of the wait was reached
/// before the pause; and the run ends complete, its record holding the pause and the resume. A
/// lower bound only, so no load of the PC makes it fail. The slips: the wait's wall time counted
/// from the run's start or from before the pause (the run racing through the wait after the
/// continue), the continued wait lost (the run ending with the wait not done), the resume not
/// recorded.
#[test]
fn a_wait_paused_at_real_speed_is_waited_whole_after_it() {
    if support::supervised("fx_start::a_wait_paused_at_real_speed_is_waited_whole_after_it") {
        return;
    }
    let (exe, project, folder) = layout("fixtures/s8/multi_profile");
    let test = long_wait(&project, 2);
    let mut engine = Engine::launch(&exe, &project);
    let started = debug_at_real_speed(&mut engine, &exe, &project, &folder, test);
    let paused = pause_in_hold(&mut engine, &started.run);
    let continued = Instant::now();
    let answer = engine.call(
        c::Method::DebugControl,
        &control(&started.run, paused.token, c::DebugOperation::Continue)
            .encode()
            .unwrap(),
    );
    assert!(answer.field("result").is_some(), "{}", answer.raw());
    let finished = engine.finished(&started.run);
    let took = continued.elapsed();
    assert!(took >= Duration::from_secs(2), "{took:?}");
    assert!(finished.complete);
    assert_eq!(finished.exit_code, 0, "{}", engine.said());
    let pauses = pauses(&finished);
    let Some((_, at)) = paused.at else {
        panic!("a pause without its instant: {paused:?}");
    };
    assert_eq!(
        pauses.first(),
        Some(&(at, ClockName::Virtual)),
        "{pauses:?}"
    );
    assert!(pauses.len() >= 2, "the pause and its resume: {pauses:?}");
    engine.close();
}

/// `fix.md` F1 (나): a model whose rule re-arms itself every nanosecond passes more change
/// instants in the wait of 1 ms than one `sim.advance` may (`hbs_simhost`'s bound, 10 000). At
/// virtual speed the simulator refuses that advance; at real speed the wait is sent as the same
/// one advance once the wall clock went 1 ms, so the simulator refuses it the same way and the
/// record is the one of `hbs run` (header masked), the refusal's words in it. The profile, the
/// model and the test are written here (`duts/busy.dut.toml`, `duts/busy.sim.toml`,
/// `tests/busy.hbt`). The slips: a wait at real speed split into advances each under the bound
/// (the run passes where it fails at virtual speed), another refusal, a record that differs.
#[test]
fn a_model_past_the_step_bound_is_refused_alike_at_real_speed() {
    if support::supervised("fx_start::a_model_past_the_step_bound_is_refused_alike_at_real_speed") {
        return;
    }
    let (exe, project, folder) = layout("fixtures/s8/multi_profile");
    fs::write(
        project.join("duts/busy.dut.toml"),
        "schema = 1\nname = \"busy\"\nsim = \"busy.sim.toml\"\n\n[rail.vbat]\nnominal = \"12 V\"\n\
         min = \"9 V\"\nmax = \"16 V\"\nmax_current = \"1 A\"\n\n[role.main]\ntype = \"supply\"\n\
         feeds = \"vbat\"\n",
    )
    .unwrap();
    // The rule of `hbs_sim`'s activation tests: its draw ends its own condition, so it waits
    // again from the instant it ran and runs again 1 ns later.
    fs::write(
        project.join("duts/busy.sim.toml"),
        "schema = 1\n\n[[rule]]\nwhen = [\"main.current < 100 mA\"]\nafter = \"1 ns\"\ndraw = { \
         role = \"main\", current = \"250 mA\" }\n",
    )
    .unwrap();
    let test = "tests/busy.hbt";
    fs::write(
        project.join(test),
        "uses supply main\n\ntest Busy model\n  id busy\n  main.set voltage=12V limit=500mA\n  \
         main.on\n  wait 1 ms\n  expect main.output == on\n",
    )
    .unwrap();
    let dut = ["duts/busy.dut.toml"];
    let cli = command_line(
        &exe,
        &project,
        &["run", test, "--dut", dut[0], "--simulated"],
        &folder.join("cli"),
    );
    let record = masked(&cli);
    assert!(
        record
            .iter()
            .any(|line| line.contains("more than 10000 change instants")),
        "the virtual clock's run met the bound: {record:#?}"
    );
    let mut engine = Engine::launch(&exe, &project);
    let mut start = start_of(&project, &[test], &dut, &folder.join("engine"));
    start.input_sha256 = Some(header(&cli).input_digest.hex().to_owned());
    start.real_time = Some(true);
    let started = engine.started(c::Method::Start, &start.encode().unwrap());
    let finished = engine.finished(&started.run);
    assert_eq!(masked(Path::new(&finished.directory)), record);
    engine.close();
}
