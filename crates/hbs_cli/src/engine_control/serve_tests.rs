//! The engine mode's end code through [`serve`](super::serve) when an internal failure ends the
//! session (FU3-ENG F2, review A-F6 and C-F9): the real session of this crate's engine over its
//! own stdio, in a process of this test binary, with a run worker that breaks the order of the run
//! updates. The run is held when the failure comes, so the engine ends without the run's
//! `run.finished`: its end is not confirmed, and the code is 4 (design 7: 4 before any other code).
use super::*;
use std::ffi::OsString;

/// Marks the process of this test binary that is the engine (an argument the test passes).
const MARK: &str = "EXAMPLE_FAILING_ENGINE";
const ENTRY: &str = "engine_control::serve_tests::failing_engine";
const TEST: &str =
    "engine_control::serve_tests::an_internal_failure_while_a_run_is_held_ends_the_engine_with_4";
/// Test constants: they only bound a broken case (TS-14).
const LIMITS: hbs_testkit::Limits = hbs_testkit::Limits {
    case: Duration::from_secs(60),
    reap: Duration::from_secs(10),
};
/// The hand control transcript whose first two client lines are a handshake and a start.
const STOP: &str = include_str!("../../../../fixtures/s3/control/c_stop.transcript");

/// A run worker that reports a position of the run before the run started (a run update out of
/// its order) and then holds the run until the process ends: the engine's session fails on that
/// update with the run held.
fn progress_before_started(
    _request: &RunRequest,
    _install: &Install,
    _version: &str,
    _diagnostics: &mut Diagnostics,
    bridge: Arc<RunBridge>,
) -> Result<hbs_record::ExitCode, CliError> {
    bridge.recorded(&hbs_record::EventBody::Enter(hbs_record::Enter {
        step: hbs_schema::StepRef {
            input: Digest::new(&format!("sha256:{}", "a".repeat(64))).unwrap(),
            line: 1,
            path: vec![hbs_schema::ScopeSeg::File, hbs_schema::ScopeSeg::Test(1)],
        },
        scope: hbs_record::ScopeKind::Test,
        title: Some("Example test".to_owned()),
        at: hbs_schema::Nanos(0),
        clock: hbs_schema::ClockName::Virtual,
        iter: None,
    }));
    loop {
        std::thread::park();
    }
}

/// The engine process of the case: this crate's engine session with the worker above, its exit
/// code the engine mode's.
#[test]
fn failing_engine() {
    if !std::env::args().any(|argument| argument == MARK) {
        return;
    }
    assert_eq!(
        crate::presentation::select(hbs_schema::language::Language::English),
        Ok(())
    );
    let install = Install::beside(&std::env::current_exe().unwrap());
    let code = engine_with(
        &install,
        crate::engine_stdio().unwrap(),
        "example",
        &mut std::io::stderr(),
        progress_before_started,
    )
    .unwrap();
    std::process::exit(i32::from(code as u8));
}

/// The engine answers the handshake, takes the start and fails on the run's update out of its
/// order: it says the failure on stderr and ends with 4, and it never answers the start. The input
/// stays open, so no loss of the control ends the session. The slips: the failure taken as a
/// closed session (0, `ending.failed` left out of `serve`), the run it cut off ended as an
/// interruption whose end was read (2, the held run not counted), the failure not said.
#[test]
fn an_internal_failure_while_a_run_is_held_ends_the_engine_with_4() {
    if hbs_testkit::supervise(TEST, LIMITS) == hbs_testkit::Role::Supervisor {
        return;
    }
    let mut requests = String::new();
    for line in STOP
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .take(2)
    {
        requests.push_str(line);
        requests.push('\n');
    }
    let args = ["--exact", ENTRY, "--nocapture", "--quiet", "--skip", MARK].map(OsString::from);
    let child = hbs_testkit::start_bounded(
        &std::env::current_exe().unwrap(),
        &args,
        &std::env::current_dir().unwrap(),
        requests.as_bytes(),
        LIMITS,
    );
    let done = child.finish_with_input_open();
    let stderr = String::from_utf8(done.stderr).unwrap();
    assert_eq!(done.exit_code, Some(4), "{stderr}");
    assert!(
        stderr.contains("hbs: Engine control: Unavailable (progress before started)\n"),
        "{stderr}"
    );
    let stdout = String::from_utf8(done.stdout).unwrap();
    let answers: Vec<Message> = stdout
        .lines()
        .filter(|line| line.starts_with('{'))
        .map(|line| Message::parse(line.as_bytes()).unwrap())
        .collect();
    assert_eq!(answers.len(), 1, "{stdout}");
    assert!(
        matches!(&answers[0].kind, MessageKind::Response { id: Id::String(id), is_error: false } if id == "rpc:1"),
        "{stdout}"
    );
}
