//! FX-LIVE (FR-GAP-5, FR-UXB-1; design 8 "실시간 들여다보기"): the inspection of a debug halt
//! through the real `hbs.exe engine` and `hbs-sim.exe`. The engine half of the hand transcript
//! `fixtures/s9/live/inspection.transcript`: the halt at the failure of the project of that
//! folder carries what the test holds, the watch armed and no target, as the transcript's bytes;
//! no other observation carries one; a start that did not ask gets none, with the same record.
use crate::support::{self, Lease};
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
    /// The control side's heartbeat.
    lease: Lease,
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
            lease: Lease::new(),
        }
    }

    /// Sends the heartbeat when it is due, whatever else the engine writes: the control owner's
    /// one real-time bound, at the app's interval, so a run slowed by load keeps its lease
    /// (FU3-ENG F3; before, a heartbeat went only after a quiet half second, and none while
    /// progress kept coming or an answer was awaited). The time until the next one.
    fn keep(&mut self) -> Duration {
        self.lease.keep(&self.connection)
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
    start_of(engine, project, output, "tests/live.hbt", (inspect, None))
}

/// [`start`] of the test file `test`, with `inspect` and `values` (UXR-C4) as given.
fn start_of(
    engine: &mut Engine,
    project: &Path,
    output: &Path,
    test: &str,
    (inspect, values): (Option<bool>, Option<bool>),
) -> c::Started {
    let mut debug = c::DebugStart::decode(sent(c::Method::DebugStart).field("params").unwrap())
        .unwrap()
        .value;
    debug.start.tests = vec![pin(project, test)];
    debug.start.profile_chain = vec![pin(project, "duts/board_l.dut.toml")];
    debug.start.output_parent = output.to_str().unwrap().to_owned();
    debug.inspect = inspect;
    debug.values = values;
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

/// A test of the live project's board with names (UXR-W3J): a `let` of the measured voltage at
/// line 7, a `for each` over two voltages whose round copies its variable (lines 8 and 9), the
/// failing `expect` at line 11 (0.25 A after 500 ms) and a `let` after it at line 12.
const NAMES: &str = "uses supply main\n\ntest Names\n  setup\n    main.set voltage=12V limit=2A\n    main.on\n  let supply = main.voltage\n  for each level in 9 V, 12 V\n    let copy = $level\n  wait 500 ms\n  expect main.current in 0.5 A .. 1 A\n  let late = main.current\n  teardown\n    main.off\n";

/// Acceptance ACC-7.44, the host's share, over the real `hbs.exe engine` and `hbs-sim.exe`: a
/// debug start that asks for the values gets at the failure the names of the test in the plan's
/// order (`supply` with its value and the origin `measured`, the loop variable `level` with the
/// last round's value and no origin, its copy `copy` with no origin, `late` not reached:
/// `empty`, no value), and what stopped it: a failure at line 11 whose one verdict line is the
/// record's verdict line of that line, value, origin, evidence and clock as written. A start that
/// asks only for the inspection gets neither member (the bytes of before), and the two runs write
/// the same record: the engine read nothing for the names. The slips: a name not reached sent
/// with a value, a loop variable sent with an origin, the stopping verdict not the record's, the
/// members sent to a start that did not ask, a read made for them.
#[test]
fn a_failure_halt_carries_the_names_and_the_records_verdict_when_asked() {
    if support::supervised(
        "fx_live::a_failure_halt_carries_the_names_and_the_records_verdict_when_asked",
    ) {
        return;
    }
    let (executable, project, output) = case();
    std::fs::write(project.join("tests/names.hbt"), NAMES).unwrap();
    let test = pin(&project, "tests/names.hbt").sha256;
    let mut engine = Engine::launch(&executable, &project);
    let hello = engine.call(
        c::Method::Initialize,
        sent(c::Method::Initialize).field("params").unwrap(),
    );
    assert!(hello.field("result").is_some(), "{}", hello.raw());
    let units = hbs_schema::UnitTable::product();
    let mut records = Vec::new();
    for values in [Some(true), None] {
        let started = start_of(
            &mut engine,
            &project,
            &output,
            "tests/names.hbt",
            (Some(true), values),
        );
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
        let inspection = halts[0].changed.inspection.clone().unwrap();
        let folder = Path::new(&started.directory);
        let lines = support::record_lines(folder);
        if values.is_none() {
            assert_eq!((inspection.bindings, inspection.stopped_by), (None, None));
            records.push(masked(&lines));
            continue;
        }
        let (names, omitted) = inspection.bindings.clone().expect("the names, asked for");
        assert_eq!(omitted, 0);
        let listed: Vec<_> = names
            .iter()
            .map(|b| {
                (
                    b.name.as_str(),
                    b.kind.clone(),
                    b.step.line,
                    b.state.clone(),
                    b.origin.clone(),
                    b.value
                        .as_ref()
                        .map(|v| (v.value.get().to_owned(), v.unit.clone())),
                )
            })
            .collect();
        let volts = |text: &str| Some((format!("\"{text}\""), Some("V".to_owned())));
        let value = Known::Known(c::BindingState::Value);
        let r#let = Known::Known(c::BindingKind::Let);
        assert_eq!(listed.len(), 4, "{listed:#?}");
        assert_eq!(
            (
                &listed[0].0,
                &listed[0].1,
                listed[0].2,
                &listed[0].3,
                &listed[0].4
            ),
            (
                &"supply",
                &r#let,
                7,
                &value,
                &Some(Known::Known(hbs_schema::Origin::Measured))
            )
        );
        assert!(listed[0].5.is_some());
        assert_eq!(
            listed[1],
            (
                "level",
                Known::Known(c::BindingKind::Loop),
                8,
                value.clone(),
                None,
                volts("12")
            )
        );
        assert_eq!(
            listed[2],
            ("copy", r#let.clone(), 9, value, None, volts("12"))
        );
        assert_eq!(
            listed[3],
            (
                "late",
                r#let,
                12,
                Known::Known(c::BindingState::Empty),
                None,
                None
            )
        );
        let stopped = inspection.stopped_by.expect("the cause of the failure");
        assert_eq!(stopped.cause, Known::Known(c::StopCause::Failure));
        assert_eq!(stopped.step.as_ref().map(|s| s.line), Some(11));
        assert_eq!((stopped.verdicts.len(), stopped.verdicts_omitted), (1, 0));
        let sent_line = &stopped.verdicts[0];
        let written: Vec<_> = lines
            .iter()
            .filter_map(|line| {
                match hbs_wire::record::decode_line(line, &units)
                    .unwrap()
                    .value
                    .body
                {
                    hbs_record::EventBody::Verdict(verdict) if verdict.step.line == 11 => {
                        Some(verdict)
                    }
                    _ => None,
                }
            })
            .collect();
        assert_eq!(written.len(), 1);
        let line = &written[0];
        assert_eq!(sent_line.step, line.step);
        assert_eq!(sent_line.mode, Known::Known(line.mode));
        assert_eq!(sent_line.verdict, Known::Known(line.verdict.kind()));
        assert_eq!(sent_line.reason.as_deref(), line.verdict.reason());
        assert_eq!(sent_line.origin, line.origin.map(Known::Known));
        assert_eq!(sent_line.evidence, line.evidence);
        assert_eq!(sent_line.clock, line.clock.map(Known::Known));
        let quantity = match line.value.as_ref().and_then(hbs_record::LineValue::known) {
            Some(hbs_schema::Value::Quantity(q)) => q.clone(),
            other => panic!("the record's value {other:?}"),
        };
        let sent_value = sent_line.value.as_ref().expect("the verdict's value");
        assert_eq!(
            (sent_value.value.get(), sent_value.unit.as_deref()),
            (
                format!("\"{}\"", quantity.value).as_str(),
                Some(quantity.unit.symbol.as_str())
            )
        );
        records.push(masked(&lines));
    }
    assert_eq!(records[0], records[1]);
    engine.shutdown();
}

/// A record's lines with the header masked (its run, time and paths).
fn masked(lines: &[String]) -> Vec<String> {
    lines
        .iter()
        .map(|line| hbs_wire::record::mask_header(line).unwrap())
        .collect()
}

/// A loop over two voltages whose round reads the supply into a `let` after a wait (fix round 1
/// of package UXR-W3J): the breakpoint at the wait (line 7) halts in each round before the
/// round's `let` (line 8) runs.
const ROUNDS: &str = "uses supply main\n\ntest Rounds\n  setup\n    main.set voltage=12V limit=2A\n  for each level in 9 V, 12 V\n    wait 10 ms\n    let seen = main.voltage\n  teardown\n    main.off\n";

/// A name of a halt as the round test compares it: its name, state and value's JSON text.
type Named = (String, Known<c::BindingState>, Option<String>);

/// The names of each breakpoint halt of a debug run of `text` (written to the case's project as
/// `file`) that asks for the values, with its breakpoint at `line` of its first test, continued at
/// each halt until the run ends, over the real `hbs.exe engine` and `hbs-sim.exe`.
fn names_at_breakpoints(file: &str, text: &str, line: u32) -> Vec<Vec<Named>> {
    let (executable, project, output) = case();
    std::fs::write(project.join(file), text).unwrap();
    let pinned = pin(&project, file);
    let mut engine = Engine::launch(&executable, &project);
    let hello = engine.call(
        c::Method::Initialize,
        sent(c::Method::Initialize).field("params").unwrap(),
    );
    assert!(hello.field("result").is_some(), "{}", hello.raw());
    let mut debug = c::DebugStart::decode(sent(c::Method::DebugStart).field("params").unwrap())
        .unwrap()
        .value;
    debug.start.tests = vec![pinned.clone()];
    debug.start.profile_chain = vec![pin(&project, "duts/board_l.dut.toml")];
    debug.start.output_parent = output.to_str().unwrap().to_owned();
    debug.inspect = Some(true);
    debug.values = Some(true);
    debug.breakpoints = vec![hbs_schema::StepRef {
        input: hbs_schema::Digest::new(&format!("sha256:{}", pinned.sha256)).unwrap(),
        line,
        path: vec![hbs_schema::ScopeSeg::File, hbs_schema::ScopeSeg::Test(1)],
    }];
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
    let c::RefusalData::DigestMismatch { actual, .. } = refused.reason else {
        panic!("{:?}", refused.reason);
    };
    debug.start.input_sha256 = Some(actual);
    let c::StartReply::Started(started) =
        reply(engine.call(c::Method::DebugStart, &debug.encode().unwrap()))
    else {
        panic!("the pinned start did not start");
    };
    // The names of each breakpoint halt: (name, state, value text).
    let mut halts: Vec<Vec<Named>> = Vec::new();
    loop {
        let message = engine.next();
        let MessageKind::Notification { method } = &message.kind else {
            panic!("{}", message.raw());
        };
        match c::Method::parse(method) {
            Some(c::Method::Progress) => {}
            Some(c::Method::DebugChanged) => {
                let changed = c::DebugChanged::decode(message.field("params").unwrap())
                    .unwrap()
                    .value;
                if changed.state != Known::Known(c::DebugState::AtBreakpoint) {
                    continue;
                }
                let (names, _) = changed.inspection.unwrap().bindings.unwrap();
                halts.push(
                    names
                        .into_iter()
                        .map(|b| (b.name, b.state, b.value.map(|v| v.value.get().to_owned())))
                        .collect(),
                );
                let go = c::DebugControl {
                    run: started.run.clone(),
                    token: changed.token,
                    operation: Known::Known(c::DebugOperation::Continue),
                    breakpoints: None,
                };
                let answer = engine.call(c::Method::DebugControl, &go.encode().unwrap());
                assert!(answer.field("result").is_some(), "{}", answer.raw());
            }
            Some(c::Method::Finished) => break,
            other => panic!("{other:?}: {}", message.raw()),
        }
    }
    engine.shutdown();
    halts
}

/// Fix round 1 (F1), over the real `hbs.exe engine` and `hbs-sim.exe`: at the breakpoint of the
/// loop's second round the round's `let` `seen` has not run in that round, so it is sent
/// `empty` with no value, not the value the first round read; the loop variable `level` is the
/// second round's `12 V`. The slips: the first round's value sent as the second round's, the
/// loop variable of the first round.
#[test]
fn a_second_rounds_let_is_not_reached_before_it_runs_in_that_round() {
    if support::supervised(
        "fx_live::a_second_rounds_let_is_not_reached_before_it_runs_in_that_round",
    ) {
        return;
    }
    let halts = names_at_breakpoints("tests/rounds.hbt", ROUNDS, 7);
    let value = Known::Known(c::BindingState::Value);
    let empty = Known::Known(c::BindingState::Empty);
    assert_eq!(halts.len(), 2, "{halts:#?}");
    assert_eq!(
        halts[0],
        [
            ("level".to_owned(), value.clone(), Some("\"9\"".to_owned())),
            ("seen".to_owned(), empty.clone(), None),
        ]
    );
    assert_eq!(
        halts[1],
        [
            ("level".to_owned(), value, Some("\"12\"".to_owned())),
            ("seen".to_owned(), empty, None),
        ]
    );
}

/// A loop over two rounds holding a loop over two voltages whose round copies its variable (fix
/// round 2 of package UXR-W3J): the breakpoint at the wait (line 7) halts in each outer round
/// before the inner loop runs in it.
const NESTED: &str = "uses supply main\n\ntest Nested\n  setup\n    main.set voltage=12V limit=2A\n  for each a in 1, 2\n    wait 10 ms\n    for each b in 9 V, 12 V\n      let c = $b\n  teardown\n    main.off\n";

/// Fix round 2 (F1), over the real `hbs.exe engine` and `hbs-sim.exe`: at the breakpoint of the
/// outer loop's second round the inner loop's variable `b` and its copy `c` are sent `empty`
/// with no value, not what the first outer round's last inner round left (`12 V`); the outer
/// variable `a` is `2`. The slips: an inner loop's variable of an earlier outer round sent as this
/// round's, the outer variable of the first round.
#[test]
fn an_inner_loops_names_are_not_reached_in_a_new_outer_round() {
    if support::supervised("fx_live::an_inner_loops_names_are_not_reached_in_a_new_outer_round") {
        return;
    }
    let halts = names_at_breakpoints("tests/nested.hbt", NESTED, 7);
    let value = Known::Known(c::BindingState::Value);
    let empty = Known::Known(c::BindingState::Empty);
    assert_eq!(halts.len(), 2, "{halts:#?}");
    for (halt, a) in halts.iter().zip(["\"1\"", "\"2\""]) {
        assert_eq!(
            halt,
            &[
                ("a".to_owned(), value.clone(), Some(a.to_owned())),
                ("b".to_owned(), empty.clone(), None),
                ("c".to_owned(), empty.clone(), None),
            ]
        );
    }
}
