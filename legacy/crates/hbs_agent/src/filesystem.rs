use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
#[cfg(not(windows))]
use std::ffi::OsString;
use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};

use crate::{
    Attachment, CleanupError, EntryKind, ExtraEntry, ExtraListing, MAX_EXTRA_DEPTH,
    MAX_EXTRA_ENTRIES, MAX_RESULT_BYTES, WORKSPACE_MARKER, WorkspaceError, WorkspaceErrorKind,
};

#[cfg(windows)]
mod windows;

mod resync;
pub(crate) use resync::resync;
mod snapshot;
pub(crate) use snapshot::OwnedSnapshot;

#[cfg(windows)]
use windows::DirectoryEntry;

#[cfg(not(windows))]
struct DirectoryEntry {
    name: OsString,
    kind: EntryKind,
    size: Option<u64>,
}

#[cfg(all(test, windows))]
#[path = "filesystem/tests.rs"]
mod race_tests;

#[cfg(all(test, windows))]
#[path = "filesystem/attack_tests.rs"]
mod attack_tests;

#[cfg(all(test, windows))]
#[path = "filesystem/resync_probe_tests.rs"]
mod resync_probe_tests;

#[cfg(all(test, windows))]
#[path = "filesystem/resync_tests.rs"]
mod resync_tests;

#[cfg(all(test, windows))]
fn checkpoint(point: &'static str, path: &Path) {
    race_tests::checkpoint(point, path);
}

#[cfg(not(all(test, windows)))]
fn checkpoint(_point: &'static str, _path: &Path) {}

fn error(path: &Path, kind: WorkspaceErrorKind) -> WorkspaceError {
    WorkspaceError::new(path, kind)
}

fn metadata(path: &Path) -> Result<Metadata, WorkspaceError> {
    fs::symlink_metadata(path).map_err(|e| WorkspaceError::io(path, e))
}

fn is_link(meta: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // FILE_ATTRIBUTE_REPARSE_POINT includes junctions and unknown reparse tags.
        meta.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        meta.file_type().is_symlink()
    }
}

fn link_is_directory(meta: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // symlink_metadata().is_dir() is false for junctions; use the directory attribute
        // of the reparse entry itself, without resolving its destination.
        meta.file_attributes() & 0x10 != 0
    }
    #[cfg(not(windows))]
    {
        let _ = meta;
        false
    }
}

fn open_read(path: &Path, directory: bool) -> Result<File, WorkspaceError> {
    open_entry(path, directory, false)
}

fn open_entry(path: &Path, directory: bool, delete: bool) -> Result<File, WorkspaceError> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // OPEN_REPARSE_POINT inspects the entry itself. BACKUP_SEMANTICS is required
        // only for directories: applying backup intent to result/marker file reads can
        // bypass another handle's sharing denial with an elevated Windows token (T033 F1).
        // Share only READ: hold this name against writes/deletion during inspection/use.
        options
            .custom_flags(0x0020_0000 | if directory { 0x0200_0000 } else { 0 })
            .share_mode(1);
        if directory {
            // FILE_LIST_DIRECTORY | FILE_READ_ATTRIBUTES: an attributes-only handle is
            // exempt from sharing restrictions and would not pin the path against rename.
            options.access_mode(0x81 | if delete { 0x0001_0000 } else { 0 });
        }
    }
    #[cfg(not(windows))]
    let _ = delete;
    let file = options
        .open(path)
        .map_err(|e| WorkspaceError::io(path, e))?;
    let meta = file.metadata().map_err(|e| WorkspaceError::io(path, e))?;
    if is_link(&meta) {
        return Err(error(path, WorkspaceErrorKind::Link));
    }
    if directory && !meta.is_dir() {
        return Err(error(path, WorkspaceErrorKind::NotDirectory));
    }
    if !directory && !meta.is_file() {
        return Err(error(path, WorkspaceErrorKind::NotFile));
    }
    Ok(file)
}

/// Pins every directory from the filesystem root through the workspace on Windows.
/// No canonicalize-before-validation: that would follow a replaced ancestor junction.
pub(crate) struct DirectoryGuard {
    handles: Vec<(PathBuf, File)>,
}

impl DirectoryGuard {
    fn acquire(root: &Path, cleanup: bool) -> Result<Self, WorkspaceError> {
        Self::acquire_with_root_sharing(root, cleanup, false)
    }

    fn acquire_with_root_sharing(
        root: &Path,
        cleanup: bool,
        share_root_writes: bool,
    ) -> Result<Self, WorkspaceError> {
        if !root.is_absolute() || root.parent().is_none() {
            return Err(error(root, WorkspaceErrorKind::InvalidRoot));
        }
        let mut path = PathBuf::new();
        let mut handles: Vec<(PathBuf, File)> = Vec::new();
        for component in root.components() {
            match component {
                Component::ParentDir | Component::CurDir => {
                    return Err(error(root, WorkspaceErrorKind::InvalidRoot));
                }
                Component::Prefix(prefix) => {
                    #[cfg(windows)]
                    if !matches!(
                        prefix.kind(),
                        std::path::Prefix::Disk(_) | std::path::Prefix::VerbatimDisk(_)
                    ) {
                        // A local app-data workspace must not open device or network namespaces.
                        return Err(error(root, WorkspaceErrorKind::InvalidRoot));
                    }
                    path.push(prefix.as_os_str());
                    continue;
                }
                _ => path.push(component.as_os_str()),
            }
            let is_root = path == root;
            #[cfg(windows)]
            let file = if let Some((parent_path, parent)) = handles.last() {
                check_directory(parent, parent_path)?;
                // Resolve ONE component from the live parent object, never an absolute
                // path through previously inspected ancestors (T033 r3 transient junction).
                checkpoint("before_child_open", &path);
                let opened = windows::open_directory(
                    parent,
                    component.as_os_str(),
                    is_root && !share_root_writes,
                    cleanup && is_root,
                    false,
                );
                checkpoint("after_child_open", &path);
                let file = opened.map_err(|e| WorkspaceError::io(&path, e))?;
                check_directory(parent, parent_path)?;
                file
            } else {
                use std::os::windows::fs::OpenOptionsExt;
                // Only the local drive root has no parent handle. Deny its deletion,
                // but share WRITE so sibling operations outside the workspace can proceed.
                OpenOptions::new()
                    .access_mode(0x81)
                    .share_mode(3)
                    .custom_flags(0x0220_0000)
                    .open(&path)
                    .map_err(|e| WorkspaceError::io(&path, e))?
            };
            #[cfg(not(windows))]
            let file = {
                let _ = share_root_writes;
                open_entry(&path, true, cleanup && is_root)?
            };
            check_directory(&file, &path)?;
            handles.push((path.clone(), file));
            checkpoint("directory_pinned", &path);
        }
        Ok(Self { handles })
    }

    fn root_file(&self, root: &Path) -> Result<&File, WorkspaceError> {
        self.handles
            .last()
            .map(|(_, file)| file)
            .ok_or_else(|| error(root, WorkspaceErrorKind::InvalidRoot))
    }

    #[cfg(windows)]
    fn delete_root_on_close(&mut self, root: &Path) -> Result<(), WorkspaceError> {
        // The caller MUST keep the verified marker open without DELETE sharing across
        // this handoff. An open child prevents renaming the root; its presence prevents
        // converting the root to a reparse point. No ancestor denies WRITE sharing.
        self.handles.pop();
        checkpoint("root_handoff", root);
        let parent = self.root_file(root)?;
        let name = root
            .file_name()
            .ok_or_else(|| error(root, WorkspaceErrorKind::InvalidRoot))?;
        let file = windows::open_directory(parent, name, true, true, true)
            .map_err(|e| WorkspaceError::io(root, e))?;
        check_directory(&file, root)?;
        self.handles.push((root.to_owned(), file));
        Ok(())
    }
}

fn check_directory(file: &File, path: &Path) -> Result<(), WorkspaceError> {
    let meta = file.metadata().map_err(|e| WorkspaceError::io(path, e))?;
    if is_link(&meta) {
        Err(error(path, WorkspaceErrorKind::Link))
    } else if !meta.is_dir() {
        Err(error(path, WorkspaceErrorKind::NotDirectory))
    } else {
        Ok(())
    }
}

/// Persistent application directory: inspect/pin ancestors, never enumerate its
/// contents or claim cleanup ownership. Missing children are allowed on probes.
pub(crate) fn persistent_directory(
    base: &Path,
    children: &[&str],
    create: bool,
) -> Result<PathBuf, WorkspaceError> {
    let mut path = base.to_owned();
    let mut guard = DirectoryGuard::acquire(&path, false)?;
    for (index, name) in children.iter().enumerate() {
        if !valid_name(name) {
            return Err(error(&path, WorkspaceErrorKind::InvalidRoot));
        }
        path.push(name);
        match fs::symlink_metadata(&path) {
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                if !create {
                    for remaining in &children[index + 1..] {
                        path.push(remaining);
                    }
                    return Ok(path);
                }
                // Parent remains pinned across creation. A competing creator is
                // accepted only after the same directory/reparse checks below.
                if let Err(e) = fs::create_dir(&path)
                    && e.kind() != std::io::ErrorKind::AlreadyExists
                {
                    return Err(WorkspaceError::io(&path, e));
                }
            }
            Err(e) => return Err(WorkspaceError::io(&path, e)),
        }
        let next = DirectoryGuard::acquire(&path, false)?;
        guard = next;
    }
    drop(guard);
    Ok(path)
}

pub(crate) struct OwnedGuard {
    directories: DirectoryGuard,
    marker: File,
}

pub(crate) fn same_name(actual: &OsStr, expected: &str) -> Result<bool, std::io::Error> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        // Windows ordinal casing avoids conflating distinct names such as sharp-s and SS.
        // API contract: https://learn.microsoft.com/windows/win32/api/stringapiset/nf-stringapiset-comparestringordinal
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn CompareStringOrdinal(
                a: *const u16,
                a_count: i32,
                b: *const u16,
                b_count: i32,
                ignore_case: i32,
            ) -> i32;
        }
        let a: Vec<u16> = actual.encode_wide().chain([0]).collect();
        let b: Vec<u16> = expected.encode_utf16().chain([0]).collect();
        // SAFETY: both vectors are live NUL-terminated UTF-16 buffers. Names supplied by
        // the filesystem or validated attachments cannot contain embedded NUL.
        match unsafe { CompareStringOrdinal(a.as_ptr(), -1, b.as_ptr(), -1, 1) } {
            2 => Ok(true),
            1 | 3 => Ok(false),
            _ => Err(std::io::Error::last_os_error()),
        }
    }
    #[cfg(not(windows))]
    {
        Ok(actual == expected)
    }
}

pub(crate) fn valid_name(name: &str) -> bool {
    if name.is_empty()
        || name == "."
        || name == ".."
        || name.ends_with(['.', ' '])
        || name.encode_utf16().count() > 255
        || name
            .chars()
            .any(|c| c.is_control() || "<>:\"/\\|?*~".contains(c))
    {
        return false;
    }
    let stem = name
        .split_once('.')
        .map_or(name, |(stem, _)| stem)
        .trim_end_matches(' ')
        .to_uppercase();
    if matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) {
        return false;
    }
    let suffix = stem
        .strip_prefix("COM")
        .or_else(|| stem.strip_prefix("LPT"));
    !matches!(
        suffix,
        Some("1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³")
    )
}

fn validate_attachments(root: &Path, attachments: &[Attachment]) -> Result<(), WorkspaceError> {
    let mut names = BTreeSet::from([WORKSPACE_MARKER.to_uppercase()]);
    let mut original_names = vec![WORKSPACE_MARKER];
    let mut ids = BTreeSet::new();
    for attachment in attachments {
        let path = root.join(&attachment.name);
        if !valid_name(&attachment.name) {
            return Err(error(&path, WorkspaceErrorKind::InvalidName));
        }
        // Conservative Unicode case folding; never normalize the actual filename.
        if !names.insert(attachment.name.to_uppercase()) {
            return Err(error(&path, WorkspaceErrorKind::DuplicateName));
        }
        for previous in &original_names {
            if same_name(OsStr::new(&attachment.name), previous)
                .map_err(|e| WorkspaceError::io(&path, e))?
            {
                return Err(error(&path, WorkspaceErrorKind::DuplicateName));
            }
        }
        original_names.push(&attachment.name);
        if !ids.insert(attachment.id) {
            return Err(error(
                &path,
                WorkspaceErrorKind::DuplicateDocument(attachment.id),
            ));
        }
    }
    Ok(())
}

fn marker_bytes(root: &Path, guard: &DirectoryGuard) -> Result<Vec<u8>, WorkspaceError> {
    // Called only while every ancestor is pinned and verified. Binding to the canonical
    // root prevents a marker copied into another directory from authorizing its deletion.
    let path = fs::canonicalize(root).map_err(|e| WorkspaceError::io(root, e))?;
    let mut bytes = b"hbstudio workspace ownership\nversion=2\n".to_vec();
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        // A copied marker at the same pathname must not authorize a replacement root.
        bytes.extend_from_slice(
            &windows::identity(guard.root_file(root)?).map_err(|e| WorkspaceError::io(root, e))?,
        );
        for unit in path.as_os_str().encode_wide() {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
    }
    #[cfg(not(windows))]
    {
        let _ = guard;
        bytes.extend_from_slice(path.as_os_str().as_encoded_bytes());
    }
    Ok(bytes)
}

fn create_new(root: &Path, guard: &DirectoryGuard, name: &str) -> Result<File, WorkspaceError> {
    let path = root.join(name);
    #[cfg(windows)]
    let file = windows::create_file(guard.root_file(root)?, OsStr::new(name));
    #[cfg(not(windows))]
    let file = OpenOptions::new().write(true).create_new(true).open(&path);
    file.map_err(|e| WorkspaceError::io(&path, e))
}

fn write_bytes(mut file: &File, path: &Path, bytes: &[u8]) -> Result<(), WorkspaceError> {
    file.write_all(bytes)
        .map_err(|e| WorkspaceError::io(path, e))?;
    file.sync_all().map_err(|e| WorkspaceError::io(path, e))
}

fn prepare_directory(
    root: &Path,
    attachments: &[Attachment],
) -> Result<DirectoryGuard, WorkspaceError> {
    validate_attachments(root, attachments)?;
    let guard = DirectoryGuard::acquire(root, false)?;
    checkpoint("prepare_pinned", root);
    let (_, not_empty) = names(guard.root_file(root)?, root, 0)?;
    if not_empty {
        return Err(error(root, WorkspaceErrorKind::NotEmpty));
    }
    // The first create is relative to the actual root object, including the interval in
    // which the empty root could be changed to a reparse point using attribute-only access.
    checkpoint("before_marker_create", root);
    Ok(guard)
}

fn initialize_marker(
    root: &Path,
    guard: &DirectoryGuard,
    marker: &File,
) -> Result<(), WorkspaceError> {
    check_directory(guard.root_file(root)?, root)?;
    write_bytes(
        marker,
        &root.join(WORKSPACE_MARKER),
        &marker_bytes(root, guard)?,
    )
}

pub(crate) fn prepare(root: &Path, attachments: &[Attachment]) -> Result<(), WorkspaceError> {
    let guard = prepare_directory(root, attachments)?;
    let marker = create_new(root, &guard, WORKSPACE_MARKER)?;
    // Keep the marker open (no DELETE sharing) until all writes finish. Every ancestor
    // and the root then contains a pinned child and cannot become an empty junction.
    initialize_marker(root, &guard, &marker)?;
    for attachment in attachments {
        let file = create_new(root, &guard, &attachment.name)?;
        write_bytes(
            &file,
            &root.join(&attachment.name),
            attachment.document.as_bytes(),
        )?;
    }
    Ok(())
}

/// The conversation starts with no attachments. A failed marker write can therefore
/// dispose its only created object without requiring a valid marker to authorize it.
pub(crate) fn prepare_empty_for_conversation(
    root: &Path,
) -> Result<(), crate::workspace::EmptyPreparationError> {
    #[cfg(windows)]
    {
        let guard = prepare_directory(root, &[])?;
        let path = root.join(WORKSPACE_MARKER);
        let marker =
            windows::create_owned_file(guard.root_file(root)?, OsStr::new(WORKSPACE_MARKER))
                .map_err(|e| WorkspaceError::io(&path, e))?;
        checkpoint("prepare_empty_marker_created", &path);
        if let Err(cause) = initialize_marker(root, &guard, &marker) {
            checkpoint("prepare_empty_marker_failed", &path);
            return Err(crate::workspace::EmptyPreparationError {
                cause,
                cleanup: Some(snapshot::dispose_created(marker, &path, &guard).map_err(Box::new)),
            });
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        Err(WorkspaceError::io(
            root,
            std::io::Error::new(
                std::io::ErrorKind::Unsupported,
                "conversation workspace preparation requires handle-relative file operations",
            ),
        )
        .into())
    }
}

pub(crate) fn guard_owned(root: &Path) -> Result<OwnedGuard, WorkspaceError> {
    owned(root, false)
}

fn guard_resync_owned(root: &Path) -> Result<OwnedGuard, WorkspaceError> {
    // A live marker pins the root against replacement/conversion after validation.
    // Allow root WRITE sharing for resync: agents may replace child names, and
    // every actual deletion/create is bound to a verified handle, not this lock.
    let guard = DirectoryGuard::acquire_with_root_sharing(root, false, true)?;
    owned_with_guard(root, false, guard)
}

fn owned(root: &Path, cleanup: bool) -> Result<OwnedGuard, WorkspaceError> {
    let guard = DirectoryGuard::acquire(root, cleanup)?;
    owned_with_guard(root, cleanup, guard)
}

fn owned_with_guard(
    root: &Path,
    cleanup: bool,
    guard: DirectoryGuard,
) -> Result<OwnedGuard, WorkspaceError> {
    let path = root.join(WORKSPACE_MARKER);
    #[cfg(windows)]
    let mut marker = windows::read_file(guard.root_file(root)?, OsStr::new(WORKSPACE_MARKER))
        .map_err(|e| WorkspaceError::io(&path, e))?;
    #[cfg(not(windows))]
    let mut marker = open_read(&path, false)?;
    check_directory(guard.root_file(root)?, root)?;
    let meta = marker
        .metadata()
        .map_err(|e| WorkspaceError::io(&path, e))?;
    if is_link(&meta) {
        return Err(error(&path, WorkspaceErrorKind::Link));
    }
    if !meta.is_file() {
        return Err(error(&path, WorkspaceErrorKind::NotFile));
    }
    let expected = marker_bytes(root, &guard)?;
    if meta.len() != expected.len() as u64 {
        return Err(error(&path, WorkspaceErrorKind::NotOwned));
    }
    let mut actual = Vec::new();
    (&mut marker)
        .take(expected.len() as u64 + 1)
        .read_to_end(&mut actual)
        .map_err(|e| WorkspaceError::io(&path, e))?;
    if actual != expected {
        return Err(error(&path, WorkspaceErrorKind::NotOwned));
    }
    checkpoint(
        if cleanup {
            "cleanup_owned"
        } else {
            "collect_pinned"
        },
        root,
    );
    Ok(OwnedGuard {
        directories: guard,
        marker,
    })
}

pub(crate) enum ReadResult {
    Bytes(Vec<u8>),
    TooLarge(u64),
}

pub(crate) fn read_result(path: &Path) -> Result<ReadResult, WorkspaceError> {
    // Preflight handles folders/links explicitly, including dangling links.
    let meta = metadata(path)?;
    if is_link(&meta) {
        return Err(error(path, WorkspaceErrorKind::Link));
    }
    if !meta.is_file() {
        return Err(error(path, WorkspaceErrorKind::NotFile));
    }
    let mut file = open_read(path, false)?;
    let size = file
        .metadata()
        .map_err(|e| WorkspaceError::io(path, e))?
        .len();
    if size > MAX_RESULT_BYTES {
        return Ok(ReadResult::TooLarge(size));
    }
    let mut bytes = Vec::new();
    // Also bound reads if another platform does not provide Windows sharing exclusion.
    (&mut file)
        .take(MAX_RESULT_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| WorkspaceError::io(path, e))?;
    if bytes.len() as u64 > MAX_RESULT_BYTES {
        return Ok(ReadResult::TooLarge(bytes.len() as u64));
    }
    Ok(ReadResult::Bytes(bytes))
}

/// Retains only the lexicographically first `limit` entries, independent of OS order.
/// Windows names AND metadata come from the open object, never a path through a
/// directory that could have become a junction after its kind was inspected.
fn names(
    directory: &File,
    path: &Path,
    limit: usize,
) -> Result<(Vec<DirectoryEntry>, bool), WorkspaceError> {
    let mut names = BTreeMap::new();
    let mut truncated = false;
    let mut retain = |entry: DirectoryEntry| {
        names.insert(entry.name.clone(), entry);
        if names.len() > limit {
            names.pop_last();
            truncated = true;
        }
    };
    check_directory(directory, path)?;
    checkpoint("inventory_before_query", path);
    #[cfg(windows)]
    let result = windows::enumerate_directory(directory, &mut retain)
        .map_err(|e| WorkspaceError::io(path, e));
    #[cfg(not(windows))]
    let result = (|| {
        for entry in fs::read_dir(path).map_err(|e| WorkspaceError::io(path, e))? {
            let entry = entry.map_err(|e| WorkspaceError::io(path, e))?;
            let meta = metadata(&entry.path())?;
            let kind = entry_kind(&meta);
            retain(DirectoryEntry {
                name: entry.file_name(),
                kind,
                size: (kind == EntryKind::File).then(|| meta.len()),
            });
        }
        Ok::<_, WorkspaceError>(())
    })();
    checkpoint("inventory_after_query", path);
    // If a persistent conversion was observed, discard the accumulated records and
    // expose its cause. A transient conversion cannot redirect the handle query either.
    check_directory(directory, path)?;
    result?;
    Ok((names.into_values().collect(), truncated))
}

#[cfg(not(windows))]
fn entry_kind(meta: &Metadata) -> EntryKind {
    if is_link(meta) {
        EntryKind::Link
    } else if meta.is_file() {
        EntryKind::File
    } else if meta.is_dir() {
        EntryKind::Directory
    } else {
        EntryKind::Other
    }
}

pub(crate) fn inventory(root: &Path, guard: &OwnedGuard, excluded: &[&str]) -> ExtraListing {
    let mut listing = ExtraListing::default();
    match guard.directories.root_file(root) {
        Ok(directory) => inventory_dir(root, root, directory, excluded, 0, &mut listing),
        Err(error) => listing.errors.push(error),
    }
    listing
}

fn open_subdirectory(parent: &File, name: &OsStr, path: &Path) -> Result<File, WorkspaceError> {
    #[cfg(windows)]
    let file = windows::open_directory(parent, name, true, false, false)
        .map_err(|e| WorkspaceError::io(path, e))?;
    #[cfg(not(windows))]
    let file = {
        let _ = (parent, name);
        open_read(path, true)?
    };
    check_directory(&file, path)?;
    Ok(file)
}

fn inventory_dir(
    root: &Path,
    dir: &Path,
    directory: &File,
    excluded: &[&str],
    depth: usize,
    listing: &mut ExtraListing,
) {
    let room = MAX_EXTRA_ENTRIES.saturating_sub(listing.entries.len() + listing.errors.len());
    let (names, truncated) = match names(directory, dir, room + excluded.len() + 1) {
        Ok(result) => result,
        Err(error) => {
            if room > 0 {
                listing.errors.push(error);
            } else {
                listing.truncated = true;
            }
            return;
        }
    };
    listing.truncated |= truncated;
    for DirectoryEntry { name, kind, size } in names {
        let path = dir.join(&name);
        let mut skip = false;
        for excluded in excluded {
            match same_name(&name, excluded) {
                Ok(true) => {
                    skip = true;
                    break;
                }
                Ok(false) => {}
                Err(error) => {
                    if listing.entries.len() + listing.errors.len() < MAX_EXTRA_ENTRIES {
                        listing.errors.push(WorkspaceError::io(&path, error));
                    } else {
                        listing.truncated = true;
                    }
                }
            }
        }
        if listing.entries.len() + listing.errors.len() == MAX_EXTRA_ENTRIES {
            if !skip {
                listing.truncated = true;
            }
            continue;
        }
        if !skip {
            let relative_path = match path.strip_prefix(root) {
                Ok(relative) => relative.to_owned(),
                Err(_) => {
                    listing
                        .errors
                        .push(error(&path, WorkspaceErrorKind::InvalidRoot));
                    continue;
                }
            };
            listing.entries.push(ExtraEntry {
                relative_path,
                kind,
                size,
            });
        }
        if kind == EntryKind::Directory {
            if depth == MAX_EXTRA_DEPTH {
                listing.truncated = true;
                continue;
            }
            match open_subdirectory(directory, &name, &path) {
                Ok(child) => inventory_dir(root, &path, &child, &[], depth + 1, listing),
                Err(error) if listing.entries.len() + listing.errors.len() < MAX_EXTRA_ENTRIES => {
                    listing.errors.push(error)
                }
                Err(_) => listing.truncated = true,
            }
        }
    }
}

fn delete_contents(dir: &Path) -> Result<(), WorkspaceError> {
    // Stream, rather than retain a tree proportional to agent-created content.
    for entry in fs::read_dir(dir).map_err(|e| WorkspaceError::io(dir, e))? {
        let entry = entry.map_err(|e| WorkspaceError::io(dir, e))?;
        if same_name(&entry.file_name(), WORKSPACE_MARKER)
            .map_err(|e| WorkspaceError::io(&entry.path(), e))?
        {
            continue;
        }
        let path = entry.path();
        let meta = metadata(&path)?;
        if is_link(&meta) {
            // Never recurse through a reparse point. remove_dir removes a junction itself.
            let result = if link_is_directory(&meta) {
                fs::remove_dir(&path)
            } else {
                fs::remove_file(&path)
            };
            result.map_err(|e| WorkspaceError::io(&path, e))?;
        } else if meta.is_dir() {
            checkpoint("delete_directory_checked", &path);
            // std's Windows remove_dir_all uses handle-based traversal against symlink races.
            // It does not follow directory symlinks. No readonly reset or retry is attempted.
            fs::remove_dir_all(&path).map_err(|e| WorkspaceError::io(&path, e))?;
        } else {
            fs::remove_file(&path).map_err(|e| WorkspaceError::io(&path, e))?;
        }
    }
    Ok(())
}

pub(crate) fn cleanup(root: &Path) -> Result<(), CleanupError> {
    let mut guard = owned(root, true).map_err(|cause| CleanupError {
        cause,
        remaining_root: root.to_owned(),
        remaining: Box::default(),
    })?;
    #[cfg(windows)]
    guard
        .directories
        .delete_root_on_close(root)
        .map_err(|cause| CleanupError {
            cause,
            remaining_root: root.to_owned(),
            remaining: Box::default(),
        })?;
    checkpoint("cleanup_pinned", root);
    if let Err(cause) = delete_contents(root) {
        checkpoint("before_remaining_inventory", root);
        return Err(CleanupError {
            cause,
            remaining_root: root.to_owned(),
            remaining: Box::new(inventory(root, &guard, &[])),
        });
    }
    let marker = root.join(WORKSPACE_MARKER);
    drop(guard.marker);
    #[cfg(windows)]
    let remove_marker = guard.directories.root_file(root).and_then(|parent| {
        windows::delete_file(parent, OsStr::new(WORKSPACE_MARKER))
            .map(drop)
            .map_err(|e| WorkspaceError::io(&marker, e))
    });
    #[cfg(not(windows))]
    let remove_marker = fs::remove_file(&marker).map_err(|e| WorkspaceError::io(&marker, e));
    if let Err(cause) = remove_marker {
        return Err(CleanupError {
            cause,
            remaining_root: root.to_owned(),
            // The marker pin was released. Do not follow a potentially replaced root
            // to fabricate a remaining inventory; report the root and exact open error.
            remaining: Box::default(),
        });
    }
    checkpoint("before_root_close", root);
    let final_kind = guard
        .directories
        .root_file(root)
        .and_then(|file| check_directory(file, root));
    // Closing the verified root deletes that object, without a path-based deletion gap.
    guard.directories.handles.pop();
    final_kind.map_err(|cause| CleanupError {
        cause,
        remaining_root: root.to_owned(),
        remaining: Box::default(),
    })?;
    checkpoint("after_root_close", root);
    #[cfg(windows)]
    let removed = match fs::symlink_metadata(root) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(WorkspaceError::io(root, e)),
        Ok(_) => Err(error(root, WorkspaceErrorKind::CleanupIncomplete)),
    };
    #[cfg(not(windows))]
    let removed = fs::remove_dir(root).map_err(|e| WorkspaceError::io(root, e));
    removed.map_err(|cause| CleanupError {
        cause,
        remaining_root: root.to_owned(),
        remaining: Box::default(),
    })
}

#[cfg(all(test, windows))]
mod tests {
    // Test-only fixture setup and assertions must fail immediately on IO errors.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn directory_guards_pin_root_and_ancestors_but_allow_copy_file_writes() {
        let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
        let base = fs::canonicalize(parent)
            .unwrap()
            .join(format!("t033-pin-{}", std::process::id()));
        fs::create_dir(&base).unwrap();
        let ancestor = base.join("ancestor");
        let root = ancestor.join("workspace");
        fs::create_dir(&ancestor).unwrap();
        fs::create_dir(&root).unwrap();
        let guard = DirectoryGuard::acquire(&root, false).unwrap();
        // T033 path safety: actual Win32 sharing restrictions, not metadata-only assertions.
        assert!(fs::rename(&root, ancestor.join("moved")).is_err());
        assert!(fs::rename(&ancestor, base.join("moved ancestor")).is_err());
        fs::write(root.join("fake.csv"), b"fake").unwrap();
        assert_eq!(fs::read(root.join("fake.csv")).unwrap(), b"fake");
        drop(guard);
        fs::rename(&root, ancestor.join("moved")).unwrap();
        fs::remove_file(ancestor.join("moved/fake.csv")).unwrap();
        fs::remove_dir(ancestor.join("moved")).unwrap();
        fs::remove_dir(ancestor).unwrap();
        fs::remove_dir(base).unwrap();
    }
}
