//! The host that takes streams (`hbs_cli.md` 21, 11.3; 20.14, the S2-N16b row; annex C 3.6,
//! "wave package closes"): the stage-2 reference runs through `hbs.exe`, under the bounded
//! supervisor, in folders whose names hold Hangul and a space.
//!
//! - With the real `hbs-sim.exe`: `s1_boot` (the stage scenario), `s2_flash`, `s3_cycle` (and its
//!   attachment), `suite`, `pair` (`--tag pair`, two test files) and `demo_fan` give the record of
//!   their reference after `mask_header`, the exit code of its fold, the result lines of that fold
//!   and the folder line.
//! - With the replay peer of `hbs_testkit` in its place, answering from the reference transcript:
//!   the same record and exit code, and the peer's journal is the transcript's `> ` lines after
//!   `mask_transcript_line`, the credit lines included (B8: each message's credit after its
//!   exchange's reply, in the order of the messages, before the next request). `stream_faults`
//!   runs only so (`hbs_wire.md` 20.5): its `log` is one line of the error stream and the unknown
//!   subscription loses the port, the last request staying unanswered and nothing written after.
//! - `demo_fan_limit` is refused by the plan: its record and exit code, and no child is started.
//!
//! The modules below hold the example of design 14 run as its chapter writes it, the result
//! lines of a file scope that went wrong and a selection that chooses nothing (`example`), the
//! abort path with an outstanding exchange and a live subscription (`aborted`, 21.3 "중단 길"),
//! the messages the simulator sends on its own (`messages`, 21.3,
//! 21.5), the exchange a received message left outstanding when it lost the port and a record
//! that fails after it (`lost`, 21.9 item 13), the order of the safing of a stopped run against
//! the profile's `safe_order` (`safe_order`, 20.7), the messages that come while the engine
//! does not run (`unserved`, 21.9 item 5), and a message with an unknown member at message level
//! whose watermark the record keeps raw and the engine does not count (`watermark`, 21.3 item 5,
//! package S2-AN).
//!
//! The slips these catch: a stream message not handed to the engine, handed after its exchange's
//! answer, at another instant (now instead of the instant of the `sim.advance` it came under, or
//! the reverse), or twice; a credit not given back, given before the engine's lines are
//! appended, given back for a message of another subscription, given twice or in another order,
//! or on another lane's order with the next request; a subscription, barrier or capture not
//! made, its answer mapped to another outcome, or a capture's line not in its attachment; an
//! early stop of `sim.advance` taken as the port lost, or a later answer not taken; a raw item,
//! a foreign watermark or an unknown subscription taken as understood; a `log` written into the
//! record or not said; the opened ratings or groups left empty (the guard would answer
//! otherwise); a request written after the port was lost; and a refused plan that starts a
//! child.

mod aborted;
mod example;
mod lost;
mod messages;
mod safe_order;
mod unserved;
mod watermark;

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use hbs_files::fixtures::{demo_project, example_project};
use hbs_record::fixtures::{
    TEXT_RUN_DEMO_FAN, TEXT_RUN_PAIR, TEXT_RUN_S1_BOOT, TEXT_RUN_S2_FLASH, TEXT_RUN_S3_CYCLE,
    TEXT_RUN_STREAM_FAULTS_CUT, TEXT_RUN_SUITE, TEXT_TRACE_S3_CYCLE, exit_demo_fan,
    exit_demo_fan_limit, exit_pair, exit_s1_boot, exit_s2_flash, exit_s3_cycle, exit_stream_faults,
    exit_suite, result_demo_fan, result_demo_fan_limit, result_pair, result_s1_boot,
    result_s2_flash, result_s3_cycle, result_stream_faults_cut, result_suite,
};
use hbs_record::{ExitCode, RunResult};
use hbs_testkit::peer::journal_path;
use hbs_wire::device::mask_transcript_line;

use crate::scenarios::lines_of as fold_lines;
use crate::support::{
    Simulator, assert_record, case_folder, copy_tree, frozen_install as install, lines_of,
    result_lines, run_folder, run_hbs, supervised,
};

const S1_BOOT: &str = include_str!("../../../../fixtures/s2/transcripts/s1_boot.transcript");
const S2_FLASH: &str = include_str!("../../../../fixtures/s2/transcripts/s2_flash.transcript");
const S3_CYCLE: &str = include_str!("../../../../fixtures/s2/transcripts/s3_cycle.transcript");
const SUITE: &str = include_str!("../../../../fixtures/s2/transcripts/suite.transcript");
const PAIR: &str = include_str!("../../../../fixtures/s2/transcripts/pair.transcript");
const STREAM_FAULTS: &str =
    include_str!("../../../../fixtures/s2/transcripts/stream_faults.transcript");
const DEMO_FAN: &str = include_str!("../../../../fixtures/s2/demo/transcripts/demo_fan.transcript");

/// The project a reference run reads.
#[derive(Clone, Copy)]
pub enum Project {
    /// The example project of design 14 (`fixtures/s2/example/`).
    Example,
    /// The demo project of contract 30 (`fixtures/s2/demo/`).
    Demo,
}

/// One reference run of stage 2.
pub struct Reference {
    pub id: &'static str,
    pub project: Project,
    /// The test files, relative to the project's `tests` folder, in argument order.
    pub tests: &'static [&'static str],
    /// The profile, relative to the project's `duts` folder.
    pub dut: &'static str,
    /// The values of `--tag`, in order.
    pub tags: &'static [&'static str],
    pub record: &'static str,
    /// The reference transcript; `None` for a run that starts no child.
    pub transcript: Option<&'static str>,
    exit: fn() -> ExitCode,
    result: fn() -> RunResult,
}

pub const S1_BOOT_RUN: Reference = Reference {
    id: "s1_boot",
    project: Project::Example,
    tests: &["s1_boot.hbt"],
    dut: "ecu_a.dut.toml",
    tags: &[],
    record: TEXT_RUN_S1_BOOT,
    transcript: Some(S1_BOOT),
    exit: exit_s1_boot,
    result: result_s1_boot,
};

pub const S3_CYCLE_RUN: Reference = Reference {
    id: "s3_cycle",
    project: Project::Example,
    tests: &["s3_cycle.hbt"],
    dut: "ecu_a.dut.toml",
    tags: &[],
    record: TEXT_RUN_S3_CYCLE,
    transcript: Some(S3_CYCLE),
    exit: exit_s3_cycle,
    result: result_s3_cycle,
};

const S2_FLASH_RUN: Reference = Reference {
    id: "s2_flash",
    project: Project::Example,
    tests: &["s2_flash.hbt"],
    dut: "ecu_a.dut.toml",
    tags: &[],
    record: TEXT_RUN_S2_FLASH,
    transcript: Some(S2_FLASH),
    exit: exit_s2_flash,
    result: result_s2_flash,
};

const SUITE_RUN: Reference = Reference {
    id: "suite",
    project: Project::Example,
    tests: &["suite.hbt"],
    dut: "ecu_a.dut.toml",
    tags: &[],
    record: TEXT_RUN_SUITE,
    transcript: Some(SUITE),
    exit: exit_suite,
    result: result_suite,
};

const PAIR_RUN: Reference = Reference {
    id: "pair",
    project: Project::Example,
    tests: &["pair_a.hbt", "pair_b.hbt"],
    dut: "ecu_a.dut.toml",
    tags: &["pair"],
    record: TEXT_RUN_PAIR,
    transcript: Some(PAIR),
    exit: exit_pair,
    result: result_pair,
};

/// FX-PORT: the record of version 3 with the check the lost port cut in the seventh step,
/// `not_evaluated(port_lost)` (`fixtures/s7/ports/stream_faults`): the record a run writes since
/// the engine writes the lines a lost port cut. `headers` holds the header against the record of
/// version 1.
const STREAM_FAULTS_RUN: Reference = Reference {
    id: "stream_faults",
    project: Project::Example,
    tests: &["stream_faults.hbt"],
    dut: "ecu_a.dut.toml",
    tags: &[],
    record: TEXT_RUN_STREAM_FAULTS_CUT,
    transcript: Some(STREAM_FAULTS),
    exit: exit_stream_faults,
    result: result_stream_faults_cut,
};

const DEMO_FAN_RUN: Reference = Reference {
    id: "demo_fan",
    project: Project::Demo,
    tests: &["fan.hbt"],
    dut: "rig_a.dut.toml",
    tags: &[],
    record: TEXT_RUN_DEMO_FAN,
    transcript: Some(DEMO_FAN),
    exit: exit_demo_fan,
    result: result_demo_fan,
};

const DEMO_FAN_LIMIT_RUN: Reference = Reference {
    id: "demo_fan_limit",
    project: Project::Demo,
    tests: &["fan_limit.hbt"],
    dut: "rig_a.dut.toml",
    tags: &[],
    record: include_str!("../../../../fixtures/s3/runs/s3_demo_fan_limit.run.jsonl"),
    transcript: None,
    exit: exit_demo_fan_limit,
    result: result_demo_fan_limit,
};

/// One reference run as `hbs.exe` ran it.
pub struct Ran {
    pub code: Option<i64>,
    pub stdout: Vec<String>,
    pub stderr: Vec<String>,
    /// The install folder.
    pub install: PathBuf,
    /// The project copy.
    pub project: PathBuf,
    pub folder: PathBuf,
}

/// Copies the project of `project` into `folder`.
pub fn copy_project(project: Project, folder: &Path) {
    let from = match project {
        Project::Example => example_project(),
        Project::Demo => demo_project(),
    };
    copy_tree(&from, folder);
}

/// The arguments of `hbs run` for `reference` in the project copy `project`, the run folder in
/// `out`.
pub fn arguments(reference: &Reference, project: &Path, out: &Path) -> Vec<OsString> {
    let mut args = vec![OsString::from("run")];
    for test in reference.tests {
        args.push(project.join("tests").join(test).into_os_string());
    }
    args.push(OsString::from("--dut"));
    args.push(project.join("duts").join(reference.dut).into_os_string());
    args.push(OsString::from("--simulated"));
    args.push(OsString::from("--out"));
    args.push(out.as_os_str().to_os_string());
    for tag in reference.tags {
        args.push(OsString::from("--tag"));
        args.push(OsString::from(tag));
    }
    args
}

/// Runs `reference` in the worker's case folder with `simulator` as `hbs-sim.exe`; `edit`
/// changes the project copy first.
pub fn run_reference(reference: &Reference, simulator: Simulator<'_>, edit: &dyn Fn(&Path)) -> Ran {
    let case = case_folder();
    let folder = case.join("설치 폴더");
    let hbs = install(&folder, simulator);
    let project = case.join("프로젝트 폴더");
    copy_project(reference.project, &project);
    edit(&project);
    let out = case.join("기록 폴더");
    let ran = run_hbs(&hbs, &arguments(reference, &project, &out), &case);
    Ran {
        code: ran.exit_code,
        stdout: lines_of(&ran.stdout),
        stderr: lines_of(&ran.stderr),
        install: folder,
        project,
        folder: run_folder(&out),
    }
}

/// The `> ` lines of a transcript: what the host writes, requests and credits, in order.
pub fn sent(transcript: &str) -> Vec<String> {
    transcript
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .map(str::to_owned)
        .collect()
}

/// The lines the replay peer received, masked (after its `# arg ` lines).
pub fn journal(install: &Path) -> Vec<String> {
    let text = fs::read_to_string(journal_path(&install.join("hbs-sim.exe"))).unwrap();
    lines_of(text.as_bytes())
        .into_iter()
        .filter(|line| !line.starts_with("# arg "))
        .map(|line| mask_transcript_line(&line).unwrap())
        .collect()
}

/// The `hbs:` lines of a stage-2 run on the example or the demo project that ran as its
/// reference: the run's own (no line of a pack place: this PC's user place holds nothing, the
/// machine dependency `run_hbs` holds; stage 2 said the unread user place first).
fn host_lines(stderr: &[String]) -> Vec<&str> {
    stderr
        .iter()
        .filter(|line| line.starts_with("hbs: "))
        .map(String::as_str)
        .collect()
}

/// The profile name of a reference's profile file: the file name without `.dut.toml` (the
/// example's and the demo's profiles are named as their files).
fn profile(file: &str) -> &str {
    file.strip_suffix(".dut.toml")
        .unwrap_or_else(|| panic!("a profile file: {file}"))
}

/// Everything 20.14 asks of one reference run: the exit code of the reference's fold, the record
/// against the reference after `mask_header` (and the attachment of `s3_cycle` against its
/// reference), the result lines of the fold with the folder line last, and the `hbs:` lines
/// `said`.
fn assert_reference(reference: &Reference, ran: &Ran, said: &[String]) {
    let id = reference.id;
    assert_eq!(
        ran.code,
        Some((reference.exit)() as i64),
        "{id}: exit code\n{:?}",
        ran.stderr
    );
    assert_record(&ran.folder, reference.record, id);
    if id == "s3_cycle" {
        let attachment =
            fs::read_to_string(ran.folder.join("attachments").join("trace.jsonl")).unwrap();
        assert_eq!(attachment, TEXT_TRACE_S3_CYCLE, "{id}: the attachment");
        let folders: Vec<_> = fs::read_dir(ran.folder.join("attachments"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(folders.len(), 1, "{id}: one attachment");
    } else {
        assert!(
            !ran.folder.join("attachments").exists(),
            "{id}: no attachment"
        );
    }
    let lines = fold_lines(&(reference.result)());
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    assert_eq!(
        ran.stdout,
        result_lines(profile(reference.dut), &lines, &ran.folder),
        "{id}: stdout"
    );
    let expected: Vec<&str> = said.iter().map(String::as_str).collect();
    assert_eq!(host_lines(&ran.stderr), expected, "{id}: the hbs lines");
}

/// A reference run with the real simulator.
fn real(reference: &Reference) {
    let ran = run_reference(reference, Simulator::Real, &|_| {});
    assert_reference(reference, &ran, &[]);
}

/// A reference run with the replay peer answering from its transcript: the run is the
/// reference's, and the peer received the transcript's `> ` lines.
fn replayed(reference: &Reference, said: &[String]) {
    let Some(transcript) = reference.transcript else {
        panic!("{} has no transcript", reference.id);
    };
    let ran = run_reference(reference, Simulator::Peer(transcript), &|_| {});
    assert_reference(reference, &ran, said);
    assert_eq!(
        journal(&ran.install),
        sent(transcript),
        "{}: what the host wrote",
        reference.id
    );
}

#[test]
fn s1_boot_with_the_simulator() {
    if supervised("streams::s1_boot_with_the_simulator") {
        return;
    }
    real(&S1_BOOT_RUN);
}

#[test]
fn s1_boot_with_the_replay_peer() {
    if supervised("streams::s1_boot_with_the_replay_peer") {
        return;
    }
    replayed(&S1_BOOT_RUN, &[]);
}

#[test]
fn s2_flash_with_the_simulator() {
    if supervised("streams::s2_flash_with_the_simulator") {
        return;
    }
    real(&S2_FLASH_RUN);
}

#[test]
fn s2_flash_with_the_replay_peer() {
    if supervised("streams::s2_flash_with_the_replay_peer") {
        return;
    }
    replayed(&S2_FLASH_RUN, &[]);
}

#[test]
fn s3_cycle_with_the_simulator() {
    if supervised("streams::s3_cycle_with_the_simulator") {
        return;
    }
    real(&S3_CYCLE_RUN);
}

#[test]
fn s3_cycle_with_the_replay_peer() {
    if supervised("streams::s3_cycle_with_the_replay_peer") {
        return;
    }
    replayed(&S3_CYCLE_RUN, &[]);
}

#[test]
fn suite_with_the_simulator() {
    if supervised("streams::suite_with_the_simulator") {
        return;
    }
    real(&SUITE_RUN);
}

#[test]
fn suite_with_the_replay_peer() {
    if supervised("streams::suite_with_the_replay_peer") {
        return;
    }
    replayed(&SUITE_RUN, &[]);
}

#[test]
fn pair_with_the_simulator() {
    if supervised("streams::pair_with_the_simulator") {
        return;
    }
    real(&PAIR_RUN);
}

#[test]
fn pair_with_the_replay_peer() {
    if supervised("streams::pair_with_the_replay_peer") {
        return;
    }
    replayed(&PAIR_RUN, &[]);
}

#[test]
fn demo_fan_with_the_simulator() {
    if supervised("streams::demo_fan_with_the_simulator") {
        return;
    }
    real(&DEMO_FAN_RUN);
}

#[test]
fn demo_fan_with_the_replay_peer() {
    if supervised("streams::demo_fan_with_the_replay_peer") {
        return;
    }
    replayed(&DEMO_FAN_RUN, &[]);
}

#[test]
fn stream_faults_with_the_replay_peer() {
    if supervised("streams::stream_faults_with_the_replay_peer") {
        return;
    }
    // The `log` of the second step (21.5), then the unknown subscription of the seventh, the
    // port lost for it (21.6: `모르는 구독의 메시지: u3`).
    replayed(
        &STREAM_FAULTS_RUN,
        &[
            "hbs: 시뮬레이터 log warn: u1: 1 message dropped".to_owned(),
            "hbs: 시뮬레이터와의 연결을 잃었다: 모르는 구독의 메시지: u3".to_owned(),
        ],
    );
}

#[test]
fn a_message_under_an_advance_without_an_instant_of_the_run_clock_loses_the_port() {
    if supervised(
        "streams::a_message_under_an_advance_without_an_instant_of_the_run_clock_loses_the_port",
    ) {
        return;
    }
    // `s1_boot` with its banner (under the `sim.advance` to 300 ms) on the adapter's clock, item
    // and watermark: a simulator that broke V1 and V2 (S2-C decisions 40 item 4).
    lost_under_the_advance(&|banner| {
        assert_eq!(banner.matches("\"virtual\"").count(), 2, "{banner}");
        banner.replace("\"virtual\"", "\"adapter\"")
    });
}

#[test]
fn a_message_under_an_advance_at_an_instant_past_the_advance_loses_the_port() {
    if supervised(
        "streams::a_message_under_an_advance_at_an_instant_past_the_advance_loses_the_port",
    ) {
        return;
    }
    // `s1_boot` with its banner (under the `sim.advance` to 300 ms) at 350 ms, item and
    // watermark on the run clock: a simulator that broke V1 and V2 the other way (S2-C decisions
    // 51, C8 and F3; `hbs_cli.md` 21.9 item 4). The slip this catches: the instant handed to the
    // engine, the engine clock past the advance and the item's `event` line recorded, before the
    // answer `x = 300 ms < now` lost the port.
    // The member names are `hbs_wire`'s (design 11 rule 5): the three values of 300 ms (the
    // item's two bounds and the watermark) change, nothing else.
    lost_under_the_advance(&|banner| {
        let at = "300000000";
        assert_eq!(banner.matches(at).count(), 3, "{banner}");
        banner.replace(at, "350000000")
    });
}

#[test]
fn a_message_under_an_advance_at_an_instant_before_now_loses_the_port() {
    if supervised("streams::a_message_under_an_advance_at_an_instant_before_now_loses_the_port") {
        return;
    }
    // `s1_boot` with its banner (under the `sim.advance` from 200 ms to 300 ms) at 150 ms, item
    // and watermark on the run clock: an instant before the host's now (`hbs_cli.md` 21.9 item
    // 4, the earlier half; S2-C decisions 51, F8 (a)). The slip this catches: the instant
    // handed to the engine, which takes no time before its now and refuses the input, so that
    // the run ends with the words of an internal fault and exit code 4 instead of the lost port.
    lost_under_the_advance(&|banner| {
        let at = "300000000";
        assert_eq!(banner.matches(at).count(), 3, "{banner}");
        banner.replace(at, "150000000")
    });
}

/// `s1_boot` against the replay peer with its banner changed by `change` into a message whose
/// instant is no instant of the run clock within the `sim.advance` it comes under. The port is
/// lost with the message's params as the text, at the instant before the advance; nothing of
/// the message is recorded or credited, and nothing is written after the advance.
fn lost_under_the_advance(change: &dyn Fn(&str) -> String) {
    let banner = S1_BOOT
        .lines()
        .find(|line| line.starts_with("< ") && line.contains("BOOT OK"))
        .unwrap();
    let foreign = change(banner);
    let script = S1_BOOT.replacen(banner, &foreign, 1);
    let ran = run_reference(&S1_BOOT_RUN, Simulator::Peer(&script), &|_| {});
    assert_eq!(ran.code, Some(ExitCode::Errored as i64), "{:?}", ran.stderr);
    let params = hbs_rpc::Message::parse(foreign.strip_prefix("< ").unwrap().as_bytes())
        .unwrap()
        .field("params")
        .unwrap()
        .get()
        .to_owned();
    // The record is the reference's up to the line before the banner's `event` line (the first
    // that holds the banner), then the fault.
    let written = crate::support::record_lines(&ran.folder);
    let reference: Vec<&str> = S1_BOOT_RUN.record.lines().collect();
    let before = reference
        .iter()
        .position(|line| line.contains("BOOT OK"))
        .unwrap();
    assert_eq!(written[1..before], reference[1..before]);
    let events = hbs_run_store::read_run(&ran.folder).unwrap().events;
    let hbs_record::EventBody::Fault(fault) = &events[before].body else {
        panic!("{:?}", events[before]);
    };
    assert_eq!(fault.kind, hbs_record::FaultKind::PortLost);
    assert_eq!(
        fault.detail,
        Some(hbs_schema::Detail {
            kind: "not_understood".to_owned(),
            text: Some(params.clone()),
        })
    );
    assert_eq!(fault.at, Some(hbs_schema::Nanos(200_000_000)));
    let request = sent(S1_BOOT)
        .iter()
        .position(|line| line.contains("\"rpc:19\""))
        .unwrap();
    assert_eq!(journal(&ran.install), sent(S1_BOOT)[..=request]);
    assert!(
        host_lines(&ran.stderr).contains(
            &format!("hbs: 시뮬레이터와의 연결을 잃었다: 알아듣지 못한 답: {params}").as_str()
        ),
        "{:?}",
        ran.stderr
    );
}

#[test]
fn demo_fan_limit_is_refused_and_starts_no_child() {
    if supervised("streams::demo_fan_limit_is_refused_and_starts_no_child") {
        return;
    }
    // A replay peer with a script of no request: launched, it would journal its arguments.
    let ran = run_reference(
        &DEMO_FAN_LIMIT_RUN,
        Simulator::Peer("hbs-transcript 1 bundle B\n"),
        &|_| {},
    );
    let id = DEMO_FAN_LIMIT_RUN.id;
    assert_eq!(
        ran.code,
        Some(exit_demo_fan_limit() as i64),
        "{id}: exit code"
    );
    assert_record(&ran.folder, DEMO_FAN_LIMIT_RUN.record, id);
    assert!(
        !journal_path(&ran.install.join("hbs-sim.exe")).exists(),
        "{id}: a child was started"
    );
    // No test line: the plan was refused (`hbs_cli.md` 7.1); the folder line.
    assert_eq!(
        ran.stdout,
        result_lines("rig_a", &[], &ran.folder),
        "{id}: stdout"
    );
    assert!(
        host_lines(&ran.stderr)
            .iter()
            .any(|line| line.starts_with("hbs: 정적 검사가 계획을 거부했다(진단 ")),
        "{id}: {:?}",
        ran.stderr
    );
}
