//! A simulator that stalls under the host's limit (`hbs_cli.md` 5, 6.5, 6.6, 8.5; TS-14), on the
//! whole of `hbs run` (`crate::run::run_paced`): `pass.hbt` on `board_a` of `fixtures/s1/project`
//! with the frozen product packs, against the replay peer of `hbs_testkit` with the scripts of
//! the stage-2 re-issues (`a_pass`, `a_sim_lost`, package S2-C3 row j3) cut to hold at one
//! request. What the host sent is the peer's journal.
//!
//! The pace ([`crate::session::Host::pace`]) gives the one answer the case is about a limit that
//! has passed (zero) and every answer before it the host's 30 s, which they do not reach; the
//! launch waits under the 30 s too. So no step waits on real time. These were process tests of
//! `scenarios::peer` that gave every step one short limit (2 s, 3 s): a loaded machine that
//! started the peer or answered a request before the stall past it recorded another fault
//! (packages LOAD-5, LOAD-6). The lines of a stall name the host's limit (30000 ms), not the
//! zero it was given.
//!
//! - A greeting that does not come: `launch_failed` with the reason `deadline`, its line, and
//!   no request after the greeting; with its fault that cannot be stored, the store error, the
//!   record left incomplete and still no request after the greeting.
//! - A request that ends the session (`device.close`) that gets no reply: the record of `pass`
//!   unchanged, the line of the request that ends the session, and no `shutdown` after it.
//! - A request of the run that gets no reply (the stall of `sim_lost`): the port lost for the
//!   actual reason, `deadline`, on the read that was outstanding and on the fault; the result
//!   lines of `sim_lost`; nothing sent after the held request.
//!
//! The slips these catch: a stall taken for another fault or recorded without its reason, its
//! line unsaid or in other words, a request sent or awaited after the one that went unanswered,
//! an argument of the simulator, and a record or result lines a stall changes where it should
//! not. The masked header of these runs is the one every run of `pass.hbt` against the peer
//! writes; `scenarios::peer` compares it.
#![cfg(test)]

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use hbs_bench::fixtures::{digest_dut_board_a, digest_sim_board_a};
use hbs_catalog::fixtures::TEXT_STD_SUPPLY;
use hbs_record::fixtures::events_sim_lost_cut;
use hbs_record::{ActionOutcome, EventBody, ExitCode, FaultEvent, FaultKind, LineOutcome};
use hbs_rpc::{Message, MessageKind};
use hbs_run_store::StoreError;
use hbs_schema::{Detail, Digest, UnitTable};
use hbs_testkit::peer::{journal_path, script_path};
use hbs_wire::device::{Method, mask_transcript_line};
use hbs_wire::record::decode_line;

use crate::error::CliError;
use crate::link::Link;
use crate::peer::{replay_peer, supervised};
use crate::{HostLimits, InputRef, Install, RunRequest};

pub(super) const PASS: &str = include_str!("../../../../fixtures/s2/transcripts/a_pass.transcript");
const SIM_LOST: &str = include_str!("../../../../fixtures/s2/transcripts/a_sim_lost.transcript");
/// The reference record of `pass` (`fixtures/s2/runs/a_pass.run.jsonl`).
const RUN_PASS: &str = include_str!("../../../../fixtures/s2/runs/a_pass.run.jsonl");

/// The version `run` is given: the `initialize` request carries it, and the journal's
/// comparison masks it.
const TOOL_VERSION: &str = "9.8.7-test";

/// The host's limits: no step reaches them. The pace gives the stall its limit.
const LIMITS: HostLimits = HostLimits {
    sim_reply: Duration::from_secs(30),
    reap: Duration::from_secs(30),
};

/// The `> ` lines of a transcript: what the host writes, in order.
pub(super) fn requests(transcript: &str) -> Vec<&str> {
    transcript
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .collect()
}

/// The lines of `bytes`, split at LF only (a CR stays in its line).
pub(super) fn lines_of(bytes: &[u8]) -> Vec<String> {
    let text = std::str::from_utf8(bytes).unwrap();
    let body = text.strip_suffix('\n').unwrap_or(text);
    if body.is_empty() {
        return Vec::new();
    }
    body.split('\n').map(str::to_owned).collect()
}

/// The lines of the error stream that are the session's (`hbs:`), without the diagnostics.
pub(super) fn host_lines(said: &[u8]) -> Vec<String> {
    lines_of(said)
        .into_iter()
        .filter(|line| line.starts_with("hbs: "))
        .collect()
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// The arguments `hbs.exe` gives the simulator for `board_a` (`hbs_sim.md` 18.1, `hbs_cli.md`
/// 20.8): the type file of the profile's one role (the stage-2 `supply` of the std pack; the
/// pack declares no unit, so there is no units input), the profile, the model, each by its
/// digest and its file in the input store of `out`.
fn simulator_arguments(out: &Path) -> Vec<String> {
    let stored = |digest: &Digest| {
        out.join("inputs")
            .join(digest.hex())
            .to_str()
            .unwrap()
            .to_owned()
    };
    let supply = hbs_files::digest(TEXT_STD_SUPPLY.as_bytes());
    [
        ("type", supply),
        ("dut", digest_dut_board_a()),
        ("sim", digest_sim_board_a()),
    ]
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

/// A run of `pass.hbt` on `board_a` against the peer, as `run_paced` left it.
pub(super) struct Ran {
    pub(super) result: Result<ExitCode, CliError>,
    /// The `out` of the run.
    out: PathBuf,
    pub(super) stdout: Vec<u8>,
    /// The requests the peer received, masked.
    pub(super) received: Vec<String>,
    /// Where the peer stands as `hbs-sim.exe`.
    sim: PathBuf,
    /// How many answers the host started to await.
    awaited: usize,
}

impl Ran {
    /// The one run folder in `out` (beside the shared `inputs`).
    fn folder(&self) -> PathBuf {
        let folders: Vec<PathBuf> = fs::read_dir(&self.out)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.file_name().is_some_and(|name| name != "inputs"))
            .collect();
        let [folder] = folders.as_slice() else {
            panic!("{folders:?}");
        };
        folder.clone()
    }

    /// The record's lines after its header, which is a header. A re-issued stage-1 record: its
    /// header declares no unit, so its table is the product table.
    pub(super) fn events(&self) -> Vec<EventBody> {
        let text = fs::read_to_string(self.folder().join("run.jsonl")).unwrap();
        let lines = lines_of(text.as_bytes());
        let decode = |line: &String| decode_line(line, &UnitTable::product()).unwrap().value.body;
        assert!(
            matches!(decode(&lines[0]), EventBody::Header(_)),
            "{}",
            lines[0]
        );
        lines[1..].iter().map(decode).collect()
    }

    /// The result lines: the profile line, `before`, then the folder line.
    pub(super) fn result_lines(&self, before: &[&str]) -> Vec<String> {
        std::iter::once("[시뮬레이션 실행] DUT 프로필: board_a".to_owned())
            .chain(before.iter().map(|line| (*line).to_owned()))
            .chain(std::iter::once(format!(
                "기록: {}",
                self.folder().display()
            )))
            .collect()
    }
}

/// [`run_against`] whose `stall`-th answer the host awaits gets a limit that has passed.
fn run_stalled(script: &str, stall: usize, err: &mut dyn Write) -> Ran {
    run_against(script, &LIMITS, err, &mut |awaited, link| {
        if awaited == stall {
            link.limit_replies(Duration::ZERO);
        }
    })
}

/// Runs `pass.hbt` on `board_a` against the peer with `script` under `limits` and the error
/// stream `err`, in the worker's case folder; `at` is given the number of each answer the host
/// starts to await, from 1, and the link. The simulator was given its arguments.
pub(super) fn run_against(
    script: &str,
    limits: &HostLimits,
    err: &mut dyn Write,
    at: &mut dyn FnMut(usize, &mut Link),
) -> Ran {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let case = std::env::current_dir().unwrap();
    let installed = case.join("설치 폴더");
    copy_tree(
        &hbs_files::fixtures::frozen_product_place(),
        &installed.join("packs"),
    );
    let sim = installed.join("hbs-sim.exe");
    fs::copy(replay_peer(), &sim).unwrap();
    fs::write(script_path(&sim), script).unwrap();
    let project = case.join("프로젝트 폴더");
    for part in ["tests", "duts"] {
        copy_tree(
            &root.join("fixtures/s1/project").join(part),
            &project.join(part),
        );
    }
    let out = case.join("기록 폴더");
    let request = RunRequest {
        tests: vec![InputRef {
            path: project.join("tests").join("pass.hbt"),
            expected: None,
        }],
        dut: InputRef {
            path: project.join("duts").join("board_a.dut.toml"),
            expected: None,
        },
        target: hbs_engine::RunTarget::Simulated,
        out: out.clone(),
        selection: hbs_plan::Selection::default(),
        images: Vec::new(),
        require: None,
        expected: None,
        suite: None,
    };
    let mut awaited = 0;
    let mut pace = |link: &mut Link| {
        awaited += 1;
        at(awaited, link);
    };
    let mut stdout = Vec::new();
    let result = crate::run::run_paced(
        &request,
        &Install::beside(&installed.join("hbs.exe")).with_user_packs(installed.join("사용자 자리")),
        limits,
        TOOL_VERSION,
        &mut stdout,
        err,
        &mut pace,
    );
    // The journal: the arguments the peer was given, then every line it received.
    let journal = fs::read_to_string(journal_path(&sim)).unwrap();
    let lines = lines_of(journal.as_bytes());
    let arguments = simulator_arguments(&out);
    let (given, received) = lines.split_at(arguments.len().min(lines.len()));
    let given: Vec<String> = given
        .iter()
        .map(|line| line.strip_prefix("# arg ").unwrap().to_owned())
        .collect();
    assert_eq!(given, arguments);
    let received = received
        .iter()
        .map(|line| mask_transcript_line(line).unwrap())
        .collect();
    Ran {
        result,
        out,
        stdout,
        received,
        sim,
        awaited,
    }
}

/// The lines of the reference record of `pass` after its header.
pub(super) fn pass_events() -> Vec<EventBody> {
    RUN_PASS
        .lines()
        .skip(1)
        .map(|line| decode_line(line, &UnitTable::product()).unwrap().value.body)
        .collect()
}

/// The reason of a stall: the host's limit passed.
fn deadline() -> Detail {
    Detail {
        kind: "deadline".to_owned(),
        text: None,
    }
}

#[test]
fn a_greeting_that_does_not_come_within_the_limit_is_launch_failed_and_nothing_follows() {
    if supervised(
        "session::stall_tests::a_greeting_that_does_not_come_within_the_limit_is_launch_failed_and_nothing_follows",
    ) {
        return;
    }
    // The peer holds from its start: it reads the greeting and answers nothing.
    let mut err = Vec::new();
    let ran = run_stalled("hbs-transcript 1\n! hold\n", 1, &mut err);
    assert_eq!(ran.result, Ok(ExitCode::Errored));
    assert_eq!(
        ran.events(),
        [
            EventBody::Fault(FaultEvent {
                kind: FaultKind::LaunchFailed,
                detail: Some(deadline()),
                at: None,
                clock: None,
            }),
            EventBody::Tail,
        ]
    );
    assert_eq!(lines_of(&ran.stdout), ran.result_lines(&[]));
    assert_eq!(
        host_lines(&err),
        [format!(
            "hbs: 시뮬레이터를 띄우지 못했다: {}: 30000 ms 안에 답이 없다",
            ran.sim.display()
        )]
    );
    // Nothing follows the greeting that went unanswered: no shutdown, nothing more awaited.
    assert_eq!(ran.received, requests(PASS)[..1]);
    assert_eq!(ran.awaited, 1);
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
            let folder = fs::read_dir(&self.out)
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .find(|path| path.file_name().is_some_and(|name| name != "inputs"))
                .unwrap();
            let record = fs::File::open(folder.join("run.jsonl")).unwrap();
            record.lock().unwrap();
            self.lock = Some(record);
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The fault of the greeting that did not come, said first, cannot be stored: the run stops with
/// that store error, its record incomplete, and nothing is sent after the greeting (`hbs_cli.md`
/// 6.6 3).
#[test]
fn a_greeting_that_does_not_come_and_whose_fault_cannot_be_stored_sends_nothing_after() {
    if supervised(
        "session::stall_tests::a_greeting_that_does_not_come_and_whose_fault_cannot_be_stored_sends_nothing_after",
    ) {
        return;
    }
    let trigger = "hbs: 시뮬레이터를 띄우지 못했다: ";
    let case = std::env::current_dir().unwrap();
    let mut err = LockOn {
        trigger,
        out: case.join("기록 폴더"),
        said: Vec::new(),
        lock: None,
    };
    let ran = run_stalled("hbs-transcript 1\n! hold\n", 1, &mut err);
    let LockOn { said, lock, .. } = err;
    drop(lock);
    let record = ran.folder().join("run.jsonl");
    let Err(CliError::Store(StoreError::Write { path, detail })) = &ran.result else {
        panic!("{:?}", ran.result);
    };
    assert_eq!(path, &record);
    assert_eq!(
        ran.result.as_ref().unwrap_err().exit_code(),
        ExitCode::Unconfirmed
    );
    assert!(ran.stdout.is_empty());
    let said = host_lines(&said);
    assert_eq!(said.len(), 3, "{said:?}");
    assert!(said[0].starts_with(trigger), "{said:?}");
    assert_eq!(
        said[1..],
        [
            format!(
                "hbs: {}: 쓰지 못했다: 엔진 원문: {detail}",
                record.display()
            ),
            format!("hbs: 기록이 미완이다: {}", ran.folder().display()),
        ]
    );
    // The record holds the header and nothing more: it is incomplete.
    assert!(ran.events().is_empty());
    assert_eq!(ran.received, requests(PASS)[..1]);
    assert_eq!(ran.awaited, 1);
}

/// `device.close` gets no reply: it is said as a request that ends the session, the record and
/// the result lines are those of `pass`, and no `shutdown` follows.
#[test]
fn a_request_that_ends_the_session_and_gets_no_reply_is_said_and_nothing_follows() {
    if supervised(
        "session::stall_tests::a_request_that_ends_the_session_and_gets_no_reply_is_said_and_nothing_follows",
    ) {
        return;
    }
    // The peer reads `device.close` and holds.
    let all = requests(PASS);
    let close = all
        .iter()
        .position(|line| {
            matches!(Message::parse(line.as_bytes()).unwrap().kind,
                MessageKind::Request { ref method, .. }
                    if method == Method::DeviceClose.as_str())
        })
        .unwrap();
    let held = PASS
        .lines()
        .position(|line| line.strip_prefix("> ") == Some(all[close]))
        .unwrap();
    let script = PASS.lines().take(held + 1).collect::<Vec<_>>().join("\n") + "\n! hold\n";
    let mut err = Vec::new();
    let ran = run_stalled(&script, close + 1, &mut err);
    assert_eq!(ran.result, Ok(ExitCode::Clean));
    assert_eq!(ran.events(), pass_events());
    assert_eq!(
        lines_of(&ran.stdout),
        ran.result_lines(&["[시뮬레이션 실행] 통과: Power on draws nominal current"])
    );
    assert_eq!(
        host_lines(&err),
        ["hbs: 끝내는 요청에 30000 ms 안에 답이 없다"]
    );
    // No `shutdown` after the request that went unanswered, and nothing more awaited.
    assert_eq!(ran.received, all[..=close]);
    assert_eq!(close + 1, all.len() - 1);
    assert_eq!(ran.awaited, close + 1);
}

/// The peer of `sim_lost` holds instead of ending: the read that was outstanding gets no reply,
/// so the port is lost for the actual reason, `deadline`. The record is `sim_lost`'s of record
/// version 3 (FX-PORT: with the lines the loss cut, `fixtures/s7/ports/sim_lost`) with that
/// reason on the outstanding read and on the fault. Nothing was sent after the request the peer
/// held: no close, no shutdown, no second try. The peer reads and journals everything until the
/// host closes its stdin, so this also shows that the host writes nothing while that request
/// waits for its answer (point 2 of `sim_lost`).
#[test]
fn a_simulator_that_does_not_answer_is_lost_at_the_deadline() {
    if supervised("session::stall_tests::a_simulator_that_does_not_answer_is_lost_at_the_deadline")
    {
        return;
    }
    assert_eq!(SIM_LOST.matches("! exit 1").count(), 1);
    let script = SIM_LOST.replace("! exit 1", "! hold");
    let held = requests(SIM_LOST).len();
    let mut err = Vec::new();
    let ran = run_stalled(&script, held, &mut err);
    assert_eq!(ran.result, Ok(ExitCode::Errored));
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
    assert_eq!(ran.events(), expected);
    assert_eq!(
        lines_of(&ran.stdout),
        ran.result_lines(&[
            "[시뮬레이션 실행] 오류: Power on draws nominal current",
            "[시뮬레이션 실행] 끝 상태 main 채널 1: 알 수 없음",
        ])
    );
    assert!(
        host_lines(&err)
            .iter()
            .any(|line| line == "hbs: 시뮬레이터와의 연결을 잃었다: 30000 ms 안에 답이 없다"),
        "{}",
        String::from_utf8_lossy(&err)
    );
    assert_eq!(ran.received, requests(SIM_LOST));
    assert_eq!(ran.awaited, held);
}
