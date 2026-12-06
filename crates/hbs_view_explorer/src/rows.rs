//! The rows the explorer's tree shows (`hbs_view_explorer.md` 49.3 to 49.5; S2-CG plan 7.2
//! items 2 and 4).
//!
//! [`visible_rows`] is a pure function of a snapshot, an expansion set and a tag filter. The
//! view calls it on the background executor (49.6); it reads the snapshot's entries, file
//! kinds, test index and unsaved entries, and nothing else.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use gpui::SharedString;
use hbs_ui::{icons::Icon, tree::TreeDetailStyle};
use hbs_workspace::{
    EntryKind, FileIndex, FileKind, ProjectEntry, ProjectSnapshot, ScanState, Tags, TestEntry,
};

use crate::strings::{
    EXPLORER_LINK, EXPLORER_NOTE_SEPARATOR, EXPLORER_SAVED_BYTES, EXPLORER_SCANNING,
    EXPLORER_TAGS_UNKNOWN, EXPLORER_TRUNCATED, EXPLORER_UNSAVED, issue_note, open_error_note,
};

/// What a row of the explorer stands for (49.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExplorerRowKind {
    /// A folder entry. Every folder can be expanded, also an empty one and one with an issue.
    Folder {
        expanded: bool,
    },
    /// A file entry. `expanded` is `Some` for a test file whose saved bytes list at least one
    /// test (it can be expanded to them), `None` for a leaf.
    File {
        expanded: Option<bool>,
    },
    Section {
        section: Section,
        expanded: bool,
    },
    Group {
        ordinal: usize,
    },
    ProfileDetail {
        ordinal: usize,
    },
    /// A link entry: listed, never followed (`hbs_workspace.md` 27.4).
    Link,
    /// A test inside its file's row.
    Test,
    /// A row that is not an entry: the first row of a truncated snapshot, or the root of a
    /// failed scan.
    Issue,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Tests,
    Commands,
    Profiles,
    /// The run suite files (ADR 0058, `hbs_view_explorer.md` "P2-C").
    Suites,
}

impl Section {
    pub(crate) fn hint(self, lang: hbs_ui::UiLanguage) -> &'static str {
        match self {
            Self::Tests => lang.label(
                "Each file contains tests. Expand a file to choose a test and open its source.",
                "파일마다 테스트가 있다. 파일을 펼쳐 테스트를 고르면 원문으로 이동한다.",
            ),
            Self::Commands => lang.label(
                "Tests use call to run these groups. Select a group to open its declaration.",
                "테스트는 call로 이 그룹을 부른다. 그룹을 고르면 선언으로 이동한다.",
            ),
            Self::Profiles => lang.label(
                "A profile declares the role names tests use, their device types and limits, and the simulation model.",
                "프로필은 테스트가 쓰는 역할 이름, 장비 타입과 한계, 시뮬레이션 모델을 정한다.",
            ),
            Self::Suites => lang.label(
                "A run suite runs several test files in one run. Select one to open its file.",
                "실행 묶음은 테스트 파일 여럿을 한 실행으로 돌린다. 고르면 그 파일을 연다.",
            ),
        }
    }
    pub(crate) const fn index(self) -> usize {
        self as usize
    }
}

/// One visible row, in the tree's order (49.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExplorerRow {
    /// The index of the entry in `ProjectSnapshot::entries`; `None` for an `Issue` row.
    pub entry: Option<u32>,
    /// For a `Test` row, the index of the test in its file's test index; else `None`.
    pub test: Option<u32>,
    /// The tree depth: the entry's depth, one more for a test, 0 for an `Issue` row.
    pub depth: u16,
    /// The entry's file name, the test's title as written, or the text of an `Issue` row.
    pub label: SharedString,
    pub kind: ExplorerRowKind,
    /// The notes of the row, joined by `EXPLORER_NOTE_SEPARATOR`, in the order of 49.3.
    pub note: Option<SharedString>,
    /// Presentation of the note, chosen from the source facts with the row.
    pub detail_style: TreeDetailStyle,
    /// The icon the tree draws before the label (49.4).
    pub icon: Option<Icon>,
}

/// The folders and test files that are expanded while no tag filter is set, by their path
/// relative to the root (`ProjectEntry::path`). A key is a path, not an entry index, so an
/// expanded folder stays expanded across a rescan. Kept in the UI state of each folder by the
/// assembly (package UXR-WORK, `ux.md` 2.1.3 「펼침의 저장」, `ExplorerView::expansion_rows`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExpandedSet {
    paths: HashSet<Arc<Path>>,
}

impl ExpandedSet {
    /// Nothing expanded.
    pub fn new() -> ExpandedSet {
        ExpandedSet::default()
    }

    /// Whether the entry at the relative `path` is expanded.
    pub fn contains(&self, path: &Path) -> bool {
        self.paths.contains(path)
    }

    /// Expands the entry at the relative `path`; `false` when it already was.
    pub fn insert(&mut self, path: Arc<Path>) -> bool {
        self.paths.insert(path)
    }

    /// Collapses the entry at the relative `path`; `false` when it was not expanded.
    pub fn remove(&mut self, path: &Path) -> bool {
        self.paths.remove(path)
    }

    /// How many entries are expanded.
    pub fn len(&self) -> usize {
        self.paths.len()
    }

    /// Whether nothing is expanded.
    pub fn is_empty(&self) -> bool {
        self.paths.is_empty()
    }

    /// The expanded paths in their order as paths, for a kept list that reads the same each time.
    pub fn sorted(&self) -> Vec<Arc<Path>> {
        let mut paths: Vec<_> = self.paths.iter().cloned().collect();
        paths.sort();
        paths
    }
}

/// The tag names of the filter field (49.5, EDT-7): the text split at white space, in the
/// order written. A tag name holds no white space (design 6.2), so no name is cut. Names are
/// kept exactly as written: tag names are case-sensitive. A text of only white space is the
/// empty filter.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TagFilter {
    names: Arc<[Arc<str>]>,
}

impl TagFilter {
    /// The filter the field text `text` names.
    pub fn new(text: &str) -> TagFilter {
        TagFilter {
            names: text.split_whitespace().map(Arc::from).collect(),
        }
    }

    /// The names, in the order written; a name written twice is here twice.
    pub fn names(&self) -> &[Arc<str>] {
        &self.names
    }

    /// Whether the filter names no tag: the tree then shows the folder by its expansion.
    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }

    /// Whether the test stays while this filter is set (49.5 items 2 and 3): its tags are known
    /// and hold every name of the filter, compared letter for letter, or its tags are not
    /// known (neither a match nor a mismatch, so not hidden).
    fn keeps(&self, test: &TestEntry) -> bool {
        match &test.tags {
            Tags::Known(tags) => self.names.iter().all(|name| tags.contains(name)),
            Tags::Unknown => true,
        }
    }
}

/// The rows of `snapshot` under `expanded` and `filter`, in the tree's order (49.3 to 49.5).
/// Pure; the view calls it on the background executor, never in `render`.
///
/// A truncated scan starts with an `Issue` row that says so. Then, with an empty filter, the
/// entries whose folders above are all in `expanded`, each test file in `expanded` followed by
/// its tests; with a filter, the tests the filter keeps with their files and the folders above
/// them, expanded, and every entry whose content is not known (a folder with an issue, a link,
/// a test file not indexed yet or not readable), whatever `expanded` holds.
pub fn visible_rows(
    lang: hbs_ui::UiLanguage,
    snapshot: &ProjectSnapshot,
    expanded: &ExpandedSet,
    filter: &TagFilter,
) -> Vec<ExplorerRow> {
    let mut rows = Vec::new();
    if matches!(snapshot.scan(), ScanState::Truncated { .. }) {
        rows.push(issue_row(
            SharedString::new_static(
                lang.label("Too many entries; only some are shown", EXPLORER_TRUNCATED),
            ),
            None,
        ));
    }
    if filter.is_empty() {
        expanded_rows(lang, snapshot, expanded, &mut rows);
    } else {
        filtered_rows(lang, snapshot, filter, &mut rows);
    }
    rows
}

/// The Tests presentation uses the saved declarations, never a folder-name heuristic.
pub fn script_rows(
    lang: hbs_ui::UiLanguage,
    snapshot: &ProjectSnapshot,
    expanded: &ExpandedSet,
    filter: &TagFilter,
    open: [bool; 4],
    chosen: Option<&Path>,
) -> Vec<ExplorerRow> {
    let mut rows = Vec::new();
    if matches!(snapshot.scan(), ScanState::Truncated { .. }) {
        rows.push(issue_row(
            lang.label("Too many entries; only some are shown", EXPLORER_TRUNCATED)
                .into(),
            None,
        ));
    }
    for (section, title) in [
        (
            Section::Tests,
            lang.label("Test scripts", "테스트 스크립트"),
        ),
        (Section::Commands, lang.label("Commands", "명령")),
        (Section::Profiles, lang.label("DUT profiles", "DUT 프로필")),
        (Section::Suites, lang.label("Run suites", "실행 묶음")),
    ] {
        let expanded_section = open[section.index()];
        rows.push(ExplorerRow {
            entry: None,
            test: None,
            depth: 0,
            label: title.into(),
            detail_style: TreeDetailStyle::Count,
            note: None,
            kind: ExplorerRowKind::Section {
                section,
                expanded: expanded_section,
            },
            icon: Some(Icon::Info),
        });
        let header = rows.len() - 1;
        let mut count = 0;
        for (number, entry) in (0u32..).zip(snapshot.entries()) {
            match (section, snapshot.kind(number)) {
                (Section::Tests, Some(FileKind::Test | FileKind::TestCsv)) => {
                    let facts = FileFacts::of(lang, snapshot, number);
                    if !snapshot.groups(number).is_empty() && facts.tests.is_empty() {
                        continue;
                    }
                    if !filter.is_empty()
                        && matches!(facts.index, Some(FileIndex::Tests(_)))
                        && !facts.tests.iter().any(|test| filter.keeps(test))
                    {
                        continue;
                    }
                    count += 1;
                    if !expanded_section {
                        continue;
                    }
                    let show = !filter.is_empty() || expanded.contains(&entry.path);
                    let mut file =
                        facts.row(number, entry, (!facts.tests.is_empty()).then_some(show));
                    file.depth = 1;
                    if matches!(facts.index, Some(FileIndex::Tests(_))) {
                        let total = facts.tests.len().to_string();
                        if file.note.is_none() {
                            file.detail_style = TreeDetailStyle::Count;
                        }
                        file.note = Some(match file.note {
                            Some(note) => format!("{note}{EXPLORER_NOTE_SEPARATOR}{total}").into(),
                            None => total.into(),
                        });
                    }
                    file.label = entry.path.to_string_lossy().replace('\\', "/").into();
                    rows.push(file);
                    if show {
                        for (n, test) in (0u32..)
                            .zip(facts.tests)
                            .filter(|(_, test)| filter.keeps(test))
                        {
                            let mut row = facts.test_row(number, entry, n, test);
                            row.depth = 2;
                            rows.push(row);
                        }
                    }
                }
                (Section::Commands, Some(FileKind::Test)) => {
                    count += snapshot.groups(number).len();
                    if !expanded_section {
                        continue;
                    }
                    for (ordinal, (group, _)) in snapshot.groups(number).iter().enumerate() {
                        let mut notes =
                            vec![entry.path.to_string_lossy().replace('\\', "/").into()];
                        if snapshot.unsaved().binary_search(&number).is_ok() {
                            notes.push(saved_contents(lang).into());
                        }
                        rows.push(ExplorerRow {
                            entry: Some(number),
                            test: None,
                            depth: 1,
                            label: group.clone().into(),
                            detail_style: TreeDetailStyle::Note,
                            note: joined(notes),
                            kind: ExplorerRowKind::Group { ordinal },
                            icon: Some(Icon::Group),
                        });
                    }
                }
                (Section::Profiles, Some(FileKind::DutProfile)) => {
                    count += 1;
                    if !expanded_section {
                        continue;
                    }
                    let data = snapshot.profile(number);
                    let open = expanded.contains(&entry.path);
                    let mut file =
                        FileFacts::of(lang, snapshot, number).row(number, entry, Some(open));
                    file.depth = 1;
                    file.icon = Some(Icon::Device);
                    if chosen.is_some_and(|path| {
                        path.strip_prefix(snapshot.root()).ok() == Some(entry.path.as_ref())
                    }) {
                        file.detail_style = TreeDetailStyle::Accent;
                        file.note = Some(lang.label("Selected", "선택됨").into());
                    }
                    let problem = match data {
                        Some(hbs_workspace::ProjectProfile::Unavailable(words)) => {
                            Some(lang.select(&words.english, &words.korean).clone().into())
                        }
                        None => Some(lang.label("Unknown", "알 수 없음").into()),
                        _ => None,
                    };
                    if let Some(reason) = problem {
                        file.icon = Some(Icon::Warning);
                        file.detail_style = TreeDetailStyle::Note;
                        file.note = joined(file.note.into_iter().chain([reason]).collect());
                    }
                    rows.push(file);
                    if open {
                        let mut detail = |ordinal, label: SharedString, note, icon| {
                            rows.push(ExplorerRow {
                                entry: Some(number),
                                test: None,
                                depth: 2,
                                label,
                                kind: ExplorerRowKind::ProfileDetail { ordinal },
                                detail_style: TreeDetailStyle::Note,
                                note,
                                icon,
                            })
                        };
                        match data {
                            Some(hbs_workspace::ProjectProfile::Ready { roles, simulation }) => {
                                detail(
                                    0,
                                    lang.label(
                                        "Roles · names the tests use for devices",
                                        "역할 · 테스트가 장치를 부르는 이름",
                                    )
                                    .into(),
                                    None,
                                    None,
                                );
                                for (i, (name, kind)) in roles.iter().enumerate() {
                                    detail(
                                        i + 1,
                                        name.clone().into(),
                                        Some(kind.clone().into()),
                                        Some(Icon::Role),
                                    );
                                }
                                detail(
                                    roles.len() + 1,
                                    lang.label(
                                        "Simulation model · how the simulated board answers",
                                        "시뮬레이션 모델 · 모의 보드가 응답하는 방식",
                                    )
                                    .into(),
                                    None,
                                    None,
                                );
                                detail(
                                    roles.len() + 2,
                                    simulation
                                        .as_ref()
                                        .map(|model| last_segment(Path::new(model)))
                                        .unwrap_or_else(|| {
                                            lang.label("No model declared", "선언된 모델 없음")
                                                .into()
                                        }),
                                    None,
                                    Some(Icon::Monitor),
                                );
                            }
                            Some(hbs_workspace::ProjectProfile::Unavailable(words)) => detail(
                                0,
                                lang.select(&words.english, &words.korean).clone().into(),
                                None,
                                Some(Icon::Warning),
                            ),
                            None => detail(
                                0,
                                lang.label("Unknown", "알 수 없음").into(),
                                None,
                                Some(Icon::Warning),
                            ),
                        }
                    }
                }
                (Section::Suites, Some(FileKind::Suite)) => {
                    count += 1;
                    if !expanded_section {
                        continue;
                    }
                    let mut row = suite_row(lang, snapshot, number, entry);
                    row.depth = 1;
                    rows.push(row);
                }
                (Section::Tests, _)
                    if expanded_section
                        && (entry.kind == EntryKind::Link
                            || (entry.kind == EntryKind::Folder && entry.issue.is_some())) =>
                {
                    let mut row = if entry.kind == EntryKind::Link {
                        link_row(lang, number, entry)
                    } else {
                        folder_row(lang, number, entry, false)
                    };
                    row.label = entry.path.to_string_lossy().replace('\\', "/").into();
                    row.depth = 1;
                    rows.push(row);
                }
                _ => {}
            }
        }
        rows[header].note = Some(count.to_string().into());
    }
    rows
}

/// A row that is not an entry, at depth 0 with the warning icon (49.3 item 1, 49.7).
pub(crate) fn issue_row(label: SharedString, note: Option<SharedString>) -> ExplorerRow {
    ExplorerRow {
        entry: None,
        test: None,
        depth: 0,
        label,
        kind: ExplorerRowKind::Issue,
        detail_style: TreeDetailStyle::Note,
        note,
        icon: Some(Icon::Warning),
    }
}

/// The last segment of `path` as Unicode text, U+FFFD where it is not; the whole path when it
/// has no last segment (a root such as `C:\`). An entry path is plain name segments
/// (`ProjectSnapshot::new` checks it), so an entry always has its last segment.
pub(crate) fn last_segment(path: &Path) -> SharedString {
    SharedString::from(
        path.file_name()
            .unwrap_or(path.as_os_str())
            .to_string_lossy(),
    )
}

/// The rows while no filter is set (49.3).
fn expanded_rows(
    lang: hbs_ui::UiLanguage,
    snapshot: &ProjectSnapshot,
    expanded: &ExpandedSet,
    rows: &mut Vec<ExplorerRow>,
) {
    // While the entries of a collapsed folder go by, the depth of that folder.
    let mut collapsed: Option<u16> = None;
    let layers = BenchLayers::of(snapshot);
    // The snapshot refuses more entries than a `u32` names, so the numbers do not run out.
    for (number, entry) in (0u32..).zip(snapshot.entries()) {
        if let Some(depth) = collapsed {
            if entry.depth > depth {
                continue;
            }
            collapsed = None;
        }
        match entry.kind {
            EntryKind::Folder => {
                let open = expanded.contains(&entry.path);
                rows.push(folder_row(lang, number, entry, open));
                if !open {
                    collapsed = Some(entry.depth);
                }
            }
            EntryKind::Link => rows.push(link_row(lang, number, entry)),
            // A bench's local layer (ADR 0057) is its bench's child `이 PC`; without its bench
            // it stands alone and warns.
            EntryKind::File if snapshot.kind(number) == Some(FileKind::BenchLocal) => {
                if layers.shared_of(entry).is_none() {
                    rows.push(lone_local_row(lang, number, entry));
                }
            }
            // A run suite file (ADR 0058): its file name, what the scan read of it.
            EntryKind::File if snapshot.kind(number) == Some(FileKind::Suite) => {
                let mut row = suite_row(lang, snapshot, number, entry);
                row.label = last_segment(&entry.path);
                rows.push(row);
            }
            EntryKind::File if snapshot.kind(number) == Some(FileKind::Bench) => {
                let file = FileFacts::of(lang, snapshot, number);
                match layers.local_of(entry) {
                    None => rows.push(file.row(number, entry, None)),
                    Some(local) => {
                        let open = expanded.contains(&entry.path);
                        rows.push(file.row(number, entry, Some(open)));
                        if open {
                            rows.push(local_row(lang, local, entry));
                        }
                    }
                }
            }
            EntryKind::File => {
                let file = FileFacts::of(lang, snapshot, number);
                if file.tests.is_empty() {
                    rows.push(file.row(number, entry, None));
                } else {
                    let open = expanded.contains(&entry.path);
                    rows.push(file.row(number, entry, Some(open)));
                    if open {
                        rows.extend(
                            (0u32..)
                                .zip(file.tests)
                                .map(|(index, test)| file.test_row(number, entry, index, test)),
                        );
                    }
                }
            }
        }
    }
}

/// The rows while a filter is set (49.5 item 3).
fn filtered_rows(
    lang: hbs_ui::UiLanguage,
    snapshot: &ProjectSnapshot,
    filter: &TagFilter,
    rows: &mut Vec<ExplorerRow>,
) {
    // The folders above the current entry, outermost first, each with whether its row is
    // already out: a folder's row goes out, expanded, before the first row that stays in it.
    let mut above: Vec<(u32, &ProjectEntry, bool)> = Vec::new();
    for (number, entry) in (0u32..).zip(snapshot.entries()) {
        while above
            .last()
            .is_some_and(|(_, folder, _)| folder.depth >= entry.depth)
        {
            above.pop();
        }
        match entry.kind {
            EntryKind::Folder if entry.issue.is_none() => above.push((number, entry, false)),
            // What is inside is not known, so the folder stays (49.13 reading 3), collapsed:
            // nothing of it is shown (49.14 reading 1).
            EntryKind::Folder => {
                open_above(lang, &mut above, rows);
                rows.push(folder_row(lang, number, entry, false));
            }
            EntryKind::Link => {
                open_above(lang, &mut above, rows);
                rows.push(link_row(lang, number, entry));
            }
            EntryKind::File => {
                let file = FileFacts::of(lang, snapshot, number);
                match file.index {
                    Some(FileIndex::Tests(tests)) => {
                        let kept: Vec<(u32, &TestEntry)> = (0u32..)
                            .zip(tests.iter())
                            .filter(|(_, test)| filter.keeps(test))
                            .collect();
                        if !kept.is_empty() {
                            open_above(lang, &mut above, rows);
                            rows.push(file.row(number, entry, Some(true)));
                            rows.extend(
                                kept.into_iter()
                                    .map(|(index, test)| file.test_row(number, entry, index, test)),
                            );
                        }
                    }
                    // Not listed yet or not readable: its tests are not known, so it stays as
                    // a leaf with its note (49.5 item 3).
                    Some(FileIndex::NotIndexed | FileIndex::Unreadable(_)) => {
                        open_above(lang, &mut above, rows);
                        rows.push(file.row(number, entry, None));
                    }
                    Some(FileIndex::NotATest) | None => {}
                }
            }
        }
    }
}

/// Puts out, expanded, the rows of the folders above that are not out yet.
fn open_above(
    lang: hbs_ui::UiLanguage,
    above: &mut [(u32, &ProjectEntry, bool)],
    rows: &mut Vec<ExplorerRow>,
) {
    for (number, folder, out) in above.iter_mut() {
        if !*out {
            rows.push(folder_row(lang, *number, folder, true));
            *out = true;
        }
    }
}

fn folder_row(
    lang: hbs_ui::UiLanguage,
    number: u32,
    entry: &ProjectEntry,
    expanded: bool,
) -> ExplorerRow {
    let icon = match (&entry.issue, expanded) {
        (Some(_), _) => Icon::Warning,
        (None, true) => Icon::FolderOpen,
        (None, false) => Icon::Folder,
    };
    ExplorerRow {
        entry: Some(number),
        test: None,
        depth: entry.depth,
        label: last_segment(&entry.path),
        kind: ExplorerRowKind::Folder { expanded },
        detail_style: TreeDetailStyle::Note,
        note: entry.issue.as_ref().map(|issue| issue_note(lang, issue)),
        icon: Some(icon),
    }
}

fn link_row(lang: hbs_ui::UiLanguage, number: u32, entry: &ProjectEntry) -> ExplorerRow {
    ExplorerRow {
        entry: Some(number),
        test: None,
        depth: entry.depth,
        label: last_segment(&entry.path),
        kind: ExplorerRowKind::Link,
        detail_style: TreeDetailStyle::Note,
        note: Some(SharedString::new_static(lang.label("Link", EXPLORER_LINK))),
        icon: Some(Icon::Link),
    }
}

/// The bench files and the local layers of a snapshot by their paths (ADR 0057;
/// `hbs_view_explorer.md` "P2-C"): the local layer `<name>.bench.local.toml` belongs to the bench
/// file `<name>.bench.toml` of its folder and to no other. Made once per build of the rows.
struct BenchLayers<'s> {
    files: HashMap<&'s Path, u32>,
}

impl<'s> BenchLayers<'s> {
    const SHARED: &'static str = ".bench.toml";
    const LOCAL: &'static str = ".bench.local.toml";

    fn of(snapshot: &'s ProjectSnapshot) -> BenchLayers<'s> {
        let files = (0u32..)
            .zip(snapshot.entries())
            .filter(|(number, entry)| {
                entry.kind == EntryKind::File
                    && matches!(
                        snapshot.kind(*number),
                        Some(FileKind::Bench | FileKind::BenchLocal)
                    )
            })
            .map(|(number, entry)| (entry.path.as_ref(), number))
            .collect();
        BenchLayers { files }
    }

    /// The entry of the file named `name` with `from` replaced by `to` beside `entry`.
    fn beside(&self, entry: &ProjectEntry, from: &str, to: &str) -> Option<u32> {
        let name = entry.path.file_name()?.to_str()?.strip_suffix(from)?;
        let other = entry.path.with_file_name(format!("{name}{to}"));
        self.files.get(other.as_path()).copied()
    }

    /// The local layer beside the bench file `entry`, when the snapshot lists it.
    fn local_of(&self, entry: &ProjectEntry) -> Option<u32> {
        self.beside(entry, Self::SHARED, Self::LOCAL)
    }

    /// The bench file the local layer `entry` belongs to, when the snapshot lists it.
    fn shared_of(&self, entry: &ProjectEntry) -> Option<u32> {
        self.beside(entry, Self::LOCAL, Self::SHARED)
    }
}

/// The row of a bench's local layer under its bench file's row: `이 PC` / `This PC`, the bench
/// file's icon (ADR 0057). Activating it opens the local layer's file.
fn local_row(lang: hbs_ui::UiLanguage, local: u32, bench: &ProjectEntry) -> ExplorerRow {
    ExplorerRow {
        entry: Some(local),
        test: None,
        depth: bench.depth.saturating_add(1),
        label: SharedString::new_static(lang.label("This PC", "이 PC")),
        kind: ExplorerRowKind::File { expanded: None },
        detail_style: TreeDetailStyle::Note,
        note: None,
        icon: Some(Icon::File),
    }
}

/// The row of a local layer whose folder has no bench file of its name: its file name, a
/// warning and `공용 층 없음` / `No shared layer` (ADR 0057).
fn lone_local_row(lang: hbs_ui::UiLanguage, number: u32, entry: &ProjectEntry) -> ExplorerRow {
    ExplorerRow {
        entry: Some(number),
        test: None,
        depth: entry.depth,
        label: last_segment(&entry.path),
        kind: ExplorerRowKind::File { expanded: None },
        detail_style: TreeDetailStyle::Note,
        note: Some(SharedString::new_static(
            lang.label("No shared layer", "공용 층 없음"),
        )),
        icon: Some(Icon::Warning),
    }
}

/// The row of a run suite file (ADR 0058, `hbs_view_explorer.md` "P2-C"): the suite's name and
/// how many entries it has (`nightly`, `항목 2`), the list icon; a suite the scan could not read is
/// its file name with why, and warns, as an unreadable test file does. Activating it opens the file.
fn suite_row(
    lang: hbs_ui::UiLanguage,
    snapshot: &ProjectSnapshot,
    number: u32,
    entry: &ProjectEntry,
) -> ExplorerRow {
    let (label, note, icon) = match snapshot.suite(number) {
        Some(hbs_workspace::ProjectSuite::Ready(facts)) => {
            let n = facts.entries.len();
            let noun = hbs_ui::english_noun(n, "entry", "entries");
            (
                SharedString::from(facts.name.to_string()),
                SharedString::from(hbs_ui::ui_format!(lang, "{n} {noun}", "항목 {n}")),
                Icon::Outline,
            )
        }
        Some(hbs_workspace::ProjectSuite::Unavailable(words)) => (
            last_segment(&entry.path),
            SharedString::from(lang.select(&words.english, &words.korean).clone()),
            Icon::Warning,
        ),
        None => (
            last_segment(&entry.path),
            SharedString::new_static(lang.label("Searching", EXPLORER_SCANNING)),
            Icon::Outline,
        ),
    };
    ExplorerRow {
        entry: Some(number),
        test: None,
        depth: entry.depth,
        label,
        kind: ExplorerRowKind::File { expanded: None },
        detail_style: TreeDetailStyle::Note,
        note: Some(note),
        icon: Some(icon),
    }
}

/// What a file row and its test rows need from the snapshot.
struct FileFacts<'a> {
    lang: hbs_ui::UiLanguage,
    /// The test index of a file of kind `FileKind::Test`; `None` for any other file.
    index: Option<&'a FileIndex>,
    /// The tests of the index; empty unless it is `Tests`.
    tests: &'a [TestEntry],
    /// Whether it is a test file with unsaved edits.
    unsaved: bool,
}

impl<'a> FileFacts<'a> {
    fn of(lang: hbs_ui::UiLanguage, snapshot: &'a ProjectSnapshot, number: u32) -> FileFacts<'a> {
        if snapshot.kind(number) != Some(FileKind::Test) {
            return FileFacts {
                lang,
                index: None,
                tests: &[],
                unsaved: false,
            };
        }
        let index = snapshot.index(number);
        let tests = match index {
            Some(FileIndex::Tests(tests)) => &tests[..],
            _ => &[],
        };
        FileFacts {
            lang,
            index,
            tests,
            unsaved: snapshot.unsaved().binary_search(&number).is_ok(),
        }
    }

    /// The file's row. Only a test file has notes (S2-CG plan 7.2 item 2): unsaved, then not
    /// indexed yet or the reason it could not be read.
    fn row(&self, number: u32, entry: &ProjectEntry, expanded: Option<bool>) -> ExplorerRow {
        let lang = self.lang;
        let mut notes = Vec::with_capacity(2);
        if self.unsaved {
            notes.push(SharedString::new_static(
                lang.label("Unsaved", EXPLORER_UNSAVED),
            ));
        }
        let mut icon = Icon::File;
        match self.index {
            Some(FileIndex::NotIndexed) => notes.push(SharedString::new_static(
                lang.label("Searching", EXPLORER_SCANNING),
            )),
            Some(FileIndex::Unreadable(error)) => {
                notes.push(open_error_note(lang, error));
                icon = Icon::Warning;
            }
            Some(FileIndex::NotATest | FileIndex::Tests(_)) | None => {}
        }
        ExplorerRow {
            entry: Some(number),
            test: None,
            depth: entry.depth,
            label: last_segment(&entry.path),
            kind: ExplorerRowKind::File { expanded },
            detail_style: TreeDetailStyle::Note,
            note: joined(notes),
            icon: Some(icon),
        }
    }

    /// The row of the test at `index` of the file's index: its title as written; its tags, or
    /// that they are not known; then that the list is of the saved bytes when the file has
    /// unsaved edits (OD-30).
    fn test_row(
        &self,
        number: u32,
        entry: &ProjectEntry,
        index: u32,
        test: &TestEntry,
    ) -> ExplorerRow {
        let lang = self.lang;
        let mut notes = Vec::with_capacity(2);
        match &test.tags {
            Tags::Known(names) if !names.is_empty() => {
                let names: Vec<&str> = names.iter().map(|name| &**name).collect();
                notes.push(SharedString::from(names.join(" ")));
            }
            Tags::Known(_) => {}
            Tags::Unknown => notes.push(SharedString::new_static(
                lang.label("Could not read tags", EXPLORER_TAGS_UNKNOWN),
            )),
        }
        if self.unsaved {
            notes.push(SharedString::new_static(saved_contents(lang)));
        }
        ExplorerRow {
            entry: Some(number),
            test: Some(index),
            // An entry is at most as deep as a path has segments, far below `u16::MAX`.
            depth: entry.depth.saturating_add(1),
            label: SharedString::from(&test.title),
            kind: ExplorerRowKind::Test,
            detail_style: TreeDetailStyle::Note,
            note: joined(notes),
            icon: Some(Icon::Test),
        }
    }
}

fn saved_contents(lang: hbs_ui::UiLanguage) -> &'static str {
    lang.label("Based on saved contents", EXPLORER_SAVED_BYTES)
}

/// The notes of a row joined by `EXPLORER_NOTE_SEPARATOR`; `None` without a note.
fn joined(notes: Vec<SharedString>) -> Option<SharedString> {
    match notes.as_slice() {
        [] => None,
        [one] => Some(one.clone()),
        _ => {
            let notes: Vec<&str> = notes.iter().map(SharedString::as_str).collect();
            Some(SharedString::from(notes.join(EXPLORER_NOTE_SEPARATOR)))
        }
    }
}
