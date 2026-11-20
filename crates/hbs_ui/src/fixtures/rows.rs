//! Valid and invalid rows, columns, modal contents and tab items, and the fixed strings of
//! the tab strip and the picker (S1-CG plan 4.1).
//!
//! Written by hand from S1-CG plan 3.2 to 3.5. Every invalid set breaks one rule, so its
//! expected error does not depend on the order in which a part checks its rules (the one
//! exception is named at `modal_specs_invalid`). All names are invented.

use crate::{
    icons::Icon,
    modal::ModalError,
    table::{ColumnWidth, TableColumn, TableError},
    tabs::TabItem,
    tree::{TreeError, TreeRow},
};
use gpui::SharedString;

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

/// A set of rows `Tree::set_rows` refuses, and the error it gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvalidTreeRows {
    pub name: &'static str,
    pub rows: Vec<TreeRow>,
    pub error: TreeError,
}

pub fn tree_rows_invalid() -> Vec<InvalidTreeRows> {
    vec![
        InvalidTreeRows {
            name: "first row deeper than 0",
            rows: vec![file("a", 1, "가")],
            error: TreeError::DepthJump { index: 0 },
        },
        InvalidTreeRows {
            name: "two levels deeper than the row before",
            rows: vec![folder("a", 0, "가", true), file("b", 2, "나")],
            error: TreeError::DepthJump { index: 1 },
        },
        InvalidTreeRows {
            name: "an id of an earlier row",
            rows: vec![
                folder("a", 0, "가", true),
                file("b", 1, "나"),
                file("a", 1, "다"),
            ],
            error: TreeError::DuplicateId { index: 2 },
        },
        InvalidTreeRows {
            name: "an empty label",
            rows: vec![file("a", 0, "가"), file("b", 0, "")],
            error: TreeError::EmptyLabel { index: 1 },
        },
        InvalidTreeRows {
            name: "a label of white space only",
            rows: vec![file("a", 0, "가"), file("b", 0, " \t")],
            error: TreeError::EmptyLabel { index: 1 },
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

/// The hand-written copies of the fixed strings of the tab strip and the picker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KitStrings {
    /// `tabs::TAB_DIRTY_TOOLTIP`.
    pub tab_dirty_tooltip: &'static str,
    /// `tabs::TAB_CLOSE_TOOLTIP`.
    pub tab_close_tooltip: &'static str,
    /// `picker::PICKER_SEARCHING`.
    pub picker_searching: &'static str,
}

pub fn expected_kit_strings() -> KitStrings {
    KitStrings {
        tab_dirty_tooltip: "저장 안 됨",
        tab_close_tooltip: "닫기",
        picker_searching: "찾는 중",
    }
}
