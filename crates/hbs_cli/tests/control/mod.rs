#![cfg(test)]

use crate::support::{self, HEARTBEAT, Lease};
use futures::{StreamExt, executor::block_on};
use hbs_rpc::{
    Connection, DevicePolicy, Environment, Event, Events, Intake, LaunchSpec, Message, Termination,
    wait_until,
};
use hbs_wire::{control as c, device::Body};
use std::{
    ffi::OsString,
    fs,
    time::{Duration, Instant},
};

const FROZEN: &str = include_str!("../../../../fixtures/s3/control/c_handshake.transcript");
const ENGINE: &str = include_str!("../../../../fixtures/s4/control/engine.transcript");
const BOOT: &str = include_str!("../../../../fixtures/s3/control/c_s1_boot.transcript");
const RECORD: &str = include_str!("../../../../fixtures/s2/runs/s1_boot.run.jsonl");
const LIMIT: Duration = Duration::from_secs(30);

fn sent(text: &str, method: &str) -> Message {
    text.lines().filter_map(|line| line.strip_prefix("> ")).map(|line| Message::parse(line.as_bytes()).unwrap())
        .find(|message| matches!(&message.kind, hbs_rpc::MessageKind::Request { method: got, .. } | hbs_rpc::MessageKind::Notification { method: got } if got == method))
        .unwrap_or_else(|| panic!("missing {text}: {method}"))
}

const DIGEST: &str = include_str!("../../../../fixtures/s3/control/c_digest.transcript");
const REFUSED: &str = include_str!("../../../../fixtures/s3/control/c_refused.transcript");
const STOP: &str = include_str!("../../../../fixtures/s3/control/c_stop.transcript");
const HELD: &str = include_str!("../../../../fixtures/s3/control/held_sim.script");
const CANCEL_SAFE: &str = include_str!("../../../../fixtures/s3/control/cancel_safe_sim.script");

#[test]
fn handshake_alone_matches_the_hand_transcript() {
    if support::supervised("control::handshake_alone_matches_the_hand_transcript") {
        return;
    }
    let mut baseline = None;
    for language in [None, Some("en"), Some("ko")] {
        let (output, _, messages) = exercise_in(
            FROZEN,
            "pass",
            "board_a",
            false,
            support::Simulator::Real,
            language,
        );
        assert!(!output.exists());
        assert_eq!(messages.len(), 2);
        if let Some(first) = &baseline {
            assert_eq!(&messages, first);
        } else {
            baseline = Some(messages);
        }
    }
}

#[test]
fn a_client_that_requests_bench_control_receives_the_additive_target() {
    if support::supervised(
        "control::a_client_that_requests_bench_control_receives_the_additive_target",
    ) {
        return;
    }
    let (output, _) = exercise(ENGINE, "pass", "board_a", false, support::Simulator::Real);
    assert!(!output.exists());
}

#[test]
fn resident_host_replays_the_permit_refusal_before_a_bench_exists() {
    if support::supervised(
        "control::resident_host_replays_the_permit_refusal_before_a_bench_exists",
    ) {
        return;
    }
    let (folder, _) = exercise(
        include_str!("../../../../fixtures/s4/control/lifetime.transcript"),
        "pass",
        "board_a",
        false,
        support::Simulator::Real,
    );
    assert!(!folder.exists());
}

#[test]
fn an_explicit_false_bench_flag_offers_only_the_simulation_target() {
    if support::supervised(
        "control::an_explicit_false_bench_flag_offers_only_the_simulation_target",
    ) {
        return;
    }
    let (output, _) = exercise(
        include_str!("../../../../fixtures/s4/control/engine-simulation-only.transcript"),
        "pass",
        "board_a",
        false,
        support::Simulator::Real,
    );
    assert!(!output.exists());
}

fn lost_control(heartbeat: bool, immediate: bool) {
    support::assert_user_place_holds_nothing();
    let folder = support::case_folder();
    let executable = support::frozen_install(
        &folder.join("install"),
        if immediate {
            support::Simulator::Real
        } else {
            support::Simulator::Peer(CANCEL_SAFE)
        },
    );
    let project = support::project(&folder.join("project"));
    let output = folder.join("runs");
    let (mut connection, mut events) = block_on(hbs_rpc::connect_device(
        LaunchSpec {
            executable: executable.clone(),
            args: vec!["engine".into()],
            cwd: project,
            environment: Environment::ExplicitOnly(Vec::new()),
            termination: Termination::SafeOnEof,
        },
        DevicePolicy {
            classify: |_| Intake::Normal,
            reserve: 1,
        },
    ))
    .unwrap();
    let mut lease = Lease::new();
    call(
        &mut connection,
        &mut lease,
        c::Method::Initialize,
        sent(STOP, c::Method::Initialize.as_str())
            .field("params")
            .unwrap(),
    );
    let mut start = c::Start::decode(
        sent(STOP, c::Method::Start.as_str())
            .field("params")
            .unwrap(),
    )
    .unwrap()
    .value;
    start.tests[0].path = "tests/pass.hbt".to_owned();
    start.profile_chain[0].path = "duts/board_a.dut.toml".to_owned();
    start.output_parent = output.to_str().unwrap().to_owned();
    let mut pending = connection
        .request(c::Method::Start.as_str(), Some(&start.encode().unwrap()))
        .unwrap();
    if immediate {
        connection.close_stdin();
    }
    // The EOF and the heartbeat case keep the lease on time until the simulator's ready line,
    // whatever the engine writes, so that a run slowed by load is not cut off before the position
    // (FU3-ENG E2, F3, review C-F5): the event decides where the loss comes, not the product's
    // 3 s lease. From the ready line on, the heartbeat case sends nothing more and lets the lease
    // run out; the immediate case has no input left to send it on.
    let keeps = !immediate;
    let mut slice = |connection: &Connection| {
        if keeps {
            lease.keep(connection)
        } else {
            HEARTBEAT
        }
    };
    let until = Instant::now() + LIMIT;
    let answer = loop {
        assert!(Instant::now() < until, "no start answer");
        if let Ok(answer) = wait_until(&mut pending, slice(&connection)) {
            break answer.unwrap();
        }
    };
    let c::StartReply::Started(started) = c::StartReply::decode(answer.field("result").unwrap())
        .unwrap()
        .value
    else {
        panic!("{}", answer.raw());
    };
    let mut stderr = Vec::new();
    if !immediate {
        loop {
            let event = match wait_until(&mut events.next(), slice(&connection)) {
                Ok(event) => event.unwrap(),
                Err(_) => {
                    assert!(Instant::now() < until, "no ready line");
                    continue;
                }
            };
            match event {
                Event::Stderr(bytes) => {
                    stderr.extend(bytes);
                    if stderr
                        .windows(b"EXAMPLE_CONTROL_READY".len())
                        .any(|bytes| bytes == b"EXAMPLE_CONTROL_READY")
                    {
                        break;
                    }
                }
                Event::Message(message) => assert!(
                    message
                        .raw()
                        .contains(hbs_wire::control::Method::Progress.as_str())
                ),
                other => panic!("{other:?}"),
            }
        }
        if !heartbeat {
            connection.close_stdin();
        }
    }
    // Both losses come after the ready line: the EOF the test sends, the heartbeat the test no
    // longer sends (the engine's lease runs out 3 s after the last one, a product constant).
    // J73: the loss cut the run off, so the engine does not end as closed by its control side;
    // the run's end state is confirmed, so the code is the interruption's (2), not 4.
    let reaped = connection.reap_within(LIMIT);
    assert!(
        matches!(
            reaped,
            hbs_rpc::Reaped::Exited(hbs_rpc::Exit { code: Some(2) })
        ),
        "{reaped:?}"
    );
    let folder = std::path::Path::new(&started.directory);
    let record = hbs_run_store::read_run(folder).unwrap();
    assert!(record.events.iter().any(|event| matches!(&event.body, hbs_record::EventBody::ControlLost(loss) if loss.reason == if heartbeat { hbs_record::ControlLoss::HeartbeatExpired } else { hbs_record::ControlLoss::Eof })));
    let result = hbs_run_store::fold_run(folder).unwrap().result;
    assert!(result.complete);
    assert!(
        result
            .tests
            .iter()
            .all(|test| test.verdict != hbs_schema::Verdict::Pass)
    );
    assert_eq!(result.end_states.len(), 1, "{:?}", result.end_states);
    let end = &result.end_states[0];
    assert_eq!((end.role.as_str(), end.channel.as_str()), ("main", "1"));
    assert_eq!(end.state, hbs_record::EndState::Confirmed);
    assert!(matches!(
        record.events.last().map(|event| &event.body),
        Some(hbs_record::EventBody::Tail)
    ));
    if !immediate {
        let journal = fs::read_to_string(hbs_testkit::peer::journal_path(
            &executable.with_file_name("hbs-sim.exe"),
        ))
        .unwrap();
        let actual: Vec<_> = journal
            .lines()
            .filter(|line| !line.starts_with("#"))
            .map(|line| hbs_wire::device::mask_transcript_line(line).unwrap())
            .collect();
        let expected: Vec<_> = CANCEL_SAFE
            .lines()
            .filter_map(|line| line.strip_prefix("> "))
            .collect();
        assert_eq!(actual, expected);
    }
}

#[test]
fn eof_during_an_energized_exchange_safes_and_records_the_end_and_tail() {
    if support::supervised(
        "control::eof_during_an_energized_exchange_safes_and_records_the_end_and_tail",
    ) {
        return;
    }
    lost_control(false, false);
}

#[test]
fn a_missing_heartbeat_safes_with_its_own_recorded_reason() {
    if support::supervised("control::a_missing_heartbeat_safes_with_its_own_recorded_reason") {
        return;
    }
    lost_control(true, false);
}

#[test]
fn eof_immediately_after_start_still_finishes_the_created_record() {
    if support::supervised("control::eof_immediately_after_start_still_finishes_the_created_record")
    {
        return;
    }
    lost_control(false, true);
}

/// J73: the end of the control input while the engine holds no run is the control side closing
/// the session (the app closes its input when it ends a session, `hbs_engine_client.md`): exit
/// 0, after the handshake alone and after a run's `run.finished`. Each step waits for an event
/// (an answer, `run.finished`, the process's end); heartbeats keep the lease while the run goes.
/// The slips: every end of the input counted as a loss (2 where 0), a run still held after its
/// end was sent, a loss before the run's end read as none.
#[test]
fn the_end_of_the_input_with_no_run_held_ends_the_engine_with_0() {
    if support::supervised("control::the_end_of_the_input_with_no_run_held_ends_the_engine_with_0")
    {
        return;
    }
    support::assert_user_place_holds_nothing();
    for after_a_run in [false, true] {
        let folder = support::case_folder().join(if after_a_run { "run" } else { "idle" });
        fs::create_dir_all(&folder).unwrap();
        let executable = support::frozen_install(&folder.join("install"), support::Simulator::Real);
        let project = support::project(&folder.join("project"));
        let output = folder.join("runs");
        let (mut connection, mut events) = block_on(hbs_rpc::connect_device(
            LaunchSpec {
                executable,
                args: vec!["engine".into()],
                cwd: project,
                environment: Environment::ExplicitOnly(Vec::new()),
                termination: Termination::SafeOnEof,
            },
            DevicePolicy {
                classify: |_| Intake::Normal,
                reserve: 1,
            },
        ))
        .unwrap();
        let mut lease = Lease::new();
        call(
            &mut connection,
            &mut lease,
            c::Method::Initialize,
            sent(STOP, c::Method::Initialize.as_str())
                .field("params")
                .unwrap(),
        );
        if after_a_run {
            let mut start = c::Start::decode(
                sent(STOP, c::Method::Start.as_str())
                    .field("params")
                    .unwrap(),
            )
            .unwrap()
            .value;
            start.tests[0].path = "tests/pass.hbt".to_owned();
            start.profile_chain[0].path = "duts/board_a.dut.toml".to_owned();
            start.output_parent = output.to_str().unwrap().to_owned();
            let answer = call(
                &mut connection,
                &mut lease,
                c::Method::Start,
                &start.encode().unwrap(),
            );
            let c::StartReply::Started(started) =
                c::StartReply::decode(answer.field("result").unwrap())
                    .unwrap()
                    .value
            else {
                panic!("{}", answer.raw());
            };
            let until = Instant::now() + LIMIT;
            let finished = loop {
                assert!(Instant::now() < until, "no run end");
                let slice = lease.keep(&connection);
                match wait_until(&mut events.next(), slice) {
                    Err(_) => {}
                    Ok(Some(Event::Message(message))) if matches!(&message.kind, hbs_rpc::MessageKind::Notification { method } if method == c::Method::Finished.as_str()) =>
                    {
                        break c::Finished::decode(message.field("params").unwrap())
                            .unwrap()
                            .value;
                    }
                    Ok(Some(Event::Message(_) | Event::Stderr(_))) => {}
                    Ok(other) => panic!("{other:?}"),
                }
            };
            assert_eq!((finished.run, finished.exit_code), (started.run, 0));
        }
        connection.close_stdin();
        let reaped = connection.reap_within(LIMIT);
        assert!(
            matches!(
                reaped,
                hbs_rpc::Reaped::Exited(hbs_rpc::Exit { code: Some(0) })
            ),
            "after a run {after_a_run}: {reaped:?}"
        );
    }
}

/// A notification the engine does not know, by hand: the engine says it on its stderr with the
/// line as received (`hbs: Engine control: Unavailable (<line>)`), once it has taken every event
/// before it. `EXAMPLE_BATCH` names the batch of input it ends. The line ends with its LF.
const PROBE: &str = include_str!("probe.notification");
/// The `engine.shutdown` requests of one later batch of the unread pipe's input.
const REFUSED_PER_BATCH: usize = 12;
/// The most later batches the unread pipe's case writes. The second always fills the send queue
/// (16); a third that the engine still takes means its output never failed.
const BATCHES_MAX: usize = 3;

/// An actual pipe is left unread; no in-memory error substitutes for a full server queue.
///
/// The event that ends the session is the full send queue (`output_failed`), whatever the load
/// (review C-F7, FU3-ENG F3, judgment J103 N3, package LOAD). The engine's stdout stays unread
/// (`hbs_testkit::start_unread_stdout`) and its input goes in batches, each ended by a [`PROBE`].
/// A batch goes only after the engine said the probe of the one before on its stderr, so its
/// receive queue (16 events, `hbs_rpc::EVENT_CAPACITY`) never holds more than one batch, at most
/// 14 events: the speed of the engine against its reader cannot overflow it.
/// - The first batch: `engine.initialize`, the start, and a request of a method the engine does
///   not know. The engine answers that with the request's own 200 kB, more than the pipe holds, so
///   its writer stops there.
/// - Each later batch: twelve `engine.shutdown`, which the engine refuses as `busy` while it holds
///   the run, without reading their body: small answers queued behind the stopped writer, until
///   the send queue (16) is full. The second batch fills it.
/// - A heartbeat in each batch keeps the lease (3 s, the product's) while the batches go.
///
/// Once its output failed the engine reads no more control: the probe of that batch is never said,
/// and its stderr ends with the process. Before, the whole input went at once, and only the engine
/// keeping up with its reader kept the receive queue from overflowing first (`protocol_fault`).
#[test]
fn an_unread_control_pipe_cannot_block_the_run_safety_worker() {
    if support::supervised("control::an_unread_control_pipe_cannot_block_the_run_safety_worker") {
        return;
    }
    support::assert_user_place_holds_nothing();
    let folder = support::case_folder();
    let executable =
        support::frozen_install(&folder.join("install"), support::Simulator::Peer(HELD));
    let project = support::project(&folder.join("project"));
    let output = folder.join("runs");
    let mut start = c::Start::decode(
        sent(STOP, c::Method::Start.as_str())
            .field("params")
            .unwrap(),
    )
    .unwrap()
    .value;
    start.tests[0].path = "tests/pass.hbt".into();
    start.profile_chain[0].path = "duts/board_a.dut.toml".into();
    start.output_parent = output.to_str().unwrap().into();
    let original = sent(STOP, c::Method::Start.as_str());
    let request = original.raw().replace(
        original.field("params").unwrap().get(),
        start.encode().unwrap().get(),
    );
    let padded = include_str!("../../../../fixtures/s3/control/unknown_padded.request");
    let heartbeat = include_str!("../../../../fixtures/s4/control/heartbeat.notification");
    let probe = |batch: usize| PROBE.replace("EXAMPLE_BATCH", &batch.to_string());
    let mut engine = hbs_testkit::start_unread_stdout(
        &executable,
        &["engine".into()],
        &project,
        support::PROGRAM,
    );
    let mut input = format!(
        "{}\n{request}\n",
        sent(STOP, c::Method::Initialize.as_str()).raw(),
    );
    input.push_str(
        &padded
            .replace("EXAMPLE_ID", "3")
            .replace("EXAMPLE_PADDING", &"x".repeat(200_000)),
    );
    input.push_str(heartbeat);
    input.push_str(&probe(0));
    engine.write(input.as_bytes());
    assert!(
        said(&mut engine, &probe(0)),
        "the engine's stderr ended before it took the first batch"
    );
    let mut id = 4;
    let mut batches = 0;
    loop {
        assert!(
            batches < BATCHES_MAX,
            "the engine took {BATCHES_MAX} batches of {REFUSED_PER_BATCH} refused requests: its output never failed"
        );
        batches += 1;
        let mut input = String::new();
        for _ in 0..REFUSED_PER_BATCH {
            input.push_str(
                &padded
                    .replace("EXAMPLE_ID", &id.to_string())
                    .replace("EXAMPLE_UNKNOWN", c::Method::Shutdown.as_str())
                    .replace("EXAMPLE_PADDING", ""),
            );
            id += 1;
        }
        input.push_str(heartbeat);
        input.push_str(&probe(batches));
        engine.write(input.as_bytes());
        if !said(&mut engine, &probe(batches)) {
            break;
        }
    }
    let ran = engine.finish();
    assert_eq!(
        ran.exit_code,
        Some(2),
        "{}",
        String::from_utf8_lossy(&ran.stderr)
    );
    let record = hbs_run_store::read_run(&support::run_folder(&output)).unwrap();
    assert!(record.events.iter().any(|event| matches!(&event.body, hbs_record::EventBody::ControlLost(loss) if loss.reason == hbs_record::ControlLoss::OutputFailed)), "{}", String::from_utf8_lossy(&ran.stderr));
    assert!(matches!(
        record.events.last().map(|event| &event.body),
        Some(hbs_record::EventBody::Tail)
    ));
}

/// Reads the engine's stderr up to the line that holds `probe` (without its LF): true when the
/// engine said it, false when its stderr ended first.
fn said(engine: &mut hbs_testkit::Unread, probe: &str) -> bool {
    let probe = probe.trim_end().as_bytes();
    while let Some(line) = engine.stderr_line() {
        if line.windows(probe.len()).any(|bytes| bytes == probe) {
            return true;
        }
    }
    false
}

fn exercise(
    script: &str,
    test: &str,
    dut: &str,
    example: bool,
    simulator: support::Simulator<'_>,
) -> (std::path::PathBuf, Vec<u8>) {
    let (output, stderr, _) = exercise_in(script, test, dut, example, simulator, None);
    (output, stderr)
}
fn exercise_in(
    script: &str,
    test: &str,
    dut: &str,
    example: bool,
    simulator: support::Simulator<'_>,
    language: Option<&str>,
) -> (std::path::PathBuf, Vec<u8>, Vec<String>) {
    support::assert_user_place_holds_nothing();
    let mut folder = support::case_folder();
    let mut args = Vec::<OsString>::new();
    if let Some(code) = language {
        folder.push(code);
        fs::create_dir(&folder).unwrap();
        args.extend([OsString::from("--lang"), OsString::from(code)]);
    }
    args.push("engine".into());
    let mut messages = Vec::new();
    let executable = support::frozen_install(&folder.join("install"), simulator);
    let project = folder.join("project");
    support::copy_tree(
        &support::in_repository(if example {
            "fixtures/s2/example"
        } else {
            "fixtures/s1/project"
        }),
        &project,
    );
    let output = folder.join("runs");
    let (mut connection, mut events) = block_on(hbs_rpc::connect_device(
        LaunchSpec {
            executable,
            args,
            cwd: project,
            environment: Environment::ExplicitOnly(Vec::new()),
            termination: Termination::SafeOnEof,
        },
        DevicePolicy {
            classify: |_| Intake::Normal,
            reserve: 1,
        },
    ))
    .unwrap();
    let mut lease = Lease::new();
    let mut replies = std::collections::VecDeque::new();
    let mut active = None;
    let mut stderr = Vec::new();
    // Replay every line of the selected hand transcript, including its own greeting.
    for line in script.lines().skip(1) {
        if let Some(raw) = line.strip_prefix("> ") {
            let message = Message::parse(raw.as_bytes()).unwrap();
            let method = match &message.kind {
                hbs_rpc::MessageKind::Request { method, .. }
                | hbs_rpc::MessageKind::Notification { method } => {
                    c::Method::parse(method).unwrap()
                }
                _ => panic!("{line}"),
            };
            let raw = message.field("params").unwrap();
            let params = match method {
                c::Method::Start => {
                    let mut start = c::Start::decode(raw).unwrap().value;
                    start.tests[0].path = format!("tests/{test}.hbt");
                    start.profile_chain[0].path = format!("duts/{dut}.dut.toml");
                    start.output_parent = output.to_str().unwrap().to_owned();
                    start.encode().unwrap()
                }
                c::Method::Stop => c::Stop {
                    run: active.clone().unwrap(),
                }
                .encode()
                .unwrap(),
                c::Method::Credit => c::Credit {
                    run: active.clone().unwrap(),
                }
                .encode()
                .unwrap(),
                _ => raw.to_owned(),
            };
            if matches!(message.kind, hbs_rpc::MessageKind::Request { .. }) {
                let answer = call(&mut connection, &mut lease, method, &params);
                if method == c::Method::Start
                    && let Ok(reply) = c::StartReply::decode(answer.field("result").unwrap())
                    && let c::StartReply::Started(started) = reply.value
                {
                    active = Some(started.run);
                }
                replies.push_back(answer);
            } else {
                wait_until(
                    &mut connection.notify(method.as_str(), Some(&params)).unwrap(),
                    LIMIT,
                )
                .unwrap()
                .unwrap();
            }
        } else if let Some(expected) = line.strip_prefix("< ") {
            let actual = if let Some(reply) = replies.pop_front() {
                reply
            } else {
                let until = Instant::now() + LIMIT;
                loop {
                    assert!(Instant::now() < until, "missing {expected}");
                    let slice = lease.keep(&connection);
                    match wait_until(&mut events.next(), slice) {
                        Ok(Some(Event::Message(message))) => break message,
                        Ok(Some(Event::Stderr(bytes))) => stderr.extend(bytes),
                        Err(_) => {}
                        other => panic!("{other:?}"),
                    }
                }
            };
            messages.push(actual.raw().to_owned());
            assert_eq!(c::mask_transcript_line(actual.raw()).unwrap(), expected);
        }
    }
    connection.close_stdin();
    assert!(matches!(
        connection.reap_within(LIMIT),
        hbs_rpc::Reaped::Exited(hbs_rpc::Exit { code: Some(0) })
    ));
    (output, stderr, messages)
}

/// The refusal of a file whose digest is not the pinned one is the hand bytes of `c_digest`
/// with any `--lang` (FX-CLI3): its data names the file and both digests, so no words in two
/// languages are added and the bytes of bundle C stay. The slips it catches: words added to a
/// refusal whose data says why, and a reply that follows the console language.
#[test]
fn a_digest_mismatch_returns_the_hand_refusal_without_a_run_folder() {
    if support::supervised(
        "control::a_digest_mismatch_returns_the_hand_refusal_without_a_run_folder",
    ) {
        return;
    }
    let mut baseline = None;
    for language in [None, Some("en"), Some("ko")] {
        let (output, _, messages) = exercise_in(
            DIGEST,
            "s1_boot",
            "ecu_a",
            true,
            support::Simulator::Real,
            language,
        );
        assert!(!output.exists(), "{language:?}");
        if let Some(first) = &baseline {
            assert_eq!(&messages, first, "{language:?}");
        } else {
            baseline = Some(messages);
        }
    }
}

#[test]
fn a_static_refusal_starts_a_record_without_progress_and_folds_exit_two() {
    if support::supervised(
        "control::a_static_refusal_starts_a_record_without_progress_and_folds_exit_two",
    ) {
        return;
    }
    let (output, _) = exercise(
        REFUSED,
        "limit_static",
        "board_a",
        false,
        support::Simulator::Real,
    );
    support::assert_record(
        &support::run_folder(&output),
        include_str!("../../../../fixtures/s3/runs/s3_limit_static.run.jsonl"),
        "engine refusal",
    );
}

#[test]
fn stop_of_a_held_exchange_matches_the_hand_control_transcript() {
    if support::supervised("control::stop_of_a_held_exchange_matches_the_hand_control_transcript") {
        return;
    }
    let (output, _) = exercise(
        STOP,
        "pass",
        "board_a",
        false,
        support::Simulator::Peer(HELD),
    );
    let folded = hbs_run_store::fold_run(&support::run_folder(&output)).unwrap();
    assert!(folded.result.complete);
    assert_eq!(
        hbs_record::exit_code(&folded.result),
        hbs_record::ExitCode::Errored
    );
}

/// The hand bytes of the start refusals (FX-CLI3): the replies of the starts that are no run
/// request, the params that are no start body, and the request line the engine receives.
const REFUSALS: &str = include_str!("start_refusals.lines");

/// The bytes of `name` in [`REFUSALS`].
fn refusal_line(name: &str) -> &'static str {
    assert_eq!(
        REFUSALS.lines().next(),
        Some("hbs-lines 1 control start refusals")
    );
    REFUSALS
        .lines()
        .skip(1)
        .filter_map(|line| line.split_once(" = "))
        .find(|(key, _)| *key == name)
        .unwrap_or_else(|| panic!("{name} is not in start_refusals.lines"))
        .1
}

/// FX-CLI3 (FX-CLI request 4, FX-CLI2 request 2): the engine's words of a start it refuses
/// before a run folder exists are in English and Korean (`reason {en, ko}` beside the Korean
/// `message`), and the replies are the same bytes whatever `--lang` chose: the console language
/// is the stderr's only (there, the lines of a fault the engine meets). Held against the real
/// `hbs.exe engine` with no `--lang`, `en` and `ko`, every cause a client can send:
/// - a start that is no run request (`usage`, its English detail as before): no output folder,
///   an empty input path, a tag that is no name, a target this version does not know;
/// - a test file that is not there: `load` with the file and the system's words;
/// - params that are no start body, no params, members this version does not know:
///   `invalid_request / invalid_body` with the reason;
/// - a stop whose params are no stop body (its reply the same bytes for every `--lang`) and a
///   credit whose params are no credit body (its stderr line in `--lang`).
///
/// The slips these catch: the Korean text alone (before FX-CLI3 the refusals had the message
/// only and a body fault had the Korean text as its detail), a language swapped, words or a
/// detail that differ with `--lang`, the detail of `usage` changed, a `Debug` form of the wire's
/// fault on stderr, and a folder made for a refused start.
#[test]
fn start_refusals_carry_the_engines_words_in_both_languages() {
    if support::supervised("control::start_refusals_carry_the_engines_words_in_both_languages") {
        return;
    }
    support::assert_user_place_holds_nothing();
    let case = support::case_folder();
    let executable = support::frozen_install(&case.join("install"), support::Simulator::Real);
    let project = support::project(&case.join("project"));
    let output = case.join("runs");
    let mut start = c::Start::decode(
        sent(STOP, c::Method::Start.as_str())
            .field("params")
            .unwrap(),
    )
    .unwrap()
    .value;
    start.tests[0].path = "tests/pass.hbt".into();
    start.profile_chain[0].path = "duts/board_a.dut.toml".into();
    start.output_parent = output.to_str().unwrap().into();
    let usage = {
        let mut no_folder = start.clone();
        no_folder.output_parent = String::new();
        let mut no_path = start.clone();
        no_path.tests[0].path = String::new();
        let mut tag = start.clone();
        tag.selection.tags = vec!["fast run".into()];
        let mut target = start.clone();
        target.target = hbs_wire::Known::Unrecognized("future".into());
        [
            (no_folder, refusal_line("no_folder")),
            (no_path, refusal_line("no_path")),
            (tag, refusal_line("tag")),
            (target, refusal_line("target")),
        ]
    };
    let mut missing = start.clone();
    missing.tests[0].path = "tests/없는 테스트.hbt".into();
    // The system's words for the file that is not there, as the engine reads them.
    let gone = fs::read(project.join("tests/없는 테스트.hbt"))
        .unwrap_err()
        .to_string();
    let mut baseline: Option<Vec<String>> = None;
    for language in [None, Some("en"), Some("ko")] {
        let mut args = Vec::<OsString>::new();
        if let Some(code) = language {
            args.extend([OsString::from("--lang"), OsString::from(code)]);
        }
        args.push("engine".into());
        let (mut connection, mut events) = block_on(hbs_rpc::connect_device(
            LaunchSpec {
                executable: executable.clone(),
                args,
                cwd: project.clone(),
                environment: Environment::ExplicitOnly(Vec::new()),
                termination: Termination::SafeOnEof,
            },
            DevicePolicy {
                classify: |_| Intake::Normal,
                reserve: 1,
            },
        ))
        .unwrap();
        let mut lease = Lease::new();
        let hello = call(
            &mut connection,
            &mut lease,
            c::Method::Initialize,
            sent(STOP, c::Method::Initialize.as_str())
                .field("params")
                .unwrap(),
        );
        assert!(hello.field("result").is_some(), "{}", hello.raw());
        let mut replies = Vec::new();
        for (start, expected) in &usage {
            let answer = call(
                &mut connection,
                &mut lease,
                c::Method::Start,
                &start.encode().unwrap(),
            );
            assert_eq!(
                answer.field("result").map(|result| result.get()),
                Some(*expected),
                "{language:?}"
            );
            replies.push(answer.raw().to_owned());
        }
        let load = call(
            &mut connection,
            &mut lease,
            c::Method::Start,
            &missing.encode().unwrap(),
        );
        let reply = c::StartReply::decode(load.field("result").unwrap()).unwrap();
        assert!(reply.unknown_fields.is_empty());
        assert_eq!(
            reply.value,
            c::StartReply::NotStarted(c::NotStarted {
                target: hbs_wire::Known::Known(c::Target::Simulated),
                reason: c::RefusalData::Load {
                    path: Some("tests/없는 테스트.hbt".into()),
                    detail: gone.clone(),
                },
                message: format!(
                    "hbs: tests/없는 테스트.hbt: 파일을 읽지 못했다: 운영체제 원문: {gone}"
                ),
                words: Some(Box::new(c::ErrorReason {
                    english: format!(
                        "hbs: tests/없는 테스트.hbt: could not read file: OS raw text: {gone}"
                    ),
                    korean: format!(
                        "hbs: tests/없는 테스트.hbt: 파일을 읽지 못했다: 운영체제 원문: {gone}"
                    ),
                })),
            }),
            "{language:?}"
        );
        replies.push(load.raw().to_owned());
        // The requests so far: the handshake, the starts that are no run request and the
        // missing file. The body faults are the next three, each the line as received.
        let first = usage.len() + 3;
        let line = |id: usize, params: Option<&str>| match params {
            Some(params) => refusal_line("request")
                .replace("EXAMPLE_ID", &id.to_string())
                .replace("EXAMPLE_PARAMS", params),
            None => refusal_line("bare_request").replace("EXAMPLE_ID", &id.to_string()),
        };
        let wrong = line(first, Some(refusal_line("not_a_start")));
        let none = line(first + 1, None);
        let later = line(first + 2, Some(refusal_line("later_start")));
        for (params, english, korean) in [
            (
                Some(refusal_line("not_a_start")),
                format!(
                    "the params are not the body of this method: Invalid member type: tests: {wrong}"
                ),
                format!("params가 이 메서드의 몸이 아니다: 멤버의 꼴이 다르다: tests: {wrong}"),
            ),
            (
                None,
                format!("the message has no params: {none}"),
                format!("메시지에 params가 없다: {none}"),
            ),
            (
                Some(refusal_line("later_start")),
                format!("the params hold members this version does not know (later): {later}"),
                format!("params에 이 버전이 모르는 멤버가 있다(later): {later}"),
            ),
        ] {
            let raw = params.map(|text| hbs_rpc::RawValue::from_string(text.into()).unwrap());
            let mut pending = connection
                .request(c::Method::Start.as_str(), raw.as_deref())
                .unwrap();
            let answer = wait_until(&mut pending, LIMIT).unwrap().unwrap();
            let error = c::ErrorObject::decode(answer.field("error").unwrap()).unwrap();
            assert!(error.unknown_fields.is_empty());
            assert_eq!(
                error.value,
                c::ErrorObject {
                    code: 106,
                    message: "invalid_request".into(),
                    data: c::ErrorData {
                        kind: hbs_wire::Known::Known(c::ErrorKind::InvalidRequest),
                        detail: Some("invalid_body".into()),
                        reason: Some(Box::new(c::ErrorReason {
                            english: format!("hbs: Engine control: Unavailable ({english})"),
                            korean: format!("hbs: 엔진 제어: 쓸 수 없음({korean})"),
                        })),
                    },
                },
                "{language:?}"
            );
            replies.push(answer.raw().to_owned());
        }
        // Another method's body fault keeps its reply the same whatever `--lang` chose; only
        // the engine's stderr line of a notification's fault follows it.
        let bad_run = hbs_rpc::RawValue::from_string(refusal_line("bad_run").into()).unwrap();
        let stop = call(&mut connection, &mut lease, c::Method::Stop, &bad_run);
        let error = c::ErrorObject::decode(stop.field("error").unwrap()).unwrap();
        assert_eq!(
            error.value.data.kind,
            hbs_wire::Known::Known(c::ErrorKind::InvalidRequest)
        );
        replies.push(stop.raw().to_owned());
        wait_until(
            &mut connection
                .notify(c::Method::Credit.as_str(), Some(&bad_run))
                .unwrap(),
            LIMIT,
        )
        .unwrap()
        .unwrap();
        let credit =
            refusal_line("notification").replace("EXAMPLE_PARAMS", refusal_line("bad_run"));
        let done = call(
            &mut connection,
            &mut lease,
            c::Method::Shutdown,
            &c::Shutdown {}.encode().unwrap(),
        );
        assert!(done.field("result").is_some(), "{}", done.raw());
        connection.close_stdin();
        let mut stderr = Vec::new();
        loop {
            match wait_until(&mut events.next(), LIMIT).unwrap() {
                Some(Event::Stderr(bytes)) => stderr.extend(bytes),
                Some(Event::Ended(_)) | None => break,
                Some(other) => panic!("{other:?}"),
            }
        }
        // The line of the credit whose params are no credit body is the console's, in `--lang`.
        // So is the run's own line for the missing file, and it is always there, before it: the
        // run bridge gives the owner the diagnostics queued with a rejection before the
        // rejection (`run_bridge.rs`, FX-CLI3 request 2, FX-GEN2).
        let (load_line, credit_line) = if language == Some("ko") {
            (
                format!("hbs: tests/없는 테스트.hbt: 파일을 읽지 못했다: 운영체제 원문: {gone}\n"),
                format!(
                    "hbs: 엔진 제어: 쓸 수 없음(params가 이 메서드의 몸이 아니다: 멤버의 꼴이 다르다: run: {credit})\n"
                ),
            )
        } else {
            (
                format!("hbs: tests/없는 테스트.hbt: could not read file: OS raw text: {gone}\n"),
                format!(
                    "hbs: Engine control: Unavailable (the params are not the body of this method: Invalid member type: run: {credit})\n"
                ),
            )
        };
        let stderr = String::from_utf8(stderr).unwrap();
        assert_eq!(stderr, format!("{load_line}{credit_line}"), "{language:?}");
        assert!(matches!(
            connection.reap_within(LIMIT),
            hbs_rpc::Reaped::Exited(hbs_rpc::Exit { code: Some(0) })
        ));
        assert!(!output.exists(), "{language:?}");
        if let Some(first) = &baseline {
            assert_eq!(&replies, first, "{language:?}");
        } else {
            baseline = Some(replies);
        }
    }
}

/// A request and its answer, the lease kept while the answer is awaited.
fn call(
    connection: &mut Connection,
    lease: &mut Lease,
    method: c::Method,
    params: &hbs_rpc::RawValue,
) -> Message {
    let mut pending = connection.request(method.as_str(), Some(params)).unwrap();
    let until = Instant::now() + LIMIT;
    loop {
        assert!(
            Instant::now() < until,
            "no answer to {method:?} within the limit"
        );
        let slice = lease.keep(connection);
        if let Ok(answer) = wait_until(&mut pending, slice) {
            return answer.unwrap();
        }
    }
}

/// The engine's next message, the lease kept; the engine writes nothing on its stderr.
fn notification(connection: &Connection, lease: &mut Lease, events: &mut Events) -> Message {
    let until = Instant::now() + LIMIT;
    loop {
        assert!(Instant::now() < until, "no message within the limit");
        let slice = lease.keep(connection);
        match wait_until(&mut events.next(), slice) {
            Err(_) => {}
            Ok(Some(Event::Message(message))) => return message,
            Ok(Some(Event::Stderr(bytes))) => {
                assert!(bytes.is_empty(), "{}", String::from_utf8_lossy(&bytes))
            }
            Ok(other) => panic!("{other:?}"),
        }
    }
}

/// Catches a second execution path, reordered replies, invented progress and a result not
/// folded from the actual record. Input bytes and all expected output come from hand refs.
#[test]
fn real_engine_and_simulator_match_the_control_and_record_references() {
    if support::supervised(
        "control::real_engine_and_simulator_match_the_control_and_record_references",
    ) {
        return;
    }
    support::assert_user_place_holds_nothing();
    let folder = support::case_folder();
    let executable = support::frozen_install(&folder.join("install"), support::Simulator::Real);
    let project = folder.join("example");
    support::copy_tree(&support::in_repository("fixtures/s2/example"), &project);
    let (mut connection, mut events) = block_on(hbs_rpc::connect_device(
        LaunchSpec {
            executable,
            args: vec![OsString::from("engine")],
            cwd: folder.clone(),
            environment: Environment::ExplicitOnly(Vec::new()),
            termination: Termination::SafeOnEof,
        },
        DevicePolicy {
            classify: |_| Intake::Normal,
            reserve: 1,
        },
    ))
    .unwrap();
    let initialize = sent(BOOT, c::Method::Initialize.as_str());
    let mut lease = Lease::new();
    let initialized = call(
        &mut connection,
        &mut lease,
        c::Method::Initialize,
        initialize.field("params").unwrap(),
    );
    let mut observed = vec![c::mask_transcript_line(initialized.raw()).unwrap()];
    let template = sent(BOOT, c::Method::Start.as_str());
    let mut start = c::Start::decode(template.field("params").unwrap())
        .unwrap()
        .value;
    start.tests[0].path = project
        .join("tests/s1_boot.hbt")
        .to_str()
        .unwrap()
        .to_owned();
    start.profile_chain[0].path = project
        .join("duts/ecu_a.dut.toml")
        .to_str()
        .unwrap()
        .to_owned();
    start.output_parent = folder.join("runs").to_str().unwrap().to_owned();
    let answer = call(
        &mut connection,
        &mut lease,
        c::Method::Start,
        &start.encode().unwrap(),
    );
    observed.push(c::mask_transcript_line(answer.raw()).unwrap());
    let c::StartReply::Started(started) = c::StartReply::decode(answer.field("result").unwrap())
        .unwrap()
        .value
    else {
        panic!("{}", answer.raw());
    };
    for method in [c::Method::Progress, c::Method::Finished] {
        let message = notification(&connection, &mut lease, &mut events);
        assert!(
            matches!(&message.kind, hbs_rpc::MessageKind::Notification { method: got } if got == method.as_str())
        );
        observed.push(c::mask_transcript_line(message.raw()).unwrap());
    }
    let credit = c::Credit { run: started.run };
    wait_until(
        &mut connection
            .notify(c::Method::Credit.as_str(), Some(&credit.encode().unwrap()))
            .unwrap(),
        LIMIT,
    )
    .unwrap()
    .unwrap();
    let shutdown = call(
        &mut connection,
        &mut lease,
        c::Method::Shutdown,
        &c::Shutdown {}.encode().unwrap(),
    );
    observed.push(c::mask_transcript_line(shutdown.raw()).unwrap());
    assert_eq!(
        observed,
        BOOT.lines()
            .skip(1)
            .filter_map(|line| line.strip_prefix("< "))
            .map(str::to_owned)
            .collect::<Vec<_>>()
    );
    support::assert_record(
        std::path::Path::new(&started.directory),
        RECORD,
        "engine s1_boot",
    );
    connection.close_stdin();
    assert!(matches!(
        connection.reap_within(LIMIT),
        hbs_rpc::Reaped::Exited(hbs_rpc::Exit { code: Some(0) })
    ));
    assert!(fs::read_dir(folder.join("runs")).unwrap().count() >= 2);
}
