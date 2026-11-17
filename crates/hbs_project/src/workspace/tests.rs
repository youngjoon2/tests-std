// Fatal assertions/fixture creation are intentional in headless contract tests.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use futures::FutureExt;
use gpui::TestAppContext;
use std::{cell::Cell, fs, path::Path, rc::Rc};

struct Tree(PathBuf);
impl Tree {
    fn new() -> Self {
        // SAFETY: CoCreateGuid only fills its owned return value.
        let id = unsafe { windows::Win32::System::Com::CoCreateGuid() }.unwrap();
        let target = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target")
            .canonicalize()
            .unwrap();
        let root = target.join(format!("t064-workspace-{id:?}"));
        fs::create_dir(&root).unwrap();
        fs::write(root.join("가짜 하나.csv"), crate::fixtures::PLAIN_TC).unwrap();
        fs::write(root.join("가짜 둘.csv"), crate::fixtures::MIXED_TC).unwrap();
        Self(root)
    }
    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}
impl Drop for Tree {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }
}

#[test]
fn folder_change_checks_saving_again_and_reconfirms_new_dirty_revisions() {
    use crate::service::DocumentCommand;
    use hbs_doc::{Edit, Span};
    let old = Tree::new();
    let next = Tree::new();
    let cx = TestAppContext::single();
    let workspace = cx.update(|cx| cx.new(|_| Workspace::default()));
    let open = workspace.update(&mut cx.clone(), |w, cx| {
        w.open_path(old.path("가짜 하나.csv"), cx)
    });
    cx.run_until_parked();
    let doc = open.now_or_never().unwrap().unwrap();
    let original = cx.read(|cx| workspace.read(cx).project().unwrap().entity_id());
    let (release, wait) = futures::channel::oneshot::channel();
    drop(cx.read(|cx| doc.read(cx).submit(DocumentCommand::GateSave(wait))));
    let saving = cx.read(|cx| doc.read(cx).submit(DocumentCommand::Save));
    cx.run_until_parked();
    assert!(cx.read(|cx| doc.read(cx).snapshot().saving));
    workspace
        .update(&mut cx.clone(), |w, cx| {
            w.prepare_folder(next.0.clone(), cx)
        })
        .detach();
    cx.run_until_parked();
    cx.read(|cx| {
        let w = workspace.read(cx);
        assert_eq!(w.project().unwrap().entity_id(), original);
        assert!(matches!(&w.folder_change().unwrap().status, FolderStatus::Failed(reason) if reason.contains("저장 중")));
    });
    release.send(()).unwrap();
    cx.run_until_parked();
    assert!(saving.now_or_never().unwrap().is_ok());
    let edit = |text: &str| {
        drop(cx.read(|cx| {
            doc.read(cx).submit(DocumentCommand::Edit {
                base: None,
                edits: vec![Edit::Replace {
                    span: Span { start: 0, end: 0 },
                    text: text.into(),
                }],
            })
        }));
        cx.run_until_parked();
    };
    edit("# first\n");
    workspace
        .update(&mut cx.clone(), |w, cx| {
            w.prepare_folder(next.0.clone(), cx)
        })
        .detach();
    cx.run_until_parked();
    edit("# later\n");
    workspace.update(&mut cx.clone(), |w, cx| w.confirm_folder_change(cx));
    // Decision 1/I9: confirmation cannot discard a revision not yet shown.
    assert_eq!(
        cx.read(|cx| workspace.read(cx).project().unwrap().entity_id()),
        original
    );
    workspace.update(&mut cx.clone(), |w, cx| w.confirm_folder_change(cx));
    assert_ne!(
        cx.read(|cx| workspace.read(cx).project().unwrap().entity_id()),
        original
    );
    assert!(cx.read(|cx| workspace.read(cx).visible().is_none()));
}

#[test]
fn subdirectory_task_keeps_root_publication_and_returns_errors_without_substitutes() {
    let tree = Tree::new();
    fs::create_dir(tree.path("가짜 하위")).unwrap();
    fs::write(tree.path("가짜 하위/one.CSV"), crate::fixtures::PLAIN_TC).unwrap();
    let cx = TestAppContext::single();
    let project = cx.update(|cx| cx.new(|cx| Project::new(tree.0.clone(), cx)));
    let read = project.update(&mut cx.clone(), |p, cx| {
        p.read_subdirectory("가짜 하위".into(), cx)
    });
    cx.run_until_parked();
    let listing = read.now_or_never().unwrap().unwrap();
    assert_eq!(listing.entries.len(), 1);
    assert_eq!(listing.entries[0].name, "one.CSV");
    assert!(cx.read(|cx| project.read(cx).directory().is_none()));
    for path in [
        PathBuf::from(".."),
        tree.0.clone(),
        PathBuf::from("missing"),
    ] {
        let read = project.update(&mut cx.clone(), |p, cx| p.read_subdirectory(path, cx));
        cx.run_until_parked();
        assert!(read.now_or_never().unwrap().is_err());
    }
}

#[test]
fn opens_parent_project_reuses_documents_and_publishes_failures() {
    let tree = Tree::new();
    let cx = TestAppContext::single();
    let workspace = cx.update(|cx| cx.new(|_| Workspace::default()));
    let open = |path| {
        let task = workspace.update(&mut cx.clone(), |w, cx| w.open_path(path, cx));
        cx.run_until_parked();
        task.now_or_never().unwrap()
    };
    let first = open(tree.path("가짜 하나.csv")).unwrap();
    let project = cx.read(|cx| workspace.read(cx).project().unwrap().clone());
    // T064 decisions 3,4: first file's parent is root; identity reuse is T061's.
    assert_eq!(cx.read(|cx| project.read(cx).root().to_path_buf()), tree.0);
    assert_eq!(open(tree.path("가짜 하나.csv")).unwrap(), first);
    let second = open(tree.path("가짜 둘.csv")).unwrap();
    cx.read(|cx| {
        assert_eq!(workspace.read(cx).project(), Some(&project));
        assert_eq!(workspace.read(cx).visible(), Some(&second));
    });
    assert!(open(tree.path("없는 파일.csv")).is_err());
    cx.read(|cx| {
        assert_eq!(workspace.read(cx).visible(), Some(&second));
        assert!(workspace.read(cx).open_error().is_some());
        assert!(!workspace.read(cx).is_opening());
    });
    assert!(matches!(
        open("relative.csv".into()),
        Err(WorkspaceError::AbsoluteFileRequired(_))
    ));
    assert_eq!(cx.read(|cx| project.read(cx).documents().len()), 2);
}

#[test]
fn visible_changes_notify_and_close_clears_even_with_external_handle() {
    let tree = Tree::new();
    let cx = TestAppContext::single();
    let workspace = cx.update(|cx| cx.new(|_| Workspace::default()));
    let notifications = Rc::new(Cell::new(0));
    let count = notifications.clone();
    let _subscription =
        cx.update(|cx| cx.observe(&workspace, move |_, _| count.set(count.get() + 1)));
    let task =
        cx.update(|cx| workspace.update(cx, |w, cx| w.open_path(tree.path("가짜 하나.csv"), cx)));
    cx.run_until_parked();
    let document = task.now_or_never().unwrap().unwrap();
    let before = notifications.get();
    let project = cx.read(|cx| workspace.read(cx).project().unwrap().clone());
    cx.update(|cx| project.update(cx, |p, cx| p.close(&document, cx)));
    cx.run_until_parked();
    // Decision 3: close does not keep a detached visible document alive.
    assert!(cx.read(|cx| workspace.read(cx).visible().is_none()));
    assert!(notifications.get() > before);
    assert_eq!(
        cx.update(|cx| workspace.update(cx, |w, cx| w.show_document(Some(document), cx))),
        Err(WorkspaceError::DocumentNotOpen)
    );
    cx.update(|cx| workspace.update(cx, |w, cx| w.set_project(None, cx)));
    cx.run_until_parked();
    assert!(cx.read(|cx| workspace.read(cx).project().is_none()));
}

#[test]
fn concurrent_open_uses_latest_choice_in_both_completion_orders() {
    // Interface 2 section 11: only the latest request may publish visible/error.
    // Fixed schedules cover BOTH orders. Assert the observed order as well, so a
    // scheduler change cannot silently remove the earlier-request-first case.
    for (seed, expected_order) in [(0, [1, 0]), (1, [0, 1])] {
        let tree = Tree::new();
        let dispatcher = gpui::TestDispatcher::new(seed);
        let cx = TestAppContext::build(dispatcher.clone(), None);
        let workspace = cx.update(|cx| cx.new(|_| Workspace::default()));
        let mut opens = ["가짜 하나.csv", "가짜 둘.csv"].map(|name| {
            cx.update(|cx| workspace.update(cx, |w, cx| w.open_path(tree.path(name), cx)))
        });
        let mut completed = [false; 2];
        let mut order = Vec::new();
        let mut latest = None;
        // Each tick runs queued test work; this never waits on time or polls IO.
        while dispatcher.tick(false) {
            for (index, task) in opens.iter_mut().enumerate() {
                if completed[index] {
                    continue;
                }
                if let Some(result) = task.now_or_never() {
                    completed[index] = true;
                    order.push(index);
                    if index == 0 {
                        assert_eq!(result, Err(WorkspaceError::Superseded), "seed {seed}");
                    } else {
                        latest = Some(result.unwrap());
                    }
                    cx.read(|cx| {
                        let workspace = workspace.read(cx);
                        // An earlier completion neither publishes a document nor
                        // clears a still-pending later request's opening state.
                        assert_eq!(workspace.visible(), latest.as_ref(), "seed {seed}");
                        assert_eq!(workspace.is_opening(), !completed[1], "seed {seed}");
                        assert_eq!(workspace.open_error(), None, "seed {seed}");
                    });
                }
            }
        }
        assert_eq!(order, expected_order, "completion order for seed {seed}");
        cx.read(|cx| {
            assert_eq!(
                latest.unwrap().read(cx).snapshot().document.as_bytes(),
                crate::fixtures::MIXED_TC
            );
        });
    }
}

#[test]
fn invalid_open_and_project_switch_reject_old_completion() {
    let tree = Tree::new();
    let cx = TestAppContext::single();
    let workspace = cx.update(|cx| cx.new(|_| Workspace::default()));
    let second =
        cx.update(|cx| workspace.update(cx, |w, cx| w.open_path(tree.path("가짜 둘.csv"), cx)));
    cx.run_until_parked();
    let second = second.now_or_never().unwrap().unwrap();
    assert_eq!(
        cx.read(|cx| workspace.read(cx).visible().cloned()),
        Some(second.clone())
    );
    let superseded =
        cx.update(|cx| workspace.update(cx, |w, cx| w.open_path(tree.path("가짜 하나.csv"), cx)));
    let invalid =
        cx.update(|cx| workspace.update(cx, |w, cx| w.open_path("relative.csv".into(), cx)));
    cx.run_until_parked();
    assert!(matches!(
        invalid.now_or_never().unwrap(),
        Err(WorkspaceError::AbsoluteFileRequired(_))
    ));
    assert!(matches!(
        superseded.now_or_never().unwrap(),
        Err(WorkspaceError::Superseded)
    ));
    cx.read(|cx| {
        assert_eq!(workspace.read(cx).visible(), Some(&second));
        assert!(matches!(
            workspace.read(cx).open_error(),
            Some(WorkspaceError::AbsoluteFileRequired(_))
        ));
        assert!(!workspace.read(cx).is_opening());
    });
    let old =
        cx.update(|cx| workspace.update(cx, |w, cx| w.open_path(tree.path("가짜 하나.csv"), cx)));
    cx.update(|cx| workspace.update(cx, |w, cx| w.set_project(None, cx)));
    cx.run_until_parked();
    assert!(matches!(
        old.now_or_never().unwrap(),
        Err(WorkspaceError::Superseded)
    ));
    assert!(cx.read(|cx| workspace.read(cx).visible().is_none()));
}
