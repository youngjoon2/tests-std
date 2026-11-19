// T047 fixtures are synthetic and confined to a freshly reserved target child.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::{attack_tests::reparse, race_tests::with_hook, *};
use crate::{AttachmentId, DocumentResult, ResyncErrorKind, Workspace};
use hbs_doc::{Document, Edit, Editor, Span};
use std::cell::{Cell, RefCell};
use std::os::windows::fs::{OpenOptionsExt, symlink_file};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

const OUTSIDE: &[u8] = b"fake external bytes";
static NEXT: AtomicU64 = AtomicU64::new(0);

struct Tree {
    base: PathBuf,
    root: PathBuf,
    outside: PathBuf,
}
impl Tree {
    fn new() -> Self {
        let target =
            fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target")).unwrap();
        // TS-12: only successful exclusive directory creation establishes ownership.
        // A stale/colliding tree is never opened or reused, even after PID reuse.
        let base = loop {
            let candidate = target.join(format!(
                "t047-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&candidate) {
                Ok(()) => break candidate,
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("reserve test tree: {e}"),
            }
        };
        let root = base.join("a/b/작업 공간 😀");
        fs::create_dir_all(&root).unwrap();
        let outside = base.join("other");
        fs::create_dir(&outside).unwrap();
        fs::write(outside.join("sentinel"), OUTSIDE).unwrap();
        Self {
            base,
            root,
            outside,
        }
    }
    fn verify(&self) {
        assert_eq!(fs::read(self.outside.join("sentinel")).unwrap(), OUTSIDE);
        assert_eq!(fs::read_dir(&self.outside).unwrap().count(), 1);
    }
    fn prepare(&self) -> Workspace {
        Workspace::prepare(
            &self.root,
            vec![attachment(1, "fake.csv", &editor("# old\n"))],
        )
        .unwrap()
    }
    fn finish(self) {
        self.verify();
        Workspace::cleanup(&self.root).unwrap();
        self.verify();
        fs::remove_file(self.outside.join("sentinel")).unwrap();
        fs::remove_dir(&self.outside).unwrap();
        fs::remove_dir(self.base.join("a/b")).unwrap();
        fs::remove_dir(self.base.join("a")).unwrap();
        fs::remove_dir(&self.base).unwrap();
        assert!(!self.base.exists());
    }
}
fn editor(text: &str) -> Editor {
    Editor::new(Document::from_text(text))
}
fn attachment(id: u64, name: &str, editor: &Editor) -> Attachment {
    Attachment {
        id: AttachmentId(id),
        name: name.into(),
        document: editor.snapshot(),
        revision: editor.revision(),
    }
}

fn file_symlink_fixture(target: impl AsRef<Path>, link: impl AsRef<Path>) {
    let target = target.as_ref();
    let link = link.as_ref();
    // T047 r3 decision 1: missing symlink permission is a setup failure, not a skip.
    // https://doc.rust-lang.org/std/os/windows/fs/fn.symlink_file.html#limitations
    symlink_file(target, link).unwrap_or_else(|error| {
        panic!(
            "file symlink fixture setup failed: Windows symlink creation requires permission \
             (Developer Mode, SeCreateSymbolicLinkPrivilege, or administrator context); \
             {} -> {}; OS error: {error:?}",
            link.display(),
            target.display(),
        )
    });
}

#[test]
fn resync_exact_bytes_revision_add_remove_rename_and_extras() {
    let tree = Tree::new();
    let mut workspace = tree.prepare();
    fs::write(tree.root.join("fake.csv"), b"agent changed").unwrap();
    fs::write(tree.root.join("extra.bin"), [0xff, 0, 3]).unwrap();
    fs::create_dir(tree.root.join("extra-dir")).unwrap();
    fs::write(tree.root.join("extra-dir/child"), b"fake extra").unwrap();
    fs::create_dir(tree.root.join("extra-link")).unwrap();
    reparse(&tree.root.join("extra-link"), Some(&tree.outside));
    let before = workspace.collect().unwrap().extras;
    let marker = fs::read(tree.root.join(WORKSPACE_MARKER)).unwrap();
    let mut current = editor("# old\n");
    current
        .apply(&[Edit::Replace {
            span: Span { start: 0, end: 6 },
            text: "\u{feff}# 새 값\r\n# mixed\n# no newline".into(),
        }])
        .unwrap();
    let attachments = vec![
        attachment(1, "fake.csv", &current),
        attachment(2, "한글 공백 😀.csv", &current),
    ];
    let report = workspace.resync(attachments).unwrap();
    // T047 AC1/I1: no normalization; the unsaved current bytes and revision win.
    assert!(report.documents.iter().all(|d| d.result.is_ok()));
    assert!(report.retired.is_empty());
    for name in ["fake.csv", "한글 공백 😀.csv"] {
        assert_eq!(
            fs::read(tree.root.join(name)).unwrap(),
            current.document().as_bytes()
        );
        assert!(!is_link(
            &fs::symlink_metadata(tree.root.join(name)).unwrap()
        ));
    }
    let collection = workspace.collect().unwrap();
    for doc in &collection.documents {
        assert_eq!(doc.base_revision, current.revision());
        assert!(matches!(doc.result, DocumentResult::Unchanged));
    }
    // AC5: names, kinds, sizes AND bytes of unrelated entries are unchanged.
    assert_eq!(collection.extras, before);
    assert_eq!(fs::read(tree.root.join("extra.bin")).unwrap(), [0xff, 0, 3]);
    assert_eq!(
        fs::read(tree.root.join("extra-dir/child")).unwrap(),
        b"fake extra"
    );
    assert!(is_link(
        &fs::symlink_metadata(tree.root.join("extra-link")).unwrap()
    ));
    assert_eq!(fs::read(tree.root.join(WORKSPACE_MARKER)).unwrap(), marker);
    fs::write(tree.root.join("fake.csv"), b"# next agent result\n").unwrap();
    let collection = workspace.collect().unwrap();
    let DocumentResult::Proposal(proposal) = &collection.documents[0].result else {
        panic!("proposal expected")
    };
    assert_eq!(proposal.base_revision(), current.revision());
    let old = current.document().as_bytes().to_vec();
    let selected: Vec<_> = (0..proposal.diff().changes().len()).collect();
    proposal.apply(&mut current, &selected).unwrap();
    assert_eq!(current.document().as_bytes(), b"# next agent result\n");
    current.undo().unwrap();
    assert_eq!(current.document().as_bytes(), old);
    // AC2: rename the first document and detach the second; every old name has a result.
    let report = workspace
        .resync(vec![attachment(1, "renamed.csv", &current)])
        .unwrap();
    assert!(report.documents[0].result.is_ok());
    assert_eq!(report.retired.len(), 2);
    assert!(report.retired.iter().all(|d| d.result.is_ok()));
    assert!(!tree.root.join("fake.csv").exists());
    assert!(!tree.root.join("한글 공백 😀.csv").exists());
    tree.finish();
}

#[test]
fn resync_validation_and_ownership_fail_before_any_mutation() {
    let tree = Tree::new();
    let mut workspace = tree.prepare();
    let e = editor("# new");
    let a = |id, name| attachment(id, name, &e);
    let cases = vec![
        vec![a(2, "../escape")],
        vec![a(2, "CON.csv")],
        vec![a(2, WORKSPACE_MARKER)],
        vec![a(2, "a.csv"), a(3, "A.csv")],
        vec![a(2, "a.csv"), a(2, "b.csv")],
        vec![a(2, "ß.csv"), a(3, "SS.csv")],
    ];
    for input in cases {
        // AC3: even the omitted old name survives an invalid request.
        assert!(workspace.resync(input).is_err());
        assert_eq!(fs::read(tree.root.join("fake.csv")).unwrap(), b"# old\n");
        assert_eq!(fs::read_dir(&tree.root).unwrap().count(), 2);
        assert_eq!(workspace.collect().unwrap().documents.len(), 1);
    }
    let marker = tree.root.join(WORKSPACE_MARKER);
    let original = fs::read(&marker).unwrap();
    fs::remove_file(&marker).unwrap();
    assert!(workspace.resync(vec![]).is_err());
    fs::write(&marker, b"fake invalid marker").unwrap();
    assert_eq!(
        workspace.resync(vec![]).unwrap_err().kind,
        WorkspaceErrorKind::NotOwned
    );
    fs::remove_file(&marker).unwrap();
    file_symlink_fixture(tree.outside.join("sentinel"), &marker);
    assert_eq!(
        workspace.resync(vec![]).unwrap_err().kind,
        WorkspaceErrorKind::Link
    );
    fs::remove_file(&marker).unwrap();
    fs::write(&marker, &original).unwrap();
    let parked = tree.base.join("a/b/parked");
    fs::rename(&tree.root, &parked).unwrap();
    fs::create_dir(&tree.root).unwrap();
    reparse(&tree.root, Some(&tree.outside));
    assert_eq!(
        workspace.resync(vec![]).unwrap_err().kind,
        WorkspaceErrorKind::Link
    );
    reparse(&tree.root, None);
    fs::write(&marker, original).unwrap();
    fs::write(tree.root.join("fake.csv"), b"replacement bytes").unwrap();
    // AC4: a copied marker at the identical path cannot authorize a different root.
    assert_eq!(
        workspace.resync(vec![]).unwrap_err().kind,
        WorkspaceErrorKind::NotOwned
    );
    assert_eq!(
        fs::read(tree.root.join("fake.csv")).unwrap(),
        b"replacement bytes"
    );
    fs::remove_file(tree.root.join("fake.csv")).unwrap();
    fs::remove_file(marker).unwrap();
    fs::remove_dir(&tree.root).unwrap();
    fs::rename(parked, &tree.root).unwrap();
    assert_eq!(fs::read(tree.root.join("fake.csv")).unwrap(), b"# old\n");
    tree.finish();
}

#[test]
fn resync_slot_types_keep_external_bytes_and_reject_owned_content() {
    for form in [
        "hardlink",
        "symlink",
        "junction",
        "directory",
        "new-file",
        "new-hardlink",
        "new-link",
    ] {
        let tree = Tree::new();
        let mut workspace = tree.prepare();
        let path = tree.root.join("fake.csv");
        let is_new = form.starts_with("new-");
        if is_new {
            workspace.resync(vec![]).unwrap();
        } else {
            fs::remove_file(&path).unwrap();
        }
        match form {
            "hardlink" | "new-hardlink" => {
                fs::hard_link(tree.outside.join("sentinel"), &path).unwrap()
            }
            "symlink" => file_symlink_fixture(tree.outside.join("sentinel"), &path),
            "junction" | "new-link" => {
                fs::create_dir(&path).unwrap();
                reparse(&path, Some(&tree.outside));
            }
            "directory" => {
                fs::create_dir(&path).unwrap();
                fs::write(path.join("child"), b"agent child").unwrap();
            }
            _ => fs::write(&path, b"agent created").unwrap(),
        }
        let report = workspace
            .resync(vec![attachment(1, "fake.csv", &editor("# current"))])
            .unwrap();
        // Decisions 2/3/9/10: remove only a known name or a link; never overwrite.
        match form {
            "directory" => {
                assert_eq!(
                    report.documents[0].result.as_ref().unwrap_err().kind,
                    ResyncErrorKind::Directory
                );
                assert_eq!(fs::read(path.join("child")).unwrap(), b"agent child");
                assert!(workspace.collect().unwrap().documents.is_empty());
            }
            "new-file" | "new-hardlink" => {
                assert_eq!(
                    report.documents[0].result.as_ref().unwrap_err().kind,
                    ResyncErrorKind::Occupied
                );
                assert_eq!(
                    fs::read(&path).unwrap(),
                    if form == "new-file" {
                        b"agent created".as_slice()
                    } else {
                        OUTSIDE
                    }
                );
                assert!(workspace.collect().unwrap().documents.is_empty());
            }
            _ => {
                assert!(report.documents[0].result.is_ok(), "{form}: {report:?}");
                assert_eq!(fs::read(&path).unwrap(), b"# current");
                assert!(!is_link(&fs::symlink_metadata(&path).unwrap()));
            }
        }
        tree.finish();
    }
}

#[test]
fn resync_retire_links_folders_and_failed_baseline_recovery() {
    let tree = Tree::new();
    let e = editor("# fake");
    let mut workspace = Workspace::prepare(
        &tree.root,
        vec![
            attachment(1, "link", &e),
            attachment(2, "dir", &e),
            attachment(3, "locked", &e),
        ],
    )
    .unwrap();
    fs::remove_file(tree.root.join("link")).unwrap();
    file_symlink_fixture(tree.outside.join("sentinel"), tree.root.join("link"));
    fs::remove_file(tree.root.join("dir")).unwrap();
    fs::create_dir(tree.root.join("dir")).unwrap();
    fs::write(tree.root.join("dir/child"), b"fake child").unwrap();
    let locked = OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(tree.root.join("locked"))
        .unwrap();
    let report = workspace
        .resync(vec![attachment(3, "locked", &editor("# next"))])
        .unwrap();
    // Decisions 4/7 and AC14: failed current attachments have no collectable baseline.
    assert!(report.retired[0].result.is_ok());
    assert_eq!(
        report.retired[1].result.as_ref().unwrap_err().kind,
        ResyncErrorKind::Directory
    );
    let failure = report.documents[0].result.as_ref().unwrap_err();
    assert_eq!(failure.path, tree.root.join("locked"));
    assert!(
        matches!(&failure.kind, ResyncErrorKind::Workspace(WorkspaceErrorKind::Io(e)) if e.raw_os_error == Some(32) && !e.message.is_empty())
    );
    assert!(!tree.root.join("link").exists());
    assert_eq!(
        fs::read(tree.root.join("dir/child")).unwrap(),
        b"fake child"
    );
    assert!(workspace.collect().unwrap().documents.is_empty());
    drop(locked);
    assert_eq!(fs::read(tree.root.join("locked")).unwrap(), b"# fake");
    // Explicit next call can recover an owned failed slot, without treating agent
    // bytes as a baseline. The unresolved retired folder is still reported.
    let report = workspace
        .resync(vec![attachment(3, "locked", &editor("# recovered"))])
        .unwrap();
    assert!(report.documents[0].result.is_ok());
    assert_eq!(report.retired.len(), 1);
    assert!(report.retired[0].result.is_err());
    assert!(matches!(
        workspace.collect().unwrap().documents[0].result,
        DocumentResult::Unchanged
    ));
    tree.finish();
}

#[test]
fn resync_prior_turn_outward_alias_keeps_previous_bytes() {
    let tree = Tree::new();
    let mut workspace = tree.prepare();
    let path = tree.root.join("fake.csv");
    let alias = tree.outside.join("prior-turn.csv");
    fs::hard_link(&path, &alias).unwrap();
    let previous = fs::read(&alias).unwrap();
    let next = editor("\u{feff}# next turn\r\n# exact\n# end");
    let report = workspace
        .resync(vec![attachment(1, "fake.csv", &next)])
        .unwrap();
    // r2 decision 13 / AC20: the previously published file becomes an existing
    // outside file. Only its inside name is removed; its data is never written.
    assert!(report.documents[0].result.is_ok());
    assert_eq!(fs::read(&alias).unwrap(), previous);
    assert_eq!(fs::read(&path).unwrap(), next.document().as_bytes());
    assert!(fs::symlink_metadata(&path).unwrap().is_file());
    assert!(!is_link(&fs::symlink_metadata(&path).unwrap()));
    let mut contents = OpenOptions::new().append(true).open(&path).unwrap();
    contents.write_all(b"# later agent edit").unwrap();
    drop(contents);
    assert_eq!(fs::read(&alias).unwrap(), previous);
    fs::remove_file(alias).unwrap();
    tree.finish();
}

#[test]
fn resync_retiring_each_slot_type_preserves_targets_and_folder_contents() {
    for form in [
        "file", "hardlink", "symlink", "junction", "folder", "absent",
    ] {
        let tree = Tree::new();
        let mut workspace = tree.prepare();
        let path = tree.root.join("fake.csv");
        fs::remove_file(&path).unwrap();
        match form {
            "file" => fs::write(&path, b"agent edit").unwrap(),
            "hardlink" => fs::hard_link(tree.outside.join("sentinel"), &path).unwrap(),
            "symlink" => file_symlink_fixture(tree.outside.join("sentinel"), &path),
            "junction" => {
                fs::create_dir(&path).unwrap();
                reparse(&path, Some(&tree.outside));
            }
            "folder" => {
                fs::create_dir(&path).unwrap();
                fs::write(path.join("child"), b"agent child").unwrap();
            }
            _ => {}
        }
        let report = workspace.resync(vec![]).unwrap();
        // Decision 4 / AC10: absent counts as retired; a folder is never emptied.
        assert!(report.documents.is_empty());
        assert_eq!(report.retired.len(), 1);
        assert_eq!(report.retired[0].id, AttachmentId(1));
        if form == "folder" {
            assert_eq!(
                report.retired[0].result.as_ref().unwrap_err().kind,
                ResyncErrorKind::Directory
            );
            assert_eq!(fs::read(path.join("child")).unwrap(), b"agent child");
        } else {
            assert!(report.retired[0].result.is_ok(), "{form}: {report:?}");
            assert!(
                matches!(fs::symlink_metadata(&path), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
            );
        }
        assert!(workspace.collect().unwrap().documents.is_empty());
        tree.finish();
    }
}

#[test]
fn resync_write_failure_excludes_failed_baseline_and_continues_other_documents() {
    let tree = Tree::new();
    let mut workspace = tree.prepare();
    let retained = Rc::new(RefCell::new(None::<File>));
    let capture = retained.clone();
    let hits = Rc::new(Cell::new(0));
    let observed = hits.clone();
    let report = with_hook(
        move |point, path| {
            if point != "resync_created" || path.file_name() != Some(OsStr::new("new.csv")) {
                return;
            }
            observed.set(observed.get() + 1);
            let lock = OpenOptions::new()
                .read(true)
                .share_mode(7)
                .open(path)
                .unwrap();
            // std::File::try_lock uses LockFileEx on Windows. A real byte-range lock
            // makes the product WriteFile fail; no fake product IO error is injected.
            // https://doc.rust-lang.org/std/fs/struct.File.html#method.try_lock
            lock.try_lock().unwrap();
            *capture.borrow_mut() = Some(lock);
        },
        || {
            workspace
                .resync(vec![
                    attachment(2, "new.csv", &editor("# wanted bytes")),
                    attachment(1, "fake.csv", &editor("# good")),
                ])
                .unwrap()
        },
    );
    assert_eq!(hits.get(), 1);
    let error = report.documents[0].result.as_ref().unwrap_err();
    assert_eq!(error.path, tree.root.join("new.csv"));
    assert!(
        matches!(&error.kind, ResyncErrorKind::Workspace(WorkspaceErrorKind::Io(e)) if e.raw_os_error == Some(33) && !e.message.is_empty())
    );
    assert!(report.documents[1].result.is_ok());
    drop(retained.borrow_mut().take());
    // AC14 / IO constraint: no rollback/retry. The new partial file stays empty;
    // only the other successful document supplies a baseline for collect.
    assert_eq!(fs::read(tree.root.join("new.csv")).unwrap(), b"");
    let collection = workspace.collect().unwrap();
    assert_eq!(collection.documents.len(), 1);
    assert_eq!(collection.documents[0].id, AttachmentId(1));
    assert!(matches!(
        collection.documents[0].result,
        DocumentResult::Unchanged
    ));
    assert!(
        collection
            .extras
            .entries
            .iter()
            .any(|e| e.relative_path == Path::new("new.csv"))
    );
    // Creation established ownership even though writing failed. A later explicit
    // resync can repair the partial file without misclassifying it as agent content.
    let report = workspace
        .resync(vec![attachment(2, "new.csv", &editor("# recovered"))])
        .unwrap();
    assert!(report.documents[0].result.is_ok());
    assert_eq!(fs::read(tree.root.join("new.csv")).unwrap(), b"# recovered");
    tree.finish();
}

#[test]
fn resync_transient_ancestor_junction_is_rejected_without_mutations() {
    let tree = Tree::new();
    let mut workspace = tree.prepare();
    let ancestor = tree.base.join("a");
    let child = ancestor.join("b");
    let parked = tree.base.join("parked-b");
    let outside = tree.outside.clone();
    let hits = Rc::new(Cell::new(0));
    let observed = hits.clone();
    let result = with_hook(
        move |point, path| {
            if path != child {
                return;
            }
            if point == "before_child_open" {
                fs::rename(&child, &parked).unwrap();
                reparse(&ancestor, Some(&outside));
                observed.set(observed.get() + 1);
            } else if point == "after_child_open" {
                reparse(&ancestor, None);
                fs::rename(&parked, &child).unwrap();
                observed.set(observed.get() + 1);
            }
        },
        || workspace.resync(vec![]),
    );
    // AC4, decisions 1/2: the same T033 guard applies while acquiring resync's root.
    assert_eq!(hits.get(), 2);
    assert!(result.is_err());
    assert_eq!(fs::read(tree.root.join("fake.csv")).unwrap(), b"# old\n");
    assert_eq!(workspace.collect().unwrap().documents.len(), 1);
    tree.finish();
}

#[test]
fn resync_check_use_swaps_are_rejected_without_touching_outside() {
    for point in [
        "resync_slot_checked",
        "resync_retire_checked",
        "resync_before_create",
    ] {
        for replacement in ["hardlink", "junction", "directory"] {
            let tree = Tree::new();
            let mut workspace = tree.prepare();
            let root = tree.root.clone();
            let outside = tree.outside.clone();
            let hits = Rc::new(Cell::new(0));
            let observed = hits.clone();
            let report = with_hook(
                move |at, path| {
                    if at != point || path != root.join("fake.csv") {
                        return;
                    }
                    observed.set(observed.get() + 1);
                    if point != "resync_before_create" {
                        fs::rename(path, root.join("parked.csv")).unwrap();
                    }
                    match replacement {
                        "hardlink" => fs::hard_link(outside.join("sentinel"), path).unwrap(),
                        "junction" => {
                            fs::create_dir(path).unwrap();
                            reparse(path, Some(&outside));
                        }
                        _ => {
                            fs::create_dir(path).unwrap();
                            fs::write(path.join("child"), b"new folder bytes").unwrap();
                        }
                    }
                },
                || {
                    workspace
                        .resync(if point == "resync_retire_checked" {
                            vec![]
                        } else {
                            vec![attachment(1, "fake.csv", &editor("# current"))]
                        })
                        .unwrap()
                },
            );
            assert_eq!(hits.get(), 1);
            tree.verify();
            let result = if point == "resync_retire_checked" {
                &report.retired[0].result
            } else {
                &report.documents[0].result
            };
            // AC11: this MUST fail under a missing identity check or an overwrite
            // create. The replacement survives; its data never becomes a baseline.
            assert!(result.is_err(), "{point}/{replacement}: {report:?}");
            let error = result.as_ref().unwrap_err();
            assert_eq!(error.path, tree.root.join("fake.csv"));
            if point == "resync_before_create" {
                assert!(
                    matches!(&error.kind, ResyncErrorKind::Workspace(WorkspaceErrorKind::Io(cause)) if !cause.message.is_empty())
                );
            } else {
                assert_eq!(error.kind, ResyncErrorKind::Changed);
            }
            assert!(workspace.collect().unwrap().documents.is_empty());
            match replacement {
                "hardlink" => assert_eq!(fs::read(tree.root.join("fake.csv")).unwrap(), OUTSIDE),
                "junction" => assert!(is_link(
                    &fs::symlink_metadata(tree.root.join("fake.csv")).unwrap()
                )),
                _ => assert_eq!(
                    fs::read(tree.root.join("fake.csv/child")).unwrap(),
                    b"new folder bytes"
                ),
            }
            tree.finish();
        }
    }
}

#[test]
fn resync_pinned_names_cannot_be_replaced_during_use() {
    for point in ["resync_before_dispose", "resync_created"] {
        let tree = Tree::new();
        let mut workspace = tree.prepare();
        let root = tree.root.clone();
        let hits = Rc::new(Cell::new(0));
        let observed = hits.clone();
        let report = with_hook(
            move |at, path| {
                if at != point {
                    return;
                }
                observed.set(observed.get() + 1);
                assert!(fs::remove_file(path).is_err());
                assert!(fs::rename(path, root.join("moved")).is_err());
                // AC11: keep operations tied to this inspected object/name.
                // New outward aliases are excluded by r2 decision 12, not blocked.
            },
            || {
                workspace
                    .resync(vec![attachment(1, "fake.csv", &editor("# current"))])
                    .unwrap()
            },
        );
        assert_eq!(hits.get(), 1);
        assert!(report.documents[0].result.is_ok());
        assert_eq!(fs::read(tree.root.join("fake.csv")).unwrap(), b"# current");
        tree.finish();
    }
}

#[test]
fn resync_junction_cleared_after_pinning_is_reported_and_preserved() {
    let tree = Tree::new();
    let mut workspace = tree.prepare();
    let path = tree.root.join("fake.csv");
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    reparse(&path, Some(&tree.outside));
    let hits = Rc::new(Cell::new(0));
    let observed = hits.clone();
    let report = with_hook(
        move |at, path| {
            if at == "resync_before_dispose" {
                observed.set(observed.get() + 1);
                reparse(path, None);
            }
        },
        || {
            workspace
                .resync(vec![attachment(1, "fake.csv", &editor("# current"))])
                .unwrap()
        },
    );
    assert_eq!(hits.get(), 1);
    assert_eq!(
        report.documents[0].result.as_ref().unwrap_err().kind,
        ResyncErrorKind::Changed
    );
    assert!(path.is_dir());
    assert!(!is_link(&fs::symlink_metadata(path).unwrap()));
    tree.finish();
}

#[test]
fn resync_small_arbitrary_names_and_entry_combinations_never_panic() {
    let tree = Tree::new();
    let mut workspace = Workspace::prepare(&tree.root, vec![]).unwrap();
    let mut seed = 0x47_u64;
    let alphabet = ['a', 'Z', '한', '😀', ' ', '.', ':', '/', '\0', '~'];
    for case in 0..80 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let name: String = (0..(seed % 8))
            .map(|i| alphabet[((seed >> (i * 7)) as usize) % alphabet.len()])
            .collect();
        let data = format!("# fake {seed}\r\n# {case}");
        let candidate = attachment(case, &name, &editor(&data));
        if valid_name(&name) {
            match case % 4 {
                0 => fs::write(tree.root.join(&name), b"agent bytes").unwrap(),
                1 => fs::create_dir(tree.root.join(&name)).unwrap(),
                2 => file_symlink_fixture(tree.outside.join("sentinel"), tree.root.join(&name)),
                _ => {}
            }
        }
        // AC15: invalid inputs reject; occupied regular names/directories reject;
        // successful copies match the exact source. Failures never become proposals.
        let result = workspace.resync(vec![candidate]);
        if !valid_name(&name) {
            assert!(result.is_err());
        } else {
            let result = result.unwrap();
            if matches!(case % 4, 0 | 1) {
                assert!(result.documents[0].result.is_err());
            } else {
                assert!(result.documents[0].result.is_ok());
                assert_eq!(fs::read(tree.root.join(&name)).unwrap(), data.as_bytes());
            }
        }
        tree.verify();
        Workspace::cleanup(&tree.root).unwrap();
        fs::create_dir(&tree.root).unwrap();
        workspace = Workspace::prepare(&tree.root, vec![]).unwrap();
    }
    tree.finish();
}

fn wait_child(child: &mut std::process::Child) {
    use std::ffi::c_void;
    use std::os::windows::io::AsRawHandle;
    // Test-only bound, TS-11. Wait on the owned child's process object, not sleep
    // or process polling. API: https://learn.microsoft.com/windows/win32/api/synchapi/nf-synchapi-waitforsingleobject
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn WaitForSingleObject(handle: *mut c_void, milliseconds: u32) -> u32;
    }
    // SAFETY: Child owns a live waitable process handle for the entire call.
    let result = unsafe { WaitForSingleObject(child.as_raw_handle(), 10_000) };
    if result != 0 {
        child.kill().unwrap();
        // SAFETY: the same owned handle remains valid after TerminateProcess.
        let reaped = unsafe { WaitForSingleObject(child.as_raw_handle(), 10_000) };
        assert_eq!(reaped, 0, "failed to reap owned ancestor-operation worker");
        let _ = child.wait();
        panic!("waiting for ancestor file-operation worker failed or exceeded 10 s: {result}");
    }
}

fn exercise_in_child(base: &Path) {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "filesystem::resync_tests::resync_ancestor_worker",
            "--nocapture",
            "--skip",
            "t047-worker-mode",
        ])
        .creation_flags(0x0800_0000)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(base.to_str().unwrap().as_bytes())
        .unwrap();
    wait_child(&mut child);
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "worker failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("t047-ancestor-worker-entered"),
        "zero worker cases must fail"
    );
}

#[test]
fn resync_ancestor_worker() {
    if !std::env::args_os().any(|arg| arg == OsStr::new("t047-worker-mode")) {
        return;
    }
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    let base = fs::canonicalize(input).unwrap();
    let target =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target")).unwrap();
    assert_eq!(base.parent(), Some(target.as_path()));
    assert!(
        base.file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .starts_with("t047-")
    );
    super::race_tests::exercise_ancestor_files(&base, "child");
    println!("t047-ancestor-worker-entered");
}

#[test]
fn resync_ancestors_allow_same_and_other_process_file_operations() {
    let tree = Tree::new();
    let mut workspace = tree.prepare();
    let base = tree.base.clone();
    let hits = Rc::new(Cell::new(0));
    let observed = hits.clone();
    let report = with_hook(
        move |point, _| {
            if !matches!(point, "resync_owned" | "resync_created") {
                return;
            }
            observed.set(observed.get() + 1);
            // Decision 6 / AC12: reuse T033's full create/delete/rename/move matrix,
            // in this process AND a bounded test child, while the new operation is live.
            super::race_tests::exercise_ancestor_files(&base, "same");
            exercise_in_child(&base);
        },
        || {
            workspace
                .resync(vec![attachment(1, "fake.csv", &editor("# current"))])
                .unwrap()
        },
    );
    assert_eq!(hits.get(), 2);
    assert!(report.documents[0].result.is_ok());
    tree.finish();
}
