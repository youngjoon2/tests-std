//! A virtualized tree over a row source (contract 46, widened by package S2-CGa2; S1-CG plan
//! 3.3, S2-CG decisions 8, `hbs_ui.md` 46.18).
//!
//! The owner keeps the visible rows in order with their depth and gives the tree a
//! [`TreeSource`] over them; the part owns neither the hierarchy nor the expansion state. It
//! asks the source only for the rows it paints and the rows a key or a press needs, checks
//! each row it asks for, and reports selection, toggle requests and activation as events.
//
// The uniform-list and paint-probe API patterns are adapted from
// https://github.com/zed-industries/zed, e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/src/elements/{list,uniform_list,canvas,div}.rs (Apache-2.0), as this kit's list.
// See ../NOTICE.md. The row source, row checks, keys and the frame record are original.

use crate::{
    TruncatedLabel, UiAppearance,
    icons::Icon,
    menu::{Menu, MenuEntry, MenuSelected},
    metrics::{FONT_FAMILY, UiMetrics},
    scrollbar::{ScrollAxis, Scrollbar, ScrollbarFrame},
    table::{list_key_target, page_rows},
    theme::Token,
};
use gpui::{
    AnyElement, App, Bounds, ClickEvent, Context, Entity, EventEmitter, FocusHandle, Focusable,
    KeyDownEvent, MouseButton, MouseDownEvent, Pixels, Point, Render, ScrollStrategy, SharedString,
    Subscription, UniformListScrollHandle, Window, canvas, div, prelude::*, px, relative,
    uniform_list,
};
use std::{cell::RefCell, collections::BTreeMap, ops::Range, rc::Rc, sync::Arc};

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

/// A source declares presentation independently of the label, depth and expansion state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TreeRowStyle {
    pub section: bool,
    pub detail: TreeDetailStyle,
}

/// Typography of the original row label. Sources prepare syntax spans along with their rows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum TreeLabelStyle {
    #[default]
    Default,
    /// Content face and size. Supply ordered, nonoverlapping UTF-8 byte ranges in `TreeRow::label`.
    Code(Arc<[crate::editor::TokenSpan]>),
    /// A small, muted explanatory header on the ordinary row surface.
    Description,
    /// Body-size text in the muted foreground.
    Muted,
    /// Only the first `bytes` of the original label use the muted foreground.
    MutedPrefix { bytes: usize },
    /// The label in pieces (package UXR-RUN2, `ux.md` 7: a history row's names give their room
    /// first): the given byte ranges of `TreeRow::label` are names that shrink with an ellipsis
    /// when the row is narrow; the rest of the label (fixed words, times, words of state) keeps
    /// its whole width. Ordered, nonoverlapping ranges on character boundaries; the whole label
    /// is the tooltip of each name.
    ShrinkingNames(Arc<[std::ops::Range<usize>]>),
    /// The code font with the given byte ranges of `TreeRow::label` in `text.accent`: the
    /// matches of a search (package UXR-NAV, the 「찾기」 panel's line rows). Ordered,
    /// nonoverlapping ranges on character boundaries.
    Matched(Arc<[std::ops::Range<usize>]>),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TreeDetailStyle {
    #[default]
    Note,
    Count,
    /// A muted, secondary column at the far end, for example a source line location.
    Trailing,
    Accent,
    /// A muted column before the main label. Its width is in DIP at the default UI size 14.
    Leading {
        width_at_14: u16,
    },
    /// A trailing, single-line status chip using the provided icon and semantic colors.
    Status {
        icon: Icon,
        tone: crate::StatusTone,
    },
}

/// The height of a tree's ordinary rows (`hbs_ui.md` 46.18, package FU3-KIT K4). A section
/// band keeps its own height and a code row may grow with a large content font.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TreeRowHeight {
    /// 1.6 rem, the confirmed mock's `.row` ([`UiMetrics::tree_row_height`]).
    #[default]
    Tree,
    /// 1.9 rem, the mock's `.srow2`: the Rows of a slot in the steps view
    /// ([`UiMetrics::slot_row_height`]).
    Slot,
}
impl TreeRowHeight {
    fn pixels(self, metrics: UiMetrics) -> f32 {
        match self {
            Self::Tree => metrics.tree_row_height(),
            Self::Slot => metrics.slot_row_height(),
        }
    }
}

/// A status at the far end of a row (package UXR-TEST: the explorer's last verdict of a test,
/// `ux.md` 2.1.3 「테스트 행의 마지막 판정」): an icon and a short secondary text in one colour.
/// It is never cut: the label shrinks first. The whole words are its tooltip.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeRowStatus {
    pub icon: Icon,
    /// The colour of the icon and the text.
    pub token: Token,
    pub text: SharedString,
    pub tooltip: Option<SharedString>,
}

/// An icon button at the end of the rows whose source says so ([`TreeSource::row_buttons`]),
/// drawn while the pointer is over the row or the row is selected (package UXR-TEST, `ux.md`
/// 2.1.3 「행의 동작과 문맥 메뉴」: [실행] and [디버그]). The owner gives the buttons to the tree
/// ([`Tree::set_row_buttons`]); an unavailable one is drawn off, does nothing when pressed and
/// says why in its tooltip.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeRowButton {
    pub icon: Icon,
    /// The button's name, its tooltip while it is available.
    pub label: SharedString,
    /// The tooltip of an unavailable button, with its reason; `None` while it is available.
    pub unavailable: Option<SharedString>,
}

/// A press on an available row button ([`Tree::set_row_buttons`]): the row's id and the
/// button's place among the buttons. Its own event, so that the owners that match every
/// [`TreeEvent`] are not touched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeRowButtonPressed {
    pub id: SharedString,
    pub button: usize,
}

/// A person asked for a row's context menu in a tree that allows one ([`Tree::allow_menu`]):
/// the right button on a row (which selects it first), `Shift+F10` or the menu key on the
/// selected row (`ux.md` 2.1.3 「행의 동작과 문맥 메뉴」). The owner answers with
/// [`Tree::open_menu`] and the row's entries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeMenuRequested {
    pub id: SharedString,
}

/// An available entry of the context menu [`Tree::open_menu`] opened was chosen: the row the
/// menu is of and the entry's place among the entries given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeMenuChosen {
    pub id: SharedString,
    pub index: usize,
}

/// What the last paint drew at the end of one row besides [`TreeRowFrame`]: its status text and
/// its buttons, each `true` when available. Not a reading of the screen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TreeRowExtras {
    pub index: usize,
    pub status: Option<SharedString>,
    pub buttons: Vec<bool>,
}

/// The visible rows of a tree, in order, as their owner keeps them (`hbs_ui.md` 46.18).
///
/// A source is a value: once given to the tree it answers the same for as long as it lives.
/// The tree calls it on the foreground while it paints and while it handles a key or a press,
/// so every answer must be cheap and must not scan the rows. The tree checks the answers for
/// each row it asks for and shows a row whose answers break a rule as a faulty row.
pub trait TreeSource {
    /// The number of visible rows.
    fn len(&self) -> usize;
    /// Whether there is no visible row.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// The visible row at `index`; `None` past the end.
    fn row(&self, index: usize) -> Option<TreeRow>;
    /// Indentation in the painted row. The hierarchy, validation and navigation
    /// always use the original depth in TreeRow.
    fn visual_depth(&self, _index: usize, depth: u16) -> u16 {
        depth
    }

    /// A grouped tree begins with a section. Sources with an introductory ordinary row
    /// can declare their groups here without scanning their rows.
    fn has_sections(&self) -> bool {
        !self.is_empty() && self.row_style(0).section
    }

    /// Use the measured list for a mix of body and code rows: a large content font
    /// can change just the code rows' height. A tree with sections already uses this list.
    fn has_variable_row_heights(&self) -> bool {
        self.has_sections()
    }

    /// The height of every ordinary row of the tree. It is the tree's, not a row's: a tree
    /// without sections keeps one row height.
    fn row_height(&self) -> TreeRowHeight {
        TreeRowHeight::Tree
    }
    fn row_style(&self, _index: usize) -> TreeRowStyle {
        TreeRowStyle::default()
    }
    fn row_label_style(&self, _index: usize) -> TreeLabelStyle {
        TreeLabelStyle::default()
    }
    /// Give every row in a group the same leading icon slot, including rows with no icon.
    fn reserve_icon_space(&self, _index: usize) -> bool {
        false
    }
    /// Whether the row keeps the chevron's slot before its icon and label. Every row of a tree
    /// keeps it, so that leaves line up with the rows that expand; a flat list of leaves, where
    /// no row ever expands (a history), can give `false` for its rows, which then start at the
    /// row's padding (package FU3-UI, the mock's history rows). A row that can expand and a
    /// faulty row keep the slot whatever this answers.
    fn reserve_chevron_space(&self, _index: usize) -> bool {
        true
    }
    /// Semantic color of the declared row icon. The chevron always keeps its muted color
    /// (`icon.muted`, the mock's `.row .chev`).
    fn row_icon_color(&self, _index: usize) -> Option<Token> {
        None
    }
    /// Full original text when the concise row label needs more context.
    fn row_tooltip(&self, _index: usize) -> Option<SharedString> {
        None
    }
    /// The index of the visible row whose id is `id`.
    fn position(&self, id: &str) -> Option<usize>;
    /// The index of the parent of the row at `index`: the nearest earlier row that is one
    /// level less deep. `None` for a row of depth 0.
    fn parent(&self, index: usize) -> Option<usize>;
    /// The state of the toggle the row at `index` carries (package AIC-TGL, `hbs_ui.md`
    /// 46.18). `Some(on)` draws the kit's switch in the row after its label; a press on the
    /// switch activates the row ([`TreeEvent::Activated`]), as a double press does, and `Enter`
    /// and `Space` on a leaf activate it as before. The owner turns the state over on the
    /// activation and gives a new source. A toggle belongs on a leaf: on a row that can expand,
    /// `Enter` and `Space` keep requesting the expansion. `None`, the answer of every source that
    /// does not give this, draws no switch; a faulty row draws none either.
    fn toggle(&self, _index: usize) -> Option<bool> {
        None
    }
    /// The status the row at `index` shows at its far end ([`TreeRowStatus`], package UXR-TEST).
    /// `None`, the answer of every source that does not give this, draws none; a faulty row draws
    /// none either.
    fn row_status(&self, _index: usize) -> Option<TreeRowStatus> {
        None
    }
    /// Whether the row at `index` carries the tree's row buttons ([`Tree::set_row_buttons`],
    /// package UXR-TEST). `false`, the answer of every source that does not give this, draws
    /// none; a faulty row draws none either.
    fn row_buttons(&self, _index: usize) -> bool {
        false
    }
}

/// The source of a new tree: no rows.
struct NoRows;

impl TreeSource for NoRows {
    fn len(&self) -> usize {
        0
    }
    fn row(&self, _: usize) -> Option<TreeRow> {
        None
    }
    fn position(&self, _: &str) -> Option<usize> {
        None
    }
    fn parent(&self, _: usize) -> Option<usize> {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeError {
    DuplicateId { index: usize },
    DepthJump { index: usize },
    EmptyLabel { index: usize },
    MissingRow { index: usize },
    WrongParent { index: usize },
    UnknownId,
}

impl TreeError {
    pub fn message_in(&self, lang: crate::UiLanguage) -> String {
        match self {
            Self::DuplicateId { index } => crate::ui_format!(
                lang,
                "The id of row {index} does not name this row: another row has it, or the source answers differently",
                "행 {index}의 식별이 이 행을 가리키지 않음: 다른 행과 식별이 같거나 원천의 답이 다름"
            ),
            Self::DepthJump { index } => crate::ui_format!(
                lang,
                "The depth of row {index} is wrong: the first row is 0, and a row is at most one deeper than the row before",
                "행 {index}의 깊이가 맞지 않음: 첫 행은 0이고, 다음 행은 앞 행보다 한 단계까지만 깊어진다"
            ),
            Self::EmptyLabel { index } => crate::ui_format!(
                lang,
                "The label of row {index} is empty",
                "행 {index}의 이름이 비어 있음"
            ),
            Self::MissingRow { index } => crate::ui_format!(
                lang,
                "The source does not give row {index}",
                "행 {index}의 내용을 원천이 주지 않음"
            ),
            Self::WrongParent { index } => crate::ui_format!(
                lang,
                "The parent of row {index} is wrong: the parent is the nearest earlier row one level up",
                "행 {index}의 부모가 맞지 않음: 부모는 한 단계 얕은 가장 가까운 앞 행이다"
            ),
            Self::UnknownId => lang
                .label("No row has that id", "그 식별의 행이 없음")
                .into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeEvent {
    Selected { id: SharedString },
    ToggleRequested { id: SharedString, expand: bool },
    Activated { id: SharedString },
}

/// The rows a person marked in a tree that allows marks ([`Tree::allow_marks`]) changed; the
/// owner reads them with [`Tree::marked`] (FX-RES, judgment 97 4). Its own event, so that the
/// owners that match every [`TreeEvent`] are not touched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TreeMarked;

/// One painted row. A faulty row records its fault; a missing row is drawn at depth 0 as a
/// leaf.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeRowFrame {
    pub index: usize,
    pub label: Option<SharedString>,
    pub detail: Option<SharedString>,
    pub icon: Option<Icon>,
    pub bounds: Bounds<Pixels>,
    pub depth: u16,
    pub expanded: Option<bool>,
    pub selected: bool,
    /// The row is marked ([`Tree::allow_marks`]); always `false` in a tree without marks.
    pub marked: bool,
    pub fault: Option<TreeError>,
}

/// What the last paint submitted; not a reading of the screen. Empty until a paint.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TreeFrame {
    pub source_revision: u64,
    pub constructed: usize,
    pub rows: Vec<TreeRowFrame>,
    pub viewport: Option<Bounds<Pixels>>,
    pub empty: bool,
}

/// The keyboard selection: a row of the current source, and its id when the row passed its
/// checks. A faulty row can hold the selection but is named to no one.
#[derive(Clone, Debug)]
struct Selection {
    index: usize,
    id: Option<SharedString>,
}

/// The marked rows of a tree that allows marks: each marked row of the current source by its
/// number, with its id (only a row that passed its checks is marked), and the row a range with
/// Shift starts from.
#[derive(Clone, Debug, Default)]
struct Marks {
    rows: BTreeMap<usize, SharedString>,
    anchor: Option<usize>,
}

/// Fixed-height, virtualized rows of a tree with one keyboard selection, kept by id.
///
/// The parent gives it a bounded height. The list keys move the selection; `right`,
/// `left`, `enter` and `space` request toggles, move to a child or a parent, and activate a
/// leaf. A press selects, a press on the chevron requests the toggle, a double press
/// activates. The part reports; the caller owns the hierarchy and the expansion state.
pub struct Tree {
    source: Rc<dyn TreeSource>,
    /// Rises with every `set_source`; a press on a row drawn from an earlier source does
    /// nothing.
    generation: u64,
    selected: Option<Selection>,
    empty_label: SharedString,
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    scroll: UniformListScrollHandle,
    sections: Option<gpui::ListState>,
    metrics: UiMetrics,
    /// The vertical bar over the rows: where the rows stand and how many are left (Zed's
    /// project panel shows one, reference 15; FR-UXA-23).
    scrollbar: Scrollbar,
    frame: Rc<RefCell<TreeFrame>>,
    /// `Some` once marks are allowed ([`Tree::allow_marks`]).
    marks: Option<Marks>,
    /// The row the pointer is over, by its number in the current source.
    hovered: Option<usize>,
    /// The buttons of the rows that carry them ([`Tree::set_row_buttons`]).
    row_buttons: Arc<[TreeRowButton]>,
    /// The rows' context menu once allowed ([`Tree::allow_menu`]).
    menu: Option<RowMenu>,
    /// What the last paint drew at the rows' ends.
    extras: Rc<RefCell<Vec<TreeRowExtras>>>,
}

/// The context menu of a tree's rows: the menu once opened, the row it was asked for and the
/// place it opens at.
#[derive(Default)]
struct RowMenu {
    menu: Option<(Entity<Menu>, Subscription)>,
    row: Option<SharedString>,
    at: Option<Point<Pixels>>,
}

/// The widest share of a row the label takes while the row has a detail: the label comes
/// first, the detail gets the rest and is cut with a tooltip (FR-UXA-22).
const LABEL_SHARE: f32 = 0.6;

/// A row's chevron or icon glyph: the mock's `.row .ico` size ([`UiMetrics::row_icon_size`]),
/// in a box of that size that the caller centres in the row's icon slot.
fn row_glyph(
    icon: Icon,
    token: Token,
    theme: crate::theme::Theme,
    metrics: UiMetrics,
) -> gpui::Div {
    let size = px(metrics.row_icon_size());
    div()
        .flex_none()
        .flex()
        .size(size)
        .child(icon.draw(theme, token, metrics).size(size))
}

/// Whether `ranges` are names of `label` as [`TreeLabelStyle::ShrinkingNames`] takes them:
/// ordered, apart, not empty, inside the label and on its character boundaries.
fn names_fit(label: &str, ranges: &[std::ops::Range<usize>]) -> bool {
    let mut at = 0;
    ranges.iter().all(|range| {
        let fits = at <= range.start
            && range.start < range.end
            && range.end <= label.len()
            && label.is_char_boundary(range.start)
            && label.is_char_boundary(range.end);
        at = range.end;
        fits
    })
}

/// The least width of a name of [`TreeLabelStyle::ShrinkingNames`] at the default UI size: room
/// for its first letter and the ellipsis.
const NAME_LEAST_WIDTH_AT_14: f32 = 24.;

/// The label of row `index` in pieces (package UXR-RUN2): the `ranges` of `label` are names that
/// shrink with an ellipsis, each with `tooltip`; the words between them keep their width.
fn shrinking_names(
    index: usize,
    label: &SharedString,
    ranges: &[std::ops::Range<usize>],
    tooltip: SharedString,
    appearance: gpui::Entity<crate::UiAppearance>,
    style: crate::UiStyle,
) -> gpui::Div {
    let body = crate::label_text::LabelRole::Body;
    let fixed = |text: &str, part: usize| {
        div()
            .debug_selector(move || format!("tree-label-fixed-{index}-{part}"))
            .flex_none()
            .whitespace_nowrap()
            .font_family(body.family())
            .text_size(body.size(style))
            .text_color(style.theme.color(Token::Text))
            .child(crate::painted_text(text.to_owned()))
    };
    let mut row = div().flex().items_center().min_w_0().overflow_hidden();
    let mut at = 0;
    for (part, range) in ranges.iter().enumerate() {
        if at < range.start {
            row = row.child(fixed(&label[at..range.start], part));
        }
        row = row.child(
            div()
                .id(("tree-label-name", part))
                .debug_selector(move || format!("tree-label-name-{index}-{part}"))
                // Not a flex container: its width is its words' own until the row is narrow
                // (a flex container would ask for the label's flex basis alone).
                .flex_shrink(1.)
                .min_w(style.metrics.scaled_px(NAME_LEAST_WIDTH_AT_14))
                .child(
                    TruncatedLabel::new(
                        "name",
                        label[range.clone()].to_owned(),
                        appearance.clone(),
                    )
                    .with_tooltip(tooltip.clone()),
                ),
        );
        at = range.end;
    }
    if at < label.len() {
        row = row.child(fixed(&label[at..], ranges.len()));
    }
    row
}

/// The text of a row a copy gives: its label, then its detail after ` · ` (FR-UXB-13).
pub fn row_text(row: &TreeRow) -> String {
    match &row.detail {
        Some(detail) => format!("{} · {detail}", row.label),
        None => row.label.to_string(),
    }
}

impl EventEmitter<TreeEvent> for Tree {}
impl EventEmitter<TreeMarked> for Tree {}
impl EventEmitter<TreeRowButtonPressed> for Tree {}
impl EventEmitter<TreeMenuRequested> for Tree {}
impl EventEmitter<TreeMenuChosen> for Tree {}

impl Focusable for Tree {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

/// What the tree knows of the row before the one it checks.
enum Before {
    /// The row checked is the first one.
    First,
    /// The source gives no row there.
    Missing,
    /// The row before and the source's parent of it.
    Row(TreeRow, Option<usize>),
}

impl Before {
    /// Asks the source for the row at `index` and its parent.
    fn ask(source: &dyn TreeSource, index: usize) -> Before {
        match source.row(index) {
            None => Before::Missing,
            Some(row) => Before::Row(row, source.parent(index)),
        }
    }
}

/// The source's parent of the row at `index` and the row's first fault (`hbs_ui.md`
/// 46.18): its depth against the row before, its parent against the parent the depths give,
/// its id against the source's position, its label. The parent the depths give is the row
/// before when the row is one level deeper, and otherwise the parent of the row before's
/// ancestor at the row's depth, found by walking up the source's parents from the row before.
fn row_fault(
    source: &dyn TreeSource,
    index: usize,
    row: &TreeRow,
    before: &Before,
) -> (Option<usize>, Option<TreeError>) {
    let depth = u32::from(row.depth);
    let parent = source.parent(index);
    let fault = |fault| (parent, Some(fault));
    match before {
        Before::First => {
            if depth != 0 {
                return fault(TreeError::DepthJump { index });
            }
            if parent.is_some() {
                return fault(TreeError::WrongParent { index });
            }
        }
        Before::Missing => {
            return fault(TreeError::MissingRow {
                index: index.saturating_sub(1),
            });
        }
        Before::Row(before, before_parent) => {
            let before_depth = u32::from(before.depth);
            if depth > before_depth + 1 {
                return fault(TreeError::DepthJump { index });
            }
            let expected = if depth == before_depth + 1 {
                Some(index - 1)
            } else {
                let mut at = index - 1;
                let mut up = *before_parent;
                for _ in depth..before_depth {
                    match up {
                        Some(next) if next < at => {
                            at = next;
                            up = source.parent(at);
                        }
                        _ => return fault(TreeError::WrongParent { index }),
                    }
                }
                // `at` is the row's earlier sibling: its parent lies before it, or it has
                // none at depth 0.
                match up {
                    Some(next) if depth > 0 && next < at => up,
                    None if depth == 0 => up,
                    _ => return fault(TreeError::WrongParent { index }),
                }
            };
            if parent != expected {
                return fault(TreeError::WrongParent { index });
            }
        }
    }
    if source.position(&row.id) != Some(index) {
        return fault(TreeError::DuplicateId { index });
    }
    if row.label.trim().is_empty() {
        return fault(TreeError::EmptyLabel { index });
    }
    (parent, None)
}

impl Tree {
    /// An idle tree without rows and without a selection.
    pub fn new(
        empty_label: impl Into<SharedString>,
        appearance: Entity<UiAppearance>,
        tab_index: isize,
        cx: &mut Context<Self>,
    ) -> Self {
        let metrics = appearance.read(cx).snapshot().metrics;
        cx.observe(&appearance, |this: &mut Self, appearance, cx| {
            let metrics = appearance.read(cx).snapshot().metrics;
            if metrics != this.metrics {
                this.metrics = metrics;
                if let Some(state) = &this.sections {
                    let anchor = state.logical_scroll_top();
                    state.reset_with_uniform_height(
                        this.source.len(),
                        px(this.source.row_height().pixels(metrics)),
                    );
                    state.scroll_to(anchor);
                }
                if let Some(selection) = &this.selected {
                    this.reveal(selection.index);
                }
            }
            cx.notify();
        })
        .detach();
        let scroll = UniformListScrollHandle::new();
        Self {
            source: Rc::new(NoRows),
            generation: 0,
            selected: None,
            empty_label: empty_label.into(),
            appearance,
            focus: crate::focus_handle(tab_index, cx),
            scrollbar: Scrollbar::new(ScrollAxis::Vertical, scroll.clone()),
            scroll,
            sections: None,
            metrics,
            frame: Rc::new(RefCell::new(TreeFrame::default())),
            marks: None,
            hovered: None,
            row_buttons: Arc::from([]),
            menu: None,
            extras: Rc::new(RefCell::new(Vec::new())),
        }
    }

    /// Gives the buttons the rows that carry them draw ([`TreeSource::row_buttons`], package
    /// UXR-TEST): the same buttons for each such row, in order, with their availability now. The
    /// owner gives them again when their availability changes.
    pub fn set_row_buttons(&mut self, buttons: Vec<TreeRowButton>, cx: &mut Context<Self>) {
        if *self.row_buttons != *buttons {
            self.row_buttons = buttons.into();
            cx.notify();
        }
    }

    /// The buttons [`Tree::set_row_buttons`] gave.
    pub fn row_buttons(&self) -> &[TreeRowButton] {
        &self.row_buttons
    }

    /// Lets a person ask for a row's context menu (package UXR-TEST, `ux.md` 2.1.3 「행의 동작과
    /// 문맥 메뉴」): the right button on a row selects it and asks, `Shift+F10` and the menu key ask
    /// for the selected row. Each ask sends [`TreeMenuRequested`]; nothing opens until the owner
    /// answers with [`Tree::open_menu`].
    pub fn allow_menu(&mut self, cx: &mut Context<Self>) {
        if self.menu.is_none() {
            self.menu = Some(RowMenu::default());
            cx.notify();
        }
    }

    /// Opens the context menu of the row the last [`TreeMenuRequested`] named with `entries`,
    /// below the pressed point or, from a key, below the row as last painted. An unavailable
    /// entry says why and cannot be chosen; choosing one sends [`TreeMenuChosen`]. Nothing opens
    /// in a tree that allows no menu, without a row asked for, or with no entries.
    pub fn open_menu(
        &mut self,
        entries: Vec<MenuEntry>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(state) = self.menu.as_mut() else {
            return;
        };
        if state.row.is_none() || entries.is_empty() {
            return;
        }
        let at = state
            .at
            .or_else(|| self.frame.borrow().viewport.map(|v| v.origin))
            .unwrap_or_default();
        let menu = match &state.menu {
            Some((menu, _)) => menu.clone(),
            None => {
                let appearance = self.appearance.clone();
                let owner = self.focus.clone();
                let menu = cx.new(|cx| Menu::context(appearance, owner, cx));
                let subscription =
                    cx.subscribe(&menu, |this: &mut Self, _, chosen: &MenuSelected, cx| {
                        if let Some(id) = this.menu.as_ref().and_then(|m| m.row.clone()) {
                            cx.emit(TreeMenuChosen {
                                id,
                                index: chosen.index,
                            });
                        }
                    });
                state.menu = Some((menu.clone(), subscription));
                menu
            }
        };
        menu.update(cx, |menu, cx| menu.open_at(at, entries, window, cx));
        cx.notify();
    }

    /// Whether the rows' context menu is open.
    pub fn menu_open(&self, cx: &App) -> bool {
        self.menu
            .as_ref()
            .and_then(|state| state.menu.as_ref())
            .is_some_and(|(menu, _)| menu.read(cx).is_open())
    }

    /// The entries of the rows' context menu as last opened; empty before.
    pub fn menu_entries(&self, cx: &App) -> Vec<MenuEntry> {
        self.menu
            .as_ref()
            .and_then(|state| state.menu.as_ref())
            .map(|(menu, _)| menu.read(cx).entries().to_vec())
            .unwrap_or_default()
    }

    /// What the last paint drew at the rows' ends: statuses and buttons.
    pub fn row_extras(&self) -> Vec<TreeRowExtras> {
        self.extras.borrow().clone()
    }

    /// Asks for the context menu of the row at `index` (selecting it), opening at `at` or below
    /// the row as last painted.
    fn ask_menu(&mut self, index: usize, at: Option<Point<Pixels>>, cx: &mut Context<Self>) {
        if self.menu.is_none() {
            return;
        }
        let Ok(row) = self.checked(index) else {
            return;
        };
        let at = at.or_else(|| {
            self.frame
                .borrow()
                .rows
                .iter()
                .find(|painted| painted.index == index)
                .map(|painted| painted.bounds.bottom_left())
        });
        if let Some(state) = self.menu.as_mut() {
            state.row = Some(row.id.clone());
            state.at = at;
        }
        cx.emit(TreeMenuRequested { id: row.id });
    }

    /// Lets a person mark several rows besides the selection (FX-RES, judgment 97 4; Zed's
    /// project panel marks more entries with Shift and the arrows, reference 15.2). Ctrl with a
    /// press, or Ctrl+Space on the selected row, marks or unmarks one row; Shift with a press or
    /// a list key marks the rows from the row the range starts at to that row; Ctrl with a list
    /// key moves the selection and leaves the marks. None of these sends `Selected`: they mark,
    /// they do not choose. A plain press or list key selects as before and clears the marks.
    /// Each change of the marks sends [`TreeMarked`].
    pub fn allow_marks(&mut self, cx: &mut Context<Self>) {
        if self.marks.is_none() {
            self.marks = Some(Marks::default());
            cx.notify();
        }
    }

    /// The ids of the marked rows in row order; empty without marks.
    pub fn marked(&self) -> Vec<SharedString> {
        self.marks
            .as_ref()
            .map(|marks| marks.rows.values().cloned().collect())
            .unwrap_or_default()
    }

    /// Unmarks every row; [`TreeMarked`] when there was a mark.
    pub fn clear_marks(&mut self, cx: &mut Context<Self>) {
        self.change_marks(cx, |marks, _| marks.rows.clear());
    }

    /// Changes the marks with `change`; [`TreeMarked`] when the marked rows changed.
    fn change_marks(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut Marks, &Self)) {
        let Some(mut marks) = self.marks.take() else {
            return;
        };
        let before: Vec<usize> = marks.rows.keys().copied().collect();
        change(&mut marks, self);
        let changed = marks.rows.keys().copied().ne(before);
        self.marks = Some(marks);
        if changed {
            cx.emit(TreeMarked);
        }
        cx.notify();
    }

    /// Marks or unmarks the row at `index` and starts the next range there. A faulty row is
    /// not marked.
    fn toggle_mark(&mut self, index: usize, cx: &mut Context<Self>) {
        self.change_marks(cx, |marks, tree| {
            marks.anchor = Some(index);
            if marks.rows.remove(&index).is_none()
                && let Ok(row) = tree.checked(index)
            {
                marks.rows.insert(index, row.id);
            }
        });
    }

    /// Marks the rows from the range's start to `index` and only those; the start stays. The
    /// rows of the range are asked for and checked: the work is the range's, not the source's.
    fn mark_range(&mut self, index: usize, cx: &mut Context<Self>) {
        self.change_marks(cx, |marks, tree| {
            let anchor = *marks.anchor.get_or_insert(index);
            marks.rows.clear();
            for at in anchor.min(index)..=anchor.max(index) {
                if let Ok(row) = tree.checked(at) {
                    marks.rows.insert(at, row.id);
                }
            }
        });
    }

    /// Reveal the requested logical row in the current scroll owner.
    fn reveal(&self, index: usize) {
        if let Some(state) = &self.sections {
            if index + 1 == self.source.len() {
                state.scroll_to_end();
            } else if state.bounds_for_item(index).is_some() {
                state.scroll_to_reveal_item(index);
            } else {
                // An unmeasured group may be taller than the ordinary-row hint. Anchor a
                // jump on the selected item itself so the first real measurement keeps it visible.
                state.scroll_to(gpui::ListOffset {
                    item_ix: index,
                    offset_in_item: px(0.),
                });
            }
        } else {
            self.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
        }
    }

    /// Move without publishing a selection during mark navigation.
    fn move_cursor(&mut self, index: usize, cx: &mut Context<Self>) {
        let id = self.checked(index).ok().map(|row| row.id);
        self.selected = Some(Selection { index, id });
        self.reveal(index);
        cx.notify();
    }

    /// Where the last paint drew the scroll bar; `None` while every row fits or nothing was
    /// painted (`hbs_ui.md` 46.18).
    pub fn scrollbar_frame(&self) -> Option<ScrollbarFrame> {
        self.scrollbar.frame()
    }

    /// The id of the selected row; `None` without a selection and while the selection is on a
    /// faulty row.
    pub fn selected(&self) -> Option<SharedString> {
        self.selected
            .as_ref()
            .and_then(|selection| selection.id.clone())
    }

    /// Clear the highlight without publishing a user selection.
    pub fn clear_selection(&mut self, cx: &mut Context<Self>) {
        if self.selected.take().is_some() {
            cx.notify();
        }
    }

    pub fn source_revision(&self) -> u64 {
        self.generation
    }

    pub fn frame(&self) -> TreeFrame {
        self.frame.borrow().clone()
    }

    /// Changes the label drawn when there are no rows.
    pub fn set_empty_label(&mut self, label: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.empty_label = label.into();
        cx.notify();
    }
    /// Replaces the snapshot without enumerating its rows. Only the section declaration
    /// and any preserved selection or marks are checked. Selection survives by valid id.
    pub fn set_source(&mut self, source: Rc<dyn TreeSource>, cx: &mut Context<Self>) {
        if source.has_variable_row_heights() {
            let state = self.sections.get_or_insert_with(|| {
                let state = gpui::ListState::new(0, gpui::ListAlignment::Top, px(0.));
                self.scrollbar = Scrollbar::new(ScrollAxis::Vertical, state.clone());
                state
            });
            if state.item_count() != source.len() {
                let anchor = state.logical_scroll_top();
                state.reset_with_uniform_height(
                    source.len(),
                    px(source.row_height().pixels(self.metrics)),
                );
                state.scroll_to(anchor);
            }
        } else if self.sections.take().is_some() {
            self.scrollbar = Scrollbar::new(ScrollAxis::Vertical, self.scroll.clone());
        }
        self.source = source;
        self.generation += 1;
        // The pointer's row is a number of the source it was over.
        self.hovered = None;
        let kept = self
            .selected
            .take()
            .and_then(|selection| selection.id)
            .and_then(|id| {
                let index = self.source.position(&id)?;
                let row = self.checked(index).ok()?;
                (row.id == id).then_some(Selection {
                    index,
                    id: Some(id),
                })
            });
        if let Some(selection) = &kept {
            self.reveal(selection.index);
        }
        self.selected = kept;
        // The marks follow their ids, as the selection does: a marked row the new source does
        // not have, or has as a faulty row, is unmarked. The work is the marks', one row each.
        if self
            .marks
            .as_ref()
            .is_some_and(|marks| !marks.rows.is_empty())
        {
            self.change_marks(cx, |marks, tree| {
                let ids = std::mem::take(&mut marks.rows);
                marks.anchor = None;
                for id in ids.into_values() {
                    if let Some(index) = tree.source.position(&id)
                        && tree.checked(index).is_ok_and(|row| row.id == id)
                    {
                        marks.rows.insert(index, id);
                    }
                }
            });
        }
        cx.notify();
    }

    /// Selects the row with `id` and brings it into view; `UnknownId` when the source has no
    /// row with it, and the row's fault when it is a faulty row. Nothing changes on an error.
    /// Emits `Selected` when the selection changed.
    pub fn select(&mut self, id: &str, cx: &mut Context<Self>) -> Result<(), TreeError> {
        let index = self
            .source
            .position(id)
            .filter(|&index| index < self.source.len())
            .ok_or(TreeError::UnknownId)?;
        let row = self.checked(index)?;
        if row.id.as_ref() != id {
            return Err(TreeError::UnknownId);
        }
        self.set_selected(index, Ok(row), cx);
        Ok(())
    }

    /// The row at `index`, asked for with the row before it, or its first fault.
    fn checked(&self, index: usize) -> Result<TreeRow, TreeError> {
        let source = &*self.source;
        if index >= source.len() {
            return Err(TreeError::MissingRow { index });
        }
        let row = source.row(index).ok_or(TreeError::MissingRow { index })?;
        let before = match index.checked_sub(1) {
            None => Before::First,
            Some(before) => Before::ask(source, before),
        };
        match row_fault(source, index, &row, &before) {
            (_, Some(fault)) => Err(fault),
            (_, None) => Ok(row),
        }
    }

    fn select_index(&mut self, index: usize, cx: &mut Context<Self>) {
        let checked = self.checked(index);
        self.set_selected(index, checked, cx);
    }

    /// Moves the selection to `index` and brings it into view. `Selected` is emitted when the
    /// selection changed and the row passed its checks; a faulty row is named to no one.
    fn set_selected(
        &mut self,
        index: usize,
        checked: Result<TreeRow, TreeError>,
        cx: &mut Context<Self>,
    ) {
        let changed = self.selected.as_ref().map(|selection| selection.index) != Some(index);
        let id = checked.ok().map(|row| row.id);
        self.selected = Some(Selection {
            index,
            id: id.clone(),
        });
        self.reveal(index);
        if changed && let Some(id) = id {
            cx.emit(TreeEvent::Selected { id });
        }
        // A choice is not a mark: it clears the marks and the next range starts at it.
        self.change_marks(cx, |marks, _| {
            marks.rows.clear();
            marks.anchor = Some(index);
        });
        cx.notify();
    }

    fn key_target(&self, key: &str, selected: Option<usize>) -> Option<usize> {
        let page = if !matches!(key, "pageup" | "pagedown") {
            1
        } else if let Some(sections) = &self.sections {
            // Section gaps and code rows can each change the height of a page.
            let viewport = sections.viewport_bounds();
            self.frame
                .borrow()
                .rows
                .iter()
                .filter(|row| {
                    row.bounds.top() >= viewport.top() && row.bounds.bottom() <= viewport.bottom()
                })
                .count()
                .max(1)
        } else {
            page_rows(
                self.frame.borrow().viewport,
                self.source.row_height().pixels(self.metrics),
            )
        };
        list_key_target(key, selected, self.source.len(), page)
    }

    fn on_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let m = event.keystroke.modifiers;
        if m.control
            && !(m.alt || m.platform || m.function || m.shift)
            && event.keystroke.key == "c"
        {
            // The selected row's text to the clipboard (FR-UXB-13). A faulty row's text is the
            // source's answer, which the row shows too.
            if let Some(row) = self
                .selected
                .as_ref()
                .and_then(|selection| self.source.row(selection.index))
            {
                crate::clipboard::write_text(row_text(&row), cx);
                cx.stop_propagation();
            }
            return;
        }
        // The selected row's context menu (`ux.md` 2.1.3 「행의 동작과 문맥 메뉴」): `Shift+F10`
        // and the menu key, the kit's fixed keys, in a tree that allows one.
        let menu_key = match event.keystroke.key.as_str() {
            "f10" => m.shift && !(m.control || m.alt || m.platform || m.function),
            "menu" => !(m.shift || m.control || m.alt || m.platform || m.function),
            _ => false,
        };
        if menu_key && self.menu.is_some() {
            if let Some(index) = self.selected.as_ref().map(|selection| selection.index) {
                self.ask_menu(index, None, cx);
                cx.stop_propagation();
            }
            return;
        }
        if self.marks.is_some() && !(m.alt || m.platform || m.function) && m.control != m.shift {
            // Marks: Ctrl+Space marks or unmarks the selected row, Shift with a list key marks
            // a range to the row it moves to, Ctrl with a list key moves without marking.
            let key = event.keystroke.key.as_str();
            let selected = self.selected.as_ref().map(|selection| selection.index);
            if m.control && key == "space" {
                if let Some(index) = selected {
                    self.toggle_mark(index, cx);
                    cx.stop_propagation();
                }
                return;
            }
            if let Some(index) = self.key_target(key, selected) {
                self.move_cursor(index, cx);
                if m.shift {
                    self.mark_range(index, cx);
                }
                cx.stop_propagation();
            }
            return;
        }
        if m.control || m.alt || m.platform || m.function || m.shift {
            return;
        }
        let key = event.keystroke.key.as_str();
        if matches!(key, "right" | "left" | "enter" | "space") {
            let Some(index) = self.selected.as_ref().map(|selection| selection.index) else {
                return;
            };
            // A faulty row takes these keys and does nothing with them.
            if let Ok(row) = self.checked(index) {
                let id = row.id.clone();
                match (key, row.expanded) {
                    ("right", Some(false)) => {
                        cx.emit(TreeEvent::ToggleRequested { id, expand: true })
                    }
                    ("right", Some(true)) => {
                        let child = index + 1;
                        if child < self.source.len()
                            && self.source.row(child).is_some_and(|next| {
                                u32::from(next.depth) == u32::from(row.depth) + 1
                            })
                        {
                            self.select_index(child, cx);
                        }
                    }
                    ("left", Some(true)) => {
                        cx.emit(TreeEvent::ToggleRequested { id, expand: false })
                    }
                    ("left", _) => {
                        // The check confirmed the source's parent of this row.
                        if let Some(parent) = self.source.parent(index) {
                            self.select_index(parent, cx);
                        }
                    }
                    ("enter" | "space", Some(expanded)) if !event.is_held => {
                        cx.emit(TreeEvent::ToggleRequested {
                            id,
                            expand: !expanded,
                        })
                    }
                    ("enter" | "space", None) if !event.is_held => {
                        cx.emit(TreeEvent::Activated { id })
                    }
                    _ => {}
                }
            }
            cx.stop_propagation();
            return;
        }
        let selected = self.selected.as_ref().map(|selection| selection.index);
        if let Some(index) = self.key_target(key, selected) {
            self.select_index(index, cx);
            cx.stop_propagation();
        }
    }

    /// The press on the row at `index` drawn for `generation`, with the keys `modifiers` held.
    fn press(
        &mut self,
        index: usize,
        generation: u64,
        clicks: usize,
        modifiers: gpui::Modifiers,
        cx: &mut Context<Self>,
    ) {
        // The rows may have changed since the frame of the press: a row of an earlier source
        // is not the row at that index now.
        if generation != self.generation {
            return;
        }
        if self.marks.is_some() && clicks < 2 && modifiers.control != modifiers.shift {
            self.move_cursor(index, cx);
            if modifiers.control {
                self.toggle_mark(index, cx);
            } else {
                self.mark_range(index, cx);
            }
            return;
        }
        let checked = self.checked(index);
        let activate = (clicks >= 2).then(|| checked.as_ref().ok().map(|row| row.id.clone()));
        self.set_selected(index, checked, cx);
        if let Some(Some(id)) = activate {
            cx.emit(TreeEvent::Activated { id });
        }
    }

    fn render_rows(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let focused = self.focus.contains_focused(window, cx);
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let theme = style.theme;
        let source = self.source.clone();
        let generation = self.generation;
        let selected = self.selected.as_ref().map(|selection| selection.index);
        let marks = self.marks.as_ref().map(|marks| &marks.rows);
        let menu_allowed = self.menu.is_some();
        let buttons = self.row_buttons.clone();
        let with_buttons = !buttons.is_empty();
        let hovered = self.hovered;
        let range = range.start..range.end.min(source.len());
        self.frame.borrow_mut().constructed += range.len();
        // The row before the first one and its parent are asked for once, to check the first
        // one; each later row is checked against the row and the parent asked just before.
        let mut before = match range.start.checked_sub(1) {
            None => Before::First,
            Some(before) => Before::ask(&*source, before),
        };
        let mut elements = Vec::with_capacity(range.len());
        for index in range {
            let row = source.row(index);
            let (parent, fault) = match &row {
                None => (None, Some(TreeError::MissingRow { index })),
                Some(row) => row_fault(&*source, index, row, &before),
            };
            let sound = fault.is_none();
            let row_style = if sound {
                source.row_style(index)
            } else {
                TreeRowStyle::default()
            };
            let label_style = if sound {
                source.row_label_style(index)
            } else {
                TreeLabelStyle::Default
            };
            let description = matches!(label_style, TreeLabelStyle::Description);
            let code_divider =
                matches!(label_style, TreeLabelStyle::Code(_)) && index + 1 < source.len();
            let section = row_style.section && !description;
            let heading = section && matches!(label_style, TreeLabelStyle::Default);
            let reserve_icon = sound && source.reserve_icon_space(index);
            let icon_after_name = (section || description) && !reserve_icon;
            let full_label = if sound {
                source.row_tooltip(index)
            } else {
                None
            };
            let icon_color = if sound {
                source.row_icon_color(index)
            } else {
                None
            };
            let leading = match row_style.detail {
                TreeDetailStyle::Leading { width_at_14 } => Some(width_at_14),
                _ => None,
            };
            let trailing = section
                || description
                || matches!(
                    row_style.detail,
                    TreeDetailStyle::Count
                        | TreeDetailStyle::Trailing
                        | TreeDetailStyle::Accent
                        | TreeDetailStyle::Status { .. }
                );
            // Code labels are body size (review L1), so every row is its declared step.
            let row_height = if section {
                metrics.header_height()
            } else {
                source.row_height().pixels(metrics)
            };
            let is_selected = selected == Some(index);
            let is_marked = marks
                .as_ref()
                .is_some_and(|marks| marks.contains_key(&index));
            let depth = row.as_ref().map_or(0, |row| row.depth);
            let visual_depth = if sound {
                source.visual_depth(index, depth)
            } else {
                depth
            };
            let expanded = row.as_ref().and_then(|row| row.expanded);
            let chevron_slot = expanded.is_some() || !sound || source.reserve_chevron_space(index);
            let mut chevron = div()
                .id(("tree-chevron", index))
                .debug_selector(move || format!("tree-chevron-{index}"))
                .flex()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .w(px(metrics.chevron_slot()))
                .h(px(metrics.row_icon_slot()));
            if let Some(open) = expanded {
                // The shape tells the state: down when expanded, right when collapsed. The
                // glyph is the mock's muted 0.85 rem chevron, centred in the row's icon slot.
                chevron = chevron.child(
                    row_glyph(
                        if open { Icon::Down } else { Icon::Next },
                        Token::IconMuted,
                        theme,
                        metrics,
                    )
                    .debug_selector(move || format!("tree-chevron-glyph-{index}")),
                );
                if let Some(id) = row.as_ref().filter(|_| sound).map(|row| row.id.clone()) {
                    chevron = chevron.cursor_pointer().on_click(cx.listener(
                        move |this, _, window, cx| {
                            window.focus(&this.focus, cx);
                            if this.generation == generation {
                                cx.emit(TreeEvent::ToggleRequested {
                                    id: id.clone(),
                                    expand: !open,
                                });
                            }
                            cx.stop_propagation();
                        },
                    ));
                }
            }
            let painted = self.frame.clone();
            let mut element = div()
                .id(index)
                .relative()
                .w_full()
                .h(px(row_height))
                .overflow_hidden()
                .flex()
                .items_center()
                .gap(px(metrics.space()))
                // Depth 0 puts the icon or words on the region's start line: after the chevron
                // slot and the row gap, or at the start line itself in a row without that slot
                // (review L2, L25). Each level adds one indent (review L23).
                .pl(px(metrics.tree_indent() * f32::from(visual_depth)
                    + if chevron_slot {
                        0.
                    } else {
                        f32::from(metrics.start_line())
                    }))
                .pr(px(metrics.padding()))
                .bg(if is_selected || is_marked {
                    style.selected_row_color()
                } else if section {
                    theme.color(Token::TabBarBackground)
                } else {
                    theme.color(Token::GhostBackground)
                })
                .when(!is_selected && !is_marked, |row| {
                    row.hover(move |row| row.bg(theme.color(Token::GhostHover)))
                })
                .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                    window.focus(&this.focus, cx);
                    this.press(
                        index,
                        generation,
                        event.click_count(),
                        event.modifiers(),
                        cx,
                    );
                }))
                .when(menu_allowed, |element| {
                    // The right button selects the row and asks for its context menu.
                    element.on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                            window.focus(&this.focus, cx);
                            if this.generation == generation {
                                let checked = this.checked(index);
                                if checked.is_ok() {
                                    this.set_selected(index, checked, cx);
                                    this.ask_menu(index, Some(event.position), cx);
                                }
                            }
                            cx.stop_propagation();
                        }),
                    )
                })
                .when(with_buttons, |element| {
                    element.on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                        if *hovered {
                            this.hovered = Some(index);
                        } else if this.hovered == Some(index) {
                            this.hovered = None;
                        }
                        cx.notify();
                    }))
                })
                .when(chevron_slot, |element| element.child(chevron));
            if let Some(row) = &row {
                if reserve_icon || (!icon_after_name && row.icon.is_some()) {
                    element = element.child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(metrics.row_icon_slot()))
                            .children(row.icon.map(|icon| {
                                row_glyph(icon, icon_color.unwrap_or(Token::Icon), theme, metrics)
                                    .debug_selector(move || format!("tree-icon-{index}"))
                            })),
                    );
                }
                if let (Some(width), Some(detail)) = (leading, &row.detail) {
                    let mut label = TruncatedLabel::new(
                        ("tree-detail", index),
                        detail.clone(),
                        self.appearance.clone(),
                    )
                    .secondary()
                    .color(Token::TextMuted);
                    if let Some(full) = &full_label {
                        label = label.with_tooltip(full.clone());
                    }
                    element = element.child(
                        div()
                            .debug_selector(move || format!("tree-detail-{index}"))
                            .flex_none()
                            .flex()
                            .overflow_hidden()
                            .w(metrics.scaled_px(f32::from(width)))
                            .child(label),
                    );
                }
                // A label whose names give their room first (package UXR-RUN2): the fixed words
                // keep their width, the names shrink. Ranges that break the rule draw the label
                // whole, as the other styles do.
                let names = match &label_style {
                    TreeLabelStyle::ShrinkingNames(ranges) if names_fit(&row.label, ranges) => {
                        Some(ranges.clone())
                    }
                    _ => None,
                };
                // The label as the source gave it, also when it is the fault. With a detail
                // the label is laid out first, up to its share of the row (FR-UXA-22).
                let label = TruncatedLabel::new(
                    ("tree-label", index),
                    if heading {
                        SharedString::from(row.label.to_uppercase())
                    } else {
                        row.label.clone()
                    },
                    self.appearance.clone(),
                );
                let label = match label_style {
                    TreeLabelStyle::Code(spans) => label.syntax(spans),
                    TreeLabelStyle::Matched(ranges) => label.matched(ranges),
                    TreeLabelStyle::Description => label.secondary().color(Token::TextMuted),
                    TreeLabelStyle::Muted => label.color(Token::TextMuted),
                    TreeLabelStyle::MutedPrefix { bytes } => label.muted_prefix(bytes),
                    TreeLabelStyle::Default if heading => label.heading(),
                    TreeLabelStyle::Default | TreeLabelStyle::ShrinkingNames(_) => label,
                };
                let label = match full_label.clone() {
                    Some(words) => label.with_tooltip(words),
                    None if heading => label.with_tooltip(row.label.clone()),
                    None => label,
                };
                let place = div()
                    .debug_selector(move || format!("tree-label-{index}"))
                    .min_w_0()
                    .flex()
                    .overflow_hidden();
                element = element.child(if let Some(ranges) = names {
                    place.flex_1().child(shrinking_names(
                        index,
                        &row.label,
                        &ranges,
                        full_label.clone().unwrap_or_else(|| row.label.clone()),
                        self.appearance.clone(),
                        style,
                    ))
                } else if description {
                    place.flex_shrink(1.).child(label)
                } else if section || (row.detail.is_some() && !trailing && leading.is_none()) {
                    place
                        .flex_shrink_0()
                        .max_w(relative(LABEL_SHARE))
                        .child(label)
                } else {
                    place.flex_1().child(label)
                });
                if section || description {
                    if icon_after_name && let Some(icon) = row.icon {
                        let appearance = self.appearance.clone();
                        // The mock's `.lsec`: a 0.8 rem mark 6 DIP after the heading.
                        element = element.child(
                            div()
                                .id(("tree-section-icon", index))
                                .debug_selector(move || format!("tree-section-icon-{index}"))
                                .flex_shrink_0()
                                .ml(metrics.section_info_gap() - px(metrics.space()))
                                .child(
                                    icon.draw(
                                        theme,
                                        icon_color.unwrap_or(Token::IconPlaceholder),
                                        metrics,
                                    )
                                    .size(px(metrics.section_info_size())),
                                )
                                .when_some(full_label, |icon, words| {
                                    icon.tooltip(move |_, cx| {
                                        cx.new(|cx| {
                                            crate::Tooltip::new(
                                                words.clone(),
                                                appearance.clone(),
                                                cx,
                                            )
                                        })
                                        .into()
                                    })
                                }),
                        );
                    }
                    element = element.child(div().flex_1());
                }
                // The row's toggle (46.18, package AIC-TGL): a press on it activates the row.
                if sound && let Some(on) = source.toggle(index) {
                    let id = row.id.clone();
                    element = element.child(
                        div()
                            .id(("tree-toggle", index))
                            .debug_selector(move || format!("tree-toggle-{index}"))
                            .flex()
                            .flex_shrink_0()
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, window, cx| {
                                window.focus(&this.focus, cx);
                                if this.generation == generation {
                                    cx.emit(TreeEvent::Activated { id: id.clone() });
                                }
                                cx.stop_propagation();
                            }))
                            .child(crate::toggle::switch(
                                on,
                                false,
                                &row.label,
                                format!("tree-toggle-knob-{index}"),
                                style,
                            )),
                    );
                }
            }
            if let Some(fault) = fault {
                // The fault in words with its icon; colour is not the only signal.
                element = element.child(
                    div()
                        .flex()
                        .flex_shrink_0()
                        .items_center()
                        .gap(px(metrics.space()))
                        .text_color(theme.color(Token::Error))
                        .child(Icon::Error.draw(theme, Token::Error, metrics))
                        .child(SharedString::from(fault.message_in(style.language))),
                );
            }
            if leading.is_none()
                && let Some(detail) = row.as_ref().and_then(|row| row.detail.clone())
            {
                // The rest of the row, cut at its end with the whole text in a tooltip.
                let mut detail_part = div()
                    .debug_selector(move || format!("tree-detail-{index}"))
                    .when(trailing, |part| {
                        part.flex_shrink_0().when(
                            !matches!(row_style.detail, TreeDetailStyle::Status { .. }),
                            |part| part.max_w(relative(LABEL_SHARE)),
                        )
                    })
                    .when(!trailing, |part| {
                        // The shared row gap also separates chevrons and icons. Only a note
                        // receives the extra space between its text and the name.
                        part.flex_1()
                            .ml(metrics.gap(crate::metrics::Space::Gap) - px(metrics.space()))
                    })
                    .min_w_0()
                    .flex()
                    .overflow_hidden();
                let color = match row_style.detail {
                    TreeDetailStyle::Status { icon, tone } => {
                        let foreground = tone.foreground();
                        detail_part = detail_part
                            .items_center()
                            .gap(px(metrics.space()))
                            .px(px(metrics.space()))
                            .border(px(metrics.line()))
                            .border_color(theme.color(foreground))
                            .child(
                                div().flex_none().flex().child(
                                    icon.draw(theme, foreground, metrics)
                                        .size(px(metrics.secondary_size())),
                                ),
                            );
                        foreground
                    }
                    TreeDetailStyle::Accent => Token::TextAccent,
                    _ => Token::TextMuted,
                };
                element = element.child(
                    detail_part.child(
                        TruncatedLabel::new(
                            ("tree-detail", index),
                            detail,
                            self.appearance.clone(),
                        )
                        .secondary()
                        .color(color),
                    ),
                );
            }
            // The row's status and buttons at its far end (package UXR-TEST): the status is
            // never cut, the buttons show on the row under the pointer and the selected row.
            let status = if sound {
                source.row_status(index)
            } else {
                None
            };
            let shown_buttons = sound
                && with_buttons
                && source.row_buttons(index)
                && (is_selected || hovered == Some(index));
            if let Some(status) = &status {
                let appearance = self.appearance.clone();
                element = element.child(
                    div()
                        .id(("tree-status", index))
                        .debug_selector(move || format!("tree-status-{index}"))
                        .flex_none()
                        .flex()
                        .items_center()
                        .gap(px(metrics.space()))
                        .child(
                            div().flex_none().flex().child(
                                status
                                    .icon
                                    .draw(theme, status.token, metrics)
                                    .size(px(metrics.secondary_size())),
                            ),
                        )
                        .child(
                            div()
                                .whitespace_nowrap()
                                .text_size(px(metrics.secondary_size()))
                                .text_color(theme.color(status.token))
                                .child(status.text.clone()),
                        )
                        .when_some(status.tooltip.clone(), |part, words| {
                            part.tooltip(move |_, cx| {
                                cx.new(|cx| {
                                    crate::Tooltip::new(words.clone(), appearance.clone(), cx)
                                })
                                .into()
                            })
                        }),
                );
            }
            if shown_buttons && let Some(row) = &row {
                for (place, button) in buttons.iter().enumerate() {
                    let id = row.id.clone();
                    let available = button.unavailable.is_none();
                    let words = button
                        .unavailable
                        .clone()
                        .unwrap_or_else(|| button.label.clone());
                    let appearance = self.appearance.clone();
                    element = element.child(
                        div()
                            .id(SharedString::from(format!(
                                "tree-row-button-{index}-{place}"
                            )))
                            .debug_selector(move || format!("tree-row-button-{index}-{place}"))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(metrics.row_icon_slot()))
                            .when(available, |part| {
                                part.cursor_pointer()
                                    .hover(move |part| part.bg(theme.color(Token::GhostHover)))
                            })
                            .child(
                                button
                                    .icon
                                    .draw(
                                        theme,
                                        if available {
                                            Token::Icon
                                        } else {
                                            Token::IconDisabled
                                        },
                                        metrics,
                                    )
                                    .size(px(metrics.row_icon_size())),
                            )
                            .tooltip(move |_, cx| {
                                cx.new(|cx| {
                                    crate::Tooltip::new(words.clone(), appearance.clone(), cx)
                                })
                                .into()
                            })
                            .on_click(cx.listener(move |this, _, window, cx| {
                                window.focus(&this.focus, cx);
                                if available && this.generation == generation {
                                    cx.emit(TreeRowButtonPressed {
                                        id: id.clone(),
                                        button: place,
                                    });
                                }
                                cx.stop_propagation();
                            })),
                    );
                }
            }
            let extras = (status.is_some() || shown_buttons).then(|| TreeRowExtras {
                index,
                status: status.as_ref().map(|status| status.text.clone()),
                buttons: if shown_buttons {
                    buttons.iter().map(|b| b.unavailable.is_none()).collect()
                } else {
                    Vec::new()
                },
            });
            let painted_extras = self.extras.clone();
            // Indent guides (review L23): a line under each ancestor's chevron, so a deep row
            // reads its depth. Section bands have none.
            if !section {
                for level in 0..visual_depth {
                    element = element.child(
                        div()
                            .debug_selector(move || format!("tree-guide-{index}-{level}"))
                            .absolute()
                            .top_0()
                            .h_full()
                            .left(px(metrics.tree_indent() * f32::from(level)
                                + metrics.chevron_slot() / 2.))
                            .w(px(metrics.line()))
                            .bg(theme.color(Token::BorderVariant)),
                    );
                }
            }
            let label = row.as_ref().map(|r| r.label.clone());
            let detail = row.as_ref().and_then(|r| r.detail.clone());
            let icon = row.as_ref().and_then(|r| r.icon);
            let element = element.child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        if section || code_divider {
                            // The row rules are inside the same recorded box as
                            // every other virtual row; they do not consume its height.
                            let mut rules = gpui::outline(
                                bounds,
                                theme.color(Token::BorderVariant),
                                gpui::BorderStyle::Solid,
                            );
                            // The panel header already separates the first band.
                            if !section || index == 0 {
                                rules.border_widths.top = px(0.);
                            }
                            rules.border_widths.left = px(0.);
                            rules.border_widths.right = px(0.);
                            window.paint_quad(rules);
                        }
                        // The focus line marks the selection of the focused tree only; another
                        // tree's selection keeps its background (review L14).
                        if is_selected || is_marked {
                            style.paint_selected_row_outline(bounds, focused, window);
                        }
                        if let Some(extras) = &extras {
                            painted_extras.borrow_mut().push(extras.clone());
                        }
                        painted.borrow_mut().rows.push(TreeRowFrame {
                            index,
                            label: label.clone(),
                            detail: detail.clone(),
                            icon,
                            bounds,
                            depth,
                            expanded,
                            selected: is_selected,
                            marked: is_marked,
                            fault,
                        })
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            );
            elements.push(if section && index > 0 {
                div()
                    .w_full()
                    .pt(metrics.gap(crate::metrics::Space::Gap))
                    .child(element)
                    .into_any_element()
            } else {
                element.into_any_element()
            });
            before = match row {
                None => Before::Missing,
                Some(row) => Before::Row(row, parent),
            };
        }
        elements
    }
}

impl Render for Tree {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let theme = style.theme;
        let count = self.source.len();
        *self.frame.borrow_mut() = TreeFrame {
            source_revision: self.generation,
            empty: count == 0,
            ..TreeFrame::default()
        };
        self.extras.borrow_mut().clear();
        let context_menu = self
            .menu
            .as_ref()
            .and_then(|state| state.menu.as_ref())
            .map(|(menu, _)| menu.clone());
        let viewport = self.frame.clone();
        let mut root = div()
            .id("tree")
            .track_focus(&self.focus)
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(theme.color(Token::PanelBackground))
            .text_color(theme.color(Token::Text))
            .font_family(FONT_FAMILY)
            .text_size(px(metrics.body_size()))
            .line_height(px(metrics.body_size()))
            .on_key_down(cx.listener(Self::on_key))
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, _, _| viewport.borrow_mut().viewport = Some(bounds),
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            );
        root = if count == 0 {
            self.scrollbar.clear();
            root.child(style.empty_state(self.empty_label.clone()))
        } else {
            let list = if let Some(state) = &self.sections {
                gpui::list(
                    state.clone(),
                    cx.processor(|tree, index, window, cx| {
                        tree.render_rows(index..index + 1, window, cx)
                            .pop()
                            .unwrap_or_else(|| div().into_any_element())
                    }),
                )
                .flex_1()
                .min_h_0()
                .w_full()
                .into_any_element()
            } else {
                uniform_list("tree-rows", count, cx.processor(Self::render_rows))
                    .track_scroll(&self.scroll)
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .into_any_element()
            };
            root.child(list).child(self.scrollbar.element(style))
        };
        let root = root.when_some(context_menu, |root, menu| root.child(menu));
        // The keyboard focus of the tree's region, drawn over the rows so it takes no layout
        // space: the rows keep the region's start line.
        let keyboard_focus = self.focus.is_focused(window) && window.last_input_was_keyboard();
        root.when(keyboard_focus, |root| {
            root.child(
                div()
                    .debug_selector(|| "tree-focus-ring".into())
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .border(px(metrics.line()))
                    .border_color(theme.color(Token::BorderFocused)),
            )
        })
    }
}

#[cfg(test)]
mod handoff_tests;

#[cfg(test)]
mod presentation_tests {
    use super::*;
    use crate::{
        label_text::take_painted_labels,
        theme::{Theme, ThemeMode},
    };

    struct Sections(TreeDetailStyle);
    impl TreeSource for Sections {
        fn len(&self) -> usize {
            3
        }
        fn row(&self, index: usize) -> Option<TreeRow> {
            let (id, label, detail) = match index {
                0 => ("group", "Project files", "3"),
                1 => ("file", "example.hbt", "active"),
                2 => ("test", "Start up", "line 7"),
                _ => return None,
            };
            Some(TreeRow {
                id: id.into(),
                depth: index as u16,
                label: label.into(),
                detail: Some(detail.into()),
                icon: Some(if index == 0 { Icon::Info } else { Icon::File }),
                expanded: (index < 2).then_some(true),
            })
        }
        fn position(&self, id: &str) -> Option<usize> {
            match id {
                "group" => Some(0),
                "file" => Some(1),
                "test" => Some(2),
                _ => None,
            }
        }
        fn parent(&self, index: usize) -> Option<usize> {
            index.checked_sub(1)
        }
        fn visual_depth(&self, _: usize, depth: u16) -> u16 {
            depth.saturating_sub(1)
        }
        fn row_style(&self, index: usize) -> TreeRowStyle {
            TreeRowStyle {
                section: index == 0,
                detail: match index {
                    0 => TreeDetailStyle::Count,
                    1 => self.0,
                    _ => TreeDetailStyle::Status {
                        icon: Icon::Error,
                        tone: crate::StatusTone::Error,
                    },
                },
            }
        }
    }

    #[gpui::test]
    fn notes_have_the_sampled_gap_and_first_sections_use_the_panel_header_rule(
        cx: &mut gpui::TestAppContext,
    ) {
        let (tree, cx) = cx.add_window_view(|w, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(w, cx));
            let mut tree = Tree::new("Empty", appearance, 0, cx);
            tree.set_source(Rc::new(Sections(TreeDetailStyle::Note)), cx);
            tree
        });
        cx.simulate_resize(gpui::size(px(400.), px(180.)));
        let appearance = tree.read_with(cx, |tree, _| tree.appearance.clone());
        for base in [12, 14, 18] {
            appearance.update(cx, |a, cx| {
                use crate::metrics::FontSize;
                a.set_fonts(FontSize::new(base).unwrap(), FontSize::CONTENT_DEFAULT, cx);
            });
            cx.run_until_parked();
            take_painted_labels();
            cx.update(|w, cx| w.draw(cx).clear(cx));
            let labels = take_painted_labels();
            let name = labels.iter().find(|r| r.source == "example.hbt").unwrap();
            let note = labels.iter().find(|r| r.source == "active").unwrap();
            // A note stands a gap step after the name.
            let wanted = px((8. * base as f32 / 14.).round());
            assert!((note.bounds.left() - name.text_right - wanted).abs() <= px(1.));
            let frame = tree.read_with(cx, |tree, _| tree.frame());
            let band = frame.rows.iter().find(|r| r.index == 0).unwrap().bounds;
            cx.update(|w, _| {
                let scale = w.scale_factor();
                let quads = w.painted_quads();
                let rules = quads
                    .iter()
                    .filter(|q| {
                        q.bounds == band.scale(scale)
                            && q.border_widths.bottom == px(1.).scale(scale)
                    })
                    .collect::<Vec<_>>();
                assert!(!rules.is_empty(), "the bottom rule remains");
                assert!(
                    rules
                        .iter()
                        .all(|q| q.border_widths.top == px(0.).scale(scale)),
                    "no double rule below the panel header"
                );
            });
        }
    }

    #[gpui::test]
    fn leading_detail_keeps_its_scaled_column_and_muted_text_before_the_body(
        cx: &mut gpui::TestAppContext,
    ) {
        let (tree, cx) = cx.add_window_view(|window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            let mut tree = Tree::new("Empty", appearance, 0, cx);
            tree.set_source(
                Rc::new(Sections(TreeDetailStyle::Leading { width_at_14: 52 })),
                cx,
            );
            tree
        });
        cx.simulate_resize(gpui::size(px(400.), px(180.)));
        let appearance = tree.read_with(cx, |v, _| v.appearance.clone());
        for (font, mode, theme) in [
            (12, ThemeMode::Light, Theme::Light),
            (18, ThemeMode::Dark, Theme::Dark),
        ] {
            appearance.update(cx, |a, cx| {
                use crate::metrics::FontSize;
                a.set_fonts(FontSize::new(font).unwrap(), FontSize::CONTENT_DEFAULT, cx);
                a.set_mode(mode, cx);
            });
            cx.run_until_parked();
            let _ = take_painted_labels();
            cx.update(|w, cx| w.draw(cx).clear(cx));
            let labels = take_painted_labels();
            let location = labels.iter().find(|r| r.painted == "active").unwrap();
            let body = labels.iter().find(|r| r.painted == "example.hbt").unwrap();
            let column = cx.debug_bounds("tree-detail-1").unwrap();
            let rem = font as f32;
            assert!((column.size.width - px(52. * rem / 14.)).abs() <= px(1.));
            assert!((column.left() - location.bounds.left()).abs() <= px(1.));
            assert!(column.right() < body.bounds.left());
            assert_eq!(
                (location.font_size, location.color),
                (px(rem * 0.78), theme.color(Token::TextMuted))
            );
            assert_eq!(
                (body.font_size, body.color),
                (px(rem * 0.875), theme.color(Token::Text))
            );
        }
    }

    /// Leaves of a declared row height, in the uniform list or the measured one.
    struct Flat {
        height: TreeRowHeight,
        measured: bool,
    }
    impl TreeSource for Flat {
        fn len(&self) -> usize {
            3
        }
        fn row(&self, index: usize) -> Option<TreeRow> {
            (index < 3).then(|| TreeRow {
                id: format!("row-{index}").into(),
                depth: 0,
                label: format!("Row {index}").into(),
                detail: None,
                icon: None,
                expanded: None,
            })
        }
        fn position(&self, id: &str) -> Option<usize> {
            id.strip_prefix("row-")?.parse().ok().filter(|i| *i < 3)
        }
        fn parent(&self, _: usize) -> Option<usize> {
            None
        }
        fn row_height(&self) -> TreeRowHeight {
            self.height
        }
        fn has_variable_row_heights(&self) -> bool {
            self.measured
        }
    }

    /// Package FU3-KIT K4 (FU3-PLAN request 4, UIX owner check 3): a tree's ordinary rows are
    /// the height its source declares, in the uniform list and in the measured one, at every
    /// UI size: the mock's `.row` (1.6 rem) by default and its `.srow2` (1.9 rem, 26.6 DIP at UI
    /// 14) for the Rows of a slot. Catches the slot height leaking into the default trees, and
    /// a painted row of either list at the tree row height. Every row here is drawn and
    /// measured, so the measured list's size hint for rows it has not drawn is the next test's
    /// (C-F15 of the independent review of FU3).
    #[gpui::test]
    fn ordinary_rows_are_the_height_their_source_declares(cx: &mut gpui::TestAppContext) {
        // The control step (24 DIP at UI 14) and the bar step (28).
        for (height, measured, rem) in [
            (TreeRowHeight::Tree, false, 24.),
            (TreeRowHeight::Tree, true, 24.),
            (TreeRowHeight::Slot, false, 28.),
            (TreeRowHeight::Slot, true, 28.),
        ] {
            let (tree, cx) = cx.add_window_view(|window, cx| {
                let look = cx.new(|cx| UiAppearance::defaults(window, cx));
                let mut tree = Tree::new("Empty", look, 0, cx);
                tree.set_source(Rc::new(Flat { height, measured }), cx);
                tree
            });
            cx.simulate_resize(gpui::size(px(360.), px(200.)));
            let appearance = tree.read_with(cx, |tree, _| tree.appearance.clone());
            for base in [14, 18, 12] {
                appearance.update(cx, |a, cx| {
                    use crate::metrics::FontSize;
                    a.set_fonts(FontSize::new(base).unwrap(), FontSize::CONTENT_DEFAULT, cx);
                });
                cx.run_until_parked();
                cx.update(|w, cx| w.draw(cx).clear(cx));
                let frame = tree.read_with(cx, |tree, _| tree.frame());
                assert_eq!(frame.rows.len(), 3, "{height:?}, measured {measured}");
                let expected = px((rem * base as f32 / 14.).round());
                for row in &frame.rows {
                    assert!(
                        (row.bounds.size.height - expected).abs() <= px(0.5),
                        "{height:?}, measured {measured}, UI {base}: row {} is {:?}, not {expected:?}",
                        row.index,
                        row.bounds.size.height
                    );
                }
            }
        }
    }

    /// C-F15 of the independent review of FU3: the measured list counts the rows it has not
    /// drawn at the height the source declares, when new rows come to a list already laid out
    /// (`set_source`) and after a font change (the appearance's observer): the scrollbar's
    /// content is the rows' height. Catches either size hint back at the tree row height, which
    /// the painted rows of the test above cannot see: 0.3 rem a row short, about 1 230 DIP for
    /// these 300 rows at UI 14. (A list laid out at a new width forgets its hints and counts
    /// only what it measured; so the rows come after the first frame here.)
    #[gpui::test]
    fn a_measured_tree_counts_its_undrawn_rows_at_their_declared_height(
        cx: &mut gpui::TestAppContext,
    ) {
        const ROWS: usize = 300;
        struct Many(usize);
        impl TreeSource for Many {
            fn len(&self) -> usize {
                self.0
            }
            fn row(&self, index: usize) -> Option<TreeRow> {
                (index < self.0).then(|| TreeRow {
                    id: format!("row-{index}").into(),
                    depth: 0,
                    label: format!("Row {index}").into(),
                    detail: None,
                    icon: None,
                    expanded: None,
                })
            }
            fn position(&self, id: &str) -> Option<usize> {
                id.strip_prefix("row-")?
                    .parse()
                    .ok()
                    .filter(|i| *i < self.0)
            }
            fn parent(&self, _: usize) -> Option<usize> {
                None
            }
            fn row_height(&self) -> TreeRowHeight {
                TreeRowHeight::Slot
            }
            fn has_variable_row_heights(&self) -> bool {
                true
            }
        }
        let (tree, cx) = cx.add_window_view(|window, cx| {
            let look = cx.new(|cx| UiAppearance::defaults(window, cx));
            look.update(cx, |a, cx| {
                use crate::metrics::FontSize;
                a.set_fonts(FontSize::new(14).unwrap(), FontSize::CONTENT_DEFAULT, cx);
            });
            let mut tree = Tree::new("Empty", look, 0, cx);
            tree.set_source(Rc::new(Many(3)), cx);
            tree
        });
        cx.simulate_resize(gpui::size(px(360.), px(200.)));
        cx.run_until_parked();
        cx.update(|w, cx| w.draw(cx).clear(cx));
        tree.update(cx, |tree, cx| tree.set_source(Rc::new(Many(ROWS)), cx));
        let appearance = tree.read_with(cx, |tree, _| tree.appearance.clone());
        for base in [14, 18] {
            appearance.update(cx, |a, cx| {
                use crate::metrics::FontSize;
                a.set_fonts(FontSize::new(base).unwrap(), FontSize::CONTENT_DEFAULT, cx);
            });
            cx.run_until_parked();
            cx.update(|w, cx| w.draw(cx).clear(cx));
            let frame = tree
                .read_with(cx, |tree, _| tree.scrollbar_frame())
                .expect("the scrollbar of 300 rows");
            let row = (28. * base as f32 / 14.).round();
            let expected = ROWS as f32 * row;
            assert!(
                (frame.content - expected).abs() <= 2. * row,
                "UI {base}: the rows count {} DIP, not {expected}",
                frame.content
            );
        }
    }

    #[gpui::test]
    fn section_and_ordinary_row_heights_preserve_flattened_indent_and_parent_keys(
        cx: &mut gpui::TestAppContext,
    ) {
        let (tree, cx) = cx.add_window_view(|window, cx| {
            let look = cx.new(|cx| UiAppearance::defaults(window, cx));
            let mut tree = Tree::new("Empty", look, 0, cx);
            tree.set_source(Rc::new(Sections(TreeDetailStyle::Accent)), cx);
            window.focus(&tree.focus, cx);
            tree
        });
        cx.simulate_resize(gpui::size(px(360.), px(140.)));
        cx.run_until_parked();
        let header = cx.debug_bounds("tree-chevron-0").expect("section");
        let file = cx.debug_bounds("tree-chevron-1").expect("file");
        let test = cx.debug_bounds("tree-chevron-2").expect("test");
        assert_eq!(header.left(), file.left());
        // One level is the wide spacing step (review L23).
        assert_eq!(test.left() - file.left(), px(16.));
        let frame = tree.read_with(cx, |tree, _| tree.frame());
        let rows = &frame.rows;
        assert_eq!(rows.iter().map(|r| r.depth).collect::<Vec<_>>(), [0, 1, 2]);
        let metrics = tree.read_with(cx, |tree, cx| tree.appearance.read(cx).snapshot().metrics);
        for row in rows {
            assert_eq!(row.fault, None, "row {}", row.index);
            let expected = if row.index == 0 {
                metrics.header_height()
            } else {
                metrics.tree_row_height()
            };
            assert!(
                (row.bounds.size.height - px(expected)).abs() <= px(1.),
                "row {} at {:?}",
                row.index,
                row.bounds
            );
        }
        for pair in rows.windows(2) {
            assert_eq!(pair[0].bounds.bottom(), pair[1].bounds.top());
        }
        let header_bounds = rows[0].bounds;
        cx.update(|window, cx| {
            let theme = tree.read(cx).appearance.read(cx).snapshot().theme;
            let scale = window.scale_factor();
            assert!(window.painted_quads().iter().any(|quad| quad.bounds
                == header_bounds.scale(scale)
                && quad.border_color == theme.color(Token::BorderVariant)
                && quad.border_widths.top == px(0.).scale(scale)
                && quad.border_widths.bottom == px(1.).scale(scale)
                && quad.border_widths.left == px(0.).scale(scale)
                && quad.border_widths.right == px(0.).scale(scale)));
        });
        tree.update(cx, |tree, cx| tree.select("test", cx).expect("known id"));
        cx.simulate_keystrokes("left");
        assert_eq!(
            tree.read_with(cx, |tree, _| tree.selected()).as_deref(),
            Some("file")
        );
    }

    #[gpui::test]
    fn section_spacing_scales_and_a_far_selection_reveals_only_its_viewport(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Groups(std::rc::Rc<std::cell::Cell<usize>>);
        impl TreeSource for Groups {
            fn len(&self) -> usize {
                20_000
            }
            fn row(&self, index: usize) -> Option<TreeRow> {
                self.0.set(self.0.get() + 1);
                (index < self.len()).then(|| TreeRow {
                    id: index.to_string().into(),
                    depth: 0,
                    label: "Visible row".into(),
                    detail: None,
                    icon: None,
                    expanded: None,
                })
            }
            fn row_style(&self, index: usize) -> TreeRowStyle {
                TreeRowStyle {
                    section: index.is_multiple_of(3),
                    ..Default::default()
                }
            }
            fn position(&self, id: &str) -> Option<usize> {
                id.parse().ok().filter(|index| *index < self.len())
            }
            fn parent(&self, _: usize) -> Option<usize> {
                None
            }
        }
        let reads = std::rc::Rc::new(std::cell::Cell::new(0));
        let observed = reads.clone();
        let (tree, window) = cx.add_window_view(|w, cx| {
            let look = cx.new(|cx| UiAppearance::defaults(w, cx));
            let mut tree = Tree::new("Empty", look, 0, cx);
            tree.set_source(Rc::new(Groups(observed)), cx);
            w.focus(&tree.focus, cx);
            tree
        });
        window.simulate_resize(gpui::size(px(360.), px(320.)));
        for font in [12, 14, 18, 24] {
            tree.update(window, |tree, cx| {
                tree.appearance.update(cx, |a, cx| {
                    a.set_fonts(
                        crate::metrics::FontSize::new(font).unwrap(),
                        crate::metrics::FontSize::CONTENT_DEFAULT,
                        cx,
                    )
                });
                tree.select("0", cx).unwrap();
            });
            window.update(|w, cx| {
                w.refresh();
                w.draw(cx).clear(cx);
            });
            let frame = tree.read_with(window, |tree, _| tree.frame());
            let rows = &frame.rows;
            let near = |actual: Pixels, expected: f32| {
                assert!(
                    (actual - px(expected)).abs() <= px(1.),
                    "{font}: {actual:?} expected {expected}"
                )
            };
            let step = |at_14: f32| (at_14 * font as f32 / 14.).round();
            near(rows[0].bounds.size.height, step(28.));
            near(rows[1].bounds.size.height, step(24.));
            near(rows[1].bounds.top() - rows[0].bounds.bottom(), 0.);
            near(rows[3].bounds.top() - rows[2].bounds.bottom(), step(8.));
            near(rows[3].bounds.size.height, step(28.));

            // Start partway through the first visible row. Page past sections of
            // different heights, and page back from a bottom-aligned last row.
            tree.update(window, |tree, cx| {
                tree.select("9", cx).unwrap();
                tree.sections.as_ref().unwrap().scroll_to(gpui::ListOffset {
                    item_ix: 8,
                    offset_in_item: px(5.),
                });
            });
            let whole_rows = |window: &mut gpui::VisualTestContext| {
                window.update(|w, cx| {
                    w.refresh();
                    w.draw(cx).clear(cx);
                });
                tree.read_with(window, |tree, _| {
                    let viewport = tree.scrollbar_frame().unwrap().track;
                    let rows = tree.frame().rows;
                    let partial = rows.iter().any(|r| {
                        r.bounds.top() < viewport.top() && r.bounds.bottom() > viewport.top()
                    });
                    let whole = rows
                        .iter()
                        .filter(|r| {
                            r.bounds.top() >= viewport.top()
                                && r.bounds.bottom() <= viewport.bottom()
                        })
                        .count();
                    (whole, partial)
                })
            };
            let (page, partial) = whole_rows(window);
            assert!(
                partial && page > 1,
                "UI {font}: expected a partial first row"
            );
            window.simulate_keystrokes("pagedown");
            assert_eq!(
                tree.read_with(window, |t, _| t.selected())
                    .unwrap()
                    .as_ref(),
                (9 + page).to_string()
            );
            window.simulate_keystrokes("end");
            let (page, _) = whole_rows(window);
            window.simulate_keystrokes("pageup");
            assert_eq!(
                tree.read_with(window, |t, _| t.selected())
                    .unwrap()
                    .as_ref(),
                (19_999 - page).to_string()
            );
        }
        reads.set(0);
        window.simulate_keystrokes("end");
        window.update(|w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
        });
        let (frame, scroll) = tree.read_with(window, |tree, _| {
            (tree.frame(), tree.scrollbar_frame().unwrap())
        });
        assert_eq!(
            tree.read_with(window, |t, _| t.selected()).as_deref(),
            Some("19999")
        );
        assert!(
            frame.rows.iter().any(|r| r.index == 19_999 && r.selected),
            "{:?}",
            frame
                .rows
                .iter()
                .map(|r| (r.index, r.selected))
                .collect::<Vec<_>>()
        );
        assert!(reads.get() < 500, "{} rows read", reads.get());
        assert!(scroll.offset > 0. && scroll.thumb_hit.bottom() <= scroll.track.bottom() + px(1.));
        window.simulate_click(
            gpui::point(scroll.track.center().x, scroll.track.top() + px(2.)),
            gpui::Modifiers::none(),
        );
        window.update(|w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
        });
        let moved = tree.read_with(window, |tree, _| tree.scrollbar_frame().unwrap());
        assert!(moved.offset < scroll.offset);
    }

    #[gpui::test]
    fn section_count_and_file_badge_paint_with_their_declared_text_roles(
        cx: &mut gpui::TestAppContext,
    ) {
        let (tree, cx) = cx.add_window_view(|window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            let mut tree = Tree::new("Empty", appearance, 0, cx);
            tree.set_source(Rc::new(Sections(TreeDetailStyle::Accent)), cx);
            tree
        });
        cx.simulate_resize(gpui::size(px(360.), px(140.)));
        let look = tree.read_with(cx, |tree, _| tree.appearance.clone());
        for (mode, theme) in [
            (ThemeMode::Dark, Theme::Dark),
            (ThemeMode::Light, Theme::Light),
        ] {
            look.update(cx, |look, cx| look.set_mode(mode, cx));
            let _previous = take_painted_labels();
            cx.update(|window, cx| window.draw(cx).clear(cx));
            let words = take_painted_labels();
            let part = |s: &str| {
                words
                    .iter()
                    .find(|r| r.painted.as_ref() == s)
                    .expect("actual visible text")
            };
            let header = part("PROJECT FILES");
            let count = part("3");
            let label = part("example.hbt");
            let badge = part("active");
            assert_eq!(header.font_size, px(14. * 0.78));
            assert_eq!(label.font_size, px(14. * 0.875));
            assert_eq!(count.font_size, header.font_size);
            assert_eq!(badge.font_size, header.font_size);
            assert_eq!(count.color, theme.color(Token::TextMuted));
            assert_eq!(badge.color, theme.color(Token::TextAccent));
            let chip = cx
                .debug_bounds("tree-detail-2")
                .expect("trailing verdict chip");
            let status = part("line 7");
            assert_eq!(status.color, theme.color(Token::Error));
            assert!((chip.right() - count.bounds.right()).abs() <= px(1.));
            assert!(status.bounds.left() >= chip.left() + status.font_size);
            cx.update(|window, _| {
                let bounds = chip.scale(window.scale_factor());
                let quads = window.painted_quads();
                assert!(
                    quads
                        .iter()
                        .any(|q| q.bounds == bounds && q.border_color == status.color)
                );
                assert!(!quads.iter().any(|q| q.bounds == bounds
                    && q.background
                        == gpui::solid_background(theme.color(Token::ErrorBackground))));
            });
            assert!(label.bounds.left() > header.bounds.left());
            assert!(count.bounds.left() > header.bounds.right());
            assert!((badge.bounds.right() - count.bounds.right()).abs() <= px(1.));
        }
    }

    /// The `Sections` tree drawn at each UI size of `sizes`, `check` called after each drawing
    /// with the size.
    fn at_sizes(
        cx: &mut gpui::TestAppContext,
        sizes: &[u8],
        mut check: impl FnMut(&mut gpui::VisualTestContext, f32),
    ) {
        let (tree, cx) = cx.add_window_view(|w, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(w, cx));
            let mut tree = Tree::new("Empty", appearance, 0, cx);
            tree.set_source(Rc::new(Sections(TreeDetailStyle::Note)), cx);
            tree
        });
        cx.simulate_resize(gpui::size(px(400.), px(180.)));
        let appearance = tree.read_with(cx, |tree, _| tree.appearance.clone());
        for &base in sizes {
            appearance.update(cx, |a, cx| {
                use crate::metrics::FontSize;
                a.set_fonts(
                    FontSize::new(i32::from(base)).unwrap(),
                    FontSize::CONTENT_DEFAULT,
                    cx,
                );
            });
            cx.run_until_parked();
            cx.update(|w, cx| w.draw(cx).clear(cx));
            check(cx, f32::from(base));
        }
    }

    /// Package FU3-UI (owner check 3, the mock's `.row .chev` and `.row .ico`): a row's chevron
    /// and icon glyphs are 0.85 rem, centred in the row's 1 rem slot, so that the label keeps
    /// its column. At UI 12, 14 and 18. Catches the 1 rem glyphs of before (the chevron and the
    /// icons larger than the mock's).
    /// Review L14 (package UXR-VIS): a selected row keeps its selected background in a tree
    /// without the focus, and only the focused tree draws the focus line around it. Catches the
    /// line that every panel drew at once.
    #[gpui::test]
    fn only_the_focused_tree_draws_the_focus_line_of_its_selection(cx: &mut gpui::TestAppContext) {
        let (tree, cx) = cx.add_window_view(|w, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(w, cx));
            let mut tree = Tree::new("Empty", appearance, 0, cx);
            tree.set_source(Rc::new(Sections(TreeDetailStyle::Accent)), cx);
            tree
        });
        cx.simulate_resize(gpui::size(px(360.), px(140.)));
        tree.update(cx, |tree, cx| tree.select("file", cx).expect("known id"));
        let style = tree.read_with(cx, |tree, cx| tree.appearance.read(cx).snapshot());
        let marks = |cx: &mut gpui::VisualTestContext| {
            cx.update(|w, cx| w.draw(cx).clear(cx));
            let row = tree
                .read_with(cx, |tree, _| tree.frame())
                .rows
                .into_iter()
                .find(|row| row.selected)
                .expect("the selected row is painted")
                .bounds;
            cx.update(|w, _| {
                let row = row.scale(w.scale_factor());
                let quads = w.painted_quads();
                let line = quads.iter().any(|q| {
                    q.bounds == row
                        && q.border_color == style.theme.color(Token::BorderFocused)
                        && q.border_widths.left != px(0.).scale(w.scale_factor())
                });
                let background = quads.iter().any(|q| {
                    q.bounds == row
                        && q.background == gpui::solid_background(style.selected_row_color())
                });
                (line, background)
            })
        };
        assert_eq!(marks(cx), (false, true), "no focus: background only");
        cx.update(|window, cx| {
            let focus = tree.read(cx).focus.clone();
            window.focus(&focus, cx)
        });
        assert_eq!(
            marks(cx),
            (true, true),
            "focused: the line and the background"
        );
    }

    /// Review L23 (package UXR-VIS): a row of depth d draws d indent guides, each under an
    /// ancestor's chevron, one indent apart; a depth-0 row draws none. Catches a deep tree
    /// whose depth is read from its indent alone.
    #[gpui::test]
    fn deep_rows_draw_one_guide_per_ancestor(cx: &mut gpui::TestAppContext) {
        let (_tree, cx) = cx.add_window_view(|w, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(w, cx));
            let mut tree = Tree::new("Empty", appearance, 0, cx);
            tree.set_source(Rc::new(Sections(TreeDetailStyle::Accent)), cx);
            tree
        });
        cx.simulate_resize(gpui::size(px(360.), px(140.)));
        cx.run_until_parked();
        cx.update(|w, cx| w.draw(cx).clear(cx));
        // The source draws its rows one level up (`visual_depth`): the file at 0 with no
        // guide, the test at 1 with one guide under the file's chevron.
        assert!(cx.debug_bounds("tree-guide-0-0").is_none());
        assert!(cx.debug_bounds("tree-guide-1-0").is_none());
        assert!(cx.debug_bounds("tree-guide-2-1").is_none());
        let guide = cx
            .debug_bounds("tree-guide-2-0")
            .expect("the test row's guide");
        assert_eq!(guide.size.width, px(1.));
        let file = cx.debug_bounds("tree-chevron-1").unwrap();
        let test = cx.debug_bounds("tree-chevron-2").unwrap();
        assert!((guide.left() - file.center().x).abs() <= px(0.5));
        assert_eq!(
            test.left() - file.left(),
            px(UiMetrics::default().tree_indent())
        );
    }

    #[gpui::test]
    fn row_glyphs_are_the_mocks_size_in_their_slot(cx: &mut gpui::TestAppContext) {
        at_sizes(cx, &[12, 14, 18], |cx, rem| {
            let base = rem;
            let glyph = px((12. * rem / 14.).round());
            for selector in [
                "tree-chevron-glyph-0",
                "tree-chevron-glyph-1",
                "tree-icon-1",
                "tree-icon-2",
            ] {
                let bounds = cx.debug_bounds(selector).unwrap();
                assert!(
                    (bounds.size.width - glyph).abs() <= px(0.5)
                        && (bounds.size.height - glyph).abs() <= px(0.5),
                    "{selector} at UI {base}: {bounds:?}"
                );
            }
            let slot = cx.debug_bounds("tree-chevron-1").unwrap();
            let chevron = cx.debug_bounds("tree-chevron-glyph-1").unwrap();
            // The chevron's slot is the gap step: its icon stands on the start line.
            assert!((slot.size.width - px((8. * rem / 14.).round())).abs() <= px(0.5));
            assert!((slot.center().x - chevron.center().x).abs() <= px(0.5));
            assert!((slot.center().y - chevron.center().y).abs() <= px(0.5));
        });
    }

    /// Package FU3-UI (owner check 3, the mock's `.lsec` and `.lsec .info .ico`): a section's
    /// information mark is 0.8 rem and stands 6 DIP after its heading. At UI 12, 14 and 18.
    /// Catches the 10 DIP mark at the row gap of 3.5 DIP of before.
    #[gpui::test]
    fn the_section_mark_stands_apart_from_its_heading(cx: &mut gpui::TestAppContext) {
        at_sizes(cx, &[12, 14, 18], |cx, rem| {
            let base = rem;
            let mark = cx.debug_bounds("tree-section-icon-0").unwrap();
            let heading = cx.debug_bounds("tree-label-0").unwrap();
            assert!(
                (mark.size.width - px((12. * rem / 14.).round())).abs() <= px(0.5),
                "mark at UI {base}: {mark:?}"
            );
            let gap = mark.left() - heading.right();
            assert!(
                (gap - px((8. * rem / 14.).round())).abs() <= px(0.5),
                "gap at UI {base}: {gap:?}"
            );
        });
    }

    /// Package FU3-UI (G7 2 of UIX, the mock's history rows): a flat list of leaves that gives
    /// its rows no chevron slot starts each label at the row's padding; a row of it that can
    /// expand keeps its chevron. Catches the empty chevron slot of before (a history time began
    /// 26 DIP in at UI 14) and a slot dropped from a row that expands.
    #[gpui::test]
    fn a_flat_list_without_chevron_slots_starts_its_labels_at_the_padding(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Flat;
        impl TreeSource for Flat {
            fn len(&self) -> usize {
                2
            }
            fn row(&self, index: usize) -> Option<TreeRow> {
                (index < 2).then(|| TreeRow {
                    id: format!("row{index}").into(),
                    depth: 0,
                    label: format!("17:4{index} UTC").into(),
                    detail: None,
                    icon: None,
                    expanded: (index == 1).then_some(false),
                })
            }
            fn position(&self, id: &str) -> Option<usize> {
                ["row0", "row1"].iter().position(|row| *row == id)
            }
            fn parent(&self, _: usize) -> Option<usize> {
                None
            }
            fn reserve_chevron_space(&self, _: usize) -> bool {
                false
            }
        }
        let (tree, cx) = cx.add_window_view(|w, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(w, cx));
            let mut tree = Tree::new("Empty", appearance, 0, cx);
            tree.set_source(Rc::new(Flat), cx);
            tree
        });
        cx.simulate_resize(gpui::size(px(300.), px(120.)));
        cx.run_until_parked();
        cx.update(|w, cx| w.draw(cx).clear(cx));
        let metrics = tree.read_with(cx, |tree, cx| tree.appearance.read(cx).snapshot().metrics);
        let frame = tree.read_with(cx, |tree, _| tree.frame());
        let row = frame.rows.iter().find(|row| row.index == 0).unwrap().bounds;
        let label = cx.debug_bounds("tree-label-0").unwrap();
        // On the region's start line (review L25).
        assert!((label.left() - row.left() - metrics.start_line()).abs() <= px(0.5));
        assert!(cx.debug_bounds("tree-chevron-0").is_none());
        let expanding = cx.debug_bounds("tree-chevron-1").unwrap();
        let after = cx.debug_bounds("tree-label-1").unwrap();
        assert!(after.left() > expanding.right());
    }
}
