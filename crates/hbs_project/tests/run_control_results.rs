#![allow(clippy::unwrap_used, clippy::expect_used)]
use futures::FutureExt;
use hbs_project::{
    results::{PartText, ResultFileDisplay, RunResult},
    run::{Feature, RunId},
    run_control::*,
};
use std::{cell::RefCell, rc::Rc, sync::Arc};
#[allow(dead_code)]
#[path = "../fixtures/run_control.rs"]
mod fixture;
use fixture::*;

fn result(t: &Harness) -> Arc<RunResult> {
    t.snapshot().records[0].result.clone()
}
fn selected(t: &Harness) -> Arc<hbs_project::results::SelectedResultText> {
    result(t).text.result.clone().unwrap()
}
fn local(t: &Harness) -> RunId {
    t.ready();
    let id = t.running();
    t.stop().unwrap();
    t.cx.run_until_parked();
    id
}

#[test]
fn select_publishes_reading_then_rows_without_any_remote_request() {
    let t = Harness::default();
    let id = local(&t);
    t.disconnect();
    let before = t.remote_counts();
    let states = Rc::new(RefCell::new(Vec::new()));
    let seen = states.clone();
    let service = t.cx.read(|cx| t.connection.read(cx).run().unwrap().clone());
    let _observation = t.cx.update(|cx| {
        cx.observe(&service, move |service, cx| {
            if let Some(result) = service.read(cx).result(id)
                && let Some(selected) = &result.text.result
            {
                seen.borrow_mut().push(selected.kind);
            }
        })
    });
    let path = t.result_path("FAKE-selected.csv", RESULT_BYTES);
    t.finish_result(t.select_result(id, path.clone()).unwrap())
        .unwrap();
    assert!(states.borrow().contains(&ResultFileDisplay::Reading));
    assert_eq!(states.borrow().last(), Some(&ResultFileDisplay::Read));
    let selected = selected(&t);
    assert_eq!(selected.path, path.display().to_string());
    assert_eq!(
        selected.association_notice,
        "사용자가 이 실행의 결과로 고름(연결 미검증)"
    );
    let PartText::Line(row) = &selected.file.as_ref().unwrap().parts[1] else {
        panic!()
    };
    assert!(row.raw.contains("Executed=No,Fail,FAKE_REASON"));
    assert_eq!(row.link, "이은 행");
    assert!(
        result(&t)
            .text
            .reasons
            .iter()
            .any(|r| r.description == selected.association_notice)
    );
    assert_eq!(result(&t).text.job.class_text, "active");
    assert_eq!(t.remote_counts(), before);
    let snapshot = t.result_snapshot();
    let actions = snapshot.record(id).unwrap();
    assert!(actions.select.is_ok() && actions.reread.is_ok() && actions.relink.is_ok());
    assert!(matches!(
        snapshot.operations[0].state,
        ResultActionState::Applied
    ));
}

#[test]
fn file_changes_edits_time_and_job_updates_need_explicit_reread_or_relink() {
    use hbs_project::service::DocumentCommand;
    let t = Harness::default();
    let doc = t.ready();
    let id = t.running();
    let path = t.result_path("FAKE-selected.csv", RESULT_BYTES);
    t.finish_result(t.select_result(id, path.clone()).unwrap())
        .unwrap();
    let first = selected(&t);
    assert_eq!(
        first.file.as_ref().unwrap().current,
        "제공한 지금 문서와 바이트 같음"
    );
    std::fs::write(&path, HEADER_BYTES).unwrap();
    let edit = t.cx.read(|cx| {
        let original_len = doc.read(cx).snapshot().document.as_bytes().len();
        doc.read(cx).submit(DocumentCommand::Edit {
            base: None,
            edits: vec![hbs_doc::Edit::Replace {
                span: hbs_doc::Span {
                    start: original_len,
                    end: original_len,
                },
                text: "# FAKE edit\n".into(),
            }],
        })
    });
    t.cx.run_until_parked();
    edit.now_or_never().unwrap().unwrap();
    t.peer.reply(Feature::Get, RUNNING);
    t.advance(1);
    assert!(Arc::ptr_eq(&first, &selected(&t)));
    assert_eq!(
        result(&t).selected.as_ref().unwrap().bytes.as_deref(),
        Some(RESULT_BYTES)
    );
    let before = t.remote_counts();
    t.finish_result(t.relink_result(id).unwrap()).unwrap();
    assert_eq!(
        selected(&t).file.as_ref().unwrap().current,
        "지금 문서와 다름: 실행 당시 행만"
    );
    assert_eq!(
        result(&t).selected.as_ref().unwrap().bytes.as_deref(),
        Some(RESULT_BYTES)
    );
    t.finish_result(t.reread_result(id).unwrap()).unwrap();
    assert_eq!(
        result(&t).selected.as_ref().unwrap().bytes.as_deref(),
        Some(HEADER_BYTES)
    );
    std::fs::remove_file(&path).unwrap();
    t.finish_result(t.relink_result(id).unwrap()).unwrap();
    assert_eq!(
        result(&t).selected.as_ref().unwrap().bytes.as_deref(),
        Some(HEADER_BYTES)
    );
    assert_eq!(t.remote_counts(), before);
    t.stop().unwrap();
    t.cx.run_until_parked();
    let last = selected(&t);
    t.advance(3600);
    assert!(Arc::ptr_eq(&last, &selected(&t)));
}

#[test]
fn only_visible_matching_csv_is_supplied_as_current() {
    let t = Harness::default();
    let id = local(&t);
    let path = t.result_path("FAKE-result.csv", RESULT_BYTES);
    t.open("FAKE-other.csv", hbs_project::fixtures::PLAIN_TC);
    t.finish_result(t.select_result(id, path).unwrap()).unwrap();
    assert_eq!(
        selected(&t).file.as_ref().unwrap().current,
        "지금 문서 제공 안 됨: 실행 당시 행만"
    );
    t.cx.update(|cx| t.workspace.update(cx, |w, cx| w.show_document(None, cx)))
        .unwrap();
    t.finish_result(t.relink_result(id).unwrap()).unwrap();
    assert_eq!(
        selected(&t).file.as_ref().unwrap().current,
        "지금 문서 제공 안 됨: 실행 당시 행만"
    );
    t.open("FAKE.hbtc", hbs_project::fixtures::PLAIN_TC);
    t.finish_result(t.relink_result(id).unwrap()).unwrap();
    assert_eq!(
        selected(&t).file.as_ref().unwrap().current,
        "지금 문서 제공 안 됨: 실행 당시 행만"
    );
}

#[test]
fn unavailable_actions_and_file_failures_have_separate_branches_and_text() {
    let t = Harness::default();
    assert_eq!(
        t.result_snapshot().record(RunId(1)).unwrap_err().kind,
        ResultRejectionKind::ServiceNotOpen
    );
    assert_eq!(
        t.select_result(RunId(1), "FAKE-relative.csv".into())
            .unwrap_err()
            .description,
        "실행 서비스 열기 전: RESULT 요청 사용 불가"
    );
    let id = local(&t);
    for rejection in [
        t.reread_result(id).unwrap_err(),
        t.relink_result(id).unwrap_err(),
    ] {
        assert_eq!(rejection.kind, ResultRejectionKind::NotChosen);
        assert_eq!(
            rejection.description,
            format!("RESULT 고르지 않음: 실행 {}", id.0)
        );
    }
    assert!(result(&t).selected.is_none());
    for path in [
        t.tree.0.join("FAKE-missing.csv"),
        "FAKE-relative.csv".into(),
    ] {
        let before = t.remote_counts();
        t.finish_result(t.select_result(id, path.clone()).unwrap())
            .unwrap();
        let previous = selected(&t);
        assert_eq!(previous.kind, ResultFileDisplay::ReadFailed);
        assert!(
            previous
                .status
                .starts_with("파일 처리 실패: read selected RESULT · ")
        );
        assert!(previous.status.contains(&path.display().to_string()));
        assert!(previous.status.ends_with(if path.is_absolute() {
            "파일 없음"
        } else {
            "올바르지 않은 파일 경로"
        }));
        let error = t.relink_result(id).unwrap_err();
        assert_eq!(error.kind, ResultRejectionKind::NoReadBytes);
        assert_eq!(
            error.description,
            format!("읽은 RESULT 바이트 없음: 실행 {}", id.0)
        );
        assert!(Arc::ptr_eq(&previous, &selected(&t)));
        let snapshot = t.result_snapshot();
        assert!(snapshot.record(id).unwrap().reread.is_ok());
        assert_eq!(
            snapshot
                .record(id)
                .unwrap()
                .relink
                .as_ref()
                .unwrap_err()
                .kind,
            ResultRejectionKind::NoReadBytes
        );
        assert!(matches!(
            snapshot.operations.last().unwrap().state,
            ResultActionState::Applied
        ));
        assert_eq!(t.remote_counts(), before);
    }
    t.forget(id).unwrap();
    t.cx.run_until_parked();
    assert_eq!(
        t.result_snapshot().record(id).unwrap_err().kind,
        ResultRejectionKind::MissingRun
    );
    assert_eq!(
        t.select_result(id, "FAKE.csv".into()).unwrap_err().kind,
        ResultRejectionKind::MissingRun
    );
    assert!(t.snapshot().records.is_empty());
}

#[test]
fn superseded_and_forgotten_local_requests_publish_the_model_error() {
    let t = Harness::default();
    let id = local(&t);
    let one = t.result_path("FAKE-one.csv", RESULT_BYTES);
    let two = t.result_path("FAKE-two.csv", HEADER_BYTES);
    let release = t.hold_run_queue();
    let first = t.select_result(id, one.clone()).unwrap();
    let second = t.select_result(id, two.clone()).unwrap();
    release.send(()).unwrap();
    t.cx.run_until_parked();
    assert_eq!(
        first.now_or_never().unwrap().unwrap_err().kind,
        ResultRejectionKind::Superseded
    );
    second.now_or_never().unwrap().unwrap();
    assert_eq!(selected(&t).path, two.display().to_string());
    assert!(t.result_snapshot().operations.iter().any(|v| matches!(&v.state, ResultActionState::Rejected(e) if e.kind == ResultRejectionKind::Superseded && e.description == "나중 RESULT 요청에 밀림")));
    let release = t.hold_run_queue();
    let pending = t.select_result(id, one).unwrap();
    t.forget(id).unwrap();
    release.send(()).unwrap();
    t.cx.run_until_parked();
    assert_eq!(
        pending.now_or_never().unwrap().unwrap_err().kind,
        ResultRejectionKind::MissingRun
    );
    assert!(t.snapshot().records.is_empty());
    assert!(t.result_snapshot().records.is_empty());
    assert!(t.result_snapshot().operations.iter().any(|v| matches!(&v.state, ResultActionState::Rejected(e) if e.kind == ResultRejectionKind::MissingRun)));
}

#[test]
fn replacement_during_request_cannot_publish_into_new_project() {
    let t = Harness::default();
    let id = local(&t);
    let path = t.result_path("FAKE-result.csv", RESULT_BYTES);
    // Keep the old service alive so this exercises a genuinely late reply,
    // not just the service-closed path during cooperative teardown.
    let old_run = t.cx.read(|cx| t.connection.read(cx).run().unwrap().clone());
    let release = t.hold_run_queue();
    let pending = t.select_result(id, path).unwrap();
    t.project("replacement");
    assert!(t.snapshot().records.is_empty());
    assert!(t.result_snapshot().operations.is_empty());
    release.send(()).unwrap();
    t.cx.run_until_parked();
    // Original worker may finish or be cooperatively dropped. Neither response
    // belongs to the replacement's published result controls.
    let _ = pending.now_or_never().unwrap();
    assert!(t.snapshot().records.is_empty());
    assert!(t.result_snapshot().records.is_empty());
    assert!(t.result_snapshot().operations.is_empty());
    t.cx.update(|_| drop(old_run));
    t.cx.run_until_parked();
}

#[test]
fn restored_record_selects_without_connecting_and_receipt_drop_keeps_publication() {
    let t = Harness::default();
    let id = local(&t);
    t.disconnect();
    t.project("replacement");
    t.project("workspace");
    assert_eq!(t.snapshot().records[0].id, id);
    let before = t.remote_counts();
    let path = t.result_path("FAKE-restored.csv", RESULT_BYTES);
    drop(t.select_result(id, path).unwrap());
    t.cx.run_until_parked();
    assert_eq!(selected(&t).kind, ResultFileDisplay::Read);
    assert_eq!(t.remote_counts(), before);
    assert_eq!(t.snapshot().next_query_at, None);
}

#[test]
fn shared_facts_keep_run_control_record_text_byte_identical() {
    let t = Harness::default();
    t.ready();
    let id = t.running();
    t.peer.reply(Feature::Cancel, ACCEPTED);
    t.cancel(id).unwrap();
    t.cx.run_until_parked();
    let snapshot = t.snapshot();
    let r = &snapshot.records[0];
    assert_eq!(r.job_text, r.result.text.job.status);
    assert_eq!(r.observation_text, r.result.text.job.observation);
    assert_eq!(r.cancel_text, r.result.text.job.cancel);
    assert_eq!(r.summary_text, r.result.text.summary.status);
    t.peer.reply(Feature::Get, CANCELLED);
    t.peer.reply(Feature::Summary, SUMMARY);
    t.advance(1);
    let snapshot = t.snapshot();
    let r = &snapshot.records[0];
    assert_eq!(r.job_text, r.result.text.job.status);
    assert_eq!(r.observation_text, r.result.text.job.observation);
    assert_eq!(r.cancel_text, r.result.text.job.cancel);
    assert_eq!(r.summary_text, r.result.text.summary.status);
}

#[test]
fn current_snapshot_is_captured_at_request_even_when_the_queue_is_waiting() {
    use hbs_project::service::DocumentCommand;
    let t = Harness::default();
    let doc = t.ready();
    let id = t.running();
    t.stop().unwrap();
    t.cx.run_until_parked();
    let path = t.result_path("FAKE-captured.csv", RESULT_BYTES);
    let release = t.hold_run_queue();
    let pending = t.select_result(id, path).unwrap();
    let edit = t.cx.read(|cx| {
        let len = doc.read(cx).snapshot().document.as_bytes().len();
        doc.read(cx).submit(DocumentCommand::Edit {
            base: None,
            edits: vec![hbs_doc::Edit::Replace {
                span: hbs_doc::Span {
                    start: len,
                    end: len,
                },
                text: "# FAKE later\n".into(),
            }],
        })
    });
    t.cx.run_until_parked();
    edit.now_or_never().unwrap().unwrap();
    release.send(()).unwrap();
    t.finish_result(pending).unwrap();
    assert_eq!(
        selected(&t).file.as_ref().unwrap().current,
        "제공한 지금 문서와 바이트 같음"
    );
    t.finish_result(t.relink_result(id).unwrap()).unwrap();
    assert_eq!(
        selected(&t).file.as_ref().unwrap().current,
        "지금 문서와 다름: 실행 당시 행만"
    );
}

#[test]
fn every_late_request_error_preserves_the_branch_and_same_display() {
    use hbs_project::run::ResultRequestError as E;
    for (error, kind) in [
        (E::MissingRun(RunId(1)), ResultRejectionKind::MissingRun),
        (E::NotChosen(RunId(1)), ResultRejectionKind::NotChosen),
        (E::NoReadBytes(RunId(1)), ResultRejectionKind::NoReadBytes),
        (E::Superseded, ResultRejectionKind::Superseded),
        (E::WrongModel, ResultRejectionKind::WrongModel),
        (E::ServiceClosed, ResultRejectionKind::ServiceClosed),
    ] {
        let rejection = ResultRejection::from(error.clone());
        assert_eq!(rejection.kind, kind);
        assert_eq!(rejection.description, error.to_string());
        assert_eq!(rejection.original.as_ref(), Some(&error));
    }
}
