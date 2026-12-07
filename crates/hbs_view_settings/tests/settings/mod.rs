//! The settings view's behaviour: the case list of `hbs_view_settings.md` ("사례 목록",
//! 49.12), written as tests by package S2-G6 over `crate::support` and the settings fixtures of
//! contract 27 (`hbs_workspace::fixtures`).
//!
//! The expected frames are written by hand from `hbs_view_settings.md` 49.4 to 49.7 and
//! `ux.md` 11 (plan G-15): every word in them is a literal, never the output of the crate's text
//! functions. The parser's message of a broken file is compared for being non-empty only
//! (plan 7.3 item 7).
//!
//! The tests drive the window as a user does, through the gpui test platform: `Tab` and
//! `Shift+Tab` in the order of 49.3 item 4, `Enter` on a button, text pasted from the
//! clipboard, keys. Two things a key cannot do are reached through gpui's public API: the
//! kit's widgets are found as gpui makes them (`observe_new`), to hand a field a Hangul
//! composition as an input method does; and a step of the executor runs one task, to see the
//! frame between the end of a read and the answer about a path.
//!
//! - `files`: the frame of each fixture snapshot, of a missing file and before the first read.
//! - `unusable`: a file that cannot be used (unreadable, too large, no folder).
//! - `writes`: every write case through a control, `저장 중`, a failed write and its second
//!   cause, refused values, the ends of `-` and `+`, the window's appearance and the theme the
//!   frame records (49.17, package S2-RF-G).
//! - `disk`: a file changed on disk and `다시 읽기`, the read when the window opens.
//! - `search`, `keys`, `unknown`, `cost`: 49.8, 49.9, 49.7 and 49.3 item 5.
//! - `kit`: the kit's refusals and failed paints in the fields as events for a notice (49.16,
//!   package S2-RF-G).
//! - `document`: the evidence tests of the tables of `hbs_view_settings.md` (S2-CG decisions
//!   13).
//! - `safety`: the safety button `안전 상태로` under the status bar's condition (package
//!   FX-SAFE3).
//! - `approval`: setting 11, its toggle and its lines, and the input check of the appearance
//!   fields that the AI operation `set_setting` calls (package AIC-S).

mod approval;
mod cost;
mod disk;
mod document;
mod files;
mod keyboard;
mod keys;
mod kit;
mod safety;
mod search;
mod unknown;
mod unusable;
mod writes;

use std::cell::RefCell;
use std::fs::{File, OpenOptions};
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;
use std::rc::Rc;

use gpui::{
    ClipboardItem, Context, Entity, Focusable, KeyDownEvent, Keystroke, PlatformInput,
    Subscription, TestAppContext,
};
use hbs_ui::TextInput;
use hbs_ui::combobox::ComboBox;
use hbs_view_settings::{
    BannerButton, BannerFrame, BannerKind, FieldFrame, ItemButton, ItemButtonFrame, ItemFrame,
    ItemLine, ItemLineKind, SETTINGS_CATEGORIES, SETTINGS_ITEMS, SettingsCategory, SettingsControl,
    settings_item,
};
use hbs_workspace::{SettingKey, SettingsFile};

use crate::support::SettingsHarness;

/// The note of every path item.
pub const NEXT: &str = "다음에 띄우는 에이전트부터 적용";
/// A control or a button while the file was not read yet.
pub const OFF_PENDING: &str = "쓸 수 없음(찾는 중)";
/// A control or a button while the file cannot be used.
pub const OFF_FILE: &str = "쓸 수 없음(설정 파일 오류)";
/// `기본값으로` of a setting that is empty.
pub const OFF_EMPTY: &str = "쓸 수 없음(비었음)";

/// The kit's widgets the views of one application make, in the order gpui makes them.
pub struct Widgets {
    inputs: Rc<RefCell<Vec<Entity<TextInput>>>>,
    combos: Rc<RefCell<Vec<Entity<ComboBox>>>>,
    _subscriptions: [Subscription; 2],
}

impl Widgets {
    /// Watches every text input and combo box made from now on. Call it before the harness.
    pub fn watch(cx: &mut TestAppContext) -> Widgets {
        let inputs = Rc::new(RefCell::new(Vec::new()));
        let combos = Rc::new(RefCell::new(Vec::new()));
        let subscriptions = cx.update(|cx| {
            let seen = Rc::clone(&inputs);
            let a = cx.observe_new(move |_: &mut TextInput, _, cx: &mut Context<TextInput>| {
                seen.borrow_mut().push(cx.entity())
            });
            let seen = Rc::clone(&combos);
            let b = cx.observe_new(move |_: &mut ComboBox, _, cx: &mut Context<ComboBox>| {
                seen.borrow_mut().push(cx.entity())
            });
            [a, b]
        });
        Widgets {
            inputs,
            combos,
            _subscriptions: subscriptions,
        }
    }

    /// The text input that has focus; panics when focus is on none.
    pub fn focused(&self, h: &mut SettingsHarness) -> Entity<TextInput> {
        let inputs = self.inputs.borrow().clone();
        h.cx.update(|window, cx| {
            inputs
                .into_iter()
                .find(|input| input.read(cx).focus_handle(cx).is_focused(window))
        })
        .unwrap_or_else(|| panic!("no text input has focus"))
    }

    /// Whether a text input has focus.
    pub fn any_focused(&self, h: &mut SettingsHarness) -> bool {
        let inputs = self.inputs.borrow().clone();
        h.cx.update(|window, cx| {
            inputs
                .iter()
                .any(|input| input.read(cx).focus_handle(cx).is_focused(window))
        })
    }

    /// The search field: the input whose handle is the view's (49.3 item 4).
    pub fn search(&self, h: &mut SettingsHarness) -> Entity<TextInput> {
        let handle = h.view_focus();
        let inputs = self.inputs.borrow().clone();
        h.cx.update(|_, cx| {
            inputs
                .into_iter()
                .find(|input| input.read(cx).focus_handle(cx) == handle)
        })
        .unwrap_or_else(|| panic!("no text input has the view's handle"))
    }

    /// Language uses the editable combo box.
    pub fn combo(&self) -> Entity<ComboBox> {
        let combos = self.combos.borrow();
        assert_eq!(combos.len(), 1, "language has one combo box");
        combos[0].clone()
    }

    /// Whether the language list is open.
    pub fn list_open(&self, h: &mut SettingsHarness) -> bool {
        let combo = self.combo();
        h.read(|_, cx| combo.read(cx).is_open())
    }
}

/// Sends one keystroke as the platform does and draws a frame, without running any pending
/// work before or after: a read or a write that waits stays waiting.
pub fn key_now(h: &mut SettingsHarness, keystroke: &'static str) -> bool {
    let keystroke = Keystroke::parse(keystroke).unwrap();
    let propagated = h.cx.update(|window, cx| {
        window
            .dispatch_event(
                PlatformInput::KeyDown(KeyDownEvent {
                    keystroke,
                    is_held: false,
                    prefer_character_input: false,
                }),
                cx,
            )
            .propagate
    });
    h.draw_now();
    propagated
}

/// Runs the executor one task at a time until the first read of the file ended, then draws a
/// frame: the answers about the paths the read found have not come yet.
pub fn read_ended(h: &mut SettingsHarness) {
    for _ in 0..10_000 {
        if h.snapshot().file != SettingsFile::NotRead {
            h.draw_now();
            return;
        }
        assert!(
            h.cx.executor().tick(),
            "nothing runs and the file was not read"
        );
    }
    panic!("the first read did not end");
}

/// Chooses `category` with its button: from the search field, `Tab` to it and `Enter`. `press`
/// sends a key ([`SettingsHarness::key`] or [`key_now`]).
pub fn choose_with(
    h: &mut SettingsHarness,
    category: SettingsCategory,
    press: fn(&mut SettingsHarness, &'static str) -> bool,
) {
    let search = h.view_focus();
    h.cx.update(|window, cx| window.focus(&search, cx));
    let place = SETTINGS_CATEGORIES
        .iter()
        .position(|(listed, _)| *listed == category)
        .unwrap_or(0);
    for _ in 0..=place {
        press(h, "tab");
    }
    press(h, "enter");
}

/// Chooses `category` and lets pending work run.
pub fn choose(h: &mut SettingsHarness, category: SettingsCategory) {
    choose_with(h, category, SettingsHarness::key);
}

/// The items of `category` as the last frame drew them, after choosing it.
pub fn items_of(h: &mut SettingsHarness, category: SettingsCategory) -> Vec<ItemFrame> {
    choose(h, category);
    h.frame().items
}

/// The drawn item of `key` in the last frame; panics when it is not drawn.
pub fn item(h: &mut SettingsHarness, key: SettingKey) -> ItemFrame {
    h.frame()
        .items
        .into_iter()
        .find(|item| item.key == key)
        .unwrap_or_else(|| panic!("{key:?} is not drawn"))
}

/// A part of an item that takes focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Control,
    StepDown,
    StepUp,
    Reset,
}

/// Tab stops of an item: its control and its buttons (49.3 item 4).
fn stops_of(control: SettingsControl) -> usize {
    match control {
        SettingsControl::FontSize => 4,
        SettingsControl::Depth => 5,
        SettingsControl::Mode => 4,
        SettingsControl::Language | SettingsControl::Toggle => 2,
        // The field, [찾아보기…] (package UXR-W3N) and the reset.
        SettingsControl::Path => 3,
    }
}

/// Puts focus on a part of the item of `key` the way a user does: its category is chosen,
/// then from the search field `Tab` through the categories and the items before it.
pub fn focus_part(h: &mut SettingsHarness, key: SettingKey, part: Part) {
    let item = settings_item(key);
    choose(h, item.category);
    let search = h.view_focus();
    h.focus(&search);
    // The categories' buttons (the third, 키보드, came with contract change KEY-C).
    let mut stops = SETTINGS_CATEGORIES.len();
    for other in SETTINGS_ITEMS
        .iter()
        .filter(|other| other.category == item.category)
    {
        if other.key == key {
            break;
        }
        stops += stops_of(other.control);
    }
    stops += match part {
        Part::Control if item.control == SettingsControl::FontSize => 2,
        Part::Control | Part::StepDown => 1,
        Part::StepUp => 3,
        Part::Reset => stops_of(item.control),
    };
    for _ in 0..stops {
        h.key("tab");
    }
}

/// Replaces the text of the field that has focus: all of it selected, then the text pasted
/// from the clipboard (or deleted for an empty text). Nothing is sent.
pub fn put(h: &mut SettingsHarness, text: &str) {
    h.keys("ctrl-a");
    if text.is_empty() {
        h.keys("backspace");
    } else {
        h.cx.write_to_clipboard(ClipboardItem::new_string(text.to_owned()));
        h.keys("ctrl-v");
    }
}

/// Puts `text` into the control of `key` and presses `Enter`.
pub fn enter(h: &mut SettingsHarness, key: SettingKey, text: &str) {
    if key == SettingKey::ThemeMode {
        if text.is_empty() {
            press(h, key, Part::Reset);
        } else {
            let index = ["dark", "light", "system"]
                .iter()
                .position(|&word| word == text)
                .unwrap();
            choose_segment(h, key, index);
        }
        return;
    }
    focus_part(h, key, Part::Control);
    put(h, text);
    h.key("enter");
}

/// Tabs to one of the visible choices and activates it.
pub fn choose_segment(h: &mut SettingsHarness, key: SettingKey, index: usize) {
    focus_part(h, key, Part::Control);
    for _ in 0..index {
        h.key("tab");
    }
    h.key("enter");
}

/// Presses a button of the item of `key` with `Enter`.
pub fn press(h: &mut SettingsHarness, key: SettingKey, part: Part) {
    focus_part(h, key, part);
    h.key("enter");
}

/// Presses the last button of the window, a banner's: from the search field, `Shift+Tab`.
pub fn press_banner_button(h: &mut SettingsHarness) {
    let search = h.view_focus();
    h.focus(&search);
    h.key("shift-tab");
    h.key("enter");
}

/// A file held open by the test and shared with nobody: every other open fails until dropped.
pub struct Locked {
    _file: File,
}

/// Locks the file at `path` (a sharing violation for every other open).
pub fn lock_file(path: &Path) -> Locked {
    match OpenOptions::new().read(true).share_mode(0).open(path) {
        Ok(file) => Locked { _file: file },
        Err(error) => panic!("locking {} failed: {error}", path.display()),
    }
}

pub fn text(text: &str) -> FieldFrame {
    FieldFrame::Text(text.to_owned().into())
}

pub fn empty(placeholder: Option<&str>) -> FieldFrame {
    FieldFrame::Empty {
        placeholder: placeholder.map(|text| text.to_owned().into()),
    }
}

pub fn line(kind: ItemLineKind, text: &str) -> ItemLine {
    ItemLine::new(kind, text.to_owned())
}

fn button(button: ItemButton, disabled: Option<&str>) -> ItemButtonFrame {
    ItemButtonFrame {
        button,
        disabled: disabled.map(|text| text.to_owned().into()),
    }
}

/// The theme mode's item.
pub fn language_item(
    field: FieldFrame,
    disabled: Option<&str>,
    reset: Option<&str>,
    lines: Vec<ItemLine>,
) -> ItemFrame {
    ItemFrame {
        key: SettingKey::Language,
        control: SettingsControl::Language,
        field,
        disabled: disabled.map(|text| text.to_owned().into()),
        buttons: vec![button(ItemButton::Reset, reset)],
        lines,
    }
}

pub fn mode_item(
    field: FieldFrame,
    disabled: Option<&str>,
    reset: Option<&str>,
    lines: Vec<ItemLine>,
) -> ItemFrame {
    ItemFrame {
        key: SettingKey::ThemeMode,
        control: SettingsControl::Mode,
        field,
        disabled: disabled.map(|text| text.to_owned().into()),
        buttons: vec![button(ItemButton::Reset, reset)],
        lines,
    }
}

pub fn depth_item(
    field: FieldFrame,
    disabled: Option<&str>,
    reset: Option<&str>,
    lines: Vec<ItemLine>,
) -> ItemFrame {
    ItemFrame {
        key: SettingKey::ButtonDepth,
        control: SettingsControl::Depth,
        field,
        disabled: disabled.map(|text| text.to_owned().into()),
        buttons: vec![button(ItemButton::Reset, reset)],
        lines,
    }
}

/// A font size's item; `buttons` are why `-`, `+` and `기본값으로` are off.
pub fn size_item(
    key: SettingKey,
    field: FieldFrame,
    disabled: Option<&str>,
    buttons: [Option<&str>; 3],
    lines: Vec<ItemLine>,
) -> ItemFrame {
    let [down, up, reset] = buttons;
    ItemFrame {
        key,
        control: SettingsControl::FontSize,
        field,
        disabled: disabled.map(|text| text.to_owned().into()),
        buttons: vec![
            button(ItemButton::StepDown, down),
            button(ItemButton::StepUp, up),
            button(ItemButton::Reset, reset),
        ],
        lines,
    }
}

/// A path's item.
pub fn path_item(
    key: SettingKey,
    field: FieldFrame,
    disabled: Option<&str>,
    reset: Option<&str>,
    lines: Vec<ItemLine>,
) -> ItemFrame {
    ItemFrame {
        key,
        control: SettingsControl::Path,
        field,
        disabled: disabled.map(|text| text.to_owned().into()),
        buttons: vec![button(ItemButton::Reset, reset)],
        lines,
    }
}

/// The toggle of setting 11 in a state, with its text: the item's name, the same in both
/// states (the kit's toggle draws the state, package AIC-TGL).
pub fn toggle(on: bool) -> FieldFrame {
    FieldFrame::Toggle {
        on,
        text: "AI 조작을 승인 없이 진행".into(),
    }
}

/// The line of setting 11 while it is on: the words of the conversation panel's line under its
/// head (`ux.md` 3, package AIC-TGL).
pub const WITHOUT_APPROVAL: &str = "AI 조작 · 승인 없이 진행(설정 11)";

/// The item of setting 11: its toggle and `기본값으로`.
pub fn toggle_item(
    field: FieldFrame,
    disabled: Option<&str>,
    reset: Option<&str>,
    lines: Vec<ItemLine>,
) -> ItemFrame {
    ItemFrame {
        key: SettingKey::AgentOperationsWithoutApproval,
        control: SettingsControl::Toggle,
        field,
        disabled: disabled.map(|text| text.to_owned().into()),
        buttons: vec![button(ItemButton::Reset, reset)],
        lines,
    }
}

/// The item of setting 11 when the file does not hold it: off, nothing to reset.
pub fn toggle_unset() -> ItemFrame {
    toggle_item(toggle(false), None, Some(OFF_EMPTY), vec![])
}

/// The path keys in the order the window shows them.
pub const PATH_KEYS: [SettingKey; 5] = [
    SettingKey::ClaudePath,
    SettingKey::CodexNodePath,
    SettingKey::CodexEntryPath,
    SettingKey::CodexCliPath,
    SettingKey::CopilotPath,
];

/// A banner with one line.
pub fn banner(kind: BannerKind, text: &str, button: Option<BannerButton>) -> BannerFrame {
    BannerFrame {
        kind,
        text: text.to_owned().into(),
        detail: None,
        excerpt: None,
        button,
    }
}

/// The ten items of a file that cannot be used (49.5, `ux.md` 11): no value shown, every
/// control and button off with `쓸 수 없음(설정 파일 오류)`, a path `쓸 수 없음(설정 오류)`,
/// the toggle of setting 11 without a state.
pub fn unusable_items() -> Vec<ItemFrame> {
    let path_lines = || {
        vec![
            line(ItemLineKind::PathUnavailable, "쓸 수 없음(설정 오류)"),
            line(ItemLineKind::NextAgent, NEXT),
        ]
    };
    let mut items = vec![
        language_item(FieldFrame::Hidden, Some(OFF_FILE), Some(OFF_FILE), vec![]),
        mode_item(FieldFrame::Hidden, Some(OFF_FILE), Some(OFF_FILE), vec![]),
        depth_item(FieldFrame::Hidden, Some(OFF_FILE), Some(OFF_FILE), vec![]),
        size_item(
            SettingKey::UiFontSize,
            FieldFrame::Hidden,
            Some(OFF_FILE),
            [Some(OFF_FILE); 3],
            vec![],
        ),
        size_item(
            SettingKey::ContentFontSize,
            FieldFrame::Hidden,
            Some(OFF_FILE),
            [Some(OFF_FILE); 3],
            vec![],
        ),
    ];
    for key in PATH_KEYS {
        items.push(path_item(
            key,
            FieldFrame::Hidden,
            Some(OFF_FILE),
            Some(OFF_FILE),
            path_lines(),
        ));
    }
    items.push(toggle_item(
        FieldFrame::Hidden,
        Some(OFF_FILE),
        Some(OFF_FILE),
        vec![],
    ));
    items
}

/// The items of both categories as the window draws them, the category `모양` first.
pub fn all_items(h: &mut SettingsHarness) -> Vec<ItemFrame> {
    let mut items = items_of(h, SettingsCategory::Appearance);
    items.extend(items_of(h, SettingsCategory::Agents));
    items
}
