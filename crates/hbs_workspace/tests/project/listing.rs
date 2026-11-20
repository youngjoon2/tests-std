//! What a scan lists (`hbs_workspace.md` 27.4 items 4 to 11): the invented project gives the
//! entries and the file list of `snapshot_small()`; the order rule with Hangul, spaces, upper
//! and lower case and a tie broken by the bytes; dot, `target` and `runs` folders at any
//! depth; an empty folder; a folder that cannot be listed stays with its failure; a root that
//! cannot be listed is `Failed`; the entry bound and the depth bound with small limits.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::sync::Arc;

use gpui::TestAppContext;
use hbs_workspace::fixtures::snapshot_small;
use hbs_workspace::{
    EntryIssue, EntryKind, FileListItem, IoFailure, ProjectEvent, ProjectState, ScanLimits,
    ScanState,
};

use super::{Listed, entry, file, folder, listed, open_folder, project, scan};
use crate::documents2::lock_folder;
use crate::support::{Scratch, write_project};

/// Creates the folders and empty files at the relative paths (`/` between segments; a path
/// ending in `/` is a folder).
fn make(root: &Path, paths: &[&str]) {
    for path in paths {
        let segments: Vec<&str> = path.trim_end_matches('/').split('/').collect();
        let Some((name, folders)) = segments.split_last() else {
            panic!("an empty path");
        };
        let folder = folders
            .iter()
            .fold(root.to_path_buf(), |full, segment| full.join(segment));
        let made = if path.ends_with('/') {
            fs::create_dir_all(folder.join(name))
        } else {
            fs::create_dir_all(&folder).and_then(|()| fs::write(folder.join(name), b""))
        };
        if let Err(error) = made {
            panic!("making {path} failed: {error}");
        }
    }
}

/// The scan of the folder `PROJECT_FILES` and `PROJECT_EMPTY_FOLDERS` make is
/// `snapshot_small()` but for the root and the generation: the dot folder, `target` and
/// `tests/runs` are not listed, the empty `drafts` is, and the file list is the three files.
#[gpui::test]
fn the_invented_project_scans_as_snapshot_small(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-scan");
    write_project(&scratch);
    let (_documents, project, events) = project(ScanLimits::PRODUCT, cx);
    let snapshot = scan(&project, &events, scratch.root(), cx);

    let expected = snapshot_small();
    assert_eq!(snapshot.entries(), expected.entries());
    assert_eq!(snapshot.files(), expected.files());
    assert_eq!(snapshot.scan(), ScanState::Complete);
    // `drafts` is empty: the entry after it is in the root again.
    assert_eq!(snapshot.entries()[0].path.as_ref(), Path::new("drafts"));
    assert_eq!(snapshot.entries()[1].depth, 0);
    scratch.finish();
}

/// In each folder: folders, then files (links come between them, `src/scan.rs`); in each
/// group the names compared lower-cased scalar by scalar, so `a.hbt` comes before `B.hbt`, a
/// space before a dot, ASCII before Hangul; two names that lower-case alike (`k` and the
/// Kelvin sign U+212A, which the file system keeps apart) by their bytes.
#[gpui::test]
fn the_entries_of_a_folder_are_in_the_contract_order(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-scan-order");
    make(
        scratch.root(),
        &[
            "전원.hbt",
            "z.hbt",
            "README.md",
            "\u{212A}.txt",
            "k.txt",
            "가.hbt",
            "가 나.hbt",
            "B.hbt",
            "a.hbt",
            "a b.hbt",
            "알파 폴더/",
            "Docs/",
            "beta/",
            "Docs/Z.hbt",
            "Docs/y.hbt",
        ],
    );
    let (_documents, project, events) = project(ScanLimits::PRODUCT, cx);
    let snapshot = scan(&project, &events, scratch.root(), cx);

    assert_eq!(
        listed(&snapshot),
        [
            folder(&["beta"]),
            folder(&["Docs"]),
            file(&["Docs", "y.hbt"]),
            file(&["Docs", "Z.hbt"]),
            folder(&["알파 폴더"]),
            file(&["a b.hbt"]),
            file(&["a.hbt"]),
            file(&["B.hbt"]),
            file(&["k.txt"]),
            file(&["\u{212A}.txt"]),
            file(&["README.md"]),
            file(&["z.hbt"]),
            file(&["가 나.hbt"]),
            file(&["가.hbt"]),
            file(&["전원.hbt"]),
        ]
    );
    let item = |entry: u32, name: &str, folder: &str| FileListItem {
        entry,
        name: Arc::from(name),
        folder: Arc::from(folder),
    };
    assert_eq!(snapshot.files()[0], item(2, "y.hbt", "Docs"));
    assert_eq!(snapshot.files()[2], item(5, "a b.hbt", ""));
    assert_eq!(snapshot.files().len(), 12);
    scratch.finish();
}

/// Folders whose name starts with `.` or is `target` or `runs` are neither listed nor entered,
/// at depth 0 and below; names are compared as written (`Target` is listed), and anything that
/// is not a folder is listed whatever its name (`.gitignore`, a file called `runs`). A folder
/// that holds only such folders is listed empty.
#[gpui::test]
fn dot_target_and_runs_folders_are_left_out_at_any_depth(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-scan-hidden");
    make(
        scratch.root(),
        &[
            ".git/config",
            "target/debug/out.log",
            "runs/run-0001.log",
            ".gitignore",
            "sub/.cache/x.bin",
            "sub/Target/kept.hbt",
            "sub/Target/runs",
            "sub/deeper/target/y.log",
            "sub/deeper/runs/",
            "sub/runs.hbt",
        ],
    );
    let (_documents, project, events) = project(ScanLimits::PRODUCT, cx);
    let snapshot = scan(&project, &events, scratch.root(), cx);

    assert_eq!(
        listed(&snapshot),
        [
            folder(&["sub"]),
            folder(&["sub", "deeper"]),
            folder(&["sub", "Target"]),
            file(&["sub", "Target", "kept.hbt"]),
            file(&["sub", "Target", "runs"]),
            file(&["sub", "runs.hbt"]),
            file(&[".gitignore"]),
        ]
    );
    scratch.finish();
}

/// A folder that cannot be listed (another handle holds it, sharing nothing) stays in the
/// snapshot with `Unreadable` and the system's cause and nothing under it; the rest is listed
/// and the scan is `Ready`. Once the folder is free, a rescan lists what it holds.
#[gpui::test]
fn a_folder_that_cannot_be_listed_stays_with_its_failure(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-scan-locked");
    make(
        scratch.root(),
        &["잠긴 폴더/안.hbt", "열린 폴더/밖.hbt", "a.hbt"],
    );
    let locked = lock_folder(&scratch.root().join("잠긴 폴더"));
    let (_documents, project, events) = project(ScanLimits::PRODUCT, cx);
    let snapshot = scan(&project, &events, scratch.root(), cx);

    let entries = listed(&snapshot);
    assert_eq!(entries.len(), 4, "{entries:?}");
    assert_eq!(entries[0], folder(&["열린 폴더"]));
    assert_eq!(entries[1], file(&["열린 폴더", "밖.hbt"]));
    match &entries[2] {
        (path, 0, EntryKind::Folder, Some(EntryIssue::Unreadable(IoFailure { os_code, .. })))
            if path.as_path() == Path::new("잠긴 폴더") =>
        {
            assert!(os_code.is_some(), "the system's code is kept")
        }
        other => panic!("not the unreadable folder: {other:?}"),
    }
    assert_eq!(entries[3], file(&["a.hbt"]));

    drop(locked);
    let rescanned = project.update(cx, |project, cx| project.rescan(cx));
    assert_eq!(rescanned, Ok(()));
    cx.run_until_parked();
    events.take();
    let state = project.read_with(cx, |project, _| project.state());
    assert_eq!(
        listed(&super::ready(&state))[2..4],
        [folder(&["잠긴 폴더"]), file(&["잠긴 폴더", "안.hbt"])]
    );
    scratch.finish();
}

/// A root that cannot be listed (it is not there, or it is a file) is `Failed` with the root
/// and the system's cause; the scan still ends with the raised input generation.
#[gpui::test]
fn a_root_that_cannot_be_listed_is_failed(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-scan-failed");
    let missing = scratch.root().join("없는 뿌리");
    let a_file = scratch.write(&["파일.hbt"], b"");
    let (_documents, project, events) = project(ScanLimits::PRODUCT, cx);

    for (root, kind) in [(&missing, Some(ErrorKind::NotFound)), (&a_file, None)] {
        open_folder(&project, root, cx);
        events.take();
        cx.run_until_parked();
        match events.take().as_slice() {
            [ProjectEvent::Changed(state), ProjectEvent::InputsChanged(_)] => match &**state {
                ProjectState::Failed {
                    root: failed,
                    failure,
                } => {
                    assert_eq!(failed.as_ref(), root.as_path());
                    if let Some(kind) = kind {
                        assert_eq!(failure.kind, kind);
                    }
                    assert!(failure.os_code.is_some());
                }
                other => panic!("not failed: {other:?}"),
            },
            other => panic!("the scan did not end once: {other:?}"),
        }
    }
    assert!(!missing.exists());
    scratch.finish();
}

/// With `limits.entries` entries listed and more there, the scan stops: `Truncated` with the
/// bound, exactly that many entries, the first ones of the order. As many entries as the bound
/// and no more is `Complete`.
#[gpui::test]
fn the_entry_bound_truncates_the_scan(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-scan-entries");
    write_project(&scratch);
    let all: Vec<Listed> = snapshot_small()
        .entries()
        .iter()
        .map(|entry| {
            (
                entry.path.to_path_buf(),
                entry.depth,
                entry.kind,
                entry.issue.clone(),
            )
        })
        .collect();

    for (bound, scan_state) in [
        (0, ScanState::Truncated { limit: 0 }),
        (3, ScanState::Truncated { limit: 3 }),
        (5, ScanState::Truncated { limit: 5 }),
        (6, ScanState::Complete),
    ] {
        let limits = ScanLimits {
            entries: bound,
            depth: 64,
        };
        let (_documents, project, events) = project(limits, cx);
        let snapshot = scan(&project, &events, scratch.root(), cx);
        assert_eq!(snapshot.scan(), scan_state, "bound {bound}");
        assert_eq!(listed(&snapshot), all[..bound], "bound {bound}");
    }
    scratch.finish();
}

/// A folder at depth `limits.depth` is listed with `TooDeep` and not entered, an empty one
/// too; no entry is deeper than the bound. With the bound 0 the folders of the root are not
/// entered.
#[gpui::test]
fn the_depth_bound_lists_a_folder_without_entering_it(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-scan-depth");
    write_project(&scratch);
    let too_deep = |segments: &[&str], limit| {
        entry(
            segments,
            EntryKind::Folder,
            Some(EntryIssue::TooDeep { limit }),
        )
    };

    let (_documents, shallow, events) = project(
        ScanLimits {
            entries: 50_000,
            depth: 0,
        },
        cx,
    );
    let snapshot = scan(&shallow, &events, scratch.root(), cx);
    assert_eq!(
        listed(&snapshot),
        [
            too_deep(&["drafts"], 0),
            too_deep(&["tests"], 0),
            file(&["README.md"])
        ]
    );
    assert_eq!(snapshot.scan(), ScanState::Complete);

    let (_documents, deeper, events) = project(
        ScanLimits {
            entries: 50_000,
            depth: 1,
        },
        cx,
    );
    let snapshot = scan(&deeper, &events, scratch.root(), cx);
    assert_eq!(
        listed(&snapshot),
        [
            folder(&["drafts"]),
            folder(&["tests"]),
            too_deep(&["tests", "전원 시험"], 1),
            file(&["tests", "boot.hbt"]),
            file(&["README.md"])
        ]
    );
    scratch.finish();
}
