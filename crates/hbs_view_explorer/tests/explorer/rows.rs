//! `visible_rows` (`hbs_view_explorer.md` 49.3 to 49.5, case list "행" and "모르는 것과 문제"):
//! the invented project of contract 27 under three expansion sets and the filters, snapshots
//! built by hand with every entry whose content is not known, and files the index cannot read
//! or whose tags are not known. Each list is written by hand: order, depth, label, kind, note
//! and icon.

use std::fs::{File, OpenOptions};
use std::io::ErrorKind;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::TestAppContext;
use hbs_ui::icons::Icon;
use hbs_view_explorer::{
    EXPLORER_TRUNCATED, ExpandedSet, ExplorerRow, ExplorerRowKind, TagFilter, visible_rows,
};
use hbs_workspace::fixtures::{NOT_UTF8, doc_over_limit};
use hbs_workspace::{
    EntryIssue, EntryKind, FileIndex, IoFailure, OpenError, ProjectEntry, ProjectSnapshot,
    ScanState,
};

use super::{assert_entries, file, folder, labels, project, ready, row, test_row};
use crate::support::{ExplorerHarness, Scratch};

/// The expansion set of the relative `paths`.
fn expanded(paths: &[&str]) -> ExpandedSet {
    let mut set = ExpandedSet::new();
    for path in paths {
        set.insert(Arc::from(Path::new(path)));
    }
    set
}

fn rows(snapshot: &ProjectSnapshot, set: &ExpandedSet, filter: &str) -> Vec<ExplorerRow> {
    visible_rows(
        hbs_ui::UiLanguage::Korean,
        snapshot,
        set,
        &TagFilter::new(filter),
    )
}

/// The rows of the invented project with `tests`, `tests\전원 시험` and its test file
/// expanded.
fn power_open() -> Vec<ExplorerRow> {
    vec![
        folder(0, 0, "drafts", false),
        folder(1, 0, "tests", true),
        folder(2, 1, "전원 시험", true),
        file(3, 2, "power cycle.hbt", Some(true), None),
        test_row(3, 0, 3, "전원 껐다 켜기", Some("smoke power")),
        file(4, 1, "boot.hbt", Some(false), None),
        file(5, 0, "README.md", None, None),
    ]
}

/// What the filter `smoke` keeps of the invented project: the one test that has the tag, its
/// file and the folders above it, all expanded.
fn smoke() -> Vec<ExplorerRow> {
    vec![
        folder(1, 0, "tests", true),
        folder(2, 1, "전원 시험", true),
        file(3, 2, "power cycle.hbt", Some(true), None),
        test_row(3, 0, 3, "전원 껐다 켜기", Some("smoke power")),
    ]
}

#[gpui::test]
fn the_invented_project_shows_the_rows_of_each_expansion(cx: &mut TestAppContext) {
    let (_h, scratch, snapshot) = project("explorer-rows-project", cx);
    // Nothing expanded: the entries at depth 0; the empty folder can be expanded, the file
    // that is no test is a leaf without a note.
    assert_eq!(
        rows(&snapshot, &ExpandedSet::new(), ""),
        [
            folder(0, 0, "drafts", false),
            folder(1, 0, "tests", false),
            file(5, 0, "README.md", None, None),
        ]
    );
    // `tests`: its folder and its test file, which can be expanded to its one test.
    assert_eq!(
        rows(&snapshot, &expanded(&["tests"]), ""),
        [
            folder(0, 0, "drafts", false),
            folder(1, 0, "tests", true),
            folder(2, 1, "전원 시험", false),
            file(4, 1, "boot.hbt", Some(false), None),
            file(5, 0, "README.md", None, None),
        ]
    );
    // `tests`, `tests\전원 시험` and its test file: the test with its title and its tags.
    let power = [
        "tests",
        r"tests\전원 시험",
        r"tests\전원 시험\power cycle.hbt",
    ];
    assert_eq!(rows(&snapshot, &expanded(&power), ""), power_open());
    // The test without `id` and `tags`: its title, no note.
    let all = [
        "tests",
        r"tests\전원 시험",
        r"tests\전원 시험\power cycle.hbt",
        r"tests\boot.hbt",
    ];
    let mut with_boot = power_open();
    with_boot[5] = file(4, 1, "boot.hbt", Some(true), None);
    with_boot.insert(6, test_row(4, 0, 2, "전원 켜기", None));
    assert_eq!(rows(&snapshot, &expanded(&all), ""), with_boot);
    // An expanded entry under a collapsed folder stays hidden, and an empty folder expanded
    // shows nothing under it.
    assert_eq!(
        rows(
            &snapshot,
            &expanded(&["drafts", r"tests\전원 시험", r"tests\boot.hbt"]),
            ""
        ),
        [
            folder(0, 0, "drafts", true),
            folder(1, 0, "tests", false),
            file(5, 0, "README.md", None, None),
        ]
    );
    scratch.finish();
}

#[gpui::test]
fn a_filter_keeps_the_tests_with_all_its_tags_their_files_and_folders(cx: &mut TestAppContext) {
    let (_h, scratch, snapshot) = project("explorer-rows-filter", cx);
    let all = expanded(&[
        "drafts",
        "tests",
        r"tests\전원 시험",
        r"tests\전원 시험\power cycle.hbt",
        r"tests\boot.hbt",
    ]);
    for set in [ExpandedSet::new(), all.clone()] {
        // One name, two names in either order, other white space: the same test. The
        // expansion is not used while filtering.
        for filter in [
            "smoke",
            "smoke power",
            "power smoke",
            " smoke\u{3000}power\t",
        ] {
            assert_eq!(rows(&snapshot, &set, filter), smoke(), "{filter:?}");
        }
        // A test must carry every name; names are compared letter for letter; a title is
        // no tag. Nothing stays: the tree shows its empty label.
        for filter in ["smoke slow", "Smoke", "power-cycle", "전원"] {
            let got = rows(&snapshot, &set, filter);
            assert!(got.is_empty(), "{filter:?}: {:?}", labels(&got));
        }
    }
    scratch.finish();
}

/// A snapshot built by hand (no disk) with each entry whose content is not known: a folder
/// that could not be listed, a folder at the depth bound, a link, test files not indexed yet,
/// and a file that is no test.
fn not_known(scan: ScanState) -> Arc<ProjectSnapshot> {
    let entry = |path: &str, depth: u16, kind: EntryKind, issue: Option<EntryIssue>| ProjectEntry {
        path: Arc::from(Path::new(path)),
        depth,
        kind,
        issue,
    };
    let denied = IoFailure {
        kind: ErrorKind::PermissionDenied,
        os_code: Some(5),
        message: "Access is denied. (os error 5)".to_owned(),
    };
    let entries = vec![
        entry(
            "a",
            0,
            EntryKind::Folder,
            Some(EntryIssue::Unreadable(denied)),
        ),
        entry("c", 0, EntryKind::Folder, None),
        entry(
            r"c\deep",
            1,
            EntryKind::Folder,
            Some(EntryIssue::TooDeep { limit: 1 }),
        ),
        entry(r"c\x.hbt", 1, EntryKind::File, None),
        entry("링크", 0, EntryKind::Link, None),
        entry("x.hbt", 0, EntryKind::File, None),
        entry("y.txt", 0, EntryKind::File, None),
    ];
    Arc::new(
        ProjectSnapshot::new(
            Arc::from(Path::new(r"C:\hbs-fixture\모름")),
            3,
            entries,
            scan,
        )
        .unwrap(),
    )
}

const DENIED: &str = "쓸 수 없음(읽지 못함: 운영체제 원문: Access is denied. (os error 5))";
const TOO_DEEP: &str = "쓸 수 없음(깊이 한도를 넘음: 1)";

fn unreadable_folder(expanded: bool) -> ExplorerRow {
    row(
        Some(0),
        None,
        0,
        "a",
        ExplorerRowKind::Folder { expanded },
        Some(DENIED),
        Some(Icon::Warning),
    )
}

fn deep_folder(expanded: bool) -> ExplorerRow {
    row(
        Some(2),
        None,
        1,
        "deep",
        ExplorerRowKind::Folder { expanded },
        Some(TOO_DEEP),
        Some(Icon::Warning),
    )
}

fn link() -> ExplorerRow {
    row(
        Some(4),
        None,
        0,
        "링크",
        ExplorerRowKind::Link,
        Some("링크"),
        Some(Icon::Link),
    )
}

#[test]
fn entries_whose_content_is_not_known_stay_with_their_words() {
    let snapshot = not_known(ScanState::Complete);
    // Nothing expanded. A link is a leaf; a test file whose tests are not listed yet is a
    // leaf that says so; a file that is no test has no note.
    assert_eq!(
        rows(&snapshot, &ExpandedSet::new(), ""),
        [
            unreadable_folder(false),
            folder(1, 0, "c", false),
            link(),
            file(5, 0, "x.hbt", None, Some("찾는 중")),
            file(6, 0, "y.txt", None, None),
        ]
    );
    // A folder with an issue can be expanded; nothing is under it.
    assert_eq!(
        rows(&snapshot, &expanded(&["a", "c", r"c\deep"]), ""),
        [
            unreadable_folder(true),
            folder(1, 0, "c", true),
            deep_folder(true),
            file(3, 1, "x.hbt", None, Some("찾는 중")),
            link(),
            file(5, 0, "x.hbt", None, Some("찾는 중")),
            file(6, 0, "y.txt", None, None),
        ]
    );
}

#[test]
fn entries_whose_content_is_not_known_stay_while_filtering() {
    let snapshot = not_known(ScanState::Complete);
    // Whatever the filter: the folders with an issue (collapsed) and the link stay, the
    // test files not indexed stay as leaves, and the folder above them is out expanded; the
    // file that is no test goes.
    let kept = vec![
        unreadable_folder(false),
        folder(1, 0, "c", true),
        deep_folder(false),
        file(3, 1, "x.hbt", None, Some("찾는 중")),
        link(),
        file(5, 0, "x.hbt", None, Some("찾는 중")),
    ];
    for set in [ExpandedSet::new(), expanded(&["a", "c", r"c\deep"])] {
        for filter in ["smoke", "smoke power", "없는태그"] {
            assert_eq!(rows(&snapshot, &set, filter), kept, "{filter:?}");
        }
    }
}

#[test]
fn a_truncated_scan_says_so_in_its_first_row() {
    let snapshot = not_known(ScanState::Truncated { limit: 7 });
    let truncated = row(
        None,
        None,
        0,
        EXPLORER_TRUNCATED,
        ExplorerRowKind::Issue,
        None,
        Some(Icon::Warning),
    );
    let complete = not_known(ScanState::Complete);
    for (set, filter) in [
        (ExpandedSet::new(), ""),
        (expanded(&["a", "c"]), ""),
        (ExpandedSet::new(), "smoke"),
    ] {
        let mut want = vec![truncated.clone()];
        want.extend(rows(&complete, &set, filter));
        assert_eq!(rows(&snapshot, &set, filter), want, "{filter:?}");
    }
    // A truncated scan of nothing still says so.
    let empty = ProjectSnapshot::new(
        Arc::from(Path::new(r"C:\hbs-fixture\모름")),
        4,
        Vec::new(),
        ScanState::Truncated { limit: 0 },
    )
    .unwrap();
    assert_eq!(
        rows(&empty, &ExpandedSet::new(), ""),
        std::slice::from_ref(&truncated)
    );
    assert_eq!(rows(&empty, &ExpandedSet::new(), "smoke"), [truncated]);
    // FR-UXA-26: the English words are the file finder's for the same cut, as the Korean
    // ones are. Before FX-UI1b the explorer said "Too many items to display them all".
    let english = visible_rows(
        hbs_ui::UiLanguage::English,
        &empty,
        &ExpandedSet::new(),
        &TagFilter::new(""),
    );
    assert_eq!(
        english[0].label.as_ref(),
        "Too many entries; only some are shown"
    );
}

/// Holds the file at `path` open, shared with nobody, so that the index cannot read it.
fn lock(path: &Path) -> File {
    match OpenOptions::new().read(true).share_mode(0).open(path) {
        Ok(file) => file,
        Err(error) => panic!("locking {} failed: {error}", path.display()),
    }
}

/// Test files the index cannot read (one per refusal a scan can give) and test files whose
/// tags are partly not known, scanned by a real project. The entries, checked: 0
/// `locked.hbt`, 1 `long line.hbt`, 2 `not utf8.hbt`, 3 `too large.hbt`, 4 `깨진 태그.hbt`,
/// 5 `섞임.hbt`. Returns the snapshot and the note of the locked file, made by hand from the
/// system's text the index holds.
fn unreadable(cx: &mut TestAppContext) -> (ExplorerHarness, Scratch, Arc<ProjectSnapshot>, String) {
    let scratch = Scratch::new("explorer-rows-unreadable");
    let locked = scratch.write(&["locked.hbt"], "test 잠김\n".as_bytes());
    let long = ["test 긴 줄\n  # ".as_bytes(), &vec![b'a'; 65_533], b"\n"].concat();
    scratch.write(&["long line.hbt"], &long);
    scratch.write(&["not utf8.hbt"], NOT_UTF8);
    scratch.write(&["too large.hbt"], &doc_over_limit());
    scratch.write(&["깨진 태그.hbt"], "test 깨진 태그\n  tags\n".as_bytes());
    scratch.write(
        &["섞임.hbt"],
        concat!(
            "test 맞음\n",
            "  tags smoke power\n",
            "test 모름\n",
            "  tags smoke\n",
            "  frobnicate now\n",
            "test 아님\n",
            "  tags power\n",
        )
        .as_bytes(),
    );
    let held = lock(&locked);
    let mut h = ExplorerHarness::new(cx);
    h.open_folder(scratch.root()).unwrap();
    drop(held);
    let snapshot = ready(&mut h);
    assert_entries(
        &snapshot,
        &[
            "locked.hbt",
            "long line.hbt",
            "not utf8.hbt",
            "too large.hbt",
            "깨진 태그.hbt",
            "섞임.hbt",
        ],
    );
    let note = match snapshot.index(0) {
        Some(FileIndex::Unreadable(OpenError::Io(failure))) => match failure.message.trim() {
            "" => "쓸 수 없음(읽지 못함)".to_owned(),
            text => format!("쓸 수 없음(읽지 못함: 운영체제 원문: {text})"),
        },
        other => panic!("the locked file is {other:?}"),
    };
    (h, scratch, snapshot, note)
}

/// The leaf of a test file the index could not read: its reason, the warning icon.
fn refused(entry: u32, label: &str, note: &str) -> ExplorerRow {
    row(
        Some(entry),
        None,
        0,
        label,
        ExplorerRowKind::File { expanded: None },
        Some(note),
        Some(Icon::Warning),
    )
}

#[gpui::test]
fn unreadable_test_files_and_unknown_tags_stay_with_their_words(cx: &mut TestAppContext) {
    let (_h, scratch, snapshot, locked) = unreadable(cx);
    let refusals = vec![
        refused(0, "locked.hbt", &locked),
        refused(
            1,
            "long line.hbt",
            "쓸 수 없음(줄이 너무 긺: 2줄 65537바이트, 한도 65536바이트)",
        ),
        refused(2, "not utf8.hbt", "쓸 수 없음(UTF-8이 아님)"),
        refused(
            3,
            "too large.hbt",
            "쓸 수 없음(한도를 넘음: 2097153바이트, 한도 2097152바이트)",
        ),
    ];
    let broken = file(4, 0, "깨진 태그.hbt", Some(true), None);
    let broken_test = test_row(4, 0, 1, "깨진 태그", Some("태그를 읽지 못함"));
    let mixed = file(5, 0, "섞임.hbt", Some(true), None);
    let both = test_row(5, 0, 1, "맞음", Some("smoke power"));
    let unknown = test_row(5, 1, 1, "모름", Some("태그를 읽지 못함"));
    let power = test_row(5, 2, 1, "아님", Some("power"));

    // No filter, both readable files expanded: every test with its tags or with the words
    // that its tags are not known.
    let set = expanded(&["깨진 태그.hbt", "섞임.hbt"]);
    let mut want = refusals.clone();
    want.extend([
        broken.clone(),
        broken_test.clone(),
        mixed.clone(),
        both.clone(),
        unknown.clone(),
        power.clone(),
    ]);
    assert_eq!(rows(&snapshot, &set, ""), want);

    // While filtering, the files that could not be read stay, and a test whose tags are not
    // known stays without counting as a match; its file stays expanded with it.
    let cases: [(&str, Vec<ExplorerRow>); 4] = [
        (
            "smoke",
            vec![
                broken.clone(),
                broken_test.clone(),
                mixed.clone(),
                both.clone(),
                unknown.clone(),
            ],
        ),
        (
            "power smoke",
            vec![
                broken.clone(),
                broken_test.clone(),
                mixed.clone(),
                both.clone(),
                unknown.clone(),
            ],
        ),
        (
            "power",
            vec![
                broken.clone(),
                broken_test.clone(),
                mixed.clone(),
                both.clone(),
                unknown.clone(),
                power.clone(),
            ],
        ),
        (
            "slow",
            vec![
                broken.clone(),
                broken_test.clone(),
                mixed.clone(),
                unknown.clone(),
            ],
        ),
    ];
    for (filter, kept) in cases {
        let mut want = refusals.clone();
        want.extend(kept);
        for set in [ExpandedSet::new(), set.clone()] {
            assert_eq!(rows(&snapshot, &set, filter), want, "{filter:?}");
        }
    }
    scratch.finish();
}

#[test]
fn a_name_that_is_not_unicode_is_read_with_the_replacement_character() {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    // `a` followed by a lone surrogate, then `.txt`: not Unicode.
    let name = OsString::from_wide(&[0x61, 0xD800, 0x2E, 0x74, 0x78, 0x74]);
    let path: PathBuf = PathBuf::from(&name);
    let snapshot = ProjectSnapshot::new(
        Arc::from(Path::new(r"C:\hbs-fixture\모름")),
        5,
        vec![ProjectEntry {
            path: Arc::from(path),
            depth: 0,
            kind: EntryKind::File,
            issue: None,
        }],
        ScanState::Complete,
    )
    .unwrap();
    assert_eq!(
        rows(&snapshot, &ExpandedSet::new(), ""),
        [file(0, 0, "a\u{FFFD}.txt", None, None)]
    );
}

#[gpui::test]
fn scripts_commands_and_profiles_come_from_the_index(cx: &mut TestAppContext) {
    let scratch = Scratch::new("project-sections");
    scratch.write(
        &["mixed.hbt"],
        b"group cycle\n  wait 1 ms\ntest Boot\n  wait 2 ms\n",
    );
    scratch.write(&["only.hbt"], b"group boot\n  wait 1 ms\n");
    scratch.write(&["board.dut.toml"], b"");
    scratch.write(&["desk.bench.toml"], b"");
    scratch.write(&["notes.txt"], b"");
    let mut view = ExplorerHarness::new(cx);
    view.open_folder(scratch.root()).unwrap();
    let snapshot = ready(&mut view);
    let rows = hbs_view_explorer::script_rows(
        hbs_ui::UiLanguage::English,
        &snapshot,
        &expanded(&["mixed.hbt"]),
        &TagFilter::default(),
        [true; 4],
        None,
    );
    assert_eq!(
        rows.iter()
            .map(|row| row.label.as_ref())
            .collect::<Vec<&str>>(),
        [
            "Test scripts",
            "mixed.hbt",
            "Boot",
            "Commands",
            "cycle",
            "boot",
            "DUT profiles",
            "board.dut.toml",
            "Run suites"
        ]
    );
    assert_eq!(rows[4].note.as_deref(), Some("mixed.hbt"));
    assert_eq!(rows[5].note.as_deref(), Some("only.hbt"));
    assert_eq!(rows[2].depth, 2);
    // C-F13 of the independent review of FU3: the rows choose their note's style. A section's
    // count and a test file's number of tests are counts; a group's file is a note. Catches a
    // style that does not follow the row (the arbitrary notes of the surface tests choose none).
    use hbs_ui::tree::TreeDetailStyle::{Count, Note};
    assert_eq!(
        [0, 1, 3, 4, 6].map(|i| (rows[i].label.to_string(), rows[i].detail_style)),
        [
            ("Test scripts".to_owned(), Count),
            ("mixed.hbt".to_owned(), Count),
            ("Commands".to_owned(), Count),
            ("cycle".to_owned(), Note),
            ("DUT profiles".to_owned(), Count),
        ]
    );
    assert_eq!(rows[1].note.as_deref(), Some("1"));
    let source = hbs_view_explorer::ExplorerSource::new(None, rows.clone().into());
    use hbs_ui::tree::TreeSource;
    assert_eq!(source.visual_depth(1, rows[1].depth), 0);
    assert_eq!(source.visual_depth(2, rows[2].depth), 1);
    assert_eq!(source.parent(2), Some(1));
    let file = scratch.root().join("board.dut.toml");
    let detail = hbs_view_explorer::script_rows(
        hbs_ui::UiLanguage::English,
        &snapshot,
        &expanded(&["board.dut.toml"]),
        &TagFilter::default(),
        [false, false, true, false],
        Some(&file),
    );
    assert_eq!(detail[3].icon, Some(Icon::Warning));
    assert!(
        detail[3]
            .note
            .as_deref()
            .unwrap()
            .starts_with("Selected · ")
    );
    assert!(
        detail[3]
            .note
            .as_deref()
            .unwrap()
            .contains(&*detail[4].label)
    );
    assert_eq!(detail[4].depth, 2);
    assert!(!detail[4].label.is_empty());
    scratch.finish();
}

#[gpui::test]
fn tests_ignore_the_folder_filter_and_preserve_unknown_files(cx: &mut TestAppContext) {
    let scratch = Scratch::new("scripts-tag-filter");
    scratch.write(
        &["suite.hbt"],
        b"test Yes\n  tags smoke\n  wait 1 ms\ntest No\n  tags bench\n",
    );
    scratch.write(&["broken.hbt"], NOT_UTF8);
    let mut h = ExplorerHarness::new(cx);
    h.open_folder(scratch.root()).unwrap();
    ready(&mut h);
    h.update(|v, _, cx| v.show_folders(false, cx));
    h.update(|v, _, cx| v.expand_entry(std::path::Path::new("suite.hbt"), cx));
    h.set_filter("smoke");
    h.draw();
    let frame = h.frame();
    let labels = frame
        .rows
        .iter()
        .map(|r| r.label.as_str())
        .collect::<Vec<_>>();
    assert!(
        labels.contains(&"Yes") && labels.contains(&"No"),
        "{labels:?}"
    );
    assert!(
        frame
            .rows
            .iter()
            .any(|r| r.label == "broken.hbt" && r.icon == Some(Icon::Warning))
    );
    scratch.finish();
}

#[gpui::test]
fn selected_profile_expands_declared_role_types_and_simulation(cx: &mut TestAppContext) {
    let scratch = Scratch::new("profile-children");
    scratch.write(&["board.dut.toml"], b"schema = 1\nname = \"board\"\nsim = \"board.sim.toml\"\n[role.link]\ntype = \"console\"\n");
    let mut view = ExplorerHarness::new(cx);
    view.open_folder(scratch.root()).unwrap();
    let snapshot = ready(&mut view);
    let entries = hbs_view_explorer::script_rows(
        hbs_ui::UiLanguage::Korean,
        &snapshot,
        &expanded(&["board.dut.toml"]),
        &TagFilter::default(),
        [false, false, true, false],
        Some(&scratch.root().join("board.dut.toml")),
    );
    assert_eq!(entries[3].note.as_deref(), Some("선택됨"));
    // C-F13 of the independent review of FU3: the chosen profile's note is the accent.
    assert_eq!(
        entries[3].detail_style,
        hbs_ui::tree::TreeDetailStyle::Accent
    );
    assert_eq!(
        entries[4].label.as_str(),
        "역할 · 테스트가 장치를 부르는 이름"
    );
    assert_eq!(entries[5].label.as_str(), "link");
    assert_eq!(entries[5].note.as_deref(), Some("console"));
    assert_eq!(
        entries[6].label.as_str(),
        "시뮬레이션 모델 · 모의 보드가 응답하는 방식"
    );
    assert_eq!(entries[7].label.as_str(), "board.sim.toml");
    scratch.finish();
}

#[gpui::test]
fn bound_profile_follows_the_current_choice_and_later_changes(cx: &mut TestAppContext) {
    use gpui::AppContext;
    use hbs_workspace::WorkspaceContext;

    let scratch = Scratch::new("explorer-chosen-profile");
    for name in ["alpha", "beta"] {
        scratch.write(
            &[&format!("{name}.dut.toml")],
            format!("schema = 1\nname = \"{name}\"\n").as_bytes(),
        );
    }
    let mut h = ExplorerHarness::new(cx);
    h.open_folder(scratch.root()).unwrap();
    ready(&mut h);
    let context = h.cx.update(|_, cx| cx.new(WorkspaceContext::new));
    let choose = |h: &mut ExplorerHarness, name: Option<&str>| {
        let path = name.map(|s| Arc::from(scratch.root().join(s).as_path()));
        context.update(&mut h.cx, |c, cx| c.set(path, None, None, cx));
        h.draw();
    };
    choose(&mut h, Some("alpha.dut.toml"));
    h.update(|v, _, cx| {
        v.show_folders(false, cx);
        v.bind_context(&context, cx);
    });
    h.draw();
    let tree = h.tree_focus();
    h.focus(&tree);
    h.key("end");
    h.key("right");
    h.draw();
    let selected = |h: &mut ExplorerHarness| {
        h.frame()
            .rows
            .iter()
            .filter(|r| r.note.as_deref() == Some("선택됨"))
            .map(|r| r.label.to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(selected(&mut h), ["alpha.dut.toml"]);
    choose(&mut h, Some("beta.dut.toml"));
    assert_eq!(selected(&mut h), ["beta.dut.toml"]);
    choose(&mut h, None);
    assert!(selected(&mut h).is_empty());
    scratch.finish();
}

#[gpui::test]
fn both_mode_buttons_fit_at_ui14(cx: &mut TestAppContext) {
    let mut h = ExplorerHarness::new(cx);
    for lang in [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean] {
        h.appearance.update(&mut h.cx, |look, cx| {
            let font = hbs_ui::metrics::FontSize::new(14).unwrap();
            look.set_fonts(font, font, cx);
            look.set_language(lang, cx);
        });
        h.draw();
        let tests =
            h.cx.debug_bounds(lang.label("text:Tests", "text:테스트"))
                .unwrap();
        let folders =
            h.cx.debug_bounds(lang.label("text:Folders", "text:폴더"))
                .unwrap();
        assert!(tests.right() <= folders.left());
        for (bounds, title) in [
            (tests, lang.label("Tests", "테스트")),
            (folders, lang.label("Folders", "폴더")),
        ] {
            let width = h.cx.update(|w, _| {
                w.text_system()
                    .shape_line(
                        title.into(),
                        gpui::px(12.25),
                        &[gpui::TextRun {
                            len: title.len(),
                            font: gpui::font(hbs_ui::metrics::FONT_FAMILY),
                            ..Default::default()
                        }],
                        None,
                    )
                    .width
            });
            // At UI 14 a mode segment uses the 12.25 DIP body
            // face and 3.5 DIP of padding on each side.
            assert!(
                bounds.size.width >= width + gpui::px(7.),
                "{title}: {bounds:?}, glyph width {width:?}"
            );
        }
    }
}

/// Package LB-G (ADR 0057; `hbs_view_explorer.md` "P2-C"): a bench's local layer
/// `<name>.bench.local.toml` is no row of its own beside its bench file; the bench file's row
/// opens to one child `이 PC` with the bench file's icon, whose entry is the local layer's. A
/// local layer whose folder has no bench file of its name stands alone with its file name, a
/// warning and `공용 층 없음`. A bench file without a local layer stays a leaf. Catches the
/// local layer listed twice or not at all, under another bench, named by its file name under
/// its bench, a lone layer shown as a plain file, and every bench file made expandable.
#[test]
fn a_local_layer_is_its_benchs_child_and_alone_it_warns() {
    let entry = |path: &str, depth: u16, kind: EntryKind| ProjectEntry {
        path: Arc::from(Path::new(path)),
        depth,
        kind,
        issue: None,
    };
    let entries = vec![
        entry("benches", 0, EntryKind::Folder),
        entry(r"benches\desk3.bench.local.toml", 1, EntryKind::File),
        entry(r"benches\desk3.bench.toml", 1, EntryKind::File),
        entry(r"benches\lone.bench.local.toml", 1, EntryKind::File),
        entry(r"benches\solo.bench.toml", 1, EntryKind::File),
    ];
    let snapshot = ProjectSnapshot::new(
        Arc::from(Path::new(r"C:\hbs-fixture\벤치 층")),
        1,
        entries,
        ScanState::Complete,
    )
    .unwrap();
    let lone = row(
        Some(3),
        None,
        1,
        "lone.bench.local.toml",
        ExplorerRowKind::File { expanded: None },
        Some("공용 층 없음"),
        Some(Icon::Warning),
    );
    assert_eq!(
        rows(&snapshot, &expanded(&["benches"]), ""),
        vec![
            folder(0, 0, "benches", true),
            file(2, 1, "desk3.bench.toml", Some(false), None),
            lone.clone(),
            file(4, 1, "solo.bench.toml", None, None),
        ]
    );
    assert_eq!(
        rows(
            &snapshot,
            &expanded(&["benches", r"benches\desk3.bench.toml"]),
            ""
        ),
        vec![
            folder(0, 0, "benches", true),
            file(2, 1, "desk3.bench.toml", Some(true), None),
            file(1, 2, "이 PC", None, None),
            lone,
            file(4, 1, "solo.bench.toml", None, None),
        ]
    );
    let english = visible_rows(
        hbs_ui::UiLanguage::English,
        &snapshot,
        &expanded(&["benches", r"benches\desk3.bench.toml"]),
        &TagFilter::new(""),
    );
    assert_eq!(english[2].label.as_ref(), "This PC");
    assert_eq!(english[3].note.as_deref(), Some("No shared layer"));
}

/// Package SUITE-G (ADR 0058, `hbs_view_explorer.md` "P2-C"): the run suite files are the rows of
/// the section `실행 묶음` / `Run suites`, after the DUT profiles: a readable suite is its name with
/// the count of its entries and the list icon, one the decoder refuses is its file name with the
/// first error where it stands and the warning icon. In the folder view each is its file name with
/// the same note and icon. Catches: a suite file shown as a bare file (no section, no name, no
/// count), a refused suite shown as readable, a suite counted in another section.
#[gpui::test]
fn the_run_suites_are_their_own_section_with_their_entries_count(cx: &mut TestAppContext) {
    let scratch = Scratch::new("explorer-suites");
    scratch.write(&["a.hbt"], b"test A\n  wait 1 ms\n");
    scratch.write(
        &["suites", "nightly.suite.toml"],
        b"schema = 1\nname = \"nightly\"\n\n[[entry]]\nfile = \"../a.hbt\"\n\n[[entry]]\nfile = \"../b.hbt\"\n",
    );
    scratch.write(
        &["suites", "broken.suite.toml"],
        b"schema = 1\nname = \"other\"\n\n[[entry]]\nfile = \"../a.hbt\"\n",
    );
    let mut view = ExplorerHarness::new(cx);
    view.open_folder(scratch.root()).unwrap();
    let snapshot = ready(&mut view);
    for (lang, section, entries, place) in [
        (
            hbs_ui::UiLanguage::English,
            "Run suites",
            "2 entries",
            "2:8 · name: The name",
        ),
        (
            hbs_ui::UiLanguage::Korean,
            "실행 묶음",
            "항목 2",
            "2:8 · name: 이름이",
        ),
    ] {
        let rows = hbs_view_explorer::script_rows(
            lang,
            &snapshot,
            &ExpandedSet::new(),
            &TagFilter::default(),
            [false, false, false, true],
            None,
        );
        let shown: Vec<(&str, Option<&str>, Option<Icon>, u16)> = rows
            .iter()
            .skip(3)
            .map(|row| (row.label.as_ref(), row.note.as_deref(), row.icon, row.depth))
            .collect();
        assert_eq!(
            shown[0],
            (section, Some("2"), Some(Icon::Info), 0),
            "{lang:?}"
        );
        assert_eq!(
            (shown[1].0, shown[1].2, shown[1].3),
            ("broken.suite.toml", Some(Icon::Warning), 1),
            "{lang:?}"
        );
        assert!(
            shown[1].1.is_some_and(|note| note.starts_with(place)),
            "{lang:?}: {shown:?}"
        );
        assert_eq!(
            shown[2],
            ("nightly", Some(entries), Some(Icon::Outline), 1),
            "{lang:?}"
        );
        assert_eq!(shown.len(), 3, "{lang:?}: {shown:?}");
        // The rows open their files.
        assert!(
            rows[4..]
                .iter()
                .all(|row| row.kind == ExplorerRowKind::File { expanded: None }),
            "{lang:?}"
        );
    }
    let folders = visible_rows(
        hbs_ui::UiLanguage::English,
        &snapshot,
        &expanded(&["suites"]),
        &TagFilter::default(),
    );
    let nightly = folders
        .iter()
        .find(|row| row.label.as_ref() == "nightly.suite.toml")
        .unwrap_or_else(|| panic!("{folders:#?}"));
    assert_eq!(
        (nightly.note.as_deref(), nightly.icon),
        (Some("2 entries"), Some(Icon::Outline))
    );
    scratch.finish();
}
