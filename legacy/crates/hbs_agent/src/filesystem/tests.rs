// Test fixtures are private to target; setup failures must fail the test immediately.
#![allow(clippy::unwrap_used)]

use std::cell::{Cell, RefCell};
use std::ffi::OsStr;
use std::fs;
use std::io::{Read, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::{Attachment, AttachmentId, WORKSPACE_MARKER, Workspace, WorkspaceErrorKind};
use hbs_doc::{Document, Editor};

type Hook = Box<dyn FnMut(&'static str, &Path)>;

thread_local! {
    static HOOK: RefCell<Option<Hook>> = const { RefCell::new(None) };
}

struct HookScope {
    previous: Option<Hook>,
}

impl Drop for HookScope {
    fn drop(&mut self) {
        HOOK.with(|slot| *slot.borrow_mut() = self.previous.take());
    }
}

pub(super) fn with_hook<R>(
    hook: impl FnMut(&'static str, &Path) + 'static,
    operation: impl FnOnce() -> R,
) -> R {
    let previous = HOOK.with(|slot| slot.replace(Some(Box::new(hook))));
    let _scope = HookScope { previous };
    operation()
}

pub(super) fn checkpoint(point: &'static str, path: &Path) {
    // Taking the hook before invoking it allows filesystem operations in a hook to
    // trigger nested checkpoints without borrowing the RefCell recursively. The scope
    // above restores the previous hook even if a callback or assertion unwinds.
    let active = HOOK.with(|slot| slot.borrow_mut().take());
    if let Some(mut active) = active {
        active(point, path);
        HOOK.with(|slot| *slot.borrow_mut() = Some(active));
    }
}

static NEXT_TREE: AtomicU64 = AtomicU64::new(0);

struct Tree {
    base: PathBuf,
    root: PathBuf,
}

impl Tree {
    fn new() -> Self {
        let target =
            fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target")).unwrap();
        let base = target.join(format!(
            "t033-r3-{}-{}",
            std::process::id(),
            NEXT_TREE.fetch_add(1, Ordering::Relaxed),
        ));
        fs::create_dir(&base).unwrap();
        let root = base.join("a/b/workspace");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir(base.join("other")).unwrap();
        fs::write(base.join("other/sentinel"), b"fake external bytes").unwrap();
        Self { base, root }
    }

    fn prepare(&self) -> Workspace {
        let editor = Editor::new(Document::from_text("# fake source\n"));
        Workspace::prepare(
            &self.root,
            vec![Attachment {
                id: AttachmentId(1),
                name: "fake.csv".into(),
                document: editor.snapshot(),
                revision: editor.revision(),
            }],
        )
        .unwrap()
    }

    fn finish(self) {
        assert_eq!(
            fs::read(self.base.join("other/sentinel")).unwrap(),
            b"fake external bytes",
        );
        assert!(!self.root.exists());
        // Explicitly remove only entries created by this fixture. There are no links.
        fs::remove_file(self.base.join("other/sentinel")).unwrap();
        fs::remove_dir(self.base.join("other")).unwrap();
        fs::remove_dir(self.base.join("a/b")).unwrap();
        fs::remove_dir(self.base.join("a")).unwrap();
        fs::remove_dir(self.base).unwrap();
    }
}

pub(super) fn exercise_ancestor_files(base: &Path, prefix: &str) {
    let source = base.join("other");
    for (index, directory) in [base.to_owned(), base.join("a"), base.join("a/b")]
        .into_iter()
        .enumerate()
    {
        // T033 r3 decision 2 / reviewer P1-P2: unrelated entries inside every tested
        // ancestor must permit creation, deletion, in-place rename and incoming moves.
        let created = directory.join(format!("{prefix}-created-{index}"));
        fs::write(&created, b"fake created bytes").unwrap();
        assert_eq!(fs::read(&created).unwrap(), b"fake created bytes");
        fs::remove_file(created).unwrap();

        let before = directory.join(format!("{prefix}-before-{index}"));
        let after = directory.join(format!("{prefix}-after-{index}"));
        fs::write(&before, b"fake renamed bytes").unwrap();
        fs::rename(before, &after).unwrap();
        assert_eq!(fs::read(&after).unwrap(), b"fake renamed bytes");
        fs::remove_file(after).unwrap();

        let incoming = source.join(format!("{prefix}-incoming-{index}"));
        let arrived = directory.join(format!("{prefix}-arrived-{index}"));
        fs::write(&incoming, b"fake incoming bytes").unwrap();
        fs::rename(incoming, &arrived).unwrap();
        assert_eq!(fs::read(&arrived).unwrap(), b"fake incoming bytes");
        fs::remove_file(arrived).unwrap();

        let created_dir = directory.join(format!("{prefix}-directory-{index}"));
        fs::create_dir(&created_dir).unwrap();
        let renamed_dir = directory.join(format!("{prefix}-renamed-directory-{index}"));
        fs::rename(created_dir, &renamed_dir).unwrap();
        fs::remove_dir(renamed_dir).unwrap();

        let incoming_dir = source.join(format!("{prefix}-incoming-directory-{index}"));
        let arrived_dir = directory.join(format!("{prefix}-arrived-directory-{index}"));
        fs::create_dir(&incoming_dir).unwrap();
        fs::rename(incoming_dir, &arrived_dir).unwrap();
        fs::remove_dir(arrived_dir).unwrap();
    }
    assert_eq!(
        fs::read(source.join("sentinel")).unwrap(),
        b"fake external bytes"
    );
}

fn exercise_in_child(base: &Path) {
    // This is our current test binary, not an agent, shell or unrelated process. Libtest
    // accepts the otherwise unused skip string, which explicitly selects worker mode.
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "filesystem::race_tests::external_file_worker",
            "--nocapture",
            "--skip",
            "t033-worker-mode",
        ])
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    input.write_all(base.to_str().unwrap().as_bytes()).unwrap();
    drop(input); // EOF is the worker's synchronization; there is no timer or sleep.
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "file-operation worker failed\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
}

#[test]
fn external_file_worker() {
    if !std::env::args_os().any(|arg| arg == OsStr::new("t033-worker-mode")) {
        return;
    }
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    let base = PathBuf::from(input);
    // Only a direct child fixture of our worktree target is accepted from stdin.
    let target =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target")).unwrap();
    let canonical = fs::canonicalize(&base).unwrap();
    assert_eq!(canonical.parent(), Some(target.as_path()));
    assert!(
        canonical
            .file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .starts_with("t033-r3-"),
    );
    exercise_ancestor_files(&canonical, "worker");
}

#[test]
fn ancestors_allow_other_process_file_operations_during_every_workspace_operation() {
    let tree = Tree::new();
    let base = tree.base.clone();
    let root = tree.root.clone();
    let hits = Rc::new([const { Cell::new(0) }; 4]);
    let observed = hits.clone();
    with_hook(
        move |point, path| {
            let index = match point {
                "prepare_pinned" => 0,
                "collect_pinned" => 1,
                "cleanup_pinned" => 2,
                "before_root_close" => 3,
                _ => return,
            };
            assert_eq!(path, root);
            observed[index].set(observed[index].get() + 1);
            exercise_ancestor_files(&base, "same-process");
            exercise_in_child(&base);
        },
        || {
            let workspace = tree.prepare();
            workspace.collect().unwrap();
            fs::create_dir(tree.root.join("nested")).unwrap();
            fs::write(tree.root.join("nested/extra"), b"fake extra bytes").unwrap();
            Workspace::cleanup(&tree.root).unwrap();
        },
    );
    assert_eq!(hits.each_ref().map(Cell::get), [1, 1, 1, 1]);
    tree.finish();
}

#[test]
fn live_marker_pins_root_and_ancestors_during_cleanup_handle_handoff() {
    let tree = Tree::new();
    tree.prepare();
    let root = tree.root.clone();
    let ancestor = tree.base.join("a");
    let moved_root = tree.base.join("a/b/moved-workspace");
    let moved_ancestor = tree.base.join("moved-ancestor");
    let hits = Rc::new(Cell::new(0));
    let observed = hits.clone();
    with_hook(
        move |point, path| {
            if point != "root_handoff" {
                return;
            }
            assert_eq!(path, root);
            observed.set(observed.get() + 1);
            // T033 r3 decision 2: the original root pin has been released, but the
            // still-open marker must prevent replacing the root during this interval.
            assert!(fs::rename(&root, &moved_root).is_err());
            assert!(fs::rename(&ancestor, &moved_ancestor).is_err());
            assert!(root.join(WORKSPACE_MARKER).is_file());
            assert!(!moved_root.exists());
            assert!(!moved_ancestor.exists());
        },
        || Workspace::cleanup(&tree.root).unwrap(),
    );
    assert_eq!(hits.get(), 1);
    tree.finish();
}

#[test]
fn replacement_root_after_final_close_is_reported_and_never_deleted() {
    let tree = Tree::new();
    tree.prepare();
    let root = tree.root.clone();
    let hits = Rc::new(Cell::new(0));
    let observed = hits.clone();
    let failure = with_hook(
        move |point, path| {
            if point != "after_root_close" {
                return;
            }
            assert_eq!(path, root);
            observed.set(observed.get() + 1);
            // T033 r3 decision 2: a new unmarked directory at the same path belongs to
            // someone else. Final verification must report it without deleting/retrying.
            fs::create_dir(&root).unwrap();
            fs::write(root.join("replacement-sentinel"), b"fake replacement bytes").unwrap();
        },
        || Workspace::cleanup(&tree.root).unwrap_err(),
    );
    assert_eq!(hits.get(), 1);
    assert_eq!(failure.cause.kind, WorkspaceErrorKind::CleanupIncomplete);
    assert_eq!(failure.remaining_root, tree.root);
    assert_eq!(
        fs::read(tree.root.join("replacement-sentinel")).unwrap(),
        b"fake replacement bytes",
    );
    assert!(!tree.root.join(WORKSPACE_MARKER).exists());
    fs::remove_file(tree.root.join("replacement-sentinel")).unwrap();
    fs::remove_dir(&tree.root).unwrap();
    tree.finish();
}
