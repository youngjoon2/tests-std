// Test fixture construction and expectations must fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use ::windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
use ::windows::Win32::Storage::FileSystem::{FILE_FLAGS_AND_ATTRIBUTES, SetFileAttributesW};
use ::windows::Win32::System::Threading::WaitForSingleObject;
use std::cell::RefCell;
use std::os::windows::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::rc::Rc;
use std::time::{Duration, SystemTime};

mod authoring;
mod followup;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Stage {
    Listing,
    Reading,
    NamesChosen,
    TemporaryFlushed,
    BeforeReplace,
    AfterReplace,
    BeforeBackupCleanup,
    NewFileFlushed,
}

type Hook = Box<dyn FnMut(Stage, &Path, Option<&Path>)>;
thread_local! { static HOOK: RefCell<Option<Hook>> = RefCell::new(None); }

pub(super) fn checkpoint(stage: Stage, path: &Path, aux: Option<&Path>) {
    HOOK.with(|hook| {
        if let Some(callback) = &mut *hook.borrow_mut() {
            callback(stage, path, aux);
        }
    });
}

struct HookGuard;
impl Drop for HookGuard {
    fn drop(&mut self) {
        HOOK.with(|h| *h.borrow_mut() = None);
    }
}

fn hook(callback: impl FnMut(Stage, &Path, Option<&Path>) + 'static) -> HookGuard {
    HOOK.with(|h| assert!(h.borrow_mut().replace(Box::new(callback)).is_none()));
    HookGuard
}

struct Tree {
    root: PathBuf,
    file: PathBuf,
}
impl Tree {
    fn new(bytes: &[u8]) -> Self {
        let target =
            fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target")).unwrap();
        // SAFETY: GUID creation owns its output and needs no initialized COM apartment.
        let guid = unsafe { CoCreateGuid() }.unwrap();
        let root = target.join(format!("t038-files-{guid:?}"));
        fs::create_dir(&root).unwrap(); // Never adopt or delete an occupied directory.
        let file = root.join("parent/가짜 파일😀.csv");
        let tree = Self { root, file };
        fs::create_dir(tree.root.join("parent")).unwrap();
        fs::create_dir(tree.root.join("outside")).unwrap();
        fs::write(&tree.file, bytes).unwrap();
        tree
    }

    fn no_side_files(&self) {
        for entry in fs::read_dir(self.file.parent().unwrap()).unwrap() {
            assert!(
                !entry
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .contains(".hbstudio-")
            );
        }
    }
}

// This module only compiles on Windows; clear only the fixture's read-only attribute.
#[allow(clippy::permissions_set_readonly_false)]
fn clean(path: &Path) -> io::Result<()> {
    let metadata = fs::symlink_metadata(path)?;
    if metadata.file_attributes() & REPARSE != 0 {
        return if metadata.file_attributes() & DIRECTORY != 0 {
            fs::remove_dir(path)
        } else {
            fs::remove_file(path)
        };
    }
    if metadata.is_dir() {
        for entry in fs::read_dir(path)? {
            clean(&entry?.path())?;
        }
        fs::remove_dir(path)
    } else {
        let mut permissions = metadata.permissions();
        permissions.set_readonly(false);
        fs::set_permissions(path, permissions)?;
        fs::remove_file(path)
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let target =
            fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target")).unwrap();
        assert!(self.root.is_absolute() && self.root.starts_with(&target) && self.root != target);
        if let Err(e) = clean(&self.root) {
            if std::thread::panicking() {
                eprintln!("fixture cleanup failed: {e}");
            } else {
                panic!("fixture cleanup failed: {e}");
            }
        }
    }
}

fn attrs(path: &Path, value: u32) {
    let path_w = wide(path).unwrap();
    // SAFETY: test-owned terminated path and documented file attribute bits.
    // https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-setfileattributesw
    unsafe { SetFileAttributesW(PCWSTR(path_w.as_ptr()), FILE_FLAGS_AND_ATTRIBUTES(value)) }
        .unwrap();
}

fn failure(result: Result<Saved, SaveError>) -> (FileError, PathBuf, Vec<FileError>) {
    match result.unwrap_err() {
        SaveError::Failed {
            cause,
            original_path,
            cleanup_errors,
        } => (*cause, original_path, cleanup_errors),
        other => panic!("expected failure, got {other:?}"),
    }
}

fn assert_io_code(error: &FileError, expected: i32) {
    assert_eq!(code(error), Some(expected), "{error:?}");
    assert!(matches!(&error.kind, FileErrorKind::Io { message, .. } if !message.is_empty()));
    assert!(!error.operation.is_empty());
    assert!(!error.path.as_os_str().is_empty());
}

fn conflict(result: Result<Saved, SaveError>) -> DiskSnapshot {
    match result.unwrap_err() {
        SaveError::Conflict {
            observed,
            cleanup_errors,
        } => {
            assert!(cleanup_errors.is_empty());
            *observed
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn lossless_open_and_save_fixtures_and_new_identity() {
    // AC 2/4, DOC-1, AC-1.2/2.1, TS-8: independently check fixture byte features.
    assert!(fixtures::MIXED_TC.starts_with(&[239, 187, 191]));
    assert!(fixtures::MIXED_TC.windows(4).any(|b| b == b"\n\r\n1"));
    assert!(fixtures::MIXED_TC.ends_with(b"broken,\"unfinished"));
    assert!(fixtures::MIXED_TC.windows(3).any(|b| b == "가".as_bytes()));
    for bytes in [
        fixtures::MIXED_TC,
        fixtures::PLAIN_TC,
        b"",
        b"\r\n\n# fake\n",
    ] {
        let tree = Tree::new(bytes);
        let opened = open_file(&tree.file).unwrap();
        assert_eq!(opened.document.as_bytes(), bytes);
        let DiskState::File { contents: old, .. } = opened.disk.state() else {
            panic!()
        };
        assert_eq!(old.bytes.as_ref(), bytes);
        assert_eq!(old.facts.size, bytes.len() as u64);
        let saved = save_file(&opened.disk, &opened.document).unwrap();
        assert_eq!(fs::read(&tree.file).unwrap(), bytes);
        assert!(saved.remaining_backup.is_none());
        let DiskState::File { contents: new, .. } = saved.disk.state() else {
            panic!()
        };
        assert_ne!(old.identity, new.identity); // decision 6: replacement file ID
        assert!(matches!(
            detect_change(&saved.disk),
            Detection::Unchanged(_)
        ));
        tree.no_side_files();
    }
}

#[test]
fn errors_missing_directory_invalid_utf8_and_size_are_distinct() {
    // AC 3, decision 9: no partial document; use set_len instead of a large allocation.
    let tree = Tree::new(b"abc\xff");
    assert!(matches!(
        open_file(&tree.file).unwrap_err().kind,
        FileErrorKind::InvalidUtf8(ParseError::InvalidUtf8 {
            valid_up_to: 3,
            error_len: Some(1)
        })
    ));
    assert!(matches!(
        open_file(&tree.root.join("absent.csv")).unwrap_err().kind,
        FileErrorKind::Missing
    ));
    assert!(matches!(
        open_file(&tree.root).unwrap_err().kind,
        FileErrorKind::NotFile(EntryKind::Directory)
    ));
    File::create(&tree.file)
        .unwrap()
        .set_len(MAX_FILE_BYTES + 1)
        .unwrap();
    assert_eq!(
        open_file(&tree.file).unwrap_err().kind,
        FileErrorKind::TooLarge {
            size: MAX_FILE_BYTES + 1,
            limit: MAX_FILE_BYTES
        }
    );
}

#[test]
fn sharing_controls_reads_but_deny_delete_still_prevents_save_without_side_files() {
    // T051 decision 1 / AC 1-2 replaces T038's read-DELETE expectation (V9).
    // WU-10: explicit actual share modes, independent of application names.
    for share in [0, 1, 3] {
        let tree = Tree::new(b"fake original");
        let opened = open_file(&tree.file).unwrap();
        let lock = OpenOptions::new()
            .read(true)
            .share_mode(share)
            .open(&tree.file)
            .unwrap();
        if share == 0 {
            assert_io_code(&open_file(&tree.file).unwrap_err(), 32);
            let Detection::Unreadable(e) = detect_change(&opened.disk) else {
                panic!("exclusive sharing must prevent observation");
            };
            assert_io_code(&e, 32);
        } else {
            assert_eq!(
                open_file(&tree.file).unwrap().document.as_bytes(),
                b"fake original"
            );
            assert!(matches!(
                detect_change(&opened.disk),
                Detection::Unchanged(_)
            ));
        }
        let (e, original, cleanup) =
            failure(save_file(&opened.disk, &Document::from_text("fake new")));
        assert_io_code(&e, 32);
        assert_eq!(original, tree.file);
        assert!(cleanup.is_empty());
        drop(lock);
        assert_eq!(fs::read(&tree.file).unwrap(), b"fake original");
        tree.no_side_files();
    }
}

#[test]
fn read_only_and_multiple_hard_links_leave_original_and_no_side_files() {
    // AC 5, decision 8: never clear the user's read-only bit or edit other hard links.
    let tree = Tree::new(b"fake original");
    let opened = open_file(&tree.file).unwrap();
    attrs(&tree.file, READONLY);
    let (e, original, cleanup) = failure(save_file(&opened.disk, &Document::from_text("fake new")));
    assert_eq!(e.kind, FileErrorKind::ReadOnly);
    assert_eq!(original, tree.file);
    assert!(cleanup.is_empty());
    assert!(fs::metadata(&tree.file).unwrap().permissions().readonly());
    assert_eq!(fs::read(&tree.file).unwrap(), b"fake original");
    tree.no_side_files();
    attrs(&tree.file, 0x80);
    fs::hard_link(&tree.file, tree.root.join("second.csv")).unwrap();
    let (e, _, cleanup) = failure(save_file(&opened.disk, &Document::from_text("fake new")));
    assert_eq!(e.kind, FileErrorKind::MultipleHardLinks(2));
    assert!(cleanup.is_empty());
    assert_eq!(fs::read(&tree.file).unwrap(), b"fake original");
    assert_eq!(
        fs::read(tree.root.join("second.csv")).unwrap(),
        b"fake original"
    );
    tree.no_side_files();
}

#[test]
fn changed_deleted_and_directory_conflicts_never_overwrite_and_confirmed_state_is_conditional() {
    // AC 8/10, decisions 4/5: the conflict token is the exact new comparison baseline.
    let tree = Tree::new(b"fake original");
    let opened = open_file(&tree.file).unwrap();
    let requested = Document::from_text("fake requested");
    fs::write(&tree.file, b"fake external").unwrap();
    let observed = conflict(save_file(&opened.disk, &requested));
    let DiskState::File { contents, .. } = observed.state() else {
        panic!()
    };
    assert_eq!(contents.bytes.as_ref(), b"fake external");
    assert_eq!(contents.facts.size, 13);
    assert_eq!(fs::read(&tree.file).unwrap(), b"fake external");
    fs::write(&tree.file, b"fake external again").unwrap();
    let again = conflict(save_file(&observed, &requested));
    assert_eq!(fs::read(&tree.file).unwrap(), b"fake external again");
    let saved = save_file(&again, &requested).unwrap();
    assert_eq!(fs::read(&tree.file).unwrap(), b"fake requested");
    fs::rename(&tree.file, tree.root.join("kept.csv")).unwrap();
    assert!(matches!(detect_change(&saved.disk), Detection::Deleted(_)));
    let missing = conflict(save_file(&saved.disk, &requested));
    assert_eq!(missing.state(), &DiskState::Missing);
    assert!(save_file(&missing, &requested).is_err()); // no implicit create
    fs::create_dir(&tree.file).unwrap();
    assert!(matches!(
        detect_change(&saved.disk),
        Detection::KindChanged(_)
    ));
    assert!(matches!(
        conflict(save_file(&saved.disk, &requested)).state(),
        DiskState::Other {
            kind: EntryKind::Directory,
            ..
        }
    ));
    assert_eq!(
        fs::read(tree.root.join("kept.csv")).unwrap(),
        b"fake requested"
    );
    tree.no_side_files();
}

#[test]
fn parent_removed_from_path_preserves_moved_original() {
    // AC 5: an external parent move removes the old path, but our save never deletes the moved original.
    let tree = Tree::new(b"fake original");
    let opened = open_file(&tree.file).unwrap();
    fs::rename(tree.root.join("parent"), tree.root.join("moved-parent")).unwrap();
    let observed = conflict(save_file(&opened.disk, &Document::from_text("fake new")));
    assert_eq!(observed.state(), &DiskState::Missing);
    let moved = tree
        .root
        .join("moved-parent")
        .join(tree.file.file_name().unwrap());
    assert_eq!(fs::read(moved).unwrap(), b"fake original");
    assert_eq!(
        fs::read_dir(tree.root.join("moved-parent"))
            .unwrap()
            .count(),
        1
    );
}

#[test]
fn byte_detection_ignores_mtime_only_and_detects_bytes_with_restored_mtime() {
    // AC 10: metadata is never accepted as a substitute for bytes.
    let tree = Tree::new(b"fake original");
    let opened = open_file(&tree.file).unwrap();
    let time = fs::metadata(&tree.file).unwrap().modified().unwrap();
    let file = OpenOptions::new().write(true).open(&tree.file).unwrap();
    file.set_modified(time + Duration::from_secs(10)).unwrap();
    drop(file);
    assert!(matches!(
        detect_change(&opened.disk),
        Detection::Unchanged(_)
    ));
    fs::write(&tree.file, b"fake external").unwrap();
    let file = OpenOptions::new().write(true).open(&tree.file).unwrap();
    file.set_modified(time).unwrap();
    drop(file);
    assert!(matches!(detect_change(&opened.disk), Detection::Changed(_)));
    assert_eq!(fs::read(&tree.file).unwrap(), b"fake external");
    tree.no_side_files();
}

#[test]
fn occupied_temporary_and_backup_names_are_preserved() {
    // AC 6 / r2 decision 1: simulate preexisting files before the first name check.
    for use_backup in [false, true] {
        let tree = Tree::new(b"fake original");
        let opened = open_file(&tree.file).unwrap();
        let occupied = Rc::new(RefCell::new(None));
        let output = occupied.clone();
        let _hook = hook(move |stage, temporary, backup| {
            if stage == Stage::NamesChosen {
                let path = if use_backup {
                    backup.unwrap()
                } else {
                    temporary
                };
                fs::write(path, b"fake preexisting").unwrap();
                *output.borrow_mut() = Some(path.to_path_buf());
            }
        });
        let (e, original, cleanup) =
            failure(save_file(&opened.disk, &Document::from_text("fake new")));
        assert!(e.kind == FileErrorKind::NameOccupied || matches!(code(&e), Some(80 | 183)));
        assert_eq!(original, tree.file);
        assert!(cleanup.is_empty());
        assert_eq!(fs::read(&tree.file).unwrap(), b"fake original");
        let path = occupied.borrow().clone().unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"fake preexisting");
        assert_eq!(
            fs::read_dir(tree.file.parent().unwrap()).unwrap().count(),
            2
        );
        assert!(!path.extension().unwrap().eq_ignore_ascii_case("csv"));
    }
}

#[test]
fn post_replace_mismatch_retains_original_backup_and_reports_cause_and_path() {
    // r2 AC 16: replace the temporary file AFTER the last check, without sleeping.
    let tree = Tree::new(b"fake original");
    let opened = open_file(&tree.file).unwrap();
    let _hook = hook(|stage, _, temporary| {
        if stage == Stage::BeforeReplace {
            fs::remove_file(temporary.unwrap()).unwrap();
            fs::write(temporary.unwrap(), b"fake substituted").unwrap();
        }
    });
    let (e, backup, cleanup) = failure(save_file(
        &opened.disk,
        &Document::from_text("fake requested"),
    ));
    assert_eq!(e.kind, FileErrorKind::VerificationMismatch);
    assert_eq!(e.path, tree.file);
    assert_ne!(backup, tree.file);
    assert_eq!(fs::read(&backup).unwrap(), b"fake original");
    assert_eq!(fs::read(&tree.file).unwrap(), b"fake substituted");
    assert!(cleanup.is_empty());
    assert_eq!(
        fs::read_dir(tree.file.parent().unwrap()).unwrap().count(),
        2
    );
}

#[test]
fn changes_during_temporary_write_are_checked_again_before_replacement() {
    // AC 6/8, r2 decision 3: both the target and backup name must be checked at use.
    for change_target in [true, false] {
        let tree = Tree::new(b"fake original");
        let opened = open_file(&tree.file).unwrap();
        let backup_name = Rc::new(RefCell::new(None));
        let hook_backup = backup_name.clone();
        let _hook = hook(move |stage, path, auxiliary| {
            if stage == Stage::NamesChosen {
                *hook_backup.borrow_mut() = Some(auxiliary.unwrap().to_path_buf());
            }
            if stage == Stage::TemporaryFlushed {
                if change_target {
                    fs::write(path, b"fake external").unwrap();
                } else {
                    fs::write(
                        hook_backup.borrow().as_ref().unwrap(),
                        b"fake occupied later",
                    )
                    .unwrap();
                }
            }
        });
        let result = save_file(&opened.disk, &Document::from_text("fake requested"));
        if change_target {
            let observed = conflict(result);
            assert!(matches!(observed.state(), DiskState::File { contents, .. }
                if contents.bytes.as_ref() == b"fake external"));
            assert_eq!(fs::read(&tree.file).unwrap(), b"fake external");
            tree.no_side_files();
        } else {
            let (e, original, cleanup) = failure(result);
            assert_eq!(e.kind, FileErrorKind::NameOccupied);
            assert_eq!(original, tree.file);
            assert!(cleanup.is_empty());
            assert_eq!(fs::read(&tree.file).unwrap(), b"fake original");
            assert_eq!(
                fs::read(backup_name.borrow().as_ref().unwrap()).unwrap(),
                b"fake occupied later"
            );
            assert_eq!(
                fs::read_dir(tree.file.parent().unwrap()).unwrap().count(),
                2
            );
        }
    }
}

#[test]
fn post_replace_unreadable_retains_backup_and_cleanup_failure_is_saved_with_warning() {
    // T051 decision 2: verification must actually be unreadable (share=0).
    // T038 AC 7: the backup's deny-delete cleanup failure is unchanged.
    for stage_to_lock in [Stage::AfterReplace, Stage::BeforeBackupCleanup] {
        let tree = Tree::new(b"fake original");
        let opened = open_file(&tree.file).unwrap();
        let held = Rc::new(RefCell::new(None));
        let hook_held = held.clone();
        let _hook = hook(move |stage, path, backup| {
            if stage == stage_to_lock {
                let path = if stage == Stage::AfterReplace {
                    path
                } else {
                    backup.unwrap()
                };
                *hook_held.borrow_mut() = Some(
                    OpenOptions::new()
                        .read(true)
                        .share_mode(if stage == Stage::AfterReplace { 0 } else { 1 })
                        .open(path)
                        .unwrap(),
                );
            }
        });
        let result = save_file(&opened.disk, &Document::from_text("fake requested"));
        held.borrow_mut().take();
        let backup = if stage_to_lock == Stage::AfterReplace {
            let (e, backup, cleanup) = failure(result);
            assert_io_code(&e, 32);
            assert!(cleanup.is_empty());
            backup
        } else {
            let saved = result.unwrap();
            let e = saved.remaining_backup.unwrap();
            assert_eq!(code(&e), Some(32));
            e.path
        };
        assert_eq!(fs::read(&tree.file).unwrap(), b"fake requested");
        assert_eq!(fs::read(backup).unwrap(), b"fake original");
    }
}

#[test]
fn failure_after_temporary_flush_cleans_up_and_preserves_original() {
    // AC 5: force real ReplaceFileW failure after the read checks by locking at its boundary.
    let tree = Tree::new(b"fake original");
    let opened = open_file(&tree.file).unwrap();
    let held = Rc::new(RefCell::new(None));
    let hook_held = held.clone();
    let _hook = hook(move |stage, path, _| {
        if stage == Stage::BeforeReplace {
            *hook_held.borrow_mut() = Some(
                OpenOptions::new()
                    .read(true)
                    .share_mode(1)
                    .open(path)
                    .unwrap(),
            );
        }
    });
    let (e, original, cleanup) = failure(save_file(&opened.disk, &Document::from_text("fake new")));
    held.borrow_mut().take();
    assert!(code(&e).is_some());
    assert_eq!(original, tree.file);
    assert!(cleanup.is_empty());
    assert_eq!(fs::read(&tree.file).unwrap(), b"fake original");
    tree.no_side_files();
}

#[test]
fn post_replace_read_sharing_without_delete_sharing_is_saved() {
    // T051 decisions 1-2 / AC 4: a new deny-delete reader cannot invalidate
    // verification. Also leave the guard alive while checking Saved's snapshot.
    for share in [1, 3] {
        let tree = Tree::new(b"fake original");
        let opened = open_file(&tree.file).unwrap();
        let held = Rc::new(RefCell::new(None));
        let hook_held = held.clone();
        let _hook = hook(move |stage, path, _| {
            if stage == Stage::AfterReplace {
                *hook_held.borrow_mut() = Some(
                    OpenOptions::new()
                        .read(true)
                        .share_mode(share)
                        .open(path)
                        .unwrap(),
                );
            }
        });
        let saved = save_file(&opened.disk, &Document::from_text("fake requested")).unwrap();
        assert!(held.borrow().is_some());
        assert!(saved.remaining_backup.is_none());
        assert!(
            matches!(saved.disk.state(), DiskState::File { contents, .. }
            if contents.bytes.as_ref() == b"fake requested")
        );
        assert_eq!(fs::read(&tree.file).unwrap(), b"fake requested");
        tree.no_side_files();
    }
}

#[test]
fn preserves_hidden_system_creation_time_and_named_stream() {
    // AC 9 / decision 6: values independently supplied by the fixture.
    let tree = Tree::new(b"fake original");
    let stream = tree.file.with_file_name(format!(
        "{}:fake-stream",
        tree.file.file_name().unwrap().to_str().unwrap()
    ));
    fs::write(&stream, b"fake stream bytes").unwrap();
    attrs(&tree.file, 2 | 4);
    let file = OpenOptions::new().write(true).open(&tree.file).unwrap();
    file.set_times(
        std::fs::FileTimes::new().set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1000)),
    )
    .unwrap();
    drop(file);
    let created = fs::metadata(&tree.file).unwrap().creation_time();
    let opened = open_file(&tree.file).unwrap();
    let saved = save_file(&opened.disk, &Document::from_text("fake requested")).unwrap();
    assert!(saved.remaining_backup.is_none());
    assert_eq!(fs::read(&tree.file).unwrap(), b"fake requested");
    assert_eq!(fs::read(&stream).unwrap(), b"fake stream bytes");
    let metadata = fs::metadata(&tree.file).unwrap();
    assert_eq!(metadata.file_attributes() & 6, 6);
    assert_eq!(metadata.creation_time(), created);
    tree.no_side_files();
}

struct Peer(Option<Child>);
impl Drop for Peer {
    fn drop(&mut self) {
        if let Some(child) = &mut self.0 {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn run_script(root: &Path, script: &str, arguments: &[&OsStr]) {
    if let Err(error) = try_run_script(root, script, arguments) {
        panic!("{error}");
    }
}

fn try_run_script(root: &Path, script: &str, arguments: &[&OsStr]) -> Result<(), String> {
    let root = root
        .to_str()
        .and_then(|root| root.strip_prefix("\\\\?\\"))
        .ok_or_else(|| format!("{script}: fixture root is not a verbatim UTF-8 path"))?;
    let child = Command::new("powershell.exe")
        // Test peer only; no console window on the user's desktop (CREATE_NO_WINDOW).
        .creation_flags(0x0800_0000)
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
        ])
        .arg(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests")
                .join(script),
        )
        // PowerShell 5.1's provider cannot resolve the verbatim drive prefix.
        // Fixture roots are canonical local disk paths; keep the exact same path.
        .arg(root)
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .spawn()
        .map_err(|error| format!("{script}: spawn failed: {error}"))?;
    let mut peer = Peer(Some(child));
    let child = peer
        .0
        .as_mut()
        .ok_or_else(|| format!("{script}: missing child process"))?;
    // SAFETY: owned child process remains live until bounded wait and reaping.
    // https://learn.microsoft.com/windows/win32/api/synchapi/nf-synchapi-waitforsingleobject
    let wait = unsafe { WaitForSingleObject(HANDLE(child.as_raw_handle()), 10_000) };
    if wait != WAIT_OBJECT_0 {
        return Err(format!(
            "{script}: bounded wait failed: {wait:?} (10s test bound)"
        ));
    }
    let status = child
        .wait()
        .map_err(|error| format!("{script}: reap failed: {error}"))?;
    peer.0.take();
    if !status.success() {
        return Err(format!("{script}: failed with {status}"));
    }
    Ok(())
}

fn run_peer(root: &Path) {
    run_script(root, "peer.ps1", &[]);
    assert_eq!(
        fs::read(root.join("parent/incoming")).unwrap(),
        b"fake incoming"
    );
    assert_eq!(
        fs::read(root.join("parent/rename-after")).unwrap(),
        b"fake rename"
    );
    assert!(root.join("ancestor-incoming").is_file());
    assert!(root.join("ancestor-after").is_file());
}

#[test]
fn concurrent_peer_moves_work_during_each_operation_and_all_handles_close() {
    // AC 11/WU-10: actually another process, hook runs while enumeration/read/temp handle is live.
    for operation in ["list", "open", "detect", "save"] {
        let tree = Tree::new(b"fake original");
        let opened = open_file(&tree.file).unwrap();
        fs::write(tree.root.join("outside/incoming"), b"fake incoming").unwrap();
        fs::write(tree.root.join("parent/rename-before"), b"fake rename").unwrap();
        fs::write(
            tree.root.join("outside/ancestor-incoming"),
            b"fake ancestor",
        )
        .unwrap();
        fs::write(tree.root.join("ancestor-before"), b"fake ancestor").unwrap();
        let root = tree.root.clone();
        let count = Rc::new(RefCell::new(0));
        let called = count.clone();
        let _hook = hook(move |stage, _, _| {
            let selected = match operation {
                "list" => Stage::Listing,
                "save" => Stage::TemporaryFlushed,
                _ => Stage::Reading,
            };
            if stage == selected && *called.borrow() == 0 {
                run_peer(&root);
                *called.borrow_mut() += 1;
            }
        });
        match operation {
            "list" => {
                list_directory(tree.file.parent().unwrap(), 10).unwrap();
            }
            "open" => {
                open_file(&tree.file).unwrap();
            }
            "detect" => {
                assert!(matches!(
                    detect_change(&opened.disk),
                    Detection::Unchanged(_)
                ));
            }
            "save" => {
                save_file(&opened.disk, &Document::from_text("fake new")).unwrap();
            }
            _ => unreachable!(),
        }
        assert_eq!(*count.borrow(), 1);
        fs::rename(&tree.file, tree.file.with_file_name("renamed.csv")).unwrap();
        fs::rename(tree.root.join("parent"), tree.root.join("renamed-parent")).unwrap();
    }
}

// Junctions require no symlink privilege. Public mount-point buffer layout:
// https://learn.microsoft.com/windows-hardware/drivers/ddi/ntifs/ns-ntifs-_reparse_data_buffer
// https://learn.microsoft.com/windows/win32/api/winioctl/ni-winioctl-fsctl_set_reparse_point
fn junction(path: &Path, target: &Path) {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn DeviceIoControl(
            handle: *mut std::ffi::c_void,
            code: u32,
            input: *const u8,
            input_size: u32,
            output: *mut u8,
            output_size: u32,
            returned: *mut u32,
            overlapped: *mut std::ffi::c_void,
        ) -> i32;
    }
    fs::create_dir(path).unwrap();
    let target = fs::canonicalize(target).unwrap();
    let text = target.to_str().unwrap().strip_prefix("\\\\?\\").unwrap();
    let substitute: Vec<u16> = format!("\\??\\{text}").encode_utf16().collect();
    let print: Vec<u16> = text.encode_utf16().collect();
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&0xa000_0003u32.to_le_bytes());
    for value in [
        (substitute.len() + print.len() + 2) * 2 + 8,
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
    let directory = OpenOptions::new()
        .access_mode(0x100)
        .share_mode(7)
        .custom_flags(0x0220_0000)
        .open(path)
        .unwrap();
    let mut returned = 0;
    // SAFETY: test-owned directory only; documented buffer, live synchronous handle,
    // no output/OVERLAPPED buffer. Directory-only BACKUP_SEMANTICS is test setup.
    // https://learn.microsoft.com/windows/win32/api/ioapiset/nf-ioapiset-deviceiocontrol
    let ok = unsafe {
        DeviceIoControl(
            directory.as_raw_handle(),
            0x900a4,
            bytes.as_ptr(),
            bytes.len() as u32,
            std::ptr::null_mut(),
            0,
            &mut returned,
            std::ptr::null_mut(),
        )
    };
    assert_ne!(ok, 0, "{}", io::Error::last_os_error());
}

#[test]
fn listing_is_sorted_bounded_lossless_and_never_follows_junctions() {
    // AC 1: literal UTF-16 name (unpaired surrogate), hidden/system, case-insensitive CSV extension.
    let tree = Tree::new(b"fake original");
    let folder = tree.file.parent().unwrap();
    fs::write(folder.join("a.CsV"), b"fake").unwrap();
    fs::write(folder.join("omit.txt"), b"fake").unwrap();
    fs::create_dir(folder.join("subfolder")).unwrap();
    fs::write(
        tree.root.join("outside/never-enumerated.csv"),
        b"fake outside",
    )
    .unwrap();
    junction(&folder.join("linked"), &tree.root.join("outside"));
    let odd = OsString::from_wide(&[0xd800, 46, 99, 115, 118]);
    fs::write(folder.join(&odd), b"fake odd").unwrap();
    attrs(&folder.join("a.CsV"), 6);
    let listing = list_directory(folder, 20).unwrap();
    assert!(!listing.truncated);
    let names: Vec<_> = listing.entries.iter().map(|e| e.name.clone()).collect();
    assert_eq!(
        names,
        vec![
            OsString::from("a.CsV"),
            "linked".into(),
            "subfolder".into(),
            "가짜 파일😀.csv".into(),
            odd.clone()
        ]
    );
    assert!(listing.entries[0].facts.hidden() && listing.entries[0].facts.system());
    assert_eq!(listing.entries[1].kind, EntryKind::Junction);
    assert_eq!(listing.entries[2].kind, EntryKind::Directory);
    let limited = list_directory(folder, 2).unwrap();
    assert!(limited.truncated);
    assert_eq!(limited.entries, listing.entries[..2]);
    assert_eq!(list_directory(folder, 20).unwrap(), listing);
    assert_eq!(
        open_file(&folder.join(odd)).unwrap().document.as_bytes(),
        b"fake odd"
    );
    // T051 decision 3 supersedes only the former selected-root rejection.
    let selected = list_directory(&folder.join("linked"), 20).unwrap();
    assert_eq!(selected.entries.len(), 1);
    assert_eq!(selected.entries[0].name, "never-enumerated.csv");
    assert_eq!(
        fs::read(tree.root.join("outside/never-enumerated.csv")).unwrap(),
        b"fake outside"
    );
}

#[test]
fn junction_kind_change_is_a_conflict_without_touching_target() {
    // AC 8: privilege-independent reparse change; rejected even when selected again.
    let tree = Tree::new(b"fake original");
    let opened = open_file(&tree.file).unwrap();
    fs::rename(&tree.file, tree.root.join("kept.csv")).unwrap();
    fs::write(tree.root.join("outside/sentinel.csv"), b"fake outside").unwrap();
    junction(&tree.file, &tree.root.join("outside"));
    assert!(matches!(
        detect_change(&opened.disk),
        Detection::KindChanged(_)
    ));
    let observed = conflict(save_file(&opened.disk, &Document::from_text("fake new")));
    assert_eq!(observed.state.kind(), Some(EntryKind::Junction));
    assert!(save_file(&observed, &Document::from_text("fake new")).is_err());
    assert_eq!(
        fs::read(tree.root.join("kept.csv")).unwrap(),
        b"fake original"
    );
    assert_eq!(
        fs::read(tree.root.join("outside/sentinel.csv")).unwrap(),
        b"fake outside"
    );
    tree.no_side_files();
}

#[test]
fn small_generated_bytes_and_names_are_deterministic_without_panics() {
    // AC 13/ER-5: deterministic small property corpus, no external property-test package.
    let tree = Tree::new(b"fake");
    let mut seed = 0x0382_u64;
    for case in 0..96 {
        let mut bytes = Vec::new();
        for _ in 0..case % 48 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            bytes.push((seed >> 32) as u8);
        }
        fs::write(&tree.file, &bytes).unwrap();
        let a = open_file(&tree.file);
        let b = open_file(&tree.file);
        match (a, b, std::str::from_utf8(&bytes)) {
            (Ok(a), Ok(b), Ok(_)) => {
                assert_eq!(a.document.as_bytes(), bytes);
                assert_eq!(b.document.as_bytes(), bytes);
                assert_eq!(a.disk, b.disk);
                save_file(&a.disk, &a.document).unwrap();
                assert_eq!(fs::read(&tree.file).unwrap(), bytes);
            }
            (Err(a), Err(b), Err(_)) => {
                assert_eq!(a, b);
                assert!(matches!(a.kind, FileErrorKind::InvalidUtf8(_)));
            }
            other => panic!("unexpected {other:?}"),
        }
        let name = OsString::from_wide(&[0xd800 + (case as u16 % 0x400), 46, 99, 115, 118]);
        let path = tree.file.with_file_name(name);
        assert_eq!(open_file(&path).unwrap_err(), open_file(&path).unwrap_err());
    }
    for name in [
        "NUL",
        "a\0b.csv",
        "x:y.csv",
        "fake:stream.csv",
        "*.csv",
        "CON.txt",
        "trailing. ",
    ] {
        let path = tree.file.with_file_name(name);
        assert_eq!(
            open_file(&path).unwrap_err().kind,
            FileErrorKind::InvalidPath,
            "name: {name:?}"
        );
    }
    tree.no_side_files();
}
