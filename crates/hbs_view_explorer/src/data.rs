//! Background-only preparation. No filesystem access and no mutable documents.
use gpui::SharedString;
use hbs_doc::{Document, LineKind, RowId};
use hbs_project::{
    DirectoryListing, EntryKind, revision::RevisionStamp, selection::SelectionTarget,
};
use hbs_ui::icons::Icon;
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    sync::Arc,
};

// ST-3: 4096 retained lines bound result memory independently of document length.
// A 120-scalar excerpt, including at most 24 preceding scalars, gives context
// without copying long CSV lines or splitting Korean/BMP-outside characters.
pub(crate) const SEARCH_LIMIT: usize = 4096;
pub(crate) const EXCERPT_LIMIT: usize = 120;
const CONTEXT_BEFORE: usize = 24;

#[derive(Clone)]
pub(crate) enum DirectoryState {
    Loading,
    Ready(Arc<DirectoryListing>),
    Failed(SharedString),
}
pub(crate) struct TreeRow {
    pub path: PathBuf,
    pub kind: Option<EntryKind>,
    pub depth: usize,
    pub label: SharedString,
    pub icon: Icon,
}

pub(crate) fn flatten_tree(
    directories: &HashMap<PathBuf, DirectoryState>,
    expanded: &HashSet<PathBuf>,
) -> Vec<TreeRow> {
    enum Work {
        Folder(PathBuf, usize),
        Row(TreeRow),
    }
    let mut work = vec![Work::Folder(PathBuf::new(), 0)];
    let mut rows = Vec::new();
    while let Some(item) = work.pop() {
        let Work::Folder(path, depth) = item else {
            if let Work::Row(row) = item {
                rows.push(row);
            }
            continue;
        };
        let message = match directories.get(&path) {
            None | Some(DirectoryState::Loading) => Some((Icon::Info, "읽는 중".into())),
            Some(DirectoryState::Failed(reason)) => Some((Icon::Error, reason.clone())),
            Some(DirectoryState::Ready(listing)) => {
                if listing.truncated {
                    work.push(Work::Row(TreeRow {
                        path: path.clone(),
                        kind: None,
                        depth,
                        icon: Icon::Warning,
                        label: "목록 한도 · 앞 4,096개까지만 표시".into(),
                    }));
                }
                for entry in listing.entries.iter().rev() {
                    let child = path.join(&entry.name);
                    let open = entry.kind == EntryKind::Directory && expanded.contains(&child);
                    if open {
                        work.push(Work::Folder(child.clone(), depth + 1));
                    }
                    let (icon, kind) = match entry.kind {
                        EntryKind::File => (Icon::File, ""),
                        EntryKind::Directory if open => (Icon::FolderOpen, " · 펼침"),
                        EntryKind::Directory => (Icon::Folder, " · 접힘"),
                        EntryKind::SymbolicLink => (Icon::Link, " · symbolic link · 따라가지 않음"),
                        EntryKind::Junction => (Icon::Link, " · junction · 따라가지 않음"),
                        EntryKind::ReparsePoint(_) => (Icon::Link, " · reparse · 따라가지 않음"),
                        EntryKind::Other => (Icon::Warning, " · 그 밖의 종류 · 열 수 없음"),
                    };
                    let mut label = format!("{}{kind}", entry.name.to_string_lossy());
                    if entry.name.to_str().is_none() {
                        label.push_str(" · 이름 표시 손실");
                    }
                    if entry.facts.hidden() {
                        label.push_str(" · 숨김");
                    }
                    if entry.facts.system() {
                        label.push_str(" · 시스템");
                    }
                    work.push(Work::Row(TreeRow {
                        path: child,
                        kind: Some(entry.kind),
                        depth,
                        label: label.into(),
                        icon,
                    }));
                }
                listing
                    .entries
                    .is_empty()
                    .then(|| (Icon::Info, "빈 폴더".into()))
            }
        };
        if let Some((icon, label)) = message {
            rows.push(TreeRow {
                path,
                kind: None,
                depth,
                label,
                icon,
            });
        }
    }
    rows
}

pub(crate) fn path_name(path: &Path) -> SharedString {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
        .into()
}

pub(crate) struct TcRow {
    pub target: SelectionTarget,
    pub label: SharedString,
    pub depth: usize,
}
pub(crate) struct TcIndex {
    pub stamp: RevisionStamp,
    pub rows: Vec<TcRow>,
    pub unindexed: usize,
}
pub(crate) fn prepare_tc(stamp: RevisionStamp, document: &Document) -> TcIndex {
    let mut rows = Vec::new();
    let mut indexed = 0;
    for tc in document.test_cases() {
        rows.push(TcRow {
            target: SelectionTarget::TestCase(tc.number),
            label: format!("TC {} · 슬롯 {}개", tc.number, tc.slots.len()).into(),
            depth: 0,
        });
        for slot in &tc.slots {
            indexed += slot.rows.len();
            rows.push(TcRow {
                target: SelectionTarget::Slot(hbs_doc::SlotKey {
                    tc: tc.number,
                    sequence: slot.sequence,
                }),
                label: format!("Sequence {} · 행 {}개", slot.sequence, slot.rows.len()).into(),
                depth: 1,
            });
        }
    }
    TcIndex {
        stamp,
        rows,
        unindexed: document.rows().len() - indexed,
    }
}

pub(crate) struct SearchRow {
    pub line: usize,
    pub row: Option<RowId>,
    pub kind: &'static str,
    pub matches: usize,
    pub first_scalar: usize,
    pub excerpt: SharedString,
    pub highlights: Vec<std::ops::Range<usize>>,
    pub truncated_before: bool,
    pub truncated_after: bool,
}
pub(crate) struct SearchResult {
    pub stamp: RevisionStamp,
    pub query: String,
    pub rows: Vec<SearchRow>,
    pub truncated: bool,
}
pub(crate) fn search(stamp: RevisionStamp, document: &Document, query: String) -> SearchResult {
    let mut result = SearchResult {
        stamp,
        query,
        rows: Vec::new(),
        truncated: false,
    };
    if result.query.is_empty() {
        return result;
    }
    for line in document.lines() {
        let Some(text) = document.text(line.content) else {
            continue;
        };
        let mut matches = text.match_indices(&result.query);
        let Some((first, _)) = matches.next() else {
            continue;
        };
        if result.rows.len() == SEARCH_LIMIT {
            result.truncated = true;
            break;
        }
        let count = 1 + matches.count();
        let first_scalar = text[..first].chars().count();
        let start = first_scalar.saturating_sub(CONTEXT_BEFORE);
        let mut scalars = text.chars().skip(start);
        let excerpt: String = scalars.by_ref().take(EXCERPT_LIMIT).collect();
        let after = scalars.next().is_some();
        // Highlight ranges are UTF-8 only at the GPUI rendering boundary. Search
        // coordinates are Unicode scalars; clipping also preserves scalar edges.
        let excerpt_start = text
            .char_indices()
            .nth(start)
            .map(|(i, _)| i)
            .unwrap_or(text.len());
        let excerpt_end = excerpt_start + excerpt.len();
        let highlights = text
            .match_indices(&result.query)
            .take_while(|(byte, _)| *byte < excerpt_end)
            .filter(|(byte, _)| *byte >= excerpt_start)
            .map(|(byte, value)| {
                (byte - excerpt_start)..((byte + value.len()).min(excerpt_end) - excerpt_start)
            })
            .collect();
        let (kind, row) = match line.kind {
            LineKind::Data(row) => ("행", Some(row)),
            LineKind::Unresolved { row, .. } => ("미확정 행", Some(row)),
            LineKind::Blank => ("빈 줄", None),
            LineKind::Comment => ("주석", None),
            LineKind::Header => ("헤더", None),
        };
        result.rows.push(SearchRow {
            line: line.number,
            row,
            kind,
            matches: count,
            first_scalar,
            excerpt: excerpt.into(),
            highlights,
            truncated_before: start > 0,
            truncated_after: after,
        });
    }
    result
}
