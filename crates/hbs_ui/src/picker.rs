//! The picker and its label matcher (contract 46; S1-CG plan 3.2).
//!
//! A query field above a virtualized list. The caller filters and ranks; the picker shows
//! what it is given for the query it was given. [`match_label`] is the kit's matcher a
//! caller may use for that.
//!
//! Contract 46 skeleton: the values, the keymap, the constructor, the accessors and the
//! matcher work; `set_items` and the drawing answer with the stage stub of [`PickerError`]
//! until package S1-G1b fills them.

use crate::{
    InputError, InputTextStyle, TextInput, UiAppearance, metrics::FONT_FAMILY, theme::Token,
};
use gpui::{
    App, Bounds, Context, Entity, EventEmitter, FocusHandle, Focusable, Pixels, Render,
    SharedString, Window, div, prelude::*, px,
};
use std::{fmt, ops::Range};

/// Rows shown before the list scrolls (ours).
pub const PICKER_MAX_ROWS: usize = 12;
/// What the list shows while no items for the current query have arrived (`ux.md` 2.1.2,
/// "문구").
pub const PICKER_SEARCHING: &str = "찾는 중";

/// One row of the list. `matches` are UTF-8 byte ranges of `label`, ascending and not
/// overlapping, each on character boundaries. An item with `disabled_reason` is shown with
/// its reason and can be neither active nor confirmed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickerItem {
    pub id: SharedString,
    pub label: SharedString,
    pub detail: Option<SharedString>,
    pub hint: Option<SharedString>,
    pub matches: Vec<Range<usize>>,
    pub disabled_reason: Option<SharedString>,
}

impl PickerItem {
    /// An enabled item with only an id and a label.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> PickerItem {
        PickerItem {
            id: id.into(),
            label: label.into(),
            detail: None,
            hint: None,
            matches: Vec::new(),
            disabled_reason: None,
        }
    }
}

/// What is wrong with one item of a set given to [`Picker::set_items`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickerItemFault {
    Multiline,
    MissingDisabledReason,
    ReversedRange,
    OutsideLabel,
    CharacterBoundary,
    RangeOrder,
}

impl PickerItemFault {
    fn message(self) -> &'static str {
        match self {
            Self::Multiline => "글자에 줄바꿈이 있습니다",
            Self::MissingDisabledReason => "꺼 둔 항목에 이유가 없습니다",
            Self::ReversedRange => "일치 범위가 뒤집혔습니다",
            Self::OutsideLabel => "일치 범위가 제목 밖에 있습니다",
            Self::CharacterBoundary => "일치 범위가 UTF-8 문자를 나눕니다",
            Self::RangeOrder => "일치 범위가 겹치거나 순서가 어긋났습니다",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickerError {
    /// The item `index` of the set has the fault; the set is refused as a whole.
    Item {
        index: usize,
        fault: PickerItemFault,
    },
    /// Contract 46 skeleton: the body comes with package S1-G1b.
    NotInThisStage,
}

impl fmt::Display for PickerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Item { index, fault } => write!(f, "항목 {index}: {}", fault.message()),
            Self::NotInThisStage => f.write_str("이 단계에 없음"),
        }
    }
}

impl std::error::Error for PickerError {}

/// What a key of [`PICKER_KEYMAP`] does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickerAction {
    Next,
    Previous,
    PageDown,
    PageUp,
    Confirm,
    Dismiss,
}

/// The picker's keys, taken while its field has focus and nothing is composing. Every
/// other key is the field's.
pub const PICKER_KEYMAP: [(&str, PickerAction); 6] = [
    ("down", PickerAction::Next),
    ("up", PickerAction::Previous),
    ("pagedown", PickerAction::PageDown),
    ("pageup", PickerAction::PageUp),
    ("enter", PickerAction::Confirm),
    ("escape", PickerAction::Dismiss),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PickerEvent {
    /// The confirmed value of the field changed; the caller answers with `set_items`.
    QueryChanged(SharedString),
    /// `enter` or a click on an enabled item. The picker closes nothing itself.
    Confirmed {
        index: usize,
        id: SharedString,
    },
    Dismissed,
    Rejected(InputError),
    RenderFailed(SharedString),
}

/// What the list holds for the current query.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickerContent {
    /// No items for the current query have arrived; the list shows [`PICKER_SEARCHING`].
    Searching,
    /// The items for the current query are an empty set; the list shows the empty label.
    Empty,
    Items,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickerRowFrame {
    pub index: usize,
    pub bounds: Bounds<Pixels>,
    pub active: bool,
    pub disabled: bool,
}

/// What the picker holds and what its last paint submitted; not a reading of the screen.
/// `content` is the state of the list; the other fields stay empty until a paint records
/// them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickerFrame {
    pub content: PickerContent,
    pub constructed: usize,
    pub rows: Vec<PickerRowFrame>,
    pub bounds: Option<Bounds<Pixels>>,
    pub viewport: Option<Bounds<Pixels>>,
}

/// A query field above a list. Focus stays in the field; the active row is a mark in the
/// list, not a focus position.
pub struct Picker {
    input: Entity<TextInput>,
    appearance: Entity<UiAppearance>,
    #[expect(
        dead_code,
        reason = "contract 46 skeleton: the list that shows it comes with package S1-G1b"
    )]
    empty_label: SharedString,
    active: Option<usize>,
    frame: PickerFrame,
}

impl EventEmitter<PickerEvent> for Picker {}

impl Focusable for Picker {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.read(cx).focus_handle(cx)
    }
}

impl Picker {
    /// An idle picker: an empty field with `placeholder`, no items, nothing active. The
    /// kit's key protection is installed before (`install_text_input_keymap`). A placeholder
    /// the field refuses (one with a line break) is not shown; the refusal is emitted as
    /// [`PickerEvent::Rejected`] before any subscriber can exist, so a caller passes one
    /// line.
    pub fn new(
        appearance: Entity<UiAppearance>,
        placeholder: impl Into<SharedString>,
        empty_label: impl Into<SharedString>,
        tab_index: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let input = cx.new(|cx| {
            TextInput::new(
                appearance.clone(),
                InputTextStyle::Ui,
                tab_index,
                window,
                cx,
            )
        });
        let placeholder = placeholder.into();
        if let Err(error) = input.update(cx, |input, cx| {
            input.set_placeholder(placeholder, window, cx)
        }) {
            cx.emit(PickerEvent::Rejected(error));
        }
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        Self {
            input,
            appearance,
            empty_label: empty_label.into(),
            active: None,
            frame: PickerFrame {
                content: PickerContent::Searching,
                constructed: 0,
                rows: Vec::new(),
                bounds: None,
                viewport: None,
            },
        }
    }

    /// The query field. Its value, placeholder and disabled state use the field's surface.
    pub fn input(&self) -> Entity<TextInput> {
        self.input.clone()
    }

    /// The index of the active item; `None` while no enabled item is shown.
    pub fn active_index(&self) -> Option<usize> {
        self.active
    }

    pub fn frame(&self) -> PickerFrame {
        self.frame.clone()
    }

    /// Gives the items for `query`. Accepted (`Ok(true)`) when `query` equals the field's
    /// current confirmed value, else `Ok(false)` (a late answer). The picker neither
    /// filters nor sorts.
    pub fn set_items(
        &mut self,
        _query: &str,
        _items: Vec<PickerItem>,
        _cx: &mut Context<Self>,
    ) -> Result<bool, PickerError> {
        Err(PickerError::NotInThisStage)
    }
}

impl Render for Picker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        div()
            .font_family(FONT_FAMILY)
            .text_size(px(style.metrics.ui_font_size()))
            .text_color(style.theme.color(Token::TextMuted))
            .child(PickerError::NotInThisStage.to_string())
    }
}

/// How well a query matches a label; the derived order is best first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MatchRank {
    /// The label starts with the query.
    Prefix,
    /// The query is a contiguous part of the label that starts right after a space or `:`.
    WordStart,
    /// The query is a contiguous part of the label elsewhere.
    Substring,
    /// The query's characters appear in the label in order.
    Scattered,
}

/// The parts of a label a query matched: UTF-8 byte ranges of the label, ascending, neither
/// overlapping nor touching, each on character boundaries; usable as [`PickerItem::matches`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LabelMatch {
    pub ranges: Vec<Range<usize>>,
    pub rank: MatchRank,
}

/// Matches `query` against `label` (S1-CG GD-17; ours, the Zed reference does not give
/// the rule). Characters are compared as Unicode scalars, each replaced by the first scalar
/// of its `char::to_lowercase`.
///
/// - An empty query matches with no range and rank `Prefix`.
/// - `Prefix`: the label starts with the query; one range.
/// - `WordStart`: the first contiguous occurrence that starts right after a space or `:`;
///   one range.
/// - `Substring`: the first contiguous occurrence; one range.
/// - `Scattered`: each character of the query at the earliest place after the one before;
///   the ranges of neighbouring characters are joined.
/// - `None` otherwise.
pub fn match_label(query: &str, label: &str) -> Option<LabelMatch> {
    let query: Vec<char> = query.chars().map(fold).collect();
    if query.is_empty() {
        return Some(LabelMatch {
            ranges: Vec::new(),
            rank: MatchRank::Prefix,
        });
    }
    let label: Vec<(Range<usize>, char)> = label
        .char_indices()
        .map(|(at, c)| (at..at + c.len_utf8(), fold(c)))
        .collect();
    let length = query.len();
    let mut substring = None;
    for start in 0..label.len().saturating_sub(length - 1) {
        let window = &label[start..start + length];
        if !window.iter().zip(&query).all(|((_, c), q)| c == q) {
            continue;
        }
        let range = window[0].0.start..window[length - 1].0.end;
        if start == 0 {
            return Some(LabelMatch {
                ranges: vec![range],
                rank: MatchRank::Prefix,
            });
        }
        if matches!(label[start - 1].1, ' ' | ':') {
            return Some(LabelMatch {
                ranges: vec![range],
                rank: MatchRank::WordStart,
            });
        }
        substring.get_or_insert(range);
    }
    if let Some(range) = substring {
        return Some(LabelMatch {
            ranges: vec![range],
            rank: MatchRank::Substring,
        });
    }
    let mut ranges: Vec<Range<usize>> = Vec::new();
    let mut next = 0;
    for q in &query {
        let found = next + label[next..].iter().position(|(_, c)| c == q)?;
        let range = label[found].0.clone();
        match ranges.last_mut() {
            Some(last) if last.end == range.start => last.end = range.end,
            _ => ranges.push(range),
        }
        next = found + 1;
    }
    Some(LabelMatch {
        ranges,
        rank: MatchRank::Scattered,
    })
}

fn fold(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}
