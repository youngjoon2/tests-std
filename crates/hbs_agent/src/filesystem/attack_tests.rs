// Test-owned fixtures intentionally fail immediately when setup or an assertion fails.
#![allow(clippy::unwrap_used)]

use super::race_tests::with_hook;
use super::*;
use crate::Workspace;
use std::ffi::c_void;
use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
use std::sync::{
    Arc,
    atomic::{AtomicU64, AtomicUsize, Ordering},
};

static NEXT: AtomicU64 = AtomicU64::new(0);

// TS-12: only successful exclusive creation gives this test ownership. A
// previous run's candidate is never opened, reused, overwritten or cleaned up.
fn reserve_directory(parent: &Path, stem: &str) -> PathBuf {
    let mut suffix = 0_u64;
    loop {
        let path = parent.join(format!("{stem}-{suffix}"));
        match fs::create_dir(&path) {
            Ok(()) => return path,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => suffix += 1,
            Err(error) => panic!("reserve test directory: {error}"),
        }
    }
}

#[test]
fn exclusive_test_directory_reservation_preserves_colliding_occupants() {
    let tree = Tree::new();
    let occupied = reserve_directory(&tree.base, "collision");
    fs::write(occupied.join("sentinel"), b"previous fixture bytes").unwrap();
    let next = reserve_directory(&tree.base, "collision");
    assert_ne!(next, occupied);
    assert_eq!(
        fs::read(occupied.join("sentinel")).unwrap(),
        b"previous fixture bytes"
    );
    assert!(fs::read_dir(&next).unwrap().next().is_none());
    // Both reservations are owned by this test, inside its exclusive base.
    tree.finish();
}

#[test]
fn persistent_home_rejects_reparse_leaf_and_ancestor_without_following() {
    let tree = Tree::new();
    let home = tree.root.join("home");
    fs::create_dir(&home).unwrap();
    reparse(&home, Some(&tree.outside));
    for children in [&["home"][..], &["home", "nested"][..]] {
        for create in [false, true] {
            let error = persistent_directory(&tree.root, children, create).unwrap_err();
            assert_eq!(error.kind, WorkspaceErrorKind::Link);
            assert_eq!(error.path, home);
            assert!(!tree.outside.join("nested").exists());
        }
    }
    reparse(&home, None);
    fs::remove_dir(&home).unwrap();
    tree.finish();
}

struct Tree {
    base: PathBuf,
    ancestor: PathBuf,
    child: PathBuf,
    root: PathBuf,
    outside: PathBuf,
}

impl Tree {
    fn new() -> Self {
        let target =
            fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target")).unwrap();
        let base = reserve_directory(
            &target,
            &format!(
                "t033-r3-attack-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ),
        );
        let ancestor = base.join("ancestor");
        let child = ancestor.join("child");
        let root = child.join("workspace");
        let outside = base.join("outside");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(outside.join("child/workspace")).unwrap();
        fs::write(outside.join("sentinel"), b"fake outside bytes").unwrap();
        fs::write(
            outside.join("child/workspace/sentinel"),
            b"fake nested bytes",
        )
        .unwrap();
        Self {
            base,
            ancestor,
            child,
            root,
            outside,
        }
    }

    fn verify_outside(&self) {
        assert_eq!(
            fs::read(self.outside.join("sentinel")).unwrap(),
            b"fake outside bytes"
        );
        assert_eq!(
            fs::read(self.outside.join("child/workspace/sentinel")).unwrap(),
            b"fake nested bytes"
        );
        assert!(!self.outside.join(WORKSPACE_MARKER).exists());
        assert!(
            !self
                .outside
                .join("child/workspace")
                .join(WORKSPACE_MARKER)
                .exists()
        );
    }

    fn finish(self) {
        self.verify_outside();
        // The only links created by these tests have been removed explicitly before here.
        // The absolute canonical target is test-owned and remains below this worktree target.
        let target =
            fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target")).unwrap();
        assert!(self.base.starts_with(target));
        assert!(!is_link(&fs::symlink_metadata(&self.ancestor).unwrap()));
        fs::remove_dir_all(self.base).unwrap();
    }
}

pub(super) fn reparse(path: &Path, target: Option<&Path>) {
    // Test-only API contract and public mount-point buffer layout:
    // https://learn.microsoft.com/windows/win32/api/ioapiset/nf-ioapiset-deviceiocontrol
    // https://learn.microsoft.com/windows/win32/api/winioctl/ni-winioctl-fsctl_set_reparse_point
    // https://learn.microsoft.com/windows/win32/api/winioctl/ni-winioctl-fsctl_delete_reparse_point
    // https://learn.microsoft.com/windows-hardware/drivers/ddi/ntifs/ns-ntifs-_reparse_data_buffer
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
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&0xa000_0003_u32.to_le_bytes());
    if let Some(target) = target {
        let target = fs::canonicalize(target).unwrap();
        let display = target.to_str().unwrap().strip_prefix("\\\\?\\").unwrap();
        let substitute: Vec<_> = format!("\\??\\{display}").encode_utf16().collect();
        let print: Vec<_> = display.encode_utf16().collect();
        let size = (substitute.len() + print.len() + 2) * 2;
        bytes.extend_from_slice(&u16::try_from(size + 8).unwrap().to_le_bytes());
        for value in [
            0,
            0,
            substitute.len() * 2,
            (substitute.len() + 1) * 2,
            print.len() * 2,
        ] {
            bytes.extend_from_slice(&u16::try_from(value).unwrap().to_le_bytes());
        }
        for unit in substitute.into_iter().chain([0]).chain(print).chain([0]) {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
    } else {
        bytes.extend_from_slice(&[0; 4]);
    }
    let file = OpenOptions::new()
        .access_mode(0x100)
        .share_mode(7)
        .custom_flags(0x0220_0000)
        .open(path)
        .unwrap();
    let mut returned = 0;
    // SAFETY: this test owns the directory, holds its entry-only handle, and supplies
    // the documented counted UTF-16 reparse buffer (or eight-byte removal header).
    let ok = unsafe {
        DeviceIoControl(
            file.as_raw_handle(),
            if target.is_some() { 0x900a4 } else { 0x900ac },
            bytes.as_ptr().cast(),
            u32::try_from(bytes.len()).unwrap(),
            std::ptr::null_mut(),
            0,
            &mut returned,
            std::ptr::null_mut(),
        )
    };
    assert_ne!(ok, 0, "{}", std::io::Error::last_os_error());
}

#[test]
fn transient_ancestor_junction_is_rejected_in_prepare_collect_and_cleanup() {
    for operation in ["prepare", "collect", "cleanup"] {
        let tree = Tree::new();
        let workspace = if operation == "prepare" {
            None
        } else {
            Some(Workspace::prepare(&tree.root, vec![]).unwrap())
        };
        let child = tree.child.clone();
        let ancestor = tree.ancestor.clone();
        let outside = tree.outside.clone();
        let parked = tree.base.join("parked");
        let hits = Arc::new(AtomicUsize::new(0));
        let observed = hits.clone();
        // T033 r3 decision 2: deterministically switch AFTER the parent's check,
        // then restore AFTER the child open, with all relevant handles still held.
        let result = with_hook(
            move |point, path| {
                if path == child && point == "before_child_open" {
                    fs::rename(&child, &parked).unwrap();
                    reparse(&ancestor, Some(&outside));
                    observed.fetch_add(1, Ordering::Relaxed);
                } else if path == child && point == "after_child_open" {
                    reparse(&ancestor, None);
                    fs::rename(&parked, &child).unwrap();
                    observed.fetch_add(1, Ordering::Relaxed);
                }
            },
            || match operation {
                "prepare" => Workspace::prepare(&tree.root, vec![]).map(|_| ()),
                "collect" => workspace.as_ref().unwrap().collect().map(|_| ()),
                _ => Workspace::cleanup(&tree.root).map_err(|e| e.cause),
            },
        );
        assert!(
            result.is_err(),
            "{operation} followed the transient junction"
        );
        assert_eq!(hits.load(Ordering::Relaxed), 2);
        tree.verify_outside();
        if workspace.is_some() {
            assert!(tree.root.join(WORKSPACE_MARKER).exists());
            Workspace::cleanup(&tree.root).unwrap();
        }
        tree.finish();
    }
}

#[test]
fn empty_root_reparse_before_marker_create_never_writes_into_target() {
    let tree = Tree::new();
    let root = tree.root.clone();
    let outside = tree.outside.clone();
    let hits = Arc::new(AtomicUsize::new(0));
    let observed = hits.clone();
    let result = with_hook(
        move |point, path| {
            if point == "before_marker_create" && path == root {
                // WRITE_ATTRIBUTES is sufficient for FSCTL even though the root denies
                // ordinary write sharing. The first create must therefore be handle-relative.
                reparse(&root, Some(&outside));
                observed.fetch_add(1, Ordering::Relaxed);
            }
        },
        || Workspace::prepare(&tree.root, vec![]),
    );
    assert!(result.is_err());
    assert_eq!(hits.load(Ordering::Relaxed), 1);
    tree.verify_outside();
    reparse(&tree.root, None);
    tree.finish();
}

#[test]
fn copied_marker_at_same_path_does_not_authorize_a_replacement_root() {
    let tree = Tree::new();
    let workspace = Workspace::prepare(&tree.root, vec![]).unwrap();
    let marker = fs::read(tree.root.join(WORKSPACE_MARKER)).unwrap();
    let parked = tree.child.join("parked");
    fs::rename(&tree.root, &parked).unwrap();
    fs::create_dir(&tree.root).unwrap();
    fs::write(tree.root.join(WORKSPACE_MARKER), marker).unwrap();
    fs::write(tree.root.join("sentinel"), b"fake replacement").unwrap();
    // T033 r3: path equality is not directory identity; do not trust a copied marker.
    assert_eq!(
        workspace.collect().unwrap_err().kind,
        WorkspaceErrorKind::NotOwned
    );
    assert_eq!(
        Workspace::cleanup(&tree.root).unwrap_err().cause.kind,
        WorkspaceErrorKind::NotOwned
    );
    assert_eq!(
        fs::read(tree.root.join("sentinel")).unwrap(),
        b"fake replacement"
    );
    fs::remove_file(tree.root.join("sentinel")).unwrap();
    fs::remove_file(tree.root.join(WORKSPACE_MARKER)).unwrap();
    fs::remove_dir(&tree.root).unwrap();
    fs::rename(parked, &tree.root).unwrap();
    Workspace::cleanup(&tree.root).unwrap();
    tree.finish();
}

#[test]
fn root_reparse_at_final_close_reports_link_without_deleting_target() {
    let tree = Tree::new();
    Workspace::prepare(&tree.root, vec![]).unwrap();
    let root = tree.root.clone();
    let outside = tree.outside.clone();
    let hits = Arc::new(AtomicUsize::new(0));
    let observed = hits.clone();
    let failure = with_hook(
        move |point, path| {
            if point == "before_root_close" && path == root {
                // The marker has gone; an attribute-only handle can convert the empty root.
                // Closing the original delete-on-close object must never traverse its target.
                reparse(&root, Some(&outside));
                observed.fetch_add(1, Ordering::Relaxed);
            }
        },
        || Workspace::cleanup(&tree.root).unwrap_err(),
    );
    assert_eq!(hits.load(Ordering::Relaxed), 1);
    assert_eq!(failure.cause.kind, WorkspaceErrorKind::Link);
    assert!(!tree.root.exists());
    tree.finish();
}

fn assert_no_junction_target_entries(listing: &ExtraListing, root: &Path, sub: &Path) {
    let relative = sub.strip_prefix(root).unwrap();
    // T033 r4 decisions 1/2 and acceptance 19: no target name, kind or size may
    // escape through either an entry or an error path below the changed directory.
    assert!(
        listing.entries.iter().all(|entry| {
            !entry.relative_path.is_absolute()
                && (!entry.relative_path.starts_with(relative) || entry.relative_path == relative)
        }),
        "outside metadata escaped into entries: {listing:?}"
    );
    assert!(
        listing
            .errors
            .iter()
            .all(|error| { !error.path.starts_with(sub) || error.path == sub }),
        "outside paths escaped into errors: {listing:?}"
    );
}

fn assert_changed_directory_reported(listing: &ExtraListing, root: &Path, sub: &Path) {
    let relative = sub.strip_prefix(root).unwrap();
    assert!(
        listing.entries.iter().any(|entry| {
            entry.relative_path == relative && entry.kind == EntryKind::Link && entry.size.is_none()
        }) || listing.errors.iter().any(|error| {
            error.path == sub
                && matches!(
                    error.kind,
                    WorkspaceErrorKind::Link | WorkspaceErrorKind::Io(_)
                )
        }),
        "changed directory has no visible cause: {listing:?}"
    );
}

#[test]
fn collection_directory_changed_to_junction_during_query_hides_outside_metadata() {
    let tree = Tree::new();
    let workspace = Workspace::prepare(&tree.root, vec![]).unwrap();
    let sub = tree.root.join("sub");
    fs::create_dir(&sub).unwrap();
    let changed = sub.clone();
    let outside = tree.outside.clone();
    let hits = Arc::new(AtomicUsize::new(0));
    let observed = hits.clone();
    // Acceptance 19 / review r3 T1: this is after the nofollow open and type check,
    // before enumeration. Attribute-only access can still reparse the empty directory.
    let collection = with_hook(
        move |point, path| {
            if point == "inventory_before_query" && path == changed {
                reparse(&changed, Some(&outside));
                observed.fetch_add(1, Ordering::Relaxed);
            }
        },
        || workspace.collect().unwrap(),
    );
    let root = tree.root.clone();
    tree.verify_outside();
    reparse(&sub, None);
    Workspace::cleanup(&tree.root).unwrap();
    tree.finish();
    assert_eq!(hits.load(Ordering::Relaxed), 1);
    assert_no_junction_target_entries(&collection.extras, &root, &sub);
    assert_changed_directory_reported(&collection.extras, &root, &sub);
}

#[test]
fn cleanup_remaining_directory_changed_to_junction_hides_outside_metadata() {
    let tree = Tree::new();
    Workspace::prepare(&tree.root, vec![]).unwrap();
    let locked = tree.root.join("locked.bin");
    fs::write(&locked, b"fake locked bytes").unwrap();
    let lock = OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&locked)
        .unwrap();
    let sub = tree.root.join("sub");
    let changed = sub.clone();
    let root = tree.root.clone();
    let outside = tree.outside.clone();
    let hits = Arc::new(AtomicUsize::new(0));
    let observed = hits.clone();
    // Acceptance 9/19: create the empty directory only after the deliberate deletion
    // failure. The test therefore does not depend on the deletion enumerator's order.
    let failure = with_hook(
        move |point, path| {
            if point == "before_remaining_inventory" && path == root {
                fs::create_dir(&changed).unwrap();
                observed.fetch_add(1, Ordering::Relaxed);
            } else if point == "inventory_before_query" && path == changed {
                reparse(&changed, Some(&outside));
                observed.fetch_add(1, Ordering::Relaxed);
            }
        },
        || Workspace::cleanup(&tree.root).unwrap_err(),
    );
    let root = tree.root.clone();
    tree.verify_outside();
    reparse(&sub, None);
    drop(lock);
    Workspace::cleanup(&tree.root).unwrap();
    tree.finish();
    assert_eq!(hits.load(Ordering::Relaxed), 2);
    assert_eq!(failure.cause.path, locked);
    assert!(matches!(
        failure.cause.kind,
        WorkspaceErrorKind::Io(crate::IoFailure {
            raw_os_error: Some(32),
            ..
        })
    ));
    assert_no_junction_target_entries(&failure.remaining, &root, &sub);
    assert_changed_directory_reported(&failure.remaining, &root, &sub);
}

#[test]
fn deletion_directory_changed_to_junction_preserves_outside_tree() {
    let tree = Tree::new();
    Workspace::prepare(&tree.root, vec![]).unwrap();
    let sub = tree.root.join("sub");
    fs::create_dir(&sub).unwrap();
    let changed = sub.clone();
    let outside = tree.outside.clone();
    let hits = Arc::new(AtomicUsize::new(0));
    let observed = hits.clone();
    // Acceptance 19: mutate after the ordinary-directory branch was chosen, before
    // remove_dir_all. It must remove only the junction or report its visible cause.
    let result = with_hook(
        move |point, path| {
            if point == "delete_directory_checked" && path == changed {
                reparse(&changed, Some(&outside));
                observed.fetch_add(1, Ordering::Relaxed);
            }
        },
        || Workspace::cleanup(&tree.root),
    );
    assert_eq!(hits.load(Ordering::Relaxed), 1);
    tree.verify_outside();
    match result {
        Ok(()) => assert!(!tree.root.exists()),
        Err(failure) => {
            assert_no_junction_target_entries(&failure.remaining, &tree.root, &sub);
            assert_changed_directory_reported(&failure.remaining, &tree.root, &sub);
            assert_eq!(failure.cause.path, sub);
            assert!(matches!(
                failure.cause.kind,
                WorkspaceErrorKind::Link | WorkspaceErrorKind::Io(_)
            ));
            reparse(&sub, None);
            Workspace::cleanup(&tree.root).unwrap();
        }
    }
    tree.finish();
}

#[test]
fn transient_directory_junction_during_query_never_publishes_target_metadata() {
    let tree = Tree::new();
    let workspace = Workspace::prepare(&tree.root, vec![]).unwrap();
    let sub = tree.root.join("sub");
    fs::create_dir(&sub).unwrap();
    let changed = sub.clone();
    let outside = tree.outside.clone();
    let hits = Arc::new(AtomicUsize::new(0));
    let observed = hits.clone();
    // Decisions 1/2 also permit restoring the directory. A post-query path/type
    // check alone cannot prevent names captured through a temporary junction leak.
    let collection = with_hook(
        move |point, path| {
            if path == changed && point == "inventory_before_query" {
                reparse(&changed, Some(&outside));
                observed.fetch_add(1, Ordering::Relaxed);
            } else if path == changed && point == "inventory_after_query" {
                reparse(&changed, None);
                observed.fetch_add(1, Ordering::Relaxed);
            }
        },
        || workspace.collect().unwrap(),
    );
    let root = tree.root.clone();
    tree.verify_outside();
    Workspace::cleanup(&tree.root).unwrap();
    tree.finish();
    assert_eq!(hits.load(Ordering::Relaxed), 2);
    assert_no_junction_target_entries(&collection.extras, &root, &sub);
}

#[test]
fn inventory_spans_query_buffers_and_restarts_with_the_same_bounded_result() {
    let tree = Tree::new();
    let workspace = Workspace::prepare(&tree.root, vec![]).unwrap();
    let suffix = "x".repeat(222);
    let name = |index| format!("{index:03}-{suffix}.bin");
    // T033 r4 criteria 4/5/11: 300 * (68 header + 460 name bytes) exceeds the
    // 128 KiB query buffer. Even 256 records cannot fit in its first page, so
    // stopping after one page fails the expected bounded result below.
    for index in (0..300).rev() {
        fs::write(tree.root.join(name(index)), b"fake").unwrap();
    }
    let first = workspace.collect().unwrap().extras;
    let second = workspace.collect().unwrap().extras;
    Workspace::cleanup(&tree.root).unwrap();
    tree.finish();
    assert_eq!(first, second);
    assert!(first.truncated);
    assert!(first.errors.is_empty(), "{:?}", first.errors);
    assert_eq!(first.entries.len(), MAX_EXTRA_ENTRIES);
    for (index, entry) in first.entries.iter().enumerate() {
        assert_eq!(entry.relative_path, PathBuf::from(name(index)));
        assert_eq!(entry.kind, EntryKind::File);
        assert_eq!(entry.size, Some(4));
    }
}
