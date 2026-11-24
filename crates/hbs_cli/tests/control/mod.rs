#![cfg(test)]

use crate::support;
use futures::{StreamExt, executor::block_on};
use hbs_rpc::{
    Connection, DevicePolicy, Environment, Event, Events, Intake, LaunchSpec, Message, Termination,
    wait_until,
};
use hbs_wire::{control as c, device::Body};
use std::{ffi::OsString, fs, time::Duration};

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
    call(
        &mut connection,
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
    let answer = wait_until(&mut pending, LIMIT).unwrap().unwrap();
    let c::StartReply::Started(started) = c::StartReply::decode(answer.field("result").unwrap())
        .unwrap()
        .value
    else {
        panic!("{}", answer.raw());
    };
    let mut stderr = Vec::new();
    if !immediate {
        loop {
            match wait_until(&mut events.next(), LIMIT).unwrap().unwrap() {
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
    // Heartbeat loss is the one generous real-deadline test; EOF is event-triggered.
    let reaped = connection.reap_within(LIMIT);
    assert!(
        matches!(
            reaped,
            hbs_rpc::Reaped::Exited(hbs_rpc::Exit { code: Some(0) })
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

/// An actual pipe is left unread; no in-memory error substitutes for a full server queue.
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
    let mut input = format!(
        "{}\n{request}\n",
        sent(STOP, c::Method::Initialize.as_str()).raw(),
    );
    let padding = "x".repeat(200_000);
    for id in 3..67 {
        input.push_str(
            &include_str!("../../../../fixtures/s3/control/unknown_padded.request")
                .replace("EXAMPLE_ID", &id.to_string())
                .replace("EXAMPLE_PADDING", &padding),
        );
    }
    let ran = hbs_testkit::run_unread_stdout(
        &executable,
        &["engine".into()],
        &project,
        input.as_bytes(),
        support::PROGRAM,
    );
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
                let answer = call(&mut connection, method, &params);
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
                let until = std::time::Instant::now() + LIMIT;
                loop {
                    assert!(std::time::Instant::now() < until, "missing {expected}");
                    match wait_until(&mut events.next(), Duration::from_millis(500)) {
                        Ok(Some(Event::Message(message))) => break message,
                        Ok(Some(Event::Stderr(bytes))) => stderr.extend(bytes),
                        Err(_) => {
                            connection
                                .notify(
                                    c::Method::Heartbeat.as_str(),
                                    Some(&c::Heartbeat {}.encode().unwrap()),
                                )
                                .unwrap();
                        }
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

#[test]
fn a_digest_mismatch_returns_the_hand_refusal_without_a_run_folder() {
    if support::supervised(
        "control::a_digest_mismatch_returns_the_hand_refusal_without_a_run_folder",
    ) {
        return;
    }
    let (output, _) = exercise(DIGEST, "s1_boot", "ecu_a", true, support::Simulator::Real);
    assert!(!output.exists());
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

fn call(connection: &mut Connection, method: c::Method, params: &hbs_rpc::RawValue) -> Message {
    let mut pending = connection.request(method.as_str(), Some(params)).unwrap();
    wait_until(&mut pending, LIMIT).unwrap().unwrap()
}

fn notification(events: &mut Events) -> Message {
    loop {
        match wait_until(&mut events.next(), LIMIT).unwrap().unwrap() {
            Event::Message(message) => return message,
            Event::Stderr(bytes) => {
                assert!(bytes.is_empty(), "{}", String::from_utf8_lossy(&bytes))
            }
            other => panic!("{other:?}"),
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
    let initialized = call(
        &mut connection,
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
    let answer = call(&mut connection, c::Method::Start, &start.encode().unwrap());
    observed.push(c::mask_transcript_line(answer.raw()).unwrap());
    let c::StartReply::Started(started) = c::StartReply::decode(answer.field("result").unwrap())
        .unwrap()
        .value
    else {
        panic!("{}", answer.raw());
    };
    for method in [c::Method::Progress, c::Method::Finished] {
        let message = notification(&mut events);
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
