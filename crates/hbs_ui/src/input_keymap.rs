// NoAction/keymap API usage: https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/src/{keymap.rs,keymap/binding.rs,platform/keystroke.rs} (Apache-2.0).
// See ../NOTICE.md. T058 v2 decision 10 requires application bindings FIRST.
use crate::editor::{EDITOR_CONTEXT, EDITOR_KEYMAP, LANGUAGE_KEYMAP};
use gpui::{App, Global, KeyBinding, NoAction};
use std::collections::BTreeSet;

pub const TEXT_INPUT_CONTEXT: &str = "HbsTextInput";
pub const TEXT_INPUT_COMPOSING_CONTEXT: &str = "HbsTextInput && composing";
pub const TEXT_AREA_CONTEXT: &str = "HbsTextArea";
const AREA_EDIT_KEYS: [&str; 5] = [
    "shift-enter",
    "ctrl-home",
    "ctrl-end",
    "ctrl-shift-home",
    "ctrl-shift-end",
];
const EDIT_KEYS: [&str; 24] = [
    "enter",
    "escape",
    "left",
    "right",
    "up",
    "down",
    "home",
    "end",
    "backspace",
    "delete",
    "shift-left",
    "shift-right",
    "shift-up",
    "shift-down",
    "shift-home",
    "shift-end",
    "ctrl-a",
    "ctrl-c",
    "ctrl-x",
    "ctrl-v",
    "tab",
    "shift-tab",
    "shift-delete",
    "shift-insert",
];
struct Installed;
impl Global for Installed {}

/// Call once after ALL application's context-qualified bindings, before windows.
/// Later/context-free registrations violate the input contract; do not register
/// bindings from a view constructor or render. No OS input is consumed here.
pub fn install_text_input_keymap(cx: &mut App) -> Result<(), String> {
    if cx.has_global::<Installed>() {
        return Ok(());
    }
    let keymap = cx.key_bindings();
    let existing = keymap.borrow();
    if existing
        .bindings()
        .any(|binding| binding.predicate().is_none())
    {
        return Err("입력 보호 등록 전 앱 키 바인딩에 문맥이 필요합니다".to_owned());
    }
    let mut protected = BTreeSet::new();
    for binding in existing.bindings() {
        let mut prefix = String::new();
        for key in binding.keystrokes() {
            if !prefix.is_empty() {
                prefix.push(' ');
            }
            prefix.push_str(&key.unparse(cx.platform_info().os));
            protected.insert(prefix.clone());
        }
    }
    drop(existing);
    // Also protect complete multi-key bindings, so their first key does not
    // become pending input. Prefixes alone cannot disable a longer binding.
    let predicate =
        KeyBinding::new("enter", NoAction {}, Some(TEXT_INPUT_COMPOSING_CONTEXT)).predicate();
    let mut bindings = Vec::new();
    for keys in protected {
        let binding = KeyBinding::load(
            &keys,
            Box::new(NoAction {}),
            predicate.clone(),
            false,
            None,
            cx,
        )
        .map_err(|error| format!("입력 보호 키 등록 실패 ({keys}): {error}"))?;
        bindings.push(binding);
    }
    // Local editing belongs to the widget in both states; while marked its
    // listener delegates to native IME instead of stopping propagation.
    bindings
        .extend(EDIT_KEYS.map(|key| KeyBinding::new(key, NoAction {}, Some(TEXT_INPUT_CONTEXT))));
    bindings.extend(
        AREA_EDIT_KEYS.map(|key| KeyBinding::new(key, NoAction {}, Some(TEXT_AREA_CONTEXT))),
    );
    // Contract 46: the document editor's text carries `HbsTextInput HbsEditor`, so the keys
    // above protect it too; the other rows of its key table are protected in `HbsEditor`.
    // Contract 28 adds the language keys; the menu keys are all rows of the editor table.
    bindings.extend(
        EDITOR_KEYMAP
            .iter()
            .chain(LANGUAGE_KEYMAP.iter())
            .filter(|(key, _)| !EDIT_KEYS.contains(key))
            .map(|(key, _)| KeyBinding::new(key, NoAction {}, Some(EDITOR_CONTEXT))),
    );
    cx.bind_keys(bindings);
    cx.set_global(Installed);
    Ok(())
}
