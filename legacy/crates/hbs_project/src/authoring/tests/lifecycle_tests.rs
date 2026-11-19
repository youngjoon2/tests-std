use super::*;
use futures::channel::oneshot;
use std::{cell::RefCell, rc::Rc};

#[test]
fn save_retains_input_while_edits_continue_and_open_deduplicates_after_publication() {
    let f = Fixture::new(SOURCE, Some(csv().as_bytes()));
    f.edit(vec![Edit::SetWindow {
        line: f.line(2),
        value: Some("400".into()),
    }]);
    let saving_input = f.snapshot();
    let events = Rc::new(RefCell::new(Vec::new()));
    let recorded = events.clone();
    let _subscription = f.cx.update(|cx| {
        cx.subscribe(&f.document, move |document, event: &AuthoringEvent, cx| {
            assert_eq!(document.read(cx).snapshot().stamp, event.0.current);
            recorded.borrow_mut().push(event.0.clone());
        })
    });
    let (release, pause) = oneshot::channel();
    f.apply(DocumentCommand::GateSave(pause));
    let saving = f.send(DocumentCommand::Save);
    f.cx.run_until_parked();
    assert!(f.snapshot().saving);
    let source = OpenedSource::Authoring(f.document.clone());
    assert!(f.cx.read(|cx| source.saving(cx) && source.dirty(cx)));
    f.edit(vec![Edit::SetField {
        line: f.line(3),
        field: Field::Description,
        value: "unsaved".into(),
    }]);
    for command in [DocumentCommand::Save, DocumentCommand::Reload] {
        assert!(matches!(
            f.apply(command).result,
            AuthoringResult::Rejected(AuthoringError::SaveInProgress)
        ));
    }
    let opening = f.cx.update(|cx| {
        f.project
            .update(cx, |p, cx| p.open_authoring("fake.hbtc".into(), cx))
    });
    release.send(()).unwrap();
    let receipt = ready(&f.cx, saving).unwrap();
    assert_eq!(receipt.source, saving_input.stamp);
    assert_ne!(receipt.current, receipt.source);
    assert!(f.snapshot().dirty);
    assert!(!f.snapshot().saving);
    assert_eq!(
        f.snapshot().saved_source.as_bytes(),
        saving_input.source.as_bytes()
    );
    assert_eq!(
        fs::read(f.tree.path("fake.csv")).unwrap(),
        saving_input.plan.unwrap().csv.bytes
    );
    assert_eq!(ready(&f.cx, opening).unwrap(), f.document);
    assert_eq!(
        f.cx.read(|cx| f.project.read(cx).authoring_documents().len()),
        1
    );
    assert!(
        events
            .borrow()
            .iter()
            .any(|r| matches!(r.result, AuthoringResult::Saving))
    );
    assert!(
        events
            .borrow()
            .iter()
            .any(|r| matches!(r.result, AuthoringResult::Saved(_)))
    );
}

#[test]
fn queue_rechecks_source_stamp_and_rejects_csv_edit_proposal_and_slot_command() {
    let f = Fixture::new(SOURCE, None);
    let before = f.snapshot();
    let (release, pause) = oneshot::channel();
    let paused = f.send(DocumentCommand::Pause(pause));
    let first = f.send(AuthoringCommand::Edit {
        base: Some(before.stamp.clone()),
        edits: vec![Edit::SetWindow {
            line: f.line(2),
            value: Some("400".into()),
        }],
    });
    let second = f.send(AuthoringCommand::Edit {
        base: Some(before.stamp),
        edits: vec![Edit::SetWindow {
            line: f.line(2),
            value: Some("500".into()),
        }],
    });
    release.send(()).unwrap();
    ready(&f.cx, paused).unwrap();
    assert!(matches!(
        ready(&f.cx, first).unwrap().result,
        AuthoringResult::Edited(Ok(_))
    ));
    assert!(matches!(
        ready(&f.cx, second).unwrap().result,
        AuthoringResult::Edited(Err(AuthoringError::Stale { .. }))
    ));
    let snapshot = f.snapshot();
    assert!(matches!(
        f.apply(DocumentCommand::Edit {
            base: None,
            edits: vec![hbs_doc::Edit::Replace {
                span: hbs_doc::Span { start: 0, end: 0 },
                text: "# forbidden\n".into(),
            }]
        })
        .result,
        AuthoringResult::Rejected(AuthoringError::GeneratedCsvNotEditable)
    ));
    f.cx.update(|cx| {
        f.document.update(cx, |document, cx| {
            document.request_slot_preview(
                snapshot.stamp.clone(),
                crate::slots::SlotCommand::SetWindow {
                    slot: hbs_plan::SlotKey { tc: 1, sequence: 1 },
                    value: "500".into(),
                },
                cx,
            )
        })
    });
    f.cx.run_until_parked();
    f.cx.read(|cx| {
        assert!(
            matches!(&f.document.read(cx).slot_preview().unwrap().status,
        crate::slots::SlotPreviewStatus::Ready(preview) if preview.cells().len() == 2)
        )
    });
    let plan = snapshot.plan.as_ref().unwrap();
    let directory = f.tree.path("proposal");
    fs::create_dir(&directory).unwrap();
    let workspace = hbs_agent::Workspace::prepare(
        &directory,
        vec![hbs_agent::Attachment {
            id: hbs_agent::AttachmentId(1),
            name: "fake.csv".into(),
            document: plan.document.clone(),
            revision: plan.stamp.revision(),
        }],
    )
    .unwrap();
    fs::write(
        directory.join("fake.csv"),
        format!("# proposal\n{}", plan.document.source()),
    )
    .unwrap();
    let collection = workspace.collect().unwrap();
    let hbs_agent::DocumentResult::Proposal(proposal) = collection.documents[0].result.clone()
    else {
        panic!()
    };
    assert!(matches!(
        f.apply(DocumentCommand::ApplyProposal {
            base: plan.stamp.clone(),
            selected: vec![0],
            proposal: Arc::new(proposal)
        })
        .result,
        AuthoringResult::Rejected(AuthoringError::GeneratedCsvNotEditable)
    ));
    assert!(f.snapshot().source.same_content(&snapshot.source));
    assert_eq!(f.snapshot().stamp, snapshot.stamp);
}

#[test]
fn source_readonly_failure_and_failed_reload_preserve_history_and_baseline() {
    let f = Fixture::new(SOURCE, Some(csv().as_bytes()));
    f.edit(vec![Edit::SetWindow {
        line: f.line(2),
        value: Some("400".into()),
    }]);
    readonly(&f.tree.path("fake.hbtc"), true);
    let result = f.save();
    readonly(&f.tree.path("fake.hbtc"), false);
    assert!(matches!(result.source, Err(SaveError::Failed { .. })));
    assert!(matches!(
        result.csv,
        CsvSave::Skipped(CsvSkip::SourceSaveFailed)
    ));
    assert!(f.snapshot().dirty);
    assert_eq!(
        fs::read(f.tree.path("fake.hbtc")).unwrap(),
        SOURCE.as_bytes()
    );
    let old = f.snapshot();
    f.tree.write("fake.hbtc", [0xff]);
    assert!(matches!(
        f.apply(DocumentCommand::Reload).result,
        AuthoringResult::Reloaded(Err(AuthoringError::File(_)))
    ));
    assert_eq!(old.stamp, f.snapshot().stamp);
    assert!(f.snapshot().can_undo);
    assert!(f.snapshot().source.same_content(&old.source));
    assert_eq!(fs::read(f.tree.path("fake.csv")).unwrap(), csv().as_bytes());
}

#[test]
fn measure_t082_edit_to_plan_10000_lines() {
    let mut source = String::from("tc 1\n  slot 1 window 300\n");
    for _ in 0..9_998 {
        source.push_str("    Fake\n");
    }
    let f = Fixture::new(&source, None);
    assert_eq!(f.snapshot().source.lines().len(), 10_000);
    let command = AuthoringCommand::Edit {
        base: Some(f.snapshot().stamp),
        edits: vec![Edit::SetField {
            line: f.line(5000),
            field: Field::Description,
            value: "changed".into(),
        }],
    };
    let start = Instant::now();
    let receipt = f.apply(command);
    f.cx.run_until_parked();
    let elapsed = start.elapsed();
    assert!(matches!(receipt.result, AuthoringResult::Edited(Ok(_))));
    f.cx.read(|cx| {
        let model = f.document.read(cx).derived().unwrap().read(cx);
        assert_eq!(model.last_freshness(), Some(Freshness::Current));
        assert_eq!(
            model.last_applied().unwrap().stamp,
            f.document.read(cx).snapshot().plan.as_ref().unwrap().stamp
        );
    });
    println!(
        "T082 source edit to plan: lines=10000 source_bytes={} elapsed_ms={:.3}",
        source.len(),
        elapsed.as_secs_f64() * 1000.0
    );
}
