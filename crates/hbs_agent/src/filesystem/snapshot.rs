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
            let created = windows::create_snapshot(parent_file, OsStr::new(name));
            let file = created.map_err(|e| WorkspaceError::io(path, e))?;
            let owned = Self {
                path: path.to_owned(),
                directories,
                file,
            };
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
