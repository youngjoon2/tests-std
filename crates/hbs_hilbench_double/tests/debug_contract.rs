//! Proposal-inclusive double contract tests: HC-231..235, not real hilbench.
#![allow(clippy::expect_used)]
#[path = "support/bounded.rs"]
mod bounded;
#[path = "support/directory.rs"]
mod directory;
use bounded::block_on;
use futures::{Future, Stream, StreamExt, future::poll_fn};
use hbs_hilbench::*;
use serde_json::Value;
use std::{fs, path::PathBuf, task::Poll};

struct Double {
    root: PathBuf,
    exe: PathBuf,
}
impl Double {
    fn new(scenario: &str) -> Self {
        let root = directory::new("debug contract");
        let exe = root.join(format!("hbs_hilbench_double-{scenario}.exe"));
        fs::copy(env!("CARGO_BIN_EXE_hbs_hilbench_double"), &exe).expect("double copy");
        Self { root, exe }
    }
    fn caps(&self) -> Capabilities {
        let Reply::Capabilities(c) = block_on(
            Request::new(
                Some(self.exe.clone()),
                self.root.clone(),
                Query::Capabilities,
            )
            .expect("request")
            .execute(),
        )
        .expect("CLI capability") else {
            panic!()
        };
        c
    }
    fn session(&self) -> SessionRequest {
        SessionRequest::new(Some(self.exe.clone()), self.root.clone()).expect("session request")
    }
    fn input(&self) -> MockRun {
        MockRun {
            script: self.root.join("Fake.csv"),
            bench_config: None,
            elf_path: None,
            report: None,
        }
    }
}
impl Drop for Double {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            fs::remove_dir_all(&self.root).expect("own directory cleanup");
        }
    }
}
async fn drive<S: Stream + Unpin, F: Future>(events: &mut S, future: F) -> F::Output {
    futures::pin_mut!(future);
    poll_fn(|cx| {
        loop {
            if let Poll::Ready(value) = future.as_mut().poll(cx) {
                return Poll::Ready(value);
            }
            match events.poll_next_unpin(cx) {
                Poll::Ready(Some(_)) => {}
                _ => return Poll::Pending,
            }
        }
    })
    .await
}
macro_rules! open {
    ($scenario:expr,$d:ident,$caps:ident,$s:ident,$ev:ident) => {
        let $d = Double::new($scenario);
        let $caps = $d.caps();
        let (mut $s, mut $ev) = block_on($d.session().connect()).expect("connect");
        block_on(drive(&mut $ev, $s.prepare())).expect("prepare");
    };
}
fn bp(tc: u64, sequence: u64) -> DebugBreakpoint {
    DebugBreakpoint {
        tc: DebugNumber::new(tc),
        sequence: DebugNumber::new(sequence),
    }
}
fn options(pause: bool) -> DebugOptions {
    DebugOptions {
        pause_on_entry: pause,
        breakpoints: vec![bp(2, 1), bp(9, 9)],
    }
}
fn id() -> JobId {
    JobId::from_saved("placeholder-job-id".into())
}
fn accepted(response: JobResponse<DebugRecord, DebugControlOutcome>) -> DebugAccepted {
    assert!(response.contracts.iter().any(|c| c.id == "HC-233"));
    let DebugControlOutcome::Accepted(v) = response.outcome else {
        panic!("{:?}", response.outcome)
    };
    *v
}
fn snapshot(response: JobResponse<JobRecord, GetJobOutcome>) -> JobSnapshot {
    assert_eq!(response.contracts, response.outcome.contracts());
    let GetJobOutcome::Snapshot(v) = response.outcome else {
        panic!("{:?}", response.outcome)
    };
    assert_eq!(
        response.contracts.iter().any(|c| c.id == "HC-234"),
        v.debug.is_some()
    );
    v
}
fn paused(job: &JobSnapshot, seq: &str, tc: &str, sequence: &str, reason: DebugReason) {
    let d = job.debug.as_ref().expect("debug");
    assert_eq!(job.status.state, JobState::Running);
    assert_eq!(d.state, Some(DebugState::Paused));
    assert_eq!(d.pause_seq.as_str(), seq);
    assert_eq!(d.reason, Some(reason));
    assert_eq!(
        d.next_slot,
        Some(DebugSlot {
            tc: tc.into(),
            sequence: sequence.into()
        })
    );
    assert_eq!(
        d.paused_ms.as_ref().expect("fixed elapsed").as_str(),
        "4200"
    );
}

#[test]
fn proposal_controls_follow_entry_slot_breakpoint_pause_replace_and_finish() {
    if bounded::supervise() {
        return;
    }
    open!("job-debug", d, caps, s, ev);
    assert!(s.debug_availability(&caps).result.is_ok());
    let response = block_on(drive(
        &mut ev,
        s.start_debug_mock(&caps, d.input(), options(true))
            .expect("debug start"),
    ));
    let args: Value = serde_json::from_str(response.request.call.arguments.as_str()).expect("args");
    assert_eq!(
        args["debug"],
        serde_json::json!({"pause_on_entry":true,"breakpoints":[{"tc":2,"sequence":1},{"tc":9,"sequence":9}]})
    );
    assert_eq!(args["mode"], "mock");
    assert!(matches!(response.outcome, StartOutcome::Started(_)));
    let job = snapshot(block_on(drive(&mut ev, s.get_job(id()).expect("get"))));
    paused(&job, "1", "1", "1", DebugReason::Entry);
    let response = accepted(block_on(drive(
        &mut ev,
        s.debug_control(
            &caps,
            id(),
            DebugControl::Step {
                pause_seq: DebugNumber::new(1),
                unit: DebugStep::Slot,
            },
        )
        .expect("step"),
    )));
    assert_eq!(response.debug.state, Some(DebugState::Running));
    assert_eq!(response.debug.pending_stop, Some(DebugStop::Slot));
    paused(
        &snapshot(block_on(drive(&mut ev, s.get_job(id()).expect("get")))),
        "2",
        "1",
        "2",
        DebugReason::Step,
    );
    accepted(block_on(drive(
        &mut ev,
        s.debug_control(
            &caps,
            id(),
            DebugControl::Continue {
                pause_seq: DebugNumber::new(2),
            },
        )
        .expect("continue"),
    )));
    paused(
        &snapshot(block_on(drive(&mut ev, s.get_job(id()).expect("get")))),
        "3",
        "2",
        "1",
        DebugReason::Breakpoint,
    );
    accepted(block_on(drive(
        &mut ev,
        s.debug_control(
            &caps,
            id(),
            DebugControl::Continue {
                pause_seq: DebugNumber::new(3),
            },
        )
        .expect("continue"),
    )));
    let response = accepted(block_on(drive(
        &mut ev,
        s.debug_control(&caps, id(), DebugControl::Pause)
            .expect("pause"),
    )));
    assert_eq!(response.debug.pending_stop, Some(DebugStop::Slot));
    let response = accepted(block_on(drive(
        &mut ev,
        s.debug_control(
            &caps,
            id(),
            DebugControl::SetBreakpoints(vec![bp(3, 1), bp(9, 9)]),
        )
        .expect("replace"),
    )));
    assert_eq!(
        response
            .debug
            .breakpoints
            .expect("verified")
            .iter()
            .map(|b| b.verified)
            .collect::<Vec<_>>(),
        [true, false]
    );
    paused(
        &snapshot(block_on(drive(&mut ev, s.get_job(id()).expect("get")))),
        "4",
        "2",
        "2",
        DebugReason::PauseRequest,
    );
    accepted(block_on(drive(
        &mut ev,
        s.debug_control(
            &caps,
            id(),
            DebugControl::Continue {
                pause_seq: DebugNumber::new(4),
            },
        )
        .expect("continue"),
    )));
    paused(
        &snapshot(block_on(drive(&mut ev, s.get_job(id()).expect("get")))),
        "5",
        "3",
        "1",
        DebugReason::Breakpoint,
    );
    accepted(block_on(drive(
        &mut ev,
        s.debug_control(
            &caps,
            id(),
            DebugControl::Continue {
                pause_seq: DebugNumber::new(5),
            },
        )
        .expect("continue"),
    )));
    let end = snapshot(block_on(drive(&mut ev, s.get_job(id()).expect("get"))));
    assert_eq!(end.status.state, JobState::Passed);
    assert_eq!(end.debug.as_ref().expect("debug").state, None);
    assert_eq!(
        serde_json::from_str::<Value>(end.data.as_str()).expect("data")["placeholder-control-count"],
        7
    );
    // P1: five pauses, five resumes and four observations per fake slot.
    let mut after = 0;
    let mut all = Vec::new();
    loop {
        let request = DebugEventsRequest {
            after_seq: DebugNumber::new(after),
            limit: Some(DebugNumber::new(3)),
            wait_ms: Some(DebugNumber::new(0)),
        };
        let response = block_on(drive(
            &mut ev,
            s.debug_events(&caps, id(), request.clone())
                .expect("events"),
        ));
        let DebugEventsOutcome::Events(page) = response.outcome else {
            panic!()
        };
        let DebugEventsOutcome::Events(repeated) = block_on(drive(
            &mut ev,
            s.debug_events(&caps, id(), request).expect("repeat read"),
        ))
        .outcome
        else {
            panic!()
        };
        assert_eq!(page, repeated);
        for event in &page.events {
            after += 1;
            assert_eq!(event.seq.as_str(), after.to_string());
        }
        assert_eq!(page.last_seq.as_str(), after.to_string());
        all.extend(page.events);
        if !page.more {
            break;
        }
        assert!(after < 31, "bounded fake log");
    }
    assert_eq!(after, 30);
    assert!(all.iter().any(|e| {
        e.kind == DebugEventKind::CommandStarted
            && e.source_line
                .as_ref()
                .is_some_and(|r| r.as_str() == r#"{"placeholder-row":"opaque"}"#)
    }));
    assert_eq!(
        block_on(drive(&mut ev, s.close())).expect("close").code,
        Some(0)
    );
    drop(s);
}

#[test]
fn tc_step_cancel_and_false_entry_option_use_the_same_session() {
    if bounded::supervise() {
        return;
    }
    for entry in [true, false] {
        open!("job-debug", d, caps, s, ev);
        let start = block_on(drive(
            &mut ev,
            s.start_debug_mock(&caps, d.input(), options(entry))
                .expect("start"),
        ));
        let StartOutcome::Started(start) = start.outcome else {
            panic!()
        };
        assert_eq!(
            start
                .debug()
                .expect("valid")
                .expect("debug")
                .pause_seq
                .as_str(),
            if entry { "1" } else { "0" }
        );
        if entry {
            accepted(block_on(drive(
                &mut ev,
                s.debug_control(
                    &caps,
                    id(),
                    DebugControl::Step {
                        pause_seq: DebugNumber::new(1),
                        unit: DebugStep::Tc,
                    },
                )
                .expect("tc step"),
            )));
            let running = snapshot(block_on(drive(&mut ev, s.get_job(id()).expect("get"))));
            assert_eq!(
                running.debug.expect("debug").pending_stop,
                Some(DebugStop::Tc)
            );
            paused(
                &snapshot(block_on(drive(&mut ev, s.get_job(id()).expect("get")))),
                "2",
                "2",
                "1",
                DebugReason::Step,
            );
        }
        assert!(matches!(
            block_on(drive(&mut ev, s.cancel_job(id()).expect("cancel"))).outcome,
            CancelOutcome::Accepted { .. }
        ));
        assert_eq!(
            snapshot(block_on(drive(&mut ev, s.get_job(id()).expect("get"))))
                .status
                .state,
            JobState::Cancelled
        );
        block_on(drive(&mut ev, s.close())).expect("close");
        drop(s);
    }
}

#[test]
fn capability_and_missing_tool_disable_only_debug_and_ordinary_start_has_no_debug() {
    if bounded::supervise() {
        return;
    }
    for scenario in ["normal", "job-debug-missing-tool", "job-debug"] {
        open!(scenario, d, caps, s, ev);
        let a = s.debug_availability(&caps);
        match scenario {
            "normal" => assert!(matches!(
                a.result,
                Err(DebugUnavailableReason::CapabilityAbsent)
            )),
            "job-debug-missing-tool" => assert!(matches!(
                a.result,
                Err(DebugUnavailableReason::Tool {
                    feature: DebugFeature::Step,
                    ..
                })
            )),
            _ => assert!(a.result.is_ok()),
        }
        if scenario != "job-debug" {
            assert!(s.start_debug_mock(&caps, d.input(), options(true)).is_err());
        }
        let ordinary = block_on(drive(
            &mut ev,
            s.start_mock(d.input()).expect("ordinary start"),
        ));
        let arguments: Value = serde_json::from_str(ordinary.request.call.arguments.as_str())
            .expect("ordinary arguments");
        assert!(arguments.get("debug").is_none());
        let StartOutcome::Started(start) = ordinary.outcome else {
            panic!()
        };
        assert_eq!(start.debug().expect("valid"), None);
        if scenario == "job-debug" {
            let outcome = block_on(drive(
                &mut ev,
                s.debug_control(&caps, id(), DebugControl::Pause)
                    .expect("control ordinary"),
            ))
            .outcome;
            assert!(
                matches!(outcome,DebugControlOutcome::Rejected(r) if r.kind==DebugRejectionKind::NotEnabled)
            );
        }
        assert!(
            snapshot(block_on(drive(&mut ev, s.get_job(id()).expect("get"))))
                .debug
                .is_none()
        );
        assert!(matches!(
            block_on(drive(&mut ev, s.cancel_job(id()).expect("cancel"))).outcome,
            CancelOutcome::Accepted { .. }
        ));
        block_on(drive(&mut ev, s.close())).expect("close");
        drop(s);
    }
}

#[test]
fn rejection_timeout_and_event_gap_injections_are_not_success() {
    if bounded::supervise() {
        return;
    }
    for scenario in [
        "job-debug-stale",
        "job-debug-not-paused",
        "job-debug-not-enabled",
        "job-debug-limit",
        "job-debug-event-gap",
    ] {
        open!(scenario, d, caps, s, ev);
        assert!(matches!(
            block_on(drive(
                &mut ev,
                s.start_debug_mock(&caps, d.input(), options(true))
                    .expect("start")
            ))
            .outcome,
            StartOutcome::Started(_)
        ));
        if scenario == "job-debug-limit" {
            let job = snapshot(block_on(drive(&mut ev, s.get_job(id()).expect("get"))));
            assert_eq!(job.status.raw, "error");
            assert_eq!(
                job.debug
                    .expect("debug")
                    .paused_ms
                    .expect("server value")
                    .as_str(),
                "600001"
            );
            assert_eq!(
                serde_json::from_str::<Value>(job.data.as_str()).expect("data")["placeholder-terminal-reason"],
                "placeholder-pause-limit"
            );
        } else if scenario == "job-debug-event-gap" {
            let result = block_on(drive(
                &mut ev,
                s.debug_events(
                    &caps,
                    id(),
                    DebugEventsRequest {
                        after_seq: DebugNumber::new(0),
                        limit: None,
                        wait_ms: None,
                    },
                )
                .expect("events"),
            ));
            assert!(!result.request.arguments.as_str().contains("limit"));
            assert!(!result.request.arguments.as_str().contains("wait_ms"));
            assert!(matches!(
                result.outcome,
                DebugEventsOutcome::Failed(JobFailure::Invalid(ErrorKind::Shape {
                    problem: ShapeProblem::EventSequenceGap,
                    ..
                }))
            ));
        } else {
            let result = block_on(drive(
                &mut ev,
                s.debug_control(
                    &caps,
                    id(),
                    DebugControl::Continue {
                        pause_seq: DebugNumber::new(0),
                    },
                )
                .expect("control"),
            ));
            let expected = match scenario {
                "job-debug-stale" => DebugRejectionKind::StalePause,
                "job-debug-not-paused" => DebugRejectionKind::NotPaused,
                _ => DebugRejectionKind::NotEnabled,
            };
            assert!(matches!(result.outcome,DebugControlOutcome::Rejected(r) if r.kind==expected));
            paused(
                &snapshot(block_on(drive(&mut ev, s.get_job(id()).expect("get")))),
                "1",
                "1",
                "1",
                DebugReason::Entry,
            );
        }
        block_on(drive(&mut ev, s.close())).expect("close");
        drop(s);
    }
}

#[test]
fn silent_control_is_enqueued_once_observable_by_get_and_unknown_on_eof() {
    if bounded::supervise() {
        return;
    }
    open!("job-debug-silent", d, caps, s, ev);
    block_on(drive(
        &mut ev,
        s.start_debug_mock(&caps, d.input(), options(true))
            .expect("start"),
    ));
    let pending = s
        .debug_control(
            &caps,
            id(),
            DebugControl::Step {
                pause_seq: DebugNumber::new(1),
                unit: DebugStep::Slot,
            },
        )
        .expect("step once");
    // No timeout: explicit observation can run while the missing response is pending.
    let job = snapshot(block_on(drive(
        &mut ev,
        s.get_job(id()).expect("recovery observation"),
    )));
    paused(&job, "2", "1", "2", DebugReason::Step);
    assert_eq!(
        serde_json::from_str::<Value>(job.data.as_str()).expect("receipt count")["placeholder-control-count"],
        1
    );
    block_on(drive(&mut ev, s.close())).expect("EOF");
    assert!(matches!(
        block_on(drive(&mut ev, pending)).outcome,
        DebugControlOutcome::Unknown(JobFailure::Mcp(_))
    ));
    drop(s);
    // A separate, documented recovery fixture is read after NoResponse; no start/control.
    let recovery = Double::new("job-debug-recovery");
    let (mut s, mut ev) = block_on(recovery.session().connect()).expect("reconnect fixture");
    block_on(drive(&mut ev, s.prepare())).expect("prepare");
    paused(
        &snapshot(block_on(drive(
            &mut ev,
            s.get_job(id()).expect("get after unknown"),
        ))),
        "2",
        "1",
        "2",
        DebugReason::Step,
    );
    block_on(drive(&mut ev, s.close())).expect("close");
    drop(s);
}
