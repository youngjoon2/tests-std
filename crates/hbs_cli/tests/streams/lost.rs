//! A port a received message lost while an exchange was outstanding, and a record that fails
//! before the run ends (`hbs_cli.md` 21.9 items 3 and 13; S2-C decisions 51, C9 (b) and F4). The
//! run is `s1_boot` against the replay peer, called in this process: under the request
//! `main.current` after the first advance (`rpc:16`) the peer sends a `device.event` whose
//! subscription is empty. The table holds no such subscription, so the port is lost
//! (`subscription_unknown`, 21.3 item 2); the engine's lines of the lost port begin with that
//! read, `unknown` `reply_lost` (21.9 item 3), and then the fault, whose detail holds the empty
//! subscription as its text. A record line cannot hold an empty text (`hbs_wire.md` 8), so the
//! fault line is not stored and the run stops on the abort path with `rpc:16` outstanding.
//!
//! - The answer to `rpc:16` comes right after the message: it is awaited, then `device.safe` for
//!   each opened role in the order of the stored safe plan (`ign`, `main`: the profile's
//!   `safe_order`; then `uart`), `device.close` in open order and `shutdown`. The safing goes out
//!   although the record failed, and the store error is said after it. Under the first
//!   `device.safe` the peer sends a message of a subscription no table holds: on the abort path
//!   it gets nothing, no credit and no line (21.3 "중단 길" item 2; it is not one of the messages
//!   21.9 item 5 counts).
//! - The answer never comes (a short `sim_reply`): the line that the outstanding request got no
//!   answer, no request after it, and every opened channel unknown, then the store error.
//!
//! The slips these catch: the exchange the message left outstanding dropped, so that
//! `device.safe` is written while it is outstanding (the second journal would hold it, and its
//! line would be that of a safing request without an answer); the safing left out because the
//! record failed; the safing in open order; the store error said before the safing; and a
//! message of the abort path that fails a check given a credit or counted.

use std::path::{Path, PathBuf};
use std::time::Duration;

use hbs_cli::{CliError, HostLimits, InputRef, Install, run};
use hbs_engine::RunTarget;
use hbs_plan::Selection;
use hbs_record::ExitCode;
use hbs_run_store::StoreError;
use hbs_wire::WireError;

use super::{Project, S1_BOOT, S1_BOOT_RUN, copy_project, journal, sent};
use crate::load::USER_NOT_READ;
use crate::support::{
    Simulator, case_folder, install, lines_of, record_lines, run_folder, supervised,
};

/// The request the message comes under: `main.current` at 100 ms.
pub(super) const UNDER: &str = "\"rpc:16\"";

/// The lines of the reference record before the line of that read: the header and 14 lines.
const BEFORE: usize = 15;

/// The one line of the reference session that starts with `prefix` and holds `text`, with its
/// line end.
pub(super) fn line_with(prefix: &str, text: &str) -> String {
    let found: Vec<&str> = S1_BOOT
        .lines()
        .filter(|line| line.starts_with(prefix) && line.contains(text))
        .collect();
    let [line] = found.as_slice() else {
        panic!("{prefix}{text}: {found:?}");
    };
    format!("{line}\n")
}

/// The `> ` or `< ` line of the reference session with the request id `rpc:<from>`, renumbered
/// `rpc:<to>`: the replay peer answers by position, and the host numbers its requests in the
/// order it sends them.
pub(super) fn renumbered(prefix: &str, from: u32, to: u32) -> String {
    line_with(prefix, &format!("\"rpc:{from}\""))
        .replace(&format!("\"rpc:{from}\""), &format!("\"rpc:{to}\""))
}

/// The script up to `rpc:16` and the message of the empty subscription under it: the banner of
/// the session with its subscription's value emptied.
pub(super) fn until_the_message() -> String {
    let at = S1_BOOT
        .lines()
        .position(|line| line.starts_with("> ") && line.contains(UNDER))
        .unwrap();
    let start: String = S1_BOOT
        .lines()
        .take(at + 1)
        .map(|line| format!("{line}\n"))
        .collect();
    let banner = line_with("< ", "BOOT OK");
    assert_eq!(banner.matches("\"u1\"").count(), 1, "{banner}");
    start + &banner.replace("\"u1\"", "\"\"")
}

/// One run of `s1_boot` in this process against the replay peer with `script`.
pub(super) struct Lost {
    pub(super) result: Result<ExitCode, CliError>,
    pub(super) folder: PathBuf,
    pub(super) said: Vec<String>,
    pub(super) install: PathBuf,
}

fn lost(script: &str, limits: &HostLimits) -> Lost {
    lost_edited(script, limits, &|_| {})
}

/// [`lost`] with the project copy changed by `edit` first.
pub(super) fn lost_edited(script: &str, limits: &HostLimits, edit: &dyn Fn(&Path)) -> Lost {
    let case = case_folder();
    let installed = case.join("설치 폴더");
    let hbs = install(&installed, Simulator::Peer(script));
    let project = case.join("프로젝트 폴더");
    copy_project(Project::Example, &project);
    edit(&project);
    let out = case.join("기록 폴더");
    let request = hbs_cli::RunRequest {
        tests: vec![InputRef {
            path: project.join("tests").join("s1_boot.hbt"),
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
    Lost {
        result,
        folder: run_folder(&out),
        said: lines_of(&stderr)
            .into_iter()
            .filter(|line| line.starts_with("hbs: "))
            .collect(),
        install: installed,
    }
}

/// The run stopped on the record's fault line, exit code 4; the record is the reference's up to
/// the read under `rpc:16`, then that read lost with its reply, and no more.
fn assert_stopped(ran: &Lost) {
    let Err(CliError::Store(StoreError::Line {
        number,
        error: WireError::Unencodable { .. },
    })) = &ran.result
    else {
        panic!("{:?}", ran.result);
    };
    assert_eq!(*number, BEFORE as u64 + 2);
    assert_eq!(
        ran.result.as_ref().unwrap_err().exit_code(),
        ExitCode::Unconfirmed
    );
    let written = record_lines(&ran.folder);
    let reference: Vec<&str> = S1_BOOT_RUN.record.lines().collect();
    assert_eq!(written.len(), BEFORE + 1, "{written:#?}");
    assert_eq!(written[1..BEFORE], reference[1..BEFORE]);
    let read = &written[BEFORE];
    assert!(
        read.contains("\"main.current\"") && read.contains("\"reply_lost\""),
        "{read}"
    );
}

/// The lines of the error stream before and after the safing: the lost port, and the store
/// error of the fault line with the line that says the record is incomplete.
fn port_lost() -> String {
    "hbs: 시뮬레이터와의 연결을 잃었다: 모르는 구독의 메시지: ".to_owned()
}

fn assert_store_error_last(said: &[String], folder: &Path) {
    let [.., store, incomplete] = said else {
        panic!("{said:?}");
    };
    let record = folder.join("run.jsonl");
    assert!(
        store.starts_with(&format!(
            "hbs: {}:{}: 기록 줄이 아니다: 쓸 수 없는 값: ",
            record.display(),
            BEFORE + 2
        )),
        "{store}"
    );
    assert_eq!(
        *incomplete,
        format!("hbs: 기록이 미완이다: {}", folder.display())
    );
}

#[test]
fn the_outstanding_answer_is_awaited_and_the_stored_plan_is_safed_though_the_record_failed() {
    if supervised(
        "streams::lost::the_outstanding_answer_is_awaited_and_the_stored_plan_is_safed_though_the_record_failed",
    ) {
        return;
    }
    let script = [
        until_the_message(),
        line_with("< ", UNDER),
        // `device.safe` of `ign` (d2), `main` (d1), `uart` (d3), as the stored plan orders; under
        // the first, a message of `u9`.
        renumbered("> ", 27, 17),
        line_with("< ", "BOOT OK").replace("\"u1\"", "\"u9\""),
        renumbered("< ", 27, 17),
        renumbered("> ", 29, 18),
        renumbered("< ", 29, 18),
        renumbered("> ", 31, 19),
        renumbered("< ", 31, 19),
        // `device.close` of d1, d2, d3, then `shutdown`.
        renumbered("> ", 33, 20),
        renumbered("< ", 33, 20),
        renumbered("> ", 34, 21),
        renumbered("< ", 34, 21),
        renumbered("> ", 35, 22),
        renumbered("< ", 35, 22),
        renumbered("> ", 36, 23),
        renumbered("< ", 36, 23),
    ]
    .concat();
    let ran = lost(&script, &HostLimits::PRODUCT);
    assert_stopped(&ran);
    assert_eq!(journal(&ran.install), sent(&script));
    // Every channel the safing commanded is confirmed: no line of an unknown end state.
    assert_eq!(ran.said.len(), 4, "{:?}", ran.said);
    assert_eq!(ran.said[..2], [USER_NOT_READ.to_owned(), port_lost()]);
    assert_store_error_last(&ran.said, &ran.folder);
}

#[test]
fn an_outstanding_request_a_lost_port_left_that_is_not_answered_stops_the_safing() {
    if supervised(
        "streams::lost::an_outstanding_request_a_lost_port_left_that_is_not_answered_stops_the_safing",
    ) {
        return;
    }
    let script = until_the_message() + "! hold\n";
    let limits = HostLimits {
        sim_reply: Duration::from_millis(1500),
        reap: Duration::from_secs(30),
    };
    let ran = lost(&script, &limits);
    assert_stopped(&ran);
    // Nothing after `rpc:16`: no `device.safe`.
    assert_eq!(journal(&ran.install), sent(&script));
    assert_eq!(
        ran.said[..6],
        [
            USER_NOT_READ.to_owned(),
            port_lost(),
            "hbs: 실행을 멈추는 중에 걸린 요청에 1500 ms 안에 답이 없다. 안전화 요청을 보내지 않았다"
                .to_owned(),
            "hbs: 끝 상태 ign 채널 1: 알 수 없음".to_owned(),
            "hbs: 끝 상태 main 채널 1: 알 수 없음".to_owned(),
            "hbs: 끝 상태 uart 채널 twin: 알 수 없음".to_owned(),
        ]
    );
    assert_eq!(ran.said.len(), 8, "{:?}", ran.said);
    assert_store_error_last(&ran.said, &ran.folder);
}
