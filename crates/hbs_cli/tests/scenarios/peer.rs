//! The replay peer of `hbs_testkit` in the place of `hbs-sim.exe` (OD-36, `hbs_cli.md` 16).
//! The scripts are the stage-2 re-issues of the stage-1 transcripts (`a_<id>`, package S2-C3
//! row j3, `hbs_cli.md` 20.14): the greeting cites the type set of the stage-2 `supply`, the
//! open reply carries the groups and ratings of the stage-2 twin.
//!
//! - For each of the five real-simulator transcripts, the peer answers with that transcript's
//!   reply lines; what `hbs.exe` sent, as the peer's journal holds it, is the transcript's `> `
//!   lines after `mask_transcript_line`, and the simulator's arguments name the inputs by their
//!   digests in the input store. The run is that scenario's run (record, stdout, exit code).
//! - `peer_faults` and `sim_lost` give their reference records and exit code 4; `sim_lost`'s
//!   peer ends after it received the request of the window's first sample, the host's last
//!   write, so the record says the actual reason, `stdout_closed`. Events, not timing, order
//!   the peer's end and the host's writes (the test's comment says which).
//! - The stall test (TS-14): the peer of `sim_lost` holds instead of ending; with a short
//!   `sim_reply`, `run` records the port as lost for the actual reason, `deadline`, and sends
//!   nothing after.
//! - The session's ends that a script can cause (`hbs_cli.md` 5, 6.5, 6.6, 8.5): a greeting
//!   that does not come within the limit, a greeting whose fault cannot be stored, a peer that
//!   ends after the greeting, and the replies to the requests that end the session.
//! - A record that stops taking lines after a role was opened (`hbs_cli.md` 6.1, 18 #14): the
//!   host sends `device.safe` for the opened role, then `device.close` and `shutdown`, writes
//!   nothing more, and returns the store error (exit code 4); a reply to that `device.safe`
//!   that is not understood or does not say the channel was commanded is said, with the
//!   channel whose end state is then unknown.
//! - The greeting carries the version `run` was given, which the comparison of the journal
//!   masks.
//!
//! The slips these catch: a request byte (member order, an argument's spelling, the call serial,
//! a lane's message), a request sent twice or after the end, an argument of the simulator, a
//! reply the host maps to another result, a reason of the lost port that did not happen, a
//! greeting's limit taken for another fault, a request sent after a failed greeting or after a
//! request that went unanswered, the reason of a refused request other than the connection's
//! end, a fault line for a request that ends the session, a reply to such a request left
//! unsaid or changing the record, a run whose record failed with an opened role that sends no
//! `device.safe`, `device.close` or `shutdown` (or another order, or records more), the reply
//! of that `device.safe` dropped unseen, and a greeting with another version than the one
//! given.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use hbs_bench::fixtures::{
    digest_dut_board_a, digest_dut_board_a_foreign, digest_sim_board_a, digest_sim_board_a_foreign,
};
use hbs_catalog::fixtures::TEXT_STD_SUPPLY;
use hbs_cli::{CliError, HostLimits, Install, run};
use hbs_record::fixtures::{events_sim_lost_cut, fault_event};
use hbs_record::{ActionOutcome, EventBody, ExitCode, FaultEvent, FaultKind, LineOutcome};
use hbs_rpc::Message;
use hbs_run_store::StoreError;
use hbs_schema::{Detail, Digest, UnitTable};
use hbs_testkit::peer::journal_path;
use hbs_wire::device::{Body, Initialize, mask_transcript_line};
use hbs_wire::record::{decode_line, mask_header};

use super::real::{assert_scenario, run_scenario};
use super::scenario;
use crate::load::PLACE_LINE;
use crate::support::{
    Simulator, case_folder, frozen_install as install, lines_of, project, record_lines, request,
    result_lines, run_folder, supervised,
};

const PASS: &str = include_str!("../../../../fixtures/s2/transcripts/a_pass.transcript");
const FAIL_CURRENT: &str =
    include_str!("../../../../fixtures/s2/transcripts/a_fail_current.transcript");
const FAIL_TEARDOWN: &str =
    include_str!("../../../../fixtures/s2/transcripts/a_fail_teardown.transcript");
const FOREIGN_SETPOINT: &str =
    include_str!("../../../../fixtures/s2/transcripts/a_foreign_setpoint.transcript");
const NO_VERDICT: &str =
    include_str!("../../../../fixtures/s2/transcripts/a_no_verdict.transcript");
const PEER_FAULTS: &str =
    include_str!("../../../../fixtures/s2/transcripts/a_peer_faults.transcript");
const SIM_LOST: &str = include_str!("../../../../fixtures/s2/transcripts/a_sim_lost.transcript");
/// The session whose `unsupported` reply (without a `detail`) gives the bytes of the host's
/// answer to a request of the adapter (`hbs_cli.md` 21.3).
const SIM_FAULTS: &str =
    include_str!("../../../../fixtures/s2/transcripts/a_sim_faults.transcript");

/// The type-set digest every re-issued session cites in `initialize`: the one type file a run on
/// `board_a` gives the simulator, the stage-2 `supply.type.toml` (`hbs_cli.md` 20.8).
const CITED: &str = "b7a3def220029fe85b60c970574ced5704cd52d2bda8d95e608e32cdeeb26a91";

/// The `> ` lines of a transcript: what the host writes, in order.
fn requests(transcript: &str) -> Vec<&str> {
    transcript
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .collect()
}

/// The arguments `hbs.exe` gives the simulator for `dut` with model `sim` (`hbs_sim.md` 18.1,
/// `hbs_cli.md` 20.8): the type file of the profile's one role (the stage-2 `supply` of the std
/// pack; the pack declares no unit, so there is no units input), the profile, the model, each
/// by its digest and its file in the input store.
fn simulator_arguments(out: &Path, dut: Digest, sim: Digest) -> Vec<String> {
    let stored = |digest: &Digest| {
        out.join("inputs")
            .join(digest.hex())
            .to_str()
            .unwrap()
            .to_owned()
    };
    let supply = hbs_files::digest(TEXT_STD_SUPPLY.as_bytes());
    [("type", supply), ("dut", dut), ("sim", sim)]
        .into_iter()
        .flat_map(|(kind, digest)| {
            [
                "--input".to_owned(),
                kind.to_owned(),
                digest.as_str().to_owned(),
                stored(&digest),
            ]
        })
        .collect()
}

/// The peer's journal: the arguments it was given, then every line it received as received.
fn journal_as_is(install: &Path, arguments: usize) -> (Vec<String>, Vec<String>) {
    let text = fs::read_to_string(journal_path(&install.join("hbs-sim.exe"))).unwrap();
    let lines = lines_of(text.as_bytes());
    let (given, received) = lines.split_at(arguments);
    let given = given
        .iter()
        .map(|line| line.strip_prefix("# arg ").unwrap().to_owned())
        .collect();
    (given, received.to_vec())
}

/// The peer's journal: the arguments it was given, then every line it received, masked.
fn journal(install: &Path, arguments: usize) -> (Vec<String>, Vec<String>) {
    let (given, received) = journal_as_is(install, arguments);
    let received = received
        .iter()
        .map(|line| mask_transcript_line(line).unwrap())
        .collect();
    (given, received)
}

fn replayed(id: &str, transcript: &str) {
    let scenario = scenario(id);
    let ran = run_scenario(scenario, Simulator::Peer(transcript));
    assert_scenario(scenario, &ran);
    let (dut, sim) = if scenario.dut == "board_a_foreign" {
        (digest_dut_board_a_foreign(), digest_sim_board_a_foreign())
    } else {
        (digest_dut_board_a(), digest_sim_board_a())
    };
    let expected = simulator_arguments(&ran.out, dut, sim);
    let (given, received) = journal(&ran.install, expected.len());
    assert_eq!(given, expected, "{id}: the simulator's arguments");
    assert_eq!(received, requests(transcript), "{id}: the requests");
}

#[test]
fn pass() {
    if supervised("scenarios::peer::pass") {
        return;
    }
    replayed("pass", PASS);
}

#[test]
fn fail_current() {
    if supervised("scenarios::peer::fail_current") {
        return;
    }
    replayed("fail_current", FAIL_CURRENT);
}

#[test]
fn fail_teardown() {
    if supervised("scenarios::peer::fail_teardown") {
        return;
    }
    replayed("fail_teardown", FAIL_TEARDOWN);
}

#[test]
fn foreign_setpoint() {
    if supervised("scenarios::peer::foreign_setpoint") {
        return;
    }
    replayed("foreign_setpoint", FOREIGN_SETPOINT);
}

#[test]
fn no_verdict() {
    if supervised("scenarios::peer::no_verdict") {
        return;
    }
    replayed("no_verdict", NO_VERDICT);
}

#[test]
fn peer_faults() {
    if supervised("scenarios::peer::peer_faults") {
        return;
    }
    replayed("peer_faults", PEER_FAULTS);
}

/// The first end reason of the connection is `stdout_closed` in every run, not only in the runs
/// where the peer's end and a write of the host fall one way: a write that met the closed pipe
/// first would make it `pipe_write_failed`. Events order the two (`hbs_testkit.md` 6.3,
/// `hbs_cli.md` 6.5 and 6.6, `hbs_rpc.md` "stdout EOF" and "종료된 연결에 송신"):
///
/// 1. The peer ends right after one event: it received the host's last request through its
///    LF. In the script that request (`rpc:7`, the window's first sample) has no reply line and
///    the directive `! exit 1` follows it (asserted below), so the peer reads that line, journals
///    it and exits. The LF is the frame's last byte, so the pipe had taken the whole frame, and
///    the host's write of it was done, before the peer could read it. When the peer ends, no
///    write of the host is under way.
/// 2. The host writes nothing between a request and its answer: one exchange is outstanding at
///    a time. The stall test below holds the peer after this same request and finds nothing
///    after it in the journal.
/// 3. The answer of that request is the end of the connection. Its first reason is stored when
///    the peer's stdout reaches its end and is never replaced; a send on an ended connection is
///    refused before it is written, and after `port_lost` the host sends nothing more.
///
/// So no write of the host reaches the pipe after the peer ended and before the host saw the
/// end of stdout.
#[test]
fn sim_lost() {
    if supervised("scenarios::peer::sim_lost") {
        return;
    }
    // 1: the peer's end directly follows the last request line, with no reply line between.
    let script: Vec<&str> = SIM_LOST.lines().collect();
    let [.., last_request, directive] = script.as_slice() else {
        panic!("{script:?}");
    };
    assert_eq!(*directive, "! exit 1");
    assert_eq!(
        last_request.strip_prefix("> "),
        requests(SIM_LOST).last().copied(),
        "the line above the directive is the last request line"
    );
    // The journal holds every request whole, the last one with its LF, and nothing more: the
    // peer ended on the event of 1.
    replayed("sim_lost", SIM_LOST);
}

#[test]
fn a_simulator_that_does_not_answer_is_lost_at_the_deadline() {
    if supervised("scenarios::peer::a_simulator_that_does_not_answer_is_lost_at_the_deadline") {
        return;
    }
    let case = case_folder();
    assert_eq!(SIM_LOST.matches("! exit 1").count(), 1);
    let script = SIM_LOST.replace("! exit 1", "! hold");
    let installed = case.join("설치 폴더");
    install(&installed, Simulator::Peer(&script));
    let project = project(&case.join("프로젝트 폴더"));
    let out = case.join("기록 폴더");
    let request = request(
        &project.join("tests").join("pass.hbt"),
        &project.join("duts").join("board_a.dut.toml"),
        &out,
    );
    // A short limit, so the stall ends the run within the test; long enough that launching and
    // greeting the peer stay well inside it.
    let limits = HostLimits {
        sim_reply: Duration::from_secs(3),
        reap: Duration::from_secs(10),
    };
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let result = run(
        &request,
        &Install::beside(&installed.join("hbs.exe")).with_user_packs(installed.join("사용자 자리")),
        &limits,
        "0.0.0",
        &mut stdout,
        &mut stderr,
    );
    assert_eq!(result, Ok(ExitCode::Errored));

    // The record is `sim_lost`'s of record version 3 (FX-PORT: with the lines the loss cut,
    // `fixtures/s7/ports/sim_lost`), with the actual reason: the deadline, on the read that was
    // outstanding and on the fault.
    let deadline = || Detail {
        kind: "deadline".to_owned(),
        text: None,
    };
    let expected: Vec<EventBody> = events_sim_lost_cut()
        .into_iter()
        .skip(1)
        .map(|event| match event.body {
            EventBody::Read(mut read)
                if read.outcome == ActionOutcome::Issued(LineOutcome::Unknown) =>
            {
                read.detail = Some(deadline());
                EventBody::Read(read)
            }
            EventBody::Fault(mut fault) => {
                fault.detail = Some(deadline());
                EventBody::Fault(fault)
            }
            body => body,
        })
        .collect();
    let folder = run_folder(&out);
    let lines = record_lines(&folder);
    assert_eq!(
        mask_header(&lines[0]).unwrap(),
        crate::support::archived_header(scenario("sim_lost").record.lines().next().unwrap())
    );
    let written: Vec<EventBody> = lines[1..]
        .iter()
        // A re-issued stage-1 record: its header declares no unit, so its table is the
        // product table.
        .map(|line| decode_line(line, &UnitTable::product()).unwrap().value.body)
        .collect();
    assert_eq!(written, expected);

    let scenario = scenario("sim_lost");
    assert_eq!(
        lines_of(&stdout),
        result_lines(scenario.dut, scenario.lines, &folder)
    );
    assert!(
        lines_of(&stderr)
            .iter()
            .any(|line| line == "hbs: 시뮬레이터와의 연결을 잃었다: 3000 ms 안에 답이 없다"),
        "{}",
        String::from_utf8_lossy(&stderr)
    );
    // Nothing was sent after the request the peer held: no close, no shutdown, no second try.
    // The peer reads and journals everything until the host closes its stdin, so this also
    // shows that the host writes nothing while that request waits for its answer (point 2 of
    // `sim_lost`).
    let expected_arguments = simulator_arguments(&out, digest_dut_board_a(), digest_sim_board_a());
    let (given, received) = journal(&installed, expected_arguments.len());
    assert_eq!(given, expected_arguments);
    assert_eq!(received, requests(SIM_LOST));
}

/// The lines of a transcript, each with its line end, from the format line on.
fn script_lines(transcript: &str) -> Vec<String> {
    transcript.lines().map(|line| format!("{line}\n")).collect()
}

/// A run of `pass.hbt` on `board_a` against the peer, as `run` left it.
struct Session {
    result: Result<ExitCode, CliError>,
    folder: PathBuf,
    stdout: Vec<u8>,
    /// The requests the peer received, masked.
    received: Vec<String>,
    /// The requests the peer received, as received.
    as_is: Vec<String>,
    /// Where the peer stands as `hbs-sim.exe`.
    sim_host: PathBuf,
}

/// The `out` of the runs against the peer, in the worker's case folder.
fn out_folder() -> PathBuf {
    case_folder().join("기록 폴더")
}

/// The version `run` is given in the runs against the peer: the record's header and the
/// `initialize` request carry it.
const TOOL_VERSION: &str = "9.8.7-test";

/// Runs `pass.hbt` on `board_a` against the peer with `script`, with `limits` and the error
/// stream `err`, in the worker's case folder.
fn session(script: &str, limits: &HostLimits, err: &mut dyn Write) -> Session {
    let case = case_folder();
    let installed = case.join("설치 폴더");
    install(&installed, Simulator::Peer(script));
    let project = project(&case.join("프로젝트 폴더"));
    let out = out_folder();
    let request = request(
        &project.join("tests").join("pass.hbt"),
        &project.join("duts").join("board_a.dut.toml"),
        &out,
    );
    let mut stdout = Vec::new();
    let result = run(
        &request,
        &Install::beside(&installed.join("hbs.exe")).with_user_packs(installed.join("사용자 자리")),
        limits,
        TOOL_VERSION,
        &mut stdout,
        err,
    );
    let arguments = simulator_arguments(&out, digest_dut_board_a(), digest_sim_board_a());
    let (given, as_is) = journal_as_is(&installed, arguments.len());
    assert_eq!(given, arguments);
    let received = as_is
        .iter()
        .map(|line| mask_transcript_line(line).unwrap())
        .collect();
    Session {
        result,
        folder: run_folder(&out),
        stdout,
        received,
        as_is,
        sim_host: installed.join("hbs-sim.exe"),
    }
}

/// The record's lines after its header; the header is the one of every run of `pass.hbt` on
/// `board_a`.
fn events_after_header(folder: &Path) -> Vec<EventBody> {
    let lines = record_lines(folder);
    assert_eq!(
        mask_header(&lines[0]).unwrap(),
        crate::support::archived_header(super::scenario("pass").record.lines().next().unwrap())
    );
    lines[1..]
        .iter()
        // A re-issued stage-1 record: its header declares no unit, so its table is the
        // product table.
        .map(|line| decode_line(line, &UnitTable::product()).unwrap().value.body)
        .collect()
}

/// A run of `pass.hbt` against the peer.
struct Against {
    result: Result<ExitCode, hbs_cli::CliError>,
    /// The record's lines after the header.
    events: Vec<EventBody>,
    /// The result lines before the folder line.
    shown: Vec<String>,
    /// The error stream's lines.
    said: Vec<String>,
    /// The requests the peer received, masked.
    received: Vec<String>,
    /// Where the peer stands as `hbs-sim.exe`.
    sim_host: PathBuf,
}

/// Runs `pass.hbt` on `board_a` against the peer with `script` and `limits`, in the worker's
/// case folder; the run reached its result lines.
fn run_pass_with(script: &str, limits: &HostLimits) -> Against {
    let mut stderr = Vec::new();
    let ran = session(script, limits, &mut stderr);
    let mut shown = lines_of(&ran.stdout);
    assert_eq!(shown.pop(), Some(format!("기록: {}", ran.folder.display())));
    // The profile line comes first, once (FX-STOP); the lines after it are the result's.
    assert_eq!(
        shown.first(),
        Some(&crate::support::profile_line("board_a"))
    );
    shown.remove(0);
    Against {
        result: ran.result,
        events: events_after_header(&ran.folder),
        shown,
        said: lines_of(&stderr),
        received: ran.received,
        sim_host: ran.sim_host,
    }
}

/// Runs `pass.hbt` on `board_a` against the peer with `script`, with the product's limits.
fn run_pass_against(script: &str) -> Against {
    run_pass_with(script, &HostLimits::PRODUCT)
}

/// Limits short enough that a stall ends the run within the test, long enough that launching
/// and answering the peer stay well inside them.
const SHORT: HostLimits = HostLimits {
    sim_reply: Duration::from_secs(2),
    reap: Duration::from_secs(10),
};

/// The lines of the error stream that are the session's (`hbs:`), without the diagnostics. The
/// loader writes no line of a pack place here (the install's user place is a scratch folder that
/// holds nothing, contract change S3-CS; stage 2 said the unread user place first): that is
/// asserted here, once.
fn host_lines(said: &[String]) -> Vec<String> {
    let lines: Vec<String> = said
        .iter()
        .filter(|line| line.starts_with("hbs: "))
        .cloned()
        .collect();
    assert!(
        lines.iter().all(|line| !line.starts_with(PLACE_LINE)),
        "{said:?}"
    );
    lines
}

/// The events of the reference record of `pass` after its header.
fn pass_events() -> Vec<EventBody> {
    super::scenario("pass")
        .record
        .lines()
        .skip(1)
        // A re-issued stage-1 record: its header declares no unit, so its table is the
        // product table.
        .map(|line| decode_line(line, &UnitTable::product()).unwrap().value.body)
        .collect()
}

#[test]
fn a_greeting_with_another_registry_digest_is_handshake_failed_and_nothing_follows() {
    if supervised(
        "scenarios::peer::a_greeting_with_another_registry_digest_is_handshake_failed_and_nothing_follows",
    ) {
        return;
    }
    let cited = CITED;
    let other = "1".repeat(64);
    let mut lines = script_lines(PASS);
    lines.truncate(3);
    assert_eq!(lines[2].matches(cited).count(), 1);
    lines[2] = lines[2].replace(cited, &other);
    let Against {
        result,
        events,
        shown,
        said,
        received,
        ..
    } = run_pass_against(&lines.concat());
    assert_eq!(result, Ok(ExitCode::Errored));
    assert_eq!(
        events,
        [
            EventBody::Fault(FaultEvent {
                detail: Some(Detail {
                    kind: "manifest".to_owned(),
                    text: Some(other.clone()),
                }),
                ..fault_event(FaultKind::HandshakeFailed)
            }),
            EventBody::Tail,
        ]
    );
    assert!(shown.is_empty(), "{shown:?}");
    assert!(
        said.contains(&format!(
            "hbs: 시뮬레이터와 첫 요청이 맞지 않았다: 다른 타입 목록 다이제스트 {other}"
        )),
        "{said:?}"
    );
    // After a failed greeting no request follows.
    assert_eq!(received, requests(PASS)[..1]);
}

#[test]
fn a_device_opened_with_two_channels_is_open_failed_and_the_session_is_shut_down() {
    if supervised(
        "scenarios::peer::a_device_opened_with_two_channels_is_open_failed_and_the_session_is_shut_down",
    ) {
        return;
    }
    let mut lines = script_lines(PASS);
    let shutdown: Vec<String> = lines[lines.len() - 2..]
        .iter()
        .map(|line| line.replace("rpc:38", "rpc:3"))
        .collect();
    lines.truncate(5);
    assert_eq!(lines[4].matches("[\"1\"]").count(), 1);
    lines[4] = lines[4].replace("[\"1\"]", "[\"1\",\"2\"]");
    let opened = lines[4].trim_end().strip_prefix("< ").unwrap().to_owned();
    lines.extend(shutdown.iter().cloned());
    let Against {
        result,
        events,
        shown,
        said,
        received,
        ..
    } = run_pass_against(&lines.concat());
    assert_eq!(result, Ok(ExitCode::Errored));
    // The reply's `result` member as received: what a record keeps of a reply not understood.
    let message = hbs_rpc::Message::parse(opened.as_bytes()).unwrap();
    let raw = message.field("result").unwrap().get().to_owned();
    assert_eq!(
        events,
        [
            EventBody::Fault(FaultEvent {
                detail: Some(Detail {
                    kind: "not_understood".to_owned(),
                    text: Some(raw.clone()),
                }),
                ..fault_event(FaultKind::OpenFailed)
            }),
            EventBody::Tail,
        ]
    );
    assert!(shown.is_empty(), "{shown:?}");
    assert!(
        said.contains(&format!(
            "hbs: 역할 main의 장비를 열지 못했다: 알아듣지 못한 답: {raw}"
        )),
        "{said:?}"
    );
    // No role was opened, so only `shutdown` follows the failed open.
    let mut expected: Vec<String> = requests(PASS)[..2]
        .iter()
        .map(|line| (*line).to_owned())
        .collect();
    expected.push(
        shutdown[0]
            .trim_end()
            .strip_prefix("> ")
            .unwrap()
            .to_owned(),
    );
    assert_eq!(received, expected);
}

#[test]
fn a_greeting_that_does_not_come_within_the_limit_is_launch_failed_and_nothing_follows() {
    if supervised(
        "scenarios::peer::a_greeting_that_does_not_come_within_the_limit_is_launch_failed_and_nothing_follows",
    ) {
        return;
    }
    // The peer holds from its start: it reads the greeting and answers nothing.
    let Against {
        result,
        events,
        shown,
        said,
        received,
        sim_host,
    } = run_pass_with("hbs-transcript 1\n! hold\n", &SHORT);
    assert_eq!(result, Ok(ExitCode::Errored));
    assert_eq!(
        events,
        [
            EventBody::Fault(FaultEvent {
                detail: Some(Detail {
                    kind: "deadline".to_owned(),
                    text: None,
                }),
                ..fault_event(FaultKind::LaunchFailed)
            }),
            EventBody::Tail,
        ]
    );
    assert!(shown.is_empty(), "{shown:?}");
    assert_eq!(
        host_lines(&said),
        [format!(
            "hbs: 시뮬레이터를 띄우지 못했다: {}: 2000 ms 안에 답이 없다",
            sim_host.display()
        )]
    );
    // Nothing follows the greeting that went unanswered: no shutdown.
    assert_eq!(received, requests(PASS)[..1]);
}

/// An error stream that, once `trigger` was said, holds an exclusive lock on the record of the
/// run folder in `out`: the store's next line cannot be written. A store failure at the moment
/// the test wants.
struct LockOn {
    trigger: &'static str,
    out: PathBuf,
    said: Vec<u8>,
    lock: Option<fs::File>,
}

impl Write for LockOn {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.said.extend_from_slice(bytes);
        if self.lock.is_none() && String::from_utf8_lossy(&self.said).contains(self.trigger) {
            let record = fs::File::open(run_folder(&self.out).join("run.jsonl")).unwrap();
            record.lock().unwrap();
            self.lock = Some(record);
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Runs `pass.hbt` against the peer with `script` and `limits`; the fault of the failed
/// greeting, said first as `trigger`, cannot be stored. The run stops with that store error,
/// its record incomplete, and nothing is sent after the greeting (`hbs_cli.md` 6.6 3).
fn a_failed_greeting_whose_fault_cannot_be_stored(
    script: &str,
    limits: &HostLimits,
    trigger: &'static str,
) {
    let mut err = LockOn {
        trigger,
        out: out_folder(),
        said: Vec::new(),
        lock: None,
    };
    let ran = session(script, limits, &mut err);
    let LockOn { said, lock, .. } = err;
    drop(lock);
    let record = ran.folder.join("run.jsonl");
    let Err(CliError::Store(StoreError::Write { path, detail })) = &ran.result else {
        panic!("{:?}", ran.result);
    };
    assert_eq!(path, &record);
    assert_eq!(
        ran.result.as_ref().unwrap_err().exit_code(),
        ExitCode::Unconfirmed
    );
    assert!(ran.stdout.is_empty());
    let said = host_lines(&lines_of(&said));
    assert_eq!(said.len(), 3, "{said:?}");
    assert!(said[0].starts_with(trigger), "{said:?}");
    assert_eq!(
        said[1..],
        [
            format!("hbs: {}: 쓰지 못했다: {detail}", record.display()),
            format!("hbs: 기록이 미완이다: {}", ran.folder.display()),
        ]
    );
    // The record holds the header and nothing more: it is incomplete.
    assert!(events_after_header(&ran.folder).is_empty());
    assert_eq!(ran.received, requests(PASS)[..1]);
}

#[test]
fn a_greeting_with_another_digest_whose_fault_cannot_be_stored_sends_nothing_after() {
    if supervised(
        "scenarios::peer::a_greeting_with_another_digest_whose_fault_cannot_be_stored_sends_nothing_after",
    ) {
        return;
    }
    let cited = CITED;
    let mut lines = script_lines(PASS);
    lines.truncate(3);
    lines[2] = lines[2].replace(cited, &"1".repeat(64));
    a_failed_greeting_whose_fault_cannot_be_stored(
        &lines.concat(),
        &HostLimits::PRODUCT,
        "hbs: 시뮬레이터와 첫 요청이 맞지 않았다: ",
    );
}

#[test]
fn a_greeting_that_does_not_come_and_whose_fault_cannot_be_stored_sends_nothing_after() {
    if supervised(
        "scenarios::peer::a_greeting_that_does_not_come_and_whose_fault_cannot_be_stored_sends_nothing_after",
    ) {
        return;
    }
    a_failed_greeting_whose_fault_cannot_be_stored(
        "hbs-transcript 1\n! hold\n",
        &SHORT,
        "hbs: 시뮬레이터를 띄우지 못했다: ",
    );
}

#[test]
fn a_peer_that_ends_after_the_greeting_is_open_failed_and_ending_says_the_connection_is_lost() {
    if supervised(
        "scenarios::peer::a_peer_that_ends_after_the_greeting_is_open_failed_and_ending_says_the_connection_is_lost",
    ) {
        return;
    }
    let mut lines = script_lines(PASS);
    lines.truncate(3);
    lines.push("! exit 1\n".to_owned());
    let Against {
        result,
        events,
        shown,
        said,
        received,
        ..
    } = run_pass_against(&lines.concat());
    assert_eq!(result, Ok(ExitCode::Errored));
    let [EventBody::Fault(fault), EventBody::Tail] = events.as_slice() else {
        panic!("{events:?}");
    };
    assert_eq!(fault.kind, FaultKind::OpenFailed);
    assert_eq!((fault.at, fault.clock), (None, None));
    // The connection's actual end: the peer's output closed, or the open met its closed input
    // first (`hbs_record.md` 5.4).
    let detail = fault.detail.clone().unwrap();
    let reason = match (detail.kind.as_str(), detail.text) {
        ("stdout_closed", None) => "출력이 닫혔다".to_owned(),
        ("pipe_write_failed", Some(text)) => format!("입력에 쓰지 못했다: {text}"),
        (kind, text) => panic!("not an end of this connection: {kind} {text:?}"),
    };
    assert!(shown.is_empty(), "{shown:?}");
    // After `open_failed` the session is shut down; that request is refused, for the
    // connection's end, and said as a request that ends the session: the record holds no
    // `port_lost`.
    assert_eq!(
        host_lines(&said),
        [
            format!("hbs: 역할 main의 장비를 열지 못했다: {reason}"),
            format!("hbs: 시뮬레이터를 끝내는 중에 연결을 잃었다: {reason}"),
        ]
    );
    assert_eq!(received, requests(PASS)[..1]);
}

/// The position of the line of `lines` that starts with `prefix` (`> ` or `< `) and names the
/// request `rpc:<id>`: there is one.
fn line_of(lines: &[String], prefix: &str, id: u32) -> usize {
    let quoted = format!("\"rpc:{id}\"");
    let found: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.starts_with(prefix) && line.contains(&quoted))
        .map(|(at, _)| at)
        .collect();
    let [at] = found.as_slice() else {
        panic!("{prefix}{quoted}: {found:?}");
    };
    *at
}

/// The reply line of `variants.lines` that refuses with a detail, as the reply to `rpc:<id>`.
/// The wire's member names are written only in `hbs_wire` and the transcripts (design 11,
/// rule 5), so the replies of these tests are made from transcript lines.
fn refusal_to(id: u32) -> String {
    const VARIANTS: &str = include_str!("../../../../fixtures/s1/transcripts/variants.lines");
    let refusal = VARIANTS
        .lines()
        .find(|line| line.starts_with("< ") && line.contains("no member select"))
        .unwrap();
    assert_eq!(refusal.matches("\"rpc:5\"").count(), 1, "{refusal}");
    format!(
        "{}\n",
        refusal.replace("\"rpc:5\"", &format!("\"rpc:{id}\""))
    )
}

#[test]
fn the_replies_to_the_requests_that_end_the_session_are_said_and_change_nothing() {
    if supervised(
        "scenarios::peer::the_replies_to_the_requests_that_end_the_session_are_said_and_change_nothing",
    ) {
        return;
    }
    // `device.close` is refused; `shutdown` answers with a result that is no object.
    let mut lines = script_lines(PASS);
    let close = line_of(&lines, "< ", 37);
    lines[close] = refusal_to(37);
    let shutdown = line_of(&lines, "< ", 38);
    assert_eq!(lines[shutdown].matches("{}").count(), 1);
    lines[shutdown] = lines[shutdown].replace("{}", "[]");
    let Against {
        result,
        events,
        shown,
        said,
        received,
        ..
    } = run_pass_against(&lines.concat());
    assert_eq!(result, Ok(ExitCode::Clean));
    assert_eq!(events, pass_events());
    assert_eq!(shown, super::scenario("pass").lines);
    assert_eq!(
        host_lines(&said),
        [
            "hbs: 끝내는 요청에 오류 답: unsupported no member select",
            "hbs: 끝내는 요청에 알아듣지 못한 답: []",
        ]
    );
    // An error reply to `device.close` is a reply: `shutdown` follows.
    assert_eq!(received, requests(PASS));
}

#[test]
fn a_request_that_ends_the_session_and_gets_no_reply_is_said_and_nothing_follows() {
    if supervised(
        "scenarios::peer::a_request_that_ends_the_session_and_gets_no_reply_is_said_and_nothing_follows",
    ) {
        return;
    }
    // The peer reads `device.close` and holds.
    let mut lines = script_lines(PASS);
    let close = line_of(&lines, "> ", 37);
    lines.truncate(close + 1);
    lines.push("! hold\n".to_owned());
    let Against {
        result,
        events,
        shown,
        said,
        received,
        ..
    } = run_pass_with(&lines.concat(), &SHORT);
    assert_eq!(result, Ok(ExitCode::Clean));
    assert_eq!(events, pass_events());
    assert_eq!(shown, super::scenario("pass").lines);
    assert_eq!(
        host_lines(&said),
        ["hbs: 끝내는 요청에 2000 ms 안에 답이 없다"]
    );
    // No `shutdown` after the request that went unanswered.
    let all = requests(PASS);
    assert_eq!(received, all[..all.len() - 1]);
}

#[test]
fn an_open_that_gets_no_reply_is_open_failed_and_nothing_follows() {
    if supervised("scenarios::peer::an_open_that_gets_no_reply_is_open_failed_and_nothing_follows")
    {
        return;
    }
    // The peer answers the greeting, reads `device.open` and holds.
    let mut lines = script_lines(PASS);
    lines.truncate(4);
    lines.push("! hold\n".to_owned());
    let Against {
        result,
        events,
        shown,
        said,
        received,
        ..
    } = run_pass_with(&lines.concat(), &SHORT);
    assert_eq!(result, Ok(ExitCode::Errored));
    assert_eq!(
        events,
        [
            EventBody::Fault(FaultEvent {
                detail: Some(Detail {
                    kind: "deadline".to_owned(),
                    text: None,
                }),
                ..fault_event(FaultKind::OpenFailed)
            }),
            EventBody::Tail,
        ]
    );
    assert!(shown.is_empty(), "{shown:?}");
    assert_eq!(
        host_lines(&said),
        ["hbs: 역할 main의 장비를 열지 못했다: 2000 ms 안에 답이 없다"]
    );
    // The open stays outstanding and nothing more is written: no `shutdown` (the peer journals
    // what it reads while it holds).
    assert_eq!(received, requests(PASS)[..2]);
}

#[test]
fn the_greeting_carries_the_version_run_was_given() {
    if supervised("scenarios::peer::the_greeting_carries_the_version_run_was_given") {
        return;
    }
    let mut stderr = Vec::new();
    let ran = session(PASS, &HostLimits::PRODUCT, &mut stderr);
    assert_eq!(ran.result, Ok(ExitCode::Clean));
    // The `initialize` request as the peer received it, read with the codec: the member the
    // comparison of the journal masks is the version given to `run`.
    let greeting = Message::parse(ran.as_is[0].as_bytes()).unwrap();
    let sent = Initialize::decode(greeting.field("params").unwrap())
        .unwrap()
        .value;
    assert_eq!(sent.host.version, TOOL_VERSION);
    assert_eq!(ran.received[0], requests(PASS)[0]);
}

/// `line` with the request id `rpc:<from>` replaced by `rpc:<to>`: the replay peer answers by
/// position, and the host numbers its requests in the order it sends them.
fn renumbered(line: &str, from: u32, to: u32) -> String {
    let from = format!("\"rpc:{from}\"");
    assert_eq!(line.matches(&from).count(), 1, "{from} once in {line}");
    line.replace(&from, &format!("\"rpc:{to}\""))
}

/// The start of the line the host says for a message the simulator sends on its own: the
/// moment the record of the runs below is locked.
const OWN_MESSAGE: &str = "hbs: 시뮬레이터가 보낸 알아듣지 못한 메시지: ";

/// The script of a run of `pass.hbt` whose record stops taking lines once `main` was opened, with
/// `safe` as the reply line of the `device.safe` that follows; and the requests the host sends
/// in it.
///
/// The peer answers the greeting and the open of `pass`, and sends a message of its own (the
/// first request line of `pass`, a request with the id `rpc:1`) before the open's reply. Events
/// order the lock and the store's first line after it: the message comes before that reply on
/// the pipe, so the host has it in hand when it takes the reply, and it serves what it has in
/// hand before it looks at a reply; so it says the message, and the error stream locks the
/// record, before it takes the reply to `device.safe_plan` at the latest. A request of the
/// adapter is answered `unsupported` without a `detail` (`hbs_cli.md` 21.3, S2-N16b): that
/// answer is the host's third line, before `device.safe_plan` (the bytes are the `unsupported`
/// reply of `a_sim_faults` with the id `rpc:1`). The engine gives no record line before the
/// reply to the safe plan, and the line of the stored safe plan after it cannot be written: the
/// run stops with a store error after `main` was opened (`hbs_cli.md` 6.1). Then come
/// `device.safe`, `device.close` and `shutdown`, as requests 4 to 6.
fn aborted(safe: &str) -> (String, Vec<String>) {
    let pass = script_lines(PASS);
    let request = |id: u32, to: u32| renumbered(&pass[line_of(&pass, "> ", id)], id, to);
    let reply = |id: u32, to: u32| renumbered(&pass[line_of(&pass, "< ", id)], id, to);
    let faults = script_lines(SIM_FAULTS);
    let unsupported = renumbered(&faults[line_of(&faults, "< ", 4)], 4, 1);
    let answered = format!("> {}", unsupported.strip_prefix("< ").unwrap());
    // The format line, the greeting and its reply, the open; the message; the open's reply;
    // the host's answer to the message; the safe plan and its reply.
    let mut script: Vec<String> = pass[..4].to_vec();
    script.push(format!("< {}\n", requests(PASS)[0]));
    script.push(pass[4].clone());
    script.push(answered);
    script.extend_from_slice(&pass[5..7]);
    script.extend([
        request(35, 4),
        safe.to_owned(),
        request(36, 5).replace("\"c21\"", "\"c2\""),
        reply(36, 5).replace("1100000000", "0"),
        request(37, 6),
        reply(37, 6),
        request(38, 7),
        reply(38, 7),
    ]);
    let sent = script
        .iter()
        .filter_map(|line| line.strip_prefix("> "))
        .map(|line| line.trim_end().to_owned())
        .collect();
    (script.concat(), sent)
}

/// Runs the script of [`aborted`] with `safe`: the record is locked when the host says the
/// peer's own message. The run stops with that store error, exit code 4: the record holds its
/// header and nothing more, nothing is on stdout, and after the safe plan the host sent
/// `device.safe`, `device.close` and `shutdown`, then nothing. Returns what the host said
/// between the message and the store error: the lines of the safing.
fn run_aborted(safe: &str) -> Vec<String> {
    let (script, sent) = aborted(safe);
    let mut err = LockOn {
        trigger: OWN_MESSAGE,
        out: out_folder(),
        said: Vec::new(),
        lock: None,
    };
    let ran = session(&script, &HostLimits::PRODUCT, &mut err);
    let LockOn { said, lock, .. } = err;
    assert!(lock.is_some(), "the record was not locked");
    drop(lock);
    let record = ran.folder.join("run.jsonl");
    let Err(CliError::Store(StoreError::Write { path, detail })) = &ran.result else {
        panic!("{:?}", ran.result);
    };
    assert_eq!(path, &record);
    assert_eq!(
        ran.result.as_ref().unwrap_err().exit_code(),
        ExitCode::Unconfirmed
    );
    assert!(ran.stdout.is_empty());
    assert!(events_after_header(&ran.folder).is_empty());
    // `device.safe` on the lane its method's class names (urgent): the bytes on the pipe are
    // the same on either lane, so the journal shows the request and its place.
    assert_eq!(ran.received, sent);
    let said = host_lines(&lines_of(&said));
    let [first, safing @ .., store, incomplete] = said.as_slice() else {
        panic!("{said:?}");
    };
    assert_eq!(*first, format!("{OWN_MESSAGE}{}", requests(PASS)[0]));
    assert_eq!(
        *store,
        format!("hbs: {}: 쓰지 못했다: {detail}", record.display())
    );
    assert_eq!(
        *incomplete,
        format!("hbs: 기록이 미완이다: {}", ran.folder.display())
    );
    safing.to_vec()
}

#[test]
fn a_record_that_fails_after_a_role_was_opened_safes_it_and_ends_the_session() {
    if supervised(
        "scenarios::peer::a_record_that_fails_after_a_role_was_opened_safes_it_and_ends_the_session",
    ) {
        return;
    }
    // The reply of `pass`: channel 1 commanded. Nothing is said of the safing.
    let pass = script_lines(PASS);
    let safing = run_aborted(&renumbered(&pass[line_of(&pass, "< ", 35)], 35, 4));
    assert!(safing.is_empty(), "{safing:?}");
}

#[test]
fn a_safing_reply_that_is_not_understood_is_said_with_the_channel_it_leaves_unknown() {
    if supervised(
        "scenarios::peer::a_safing_reply_that_is_not_understood_is_said_with_the_channel_it_leaves_unknown",
    ) {
        return;
    }
    // The empty result of `device.close` as the reply of `device.safe`.
    let pass = script_lines(PASS);
    let safing = run_aborted(&renumbered(&pass[line_of(&pass, "< ", 37)], 37, 4));
    assert_eq!(
        safing,
        [
            "hbs: 역할 main의 안전화 요청에 알아듣지 못한 답: {}",
            "hbs: 끝 상태 main 채널 1: 알 수 없음",
        ]
    );
}

#[test]
fn a_safing_reply_that_did_not_command_the_channel_is_said_with_it() {
    if supervised(
        "scenarios::peer::a_safing_reply_that_did_not_command_the_channel_is_said_with_it",
    ) {
        return;
    }
    // The reply of `a_peer_faults` to `device.safe`: done, channel 1 not commanded. Its id is
    // `rpc:17`: the re-issue sends one request more before it than the stage-1 session (the
    // engine releases the pair `on` left held, `hbs_engine.md` 16.10).
    let faults = script_lines(PEER_FAULTS);
    let safe = renumbered(&faults[line_of(&faults, "< ", 17)], 17, 4);
    let reply =
        hbs_rpc::Message::parse(safe.trim_end().strip_prefix("< ").unwrap().as_bytes()).unwrap();
    let raw = reply.field("result").unwrap().get().to_owned();
    let safing = run_aborted(&safe);
    assert_eq!(
        safing,
        [
            format!("hbs: 역할 main의 안전화 요청에 지령했다고 하지 않은 답: {raw}"),
            "hbs: 끝 상태 main 채널 1: 알 수 없음".to_owned(),
        ]
    );
}
