//! A small invented project folder and the snapshot its scan gives (contract 27 row a; S2-CG
//! plan 4.5 `project.rs`). Read by the workspace tests, the explorer and the assembly.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::{EntryKind, ProjectEntry, ProjectSnapshot, ScanState};

/// The files of the project: a relative path with `/` between its segments, and the bytes.
/// Tests write them into a scratch folder.
///
/// - `README.md` in the root, a file that is not a test.
/// - `tests/boot.hbt`: a test without `id` and `tags` lines.
/// - `tests/전원 시험/power cycle.hbt`: a folder with Hangul and a space, a file name with a
///   space, a test with an `id` and a `tags` line.
/// - Three files in folders a scan does not list: `.hbstudio/packs/README.md` (a folder whose
///   name starts with `.`), `target/build.log` and `tests/runs/run-0001.log` (folders named
///   `target` and `runs`, at depth 0 and 1).
pub const PROJECT_FILES: [(&str, &[u8]); 6] = [
    (
        "README.md",
        concat!("# 예제 프로젝트\n", "\n", "벤치 시험 둘.\n").as_bytes(),
    ),
    (
        "tests/boot.hbt",
        concat!(
            "uses supply main\n",
            "\n",
            "test 전원 켜기\n",
            "  main.set voltage=5V limit=1A\n",
            "  main.on\n",
        )
        .as_bytes(),
    ),
    (
        "tests/전원 시험/power cycle.hbt",
        concat!(
            "uses supply main\n",
            "\n",
            "test 전원 껐다 켜기\n",
            "  id power_cycle\n",
            "  tags smoke power\n",
            "  main.off\n",
            "  main.on\n",
        )
        .as_bytes(),
    ),
    (
        ".hbstudio/packs/README.md",
        "이 폴더는 나열하지 않는다.\n".as_bytes(),
    ),
    ("target/build.log", b"build output\n"),
    ("tests/runs/run-0001.log", b"run output\n"),
];

/// The folders of the project that hold no file: `drafts`. Tests create them.
pub const PROJECT_EMPTY_FOLDERS: [&str; 1] = ["drafts"];

/// The root of `snapshot_small`. No test opens or creates it.
pub const PROJECT_ROOT: &str = r"C:\hbs-fixture\프로젝트 폴더";

/// The snapshot a complete scan of `PROJECT_FILES` and `PROJECT_EMPTY_FOLDERS` gives, written
/// by hand in the contract order (`hbs_workspace.md` 27.4), built with `ProjectSnapshot::new`.
/// Root `PROJECT_ROOT`, generation 1, `ScanState::Complete`:
///
/// | # | path | depth | kind |
/// |---|---|---|---|
/// | 0 | `drafts` | 0 | folder |
/// | 1 | `tests` | 0 | folder |
/// | 2 | `tests\전원 시험` | 1 | folder |
/// | 3 | `tests\전원 시험\power cycle.hbt` | 2 | file |
/// | 4 | `tests\boot.hbt` | 1 | file |
/// | 5 | `README.md` | 0 | file |
///
/// Its file list is entries 3, 4 and 5, whose folders are `tests/전원 시험`, `tests` and the
/// empty text (the root). Panics when `ProjectSnapshot::new` refuses the entries.
pub fn snapshot_small() -> Arc<ProjectSnapshot> {
    let entry = |segments: &[&str], kind: EntryKind| {
        let path: PathBuf = segments.iter().collect();
        ProjectEntry {
            depth: (segments.len() - 1) as u16,
            path: Arc::from(path),
            kind,
            issue: None,
        }
    };
    let entries = vec![
        entry(&["drafts"], EntryKind::Folder),
        entry(&["tests"], EntryKind::Folder),
        entry(&["tests", "전원 시험"], EntryKind::Folder),
        entry(&["tests", "전원 시험", "power cycle.hbt"], EntryKind::File),
        entry(&["tests", "boot.hbt"], EntryKind::File),
        entry(&["README.md"], EntryKind::File),
    ];
    match ProjectSnapshot::new(
        Arc::from(Path::new(PROJECT_ROOT)),
        1,
        entries,
        ScanState::Complete,
    ) {
        Ok(snapshot) => Arc::new(snapshot),
        Err(error) => panic!("snapshot_small: the hand-written entries are refused: {error:?}"),
    }
}
