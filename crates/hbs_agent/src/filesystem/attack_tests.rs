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
        let base = target.join(format!(
            "t033-r3-attack-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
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

fn reparse(path: &Path, target: Option<&Path>) {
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
