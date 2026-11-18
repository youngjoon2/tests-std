#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Acceptance through the same public APIs available to an execution panel.
use futures::FutureExt;
use hbs_project::{
    results::JobClass,
    run::{Feature, backend::EndReason},
    run_control::*,
};
use std::time::Duration;
#[path = "../fixtures/run_control.rs"]
pub mod fixture;
use fixture::*;

#[test]
fn no_visible_document_disconnected_authoring_and_missing_tool_never_start() {
    let t = Harness::default();
    assert_eq!(
        t.snapshot().start.as_ref().unwrap_err().kind,
        UnavailableKind::NoDocument
    );
    assert_eq!(
        t.start(ConfirmedInputs::default()).unwrap_err().kind,
        UnavailableKind::NoDocument
    );
    t.project("workspace");
    t.open("FAKE.csv", hbs_project::fixtures::PLAIN_TC);
    assert_eq!(
        t.snapshot().start.as_ref().unwrap_err().kind,
        UnavailableKind::NotConnected
    );
    assert_eq!(
        t.start(ConfirmedInputs::default()).unwrap_err().kind,
        UnavailableKind::NotConnected
    );
    t.connect();
    t.peer.jobs.lock().unwrap().missing_start = true;
    t.refresh();
    assert_eq!(
        t.snapshot().start.as_ref().unwrap_err().kind,
        UnavailableKind::StartTool
    );
    assert_eq!(
        t.snapshot().start.as_ref().unwrap_err().description,
        "실행 도구 제공 안 됨"
    );
    t.start(ConfirmedInputs::default()).unwrap();
    t.cx.run_until_parked();
    assert_eq!(
        t.snapshot().failure.as_ref().unwrap().kind,
        UnavailableKind::StartTool
    );
    t.open("FAKE.hbtc", hbs_project::fixtures::PLAIN_TC);
    assert_eq!(
        t.snapshot().start.as_ref().unwrap_err().kind,
        UnavailableKind::AuthoringDocument
    );
    assert_eq!(
        t.start(ConfirmedInputs::default()).unwrap_err().kind,
        UnavailableKind::AuthoringDocument
    );
    t.advance(3600);
    let state = t.peer.jobs.lock().unwrap();
    assert!(state.starts.is_empty() && state.gets.is_empty());
    assert!(t.snapshot().next_query_at.is_none());
}

#[test]
fn unsaved_and_external_changes_publish_separate_reasons_and_do_not_save() {
    use hbs_project::service::DocumentCommand;
    let t = Harness::default();
    let document = t.ready();
    let disk = t.tree.0.join("workspace/FAKE.csv");
    let original = std::fs::read(&disk).unwrap();
    let operation = t.cx.read(|cx| {
        document.read(cx).submit(DocumentCommand::Edit {
            base: None,
            edits: vec![hbs_doc::Edit::Replace {
                span: hbs_doc::Span {
                    start: original.len(),
                    end: original.len(),
                },
                text: "# FAKE edit\n".into(),
            }],
        })
    });
    t.cx.run_until_parked();
    operation.now_or_never().unwrap().unwrap();
    assert_eq!(
        t.snapshot().start.as_ref().unwrap_err().kind,
        UnavailableKind::Unsaved
    );
    t.start(ConfirmedInputs::default()).unwrap();
    t.cx.run_until_parked();
    assert_eq!(
        t.snapshot().failure.as_ref().unwrap().kind,
        UnavailableKind::Unsaved
    );
    assert_eq!(std::fs::read(&disk).unwrap(), original);
    let operation =
        t.cx.read(|cx| document.read(cx).submit(DocumentCommand::Undo));
    t.cx.run_until_parked();
    operation.now_or_never().unwrap().unwrap();
    std::fs::write(&disk, b"FAKE external replacement").unwrap();
    t.refresh();
    assert_eq!(
        t.snapshot().start.as_ref().unwrap_err().kind,
        UnavailableKind::ExternalChange
    );
    t.start(ConfirmedInputs::default()).unwrap();
    t.cx.run_until_parked();
    assert_eq!(
        t.snapshot().failure.as_ref().unwrap().kind,
        UnavailableKind::ExternalChange
    );
    assert!(t.peer.jobs.lock().unwrap().starts.is_empty());
}

#[test]
fn confirmed_optional_inputs_and_busy_are_preserved_without_automatic_retry() {
    let t = Harness::default();
    t.ready();
    t.peer.reply(Feature::Start, BUSY);
    let inputs = ConfirmedInputs {
        bench_config: Some(t.tree.0.join("FAKE-bench.yaml")),
        elf_path: None,
        report: Some(String::new()),
    };
    t.start(inputs.clone()).unwrap();
    assert_eq!(
        t.start(inputs.clone()).unwrap_err().kind,
        UnavailableKind::InProgress
    );
    t.cx.run_until_parked();
    let snapshot = t.snapshot();
    let r = &snapshot.records[0];
    assert_eq!(r.start, StartDisplay::NotStarted);
    assert_eq!(r.start_text, "시작되지 않음: busy — FAKE busy reason");
    assert_eq!(r.result.input().bench_config, inputs.bench_config);
    assert_eq!(r.result.input().elf_path, None);
    assert_eq!(r.result.input().report, Some(String::new()));
    assert!(snapshot.start.is_ok());
    t.advance(3600);
    let state = t.peer.jobs.lock().unwrap();
    assert_eq!(state.starts.len(), 1);
    assert!(state.gets.is_empty());
    assert!(t.snapshot().next_query_at.is_none());
}

#[test]
fn lost_start_response_keeps_unknown_and_retained_block_after_reconnect() {
    let t = Harness::default();
    t.ready();
    let release = t.peer.hold(Feature::Start, None);
    t.start(ConfirmedInputs::default()).unwrap();
    t.cx.run_until_parked();
    assert_eq!(t.snapshot().records[0].start, StartDisplay::Requesting);
    t.peer.connection.end(EndReason::StdoutClosed);
    release.send(()).unwrap();
    t.cx.run_until_parked();
    assert_eq!(t.snapshot().records[0].start, StartDisplay::Unknown);
    t.advance(100);
    assert_eq!(t.peer.jobs.lock().unwrap().starts.len(), 1);
    t.connect();
    assert_eq!(
        t.snapshot().start.as_ref().unwrap_err().kind,
        UnavailableKind::RetainedRun
    );
    t.start(ConfirmedInputs::default()).unwrap();
    t.cx.run_until_parked();
    assert_eq!(t.peer.jobs.lock().unwrap().starts.len(), 1);
    assert!(t.peer.jobs.lock().unwrap().gets.is_empty());
    assert!(t.snapshot().next_query_at.is_none());
}

#[test]
fn automatic_queries_follow_fake_time_unknown_status_and_terminal_summary_once() {
    let t = Harness::default();
    t.ready();
    let id = t.running();
    assert_eq!(t.peer.jobs.lock().unwrap().gets.len(), 1);
    let snapshot = t.snapshot();
    let r = &snapshot.records[0];
    assert_eq!(r.id, id);
    assert_eq!(r.start, StartDisplay::Started);
    assert_eq!(r.observation, ObservationDisplay::Watching);
    assert_eq!(r.job_class, JobClass::Active);
    assert_eq!(
        r.progress,
        ProgressValues {
            progress: Some("1e2".into()),
            phase: Some("reporting".into()),
            current_tc: Some("01".into()),
            current_sequence: Some("002".into())
        }
    );
    assert_eq!(r.last_query_at, Some(Duration::ZERO));
    assert!(snapshot.next_query_at.is_some());
    assert!(
        r.result.input().bench_config.is_none()
            && r.result.input().elf_path.is_none()
            && r.result.input().report.is_none()
    );
    t.peer.reply(Feature::Get, UNKNOWN);
    t.advance(1);
    assert_eq!(t.peer.jobs.lock().unwrap().gets.len(), 2);
    assert_eq!(t.snapshot().records[0].job_class, JobClass::Unknown);
    assert_eq!(
        t.snapshot().records[0].job_status.as_deref(),
        Some("FAKE-future-status")
    );
    assert_eq!(
        t.snapshot().records[0].last_query_at,
        Some(Duration::from_secs(1))
    );
    t.peer.reply(Feature::Get, CANCELLED);
    t.peer.reply(Feature::Summary, SUMMARY);
    t.advance(1);
    assert_eq!(
        t.snapshot().records[0].observation,
        ObservationDisplay::Terminal
    );
    assert_eq!(t.snapshot().records[0].summary, SummaryDisplay::Received);
    assert_eq!(t.snapshot().records[0].result.stages().len(), 5);
    t.advance(3600);
    let state = t.peer.jobs.lock().unwrap();
    assert_eq!(state.gets.len(), 3);
    assert_eq!(state.summaries.len(), 1);
    assert!(t.snapshot().next_query_at.is_none());
    assert_eq!(t.snapshot().integration_notice, "연동 미검증");
}

#[test]
fn cancellation_waits_outside_queue_and_acceptance_is_not_terminal() {
    let t = Harness::default();
    t.ready();
    let id = t.running();
    let release = t.peer.hold(Feature::Cancel, Some(ACCEPTED));
    t.cancel(id).unwrap();
    t.cx.run_until_parked();
    assert_eq!(
        t.cancel(id).unwrap_err().kind,
        UnavailableKind::AlreadyCancelled
    );
    assert_eq!(t.snapshot().records[0].cancel, CancelDisplay::Waiting);
    t.peer.reply(Feature::Get, RUNNING);
    t.advance(1);
    assert_eq!(t.peer.jobs.lock().unwrap().gets.len(), 2);
    release.send(()).unwrap();
    t.cx.run_until_parked();
    assert_eq!(t.snapshot().records[0].cancel, CancelDisplay::Accepted);
    assert_eq!(
        t.snapshot().records[0].observation,
        ObservationDisplay::Watching
    );
    assert!(
        t.snapshot().records[0]
            .cancel_text
            .contains("terminal 조회")
    );
    t.peer.reply(Feature::Get, CANCELLED);
    t.peer.reply(Feature::Summary, SUMMARY);
    t.advance(1);
    assert_eq!(
        t.snapshot().records[0].observation,
        ObservationDisplay::Terminal
    );
    assert_eq!(t.peer.jobs.lock().unwrap().cancels.len(), 1);
    t.advance(60);
    assert_eq!(t.peer.jobs.lock().unwrap().cancels.len(), 1);
}

#[test]
fn unanswered_query_shows_queued_cancel_and_stop_without_more_queries() {
    let t = Harness::default();
    t.ready();
    let id = t.running();
    let release = t.peer.hold(Feature::Get, Some(RUNNING));
    t.advance(1);
    assert!(
        t.snapshot()
            .operations
            .iter()
            .any(|p| p.action == Action::Query(id)
                && p.phase == ActionPhase::Waiting
                && p.description == "조회 응답을 기다리는 중")
    );
    t.peer.reply(Feature::Cancel, ACCEPTED);
    t.cancel(id).unwrap();
    t.stop().unwrap();
    t.cx.run_until_parked();
    assert_eq!(t.snapshot().records[0].cancel, CancelDisplay::Queued);
    assert!(t.peer.jobs.lock().unwrap().cancels.is_empty());
    assert!(t.snapshot().next_query_at.is_none());
    t.advance(60);
    assert_eq!(t.peer.jobs.lock().unwrap().gets.len(), 2);
    release.send(()).unwrap();
    t.cx.run_until_parked();
    assert_eq!(
        t.snapshot().records[0].observation,
        ObservationDisplay::Stopped
    );
    assert_eq!(t.peer.jobs.lock().unwrap().cancels.len(), 1);
    assert!(t.snapshot().next_query_at.is_none());
    t.advance(60);
    assert_eq!(t.peer.jobs.lock().unwrap().gets.len(), 2);
}

#[test]
fn lost_cancel_response_stops_timer_on_disconnect_without_changing_job() {
    let t = Harness::default();
    t.ready();
    let id = t.running();
    let release = t.peer.hold(Feature::Cancel, None);
    t.cancel(id).unwrap();
    t.cx.run_until_parked();
    t.peer.connection.end(EndReason::StdoutClosed);
    release.send(()).unwrap();
    t.cx.run_until_parked();
    assert_eq!(t.snapshot().records[0].cancel, CancelDisplay::Unknown);
    assert_eq!(
        t.snapshot().records[0].job_status.as_deref(),
        Some("running")
    );
    assert_eq!(
        t.snapshot().records[0].observation,
        ObservationDisplay::Watching
    );
    assert!(t.snapshot().next_query_at.is_none());
    assert_eq!(
        t.cancel(id).unwrap_err().kind,
        UnavailableKind::AlreadyCancelled
    );
    t.advance(3600);
    let state = t.peer.jobs.lock().unwrap();
    assert_eq!(state.gets.len(), 1);
    assert_eq!(state.cancels.len(), 1);
}

#[test]
fn stop_and_forget_are_local_and_remove_all_query_reservations() {
    let t = Harness::default();
    t.ready();
    let id = t.running();
    t.stop().unwrap();
    t.cx.run_until_parked();
    t.advance(3600);
    assert_eq!(
        t.snapshot().records[0].observation,
        ObservationDisplay::Stopped
    );
    assert!(t.snapshot().next_query_at.is_none());
    assert_eq!(
        t.snapshot().start.as_ref().unwrap_err().kind,
        UnavailableKind::RetainedRun
    );
    t.forget(id).unwrap();
    t.cx.run_until_parked();
    t.advance(3600);
    assert!(t.snapshot().records.is_empty());
    assert!(t.snapshot().start.is_ok());
    let state = t.peer.jobs.lock().unwrap();
    assert_eq!(state.gets.len(), 1);
    assert!(state.cancels.is_empty());
}

#[test]
fn restored_records_resume_on_connection_owner_with_exact_id_and_not_found_stays_unfinished() {
    for missing in [UNKNOWN_JOB, NOT_FOUND] {
        let t = Harness::default();
        t.ready();
        let id = t.running();
        t.stop().unwrap();
        t.cx.run_until_parked();
        t.project("other-workspace");
        t.project("workspace");
        assert_eq!(
            t.snapshot().records[0].observation,
            ObservationDisplay::Stopped
        );
        assert_eq!(
            t.resume(id).unwrap_err().kind,
            UnavailableKind::NotConnected
        );
        t.connect();
        let before = t.cx.read(|cx| t.connection.read(cx).snapshot().clone());
        let count = t.peer.connection.connections();
        t.peer.reply(Feature::Get, missing);
        t.resume(id).unwrap();
        t.cx.run_until_parked();
        assert_eq!(t.peer.connection.connections(), count);
        let after = t.cx.read(|cx| t.connection.read(cx).snapshot().clone());
        assert_eq!(before.executable, after.executable);
        assert_eq!(before.surrogate, after.surrogate);
        assert_eq!(before.applies_on_reconnect, after.applies_on_reconnect);
        let snapshot = t.snapshot();
        let r = &snapshot.records[0];
        assert_eq!(r.observation, ObservationDisplay::NotFound);
        assert!(!r.result.run.terminal_observed());
        assert_eq!(
            r.result.run.job.as_ref().unwrap().as_str(),
            " FAKE-job / exact "
        );
        t.advance(3600);
        let state = t.peer.jobs.lock().unwrap();
        assert_eq!(state.gets.len(), 2);
        assert_eq!(state.gets[0], state.gets[1]);
        assert_eq!(state.starts.len(), 1);
        assert!(snapshot.next_query_at.is_none());
    }
}

#[test]
fn project_replacement_drops_pending_work_and_never_publishes_old_completion() {
    let t = Harness::default();
    t.ready();
    let release = t.peer.hold(Feature::Start, Some(START));
    t.start(ConfirmedInputs::default()).unwrap();
    t.cx.run_until_parked();
    t.project("other-workspace");
    assert!(release.send(()).is_err());
    assert!(t.snapshot().records.is_empty());
    assert!(t.snapshot().operations.is_empty());
    assert!(t.snapshot().next_query_at.is_none());
    t.advance(3600);
    assert!(t.peer.jobs.lock().unwrap().gets.is_empty());
    t.project("workspace");
    assert_eq!(t.snapshot().records[0].start, StartDisplay::Unknown);
    assert_eq!(
        t.snapshot().records[0].observation,
        ObservationDisplay::Stopped
    );
}

#[test]
fn malformed_start_is_unknown_and_query_error_keeps_observation() {
    let t = Harness::default();
    t.ready();
    t.peer.reply(Feature::Start, INVALID);
    t.start(ConfirmedInputs::default()).unwrap();
    t.cx.run_until_parked();
    assert_eq!(t.snapshot().records[0].start, StartDisplay::Unknown);
    let id = t.snapshot().records[0].id;
    t.forget(id).unwrap();
    t.cx.run_until_parked();
    t.running();
    t.peer.reply(Feature::Get, INVALID);
    t.advance(1);
    assert_eq!(t.snapshot().records[0].query_text, "조회 결과 불명");
    assert_eq!(
        t.snapshot().records[0].observation,
        ObservationDisplay::Watching
    );
    assert!(t.snapshot().next_query_at.is_some());
    t.stop().unwrap();
    t.cx.run_until_parked();
}

#[test]
fn queued_availability_never_overwrites_a_newly_hidden_document() {
    let t = Harness::default();
    t.ready();
    t.running();
    let release = t.peer.hold(Feature::Get, Some(RUNNING));
    t.advance(1);
    t.refresh(); // Availability is now waiting behind the unanswered query.
    t.cx.update(|cx| t.workspace.update(cx, |w, cx| w.show_document(None, cx)))
        .unwrap();
    t.cx.run_until_parked();
    assert_eq!(
        t.snapshot().start.as_ref().unwrap_err().kind,
        UnavailableKind::NoDocument
    );
    release.send(()).unwrap();
    t.cx.run_until_parked();
    assert_eq!(
        t.snapshot().start.as_ref().unwrap_err().kind,
        UnavailableKind::NoDocument
    );
    t.stop().unwrap();
    t.cx.run_until_parked();
}

#[test]
fn connection_action_rejects_start_and_resume_and_disconnect_removes_timer() {
    let t = Harness::default();
    t.ready();
    let id = t.running();
    t.stop().unwrap();
    t.cx.run_until_parked();
    let release = t.peer.connection.hold_close();
    t.cx.update(|cx| t.connection.update(cx, |c, cx| c.disconnect(cx)))
        .unwrap();
    // Explicit action re-reads connection state before observers have run.
    assert_eq!(
        t.start(ConfirmedInputs::default()).unwrap_err().kind,
        UnavailableKind::ConnectionBusy
    );
    assert_eq!(
        t.resume(id).unwrap_err().kind,
        UnavailableKind::ConnectionBusy
    );
    t.cx.run_until_parked();
    assert!(t.snapshot().next_query_at.is_none());
    release.send(()).unwrap();
    t.cx.run_until_parked();
    assert_eq!(
        t.resume(id).unwrap_err().kind,
        UnavailableKind::NotConnected
    );
    t.advance(60);
    assert_eq!(t.peer.jobs.lock().unwrap().gets.len(), 1);
}

#[test]
fn forgetting_during_cancel_wait_cannot_resurrect_the_record() {
    let t = Harness::default();
    t.ready();
    let id = t.running();
    let release = t.peer.hold(Feature::Cancel, Some(ACCEPTED));
    t.cancel(id).unwrap();
    t.cx.run_until_parked();
    t.forget(id).unwrap();
    t.cx.run_until_parked();
    assert!(t.snapshot().records.is_empty());
    release.send(()).unwrap();
    t.cx.run_until_parked();
    assert!(t.snapshot().records.is_empty());
    assert_eq!(
        t.snapshot().failure.as_ref().unwrap().kind,
        UnavailableKind::MissingRun
    );
    t.advance(60);
    assert_eq!(t.peer.jobs.lock().unwrap().cancels.len(), 1);
    assert!(t.snapshot().next_query_at.is_none());
}

#[test]
fn resume_wait_uses_the_same_action_rejections_as_the_published_buttons() {
    let t = Harness::default();
    t.ready();
    let id = t.running();
    t.stop().unwrap();
    t.cx.run_until_parked();
    let release = t.peer.hold(Feature::Get, Some(RUNNING));
    t.resume(id).unwrap();
    t.cx.run_until_parked();
    assert_eq!(
        t.snapshot().records[0]
            .actions
            .stop
            .as_ref()
            .unwrap_err()
            .kind,
        UnavailableKind::InProgress
    );
    assert_eq!(t.stop().unwrap_err().kind, UnavailableKind::InProgress);
    assert_eq!(t.resume(id).unwrap_err().kind, UnavailableKind::InProgress);
    release.send(()).unwrap();
    t.cx.run_until_parked();
    assert_eq!(
        t.snapshot().records[0].observation,
        ObservationDisplay::Watching
    );
    t.stop().unwrap();
    t.cx.run_until_parked();
    assert_eq!(t.peer.jobs.lock().unwrap().gets.len(), 2);
    assert!(t.snapshot().next_query_at.is_none());
}

#[test]
fn disconnect_before_queued_resume_keeps_the_actual_last_query_time() {
    let t = Harness::default();
    t.ready();
    let id = t.running();
    t.stop().unwrap();
    t.cx.run_until_parked();
    let (release, blocked) = futures::channel::oneshot::channel::<()>();
    let blocker = t.cx.read(|cx| {
        t.connection.read(cx).run().unwrap().read(cx).execute(
            move |_| {
                Box::pin(async move {
                    let _ = blocked.await;
                })
            },
            cx,
        )
    });
    t.resume(id).unwrap();
    t.cx.run_until_parked();
    t.peer.connection.end(EndReason::StdoutClosed);
    t.advance(30);
    release.send(()).unwrap();
    t.cx.run_until_parked();
    blocker.now_or_never().unwrap().unwrap();
    assert_eq!(t.peer.jobs.lock().unwrap().gets.len(), 1);
    assert_eq!(t.snapshot().records[0].last_query_at, Some(Duration::ZERO));
    assert_eq!(
        t.snapshot().failure.as_ref().unwrap().kind,
        UnavailableKind::NotConnected
    );
    assert!(t.snapshot().next_query_at.is_none());
}
