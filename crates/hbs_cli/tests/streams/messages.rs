//! The messages a simulator sends on its own (`hbs_cli.md` 21.3 "그 밖의 알림" and "어댑터의
//! 요청", 21.5): the session `a_pass` against the replay peer, run in this process, with the
//! peer writing besides its replies `LOG_LINES_MAX` + 1 `log` messages (the first with a CR and
//! an LF in its text), at most [`AT_ONCE`] under each request before its reply, then under the
//! next request a notification no bundle has and a request of the adapter. After that reply the
//! host answers the request with the error object `unsupported` without a `detail` (its bytes:
//! the `unsupported` reply of `a_sim_faults` with the request's id), before its next request.
//! The peer writes so few lossy messages at once that the receive queue keeps them all while
//! the host waits for the reply (`hbs_rpc.md` "받는 쪽 분류": nine in an empty queue), so none
//! is dropped whatever the speeds.
//!
//! What holds: the record is the reference's (lossy input does not change the record, OD-P-9)
//! and so is the exit code; the error stream has one line per `log` up to `LOG_LINES_MAX`, the
//! first with the CR and the LF written as their pictures, and after the end of the session one
//! line that counts the three messages not written; the peer received the transcript's lines and
//! the answer.
//!
//! The slips these catch: a `log` recorded, or not said; its CR or LF written as a line break;
//! more lines than the bound, or the rest not counted, or counted before the end; the request not
//! answered, answered with another error, or answered after the next request; a notification of
//! no bundle taken as a stream message.

use hbs_cli::{HostLimits, Install, run};
use hbs_record::ExitCode;

use super::{journal, sent};
use crate::load::USER_NOT_READ;
use crate::scenarios::RUN_PASS;
use crate::support::{
    Simulator, assert_record, case_folder, install, lines_of, project, request, run_folder,
    supervised,
};

const PASS: &str = include_str!("../../../../fixtures/s2/transcripts/a_pass.transcript");
const SIM_FAULTS: &str =
    include_str!("../../../../fixtures/s2/transcripts/a_sim_faults.transcript");
const STREAM_FAULTS: &str =
    include_str!("../../../../fixtures/s2/transcripts/stream_faults.transcript");
const S1_BOOT: &str = include_str!("../../../../fixtures/s2/transcripts/s1_boot.transcript");

/// How many `log` lines a run writes (`hbs_cli.md` 21.5), written here again by hand.
const BOUND: usize = 100;

/// The most messages of its own the peer writes under one request.
const AT_ONCE: usize = 3;

/// The one line of `transcript` that starts with `prefix` and holds `text`, without the prefix.
fn line_with<'t>(transcript: &'t str, prefix: &str, text: &str) -> &'t str {
    let found: Vec<&str> = transcript
        .lines()
        .filter_map(|line| line.strip_prefix(prefix))
        .filter(|line| line.contains(text))
        .collect();
    let [line] = found.as_slice() else {
        panic!("{prefix}{text}: {found:?}");
    };
    line
}

/// `line` with `from` replaced by `to` once. The member names are `hbs_wire`'s (design 11 rule
/// 5): only values change.
fn changed(line: &str, from: &str, to: &str) -> String {
    assert_eq!(line.matches(from).count(), 1, "{from} in {line}");
    line.replacen(from, to, 1)
}

/// The script of `a_pass` with the messages of the module comment.
fn script() -> String {
    let log = line_with(STREAM_FAULTS, "< ", "\"log\"");
    let broken = changed(log, "\"u1: 1 message dropped\"", "\"two\\r\\nlines\"");
    let other = changed(
        line_with(S1_BOOT, "< ", "BOOT OK"),
        "\"device.event\"",
        "\"vendor.status\"",
    );
    // A request of the adapter: the mark request of `s1_boot` with an id of the adapter's.
    let asked = changed(
        line_with(S1_BOOT, "> ", "\"device.mark\""),
        "\"rpc:12\"",
        "\"peer:1\"",
    );
    let answer = changed(
        line_with(SIM_FAULTS, "< ", "\"rpc:4\""),
        "\"rpc:4\"",
        "\"peer:1\"",
    );
    let mut logs: Vec<String> = std::iter::once(broken)
        .chain(std::iter::repeat_n(log.to_owned(), BOUND))
        .collect();
    logs.reverse();
    let mut script: Vec<String> = Vec::new();
    // The host's answer is due after the reply lines of the request the adapter's came under.
    let mut answer_due = false;
    let mut placed = false;
    for line in PASS.lines() {
        if line.starts_with("> ") && answer_due {
            script.push(format!("> {answer}\n"));
            answer_due = false;
        }
        script.push(format!("{line}\n"));
        if !line.starts_with("> ") {
            continue;
        }
        if !logs.is_empty() {
            for _ in 0..AT_ONCE {
                if let Some(next) = logs.pop() {
                    script.push(format!("< {next}\n"));
                }
            }
        } else if !placed {
            script.push(format!("< {other}\n"));
            script.push(format!("< {asked}\n"));
            placed = true;
            answer_due = true;
        }
    }
    assert!(
        placed && !answer_due,
        "the session is too short for the messages"
    );
    script.concat()
}

#[test]
fn logs_are_said_up_to_the_bound_and_a_request_of_the_adapter_is_answered() {
    if supervised(
        "streams::messages::logs_are_said_up_to_the_bound_and_a_request_of_the_adapter_is_answered",
    ) {
        return;
    }
    let script = script();
    let case = case_folder();
    let installed = case.join("설치 폴더");
    let hbs = install(&installed, Simulator::Peer(&script));
    let project = project(&case.join("프로젝트 폴더"));
    let out = case.join("기록 폴더");
    let given = request(
        &project.join("tests").join("pass.hbt"),
        &project.join("duts").join("board_a.dut.toml"),
        &out,
    );
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    let result = run(
        &given,
        &Install::beside(&hbs),
        &HostLimits::PRODUCT,
        "9.8.7-test",
        &mut stdout,
        &mut stderr,
    );
    assert_eq!(result, Ok(ExitCode::Clean));
    let folder = run_folder(&out);
    assert_record(&folder, RUN_PASS, "a_pass with messages");
    assert_eq!(journal(&installed), sent(&script));

    let said: Vec<String> = lines_of(&stderr)
        .into_iter()
        .filter(|line| line.starts_with("hbs: "))
        .collect();
    let mut expected = vec![
        USER_NOT_READ.to_owned(),
        "hbs: 시뮬레이터 log warn: two\u{240D}\u{240A}lines".to_owned(),
    ];
    expected.extend(std::iter::repeat_n(
        "hbs: 시뮬레이터 log warn: u1: 1 message dropped".to_owned(),
        BOUND - 1,
    ));
    expected.push("hbs: 시뮬레이터의 메시지 3개를 더 받았다. 쓰지 않았다".to_owned());
    assert_eq!(said, expected);
}
