//! The engine mode's end code through [`serve`](super::serve) when an internal failure ends the
//! session (FU3-ENG F2, review A-F6 and C-F9): the real session of this crate's engine over its
//! own stdio, in a process of this test binary, with a run worker that breaks the order of the run
//! updates. The run is held when the failure comes, so the engine ends without the run's
//! `run.finished`: its end is not confirmed, and the code is 4 (design 7: 4 before any other code).
//! The engine ends once its output wrote what it accepted before the failure, or said that it
//! could not (package LOAD-4N).
use super::*;
use std::ffi::OsString;
use std::io::StdoutLock;

/// Marks the process of this test binary that is the engine (an argument the test passes).
const MARK: &str = "EXAMPLE_FAILING_ENGINE";
/// Marks, besides [`MARK`], the engine whose stdout stays held for its whole session.
const HELD: &str = "EXAMPLE_OUTPUT_HELD";
const ENTRY: &str = "engine_control::serve_tests::failing_engine";
const TEST: &str =
    "engine_control::serve_tests::an_internal_failure_while_a_run_is_held_ends_the_engine_with_4";
const HELD_TEST: &str = "engine_control::serve_tests::an_answer_the_output_cannot_write_after_an_internal_failure_is_said";
/// Test constants: they only bound a broken case (TS-14).
const LIMITS: hbs_testkit::Limits = hbs_testkit::Limits {
    case: Duration::from_secs(60),
    reap: Duration::from_secs(10),
};
/// The hand control transcript whose first two client lines are a handshake and a start.
const STOP: &str = include_str!("../../../../fixtures/s3/control/c_stop.transcript");
/// The failure line the engine says on stderr (`hbs_cli.md` 22.5).
const FAILURE: &str = "hbs: Engine control: Unavailable (progress before started)\n";
/// The line of an output that did not write the engine's last answer within its final write
/// limit ([`FINAL_WRITE_LIMIT`]).
const UNFINISHED: &str =
    "hbs: Engine control: Unavailable (control output did not finish before its deadline)\n";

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

/// The engine's stderr in the case, holding this process's stdout: the output's writer thread
/// writes each frame under std's stdout lock (`hbs_rpc`'s served output), so no frame is written
/// while it is held. It is let go once the engine has said `release`; with none, never.
struct HeldStdout {
    held: Option<StdoutLock<'static>>,
    release: Option<&'static str>,
    said: Vec<u8>,
}

impl Write for HeldStdout {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        std::io::stderr().write_all(bytes)?;
        self.said.extend_from_slice(bytes);
        if let Some(release) = self.release
            && self
                .said
                .windows(release.len())
                .any(|window| window == release.as_bytes())
        {
            self.held = None;
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        std::io::stderr().flush()
    }
}

/// The engine process of the cases: this crate's engine session with the worker above, its exit
/// code the engine mode's. Its stdout is held from the start, so the answer to the handshake is
/// still unwritten when the session fails, on every run and not only when the output's writer
/// thread happens to be slow. It is let go once the failure is said, or never with [`HELD`]; and
/// it is held again once the session returned, so what the engine had not written by then never
/// is.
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
    let mut stderr = HeldStdout {
        held: Some(std::io::stdout().lock()),
        release: if std::env::args().any(|argument| argument == HELD) {
            None
        } else {
            Some(FAILURE)
        },
        said: Vec::new(),
    };
    let code = engine_with(
        &install,
        crate::engine_stdio().unwrap(),
        "example",
        &mut stderr,
        progress_before_started,
    )
    .unwrap();
    let _after_the_session = std::io::stdout().lock();
    std::process::exit(i32::from(code as u8));
}

/// The engine process of the cases given the handshake and the start of [`STOP`], its input left
/// open; `marks` go to it besides [`MARK`].
fn engine_case(marks: &[&str]) -> hbs_testkit::Bounded {
    let mut requests = String::new();
    for line in STOP
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .take(2)
    {
        requests.push_str(line);
        requests.push('\n');
    }
    let mut args = vec!["--exact", ENTRY, "--nocapture", "--quiet", "--skip", MARK];
    for mark in marks {
        args.extend(["--skip", *mark]);
    }
    let args: Vec<OsString> = args.into_iter().map(OsString::from).collect();
    hbs_testkit::start_bounded(
        &std::env::current_exe().unwrap(),
        &args,
        &std::env::current_dir().unwrap(),
        requests.as_bytes(),
        LIMITS,
    )
    .finish_with_input_open()
}

/// The protocol lines of the engine process's stdout (the test harness writes its own lines too).
fn protocol_lines(stdout: &str) -> Vec<Message> {
    stdout
        .lines()
        .filter(|line| line.starts_with('{'))
        .map(|line| Message::parse(line.as_bytes()).unwrap())
        .collect()
}

/// The engine answers the handshake, takes the start and fails on the run's update out of its
/// order: it says the failure on stderr and ends with 4, and it never answers the start. The input
/// stays open, so no loss of the control ends the session. Its answer to the handshake, accepted
/// before the failure and unwritten at it, is written before the engine ends (package LOAD-4N:
/// before, `serve` did not wait for it, and the case failed without it when the output's writer
/// thread was slow). The slips: the failure taken as a closed session (0, `ending.failed` left out
/// of `serve`), the run it cut off ended as an interruption whose end was read (2, the held run
/// not counted), the failure not said.
#[test]
fn an_internal_failure_while_a_run_is_held_ends_the_engine_with_4() {
    if hbs_testkit::supervise(TEST, LIMITS) == hbs_testkit::Role::Supervisor {
        return;
    }
    let done = engine_case(&[]);
    let stderr = String::from_utf8(done.stderr).unwrap();
    assert_eq!(done.exit_code, Some(4), "{stderr}");
    assert_eq!(stderr, FAILURE);
    let stdout = String::from_utf8(done.stdout).unwrap();
    let answers = protocol_lines(&stdout);
    assert_eq!(answers.len(), 1, "{stdout}");
    assert!(
        matches!(&answers[0].kind, MessageKind::Response { id: Id::String(id), is_error: false } if id == "rpc:1"),
        "{stdout}"
    );
}

/// The same failure while the output cannot write at all (the engine process holds its stdout for
/// the whole session, as when the control side stopped reading): the engine waits for the answer
/// it accepted before the failure within its final write limit, says once that the output did
/// not finish, and still ends with 4; no answer is written. The slip: an engine that ends after an
/// internal failure without waiting for what its output accepted (no second line: the answer lost
/// and never said; package LOAD-4N).
#[test]
fn an_answer_the_output_cannot_write_after_an_internal_failure_is_said() {
    if hbs_testkit::supervise(HELD_TEST, LIMITS) == hbs_testkit::Role::Supervisor {
        return;
    }
    let done = engine_case(&[HELD]);
    let stderr = String::from_utf8(done.stderr).unwrap();
    assert_eq!(done.exit_code, Some(4), "{stderr}");
    assert_eq!(stderr, format!("{FAILURE}{UNFINISHED}"));
    let stdout = String::from_utf8(done.stdout).unwrap();
    assert_eq!(protocol_lines(&stdout).len(), 0, "{stdout}");
}
