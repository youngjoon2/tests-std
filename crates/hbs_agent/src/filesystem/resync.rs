//! T047: no existing file is ever opened for data writes. Removal and creation
//! are separate, handle-anchored operations; a collision between them fails.
use super::*;
use crate::workspace::ManagedAttachment;
use crate::{Resync, ResyncError, ResyncErrorKind, ResyncedDocument, RetiredAttachment};

fn failure(path: &Path, kind: ResyncErrorKind) -> ResyncError {
    ResyncError {
        path: path.to_owned(),
        kind,
    }
}

fn io_failure(path: &Path, cause: std::io::Error) -> ResyncError {
    WorkspaceError::io(path, cause).into()
}

fn matching(root: &Path, name: &str, candidates: &[&str]) -> Result<bool, WorkspaceError> {
    for candidate in candidates {
        if same_name(OsStr::new(name), candidate)
            .map_err(|e| WorkspaceError::io(&root.join(name), e))?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(crate) fn resync(
    root: &Path,
    previous: &[ManagedAttachment],
    attachments: &[Attachment],
) -> Result<(Resync, Vec<ManagedAttachment>), WorkspaceError> {
    validate_attachments(root, attachments)?;
    // Resolve all case comparisons before any disk mutations too.
    let desired_names: Vec<_> = attachments.iter().map(|a| a.name.as_str()).collect();
    let previous_names: Vec<_> = previous.iter().map(|a| a.name.as_str()).collect();
    let retire: Vec<_> = previous
        .iter()
        .map(|a| matching(root, &a.name, &desired_names).map(|keep| !keep))
        .collect::<Result<_, _>>()?;
    let replace: Vec<_> = attachments
        .iter()
        .map(|a| matching(root, &a.name, &previous_names))
        .collect::<Result<_, _>>()?;
    let guard = guard_resync_owned(root)?;
    checkpoint("resync_owned", root);
    let mut report = Resync {
        documents: Vec::new(),
        retired: Vec::new(),
    };
    let mut managed = Vec::new();
    for (old, retire) in previous.iter().zip(retire) {
        if !retire {
            continue;
        }
        let result = remove_slot(root, &guard, &old.name, true, "resync_retire_checked");
        if result.is_err() {
            managed.push(old.clone());
        }
        report.retired.push(RetiredAttachment {
            id: old.id,
            name: old.name.clone(),
            result,
        });
    }
    for (attachment, replace) in attachments.iter().zip(replace) {
        let path = root.join(&attachment.name);
        let mut created = false;
        let result = remove_slot(
            root,
            &guard,
            &attachment.name,
            replace,
            "resync_slot_checked",
        )
        .and_then(|()| {
            checkpoint("resync_before_create", &path);
            let file = create_new(root, &guard.directories, &attachment.name)?;
            created = true;
            checkpoint("resync_created", &path);
            write_bytes(&file, &path, attachment.document.as_bytes())?;
            // The data write targets the newly created object even if attributes
            // were changed through a metadata-only handle. Never claim a link is
            // a successfully synchronized regular file.
            let meta = file.metadata().map_err(|e| io_failure(&path, e))?;
            if is_link(&meta) || !meta.is_file() {
                return Err(failure(&path, ResyncErrorKind::Changed));
            }
            Ok(())
        });
        if replace || created {
            managed.push(ManagedAttachment {
                id: attachment.id,
                name: attachment.name.clone(),
            });
        }
        report.documents.push(ResyncedDocument {
            id: attachment.id,
            name: attachment.name.clone(),
            base_revision: attachment.revision,
            result,
        });
    }
    Ok((report, managed))
}

#[cfg(windows)]
fn kind(file: &File, path: &Path) -> Result<EntryKind, ResyncError> {
    let meta = file.metadata().map_err(|e| io_failure(path, e))?;
    Ok(if is_link(&meta) {
        EntryKind::Link
    } else if meta.is_dir() {
        EntryKind::Directory
    } else if meta.is_file() {
        EntryKind::File
    } else {
        EntryKind::Other
    })
}

#[cfg(windows)]
fn remove_slot(
    root: &Path,
    guard: &OwnedGuard,
    name: &str,
    owned_name: bool,
    checked: &'static str,
) -> Result<(), ResyncError> {
    let path = root.join(name);
    let parent = guard.directories.root_file(root)?;
    let inspected = match windows::inspect_entry(parent, OsStr::new(name)) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(io_failure(&path, e)),
    };
    let observed_kind = kind(&inspected, &path)?;
    match observed_kind {
        EntryKind::Directory => return Err(failure(&path, ResyncErrorKind::Directory)),
        EntryKind::Other => return Err(failure(&path, ResyncErrorKind::Other)),
        EntryKind::File if !owned_name => return Err(failure(&path, ResyncErrorKind::Occupied)),
        _ => {}
    }
    let identity = windows::identity(&inspected).map_err(|e| io_failure(&path, e))?;
    checkpoint(checked, &path);
    let pinned = windows::pin_entry(parent, OsStr::new(name)).map_err(|e| io_failure(&path, e))?;
    let pinned_id = windows::identity(&pinned).map_err(|e| io_failure(&path, e))?;
    if identity != pinned_id || kind(&pinned, &path)? != observed_kind {
        return Err(failure(&path, ResyncErrorKind::Changed));
    }
    // The original reference survived the open/identity comparison (no ID reuse).
    // Release it before closing the deletion handle so it cannot defer removal.
    drop(inspected);
    checkpoint("resync_before_dispose", &path);
    if kind(&pinned, &path)? != observed_kind {
        return Err(failure(&path, ResyncErrorKind::Changed));
    }
    windows::dispose_entry(&pinned).map_err(|e| io_failure(&path, e))?;
    drop(pinned);
    // No path-based retry: another actor may have inserted an item after close.
    // A later FILE_CREATE rejects it. Retiring also reports an unresolved name.
    match windows::inspect_entry(parent, OsStr::new(name)) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(io_failure(&path, e)),
        Ok(_) => Err(failure(&path, ResyncErrorKind::Changed)),
    }
}

#[cfg(not(windows))]
fn remove_slot(
    root: &Path,
    _guard: &OwnedGuard,
    name: &str,
    _owned_name: bool,
    _checked: &'static str,
) -> Result<(), ResyncError> {
    Err(io_failure(
        &root.join(name),
        std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "workspace resync requires Windows handle-relative operations",
        ),
    ))
}
