// Test-owned fixtures and assertions intentionally fail immediately on setup/IO failure.
#![allow(clippy::unwrap_used)]

use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use hbs_agent::{
    Attachment, AttachmentId, DocumentResult, EntryKind, WORKSPACE_MARKER, Workspace,
    WorkspaceErrorKind,
};
use hbs_doc::{Document, Editor};

static NEXT: AtomicU64 = AtomicU64::new(0);

struct Tree {
    base: PathBuf,
    root: PathBuf,
    outside: PathBuf,
}

impl Tree {
    fn new() -> Self {
        let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/t033-safety");
        fs::create_dir_all(&parent).unwrap();
        let base = fs::canonicalize(parent).unwrap().join(format!(
            "{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&base).unwrap();
        let root = base.join("workspace");
        let outside = base.join("outside");
        fs::create_dir(&root).unwrap();
        fs::create_dir(&outside).unwrap();
        fs::write(outside.join("sentinel"), b"fake untouched bytes").unwrap();
        Self {
            base,
            root,
            outside,
        }
    }

    fn prepare(&self) -> Workspace {
        let editor = Editor::new(Document::from_text("# fake original\n"));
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
            fs::read(self.outside.join("sentinel")).unwrap(),
            b"fake untouched bytes"
        );
        assert!(!self.root.exists());
        fs::remove_file(self.outside.join("sentinel")).unwrap();
        fs::remove_dir(&self.outside).unwrap();
        fs::remove_dir(&self.base).unwrap();
    }
}

#[test]
fn unmarked_and_modified_markers_never_authorize_deletion() {
    let tree = Tree::new();
    // T033 acceptance 9: no ownership marker means no deletion, even an empty folder.
    assert!(Workspace::cleanup(&tree.root).is_err());
    assert!(tree.root.exists());
    let workspace = tree.prepare();
    let marker = tree.root.join(WORKSPACE_MARKER);
    let original = fs::read(&marker).unwrap();
    fs::write(&marker, b"untrusted fake marker").unwrap();
    let failure = Workspace::cleanup(&tree.root).unwrap_err();
    assert_eq!(failure.cause.kind, WorkspaceErrorKind::NotOwned);
    assert_eq!(
        fs::read(tree.root.join("fake.csv")).unwrap(),
        b"# fake original\n"
    );
    assert!(workspace.collect().is_err());
    fs::write(marker, original).unwrap();
    drop(workspace);
    // Decision 3 / acceptance 9: a path alone in a later caller is sufficient.
    Workspace::cleanup(&tree.root).unwrap();
    tree.finish();
}

#[test]
fn marker_copy_to_different_folder_is_not_ownership() {
    let tree = Tree::new();
    tree.prepare();
    let peer = tree.base.join("workspacx");
    fs::create_dir(&peer).unwrap();
    Workspace::prepare(&peer, vec![]).unwrap();
    let copied = peer.join(WORKSPACE_MARKER);
    let peer_marker = fs::read(&copied).unwrap();
    let source_marker = fs::read(tree.root.join(WORKSPACE_MARKER)).unwrap();
    // T033 r2 F3: both canonical root names have nine ASCII characters. The lengths
    // must match, so removing the ownership content comparison makes this test fail.
    assert_eq!(source_marker.len(), peer_marker.len());
    assert_ne!(source_marker, peer_marker);
    fs::write(peer.join("sentinel"), b"fake peer bytes").unwrap();
    fs::copy(tree.root.join(WORKSPACE_MARKER), &copied).unwrap();
    // T033 acceptance 9-10: same magic bytes at a different root cannot erase it.
    assert_eq!(
        Workspace::cleanup(&peer).unwrap_err().cause.kind,
        WorkspaceErrorKind::NotOwned
    );
    assert_eq!(fs::read(peer.join("sentinel")).unwrap(), b"fake peer bytes");
    fs::write(copied, peer_marker).unwrap();
    Workspace::cleanup(&peer).unwrap();
    Workspace::cleanup(&tree.root).unwrap();
    tree.finish();
}

#[cfg(windows)]
#[test]
fn exclusive_marker_lock_prevents_collection_and_deletion() {
    use std::os::windows::fs::OpenOptionsExt;
    let tree = Tree::new();
    let workspace = tree.prepare();
    let path = tree.root.join(WORKSPACE_MARKER);
    let original = fs::read(&path).unwrap();
    // T033 r2 decision 1: marker contents use the same ordinary file open as results.
    // A read-only exclusive handle also matters; requesting WRITE can mask F1.
    let lock = OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&path)
        .unwrap();
    let collected = workspace.collect().unwrap_err();
    let cleanup = Workspace::cleanup(&tree.root).unwrap_err();
    for error in [&collected, &cleanup.cause] {
        assert_eq!(error.path, path);
        let WorkspaceErrorKind::Io(cause) = &error.kind else {
            panic!("expected an IO cause: {error:?}")
        };
        assert_eq!(cause.raw_os_error, Some(32)); // ERROR_SHARING_VIOLATION
        assert!(!cause.message.is_empty());
    }
    assert_eq!(
        fs::read(tree.root.join("fake.csv")).unwrap(),
        b"# fake original\n"
    );
    assert!(cleanup.remaining.entries.is_empty());
    drop(lock);
    assert_eq!(fs::read(path).unwrap(), original);
    Workspace::cleanup(&tree.root).unwrap();
    tree.finish();
}

#[cfg(windows)]
#[test]
fn exclusive_extra_file_lock_does_not_turn_metadata_into_content() {
    use std::os::windows::fs::OpenOptionsExt;
    let tree = Tree::new();
    let workspace = tree.prepare();
    let extra = tree.root.join("extra.bin");
    fs::write(&extra, [0xff, 0xfe, 0xfd]).unwrap();
    let lock = OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&extra)
        .unwrap();
    // T033 acceptance 4 / r2 decision 1 audit: inventory is metadata, not a content
    // read. An exclusive data handle need not hide names, types or lengths.
    let collection = workspace.collect().unwrap();
    assert!(matches!(
        collection.documents[0].result,
        DocumentResult::Unchanged
    ));
    assert_eq!(collection.extras.entries.len(), 1);
    let entry = &collection.extras.entries[0];
    assert_eq!(entry.relative_path, Path::new("extra.bin"));
    assert_eq!(entry.kind, EntryKind::File);
    assert_eq!(entry.size, Some(3));
    assert!(collection.extras.errors.is_empty());
    let failure = Workspace::cleanup(&tree.root).unwrap_err();
    assert_eq!(failure.cause.path, extra);
    assert!(
        matches!(failure.cause.kind, WorkspaceErrorKind::Io(ref cause)
        if cause.raw_os_error == Some(32))
    );
    assert!(tree.root.join(WORKSPACE_MARKER).is_file());
    drop(lock);
    assert_eq!(fs::read(extra).unwrap(), [0xff, 0xfe, 0xfd]);
    Workspace::cleanup(&tree.root).unwrap();
    tree.finish();
}

#[cfg(windows)]
#[test]
fn locked_file_reports_original_io_and_remaining_entries_without_retry() {
    use std::os::windows::fs::OpenOptionsExt;
    let tree = Tree::new();
    let workspace = tree.prepare();
    let path = tree.root.join("fake.csv");
    let locked = OpenOptions::new()
        .read(true)
        .write(true)
        .share_mode(0)
        .open(&path)
        .unwrap();
    // T033 acceptance 3 and 9: genuine sharing errors, not fabricated failure values.
    let result = workspace.collect().unwrap();
    let DocumentResult::Unreadable(error) = &result.documents[0].result else {
        panic!("expected sharing failure")
    };
    assert!(
        matches!(&error.kind, WorkspaceErrorKind::Io(cause) if cause.raw_os_error.is_some() && !cause.message.is_empty())
    );
    let failure = Workspace::cleanup(&tree.root).unwrap_err();
    assert_eq!(failure.cause.path, path);
    assert_eq!(failure.remaining_root, tree.root);
    assert!(
        failure
            .remaining
            .entries
            .iter()
            .any(|entry| entry.relative_path == Path::new("fake.csv"))
    );
    assert!(tree.root.join(WORKSPACE_MARKER).is_file());
    drop(locked);
    // A distinct, explicit call after releasing the cause; the module never retries itself.
    Workspace::cleanup(&tree.root).unwrap();
    tree.finish();
}

#[cfg(windows)]
fn junction(link: &Path, target: &Path) {
    use std::ffi::c_void;
    use std::os::windows::{ffi::OsStrExt, fs::OpenOptionsExt, io::AsRawHandle};
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn DeviceIoControl(
            device: *mut c_void,
            code: u32,
            input: *const c_void,
            input_size: u32,
            output: *mut c_void,
            output_size: u32,
            returned: *mut u32,
            overlapped: *mut c_void,
        ) -> i32;
    }
    fs::create_dir(link).unwrap();
    let target = fs::canonicalize(target).unwrap();
    let display = target.to_str().unwrap().strip_prefix("\\\\?\\").unwrap();
    let substitute: Vec<_> = format!("\\??\\{display}").encode_utf16().collect();
    let print: Vec<_> = Path::new(display).as_os_str().encode_wide().collect();
    let path_bytes = (substitute.len() + print.len() + 2) * 2;
    let mut buffer = Vec::new();
    buffer.extend_from_slice(&0xa000_0003_u32.to_le_bytes()); // IO_REPARSE_TAG_MOUNT_POINT
    buffer.extend_from_slice(&u16::try_from(path_bytes + 8).unwrap().to_le_bytes());
    for value in [
        0,
        0,
        substitute.len() * 2,
        (substitute.len() + 1) * 2,
        print.len() * 2,
    ] {
        buffer.extend_from_slice(&u16::try_from(value).unwrap().to_le_bytes());
    }
    for unit in substitute.into_iter().chain([0]).chain(print).chain([0]) {
        buffer.extend_from_slice(&unit.to_le_bytes());
    }
    let file = OpenOptions::new()
        .write(true)
        .custom_flags(0x0020_0000 | 0x0200_0000)
        .open(link)
        .unwrap();
    let mut returned = 0;
    // SAFETY: live directory handle; input is a correctly sized mount-point reparse
    // buffer with counted UTF-16 strings. This test owns the previously empty directory.
    let result = unsafe {
        DeviceIoControl(
            file.as_raw_handle(),
            0x0009_00a4,
            buffer.as_ptr().cast(),
            u32::try_from(buffer.len()).unwrap(),
            std::ptr::null_mut(),
            0,
            &mut returned,
            std::ptr::null_mut(),
        )
    };
    assert_ne!(
        result,
        0,
        "junction creation failed: {}",
        std::io::Error::last_os_error()
    );
}

#[cfg(windows)]
#[test]
fn attached_and_extra_junctions_are_not_followed_or_deleted_through() {
    let tree = Tree::new();
    let workspace = tree.prepare();
    fs::remove_file(tree.root.join("fake.csv")).unwrap();
    junction(&tree.root.join("fake.csv"), &tree.outside);
    junction(&tree.root.join("extra link"), &tree.outside);
    fs::create_dir(tree.root.join("nested")).unwrap();
    junction(&tree.root.join("nested/link"), &tree.outside);
    // T033 acceptance 3,4,9,10: actual junctions, including one below a normal directory.
    let collection = workspace.collect().unwrap();
    assert!(
        matches!(&collection.documents[0].result, DocumentResult::Unreadable(error) if error.kind == WorkspaceErrorKind::Link)
    );
    assert!(
        collection
            .extras
            .entries
            .iter()
            .filter(|entry| entry.kind == EntryKind::Link)
            .count()
            == 2
    );
    assert!(
        !collection
            .extras
            .entries
            .iter()
            .any(|entry| entry.relative_path.ends_with("sentinel"))
    );
    Workspace::cleanup(&tree.root).unwrap();
    tree.finish();
}

#[cfg(windows)]
#[test]
fn root_and_ancestor_junctions_are_rejected_before_writes() {
    let tree = Tree::new();
    let alias = tree.base.join("alias");
    junction(&alias, &tree.root);
    assert!(matches!(
        Workspace::prepare(&alias, vec![]).unwrap_err().kind,
        WorkspaceErrorKind::Link
    ));
    fs::create_dir(tree.root.join("child")).unwrap();
    assert!(matches!(
        Workspace::prepare(&alias.join("child"), vec![])
            .unwrap_err()
            .kind,
        WorkspaceErrorKind::Link
    ));
    assert!(
        fs::read_dir(tree.root.join("child"))
            .unwrap()
            .next()
            .is_none()
    );
    assert!(Workspace::cleanup(&alias).is_err());
    fs::remove_dir(&alias).unwrap();
    fs::remove_dir(tree.root.join("child")).unwrap();
    tree.prepare();
    Workspace::cleanup(&tree.root).unwrap();
    tree.finish();
}

#[cfg(windows)]
#[test]
fn marker_junction_and_replaced_workspace_root_are_not_followed() {
    let tree = Tree::new();
    let workspace = tree.prepare();
    let marker = tree.root.join(WORKSPACE_MARKER);
    let original = fs::read(&marker).unwrap();
    fs::remove_file(&marker).unwrap();
    junction(&marker, &tree.outside);
    // Acceptance 9: a marker path is not enough; a regular, exact marker is required.
    assert!(Workspace::cleanup(&tree.root).is_err());
    assert!(tree.root.join("fake.csv").exists());
    fs::remove_dir(&marker).unwrap();
    fs::write(marker, original).unwrap();
    let moved = tree.base.join("moved workspace");
    fs::rename(&tree.root, &moved).unwrap();
    junction(&tree.root, &tree.outside);
    assert!(matches!(
        workspace.collect().unwrap_err().kind,
        WorkspaceErrorKind::Link
    ));
    assert!(matches!(
        Workspace::cleanup(&tree.root).unwrap_err().cause.kind,
        WorkspaceErrorKind::Link
    ));
    fs::remove_dir(&tree.root).unwrap();
    fs::rename(moved, &tree.root).unwrap();
    Workspace::cleanup(&tree.root).unwrap();
    tree.finish();
}

#[test]
fn hardlink_cleanup_unlinks_only_and_does_not_change_external_bytes() {
    let tree = Tree::new();
    let workspace = tree.prepare();
    fs::hard_link(
        tree.outside.join("sentinel"),
        tree.root.join("extra hardlink"),
    )
    .unwrap();
    let collection = workspace.collect().unwrap();
    // Stable std does not expose Windows link count. Do not claim this is isolated content.
    assert!(
        collection
            .extras
            .entries
            .iter()
            .any(|entry| entry.relative_path == Path::new("extra hardlink")
                && entry.kind == EntryKind::File)
    );
    Workspace::cleanup(&tree.root).unwrap();
    tree.finish();
}

#[cfg(windows)]
#[test]
fn root_delete_lock_is_rejected_before_removing_contents_or_marker() {
    use std::os::windows::fs::OpenOptionsExt;
    let tree = Tree::new();
    tree.prepare();
    let lock = OpenOptions::new()
        .access_mode(0x81)
        .share_mode(1)
        .custom_flags(0x0020_0000 | 0x0200_0000)
        .open(&tree.root)
        .unwrap();
    // T033 acceptance 9: existing root deletion denial must leave ownership recoverable.
    let error = Workspace::cleanup(&tree.root).unwrap_err();
    assert!(matches!(error.cause.kind, WorkspaceErrorKind::Io(_)));
    assert_eq!(
        fs::read(tree.root.join("fake.csv")).unwrap(),
        b"# fake original\n"
    );
    assert!(tree.root.join(WORKSPACE_MARKER).is_file());
    drop(lock);
    Workspace::cleanup(&tree.root).unwrap();
    tree.finish();
}

#[cfg(windows)]
#[test]
fn ordinal_case_renames_are_not_extras_and_do_not_delete_the_marker_early() {
    use std::os::windows::fs::OpenOptionsExt;
    let tree = Tree::new();
    let source = Editor::new(Document::from_text("# fake\n"));
    let workspace = Workspace::prepare(
        &tree.root,
        vec![
            Attachment {
                id: AttachmentId(1),
                name: "ä.csv".into(),
                document: source.snapshot(),
                revision: source.revision(),
            },
            Attachment {
                id: AttachmentId(2),
                name: "SS.csv".into(),
                document: source.snapshot(),
                revision: source.revision(),
            },
        ],
    )
    .unwrap();
    fs::rename(tree.root.join("ä.csv"), tree.root.join("Ä.csv")).unwrap();
    fs::rename(
        tree.root.join(WORKSPACE_MARKER),
        tree.root.join(WORKSPACE_MARKER.to_uppercase()),
    )
    .unwrap();
    fs::write(tree.root.join("ß.csv"), b"fake extra").unwrap();
    // Acceptance 4: case-only renames remain attached; expanding Unicode casing must
    // not incorrectly omit a distinct file from the extra inventory.
    let collected = workspace.collect().unwrap();
    assert!(
        collected
            .documents
            .iter()
            .all(|d| matches!(d.result, DocumentResult::Unchanged))
    );
    assert_eq!(collected.extras.entries.len(), 1);
    assert_eq!(
        collected.extras.entries[0].relative_path,
        Path::new("ß.csv")
    );
    let locked = OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(tree.root.join("Ä.csv"))
        .unwrap();
    assert!(Workspace::cleanup(&tree.root).is_err());
    assert!(tree.root.join(WORKSPACE_MARKER).exists());
    drop(locked);
    Workspace::cleanup(&tree.root).unwrap();
    tree.finish();
}

#[cfg(windows)]
#[test]
fn external_unpaired_utf16_filename_is_preserved_without_panicking() {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    let tree = Tree::new();
    let workspace = tree.prepare();
    let name = OsString::from_wide(&[b'x' as u16, 0xd800, b'y' as u16]);
    fs::write(tree.root.join(&name), [0xff]).unwrap();
    // T033 acceptance 4,11: filesystem names are OsString, not lossy UTF-8 labels.
    let collected = workspace.collect().unwrap();
    assert_eq!(collected.extras.entries.len(), 1);
    assert_eq!(
        collected.extras.entries[0].relative_path,
        PathBuf::from(name)
    );
    assert_eq!(collected.extras, workspace.collect().unwrap().extras);
    Workspace::cleanup(&tree.root).unwrap();
    tree.finish();
}

#[test]
fn inventory_depth_limit_is_explicit_and_cleanup_still_removes_the_owned_tree() {
    let tree = Tree::new();
    let workspace = tree.prepare();
    let mut nested = tree.root.clone();
    for _ in 0..hbs_agent::MAX_EXTRA_DEPTH + 2 {
        nested.push("d");
        fs::create_dir(&nested).unwrap();
    }
    fs::write(nested.join("beyond-preview"), b"fake").unwrap();
    // T033 acceptance 4/ST-3: an incomplete preview cannot look like a complete index.
    let collected = workspace.collect().unwrap();
    assert!(collected.extras.truncated);
    assert_eq!(
        collected.extras.entries.len(),
        hbs_agent::MAX_EXTRA_DEPTH + 1
    );
    assert!(
        !collected
            .extras
            .entries
            .iter()
            .any(|e| e.relative_path.ends_with("beyond-preview"))
    );
    Workspace::cleanup(&tree.root).unwrap();
    tree.finish();
}
