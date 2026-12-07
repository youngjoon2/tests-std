//! How the end of the simulator decides the end of a run (`hbs_cli.md` 5, 6.6 4, 8.5; package
//! SIM-REAP), on the whole of `hbs run` as `stall_tests` runs it: `pass.hbt` on `board_a`
//! against the replay peer with the script of `pass`. A member of the simulator's job whose end
//! the test holds (`hbs_testkit::hold_member`) stands for what Windows ends late, a console host.
//!
//! The host's `reap` is zero, so the wait for the end looks once: the simulator either exited
//! before it, which the pace waits for, or never exits. No step depends on real time.
#![cfg(test)]

use std::time::Duration;

use hbs_record::{EventBody, ExitCode, FaultEvent, FaultKind};
use hbs_rpc::{Error, ErrorKind, Exit, ProcessStamp, Reaped, RecordedLife};
use hbs_run_store::{create_run, read_run};
use hbs_schema::{Detail, Source};
use hbs_testkit::HeldMember;

use super::stall_tests::{PASS, Ran, host_lines, lines_of, pass_events, requests, run_against};
use super::{Ended, Host};
use crate::HostLimits;
use crate::peer::supervised;

/// A reply limit no step reaches.
const LONG: Duration = Duration::from_secs(60);

const PASSED: &str = "[시뮬레이션 실행] 통과: Power on draws nominal current";

/// A run of `pass` whose peer ends as `end` says after its last reply, with a held member in its
/// job: the run, the error stream's lines of the host, the simulator and the member. With
/// `exits` the simulator process is seen to exit before the host waits for its end.
fn run_ending(end: &str, exits: bool) -> (Ran, Vec<String>, ProcessStamp, HeldMember) {
    let last = requests(PASS).len();
    let limits = HostLimits {
        sim_reply: LONG,
        reap: Duration::ZERO,
    };
    let mut held = None;
    let mut err = Vec::new();
    let ran = run_against(
        &format!("{PASS}{end}\n"),
        &limits,
        &mut err,
        &mut |awaited, link| {
            if awaited == 1 {
                let stamp = link.stamp().unwrap();
                held = Some((stamp, hbs_testkit::hold_member(stamp.pid)));
            }
            // The last request is `shutdown`: the peer answers it and ends.
            if awaited == last && exits {
                assert!(link.exited(LONG), "the simulator did not exit");
            }
        },
    );
    let (stamp, member) = held.unwrap();
    assert_eq!(ran.received, requests(PASS));
    (ran, host_lines(&err), stamp, member)
}

fn life(stamp: ProcessStamp) -> RecordedLife {
    let mut life = Box::pin(hbs_rpc::recorded_life(stamp));
    hbs_rpc::wait_until(&mut life, LONG).unwrap().unwrap()
}

/// The simulator exited and its job still holds another process when the limit passes: the
/// record is `pass`'s, without `sim_not_exited`, the exit code is 0 and the result lines are
/// those of `pass`. What was not confirmed is said on the error stream. The slips: the exited
/// simulator recorded as not exited (exit code 2), and the unconfirmed rest said by nothing.
#[test]
fn a_simulator_that_exited_before_its_job_is_empty_is_no_fault() {
    if supervised(
        "session::reap_tests::a_simulator_that_exited_before_its_job_is_empty_is_no_fault",
    ) {
        return;
    }
    let (ran, said, stamp, member) = run_ending("! exit 0", true);
    assert_eq!(life(stamp), RecordedLife::Gone);
    assert_eq!(ran.result, Ok(ExitCode::Clean));
    assert_eq!(ran.events(), pass_events());
    assert_eq!(lines_of(&ran.stdout), ran.result_lines(&[PASSED]));
    assert_eq!(
        said,
        ["hbs: 시뮬레이터는 끝났다. 남은 프로세스와 출력의 끝을 0 ms 안에 확인하지 못했다"]
    );
    member.release();
}

/// A simulator that does not exit, its job holding another process too: `sim_not_exited` before
/// the tail, exit code 2, its line, and the simulator is left running. The slips: a simulator
/// that runs taken for one that exited, and one that is killed.
#[test]
fn a_simulator_that_does_not_exit_is_still_sim_not_exited_and_runs_on() {
    if supervised(
        "session::reap_tests::a_simulator_that_does_not_exit_is_still_sim_not_exited_and_runs_on",
    ) {
        return;
    }
    let (ran, said, stamp, member) = run_ending("! linger", false);
    assert_eq!(life(stamp), RecordedLife::Alive);
    assert_eq!(ran.result, Ok(ExitCode::Errored));
    let mut expected = pass_events();
    let tail = expected.len() - 1;
    assert_eq!(expected[tail], EventBody::Tail);
    expected.insert(
        tail,
        EventBody::Fault(FaultEvent {
            kind: FaultKind::SimNotExited,
            detail: None,
            at: None,
            clock: None,
        }),
    );
    assert_eq!(ran.events(), expected);
    assert_eq!(
        said,
        ["hbs: 시뮬레이터가 0 ms 안에 끝나지 않았다. 끝내지 않는다"]
    );
    member.release();
}

/// A wait that failed: after the simulator's exit was seen it is said and is no fault; without
/// that exit it is `sim_not_exited` with the error. The slips: the two taken for each other.
#[test]
fn a_failed_wait_is_a_fault_only_when_the_simulator_was_not_seen_to_exit() {
    crate::presentation::korean_transcript();
    let error = Error {
        kind: ErrorKind::Worker,
        operation: "join IO".to_owned(),
        detail: "EXAMPLE".to_owned(),
        path: None,
        excerpt: Vec::new(),
    };
    let case = hbs_testkit::scratch_dir("cli-reap-failed");
    for (run, reaped, line, expected) in [
        (
            "00000001",
            Reaped::Unsettled {
                exit: Exit { code: Some(0) },
                failure: Some(error.clone()),
            },
            "hbs: 시뮬레이터는 끝났다. 남은 프로세스와 출력의 끝을 확인하지 못했다: join IO: Worker: EXAMPLE\n",
            vec![],
        ),
        (
            "00000002",
            Reaped::Failed(error),
            "hbs: 시뮬레이터가 끝났는지 알 수 없다: join IO: Worker: EXAMPLE\n",
            vec![EventBody::Fault(FaultEvent {
                kind: FaultKind::SimNotExited,
                detail: Some(Detail {
                    kind: "reap".to_owned(),
                    text: Some("join IO: Worker: EXAMPLE".to_owned()),
                }),
                at: None,
                clock: None,
            })],
        ),
    ] {
        let store = create_run(&case, "20261120T010203Z", run, Source::Simulated).unwrap();
        let folder = store.folder().to_path_buf();
        let mut err = Vec::new();
        let mut host = Host {
            bridge: None,
            power: crate::console::Power::default(),
            pace: &mut super::unpaced,
            store,
            err: &mut err,
            limits: HostLimits::PRODUCT,
        };
        let ended = Ended {
            reaped,
            unsaid: 0,
            unserved: Default::default(),
            unanswered: 0,
            stderr: Vec::new(),
        };
        assert_eq!(host.settle(ended, true), Ok(()));
        drop(host);
        assert_eq!(String::from_utf8(err).unwrap(), line);
        let written: Vec<EventBody> = read_run(&folder)
            .unwrap()
            .events
            .into_iter()
            .map(|event| event.body)
            .collect();
        assert_eq!(written, expected);
    }
    std::fs::remove_dir_all(case).unwrap();
}
