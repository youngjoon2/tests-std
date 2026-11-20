//! A virtualized table with a fixed header row (contract 46; S1-CG plan 3.3).
//!
//! Fixed-height rows built like the kit's `VirtualList`: the caller's data is not copied,
//! the cell callback is called for visible rows only, one keyboard selection. Columns are a
//! checked value ([`TableColumns`]), so the entity constructor cannot fail.
//!
//! Contract 46 skeleton: the values, the constructor and the accessors work; the changing
//! methods and the drawing answer with the stage stub of [`TableError`] until package
//! S1-G1b fills them.

use crate::{UiAppearance, UiStyle, metrics::FONT_FAMILY, theme::Token};
use gpui::{
    AnyElement, App, Bounds, Context, Entity, EventEmitter, FocusHandle, Focusable, Pixels, Render,
    SharedString, Window, div, prelude::*, px,
};
use std::{fmt, rc::Rc};

type CellRenderer = dyn Fn(usize, usize, UiStyle, &mut Window, &mut App) -> AnyElement;

/// The width of a column: a fixed number of rem, or a share of what the fixed columns leave.
#[derive(Clone, Debug, PartialEq)]
pub enum ColumnWidth {
    Rem(f32),
    Flex,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TableColumn {
    pub id: SharedString,
    pub title: SharedString,
    pub width: ColumnWidth,
}

/// Columns checked by [`TableColumns::new`].
#[derive(Clone, Debug, PartialEq)]
pub struct TableColumns {
    columns: Vec<TableColumn>,
}

impl TableColumns {
    /// Checks the columns in order and refuses the first fault: no column at all; then per
    /// column, a title that is empty or only white space, an id an earlier column has, a rem
    /// width that is not a positive finite number.
    pub fn new(columns: Vec<TableColumn>) -> Result<TableColumns, TableError> {
        if columns.is_empty() {
            return Err(TableError::NoColumns);
        }
        for (index, column) in columns.iter().enumerate() {
            if column.title.trim().is_empty() {
                return Err(TableError::EmptyTitle { index });
            }
            if columns[..index].iter().any(|before| before.id == column.id) {
                return Err(TableError::DuplicateColumn { index });
            }
            if let ColumnWidth::Rem(rem) = column.width
                && !(rem.is_finite() && rem > 0.)
            {
                return Err(TableError::Width { index });
            }
        }
        Ok(TableColumns { columns })
    }

    pub fn as_slice(&self) -> &[TableColumn] {
        &self.columns
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableError {
    NoColumns,
    EmptyTitle {
        index: usize,
    },
    DuplicateColumn {
        index: usize,
    },
    Width {
        index: usize,
    },
    RowOutOfRange {
        row: usize,
        count: usize,
    },
    /// Contract 46 skeleton: the body comes with package S1-G1b.
    NotInThisStage,
}

impl fmt::Display for TableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoColumns => f.write_str("표에 열이 없습니다"),
            Self::EmptyTitle { index } => write!(f, "열 {index}의 제목이 비어 있습니다"),
            Self::DuplicateColumn { index } => {
                write!(f, "열 {index}의 식별이 앞의 열과 같습니다")
            }
            Self::Width { index } => {
                write!(f, "열 {index}의 너비가 양의 유한한 rem 값이 아닙니다")
            }
            Self::RowOutOfRange { row, count } => {
                write!(f, "행 번호 {row}는 행 {count}개의 밖에 있습니다")
            }
            Self::NotInThisStage => f.write_str("이 단계에 없음"),
        }
    }
}

impl std::error::Error for TableError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TableEvent {
    Selected { row: usize },
    Activated { row: usize },
}

/// What the last paint submitted; not a reading of the screen. Empty until a paint.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TableFrame {
    pub constructed_rows: usize,
    pub header: Option<Bounds<Pixels>>,
    pub columns: Vec<Bounds<Pixels>>,
    pub rows: Vec<(usize, Bounds<Pixels>)>,
    pub selected: Option<usize>,
    pub viewport: Option<Bounds<Pixels>>,
    pub empty: bool,
}

/// A fixed header row over fixed-height, virtualized rows with one keyboard selection.
pub struct Table {
    #[expect(
        dead_code,
        reason = "contract 46 skeleton: the header that shows them comes with package S1-G1b"
    )]
    columns: TableColumns,
    row_count: usize,
    selected: Option<usize>,
    #[expect(
        dead_code,
        reason = "contract 46 skeleton: the empty state that shows it comes with package S1-G1b"
    )]
    empty_label: SharedString,
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    #[expect(
        dead_code,
        reason = "contract 46 skeleton: the rows that call it come with package S1-G1b"
    )]
    cell: Rc<CellRenderer>,
    frame: TableFrame,
}

impl EventEmitter<TableEvent> for Table {}

impl Focusable for Table {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Table {
    /// An idle table of `row_count` rows without a selection. `cell(row, column, ..)` builds
    /// the content of one cell; it is called for visible rows only and must be cheap.
    pub fn new(
        columns: TableColumns,
        row_count: usize,
        empty_label: impl Into<SharedString>,
        appearance: Entity<UiAppearance>,
        tab_index: isize,
        cell: impl Fn(usize, usize, UiStyle, &mut Window, &mut App) -> AnyElement + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        Self {
            columns,
            row_count,
            selected: None,
            empty_label: empty_label.into(),
            appearance,
            focus: crate::focus_handle(tab_index, cx),
            cell: Rc::new(cell),
            frame: TableFrame::default(),
        }
    }

    pub fn row_count(&self) -> usize {
        self.row_count
    }

    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    pub fn frame(&self) -> TableFrame {
        self.frame.clone()
    }

    /// Changes the number of rows; a selection the new count removes becomes `None`.
    pub fn set_row_count(
        &mut self,
        _count: usize,
        _cx: &mut Context<Self>,
    ) -> Result<(), TableError> {
        Err(TableError::NotInThisStage)
    }

    /// Selects an existing row and brings it into view; `RowOutOfRange` otherwise.
    pub fn select(&mut self, _row: usize, _cx: &mut Context<Self>) -> Result<(), TableError> {
        Err(TableError::NotInThisStage)
    }
}

impl Render for Table {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        div()
            .track_focus(&self.focus)
            .font_family(FONT_FAMILY)
            .text_size(px(style.metrics.ui_font_size()))
            .text_color(style.theme.color(Token::TextMuted))
            .child(TableError::NotInThisStage.to_string())
    }
}
