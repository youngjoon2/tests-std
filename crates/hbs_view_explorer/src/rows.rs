//! The rows the explorer's tree shows (`hbs_view_explorer.md` 49.3 to 49.5; S2-CG plan 7.2
//! items 2 and 4).
//!
//! [`ExpandedSet`] and [`TagFilter`] are real values. [`visible_rows`] is the stage stub until
//! package S2-G5: the rows of test files, their tests, the filter and the notes of unsaved
//! files need the test index and the unsaved set of `hbs_workspace` row a2 (S2-CGb2), which
//! this row cannot name yet (49.9).

use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

use gpui::SharedString;
use hbs_ui::icons::Icon;
use hbs_workspace::ProjectSnapshot;

use crate::view::ExplorerError;

/// What a row of the explorer stands for (49.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExplorerRowKind {
    /// A folder entry. Every folder can be expanded, also an empty one and one with an issue.
    Folder { expanded: bool },
    /// A file entry. `expanded` is `Some` for a test file whose saved bytes list at least one
    /// test (it can be expanded to them), `None` for a leaf.
    File { expanded: Option<bool> },
    /// A link entry: listed, never followed (`hbs_workspace.md` 27.4).
    Link,
    /// A test inside its file's row.
    Test,
    /// A row that is not an entry: the first row of a truncated snapshot, or the root of a
    /// failed scan.
    Issue,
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
    /// The icon the tree draws before the label (49.4).
    pub icon: Option<Icon>,
}

/// The folders and test files that are expanded while no tag filter is set, by their path
/// relative to the root (`ProjectEntry::path`). A key is a path, not an entry index, so an
/// expanded folder stays expanded across a rescan. Not persisted (`ux.md` 2.1.3).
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
}

/// The rows of `snapshot` under `expanded` and `filter`, in the tree's order (49.3 to 49.5).
/// Pure; the view calls it on the background executor, never in `render`.
///
/// Stage stub until package S2-G5: one `Issue` row whose label is the text of
/// `ExplorerError::NotInThisStage`.
pub fn visible_rows(
    _snapshot: &ProjectSnapshot,
    _expanded: &ExpandedSet,
    _filter: &TagFilter,
) -> Vec<ExplorerRow> {
    vec![ExplorerRow {
        entry: None,
        test: None,
        depth: 0,
        label: ExplorerError::NotInThisStage.to_string().into(),
        kind: ExplorerRowKind::Issue,
        note: None,
        icon: Some(Icon::Warning),
    }]
}
