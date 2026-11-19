#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use crate::{
    derived::DerivedModel,
    service::{DocumentCommand, Project},
};
use futures::{FutureExt, channel::oneshot};
use gpui::{AppContext, TestAppContext};

// No disk is needed to validate malformed public plan DTOs or pre-analysis states.
#[test]
fn malformed_plan_causes_are_owned_and_have_distinct_messages() {
    let mut cx = TestAppContext::single();
    let editor = hbs_doc::Editor::new(Document::from_text(
        "TC#,Sequence,Command,Params,WindowTime,Description\n1,1,FAKE,,0,FAKE\n",
    ));
    let stamp = RevisionStamp::new(
        DocumentId::new(),
        crate::revision::EditorId::new(),
        editor.revision(),
    );
    let derived = cx.new(|cx| DerivedModel::new(stamp, editor.snapshot(), None, cx));
    cx.run_until_parked();
    let mut result = derived.read_with(&cx, |model, _| model.last_applied().unwrap().clone());
    let row = result.analysis.plan.rows[0].id;
    let duplicate = result.analysis.plan.rows[0].clone();
    Arc::make_mut(&mut result.analysis)
        .plan
        .rows
        .push(duplicate);
    let error = match prepare::prepare(result, hbs_debug::Breakpoints::default()) {
        Err(error) => error,
        Ok(_) => panic!("duplicate plan accepted"),
    };
    assert_eq!(error.kind, StartErrorKind::InvalidPlan);
    assert_eq!(error.invalid.unwrap().kind, InvalidKind::DuplicateRow);
    let key = hbs_plan::SlotKey { tc: 1, sequence: 1 };
    let errors = [
        hbs_debug::InvalidPlan::DuplicateRow(row),
        hbs_debug::InvalidPlan::DuplicateSlot(key),
        hbs_debug::InvalidPlan::SlotOrderMismatch,
        hbs_debug::InvalidPlan::MissingRow(row),
        hbs_debug::InvalidPlan::DuplicatePlacement(row),
        hbs_debug::InvalidPlan::UnaccountedRow(row),
        hbs_debug::InvalidPlan::InvalidActionOrder(key),
        hbs_debug::InvalidPlan::EmptyUncertainty,
    ];
    let mut messages: Vec<_> = errors
        .into_iter()
        .map(|e| prepare::invalid_plan(e).to_string())
        .collect();
    assert!(messages.iter().all(|s| !s.is_empty()));
    messages.sort();
    messages.dedup();
    assert_eq!(messages.len(), 8);
}

fn with_workspace(
    test: impl FnOnce(&mut TestAppContext, &Entity<Workspace>, &Entity<crate::service::OpenDocument>),
) {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let base = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("target");
    let root = loop {
        let path = base.join(format!(
            "FAKE-T123-unit-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        match std::fs::create_dir(&path) {
            Ok(()) => break path,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => panic!("fixture directory: {e}"),
        }
    };
    let path = root.join("FAKE.csv");
    std::fs::write(
        &path,
        "TC#,Sequence,Command,Params,WindowTime,Description\n1,1,FAKE,,0,FAKE\n",
    )
    .unwrap();
    let mut cx = TestAppContext::single();
    let workspace = cx.new(|_| Workspace::default());
    let task = workspace.update(&mut cx, |ws, cx| ws.open_path(path, cx));
    cx.run_until_parked();
    let document = task.now_or_never().unwrap().unwrap();
    test(&mut cx, &workspace, &document);
    drop((document, workspace, cx));
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn no_plan_is_rejected_before_first_derived_publication() {
    let mut cx = TestAppContext::single();
    let editor = hbs_doc::Editor::new(Document::from_text("# FAKE\n"));
    let stamp = RevisionStamp::new(
        DocumentId::new(),
        crate::revision::EditorId::new(),
        editor.revision(),
    );
    let derived = cx.new(|cx| DerivedModel::new(stamp.clone(), editor.snapshot(), None, cx));
    let error = derived.read_with(&cx, |model, _| current_plan(&stamp, model).unwrap_err());
    assert_eq!(error.kind, StartErrorKind::NoPlan);
    assert!(!error.message.is_empty());
    assert_ne!(
        error.message,
        StartError::new(StartErrorKind::PlanUpdating).message
    );
    cx.run_until_parked();
    assert!(derived.read_with(&cx, |model, _| current_plan(&stamp, model).is_ok()));
}

#[test]
fn input_change_during_background_start_is_sticky() {
    with_workspace(|cx, workspace, document| {
        let model =
            workspace.read_with(cx, |ws, cx| ws.project().unwrap().read(cx).replay().clone());
        let (release, pause) = oneshot::channel();
        model.update(cx, |model, _| model.pause_start = Some(pause));
        cx.update(|cx| start(workspace, cx)).unwrap();
        assert!(model.read_with(cx, |model, _| model.starting().is_some()));
        cx.run_until_parked();
        let task = document.read_with(cx, |doc, _| {
            doc.submit(DocumentCommand::Edit {
                base: None,
                edits: vec![hbs_doc::Edit::Replace {
                    span: hbs_doc::Span { start: 0, end: 0 },
                    text: "# FAKE edit\n".into(),
                }],
            })
        });
        cx.run_until_parked();
        task.now_or_never().unwrap().unwrap();
        assert_eq!(
            model.read_with(cx, |m, _| m.starting().unwrap().stale_reason),
            Some(StaleReason::DocumentChanged)
        );
        release.send(()).unwrap();
        cx.run_until_parked();
        assert_eq!(
            model.read_with(cx, |m, _| m.snapshot().unwrap().stale_reason),
            Some(StaleReason::DocumentChanged)
        );
    });
}

#[test]
fn pending_toggles_keep_their_lineage_across_reload_and_close() {
    for reload in [false, true] {
        with_workspace(|cx, workspace, document| {
            let model =
                workspace.read_with(cx, |ws, cx| ws.project().unwrap().read(cx).replay().clone());
            let original = document.read_with(cx, |doc, _| doc.snapshot().clone());
            let row = original.document.rows()[0].id;
            let (release, pause) = oneshot::channel();
            model.update(cx, |m, _| m.pause_start = Some(pause));
            cx.update(|cx| start(workspace, cx)).unwrap();
            cx.run_until_parked();
            model
                .update(cx, |m, cx| m.set_breakpoint(&original.stamp, row, true, cx))
                .unwrap();
            if reload {
                let task = document.read_with(cx, |doc, _| doc.submit(DocumentCommand::Reload));
                cx.run_until_parked();
                task.now_or_never().unwrap().unwrap();
                let current = document.read_with(cx, |doc, _| doc.snapshot().stamp.clone());
                model
                    .update(cx, |m, cx| m.set_breakpoint(&current, row, true, cx))
                    .unwrap();
                model
                    .update(cx, |m, cx| m.set_breakpoint(&current, row, false, cx))
                    .unwrap();
            } else {
                let project = workspace.read_with(cx, |ws, _| ws.project().unwrap().clone());
                project.update(cx, |p, cx| p.close(document, cx));
            }
            release.send(()).unwrap();
            cx.run_until_parked();
            model.read_with(cx, |m, _| {
                let snapshot = m.snapshot().unwrap();
                assert_eq!(snapshot.breakpoints.len(), 1);
                assert_eq!(snapshot.breakpoints[0].row, row);
                assert_eq!(snapshot.stamp, original.stamp);
                assert_eq!(
                    snapshot.stale_reason,
                    Some(if reload {
                        StaleReason::EditorReplaced
                    } else {
                        StaleReason::DocumentClosed
                    })
                );
            });
        });
    }
}

#[test]
fn model_labels_describe_plan_order_without_result_or_clock_terms() {
    let mut messages = Vec::new();
    for operation in Operation::ALL {
        messages.push(operation.label());
    }
    for state in [SessionState::Paused, SessionState::Stopped] {
        messages.push(state.label());
    }
    for outcome in [Outcome::Moved, Outcome::Stopped] {
        messages.push(outcome.message());
    }
    for kind in [
        UnavailableKind::NoSession,
        UnavailableKind::Starting,
        UnavailableKind::NoPauseTarget,
        UnavailableKind::Stopped,
        UnavailableKind::Stale,
        UnavailableKind::NothingToWalk,
        UnavailableKind::PlanEnd,
        UnavailableKind::SlotOrderUndetermined,
    ] {
        messages.push(Unavailable::new(kind).message);
    }
    for kind in [
        StartErrorKind::NoProject,
        StartErrorKind::NoDocument,
        StartErrorKind::AuthoringDocument,
        StartErrorKind::NoPlan,
        StartErrorKind::PlanUpdating,
        StartErrorKind::InvalidPlan,
    ] {
        messages.push(StartError::new(kind).message);
    }
    for kind in [
        BreakpointKind::Command,
        BreakpointKind::ObservationBoundary,
        BreakpointKind::UndeterminedBoundary,
        BreakpointKind::Unplaced,
        BreakpointKind::RowAbsent,
    ] {
        messages.push(kind.message());
    }
    for kind in [
        StaleReason::DocumentChanged,
        StaleReason::EditorReplaced,
        StaleReason::CatalogChanged,
        StaleReason::DocumentClosed,
    ] {
        messages.push(kind.message());
    }
    for kind in [
        RowKind::Command,
        RowKind::Observation,
        RowKind::ClassificationUndetermined,
        RowKind::SlotOrderUndetermined,
        RowKind::Unplaced,
    ] {
        messages.push(kind.label());
    }
    for message in messages {
        assert!(!message.is_empty());
        for forbidden in ["시각", "경과", "완료", "PASS", "FAIL"] {
            assert!(!message.contains(forbidden), "{message}");
        }
    }
}

#[test]
fn late_start_cannot_publish_after_project_replacement_even_if_old_project_returns() {
    with_workspace(|cx, workspace, _| {
        let old_project = workspace.read_with(cx, |ws, _| ws.project().unwrap().clone());
        let model = old_project.read_with(cx, |p, _| p.replay().clone());
        let (release, pause) = oneshot::channel();
        model.update(cx, |m, _| m.pause_start = Some(pause));
        cx.update(|cx| start(workspace, cx)).unwrap();
        cx.run_until_parked();
        let new = cx.new(|cx| Project::new("FAKE".into(), cx));
        workspace.update(cx, |ws, cx| ws.set_project(Some(new.clone()), cx));
        workspace.update(cx, |ws, cx| ws.set_project(Some(old_project), cx));
        release.send(()).unwrap();
        cx.run_until_parked();
        assert!(model.read_with(cx, |m, _| m.snapshot().is_none() && m.starting().is_none()));
        assert!(new.read_with(cx, |p, cx| p.replay().read(cx).snapshot().is_none()));
    });
}
