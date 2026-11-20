//! A virtualized tree over the rows its caller gives (contract 46; S1-CG plan 3.3).
//!
//! The caller gives the visible rows in order with their depth; the part owns neither the
//! hierarchy nor the expansion state. It reports selection, toggle requests and activation
//! as events.
//!
//! Contract 46 skeleton: the values, the constructor and the accessors work; the changing
//! methods and the drawing answer with the stage stub of [`TreeError`] until package S1-G1b
//! fills them.

use crate::{UiAppearance, icons::Icon, metrics::FONT_FAMILY, theme::Token};
use gpui::{
    App, Bounds, Context, Entity, EventEmitter, FocusHandle, Focusable, Pixels, Render,
    SharedString, Window, div, prelude::*, px,
};
use std::fmt;

/// One visible row. `expanded` is `None` for a leaf, `Some(state)` for a row that can expand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeRow {
    pub id: SharedString,
    pub depth: u16,
    pub label: SharedString,
    pub detail: Option<SharedString>,
    pub icon: Option<Icon>,
    pub expanded: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeError {
    DuplicateId {
        index: usize,
    },
    DepthJump {
        index: usize,
    },
    EmptyLabel {
        index: usize,
    },
    UnknownId,
    /// Contract 46 skeleton: the body comes with package S1-G1b.
    NotInThisStage,
}

impl fmt::Display for TreeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateId { index } => write!(f, "행 {index}의 식별이 앞의 행과 같습니다"),
            Self::DepthJump { index } => write!(
                f,
                "행 {index}의 깊이가 맞지 않습니다: 첫 행은 0이고, 다음 행은 앞 행보다 한 단계까지만 깊어집니다"
            ),
            Self::EmptyLabel { index } => write!(f, "행 {index}의 이름이 비어 있습니다"),
            Self::UnknownId => f.write_str("그 식별의 행이 없습니다"),
            Self::NotInThisStage => f.write_str("이 단계에 없음"),
        }
    }
}

impl std::error::Error for TreeError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeEvent {
    Selected { id: SharedString },
    ToggleRequested { id: SharedString, expand: bool },
    Activated { id: SharedString },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeRowFrame {
    pub index: usize,
    pub bounds: Bounds<Pixels>,
    pub depth: u16,
    pub expanded: Option<bool>,
    pub selected: bool,
}

/// What the last paint submitted; not a reading of the screen. Empty until a paint.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TreeFrame {
    pub constructed: usize,
    pub rows: Vec<TreeRowFrame>,
    pub viewport: Option<Bounds<Pixels>>,
    pub empty: bool,
}

/// Fixed-height, virtualized rows of a tree with one keyboard selection, kept by id.
pub struct Tree {
    selected: Option<SharedString>,
    #[expect(
        dead_code,
        reason = "contract 46 skeleton: the empty state that shows it comes with package S1-G1b"
    )]
    empty_label: SharedString,
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    frame: TreeFrame,
}

impl EventEmitter<TreeEvent> for Tree {}

impl Focusable for Tree {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Tree {
    /// An idle tree without rows and without a selection.
    pub fn new(
        empty_label: impl Into<SharedString>,
        appearance: Entity<UiAppearance>,
        tab_index: isize,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        Self {
            selected: None,
            empty_label: empty_label.into(),
            appearance,
            focus: crate::focus_handle(tab_index, cx),
            frame: TreeFrame::default(),
        }
    }

    /// The id of the selected row.
    pub fn selected(&self) -> Option<SharedString> {
        self.selected.clone()
    }

    pub fn frame(&self) -> TreeFrame {
        self.frame.clone()
    }

    /// Replaces the visible rows. Refused as a whole: a first row deeper than 0, a row more
    /// than one level deeper than the row before, a repeated id, an empty label. The
    /// selection survives by id.
    pub fn set_rows(
        &mut self,
        _rows: Vec<TreeRow>,
        _cx: &mut Context<Self>,
    ) -> Result<(), TreeError> {
        Err(TreeError::NotInThisStage)
    }

    /// Selects the row with `id`; `UnknownId` when no row has it.
    pub fn select(&mut self, _id: &str, _cx: &mut Context<Self>) -> Result<(), TreeError> {
        Err(TreeError::NotInThisStage)
    }
}

impl Render for Tree {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        div()
            .track_focus(&self.focus)
            .font_family(FONT_FAMILY)
            .text_size(px(style.metrics.ui_font_size()))
            .text_color(style.theme.color(Token::TextMuted))
            .child(TreeError::NotInThisStage.to_string())
    }
}
