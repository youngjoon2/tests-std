//! What the settings view drew: the frame record (S2-CG plan 7.3; plan G-5). It is the
//! record of the last render, kept by the view; it is not a reading of the screen.

use gpui::SharedString;
use hbs_ui::icons::Icon;
use hbs_ui::theme::Theme;
use hbs_workspace::SettingKey;

use crate::items::{SettingsCategory, SettingsControl};

/// What the last render drew. Empty (no categories) until a render records it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SettingsFrame {
    /// The two categories of the left column in their order, the chosen one marked.
    pub categories: Vec<CategoryFrame>,
    /// The confirmed value of the search field. When it is not empty the right column shows
    /// the matching items of both categories.
    pub query: SharedString,
    /// The banners at the top of the window, in the order they are drawn.
    pub banners: Vec<BannerFrame>,
    /// The items of the right column, in the order of `SETTINGS_ITEMS`.
    pub items: Vec<ItemFrame>,
    /// The message drawn instead of items when the query matches none.
    pub empty: Option<SharedString>,
    /// The list `이 버전이 모르는 설정`, when the snapshot has such keys.
    pub unknown: Option<UnknownListFrame>,
    /// The theme the render drew with: the appearance's mode resolved against the window's
    /// appearance (`hbs_view_settings.md` 49.17); `None` until a render records it.
    pub theme: Option<Theme>,
    /// Metrics the last render used, with the same meaning as ShellFrame::metrics.
    pub metrics: Option<hbs_ui::metrics::UiMetrics>,
}

/// A category of the left column as drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CategoryFrame {
    pub category: SettingsCategory,
    pub label: SharedString,
    pub chosen: bool,
}

/// What a banner says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BannerKind {
    /// The first read of the file has not ended: `찾는 중`.
    NotRead,
    /// The file cannot be used (broken, unreadable, too large, no folder): every control is
    /// off.
    FileNotUsable,
    /// The file changed on disk since the workspace last read or wrote it.
    ChangedOnDisk,
    /// The file holds values its settings do not take.
    InvalidValues,
}

impl BannerKind {
    /// The icon drawn beside the banner's text (`ux.md` 3: icon and words) [ours].
    pub const fn icon(self) -> Icon {
        match self {
            BannerKind::NotRead => Icon::Refresh,
            BannerKind::FileNotUsable => Icon::Error,
            BannerKind::ChangedOnDisk | BannerKind::InvalidValues => Icon::Warning,
        }
    }
}

/// The button of a banner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BannerButton {
    /// `설정 파일 열기`: the view emits `SettingsViewEvent::OpenFileRequested`.
    OpenFile,
    /// `다시 읽기`: the view calls `Settings::reload`.
    Reload,
}

/// A banner as drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BannerFrame {
    pub kind: BannerKind,
    /// The banner's line.
    pub text: SharedString,
    /// The second line: the TOML parser's message of a broken file, shown as it is (its
    /// wording is the parser's: a test compares it for being non-empty only), or the folder
    /// and the system's text of app folders that are not known (`{folder}: {text}`).
    pub detail: Option<SharedString>,
    /// The excerpt of the broken line (contract 23's rule, from `hbs_workspace` row a2), with
    /// `…` where the excerpt cut the line.
    pub excerpt: Option<SharedString>,
    pub button: Option<BannerButton>,
}

/// What the control of an item holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldFrame {
    /// No value is shown: what the file says is not known (the value is `Unknown`).
    Hidden,
    /// The field is empty: the setting is unset, or its value in the file is invalid. An
    /// appearance item shows the default it is drawn with as the placeholder.
    Empty { placeholder: Option<SharedString> },
    /// The field holds this text: the setting's value, or a typed text that was not taken.
    Text(SharedString),
    /// The toggle of setting 11 and its text, the item's name in the window's language (the
    /// kit's toggle draws the state by its switch, package AIC-TGL): on only for the value
    /// `true`; unset, `false` and an invalid value are off. A value not known is `Hidden`.
    Toggle { on: bool, text: SharedString },
}

/// A button of an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ItemButton {
    /// The minus button of a font size.
    StepDown,
    /// The plus button of a font size.
    StepUp,
    /// `기본값으로`.
    Reset,
}

/// A button of an item as drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemButtonFrame {
    pub button: ItemButton,
    /// Why it cannot be pressed, as `쓸 수 없음(이유)`; `None` when it can.
    pub disabled: Option<SharedString>,
}

/// An item of the right column as drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemFrame {
    pub key: SettingKey,
    pub control: SettingsControl,
    pub field: FieldFrame,
    /// Why the control is off, as `쓸 수 없음(이유)`; `None` when it is on.
    pub disabled: Option<SharedString>,
    /// The buttons in their order: the minus and plus of a font size, then `기본값으로`. The
    /// toggle of setting 11 is the control, not a button.
    pub buttons: Vec<ItemButtonFrame>,
    /// The lines under the control, in the order of `ItemLineKind`.
    pub lines: Vec<ItemLine>,
}

/// What a line of an item says. The lines of an item are drawn in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ItemLineKind {
    /// The file holds a value the setting does not take: raw value and reason.
    Invalid,
    /// An invalid appearance value: the default is drawn (`기본값으로 그리는 중`).
    DrawnWithDefault,
    /// An invalid value of setting 11: it is off (`꺼짐으로 다룸`).
    TreatedAsOff,
    /// Setting 11 is on (`AI 조작 · 승인 없이 진행(설정 11)`).
    WithoutApproval,
    /// A value the user typed or chose was not taken: the reason.
    Refused,
    /// A write of the key runs or waits (`저장 중`).
    Writing,
    /// The last write of the key did not store it (`저장하지 못함: {원인}`).
    NotStored,
    /// The path was not checked yet (`찾는 중`).
    PathChecking,
    /// The path cannot be used (`쓸 수 없음(이유)`).
    PathUnavailable,
    /// The note of a path item (`다음에 띄우는 에이전트부터 적용`).
    NextAgent,
}

impl ItemLineKind {
    /// The icon drawn beside the line's text (`ux.md` 3: icon and words) [ours].
    pub const fn icon(self) -> Icon {
        match self {
            ItemLineKind::Invalid
            | ItemLineKind::PathUnavailable
            | ItemLineKind::WithoutApproval => Icon::Warning,
            ItemLineKind::DrawnWithDefault
            | ItemLineKind::TreatedAsOff
            | ItemLineKind::NextAgent => Icon::Info,
            ItemLineKind::Refused | ItemLineKind::NotStored => Icon::Error,
            ItemLineKind::Writing | ItemLineKind::PathChecking => Icon::Refresh,
        }
    }
}

/// A line of an item as drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemLine {
    pub kind: ItemLineKind,
    pub text: SharedString,
}

impl ItemLine {
    pub fn new(kind: ItemLineKind, text: impl Into<SharedString>) -> ItemLine {
        ItemLine {
            kind,
            text: text.into(),
        }
    }
}

/// The list `이 버전이 모르는 설정` as drawn: a virtual list of fixed-height rows (PF-2).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UnknownListFrame {
    /// How many keys the snapshot holds.
    pub count: usize,
    /// How many rows the last render built.
    pub constructed: usize,
    /// The rows the last render built, in order.
    pub rows: Vec<UnknownRowFrame>,
}

/// A row of the list `이 버전이 모르는 설정` as drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownRowFrame {
    /// The position of the key in the snapshot's `unknown`.
    pub index: usize,
    pub key: SharedString,
    pub raw: SharedString,
}
