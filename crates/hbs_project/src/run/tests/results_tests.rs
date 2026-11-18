use super::*;
use crate::{FileError, FileErrorKind, results::*};
use gpui::TestAppContext;

#[allow(dead_code)]
#[path = "../../../fixtures/results.rs"]
mod inputs;

fn recorded(fixture: &Fixture) -> Harness {
    let mut harness = Harness::new(fixture, "workspace");
    harness
        .model
        .records
        .push(inputs::record(inputs::RUNNING, None));
    harness.model.next_id = 2;
    harness.model.publish();
    harness
}
fn complete(cx: &TestAppContext, model: &mut RunModel, pending: PendingResult) {
    let task = pending.complete(&cx.background_executor, None);
    cx.run_until_parked();
    model.finish_result(task.now_or_never().unwrap()).unwrap();
}
fn result(model: &RunModel) -> Arc<RunResult> {
    model
        .observer()
        .snapshot()
        .result(RunId(1))
        .unwrap()
        .clone()
}
fn selected(model: &RunModel) -> Arc<SelectedResult> {
    result(model).selected.clone().unwrap()
}

#[gpui::test]
fn selected_file_keeps_exact_observation_until_explicit_reread(cx: &mut TestAppContext) {
    let fixture = Fixture::new();
    let mut h = recorded(&fixture);
    let path = fixture.root.join("user-chosen.csv");
    fs::write(&path, inputs::BOM_CRLF).unwrap();
    let pending = h.model.request_result(RunId(1), path.clone()).unwrap();
    assert!(matches!(selected(&h.model).state, ResultFileState::Reading));
    complete(cx, &mut h.model, pending);
    let before = selected(&h.model);
    assert_eq!(before.path, path);
    assert_eq!(before.bytes.as_deref(), Some(inputs::BOM_CRLF));
    assert_eq!(before.observation.as_ref().unwrap().path(), path);
    let DiskState::File { contents, .. } = before.observation.as_ref().unwrap().state() else {
        panic!()
    };
    assert!(Arc::ptr_eq(&contents.bytes, before.bytes.as_ref().unwrap()));
    fs::write(&path, inputs::NON_UTF8).unwrap();
    h.model.records[0] = inputs::record(inputs::ERROR, Some(inputs::FAILED_MISSING));
    h.model.publish();
    assert!(Arc::ptr_eq(&before, &selected(&h.model)));
    assert_eq!(
        result(&h.model)
            .summary()
            .facts()
            .unwrap()
            .reported_passed(),
        Some(false)
    );
    let pending = h.model.reread_result(RunId(1)).unwrap();
    complete(cx, &mut h.model, pending);
    let reread = selected(&h.model);
    assert_eq!(reread.bytes.as_deref(), Some(inputs::NON_UTF8));
    let ResultFileState::Read(links) = &reread.state else {
        panic!()
    };
    assert_eq!(links.file.as_bytes(), inputs::NON_UTF8);
    assert!(!links.file.shape_errors.is_empty());
    let second = fixture.root.join("other-user-selection.csv");
    fs::write(&second, inputs::HEADER_ONLY).unwrap();
    let pending = h.model.request_result(RunId(1), second.clone()).unwrap();
    complete(cx, &mut h.model, pending);
    assert_eq!(selected(&h.model).path, second);
    assert_eq!(
        selected(&h.model).bytes.as_deref(),
        Some(inputs::HEADER_ONLY)
    );
    fs::remove_file(second).unwrap();
    let pending = h.model.relink_result(RunId(1)).unwrap();
    complete(cx, &mut h.model, pending);
    assert_eq!(
        selected(&h.model).bytes.as_deref(),
        Some(inputs::HEADER_ONLY)
    );
}

#[gpui::test]
fn real_file_errors_preserve_missing_directory_size_and_absolute_path_policy(
    cx: &mut TestAppContext,
) {
    let fixture = Fixture::new();
    let mut h = recorded(&fixture);
    let large = fixture.root.join("large.csv");
    fs::File::create(&large)
        .unwrap()
        .set_len(crate::MAX_FILE_BYTES + 1)
        .unwrap();
    for (path, kind) in [
        (fixture.root.join("missing.csv"), FileErrorKind::Missing),
        (
            fixture.root.clone(),
            FileErrorKind::NotFile(crate::EntryKind::Directory),
        ),
        (
            large,
            FileErrorKind::TooLarge {
                size: crate::MAX_FILE_BYTES + 1,
                limit: crate::MAX_FILE_BYTES,
            },
        ),
        (PathBuf::from("relative.csv"), FileErrorKind::InvalidPath),
    ] {
        let pending = h.model.request_result(RunId(1), path.clone()).unwrap();
        complete(cx, &mut h.model, pending);
        let selection = selected(&h.model);
        let ResultFileState::ReadFailed(error) = &selection.state else {
            panic!()
        };
        assert_eq!(error.kind, kind);
        assert_eq!(error.path, path);
        assert_eq!(selection.bytes, None);
        assert!(matches!(
            h.model.relink_result(RunId(1)),
            Err(ResultRequestError::NoReadBytes(RunId(1)))
        ));
    }
}

#[gpui::test]
fn stale_wrong_owner_and_forgotten_completions_never_restore_selection(cx: &mut TestAppContext) {
    let fixture = Fixture::new();
    let mut h = recorded(&fixture);
    let path = fixture.root.join("selected.csv");
    fs::write(&path, inputs::RESULT).unwrap();
    let old = h.model.request_result(RunId(1), path.clone()).unwrap();
    let latest = h.model.request_result(RunId(1), path.clone()).unwrap();
    complete(cx, &mut h.model, latest);
    let chosen = selected(&h.model);
    let task = old.complete(&cx.background_executor, None);
    cx.run_until_parked();
    assert_eq!(
        h.model.finish_result(task.now_or_never().unwrap()),
        Err(ResultRequestError::Superseded)
    );
    assert!(Arc::ptr_eq(&chosen, &selected(&h.model)));
    let mut other = Harness::new(&fixture, "other-workspace");
    let task = h
        .model
        .reread_result(RunId(1))
        .unwrap()
        .complete(&cx.background_executor, None);
    cx.run_until_parked();
    assert_eq!(
        other.model.finish_result(task.now_or_never().unwrap()),
        Err(ResultRequestError::WrongModel)
    );
    let pending = h.model.request_result(RunId(1), path).unwrap();
    let weak = Arc::downgrade(&selected(&h.model));
    h.model.forget(RunId(1)).unwrap();
    assert!(h.model.observer().snapshot().results.is_empty());
    assert!(weak.upgrade().is_none());
    let task = pending.complete(&cx.background_executor, None);
    cx.run_until_parked();
    assert_eq!(
        h.model.finish_result(task.now_or_never().unwrap()),
        Err(ResultRequestError::MissingRun(RunId(1)))
    );
    assert!(h.model.observer().snapshot().results.is_empty());
}

#[gpui::test]
fn reloading_run_storage_never_restores_selected_results(cx: &mut TestAppContext) {
    let fixture = Fixture::new();
    {
        let mut h = recorded(&fixture);
        let path = fixture.root.join("selected.csv");
        fs::write(&path, inputs::RESULT).unwrap();
        let pending = h.model.request_result(RunId(1), path).unwrap();
        complete(cx, &mut h.model, pending);
        h.model.persist().unwrap();
    }
    let h = Harness::new(&fixture, "workspace");
    assert!(h.model.storage_error().is_none());
    assert_eq!(h.model.records().len(), 1);
    assert!(result(&h.model).selected.is_none());
    assert!(matches!(
        h.model.observer().snapshot().results[0].stages()[2].value,
        StageValue::Result(None)
    ));
}

#[gpui::test]
fn runs_keep_separate_files_and_completion_uses_latest_job_facts(cx: &mut TestAppContext) {
    let fixture = Fixture::new();
    let mut h = recorded(&fixture);
    let mut second = inputs::record(inputs::UNKNOWN, None);
    second.id = RunId(2);
    h.model.records.push(second);
    h.model.next_id = 3;
    let first_path = fixture.root.join("first.csv");
    let second_path = fixture.root.join("second.csv");
    fs::write(&first_path, inputs::RESULT).unwrap();
    fs::write(&second_path, inputs::HEADER_ONLY).unwrap();
    let first = h.model.request_result(RunId(1), first_path).unwrap();
    let second = h
        .model
        .request_result(RunId(2), second_path.clone())
        .unwrap();
    h.model.records[0] = inputs::record(inputs::CANCELLED, Some(inputs::PASSED_ZERO));
    h.model.publish();
    complete(cx, &mut h.model, second);
    complete(cx, &mut h.model, first);
    let snapshot = h.model.observer().snapshot();
    assert_eq!(snapshot.results.len(), 2);
    assert_eq!(
        snapshot.result(RunId(1)).unwrap().job().status.unwrap().raw,
        "cancelled"
    );
    assert!(
        snapshot
            .result(RunId(1))
            .unwrap()
            .summary()
            .disagreement
            .is_some()
    );
    assert_eq!(
        snapshot
            .result(RunId(2))
            .unwrap()
            .selected
            .as_ref()
            .unwrap()
            .path,
        second_path
    );
    h.model.forget(RunId(1)).unwrap();
    let remaining = h.model.observer().snapshot();
    assert_eq!(remaining.results.len(), 1);
    assert_eq!(
        remaining
            .result(RunId(2))
            .unwrap()
            .selected
            .as_ref()
            .unwrap()
            .bytes
            .as_deref(),
        Some(inputs::HEADER_ONLY)
    );
}

#[gpui::test]
fn foreground_service_publishes_selection_record_updates_and_forget(cx: &mut TestAppContext) {
    use crate::run_service::RunService;
    use std::{cell::Cell, rc::Rc};
    let fixture = Fixture::new();
    let peer = Arc::new(Mutex::new(FakeState::default()));
    let (mut model, driver) = RunModel::with_backend(
        fixture.workspace("workspace"),
        Some(&fixture.directory()),
        Box::new(FakeBackend(peer.clone())),
    );
    model.records.push(inputs::record(inputs::RUNNING, None));
    model.next_id = 2;
    model.publish();
    let model_owner = Arc::downgrade(&model.owner);
    let task = cx.update(|cx| RunService::from_model(model, driver, cx));
    cx.run_until_parked();
    let service = task.now_or_never().unwrap();
    let notifications = Rc::new(Cell::new(0));
    let observed = notifications.clone();
    let _subscription =
        cx.update(|cx| cx.observe(&service, move |_, _| observed.set(observed.get() + 1)));
    let path = fixture.root.join("chosen.csv");
    fs::write(&path, inputs::RESULT).unwrap();
    // Receipt drop must not cancel the actual operation/publication.
    cx.read(|cx| {
        drop(service.read(cx).select_result(
            RunId(1),
            path.clone(),
            Some(Arc::new(Document::parse(inputs::SOURCE).unwrap())),
            cx,
        ))
    });
    cx.run_until_parked();
    let first = cx.read(|cx| service.read(cx).result(RunId(1)).unwrap().clone());
    let selection = first.selected.as_ref().unwrap();
    let ResultFileState::Read(links) = &selection.state else {
        panic!()
    };
    assert_eq!(
        links.source.current_state,
        crate::rowlink::CurrentDocument::SameBytes
    );
    assert!(notifications.get() > 0);
    let before_notifications = notifications.get();
    let updated = cx.read(|cx| {
        service.read(cx).execute(
            |model| {
                Box::pin(async move {
                    model.records[0] = inputs::record(inputs::CANCELLED, Some(inputs::PASSED_ZERO));
                    model.publish();
                })
            },
            cx,
        )
    });
    cx.run_until_parked();
    updated.now_or_never().unwrap().unwrap();
    let current = cx.read(|cx| service.read(cx).result(RunId(1)).unwrap().clone());
    assert!(Arc::ptr_eq(selection, current.selected.as_ref().unwrap()));
    assert_eq!(current.job().status.unwrap().raw, "cancelled");
    assert!(current.summary().disagreement.is_some());
    assert!(notifications.get() > before_notifications);
    fs::write(&path, inputs::NON_UTF8).unwrap();
    let task = cx.read(|cx| service.read(cx).reread_result(RunId(1), None, cx));
    cx.run_until_parked();
    task.now_or_never().unwrap().unwrap();
    assert_eq!(
        cx.read(|cx| service
            .read(cx)
            .result(RunId(1))
            .unwrap()
            .selected
            .as_ref()
            .unwrap()
            .bytes
            .clone())
            .as_deref(),
        Some(inputs::NON_UTF8)
    );
    let forget = cx.read(|cx| {
        service
            .read(cx)
            .execute(|model| Box::pin(async move { model.forget(RunId(1)) }), cx)
    });
    cx.run_until_parked();
    forget.now_or_never().unwrap().unwrap().unwrap();
    assert!(cx.read(|cx| service.read(cx).result(RunId(1)).is_none()));
    assert!(peer.lock().unwrap().connections.is_empty());
    // Process entity destruction and background task cancellation before the
    // fixture removes the run store's exclusively opened lock file.
    cx.update(|_| drop(service));
    cx.run_until_parked();
    assert!(model_owner.upgrade().is_none());
}
