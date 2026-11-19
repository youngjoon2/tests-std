#![allow(clippy::unwrap_used, clippy::expect_used)]
use hbs_doc::{Column, Edit, Span};
use hbs_project::{
    replay::*,
    revision::Freshness,
    selection::SelectionTarget,
    service::{DocumentCommand, DocumentEvent},
};
use std::{cell::RefCell, rc::Rc, sync::Arc, time::Duration};
#[path = "../fixtures/replay.rs"]
mod fixture;
use fixture::*;

#[test]
fn first_document_publication_refuses_start_before_plan_is_ready() {
    use futures::FutureExt;
    let t = Harness::default();
    let project = t.project();
    let workspace = t.workspace.clone();
    let observed = Rc::new(RefCell::new(None));
    let output = observed.clone();
    let subscription = t.cx.update(|cx| {
        cx.observe(&project, move |project, cx| {
            if output.borrow().is_some() {
                return;
            }
            let Some(document) = project.read(cx).documents().first().cloned() else {
                return;
            };
            workspace
                .update(cx, |workspace, cx| {
                    workspace.show_document(Some(document), cx)
                })
                .unwrap();
            let error = start(&workspace, cx).unwrap_err();
            assert_eq!(error.kind, StartErrorKind::NoPlan);
            assert!(!error.message.is_empty());
            assert!(project.read(cx).replay().read(cx).snapshot().is_none());
            *output.borrow_mut() = Some(error.message);
        })
    });
    let path = t.tree.0.join("FAKE-initial.csv");
    std::fs::write(&path, DOCUMENT).unwrap();
    let task =
        t.cx.update(|cx| project.update(cx, |p, cx| p.open(path, cx)));
    t.cx.run_until_parked();
    task.now_or_never().unwrap().unwrap();
    assert_eq!(
        *observed.borrow(),
        Some("사용 불가: 아직 게시된 계획이 없습니다")
    );
    assert!(t.snapshot().session.is_none());
    t.start();
    drop(subscription);
}

#[test]
fn workspace_start_refusals_have_distinct_human_reasons() {
    let t = Harness::default();
    let mut messages = vec![];
    let error = t.begin().unwrap_err();
    assert_eq!(error.kind, StartErrorKind::NoProject);
    messages.push(error.message);
    t.project();
    let error = t.begin().unwrap_err();
    assert_eq!(error.kind, StartErrorKind::NoDocument);
    messages.push(error.message);
    t.open("FAKE.hbtc", DOCUMENT);
    let error = t.begin().unwrap_err();
    assert_eq!(error.kind, StartErrorKind::AuthoringDocument);
    messages.push(error.message);
    let document = t.open("FAKE.csv", DOCUMENT);
    // A new catalog creates a real pending generation before analysis can run.
    t.cx.update(|cx| {
        let project = t.workspace.read(cx).project().unwrap().clone();
        project.update(cx, |project, cx| {
            project.set_catalog(Some(Arc::new(pure::snapshot())), cx)
        });
        let error = start(&t.workspace, cx).unwrap_err();
        assert_eq!(error.kind, StartErrorKind::PlanUpdating);
        messages.push(error.message);
    });
    assert!(t.snapshot().session.is_none());
    assert!(t.snapshot().starting.is_none());
    assert!(messages.iter().all(|message| !message.is_empty()));
    messages.sort();
    messages.dedup();
    assert_eq!(messages.len(), 4);
    t.cx.run_until_parked();
    t.start();
    assert_eq!(t.session().stamp, t.document(&document).stamp);
}

#[test]
fn two_observers_share_steps_breakpoints_and_leave_selection_unchanged() {
    let t = Harness::default();
    let document = t.ready(DOCUMENT);
    let snapshot = t.document(&document);
    let ids: Vec<_> = snapshot.document.rows().iter().map(|row| row.id).collect();
    let model = t.model();
    let selection = t.cx.read(|cx| {
        t.workspace
            .read(cx)
            .project()
            .unwrap()
            .read(cx)
            .selection()
            .clone()
    });
    t.cx.update(|cx| {
        selection.update(cx, |selection, cx| {
            selection.select(
                snapshot.stamp.clone(),
                snapshot.document.clone(),
                SelectionTarget::Row(ids[3]),
                cx,
            )
        })
    });
    t.cx.run_until_parked();
    let selected = t.cx.read(|cx| selection.read(cx).selection().cloned());
    let left = Rc::new(RefCell::new(vec![]));
    let right = Rc::new(RefCell::new(vec![]));
    let mut subscriptions = vec![];
    for output in [left.clone(), right.clone()] {
        subscriptions.push(t.cx.update(|cx| {
            cx.observe(&model, move |entity, cx| {
                if let Some(s) = entity.read(cx).snapshot() {
                    let shared = entity.read(cx).debug_location().unwrap();
                    assert_eq!(shared.source(), "계획");
                    assert_eq!(shared.position, &s.position);
                    assert!(shared.can_highlight(&s.stamp));
                    assert!(matches!(shared.origin, DebugOrigin::PlanReplay { stamp, .. } if stamp == &s.stamp));
                    output.borrow_mut().push((
                        s.stamp.clone(),
                        s.position.clone(),
                        s.breakpoints.clone(),
                    ));
                }
            })
        }));
    }
    t.set(&snapshot.stamp, ids[4], true).unwrap();
    t.set(&snapshot.stamp, ids[0], true).unwrap();
    t.start();
    assert_eq!(
        t.session().position.location,
        Location::SlotBoundary(key(1, 1))
    );
    assert_eq!(
        t.session()
            .position
            .slot
            .as_ref()
            .unwrap()
            .observations
            .as_ref(),
        &[ids[3]]
    );
    // 문서 03 §1 L8~L9: numeric TC/Sequence; Action file order. ux §7 key table.
    let steps = [
        (
            Operation::StepOver,
            Location::Command {
                slot: key(1, 1),
                row: ids[4],
            },
        ),
        (Operation::StepOut, Location::SlotEnd(key(1, 1))),
        (Operation::StepIn, Location::SlotBoundary(key(1, 2))),
        (
            Operation::StepIn,
            Location::Command {
                slot: key(1, 2),
                row: ids[1],
            },
        ),
        (Operation::StepOver, Location::SlotEnd(key(1, 2))),
        (Operation::StepOver, Location::SlotBoundary(key(1, 3))),
        (Operation::StepIn, Location::SlotEnd(key(1, 3))),
        (Operation::StepOut, Location::SlotBoundary(key(2, 1))),
        (
            Operation::Continue,
            Location::Command {
                slot: key(2, 1),
                row: ids[0],
            },
        ),
        (Operation::Continue, Location::PlanEnd),
    ];
    for (operation, expected) in steps {
        let before = t.session().position;
        assert_eq!(
            t.execute(Operation::Pause).unwrap_err().kind,
            UnavailableKind::NoPauseTarget
        );
        assert_eq!(t.session().position, before);
        t.execute(operation).unwrap();
        t.cx.run_until_parked();
        let session = t.session();
        assert_eq!(session.position.location, expected);
        assert_eq!(session.source(), "계획");
        assert_eq!(session.position.source, "계획");
        assert_eq!(session.mode(), "계획 재생");
        assert_eq!(session.progress_unit(), "명령");
        assert_eq!(
            session.last_operation.as_ref().unwrap().position.location,
            expected
        );
        assert_eq!(session.data.row(ids[3]).unwrap().kind, RowKind::Observation);
    }
    for op in [
        Operation::Continue,
        Operation::StepIn,
        Operation::StepOver,
        Operation::StepOut,
    ] {
        assert_eq!(t.execute(op).unwrap_err().kind, UnavailableKind::PlanEnd);
    }
    assert_eq!(left.borrow().as_slice(), right.borrow().as_slice());
    assert!(left.borrow().len() >= 11);
    assert_eq!(
        t.cx.read(|cx| selection.read(cx).selection().cloned()),
        selected
    );
    t.execute(Operation::Stop).unwrap();
    assert_eq!(t.session().state, SessionState::Stopped);
    assert_eq!(t.session().position.location, Location::PlanEnd);
    drop(subscriptions);
}

#[test]
fn all_step_variants_follow_boundaries_commands_and_slot_ends() {
    let t = Harness::default();
    let document = t.ready(DOCUMENT);
    let d = t.document(&document);
    let ids: Vec<_> = d.document.rows().iter().map(|row| row.id).collect();
    // 문서 03 §1 L8~L9 and ux §7: no breakpoints, file-order commands, Expect never a step.
    t.start();
    let expected = [
        Location::Command {
            slot: key(1, 1),
            row: ids[2],
        },
        Location::Command {
            slot: key(1, 1),
            row: ids[4],
        },
        Location::SlotEnd(key(1, 1)),
        Location::SlotBoundary(key(1, 2)),
        Location::Command {
            slot: key(1, 2),
            row: ids[1],
        },
        Location::SlotEnd(key(1, 2)),
        Location::SlotBoundary(key(1, 3)),
        Location::SlotEnd(key(1, 3)),
        Location::SlotBoundary(key(2, 1)),
        Location::Command {
            slot: key(2, 1),
            row: ids[0],
        },
        Location::SlotEnd(key(2, 1)),
        Location::PlanEnd,
    ];
    for at in expected {
        t.execute(Operation::StepIn).unwrap();
        assert_eq!(t.session().position.location, at);
    }
    t.start();
    t.execute(Operation::StepOver).unwrap();
    assert_eq!(
        t.session().position.location,
        Location::SlotBoundary(key(1, 2))
    );
    t.start();
    t.execute(Operation::StepOut).unwrap();
    assert_eq!(
        t.session().position.location,
        Location::SlotBoundary(key(2, 1))
    );
}

#[test]
fn empty_and_unplaced_documents_start_at_plan_end_with_reasons() {
    let t = Harness::default();
    t.project();
    for (name, body, gaps) in [
        ("FAKE-empty.csv", "", 0),
        ("FAKE-gap.csv", "x,x,FakeAction,,0,FAKE\n", 1),
    ] {
        t.open(name, &format!("{HEADER}{body}"));
        t.start();
        let s = t.session();
        assert_eq!(s.position.location, Location::PlanEnd);
        assert_eq!(s.data.gaps.len(), gaps);
        let error = t.execute(Operation::Continue).unwrap_err();
        assert_eq!(error.kind, UnavailableKind::NothingToWalk);
        assert!(!error.message.is_empty());
        assert_eq!(error.gaps.len(), gaps);
        if gaps != 0 {
            assert_eq!(s.data.rows[0].kind, RowKind::Unplaced);
            assert!(!s.data.gaps[0].issues[0].message.is_empty());
            assert_eq!(s.position.order_notice(), Some("순서가 불완전함"));
        }
    }
}

#[test]
fn coarse_breakpoints_stop_together_and_skips_keep_original_reasons() {
    let t = Harness::default();
    let document = t.ready(&format!("{HEADER}1,1,FakeAction,,0,FAKE\n1,2,FakeExpect,,0,FAKE\n1,2,FakeExpect,,0,FAKE\n1,3,FAKE-unknown,,0,FAKE\n1,3,FakeAction,,0,FAKE\n2,x,FakeAction,,0,FAKE\n"));
    let d = t.document(&document);
    let ids: Vec<_> = d.document.rows().iter().map(|row| row.id).collect();
    for row in &ids {
        t.set(&d.stamp, *row, true).unwrap();
    }
    t.start();
    assert_eq!(
        t.session()
            .breakpoints
            .iter()
            .map(|r| r.kind)
            .collect::<Vec<_>>(),
        [
            BreakpointKind::Command,
            BreakpointKind::ObservationBoundary,
            BreakpointKind::ObservationBoundary,
            BreakpointKind::UndeterminedBoundary,
            BreakpointKind::UndeterminedBoundary,
            BreakpointKind::Unplaced
        ]
    );
    for resolution in t.session().breakpoints.iter() {
        assert!(!resolution.kind.message().is_empty());
    }
    t.execute(Operation::Continue).unwrap();
    t.execute(Operation::Continue).unwrap();
    assert_eq!(
        t.session().last_operation.unwrap().hit_breakpoints.as_ref(),
        &[ids[1], ids[2]]
    );
    t.execute(Operation::Continue).unwrap();
    assert_eq!(
        t.session().position.location,
        Location::SlotBoundary(key(1, 3))
    );
    let error = t.execute(Operation::StepIn).unwrap_err();
    assert_eq!(error.kind, UnavailableKind::SlotOrderUndetermined);
    assert_eq!(
        error.issues[0].original.reason,
        hbs_plan::Reason::CommandMissing
    );
    let session = t.session();
    assert_eq!(
        session.data.row(ids[3]).unwrap().kind,
        RowKind::ClassificationUndetermined
    );
    assert_eq!(
        session.data.row(ids[4]).unwrap().kind,
        RowKind::SlotOrderUndetermined
    );
    t.execute(Operation::Continue).unwrap();
    let skipped = t.session().last_operation.unwrap().skipped_slots;
    assert_eq!(skipped.len(), 1);
    assert_eq!(skipped[0].key, key(1, 3));
    assert_eq!(skipped[0].order_issues, error.issues);
}

#[test]
fn breakpoint_ids_follow_edit_undo_redo_but_not_reload() {
    let t = Harness::default();
    let document = t.ready(DOCUMENT);
    let d = t.document(&document);
    let row = d.document.rows()[2].id;
    t.set(&d.stamp, row, true).unwrap();
    t.start();
    t.submit(
        &document,
        DocumentCommand::Edit {
            base: Some(d.stamp.clone()),
            edits: vec![Edit::Replace {
                span: Span {
                    start: HEADER.len(),
                    end: HEADER.len(),
                },
                text: "1,1,FakeAction,,0,FAKE inserted\n".into(),
            }],
        },
    );
    let edited = t.document(&document);
    assert!(edited.document.row(row).is_some());
    assert_eq!(
        t.set(&d.stamp, row, false),
        Err(BreakpointError::StaleStamp)
    );
    assert!(!BreakpointError::StaleStamp.message().is_empty());
    t.start();
    assert_eq!(t.session().breakpoints[0].kind, BreakpointKind::Command);
    t.submit(
        &document,
        DocumentCommand::Edit {
            base: None,
            edits: vec![Edit::DeleteRow { row }],
        },
    );
    t.start();
    assert_eq!(t.session().breakpoints[0].kind, BreakpointKind::RowAbsent);
    t.submit(&document, DocumentCommand::Undo);
    t.start();
    assert_eq!(t.session().breakpoints[0].kind, BreakpointKind::Command);
    t.submit(&document, DocumentCommand::Redo);
    t.start();
    assert_eq!(t.session().breakpoints[0].kind, BreakpointKind::RowAbsent);
    t.submit(&document, DocumentCommand::Reload);
    let reloaded = t.document(&document);
    assert_ne!(reloaded.stamp.editor_id(), d.stamp.editor_id());
    let model = t.model();
    t.cx.read(|cx| {
        let b = model
            .read(cx)
            .breakpoints(reloaded.stamp.document_id())
            .unwrap();
        assert!(b.rows().is_empty());
        assert_eq!(b.reset.as_ref().unwrap().count, 1);
        assert!(!b.reset.as_ref().unwrap().message().is_empty());
    });
    t.start();
    assert!(t.session().breakpoints.is_empty());
    t.set(&reloaded.stamp, row, true).unwrap();
    assert_eq!(t.session().breakpoints[0].kind, BreakpointKind::Command);
    t.set(&reloaded.stamp, row, false).unwrap();
    assert!(t.session().breakpoints.is_empty());
}

#[test]
fn edits_stale_immediately_and_undo_does_not_revive_or_move_selection() {
    let t = Harness::default();
    let document = t.ready(DOCUMENT);
    t.start();
    let origin = t.session();
    let model = t.model();
    let observed = Rc::new(RefCell::new(None));
    let result = observed.clone();
    let subscription = t.cx.update(|cx| {
        cx.subscribe(&document, move |doc, _: &DocumentEvent, cx| {
            let session = model.read(cx).snapshot().unwrap();
            let derived = doc.read(cx).derived().read(cx);
            *result.borrow_mut() = Some((
                session.freshness(),
                derived.is_updating(),
                session.can_highlight(&doc.read(cx).snapshot().stamp),
            ));
        })
    });
    let row = t.document(&document).document.rows()[0].id;
    t.submit(
        &document,
        DocumentCommand::Edit {
            base: None,
            edits: vec![Edit::SetCell {
                row,
                column: Column::Description,
                value: "FAKE changed".into(),
            }],
        },
    );
    assert_eq!(*observed.borrow(), Some((Freshness::Stale, true, false)));
    t.submit(&document, DocumentCommand::Undo);
    assert_eq!(t.document(&document).document.source(), DOCUMENT);
    assert_eq!(t.session().stale_reason, Some(StaleReason::DocumentChanged));
    assert_eq!(t.session().position, origin.position);
    for op in [
        Operation::Continue,
        Operation::StepIn,
        Operation::StepOver,
        Operation::StepOut,
    ] {
        assert_eq!(t.execute(op).unwrap_err().kind, UnavailableKind::Stale);
    }
    let current = t.document(&document);
    t.set(&current.stamp, row, true).unwrap();
    assert_eq!(t.session().breakpoints[0].kind, BreakpointKind::Command);
    t.execute(Operation::Stop).unwrap();
    assert_eq!(t.session().state, SessionState::Stopped);
    drop(subscription);
}

#[test]
fn r0_reload_catalog_generation_and_close_each_stale_without_restarting() {
    let t = Harness::default();
    let document = t.ready(DOCUMENT);
    t.start();
    let initial = t.session();
    t.submit(&document, DocumentCommand::Reload);
    assert_eq!(
        initial.stamp.revision(),
        t.document(&document).stamp.revision()
    );
    assert_eq!(t.session().stale_reason, Some(StaleReason::EditorReplaced));
    assert_eq!(t.session().stamp, initial.stamp);
    t.start();
    let catalog = t.cx.read(|cx| {
        t.workspace
            .read(cx)
            .project()
            .unwrap()
            .read(cx)
            .catalog()
            .unwrap()
            .clone()
    });
    let model = t.model();
    t.cx.update(|cx| {
        let project = t.workspace.read(cx).project().unwrap().clone();
        project.update(cx, |project, cx| {
            project.set_catalog(Some(catalog.clone()), cx)
        });
        assert_eq!(
            model.read(cx).snapshot().unwrap().freshness(),
            Freshness::Current
        );
        project.update(cx, |project, cx| {
            project.set_catalog(Some(Arc::new(pure::snapshot())), cx)
        });
        assert_eq!(
            model.read(cx).snapshot().unwrap().stale_reason,
            Some(StaleReason::CatalogChanged)
        );
        project.update(cx, |project, cx| project.set_catalog(Some(catalog), cx));
        assert_eq!(
            model.read(cx).snapshot().unwrap().freshness(),
            Freshness::Stale
        );
    });
    t.cx.run_until_parked();
    t.start();
    let row = t.document(&document).document.rows()[0].id;
    t.set(&t.document(&document).stamp, row, true).unwrap();
    t.cx.update(|cx| {
        let project = t.workspace.read(cx).project().unwrap().clone();
        project.update(cx, |project, cx| project.close(&document, cx));
    });
    assert_eq!(t.session().stale_reason, Some(StaleReason::DocumentClosed));
    assert_eq!(
        t.execute(Operation::Continue).unwrap_err().kind,
        UnavailableKind::Stale
    );
    assert_eq!(
        t.set(&initial.stamp, row, false),
        Err(BreakpointError::DocumentClosed)
    );
    t.execute(Operation::Stop).unwrap();
}

#[test]
fn changing_visible_document_retains_session_but_project_replacement_is_isolated() {
    let t = Harness::default();
    let first = t.ready(DOCUMENT);
    let d = t.document(&first);
    t.set(&d.stamp, d.document.rows()[0].id, true).unwrap();
    t.start();
    let second = t.open("FAKE-second.csv", DOCUMENT);
    assert_eq!(t.session().stamp, d.stamp);
    assert!(!t.session().can_highlight(&t.document(&second).stamp));
    let old = t.model();
    t.project();
    assert!(t.snapshot().session.is_none());
    let current = t.model();
    assert!(t.cx.read(|cx| {
        current
            .read(cx)
            .breakpoints(d.stamp.document_id())
            .is_none()
    }));
    assert!(t.cx.read(|cx| old.read(cx).snapshot().is_some()));
    t.open("FAKE-third.csv", DOCUMENT);
    t.start();
    assert!(t.session().breakpoints.is_empty());
}

#[test]
fn ten_thousand_rows_reuse_prepared_data_and_idle_has_no_publications() {
    let t = Harness::default();
    let mut source = String::from(HEADER);
    for index in 0..10_000 {
        source.push_str(&format!("1,1,FakeAction,,0,FAKE {index}\n"));
    }
    let document = t.ready(&source);
    t.start();
    let initial = t.session();
    let model = t.model();
    let count = Rc::new(RefCell::new(0));
    let output = count.clone();
    let subscription =
        t.cx.update(|cx| cx.observe(&model, move |_, _| *output.borrow_mut() += 1));
    for _ in 0..20 {
        t.execute(Operation::StepIn).unwrap();
    }
    let d = t.document(&document);
    t.set(&d.stamp, d.document.rows()[9000].id, true).unwrap();
    let current = t.session();
    assert_eq!(current.data.rows.len(), 10_000);
    assert!(Arc::ptr_eq(&initial.data, &current.data));
    assert!(Arc::ptr_eq(&initial.data.rows, &current.data.rows));
    assert!(Arc::ptr_eq(
        &initial.position.slot.unwrap().observations,
        &current.position.slot.unwrap().observations
    ));
    t.cx.run_until_parked();
    let before = *count.borrow();
    t.cx.executor().advance_clock(Duration::from_secs(3600));
    t.cx.run_until_parked();
    assert_eq!(*count.borrow(), before);
    drop(subscription);
}
