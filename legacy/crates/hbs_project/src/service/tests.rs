// Assertions and fixture construction are intentionally fatal in these headless tests.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use gpui::TestAppContext;
use hbs_doc::{Column, Span};
use std::{cell::RefCell, fs, future::Future, path::Path, rc::Rc, time::Duration};

mod derived_integration;
mod slot_commands;

#[test]
fn catalog_reader_preserves_supplied_arc_and_absence() {
    use hbs_catalog::{Command, Evidence, Knowledge, Versions};
    let cx = TestAppContext::single();
    let project = cx.update(|cx| cx.new(|cx| Project::new(PathBuf::from("fake"), cx)));
    let catalog = Arc::new(Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        vec![Command::new("FakeCommand", Evidence::Confirmed)],
    ));
    // T105 decision 3: read the exact supplied Arc, not a reconstructed catalog.
    cx.read(|cx| assert!(project.read(cx).catalog().is_none()));
    cx.update(|cx| {
        project.update(cx, |project, cx| {
            project.set_catalog(Some(catalog.clone()), cx);
            assert!(Arc::ptr_eq(project.catalog().unwrap(), &catalog));
            project.set_catalog(None, cx);
            assert!(project.catalog().is_none());
        });
    });
}

struct Tree {
    root: PathBuf,
}
impl Tree {
    fn new(bytes: &[u8]) -> Self {
        // SAFETY: CoCreateGuid owns the output; no COM initialization is required.
        let id = unsafe { windows::Win32::System::Com::CoCreateGuid() }.unwrap();
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target")
            .canonicalize()
            .unwrap()
            .join(format!("t061-services-{id:?}"));
        fs::create_dir(&root).unwrap();
        fs::write(root.join("가짜 문서.csv"), bytes).unwrap();
        Self { root }
    }
    fn path(&self) -> PathBuf {
        self.root.join("가짜 문서.csv")
    }
}
impl Drop for Tree {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            fs::remove_dir_all(&self.root).unwrap();
        }
    }
}

fn ready<T>(cx: &TestAppContext, future: impl Future<Output = T>) -> T {
    cx.run_until_parked();
    future
        .now_or_never()
        .expect("operation must finish without wall clock waiting")
}
fn project(cx: &TestAppContext, tree: &Tree) -> Entity<Project> {
    cx.update(|cx| cx.new(|cx| Project::new(tree.root.clone(), cx)))
}
fn open(cx: &TestAppContext, project: &Entity<Project>, path: PathBuf) -> Entity<OpenDocument> {
    let task = cx.update(|cx| project.update(cx, |project, cx| project.open(path, cx)));
    ready(cx, task).unwrap()
}
fn snapshot(cx: &TestAppContext, doc: &Entity<OpenDocument>) -> DocumentSnapshot {
    cx.read(|cx| doc.read(cx).snapshot().clone())
}
fn send(cx: &TestAppContext, doc: &Entity<OpenDocument>, command: DocumentCommand) -> Operation {
    cx.read(|cx| doc.read(cx).submit(command))
}
fn apply(
    cx: &TestAppContext,
    doc: &Entity<OpenDocument>,
    command: DocumentCommand,
) -> Arc<OperationReceipt> {
    ready(cx, send(cx, doc, command)).unwrap()
}
fn prepend(text: &str) -> DocumentCommand {
    DocumentCommand::Edit {
        base: None,
        edits: vec![Edit::Replace {
            span: Span { start: 0, end: 0 },
            text: text.into(),
        }],
    }
}

#[test]
fn open_preserves_bytes_deduplicates_identity_and_reports_read_failures() {
    let tree = Tree::new(crate::fixtures::MIXED_TC);
    let cx = TestAppContext::single();
    let project = project(&cx, &tree);
    let first_task = cx.update(|cx| project.update(cx, |p, cx| p.open(tree.path(), cx)));
    let alias = tree.root.join("alias.csv");
    fs::hard_link(tree.path(), &alias).unwrap();
    let second_task = cx.update(|cx| project.update(cx, |p, cx| p.open(alias, cx)));
    let first = ready(&cx, first_task).unwrap();
    let second = ready(&cx, second_task).unwrap();
    // T061 decisions 2,10 / DOC-1: identity rather than path; raw bytes unchanged.
    assert_eq!(first, second);
    assert_eq!(
        snapshot(&cx, &first).document.as_bytes(),
        crate::fixtures::MIXED_TC
    );
    let upper = PathBuf::from(tree.path().to_string_lossy().to_uppercase());
    assert_eq!(first, open(&cx, &project, upper));
    fs::write(tree.root.join("bad.csv"), [0xff, 0xfe, 0]).unwrap();
    for path in ["bad.csv", "missing.csv"] {
        let task = cx.update(|cx| project.update(cx, |p, cx| p.open(path.into(), cx)));
        assert!(matches!(ready(&cx, task), Err(ServiceError::File(_))));
    }
    assert_eq!(cx.read(|cx| project.read(cx).documents().len()), 1);
}

#[test]
fn queued_edits_failures_history_and_notifications_keep_request_order() {
    let tree = Tree::new(crate::fixtures::PLAIN_TC);
    let cx = TestAppContext::single();
    let project = project(&cx, &tree);
    let doc = open(&cx, &project, tree.path());
    let original = snapshot(&cx, &doc);
    let events = Rc::new(RefCell::new(Vec::new()));
    let log = events.clone();
    let _subscription = cx.update(|cx| {
        cx.subscribe(&doc, move |_, event: &DocumentEvent, _| {
            log.borrow_mut().push(event.0.clone());
        })
    });
    let (release, wait) = oneshot::channel();
    let paused = send(&cx, &doc, DocumentCommand::Pause(wait));
    let first = send(&cx, &doc, prepend("# first\n"));
    let failed = send(
        &cx,
        &doc,
        DocumentCommand::Edit {
            base: None,
            edits: vec![Edit::Replace {
                span: Span {
                    start: usize::MAX,
                    end: usize::MAX,
                },
                text: "bad".into(),
            }],
        },
    );
    let second = send(&cx, &doc, prepend("# second\n"));
    cx.run_until_parked();
    assert_eq!(snapshot(&cx, &doc).stamp, original.stamp);
    release.send(()).unwrap();
    ready(&cx, paused).unwrap();
    let first = ready(&cx, first).unwrap();
    let failed = ready(&cx, failed).unwrap();
    let second = ready(&cx, second).unwrap();
    // v2 decision 3: FIFO, failure preserves revision and does not stop later work.
    assert!(matches!(
        failed.result,
        OperationResult::Edited(Err(ServiceError::Edit(_)))
    ));
    assert_eq!(failed.current, first.current);
    assert_ne!(first.current, second.current);
    assert!(
        snapshot(&cx, &doc)
            .document
            .source()
            .starts_with("# second\n# first\n")
    );
    assert!(
        events
            .borrow()
            .iter()
            .any(|event| event.current == first.current)
    );
    assert!(
        events
            .borrow()
            .iter()
            .any(|event| event.current == second.current)
    );
    apply(&cx, &doc, DocumentCommand::Undo);
    apply(&cx, &doc, DocumentCommand::Undo);
    let restored = snapshot(&cx, &doc);
    assert!(!restored.dirty); // Decision 4: content equality, not revision equality.
    assert_eq!(restored.document.as_bytes(), original.document.as_bytes());
    assert_eq!(original.stamp.freshness(&restored.stamp), Freshness::Stale);
    apply(&cx, &doc, DocumentCommand::Redo);
    assert!(snapshot(&cx, &doc).dirty);
    let stale = apply(
        &cx,
        &doc,
        DocumentCommand::Edit {
            base: Some(original.stamp),
            edits: vec![],
        },
    );
    assert!(matches!(
        stale.result,
        OperationResult::Edited(Err(ServiceError::Stale { .. }))
    ));
    // I9: advancing the deterministic executor's clock never triggers saving.
    cx.executor().advance_clock(Duration::from_secs(3600));
    cx.run_until_parked();
    assert_eq!(fs::read(tree.path()).unwrap(), crate::fixtures::PLAIN_TC);
}

#[test]
fn raw_form_and_proposal_share_one_history_and_reload_invalidates_the_proposal() {
    let tree = Tree::new(crate::fixtures::PLAIN_TC);
    let cx = TestAppContext::single();
    let project = project(&cx, &tree);
    let doc = open(&cx, &project, tree.path());
    let original = snapshot(&cx, &doc);
    apply(&cx, &doc, prepend("# raw\n"));
    let row = snapshot(&cx, &doc).document.rows()[0].id;
    let receipt = apply(
        &cx,
        &doc,
        DocumentCommand::Edit {
            base: None,
            edits: vec![Edit::SetCell {
                row,
                column: Column::Description,
                value: "form value".into(),
            }],
        },
    );
    assert!(matches!(
        receipt.result,
        OperationResult::Edited(Ok(EditOutcome { changed: true, .. }))
    ));
    let base = snapshot(&cx, &doc);
    let workspace_path = tree.root.join("proposal");
    fs::create_dir(&workspace_path).unwrap();
    let workspace = hbs_agent::Workspace::prepare(
        &workspace_path,
        vec![hbs_agent::Attachment {
            id: hbs_agent::AttachmentId(1),
            name: "fake.csv".into(),
            document: base.document.clone(),
            revision: base.stamp.revision(),
        }],
    )
    .unwrap();
    fs::write(
        workspace_path.join("fake.csv"),
        format!("# proposal\n{}", base.document.source()),
    )
    .unwrap();
    let collection = workspace.collect().unwrap();
    let hbs_agent::DocumentResult::Proposal(proposal) = collection.documents[0].result.clone()
    else {
        panic!("proposal missing")
    };
    let proposal = Arc::new(proposal);
    let selected = (0..proposal.diff().changes().len()).collect();
    let applied = apply(
        &cx,
        &doc,
        DocumentCommand::ApplyProposal {
            base: base.stamp.clone(),
            proposal: proposal.clone(),
            selected,
        },
    );
    assert!(matches!(
        applied.result,
        OperationResult::Edited(Ok(EditOutcome { changed: true, .. }))
    ));
    // Decision 3: each action, including proposal acceptance, is exactly one history step.
    for _ in 0..3 {
        apply(&cx, &doc, DocumentCommand::Undo);
    }
    assert_eq!(
        snapshot(&cx, &doc).document.as_bytes(),
        original.document.as_bytes()
    );
    assert!(!snapshot(&cx, &doc).dirty);
    apply(&cx, &doc, DocumentCommand::Reload);
    assert!(!snapshot(&cx, &doc).can_undo);
    assert_ne!(
        snapshot(&cx, &doc).stamp.editor_id(),
        original.stamp.editor_id()
    );
    let stale = apply(
        &cx,
        &doc,
        DocumentCommand::ApplyProposal {
            base: base.stamp,
            proposal,
            selected: vec![],
        },
    );
    assert!(matches!(
        stale.result,
        OperationResult::Edited(Err(ServiceError::Stale { .. }))
    ));
    hbs_agent::Workspace::cleanup(&workspace_path).unwrap();
}

#[test]
fn save_snapshot_allows_edits_and_rejects_overlapping_save_or_reload() {
    let tree = Tree::new(crate::fixtures::PLAIN_TC);
    let cx = TestAppContext::single();
    let project = project(&cx, &tree);
    let doc = open(&cx, &project, tree.path());
    let edit = send(&cx, &doc, prepend("# saved\n"));
    let (release, wait) = oneshot::channel();
    let gate = send(&cx, &doc, DocumentCommand::GateSave(wait));
    let saving = send(&cx, &doc, DocumentCommand::Save);
    ready(&cx, edit).unwrap();
    ready(&cx, gate).unwrap();
    let saved_input = snapshot(&cx, &doc);
    assert!(saved_input.saving);
    apply(&cx, &doc, prepend("# remains dirty\n"));
    for command in [DocumentCommand::Save, DocumentCommand::Reload] {
        assert!(matches!(
            apply(&cx, &doc, command).result,
            OperationResult::Rejected(ServiceError::SaveInProgress)
        ));
    }
    release.send(()).unwrap();
    let saved = ready(&cx, saving).unwrap();
    // Decision 4 / v2 ordering: save captures preceding edits; later ones remain dirty.
    assert!(matches!(saved.result, OperationResult::Saved(Ok(_))));
    assert_eq!(saved.source, saved_input.stamp);
    assert_ne!(saved.current, saved.source);
    assert_eq!(
        fs::read(tree.path()).unwrap(),
        saved_input.document.as_bytes()
    );
    assert!(snapshot(&cx, &doc).dirty);
    apply(&cx, &doc, DocumentCommand::Undo);
    assert!(!snapshot(&cx, &doc).dirty);
    // ReplaceFile changes file identity; reopening its name still deduplicates.
    assert_eq!(doc, open(&cx, &project, tree.path()));
}

#[test]
fn explicit_disk_detection_conflict_failure_and_reload_preserve_state() {
    let tree = Tree::new(crate::fixtures::PLAIN_TC);
    let cx = TestAppContext::single();
    let project = project(&cx, &tree);
    let doc = open(&cx, &project, tree.path());
    apply(&cx, &doc, prepend("# local\n"));
    let local = snapshot(&cx, &doc);
    fs::write(tree.path(), "# external\n").unwrap();
    cx.run_until_parked();
    assert!(cx.read(|cx| doc.read(cx).disk_observation().is_none()));
    let detected = apply(&cx, &doc, DocumentCommand::DetectChange);
    assert!(matches!(
        detected.result,
        OperationResult::Detected(Detection::Changed(_))
    ));
    assert_eq!(snapshot(&cx, &doc).stamp, local.stamp); // Decision 5: no automatic reload.
    let conflict = apply(&cx, &doc, DocumentCommand::Save);
    assert!(matches!(
        conflict.result,
        OperationResult::Saved(Err(SaveError::Conflict { .. }))
    ));
    assert!(snapshot(&cx, &doc).dirty);
    let reloaded = apply(&cx, &doc, DocumentCommand::Reload);
    assert!(matches!(reloaded.result, OperationResult::Reloaded(Ok(()))));
    let current = snapshot(&cx, &doc);
    assert_eq!(current.document.source(), "# external\n");
    assert!(!current.dirty);
    assert!(!current.can_undo);
    assert_eq!(local.stamp.freshness(&current.stamp), Freshness::Stale);
    fs::write(tree.path(), [0xff]).unwrap();
    assert!(matches!(
        apply(&cx, &doc, DocumentCommand::Reload).result,
        OperationResult::Reloaded(Err(_))
    ));
    assert_eq!(snapshot(&cx, &doc).stamp, current.stamp);
    fs::write(tree.path(), current.document.as_bytes()).unwrap();
    apply(&cx, &doc, prepend("# dirty\n"));
    let alias = tree.root.join("hardlink.csv");
    fs::hard_link(tree.path(), alias).unwrap();
    let failed = apply(&cx, &doc, DocumentCommand::Save);
    assert!(matches!(
        failed.result,
        OperationResult::Saved(Err(SaveError::Failed { .. }))
    ));
    assert!(snapshot(&cx, &doc).dirty);
    assert_eq!(fs::read(tree.path()).unwrap(), current.document.as_bytes());
}

#[test]
fn dropping_document_cancels_queued_work_without_leaving_worker_tasks() {
    let tree = Tree::new(crate::fixtures::PLAIN_TC);
    let cx = TestAppContext::single();
    let project = project(&cx, &tree);
    let doc = open(&cx, &project, tree.path());
    let (release, wait) = oneshot::channel();
    let paused = send(&cx, &doc, DocumentCommand::Pause(wait));
    let edit = send(&cx, &doc, prepend("# never applied\n"));
    cx.run_until_parked();
    cx.update(|cx| project.update(cx, |p, cx| p.close(&doc, cx)));
    cx.update(|_| drop(doc));
    cx.run_until_parked();
    assert!(release.send(()).is_err());
    assert!(matches!(ready(&cx, paused), Err(ServiceError::Closed)));
    assert!(matches!(ready(&cx, edit), Err(ServiceError::Closed)));
    assert_eq!(fs::read(tree.path()).unwrap(), crate::fixtures::PLAIN_TC);
}

#[test]
fn project_run_open_is_owned_once_and_waiter_cancellation_does_not_abandon_it() {
    let tree = Tree::new(crate::fixtures::PLAIN_TC);
    let cx = TestAppContext::single();
    let project = project(&cx, &tree);
    // Decision 11: opening starts the service lifetime, without connecting or remote requests.
    let initial = cx.update(|cx| project.update(cx, |p, cx| p.open_run(None, cx)));
    let duplicate = cx.update(|cx| project.update(cx, |p, cx| p.open_run(None, cx)));
    drop(initial);
    assert!(matches!(
        ready(&cx, duplicate),
        Err(ServiceError::RunOpening)
    ));
    let owned = cx.read(|cx| project.read(cx).run().cloned()).unwrap();
    let repeated = cx.update(|cx| project.update(cx, |p, cx| p.open_run(None, cx)));
    assert_eq!(ready(&cx, repeated).unwrap(), owned);
    // Missing state directory remains a visible storage error, never a default directory.
    assert!(cx.read(|cx| owned.read(cx).snapshot().storage_error.is_some()));
}

#[test]
fn concurrent_open_and_own_file_replacement_keep_one_document_in_both_orders() {
    let tree = Tree::new(crate::fixtures::PLAIN_TC);
    let cx = TestAppContext::single();
    let project = project(&cx, &tree);
    let doc = open(&cx, &project, tree.path());
    apply(&cx, &doc, prepend("# before first save\n"));
    let (started, read_started) = oneshot::channel();
    let (release, paused) = oneshot::channel();
    cx.update(|cx| project.update(cx, |p, _| p.next_open_pause = Some((started, paused))));
    let mut opening = cx.update(|cx| project.update(cx, |p, cx| p.open(tree.path(), cx)));
    ready(&cx, read_started).unwrap();
    assert!((&mut opening).now_or_never().is_none());
    let saving = send(&cx, &doc, DocumentCommand::Save);
    cx.run_until_parked();
    assert!(snapshot(&cx, &doc).saving);
    apply(&cx, &doc, prepend("# edit while opening and saving\n"));
    release.send(()).unwrap();
    // Decision 2: open of the old identity publishes before our replacement can begin.
    assert_eq!(ready(&cx, opening).unwrap(), doc);
    assert!(matches!(
        ready(&cx, saving).unwrap().result,
        OperationResult::Saved(Ok(_))
    ));
    assert!(snapshot(&cx, &doc).dirty);

    let (release, paused) = oneshot::channel();
    apply(&cx, &doc, DocumentCommand::GateSave(paused));
    let saving = send(&cx, &doc, DocumentCommand::Save);
    cx.run_until_parked();
    let mut opening = cx.update(|cx| project.update(cx, |p, cx| p.open(tree.path(), cx)));
    cx.run_until_parked();
    assert!((&mut opening).now_or_never().is_none());
    release.send(()).unwrap();
    // Reverse ordering: the new identity is published before the subsequent open reads it.
    assert!(matches!(
        ready(&cx, saving).unwrap().result,
        OperationResult::Saved(Ok(_))
    ));
    assert_eq!(ready(&cx, opening).unwrap(), doc);
    assert_eq!(cx.read(|cx| project.read(cx).documents().len()), 1);
}
