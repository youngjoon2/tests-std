//! A run that stops while an exchange is outstanding and a subscription is live (`hbs_cli.md`
//! 21.3 "중단 길", 20.7, 6.1; S2-C decisions 39, the answer to F6). The run is `s3_cycle` with its
//! capture named `con`, a name Windows gives a device: the first message of the captured stream
//! comes under `main.on` (an outstanding `device.invoke`), its `event` line is appended, and its
//! line of the attachment cannot be made (`InvalidName`, `hbs_run_store.md` 13 item 19). The run
//! stops: nothing more goes to the engine or the record, the message's credit is given back, the
//! outstanding exchange's answer is awaited, then `device.safe` for each opened role in the order
//! of the stored safe plan (`main`, then `bus`: `ign` is not opened), `device.close` and
//! `shutdown`, and the store error's text names the capture (S2-C decisions 46 item 2).
//!
//! - With the real simulator, through `hbs.exe`: the record is the reference's up to that `event`
//!   line, without a tail; exit code 4; the lines of the error stream.
//! - With the replay peer, the run called in this process: the peer holds the answer to
//!   `main.on` until it got the credit of the failed message (V4), sends another message of the
//!   stream meanwhile, and answers only after its credit too. The journal shows both credits
//!   before `device.safe`; the second message reaches no record.
//! - The same with the answer never coming, and a short `sim_reply`: the line that the
//!   outstanding request got no answer, no safing request, and every opened channel unknown.
//! - The same with the connection ending after the credit instead of the answer: the closing
//!   line with the end's reason, no request after it, every opened channel unknown (S2-C
//!   decisions 51, F8 (c)).
//!
//! The slips these catch: the failed message's credit not given back (the peer would never
//! answer), a message of the abort path handed to the engine or recorded, or not given its
//! credit; the outstanding answer not awaited (`device.safe` would be written first) or handed to
//! the engine; the safing in another order; a request written after the outstanding one went
//! unanswered; the channels' end states left unsaid; the attachment's text that of the run
//! folder (an internal fault); and an exit code other than 4.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use hbs_cli::{CliError, HostLimits, InputRef, Install, run};
use hbs_engine::RunTarget;
use hbs_files::fixtures::example_project;
use hbs_plan::Selection;
use hbs_record::ExitCode;
use hbs_record::fixtures::TEXT_RUN_S3_CYCLE;
use hbs_run_store::StoreError;
use hbs_testkit::peer::journal_path;

use super::{Project, S3_CYCLE, S3_CYCLE_RUN, copy_project, journal, run_reference, sent};
use crate::load::USER_NOT_READ;
use crate::support::{
    Simulator, case_folder, install, lines_of, record_lines, run_folder, supervised,
};

/// The capture's name in the edited `s3_cycle.hbt`.
const DEVICE_NAME: &str = "con";

/// The lines of the reference record before the first message of the capture fails: the header
/// and the lines up to and including the first `event` line of `bus.log` (16 lines).
const BEFORE: usize = 16;

/// Names the capture of `s3_cycle.hbt` in the project copy `project` `con`.
fn named_like_a_device(project: &Path) {
    let file = project.join("tests").join("s3_cycle.hbt");
    let mut text = fs::read_to_string(&file).unwrap();
    for (from, to) in [
        ("as trace", "as con"),
        ("stop trace", "stop con"),
        ("attach trace", "attach con"),
    ] {
        assert_eq!(text.matches(from).count(), 1, "{from}");
        text = text.replace(from, to);
    }
    fs::write(&file, text).unwrap();
}

/// The lines 2 to [`BEFORE`] of the reference record of `s3_cycle` for the edited test file of
/// `project`: its digest in place of the reference file's, and the capture's name.
fn expected_lines(project: &Path) -> Vec<String> {
    let reference = fs::read(example_project().join("tests").join("s3_cycle.hbt")).unwrap();
    let edited = fs::read(project.join("tests").join("s3_cycle.hbt")).unwrap();
    let (from, to) = (
        hbs_files::digest(&reference).hex().to_owned(),
        hbs_files::digest(&edited).hex().to_owned(),
    );
    TEXT_RUN_S3_CYCLE
        .lines()
        .take(BEFORE)
        .skip(1)
        .map(|line| {
            line.replace(&from, &to)
                .replace("\"trace\"", &format!("\"{DEVICE_NAME}\""))
        })
        .collect()
}

/// The record of the run in `folder` is the reference's up to the failed message, and no more.
fn assert_stopped_record(folder: &Path, project: &Path) {
    let written = record_lines(folder);
    assert_eq!(written.len(), BEFORE, "{written:#?}");
    assert_eq!(written[1..], expected_lines(project));
    // The capture made no attachment.
    assert!(!folder.join("attachments").join("con.jsonl").exists());
}

/// The text of the store error: the capture named like a device (`hbs_cli.md` 8.3).
fn attachment_line() -> String {
    format!("hbs: 잡기 {DEVICE_NAME}의 첨부 파일 이름을 쓸 수 없다: Windows가 장치에 쓰는 이름이다")
}

#[test]
fn a_capture_that_cannot_be_made_stops_the_run_and_the_simulator_is_safed() {
    if supervised(
        "streams::aborted::a_capture_that_cannot_be_made_stops_the_run_and_the_simulator_is_safed",
    ) {
        return;
    }
    let ran = run_reference(&S3_CYCLE_RUN, Simulator::Real, &named_like_a_device);
    assert_eq!(
        ran.code,
        Some(ExitCode::Unconfirmed as i64),
        "{:?}",
        ran.stderr
    );
    assert_stopped_record(&ran.folder, &ran.project);
    assert!(ran.stdout.is_empty(), "{:?}", ran.stdout);
    let said: Vec<&String> = ran
        .stderr
        .iter()
        .filter(|line| line.starts_with("hbs: "))
        .collect();
    // Every channel the safing commanded is confirmed: no line of an unknown end state.
    assert_eq!(
        said,
        [
            USER_NOT_READ.to_owned(),
            attachment_line(),
            format!("hbs: 기록이 미완이다: {}", ran.folder.display()),
        ]
        .iter()
        .collect::<Vec<_>>()
    );
}

/// The lines of the script for `> ` or `< ` line of the reference session with the request id
/// `rpc:<from>`, renumbered `rpc:<to>`: the replay peer answers by position, and the host numbers
/// its requests in the order it sends them.
fn renumbered(prefix: &str, from: u32, to: u32) -> String {
    let quoted = format!("\"rpc:{from}\"");
    let found: Vec<&str> = S3_CYCLE
        .lines()
        .filter(|line| line.starts_with(prefix) && line.contains(&quoted))
        .collect();
    let [line] = found.as_slice() else {
        panic!("{prefix}{quoted}: {found:?}");
    };
    format!("{}\n", line.replace(&quoted, &format!("\"rpc:{to}\"")))
}

/// The line of the reference session at `index` (0 is the format line), with its line end.
fn line(index: usize) -> String {
    format!("{}\n", S3_CYCLE.lines().nth(index).unwrap())
}

/// The index of the one line of the reference session that starts with `prefix` and holds each
/// of `texts`.
fn index_of(prefix: &str, texts: &[&str]) -> usize {
    let found: Vec<usize> = S3_CYCLE
        .lines()
        .enumerate()
        .filter(|(_, line)| {
            line.starts_with(prefix) && texts.iter().all(|text| line.contains(text))
        })
        .map(|(at, _)| at)
        .collect();
    let [at] = found.as_slice() else {
        panic!("{prefix}{texts:?}: {found:?}");
    };
    *at
}

/// The script up to the outstanding `main.on` (`rpc:13`) and the message of `bus.log` under it,
/// without the answer; and the credit line of that message.
fn until_the_message() -> (String, String) {
    let on = index_of("> ", &["\"rpc:13\""]);
    let start: String = S3_CYCLE
        .lines()
        .take(on + 1)
        .map(|line| format!("{line}\n"))
        .collect();
    let message = line(on + 1);
    // The first message of the capture's subscription `u1`, at 100 ms.
    assert!(
        message.starts_with("< ")
            && message.contains("\"u1\"")
            && message.contains("[100000000,100000000]"),
        "{message}"
    );
    let credit = line(on + 3);
    assert!(
        credit.starts_with("> ") && !credit.contains("\"id\""),
        "{credit}"
    );
    (start + &message, credit)
}

/// One run of the edited `s3_cycle` in this process against the replay peer with `script`:
/// what `run` returned, the run folder, what it wrote on the error stream, and the project.
struct Aborted {
    result: Result<ExitCode, CliError>,
    folder: PathBuf,
    said: Vec<String>,
    project: PathBuf,
    install: PathBuf,
}

fn aborted(script: &str, limits: &HostLimits) -> Aborted {
    let case = case_folder();
    let installed = case.join("설치 폴더");
    let hbs = install(&installed, Simulator::Peer(script));
    let project = case.join("프로젝트 폴더");
    copy_project(Project::Example, &project);
    named_like_a_device(&project);
    let out = case.join("기록 폴더");
    let request = hbs_cli::RunRequest {
        tests: vec![InputRef {
            path: project.join("tests").join("s3_cycle.hbt"),
            expected: None,
        }],
        dut: InputRef {
            path: project.join("duts").join("ecu_a.dut.toml"),
            expected: None,
        },
        target: RunTarget::Simulated,
        out: out.clone(),
        selection: Selection::default(),
    };
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    let result = run(
        &request,
        &Install::beside(&hbs),
        limits,
        "9.8.7-test",
        &mut stdout,
        &mut stderr,
    );
    assert!(stdout.is_empty());
    Aborted {
        result,
        folder: run_folder(&out),
        said: lines_of(&stderr)
            .into_iter()
            .filter(|line| line.starts_with("hbs: "))
            .collect(),
        project,
        install: installed,
    }
}

/// The run stopped with the store error of the capture, exit code 4.
fn assert_stopped(ran: &Aborted) {
    assert_eq!(
        ran.result,
        Err(CliError::Store(StoreError::InvalidName {
            name: DEVICE_NAME.to_owned()
        }))
    );
    assert_eq!(
        ran.result.as_ref().unwrap_err().exit_code(),
        ExitCode::Unconfirmed
    );
    assert_stopped_record(&ran.folder, &ran.project);
}

#[test]
fn the_credit_is_given_back_and_the_outstanding_answer_awaited_before_the_safing() {
    if supervised(
        "streams::aborted::the_credit_is_given_back_and_the_outstanding_answer_awaited_before_the_safing",
    ) {
        return;
    }
    let (start, credit) = until_the_message();
    // The next message of the stream (`seq` 2) comes after the first credit; the answer to
    // `main.on` only after the second.
    let next = line(index_of("< ", &["\"u1\"", "[200000000,200000000]"]));
    let on_reply = renumbered("< ", 13, 13);
    let script = [
        start,
        credit.clone(),
        next,
        credit,
        on_reply,
        renumbered("> ", 30, 14),
        renumbered("< ", 30, 14),
        renumbered("> ", 32, 15),
        renumbered("< ", 32, 15),
        renumbered("> ", 34, 16),
        renumbered("< ", 34, 16),
        renumbered("> ", 35, 17),
        renumbered("< ", 35, 17),
        renumbered("> ", 36, 18),
        renumbered("< ", 36, 18),
    ]
    .concat();
    let ran = aborted(&script, &HostLimits::PRODUCT);
    assert_stopped(&ran);
    assert_eq!(journal(&ran.install), sent(&script));
    assert_eq!(
        ran.said,
        [
            USER_NOT_READ.to_owned(),
            attachment_line(),
            format!("hbs: 기록이 미완이다: {}", ran.folder.display()),
        ]
    );
}

#[test]
fn an_outstanding_request_that_is_not_answered_stops_the_safing() {
    if supervised("streams::aborted::an_outstanding_request_that_is_not_answered_stops_the_safing")
    {
        return;
    }
    let (start, credit) = until_the_message();
    let script = [start, credit, "! hold\n".to_owned()].concat();
    let limits = HostLimits {
        sim_reply: Duration::from_millis(1500),
        reap: Duration::from_secs(30),
    };
    let ran = aborted(&script, &limits);
    assert_stopped(&ran);
    // The credit, then nothing: no `device.safe`.
    assert_eq!(journal(&ran.install), sent(&script));
    assert_eq!(
        ran.said,
        [
            USER_NOT_READ.to_owned(),
            "hbs: 실행을 멈추는 중에 걸린 요청에 1500 ms 안에 답이 없다. 안전화 요청을 보내지 않았다"
                .to_owned(),
            "hbs: 끝 상태 main 채널 1: 알 수 없음".to_owned(),
            "hbs: 끝 상태 bus 채널 twin: 알 수 없음".to_owned(),
            attachment_line(),
            format!("hbs: 기록이 미완이다: {}", ran.folder.display()),
        ]
    );
    assert!(journal_path(&ran.install.join("hbs-sim.exe")).is_file());
}

/// F8 (c) (S2-C decisions 51; `hbs_cli.md` 21.3 "중단 길" item 4, its second branch): the peer
/// takes the credit of the failed message and then ends without the answer to `main.on`. The
/// connection's end is the answer the abort path waited for: the closing line with the end's
/// actual reason (8.5, 6.5: the output closed), no request after it, and every opened channel
/// unknown. Slips: the closing line left out or another one written (the line of an outstanding
/// request without an answer, or of the safing's request), a `device.safe` or another request
/// tried after the end, the channels' end states left unsaid, and an exit code other than 4.
#[test]
fn an_outstanding_request_whose_connection_ends_stops_the_safing() {
    if supervised("streams::aborted::an_outstanding_request_whose_connection_ends_stops_the_safing")
    {
        return;
    }
    let (start, credit) = until_the_message();
    let script = [start, credit, "! exit 0\n".to_owned()].concat();
    let ran = aborted(&script, &HostLimits::PRODUCT);
    assert_stopped(&ran);
    // The credit, then nothing: no `device.safe`.
    assert_eq!(journal(&ran.install), sent(&script));
    assert_eq!(
        ran.said,
        [
            USER_NOT_READ.to_owned(),
            "hbs: 시뮬레이터를 끝내는 중에 연결을 잃었다: 출력이 닫혔다".to_owned(),
            "hbs: 끝 상태 main 채널 1: 알 수 없음".to_owned(),
            "hbs: 끝 상태 bus 채널 twin: 알 수 없음".to_owned(),
            attachment_line(),
            format!("hbs: 기록이 미완이다: {}", ran.folder.display()),
        ]
    );
}
