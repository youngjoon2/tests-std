//! Valid and invalid rows, columns, modal contents and tab items, and the fixed strings of
//! the tab strip and the picker (S1-CG plan 4.1). The tree's rows reach the tree through
//! [`RowSource`], a row source over hand-written rows (package S2-CGa2).
//!
//! Written by hand from S1-CG plan 3.2 to 3.5 and `hbs_ui.md` 46.18. Every invalid set
//! breaks one rule, so its expected error does not depend on the order in which a part checks
//! its rules (the one exception is named at `modal_specs_invalid`); every invalid tree source
//! breaks one rule at one row. All names are invented.

use crate::{
    icons::Icon,
    modal::ModalError,
    table::{ColumnWidth, TableColumn, TableError},
    tabs::TabItem,
    tree::{TreeError, TreeRow, TreeSource},
};
use gpui::SharedString;
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
};

fn row(
    id: &'static str,
    depth: u16,
    label: &'static str,
    icon: Option<Icon>,
    expanded: Option<bool>,
) -> TreeRow {
    TreeRow {
        id: id.into(),
        depth,
        label: label.into(),
        detail: None,
        icon,
        expanded,
    }
}

fn folder(id: &'static str, depth: u16, label: &'static str, expanded: bool) -> TreeRow {
    let icon = if expanded {
        Icon::FolderOpen
    } else {
        Icon::Folder
    };
    row(id, depth, label, Some(icon), Some(expanded))
}

fn file(id: &'static str, depth: u16, label: &'static str) -> TreeRow {
    row(id, depth, label, Some(Icon::File), None)
}

/// The visible rows of an invented folder tree: expanded and collapsed folders, leaves, a
/// detail line, depths 0 to 2, a step back of two levels.
pub fn tree_rows_valid() -> Vec<TreeRow> {
    vec![
        folder("bench", 0, "벤치 시험", true),
        folder("bench/link", 1, "통신", false),
        file("bench/readme", 1, "읽어 보기.md"),
        folder("bench/power", 1, "전원", true),
        TreeRow {
            detail: Some("견본 12줄".into()),
            ..file("bench/power/voltage", 2, "전압 확인.hbt")
        },
        file("bench/power/limit", 2, "전류 한계.hbt"),
        folder("profiles", 0, "프로필", false),
        file("notes", 0, "메모.txt"),
    ]
}

/// A [`TreeSource`] over rows written by hand (`hbs_ui.md` 46.18, package S2-CGa2).
///
/// `position` answers the first row that has the id and `parent` the nearest earlier row
/// whose depth is one less, each from a table made once in `new`, so no answer scans. Two
/// changes model a source that breaks its duties: [`RowSource::with_len`] claims rows it
/// does not give, [`RowSource::with_parent`] answers one row's parent otherwise. The source
/// records what it is asked, so a test sees which rows and how many the tree asked for.
#[derive(Debug)]
pub struct RowSource {
    rows: Vec<TreeRow>,
    len: usize,
    positions: HashMap<SharedString, usize>,
    parents: Vec<Option<usize>>,
    rows_asked: RefCell<Vec<usize>>,
    positions_asked: Cell<usize>,
    parents_asked: Cell<usize>,
}

impl RowSource {
    pub fn new(rows: Vec<TreeRow>) -> RowSource {
        let mut positions = HashMap::with_capacity(rows.len());
        let mut parents = Vec::with_capacity(rows.len());
        // The latest row of each depth so far.
        let mut latest: HashMap<u16, usize> = HashMap::new();
        for (index, row) in rows.iter().enumerate() {
            positions.entry(row.id.clone()).or_insert(index);
            let parent = row
                .depth
                .checked_sub(1)
                .and_then(|up| latest.get(&up).copied());
            parents.push(parent);
            latest.insert(row.depth, index);
        }
        RowSource {
            len: rows.len(),
            rows,
            positions,
            parents,
            rows_asked: RefCell::new(Vec::new()),
            positions_asked: Cell::new(0),
            parents_asked: Cell::new(0),
        }
    }

    /// Claims `len` rows. Panics when that is fewer than the rows given: the rows past the
    /// given ones are the missing ones.
    pub fn with_len(mut self, len: usize) -> RowSource {
        if len < self.rows.len() {
            panic!("{len} rows claimed, {} given", self.rows.len());
        }
        self.len = len;
        self
    }

    /// Answers `parent(index)` with `parent`. Panics when `index` is not a given row.
    pub fn with_parent(mut self, index: usize, parent: Option<usize>) -> RowSource {
        match self.parents.get_mut(index) {
            Some(answer) => *answer = parent,
            None => panic!("row {index} is not given"),
        }
        self
    }

    pub fn rows(&self) -> &[TreeRow] {
        &self.rows
    }

    /// The calls of `row` since the last [`RowSource::forget_asked`].
    pub fn rows_asked(&self) -> usize {
        self.rows_asked.borrow().len()
    }

    /// The indices `row` was called with since the last [`RowSource::forget_asked`], in
    /// order.
    pub fn asked_rows(&self) -> Vec<usize> {
        self.rows_asked.borrow().clone()
    }

    /// The calls of `position` since the last [`RowSource::forget_asked`].
    pub fn positions_asked(&self) -> usize {
        self.positions_asked.get()
    }

    /// The calls of `parent` since the last [`RowSource::forget_asked`].
    pub fn parents_asked(&self) -> usize {
        self.parents_asked.get()
    }

    pub fn forget_asked(&self) {
        self.rows_asked.borrow_mut().clear();
        self.positions_asked.set(0);
        self.parents_asked.set(0);
    }
}

impl TreeSource for RowSource {
    fn len(&self) -> usize {
        self.len
    }

    fn row(&self, index: usize) -> Option<TreeRow> {
        self.rows_asked.borrow_mut().push(index);
        self.rows.get(index).cloned()
    }

    fn position(&self, id: &str) -> Option<usize> {
        self.positions_asked.set(self.positions_asked.get() + 1);
        self.positions.get(id).copied()
    }

    fn parent(&self, index: usize) -> Option<usize> {
        self.parents_asked.set(self.parents_asked.get() + 1);
        self.parents.get(index).copied().flatten()
    }
}

/// A source with one faulty row: the row the tree shows with `error`. Every other row of the
/// source passes its checks.
#[derive(Debug)]
pub struct InvalidTreeSource {
    pub name: &'static str,
    pub source: RowSource,
    pub row: usize,
    pub error: TreeError,
}

pub fn tree_sources_invalid() -> Vec<InvalidTreeSource> {
    vec![
        InvalidTreeSource {
            name: "first row deeper than 0",
            source: RowSource::new(vec![file("a", 1, "가")]),
            row: 0,
            error: TreeError::DepthJump { index: 0 },
        },
        InvalidTreeSource {
            name: "two levels deeper than the row before",
            source: RowSource::new(vec![folder("a", 0, "가", true), file("b", 2, "나")]),
            row: 1,
            error: TreeError::DepthJump { index: 1 },
        },
        InvalidTreeSource {
            name: "an id of an earlier row",
            source: RowSource::new(vec![
                folder("a", 0, "가", true),
                file("b", 1, "나"),
                file("a", 1, "다"),
            ]),
            row: 2,
            error: TreeError::DuplicateId { index: 2 },
        },
        InvalidTreeSource {
            name: "an empty label",
            source: RowSource::new(vec![
                file("a", 0, "가"),
                file("b", 0, ""),
                file("c", 0, "다"),
            ]),
            row: 1,
            error: TreeError::EmptyLabel { index: 1 },
        },
        InvalidTreeSource {
            name: "a label of white space only",
            source: RowSource::new(vec![file("a", 0, "가"), file("b", 0, " \t")]),
            row: 1,
            error: TreeError::EmptyLabel { index: 1 },
        },
        InvalidTreeSource {
            name: "a row the source claims and does not give (the last one)",
            source: RowSource::new(vec![folder("a", 0, "가", true), file("b", 1, "나")])
                .with_len(3),
            row: 2,
            error: TreeError::MissingRow { index: 2 },
        },
        InvalidTreeSource {
            name: "a parent that is not the nearest earlier row one level up",
            source: RowSource::new(vec![
                folder("a", 0, "가", true),
                folder("b", 0, "나", true),
                file("c", 1, "다"),
            ])
            .with_parent(2, Some(0)),
            row: 2,
            error: TreeError::WrongParent { index: 2 },
        },
        InvalidTreeSource {
            name: "a parent for a row of depth 0",
            source: RowSource::new(vec![file("a", 0, "가"), file("b", 0, "나")])
                .with_parent(1, Some(0)),
            row: 1,
            error: TreeError::WrongParent { index: 1 },
        },
        InvalidTreeSource {
            name: "a parent at the right depth that is not the nearest after a step back",
            source: RowSource::new(vec![
                folder("a", 0, "가", true),
                folder("a/b", 1, "나", true),
                file("a/b/c", 2, "다"),
                folder("d", 0, "라", true),
                folder("d/e", 1, "마", true),
                file("d/e/f", 2, "바"),
                file("d/g", 1, "사"),
            ])
            .with_parent(6, Some(0)),
            row: 6,
            error: TreeError::WrongParent { index: 6 },
        },
    ]
}

fn column(id: &'static str, title: &'static str, width: ColumnWidth) -> TableColumn {
    TableColumn {
        id: id.into(),
        title: title.into(),
        width,
    }
}

/// Three invented columns: one that shares the rest, two of a fixed rem width.
pub fn table_columns_valid() -> Vec<TableColumn> {
    vec![
        column("name", "이름", ColumnWidth::Flex),
        column("kind", "종류", ColumnWidth::Rem(8.)),
        column("size", "크기", ColumnWidth::Rem(6.)),
    ]
}

/// A set of columns `TableColumns::new` refuses, and the error it gives.
#[derive(Clone, Debug, PartialEq)]
pub struct InvalidTableColumns {
    pub name: &'static str,
    pub columns: Vec<TableColumn>,
    pub error: TableError,
}

pub fn table_columns_invalid() -> Vec<InvalidTableColumns> {
    let invalid = |name, columns, error| InvalidTableColumns {
        name,
        columns,
        error,
    };
    vec![
        invalid("no column", vec![], TableError::NoColumns),
        invalid(
            "an empty title",
            vec![column("a", "", ColumnWidth::Flex)],
            TableError::EmptyTitle { index: 0 },
        ),
        invalid(
            "a title of white space only",
            vec![
                column("a", "가", ColumnWidth::Flex),
                column("b", " ", ColumnWidth::Flex),
            ],
            TableError::EmptyTitle { index: 1 },
        ),
        invalid(
            "an id of an earlier column",
            vec![
                column("a", "가", ColumnWidth::Flex),
                column("b", "나", ColumnWidth::Rem(4.)),
                column("a", "다", ColumnWidth::Flex),
            ],
            TableError::DuplicateColumn { index: 2 },
        ),
        invalid(
            "a zero width",
            vec![column("a", "가", ColumnWidth::Rem(0.))],
            TableError::Width { index: 0 },
        ),
        invalid(
            "a negative width",
            vec![
                column("a", "가", ColumnWidth::Flex),
                column("b", "나", ColumnWidth::Rem(-1.)),
            ],
            TableError::Width { index: 1 },
        ),
        invalid(
            "a width that is not a number",
            vec![column("a", "가", ColumnWidth::Rem(f32::NAN))],
            TableError::Width { index: 0 },
        ),
        invalid(
            "an infinite width",
            vec![column("a", "가", ColumnWidth::Rem(f32::INFINITY))],
            TableError::Width { index: 0 },
        ),
    ]
}

/// The arguments of one `ModalSpec::new` call that is refused, and the error it gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvalidModalSpec {
    pub name: &'static str,
    pub title: SharedString,
    pub message: SharedString,
    pub detail: Option<SharedString>,
    pub choices: Vec<SharedString>,
    pub initial: usize,
    pub cancel: usize,
    pub error: ModalError,
}

/// Each set differs from a valid content (title, message, detail, three answers, the third
/// focused first and chosen by `escape`) in one argument. A set without answers has no
/// valid index either; `NoChoices` is the error, because the count is checked first.
pub fn modal_specs_invalid() -> Vec<InvalidModalSpec> {
    let base = |name: &'static str, error: ModalError| InvalidModalSpec {
        name,
        title: "견본 확인".into(),
        message: "견본 질문입니다.".into(),
        detail: Some("견본 덧붙임입니다.".into()),
        choices: vec!["첫째".into(), "둘째".into(), "취소".into()],
        initial: 2,
        cancel: 2,
        error,
    };
    vec![
        InvalidModalSpec {
            choices: vec![],
            initial: 0,
            cancel: 0,
            ..base("no answer", ModalError::NoChoices)
        },
        InvalidModalSpec {
            choices: vec!["첫째".into(), "둘째".into(), "셋째".into(), "취소".into()],
            initial: 3,
            cancel: 3,
            ..base("four answers", ModalError::TooManyChoices)
        },
        InvalidModalSpec {
            title: "".into(),
            ..base("an empty title", ModalError::EmptyText)
        },
        InvalidModalSpec {
            message: "  ".into(),
            ..base("a message of white space only", ModalError::EmptyText)
        },
        InvalidModalSpec {
            detail: Some("".into()),
            ..base("an empty detail", ModalError::EmptyText)
        },
        InvalidModalSpec {
            choices: vec!["첫째".into(), "".into(), "취소".into()],
            ..base("an empty answer", ModalError::EmptyText)
        },
        InvalidModalSpec {
            initial: 3,
            ..base(
                "the initial answer outside the answers",
                ModalError::IndexOutOfRange,
            )
        },
        InvalidModalSpec {
            choices: vec!["확인".into(), "취소".into()],
            initial: 1,
            cancel: 2,
            ..base(
                "the cancel answer outside the answers",
                ModalError::IndexOutOfRange,
            )
        },
    ]
}

/// Twelve invented tabs. Dirty ones at 1, 6 and 11 and a tab that cannot be closed at 4,
/// so that a page of four or five tabs has a dirty item beside it on either side; one
/// with a tooltip of its own (index 3) and one with a long label (index 9).
pub fn tab_items() -> Vec<TabItem> {
    let closable = |label: &'static str| TabItem {
        closable: true,
        ..TabItem::new(label)
    };
    let dirty = |label: &'static str| TabItem {
        dirty: true,
        ..closable(label)
    };
    vec![
        closable("전원 시험.hbt"),
        dirty("통신 시험.hbt"),
        closable("부팅 확인.hbt"),
        TabItem {
            tooltip: Some("견본 폴더/표시 확인.hbt".into()),
            ..closable("표시 확인.hbt")
        },
        TabItem::new("설정"),
        closable("전압 범위.hbt"),
        dirty("전류 한계.hbt"),
        closable("온도 기록.hbt"),
        closable("버튼 입력.hbt"),
        closable("아주 긴 이름을 가진 견본 시험 문서의 제목.hbt"),
        closable("재시작 확인.hbt"),
        dirty("마지막 시험.hbt"),
    ]
}

/// The hand-written copies of the fixed strings of the tab strip, the picker, the combo box and
/// the menu, each `[English, Korean]` (ADR 0037 A).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KitStrings {
    /// `tabs::TAB_DIRTY_TOOLTIP`.
    pub tab_dirty_tooltip: [&'static str; 2],
    /// `tabs::TAB_CLOSE_TOOLTIP`.
    pub tab_close_tooltip: [&'static str; 2],
    /// `tabs::TAB_PREVIOUS_TOOLTIP`.
    pub tab_previous_tooltip: [&'static str; 2],
    /// `tabs::TAB_NEXT_TOOLTIP`.
    pub tab_next_tooltip: [&'static str; 2],
    /// `tabs::TAB_EMPTY`.
    pub tab_empty: [&'static str; 2],
    /// `picker::PICKER_SEARCHING`.
    pub picker_searching: [&'static str; 2],
    /// `combobox::COMBOBOX_SEARCHING`.
    pub combobox_searching: [&'static str; 2],
    /// `combobox::COMBOBOX_NO_CANDIDATES`.
    pub combobox_no_candidates: [&'static str; 2],
    /// `menu::MENU_EMPTY`.
    pub menu_empty: [&'static str; 2],
}

pub fn expected_kit_strings() -> KitStrings {
    KitStrings {
        tab_dirty_tooltip: ["Unsaved", "저장 안 됨"],
        tab_close_tooltip: ["Close", "닫기"],
        tab_previous_tooltip: ["Previous tab", "이전 탭"],
        tab_next_tooltip: ["Next tab", "다음 탭"],
        tab_empty: ["No tabs", "탭 없음"],
        picker_searching: ["Searching", "찾는 중"],
        combobox_searching: ["Searching", "찾는 중"],
        combobox_no_candidates: ["No candidates", "후보 없음"],
        menu_empty: ["No items", "항목 없음"],
    }
}
