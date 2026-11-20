//! The project surface that works in the skeleton (`hbs_workspace.md` 27.4): the product scan
//! bounds, `ProjectSnapshot::new` with its order check and file list, and a new `Project`.

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{AppContext, Context, EventEmitter, TestAppContext};
use hbs_workspace::{
    Documents, EntryIssue, EntryKind, FileListItem, IoFailure, Project, ProjectEntry, ProjectError,
    ProjectEvent, ProjectSnapshot, ProjectState, ScanLimits, ScanState, SnapshotError, TestKey,
};

use super::{copied, hashed, shared_between_threads, value};

fn emits<T: EventEmitter<E>, E: 'static>() {}

fn entry(path: &str, kind: EntryKind) -> ProjectEntry {
    let segments: Vec<&str> = path.split('/').collect();
    let path: PathBuf = segments.iter().collect();
    ProjectEntry {
        path: Arc::from(path),
        depth: (segments.len() - 1) as u16,
        kind,
        issue: None,
    }
}

fn with_issue(mut entry: ProjectEntry, issue: EntryIssue) -> ProjectEntry {
    entry.issue = Some(issue);
    entry
}

fn snapshot(entries: Vec<ProjectEntry>) -> Result<ProjectSnapshot, SnapshotError> {
    ProjectSnapshot::new(
        Arc::from(Path::new(r"C:\hbs-fixture\root")),
        7,
        entries,
        ScanState::Complete,
    )
}

fn unreadable() -> EntryIssue {
    EntryIssue::Unreadable(IoFailure {
        kind: std::io::ErrorKind::PermissionDenied,
        os_code: Some(5),
        message: "denied".to_owned(),
    })
}

#[test]
fn the_project_types_are_comparable_values() {
    value::<ScanLimits>();
    value::<EntryKind>();
    value::<EntryIssue>();
    value::<ProjectEntry>();
    value::<ScanState>();
    value::<FileListItem>();
    value::<SnapshotError>();
    value::<ProjectSnapshot>();
    value::<ProjectState>();
    value::<ProjectError>();
    value::<ProjectEvent>();
    value::<TestKey>();
    copied::<ScanLimits>();
    copied::<EntryKind>();
    copied::<ScanState>();
    copied::<SnapshotError>();
    hashed::<TestKey>();
    shared_between_threads::<ProjectSnapshot>();
    shared_between_threads::<ProjectState>();
    emits::<Project, ProjectEvent>();
}

/// S2-CG plan 4.2 and OD-23, [ours]: written here by hand.
#[test]
fn the_product_scan_bounds_are_fifty_thousand_entries_and_depth_sixty_four() {
    assert_eq!(
        ScanLimits::PRODUCT,
        ScanLimits {
            entries: 50_000,
            depth: 64
        }
    );
}

/// Folders, then links, then files in each folder; names by lower-cased scalars, equal ones by
/// their bytes; depth first. The accessors give back what was passed.
#[test]
fn new_takes_entries_in_the_contract_order() {
    let entries = vec![
        entry("A", EntryKind::Folder),
        entry("A/x.hbt", EntryKind::File),
        entry("a", EntryKind::Folder),
        entry("b", EntryKind::Folder),
        entry("b/깊은 폴더", EntryKind::Folder),
        entry("b/깊은 폴더/c.hbt", EntryKind::File),
        entry("b/Z.hbt", EntryKind::File),
        with_issue(entry("c", EntryKind::Folder), unreadable()),
        with_issue(
            entry("d", EntryKind::Folder),
            EntryIssue::TooDeep { limit: 1 },
        ),
        entry("Ab", EntryKind::Link),
        entry("b", EntryKind::Link),
        entry("README.md", EntryKind::File),
        entry("z.hbt", EntryKind::File),
        entry("전원.hbt", EntryKind::File),
    ];
    let made = ProjectSnapshot::new(
        Arc::from(Path::new(r"C:\hbs-fixture\root")),
        7,
        entries.clone(),
        ScanState::Truncated { limit: 14 },
    )
    .unwrap();
    assert_eq!(made.root().as_ref(), Path::new(r"C:\hbs-fixture\root"));
    assert_eq!(made.generation(), 7);
    assert_eq!(made.entries(), entries.as_slice());
    assert_eq!(made.scan(), ScanState::Truncated { limit: 14 });
}

/// Back at a depth after a deeper entry, the order compares with the last entry of that
/// depth, not with the deeper one (`z` would come after `b`).
#[test]
fn the_order_compares_entries_of_one_folder_only() {
    let entries = vec![
        entry("a", EntryKind::Folder),
        entry("a/z.hbt", EntryKind::File),
        entry("b", EntryKind::Folder),
        entry("b/a.hbt", EntryKind::File),
        entry("c.hbt", EntryKind::File),
    ];
    assert!(snapshot(entries).is_ok());
}

#[test]
fn an_empty_list_is_a_snapshot_without_files() {
    let made = snapshot(Vec::new()).unwrap();
    assert!(made.entries().is_empty());
    assert!(made.files().is_empty());
}

#[test]
fn new_refuses_a_path_that_is_not_plain_name_segments() {
    let cases: Vec<(PathBuf, u16)> = vec![
        (PathBuf::new(), 0),
        (PathBuf::from(r"C:\hbs-fixture\a"), 1),
        (PathBuf::from(r"\a"), 0),
        (PathBuf::from("."), 0),
        (["a", ".."].iter().collect(), 1),
        (["..", "a"].iter().collect(), 1),
    ];
    for (path, depth) in cases {
        let bad = ProjectEntry {
            path: Arc::from(path.as_path()),
            depth,
            kind: EntryKind::File,
            issue: None,
        };
        let entries = vec![entry("a", EntryKind::Folder), bad];
        assert_eq!(
            snapshot(entries),
            Err(SnapshotError::Path { index: 1 }),
            "{}",
            path.display()
        );
    }
}

#[test]
fn new_refuses_an_entry_whose_depth_does_not_fit() {
    let mut wrong_depth = entry("a/b.hbt", EntryKind::File);
    wrong_depth.depth = 0;
    let cases: Vec<(&str, Vec<ProjectEntry>)> = vec![
        (
            "depth is not the segments less one",
            vec![entry("a", EntryKind::Folder), wrong_depth],
        ),
        (
            "the first entry is deeper than the root",
            vec![entry("a/b.hbt", EntryKind::File)],
        ),
        (
            "two levels deeper than the entry before",
            vec![
                entry("a", EntryKind::Folder),
                entry("a/b/c.hbt", EntryKind::File),
            ],
        ),
        (
            "inside a file",
            vec![
                entry("a", EntryKind::File),
                entry("a/b.hbt", EntryKind::File),
            ],
        ),
        (
            "inside a link",
            vec![
                entry("a", EntryKind::Link),
                entry("a/b.hbt", EntryKind::File),
            ],
        ),
        (
            "inside an unreadable folder",
            vec![
                with_issue(entry("a", EntryKind::Folder), unreadable()),
                entry("a/b.hbt", EntryKind::File),
            ],
        ),
        (
            "inside a folder that was too deep",
            vec![
                with_issue(
                    entry("a", EntryKind::Folder),
                    EntryIssue::TooDeep { limit: 0 },
                ),
                entry("a/b.hbt", EntryKind::File),
            ],
        ),
        (
            "under another folder than the one it follows",
            vec![
                entry("a", EntryKind::Folder),
                entry("b/c.hbt", EntryKind::File),
            ],
        ),
        (
            "under a folder that was left",
            vec![
                entry("a", EntryKind::Folder),
                entry("b", EntryKind::Folder),
                entry("a/c.hbt", EntryKind::File),
            ],
        ),
    ];
    for (name, entries) in cases {
        let last = entries.len() - 1;
        assert_eq!(
            snapshot(entries),
            Err(SnapshotError::Depth { index: last }),
            "{name}"
        );
    }
}

#[test]
fn new_refuses_entries_out_of_order_in_a_folder() {
    let cases: Vec<(&str, Vec<ProjectEntry>)> = vec![
        (
            "a file before a folder",
            vec![
                entry("a.hbt", EntryKind::File),
                entry("b", EntryKind::Folder),
            ],
        ),
        (
            "a link before a folder",
            vec![entry("a", EntryKind::Link), entry("b", EntryKind::Folder)],
        ),
        (
            "a file before a link",
            vec![entry("a.hbt", EntryKind::File), entry("b", EntryKind::Link)],
        ),
        (
            "names in reverse order",
            vec![
                entry("b.hbt", EntryKind::File),
                entry("a.hbt", EntryKind::File),
            ],
        ),
        (
            "letter case does not order first",
            vec![
                entry("B.hbt", EntryKind::File),
                entry("a.hbt", EntryKind::File),
            ],
        ),
        (
            "equal lower-cased names by their bytes",
            vec![
                entry("a.hbt", EntryKind::File),
                entry("A.hbt", EntryKind::File),
            ],
        ),
        (
            "a name twice",
            vec![
                entry("a.hbt", EntryKind::File),
                entry("a.hbt", EntryKind::File),
            ],
        ),
        (
            "Hangul after ASCII",
            vec![
                entry("전원.hbt", EntryKind::File),
                entry("z.hbt", EntryKind::File),
            ],
        ),
        (
            "in a folder",
            vec![
                entry("t", EntryKind::Folder),
                entry("t/b.hbt", EntryKind::File),
                entry("t/a.hbt", EntryKind::File),
            ],
        ),
    ];
    for (name, entries) in cases {
        let last = entries.len() - 1;
        assert_eq!(
            snapshot(entries),
            Err(SnapshotError::Order { index: last }),
            "{name}"
        );
    }
}

/// The file list: every `File` entry in entry order with its index, name and folder (`/`
/// between segments, empty in the root); folders and links are not in it.
#[test]
fn the_file_list_holds_every_file_entry_with_its_name_and_folder() {
    let made = snapshot(vec![
        entry("tests", EntryKind::Folder),
        entry("tests/전원 시험", EntryKind::Folder),
        entry("tests/전원 시험/power cycle.hbt", EntryKind::File),
        entry("tests/link", EntryKind::Link),
        entry("tests/boot.hbt", EntryKind::File),
        entry("README.md", EntryKind::File),
    ])
    .unwrap();
    let item = |entry: u32, name: &str, folder: &str| FileListItem {
        entry,
        name: Arc::from(name),
        folder: Arc::from(folder),
    };
    assert_eq!(
        made.files().as_ref(),
        [
            item(2, "power cycle.hbt", "tests/전원 시험"),
            item(4, "boot.hbt", "tests"),
            item(5, "README.md", ""),
        ]
    );
}

/// A name that is not Unicode orders by its text with U+FFFD and then by its bytes, and the
/// file list shows U+FFFD.
#[test]
fn a_name_that_is_not_unicode_is_listed_with_the_replacement_character() {
    let name = OsString::from_wide(&[u16::from(b'a'), 0xD800]);
    let odd = ProjectEntry {
        path: Arc::from(Path::new(&name)),
        depth: 0,
        kind: EntryKind::File,
        issue: None,
    };
    let made = snapshot(vec![entry("a.hbt", EntryKind::File), odd.clone()]).unwrap();
    assert_eq!(made.files()[1].name.as_ref(), "a\u{FFFD}");
    assert_eq!(
        snapshot(vec![odd, entry("a.hbt", EntryKind::File)]),
        Err(SnapshotError::Order { index: 1 })
    );
}

type OpenFolderCall = fn(&mut Project, &Path, &mut Context<Project>) -> Result<(), ProjectError>;

#[test]
fn the_project_calls_have_their_listed_signatures() {
    let _: fn(&Project) -> Arc<ProjectState> = Project::state;
    let _: fn(&Project) -> u64 = Project::inputs;
    let _: OpenFolderCall = Project::open_folder;
    let _: fn(&mut Project, &mut Context<Project>) -> Result<(), ProjectError> = Project::rescan;
    let _: fn(&mut Project, &mut Context<Project>) = Project::close;
}

/// A new service holds no folder, hands out the same state until it changes, and its input
/// generation starts at zero.
#[gpui::test]
fn a_new_project_holds_no_folder(cx: &mut TestAppContext) {
    let documents = cx.new(Documents::new);
    let project = cx.new(|cx| Project::new(documents, ScanLimits::PRODUCT, cx));
    let first = project.read_with(cx, |project, _| project.state());
    let second = project.read_with(cx, |project, _| project.state());
    assert_eq!(*first, ProjectState::NoFolder);
    assert!(Arc::ptr_eq(&first, &second));
    assert_eq!(project.read_with(cx, |project, _| project.inputs()), 0);
}
