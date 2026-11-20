//! The replay peer of `hbs_testkit` in the place of `hbs-sim.exe` (OD-36, `hbs_cli.md` 16).
//!
//! - For each of the five real-simulator transcripts, the peer answers with that transcript's
//!   reply lines; what `hbs.exe` sent, as the peer's journal holds it, is the transcript's `> `
//!   lines after `mask_transcript_line`, and the simulator's arguments name the inputs by their
//!   digests in the input store. The run is that scenario's run (record, stdout, exit code).
//! - `peer_faults` and `sim_lost` give their reference records and exit code 2; `sim_lost`'s
//!   peer ends after the request of the window's first sample, so the record says the actual
//!   reason, `stdout_closed`.
//! - The stall test (TS-14): the peer of `sim_lost` holds instead of ending; with a short
//!   `sim_reply`, `run` records the port as lost for the actual reason, `deadline`, and sends
//!   nothing after.
//!
//! The slips these catch: a request byte (member order, an argument's spelling, the call serial,
//! a lane's message), a request sent twice or after the end, an argument of the simulator, a
//! reply the host maps to another result, and a reason of the lost port that did not happen.

use std::fs;
use std::path::Path;
use std::time::Duration;

use hbs_bench::fixtures::{
    digest_dut_board_a, digest_dut_board_a_foreign, digest_sim_board_a, digest_sim_board_a_foreign,
};
use hbs_catalog::fixtures::digest_supply_v1;
use hbs_cli::{HostLimits, Install, run};
use hbs_record::fixtures::{TEXT_RUN_SIM_LOST, events_sim_lost};
use hbs_record::{EventBody, ExitCode, FaultEvent, FaultKind, LineOutcome};
use hbs_schema::{Detail, Digest};
use hbs_testkit::peer::journal_path;
use hbs_wire::device::mask_transcript_line;
use hbs_wire::record::{decode_line, mask_header};

use super::real::{assert_scenario, run_scenario};
use super::scenario;
use crate::support::{
    Simulator, case_folder, install, lines_of, project, record_lines, request, result_lines,
    run_folder, supervised,
};

const PASS: &str = include_str!("../../../../fixtures/s1/transcripts/pass.transcript");
const FAIL_CURRENT: &str =
    include_str!("../../../../fixtures/s1/transcripts/fail_current.transcript");
const FAIL_TEARDOWN: &str =
    include_str!("../../../../fixtures/s1/transcripts/fail_teardown.transcript");
const FOREIGN_SETPOINT: &str =
    include_str!("../../../../fixtures/s1/transcripts/foreign_setpoint.transcript");
const NO_VERDICT: &str = include_str!("../../../../fixtures/s1/transcripts/no_verdict.transcript");
const PEER_FAULTS: &str =
    include_str!("../../../../fixtures/s1/transcripts/peer_faults.transcript");
const SIM_LOST: &str = include_str!("../../../../fixtures/s1/transcripts/sim_lost.transcript");

/// The `> ` lines of a transcript: what the host writes, in order.
fn requests(transcript: &str) -> Vec<&str> {
    transcript
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .collect()
}

/// The arguments `hbs.exe` gives the simulator for `dut` with model `sim` (`hbs_sim.md` 18):
/// the type, the profile, the model, each by its digest and its file in the input store.
fn simulator_arguments(out: &Path, dut: Digest, sim: Digest) -> Vec<String> {
    let stored = |digest: &Digest| {
        out.join("inputs")
            .join(digest.hex())
            .to_str()
            .unwrap()
            .to_owned()
    };
    [("type", digest_supply_v1()), ("dut", dut), ("sim", sim)]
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

/// The peer's journal: the arguments it was given, then every line it received, masked.
fn journal(install: &Path, arguments: usize) -> (Vec<String>, Vec<String>) {
    let text = fs::read_to_string(journal_path(&install.join("hbs-sim.exe"))).unwrap();
    let lines = lines_of(text.as_bytes());
    let (given, received) = lines.split_at(arguments);
    let given = given
        .iter()
        .map(|line| line.strip_prefix("# arg ").unwrap().to_owned())
        .collect();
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

#[test]
fn sim_lost() {
    if supervised("scenarios::peer::sim_lost") {
        return;
    }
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
        &Install::beside(&installed.join("hbs.exe")),
        &limits,
        "0.0.0",
        &mut stdout,
        &mut stderr,
    );
    assert_eq!(result, Ok(ExitCode::Errored));

    // The record is `sim_lost`'s, with the actual reason: the deadline, on the read that was
    // outstanding and on the fault.
    let deadline = || Detail {
        kind: "deadline".to_owned(),
        text: None,
    };
    let expected: Vec<EventBody> = events_sim_lost()
        .into_iter()
        .skip(1)
        .map(|event| match event.body {
            EventBody::Read(mut read) if read.outcome == LineOutcome::Unknown => {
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
        TEXT_RUN_SIM_LOST.lines().next().unwrap()
    );
    let written: Vec<EventBody> = lines[1..]
        .iter()
        .map(|line| decode_line(line).unwrap().value.body)
        .collect();
    assert_eq!(written, expected);

    let scenario = scenario("sim_lost");
    assert_eq!(lines_of(&stdout), result_lines(scenario.lines, &folder));
    assert!(
        lines_of(&stderr)
            .iter()
            .any(|line| line == "hbs: 시뮬레이터와의 연결을 잃었다: 3000 ms 안에 답이 없다"),
        "{}",
        String::from_utf8_lossy(&stderr)
    );
    // Nothing was sent after the request the peer held: no close, no shutdown, no second try.
    let expected_arguments = simulator_arguments(&out, digest_dut_board_a(), digest_sim_board_a());
    let (given, received) = journal(&installed, expected_arguments.len());
    assert_eq!(given, expected_arguments);
    assert_eq!(received, requests(SIM_LOST));
}

/// The lines of a transcript, each with its line end, from the format line on.
fn script_lines(transcript: &str) -> Vec<String> {
    transcript.lines().map(|line| format!("{line}\n")).collect()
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
}

/// Runs `pass.hbt` on `board_a` against the peer with `script`, in the worker's case folder.
fn run_pass_against(script: &str) -> Against {
    let case = case_folder();
    let installed = case.join("설치 폴더");
    install(&installed, Simulator::Peer(script));
    let project = project(&case.join("프로젝트 폴더"));
    let out = case.join("기록 폴더");
    let request = request(
        &project.join("tests").join("pass.hbt"),
        &project.join("duts").join("board_a.dut.toml"),
        &out,
    );
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let result = run(
        &request,
        &Install::beside(&installed.join("hbs.exe")),
        &HostLimits::PRODUCT,
        "0.0.0",
        &mut stdout,
        &mut stderr,
    );
    let folder = run_folder(&out);
    let lines = record_lines(&folder);
    // The header is the one of every run of `pass.hbt` on `board_a`.
    assert_eq!(
        mask_header(&lines[0]).unwrap(),
        super::scenario("pass").record.lines().next().unwrap()
    );
    let events = lines[1..]
        .iter()
        .map(|line| decode_line(line).unwrap().value.body)
        .collect();
    let arguments = simulator_arguments(&out, digest_dut_board_a(), digest_sim_board_a());
    let (given, received) = journal(&installed, arguments.len());
    assert_eq!(given, arguments);
    let mut shown = lines_of(&stdout);
    assert_eq!(shown.pop(), Some(format!("기록: {}", folder.display())));
    Against {
        result,
        events,
        shown,
        said: lines_of(&stderr),
        received,
    }
}

#[test]
fn a_greeting_with_another_registry_digest_is_handshake_failed_and_nothing_follows() {
    if supervised(
        "scenarios::peer::a_greeting_with_another_registry_digest_is_handshake_failed_and_nothing_follows",
    ) {
        return;
    }
    let cited = "a60433e3347ce4fee2059f929633e67f12cc5e14430a53bc8d89d44357e2901f";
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
    } = run_pass_against(&lines.concat());
    assert_eq!(result, Ok(ExitCode::Errored));
    assert_eq!(
        events,
        [
            EventBody::Fault(FaultEvent {
                kind: FaultKind::HandshakeFailed,
                detail: Some(Detail {
                    kind: "manifest".to_owned(),
                    text: Some(other.clone()),
                }),
                at: None,
                clock: None,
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
    } = run_pass_against(&lines.concat());
    assert_eq!(result, Ok(ExitCode::Errored));
    // The reply's `result` member as received: what a record keeps of a reply not understood.
    let message = hbs_rpc::Message::parse(opened.as_bytes()).unwrap();
    let raw = message.field("result").unwrap().get().to_owned();
    assert_eq!(
        events,
        [
            EventBody::Fault(FaultEvent {
                kind: FaultKind::OpenFailed,
                detail: Some(Detail {
                    kind: "not_understood".to_owned(),
                    text: Some(raw.clone()),
                }),
                at: None,
                clock: None,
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
