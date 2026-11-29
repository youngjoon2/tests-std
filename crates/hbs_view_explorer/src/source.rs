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
use hbs_ui::tree::{TreeRow, TreeSource};

use crate::rows::{ExplorerRow, ExplorerRowKind};

/// The visible rows of one build with their ids and tables. A value: it answers the same for
/// as long as it lives. Cloning it is one `Arc` (the view keeps a clone to release the batch
/// off the foreground when a newer source replaces it, `hbs_ui.md` 46.18).
#[derive(Clone, Debug)]
pub struct ExplorerSource {
    inner: Arc<Inner>,
    language: hbs_ui::UiLanguage,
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
        use hbs_ui::tree::{TreeDetailStyle, TreeRowStyle};
        let Some(row) = self.inner.rows.get(index) else {
            return TreeRowStyle::default();
        };
        let section = matches!(row.kind, ExplorerRowKind::Section { .. });
        let selected = row.icon == Some(hbs_ui::icons::Icon::Device)
            && row.note.as_deref() == Some(self.language.label("Selected", "고름"));
        TreeRowStyle {
            section,
            detail: if section
                || matches!(row.kind, ExplorerRowKind::File { .. })
                    && row
                        .note
                        .as_ref()
                        .is_some_and(|n| n.parse::<usize>().is_ok())
            {
                TreeDetailStyle::Count
            } else if selected {
                TreeDetailStyle::Accent
            } else {
                TreeDetailStyle::Note
            },
        }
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

    fn parent(&self, index: usize) -> Option<usize> {
        self.inner.parents.get(index).copied().flatten()
    }
}
