//! What the settings view drew: the frame record (S2-CG plan 7.3; plan G-5). It is the
//! record of the last render, kept by the view; it is not a reading of the screen.

use std::sync::Arc;

use gpui::SharedString;
use hbs_ui::icons::Icon;
use hbs_ui::theme::Theme;
use hbs_workspace::SettingKey;

use crate::items::{SettingsCategory, SettingsControl};
use crate::keys::{KeyCommand, KeyRow, in_language};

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
    /// The key editor, when the category 키보드 is drawn (contract change KEY-C, package
    /// KEY-G2).
    pub keys: Option<KeyEditorFrame>,
}

/// What a banner of the key editor says (`ux.md` 3 「키의 낱말」, 파일과 적용).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeyBannerKind {
    /// No read of the key file has ended: `찾는 중`.
    NotRead,
    /// The user layer is not applied because of the file: `쓸 수 없음(키 파일 오류) · {이유}`, or
    /// the folders are not known.
    FileNotUsable,
    /// The file changed on disk: `디스크의 키 파일이 바뀜` and `다시 읽기`.
    ChangedOnDisk,
    /// The apply function refused the table the file built: `키를 적용하지 못함: {원인}`.
    NotApplied,
    /// The last write did not store its rows: `저장하지 못함: {원인}`.
    NotStored,
    /// A write runs: `저장 중`.
    Writing,
}

impl KeyBannerKind {
    /// The icon beside the banner's text [ours].
    pub const fn icon(self) -> Icon {
        match self {
            KeyBannerKind::NotRead | KeyBannerKind::Writing => Icon::Refresh,
            KeyBannerKind::FileNotUsable | KeyBannerKind::NotApplied | KeyBannerKind::NotStored => {
                Icon::Error
            }
            KeyBannerKind::ChangedOnDisk => Icon::Warning,
        }
    }
}

/// A banner of the key editor as drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyBannerFrame {
    pub kind: KeyBannerKind,
    pub text: SharedString,
    /// `다시 읽기` on a changed file.
    pub button: Option<BannerButton>,
}

/// A button of the key editor as drawn, with why it is off (`쓸 수 없음(이유)`, `잠긴 키`, …).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyButtonFrame {
    pub button: KeyButton,
    pub disabled: Option<SharedString>,
}

/// The buttons of the key editor (`ux.md` 11): the four of the selected row, then the category
/// head's two, then the two filters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeyButton {
    Row(KeyCommand),
    /// [모두 기본값으로]: the question, its default answer `취소`.
    ResetAll,
    /// [키 파일 열기].
    OpenFile,
    /// [키로 찾기]: on, the search field takes the keys pressed.
    SearchByKeys,
    /// [충돌만] (`Alt+C`).
    ConflictsOnly,
}

/// The recording window as drawn (`ux.md` 11 「녹화」).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecorderFrame {
    /// The action the keys are for, its title.
    pub action: SharedString,
    /// What the recording field shows: the keys pressed (`Ctrl+K Ctrl+R`), `잠긴 키` after the
    /// locked key, empty before a key.
    pub shown: SharedString,
    /// The text of [받기]: `받기`, or `그래도 묶기` when the keys conflict.
    pub accept: SharedString,
    /// Why [받기] is off; `None` when it is on.
    pub refused: Option<SharedString>,
    /// The rows the keys conflict with: the conflict's word, the action, the keys, the context,
    /// the source.
    pub conflicts: Vec<SharedString>,
    /// The info lines (`ux.md` 3, 키 편집기의 정보 줄) and a key not taken (`키가 둘보다 많음`).
    pub lines: Vec<SharedString>,
    /// Where the focus is in the window.
    pub focus: RecorderFocus,
}

/// The three places of the recording window's focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RecorderFocus {
    Field,
    Accept,
    Cancel,
}

/// The key editor as prepared for the last render (`ux.md` 11 「키보드 범주」). The rows are
/// shared, not copied, by each render.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyEditorFrame {
    pub banners: Vec<KeyBannerFrame>,
    /// Every row, in its order.
    pub rows: Arc<[KeyRow]>,
    /// The places in `rows` of the rows the filters keep, in order: the list's rows.
    pub visible: Arc<[usize]>,
    /// The selected row, a place in `visible`.
    pub selected: Option<usize>,
    /// The keys searched while [키로 찾기] is on (empty before a key); `None` while it is off.
    pub by_keys: Option<SharedString>,
    pub conflicts_only: bool,
    /// The buttons in the order of [`KeyButton`]: the row's four (off without a selection), the
    /// head's two, the filters' two.
    pub buttons: Vec<KeyButtonFrame>,
    /// The lines under the row's buttons: `이 동작에 키가 남지 않음` before a removal that leaves
    /// the action without a key.
    pub lines: Vec<SharedString>,
    pub recorder: Option<RecorderFrame>,
    /// The question of [모두 기본값으로] is shown.
    pub question: bool,
    /// The language the rows are drawn in.
    pub language: hbs_ui::UiLanguage,
}

/// A row of the key editor in the window's language, for a reader of the frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyRowFrame {
    pub action: SharedString,
    pub id: SharedString,
    pub keys: SharedString,
    pub context: SharedString,
    pub source: Option<SharedString>,
    pub states: Vec<SharedString>,
}

impl KeyEditorFrame {
    /// The list's rows in the window's language.
    pub fn shown_rows(&self) -> Vec<KeyRowFrame> {
        self.visible
            .iter()
            .filter_map(|place| self.rows.get(*place))
            .map(|row| KeyRowFrame {
                action: in_language(&row.title, self.language).clone(),
                id: row.id.clone(),
                keys: row.keys_text.clone(),
                context: row.context_text.clone(),
                source: row
                    .source
                    .map(|source| crate::keys::source_word(source).text(self.language).into()),
                states: row
                    .states
                    .iter()
                    .map(|state| in_language(&state.text, self.language).clone())
                    .collect(),
            })
            .collect()
    }

    /// The button `button` as drawn.
    pub fn button(&self, button: KeyButton) -> Option<&KeyButtonFrame> {
        self.buttons.iter().find(|frame| frame.button == button)
    }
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
