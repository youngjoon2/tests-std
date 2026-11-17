// GPUI action binding APIs: zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/examples/on_window_close_quit.rs (Apache-2.0). See ../NOTICE.md.
use gpui::{App, KeyBinding, actions};
actions!(hbs_shell, [NextRegion, PreviousRegion, OpenMenu]);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellAction {
    NextRegion,
    PreviousRegion,
    OpenMenu,
}
/// All shell bindings, fixed in code. Unmodified reserved keys have no action.
pub const KEYMAP: [(&str, ShellAction); 3] = [
    ("ctrl-alt-right", ShellAction::NextRegion),
    ("ctrl-alt-left", ShellAction::PreviousRegion),
    ("ctrl-alt-m", ShellAction::OpenMenu),
];
pub const RESERVED_KEYS: [&str; 5] = ["f5", "f6", "f9", "f10", "f11"];
pub fn install_keymap(cx: &mut App) {
    cx.bind_keys(KEYMAP.map(|(key, action)| match action {
        ShellAction::NextRegion => KeyBinding::new(key, NextRegion, Some("Shell")),
        ShellAction::PreviousRegion => KeyBinding::new(key, PreviousRegion, Some("Shell")),
        ShellAction::OpenMenu => KeyBinding::new(key, OpenMenu, Some("Shell")),
    }));
}
