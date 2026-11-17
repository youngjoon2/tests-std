//! Conversation-owned snapshot name. Never reopen a pathname to decide what to delete.
use super::*;

pub(crate) struct SnapshotCreateError {
    pub cause: WorkspaceError,
    /// None means creation never succeeded. On a write failure the caller removes
    /// this exact created file, after process and workspace cleanup, in that order.
    pub snapshot: Option<Box<OwnedSnapshot>>,
}

impl std::fmt::Debug for SnapshotCreateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SnapshotCreateError")
            .field("cause", &self.cause)
            .field("created", &self.snapshot.is_some())
            .finish()
    }
}

impl From<WorkspaceError> for SnapshotCreateError {
    fn from(cause: WorkspaceError) -> Self {
        Self {
            cause,
            snapshot: None,
        }
    }
}

pub(crate) struct OwnedSnapshot {
    path: PathBuf,
    // Keep every ancestor alive and deny DELETE sharing for the complete lifetime.
    directories: DirectoryGuard,
    file: File,
}

impl OwnedSnapshot {
    pub(crate) fn create(
        path: &Path,
        workspace: &Path,
        bytes: &[u8],
    ) -> Result<Self, SnapshotCreateError> {
        #[cfg(windows)]
        {
            let parent = path
                .parent()
                .filter(|_| path.is_absolute())
                .ok_or_else(|| error(path, WorkspaceErrorKind::InvalidRoot))?;
            let name = path
                .file_name()
                .and_then(OsStr::to_str)
                .filter(|name| valid_name(name))
                .ok_or_else(|| error(path, WorkspaceErrorKind::InvalidName))?;
            // The complete ancestry is resolved without following reparse points.
            // Identity comparison handles casing, verbatim spelling and short-name aliases.
            let workspace_guard =
                DirectoryGuard::acquire_with_root_sharing(workspace, false, true)?;
            let workspace_id = windows::identity(workspace_guard.root_file(workspace)?)
                .map_err(|e| WorkspaceError::io(workspace, e))?;
            let directories = DirectoryGuard::acquire_with_root_sharing(parent, false, true)?;
            for (ancestor, handle) in &directories.handles {
                let id = windows::identity(handle).map_err(|e| WorkspaceError::io(ancestor, e))?;
                if id == workspace_id {
                    return Err(error(path, WorkspaceErrorKind::InvalidRoot).into());
                }
            }
            let parent_file = directories.root_file(parent)?;
            check_directory(parent_file, parent)?;
            checkpoint("snapshot_before_create", path);
            let created = windows::create_snapshot(parent_file, OsStr::new(name));
            checkpoint("snapshot_after_create", path);
            let file = created.map_err(|e| WorkspaceError::io(path, e))?;
            let owned = Self {
                path: path.to_owned(),
                directories,
                file,
            };
            checkpoint("snapshot_created", path);
            // Attribute-only handles can change an empty directory's reparse state
            // without its WRITE sharing. Recheck the pinned objects after the relative
            // create and before writing; do not infer safety from pathname spellings.
            let written = owned
                .directories
                .handles
                .iter()
                .try_for_each(|(ancestor, handle)| check_directory(handle, ancestor))
                .and_then(|()| write_bytes(&owned.file, path, bytes));
            if let Err(cause) = written {
                return Err(SnapshotCreateError {
                    cause,
                    snapshot: Some(Box::new(owned)),
                });
            }
            Ok(owned)
        }
        #[cfg(not(windows))]
        {
            let _ = (workspace, bytes);
            Err(WorkspaceError::io(
                path,
                std::io::Error::new(
                    std::io::ErrorKind::Unsupported,
                    "conversation snapshot ownership requires handle-relative file operations",
                ),
            )
            .into())
        }
    }

    pub(crate) fn remove(self) -> Result<(), WorkspaceError> {
        #[cfg(windows)]
        {
            let Self {
                path,
                directories,
                file,
            } = self;
            dispose_created(file, &path, &directories)
        }
        #[cfg(not(windows))]
        {
            let _ = (self.directories, self.file);
            Err(WorkspaceError::io(
                &self.path,
                std::io::Error::new(
                    std::io::ErrorKind::Unsupported,
                    "conversation snapshot ownership requires handle-relative file operations",
                ),
            ))
        }
    }
}

#[cfg(windows)]
pub(super) fn dispose_created(
    file: File,
    path: &Path,
    _directories: &DirectoryGuard,
) -> Result<(), WorkspaceError> {
    // FILE_CREATE returned this DELETE-capable handle, which has never been released.
    // There is no check/delete pathname gap and no deletion of a replacement object.
    windows::dispose_entry(&file).map_err(|e| WorkspaceError::io(path, e))?;
    drop(file);
    // Closing File supplies no deletion result. Parents remain pinned throughout this
    // existence check; a remaining or replaced name is reported and never deleted again.
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(WorkspaceError::io(path, e)),
        Ok(_) => Err(error(path, WorkspaceErrorKind::CleanupIncomplete)),
    }
}

#[cfg(all(test, windows))]
mod tests {
    // The fixtures are small, exclusively reserved target children. Test setup failure
    // must terminate the test immediately, with no fallback or skipped assertion.
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::Workspace;
    use std::cell::{Cell, RefCell};
    use std::os::windows::fs::OpenOptionsExt;
    use std::rc::Rc;
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);

    struct Tree {
        base: PathBuf,
        workspace: PathBuf,
    }
    impl Tree {
        fn new() -> Self {
            let target =
                fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target"))
                    .unwrap();
            let base = loop {
                let candidate = target.join(format!(
                    "t046-snapshot-{}-{}",
                    std::process::id(),
                    NEXT.fetch_add(1, Ordering::Relaxed)
                ));
                match fs::create_dir(&candidate) {
                    Ok(()) => break candidate,
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                    Err(e) => panic!("reserve snapshot fixture: {e}"),
                }
            };
            let workspace = base.join("작업 space 😀");
            fs::create_dir(&workspace).unwrap();
            Workspace::prepare(&workspace, vec![]).unwrap();
            Self { base, workspace }
        }
        fn finish(self) {
            Workspace::cleanup(&self.workspace).unwrap();
            fs::remove_dir(&self.base).unwrap();
            assert!(!self.base.exists());
        }
        fn finish_empty(self) {
            assert_eq!(fs::read_dir(&self.workspace).unwrap().count(), 0);
            fs::remove_dir(&self.workspace).unwrap();
            fs::remove_dir(&self.base).unwrap();
            assert!(!self.base.exists());
        }
    }

    #[test]
    fn snapshot_keeps_its_name_but_allows_reading_and_byte_changes() {
        let tree = Tree::new();
        let path = tree.base.join("지식 😀.json");
        let snapshot = OwnedSnapshot::create(&path, &tree.workspace, b"fake snapshot").unwrap();
        // T046 decision 6/AC12: this exact created name is owned until explicit cleanup.
        assert_eq!(fs::read(&path).unwrap(), b"fake snapshot");
        assert!(fs::rename(&path, tree.base.join("moved.json")).is_err());
        assert!(fs::remove_file(&path).is_err());
        // T046 AC15: ownership of the name does NOT prove immutable snapshot bytes.
        fs::write(&path, b"changed fake bytes").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"changed fake bytes");
        snapshot.remove().unwrap();
        assert!(!path.exists());
        tree.finish();
    }

    #[test]
    fn existing_snapshot_and_workspace_descendant_are_refused_before_creation() {
        let tree = Tree::new();
        let path = tree.base.join("existing.json");
        fs::write(&path, b"existing fake bytes").unwrap();
        let failed = OwnedSnapshot::create(&path, &tree.workspace, b"new bytes");
        assert!(matches!(
            failed,
            Err(SnapshotCreateError { snapshot: None, .. })
        ));
        assert_eq!(fs::read(&path).unwrap(), b"existing fake bytes");
        fs::remove_file(&path).unwrap();
        fs::create_dir(tree.workspace.join("child")).unwrap();
        // T046 AC2: compare filesystem identities, not case-sensitive strings.
        let inside = tree.workspace.join("child/inside.json");
        let case_alias = PathBuf::from(inside.to_str().unwrap().to_uppercase());
        let failed = OwnedSnapshot::create(&case_alias, &tree.workspace, b"new bytes");
        assert!(matches!(
            failed,
            Err(SnapshotCreateError {
                cause: WorkspaceError {
                    kind: WorkspaceErrorKind::InvalidRoot,
                    ..
                },
                snapshot: None
            })
        ));
        assert!(!inside.exists());
        tree.finish();
    }

    #[test]
    fn snapshot_parent_link_is_refused_and_external_content_survives() {
        let tree = Tree::new();
        let external = tree.base.join("outside");
        let alias = tree.base.join("alias");
        fs::create_dir(&external).unwrap();
        fs::create_dir(&alias).unwrap();
        super::super::attack_tests::reparse(&alias, Some(&external));
        let failed = OwnedSnapshot::create(&alias.join("new.json"), &tree.workspace, b"new bytes");
        // T046 decision 6: do not follow a caller/agent-created parent alias.
        assert!(matches!(
            failed,
            Err(SnapshotCreateError {
                cause: WorkspaceError {
                    kind: WorkspaceErrorKind::Link,
                    ..
                },
                snapshot: None
            })
        ));
        assert_eq!(fs::read_dir(&external).unwrap().count(), 0);
        super::super::attack_tests::reparse(&alias, None);
        fs::remove_dir(&alias).unwrap();
        fs::remove_dir(&external).unwrap();
        tree.finish();
    }

    #[test]
    fn snapshot_parent_reparse_at_create_never_writes_into_the_target() {
        for transient in [false, true] {
            let tree = Tree::new();
            let parent = tree.base.join("snapshot-parent");
            let outside = tree.base.join("outside");
            fs::create_dir(&parent).unwrap();
            fs::create_dir(&outside).unwrap();
            fs::write(outside.join("sentinel"), b"fake external bytes").unwrap();
            let path = parent.join("snapshot.json");
            let target = outside.clone();
            let changed_parent = parent.clone();
            let hits = Rc::new(Cell::new(0));
            let observed = hits.clone();
            let result = super::super::race_tests::with_hook(
                move |point, _| {
                    if point == "snapshot_before_create" {
                        // Same race as T033 empty_root_reparse_before_marker_create.
                        // The parent's kind was already checked, and its handle is live.
                        super::super::attack_tests::reparse(&changed_parent, Some(&target));
                        observed.set(observed.get() + 1);
                    } else if transient && point == "snapshot_after_create" {
                        super::super::attack_tests::reparse(&changed_parent, None);
                        observed.set(observed.get() + 1);
                    }
                },
                || OwnedSnapshot::create(&path, &tree.workspace, b"new fake snapshot bytes"),
            );
            // T046 decision 6 / T033 path safety: a transient restoration cannot turn
            // a write outside the owned parent into success. The target is untouched.
            assert_eq!(hits.get(), if transient { 2 } else { 1 });
            assert_eq!(
                fs::read(outside.join("sentinel")).unwrap(),
                b"fake external bytes"
            );
            assert_eq!(fs::read_dir(&outside).unwrap().count(), 1);
            if !transient {
                super::super::attack_tests::reparse(&parent, None);
            }
            match result {
                Err(failed) => {
                    if let Some(snapshot) = failed.snapshot {
                        (*snapshot).remove().unwrap();
                    }
                }
                Ok(snapshot) => {
                    assert!(transient, "persistent parent junction must be rejected");
                    // If Windows created in the original object while it was transiently
                    // reparse-marked, the observable file must be here, never in target.
                    assert_eq!(fs::read(&path).unwrap(), b"new fake snapshot bytes");
                    snapshot.remove().unwrap();
                }
            }
            assert_eq!(fs::read_dir(&parent).unwrap().count(), 0);
            fs::remove_file(outside.join("sentinel")).unwrap();
            fs::remove_dir(&outside).unwrap();
            fs::remove_dir(&parent).unwrap();
            tree.finish();
        }
    }

    #[test]
    fn failed_snapshot_disposal_keeps_the_cause_and_the_remaining_name() {
        let tree = Tree::new();
        let path = tree.base.join("read-only.json");
        let snapshot = OwnedSnapshot::create(&path, &tree.workspace, b"fake snapshot").unwrap();
        let original_permissions = fs::metadata(&path).unwrap().permissions();
        let mut permissions = original_permissions.clone();
        permissions.set_readonly(true);
        fs::set_permissions(&path, permissions).unwrap();
        let error = snapshot.remove().unwrap_err();
        // T046 AC12: failed cleanup is not success; do not clear file attributes.
        assert_eq!(error.path, path);
        assert!(matches!(error.kind, WorkspaceErrorKind::Io(_)));
        assert_eq!(fs::read(&path).unwrap(), b"fake snapshot");
        fs::set_permissions(&path, original_permissions).unwrap();
        fs::remove_file(&path).unwrap();
        tree.finish();
    }

    #[test]
    fn snapshot_write_failure_retains_owned_handle_for_ordered_cleanup() {
        let tree = Tree::new();
        let path = tree.base.join("partial.json");
        let retained = Rc::new(RefCell::new(None::<File>));
        let capture = retained.clone();
        let hits = Rc::new(Cell::new(0));
        let observed = hits.clone();
        let result = super::super::race_tests::with_hook(
            move |point, path| {
                if point != "snapshot_created" {
                    return;
                }
                observed.set(observed.get() + 1);
                let blocker = OpenOptions::new()
                    .read(true)
                    .share_mode(7)
                    .open(path)
                    .unwrap();
                // T047's real byte-range lock forces WriteFile to return OS error 33.
                blocker.try_lock().unwrap();
                *capture.borrow_mut() = Some(blocker);
            },
            || OwnedSnapshot::create(&path, &tree.workspace, b"fake desired bytes"),
        );
        let failed = match result {
            Err(e) => e,
            Ok(_) => panic!("write lock was not enforced"),
        };
        assert_eq!(hits.get(), 1);
        assert!(
            matches!(&failed.cause.kind, WorkspaceErrorKind::Io(e) if e.raw_os_error == Some(33))
        );
        drop(retained.borrow_mut().take());
        let owned = *failed.snapshot.unwrap();
        // T046 decision 6: snapshot failure still permits workspace -> snapshot order.
        Workspace::cleanup(&tree.workspace).unwrap();
        assert!(path.exists());
        owned.remove().unwrap();
        assert!(!path.exists());
        fs::remove_dir(&tree.base).unwrap();
    }

    #[test]
    fn empty_preparation_write_failure_removes_only_its_created_marker() {
        for cleanup_fails in [false, true] {
            let tree = Tree::new();
            Workspace::cleanup(&tree.workspace).unwrap();
            fs::create_dir(&tree.workspace).unwrap();
            let retained = Rc::new(RefCell::new(None::<File>));
            let capture = retained.clone();
            let original = Rc::new(RefCell::new(None));
            let permissions_capture = original.clone();
            let hits = Rc::new(Cell::new(0));
            let observed = hits.clone();
            let failed = super::super::race_tests::with_hook(
                move |point, path| {
                    if point == "prepare_empty_marker_created" {
                        observed.set(observed.get() + 1);
                        let blocker = OpenOptions::new()
                            .read(true)
                            .share_mode(7)
                            .open(path)
                            .unwrap();
                        blocker.try_lock().unwrap();
                        *capture.borrow_mut() = Some(blocker);
                    } else if point == "prepare_empty_marker_failed" {
                        drop(capture.borrow_mut().take());
                        if cleanup_fails {
                            let before = fs::metadata(path).unwrap().permissions();
                            let mut readonly = before.clone();
                            readonly.set_readonly(true);
                            fs::set_permissions(path, readonly).unwrap();
                            *permissions_capture.borrow_mut() = Some(before);
                        }
                    }
                },
                || Workspace::prepare_empty_for_conversation(&tree.workspace).unwrap_err(),
            );
            assert_eq!(hits.get(), 1);
            assert!(
                matches!(&failed.cause.kind, WorkspaceErrorKind::Io(e) if e.raw_os_error == Some(33))
            );
            let marker = tree.workspace.join(WORKSPACE_MARKER);
            if cleanup_fails {
                // T046 AC2/12: original IO and cleanup IO are both retained; no attribute reset.
                let cleanup_error = failed.cleanup.unwrap().unwrap_err();
                assert_eq!(cleanup_error.path, marker);
                assert!(matches!(cleanup_error.kind, WorkspaceErrorKind::Io(_)));
                assert_eq!(fs::read(&marker).unwrap(), b"");
                fs::set_permissions(&marker, original.borrow_mut().take().unwrap()).unwrap();
                fs::remove_file(&marker).unwrap();
            } else {
                assert_eq!(failed.cleanup, Some(Ok(())));
                assert!(!marker.exists());
            }
            tree.finish_empty();
        }
    }

    #[test]
    fn rejected_empty_preparation_never_removes_a_preexisting_marker() {
        let tree = Tree::new();
        let marker = tree.workspace.join(WORKSPACE_MARKER);
        let before = fs::read(&marker).unwrap();
        let failed = Workspace::prepare_empty_for_conversation(&tree.workspace).unwrap_err();
        // T046 AC2: a nonempty workspace is rejected before creation or cleanup.
        assert_eq!(failed.cause.kind, WorkspaceErrorKind::NotEmpty);
        assert!(failed.cleanup.is_none());
        assert_eq!(fs::read(&marker).unwrap(), before);
        tree.finish();
    }
}
