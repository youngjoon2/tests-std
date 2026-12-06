//! The kit tree's row source over one finished batch of explorer rows (`hbs_view_explorer.md`
//! 49.6; S2-CG decisions 8 and 10, `hbs_ui.md` 46.18).
//!
//! The rows, their tree ids and the two tables the kit asks (the row of an id, the parent of a
//! row) are made once, in [`ExplorerSource::new`], which the view calls on the background
//! executor. Every answer of the source is then a lookup: the tree asks on the foreground for
//! the rows it paints only.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::Arc;

use gpui::SharedString;
use hbs_ui::tree::{TreeRow, TreeRowStatus, TreeSource};
use hbs_workspace::{FileIndex, FileKind, ProjectSnapshot};

use crate::marks::TestMarks;
use crate::rows::{ExplorerRow, ExplorerRowKind};

/// The visible rows of one build with their ids and tables. A value: it answers the same for
/// as long as it lives. Cloning it is one `Arc` (the view keeps a clone to release the batch
/// off the foreground when a newer source replaces it, `hbs_ui.md` 46.18).
#[derive(Clone, Debug)]
pub struct ExplorerSource {
    inner: Arc<Inner>,
    language: hbs_ui::UiLanguage,
    /// The last verdict of each row and whether it carries the row buttons (package UXR-TEST),
    /// made with the rows; empty when no marks were given.
    extras: Arc<Extras>,
}

/// What a build made for the rows besides their words (package UXR-TEST): the status of each
/// test row and whether a row is a test or test file row, the rows of the actions.
#[derive(Debug, Default)]
struct Extras {
    statuses: Vec<Option<TreeRowStatus>>,
    actions: Vec<bool>,
}

#[derive(Debug)]
struct Inner {
    has_sections: bool,
    generation: Option<u64>,
    rows: Arc<[ExplorerRow]>,
    ids: Vec<SharedString>,
    positions: HashMap<SharedString, usize>,
    parents: Vec<Option<usize>>,
}

/// The tree id of the row at `index`: made from the snapshot generation, the entry index and
/// the test index, never from a path text, so two entries never share an id. A row without an
/// entry (`Issue`) takes its index. The spelling is not part of the contract (49.6).
fn row_id(generation: Option<u64>, index: usize, row: &ExplorerRow) -> SharedString {
    let generation = match generation {
        Some(generation) => generation.to_string(),
        None => "-".to_owned(),
    };
    if let ExplorerRowKind::ProfileDetail { ordinal } = row.kind {
        return format!("{generation}.{:?}.profile.{ordinal}", row.entry).into();
    }
    if let ExplorerRowKind::Group { ordinal } = row.kind {
        return format!("{generation}.{:?}.group.{ordinal}", row.entry).into();
    }
    if let ExplorerRowKind::Section { section, .. } = row.kind {
        return format!("section.{section:?}").into();
    }
    match (row.entry, row.test) {
        (Some(entry), Some(test)) => format!("{generation}.{entry}.{test}"),
        (Some(entry), None) => format!("{generation}.{entry}"),
        (None, _) => format!("{generation}.!{index}"),
    }
    .into()
}

impl ExplorerSource {
    /// The source of `rows`, built from the snapshot whose generation is `generation` (`None`
    /// for rows of no snapshot: the root of a failed scan). Makes the ids, the id table and the
    /// parent table: one pass over the rows.
    ///
    /// The parent of a row is the last earlier row of each smaller depth that no shallower row
    /// closed: for rows whose depth grows by at most one, the nearest earlier row one level
    /// less deep, as the kit asks. When two rows have the same id, the id names the first; the
    /// kit then shows the second as a faulty row (`DuplicateId`), never hides it.
    pub fn new(generation: Option<u64>, rows: Arc<[ExplorerRow]>) -> ExplorerSource {
        let mut ids = Vec::with_capacity(rows.len());
        let mut positions = HashMap::with_capacity(rows.len());
        let mut parents = Vec::with_capacity(rows.len());
        // The last row seen at each depth above the current row.
        let mut open: Vec<usize> = Vec::new();
        for (index, row) in rows.iter().enumerate() {
            let id = row_id(generation, index, row);
            if let Entry::Vacant(slot) = positions.entry(id.clone()) {
                slot.insert(index);
            }
            ids.push(id);
            // After a depth jump (rows a correct build never makes) this is still the nearest
            // shallower row; the kit shows the jumping row as faulty (`DepthJump`).
            open.truncate(usize::from(row.depth));
            parents.push(open.last().copied());
            open.push(index);
        }
        ExplorerSource {
            language: Default::default(),
            extras: Arc::default(),
            inner: Arc::new(Inner {
                has_sections: rows
                    .iter()
                    .any(|row| matches!(row.kind, ExplorerRowKind::Section { .. })),
                generation,
                rows,
                ids,
                positions,
                parents,
            }),
        }
    }

    pub(crate) fn with_language(mut self, language: hbs_ui::UiLanguage) -> Self {
        self.language = language;
        self
    }

    /// Places the last verdicts `marks` on the test rows and marks the test and test file rows
    /// as the rows of the actions (package UXR-TEST), reading their files and tests in
    /// `snapshot`, the snapshot the rows were built from. Runs with the build, on the
    /// background executor; after it every answer is a lookup. Without marks, no row shows a
    /// verdict.
    pub(crate) fn with_marks(
        mut self,
        marks: Option<&TestMarks>,
        snapshot: &ProjectSnapshot,
    ) -> Self {
        let rows = &self.inner.rows;
        let mut extras = Extras {
            statuses: Vec::with_capacity(rows.len()),
            actions: Vec::with_capacity(rows.len()),
        };
        for row in rows.iter() {
            let entry = row
                .entry
                .and_then(|entry| Some((entry, snapshot.entries().get(entry as usize)?)));
            let (status, actions) = match (row.kind, entry) {
                (ExplorerRowKind::Test, Some((entry, item))) => {
                    let title = match snapshot.index(entry) {
                        Some(FileIndex::Tests(tests)) => row
                            .test
                            .and_then(|test| tests.get(test as usize))
                            .map(|test| test.title.clone()),
                        _ => None,
                    };
                    let status = marks.zip(title).map(|(marks, title)| {
                        let mark = marks.mark(&item.path, &title);
                        let (text, tooltip) = mark.in_language(self.language);
                        TreeRowStatus {
                            icon: mark.icon,
                            token: mark.token,
                            text,
                            tooltip: Some(tooltip),
                        }
                    });
                    (status, true)
                }
                (ExplorerRowKind::File { .. }, Some((entry, _))) => {
                    (None, snapshot.kind(entry) == Some(FileKind::Test))
                }
                _ => (None, false),
            };
            extras.statuses.push(status);
            extras.actions.push(actions);
        }
        self.extras = Arc::new(extras);
        self
    }

    /// Whether the row at `index` is a test or test file row, the rows of the actions.
    pub fn is_action_row(&self, index: usize) -> bool {
        self.extras.actions.get(index).copied().unwrap_or(false)
    }

    /// The generation the rows were built from.
    pub fn generation(&self) -> Option<u64> {
        self.inner.generation
    }

    /// The rows, in order.
    pub fn rows(&self) -> &Arc<[ExplorerRow]> {
        &self.inner.rows
    }

    /// The explorer row whose tree id is `id`: how the view maps a tree event, which carries
    /// an id, back to its entry and test.
    pub fn explorer_row(&self, id: &str) -> Option<&ExplorerRow> {
        self.position(id)
            .and_then(|index| self.inner.rows.get(index))
    }
}

impl TreeSource for ExplorerSource {
    fn len(&self) -> usize {
        self.inner.rows.len()
    }

    fn row(&self, index: usize) -> Option<TreeRow> {
        let row = self.inner.rows.get(index)?;
        let expanded = match row.kind {
            ExplorerRowKind::Folder { expanded } => Some(expanded),
            ExplorerRowKind::File { expanded } => expanded,
            ExplorerRowKind::Section { expanded, .. } => Some(expanded),
            ExplorerRowKind::ProfileDetail { .. }
            | ExplorerRowKind::Group { .. }
            | ExplorerRowKind::Link
            | ExplorerRowKind::Test
            | ExplorerRowKind::Issue => None,
        };
        Some(TreeRow {
            id: self.inner.ids.get(index)?.clone(),
            depth: row.depth,
            label: row.label.clone(),
            detail: row.note.clone(),
            icon: row.icon,
            expanded,
        })
    }

    fn visual_depth(&self, _: usize, depth: u16) -> u16 {
        if self.inner.has_sections {
            depth.saturating_sub(1)
        } else {
            depth.saturating_add(1)
        }
    }

    fn row_label_style(&self, index: usize) -> hbs_ui::tree::TreeLabelStyle {
        if self.inner.rows.get(index).is_some_and(|row| {
            matches!(row.kind, ExplorerRowKind::ProfileDetail { .. }) && row.icon.is_none()
        }) {
            hbs_ui::tree::TreeLabelStyle::Description
        } else {
            hbs_ui::tree::TreeLabelStyle::Default
        }
    }
    fn row_style(&self, index: usize) -> hbs_ui::tree::TreeRowStyle {
        self.inner
            .rows
            .get(index)
            .map_or_else(Default::default, |row| hbs_ui::tree::TreeRowStyle {
                section: matches!(row.kind, ExplorerRowKind::Section { .. }),
                detail: row.detail_style,
            })
    }
    fn row_tooltip(&self, index: usize) -> Option<SharedString> {
        match self.inner.rows.get(index)?.kind {
            ExplorerRowKind::Section { section, .. } => Some(section.hint(self.language).into()),
            _ => None,
        }
    }
    fn row_icon_color(&self, index: usize) -> Option<hbs_ui::theme::Token> {
        use hbs_ui::{icons::Icon, theme::Token};
        match self.inner.rows.get(index)?.icon? {
            Icon::Test => Some(Token::SyntaxString),
            Icon::Group => Some(Token::SyntaxKeyword),
            Icon::Device => Some(Token::SyntaxNumber),
            Icon::Role => Some(Token::TextAccent),
            Icon::Warning => Some(Token::Warning),
            _ => None,
        }
    }
    fn position(&self, id: &str) -> Option<usize> {
        self.inner.positions.get(id).copied()
    }
    fn row_status(&self, index: usize) -> Option<TreeRowStatus> {
        self.extras.statuses.get(index).cloned().flatten()
    }
    fn row_buttons(&self, index: usize) -> bool {
        self.is_action_row(index)
    }

    fn parent(&self, index: usize) -> Option<usize> {
        self.inner.parents.get(index).copied().flatten()
    }
}
