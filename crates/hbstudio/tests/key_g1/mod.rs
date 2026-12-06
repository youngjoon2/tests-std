//! Package KEY-G1 (contract change KEY-C; `hbstudio.md` KEY-C 8 and 9, ACC-7.19, ACC-7.20): the
//! catalog against the hand copy of the key tables, the apply function and its refusals, the key
//! file read at the start, the locked key in its four cases, and the bench rerun confirmation.

mod apply;
mod catalog;
mod locked;
mod rerun;
mod welcome;

use std::sync::Arc;

use gpui::{App, Keystroke, OperatingSystem};
use hbs_keymap::{EffectiveTable, KeyContext};

use crate::support::{AppHarness, ScratchApp};

/// The app started over `scratch` with `key_file` as its user key file (none when `None`), the
/// key file read and applied.
pub(crate) fn launch_with(
    cx: &gpui::TestAppContext,
    scratch: &ScratchApp,
    key_file: Option<&[u8]>,
) -> AppHarness {
    if let Some(bytes) = key_file {
        scratch.write(
            &scratch.folders().roaming.join(hbs_keymap::KEYMAP_FILE),
            bytes,
        );
    }
    let mut h = crate::start::launch(cx, scratch);
    h.settle();
    h
}

/// The default table of the app's catalog, with no user layer.
pub(crate) fn default_table() -> Arc<EffectiveTable> {
    let keys = hbstudio::key_catalog().unwrap();
    Arc::new(hbs_keymap::effective(&keys.catalog, None))
}

/// The gpui key context predicate of a context name, as the shell writes it.
pub(crate) fn predicate(context: &str) -> &'static str {
    hbs_shell::context_predicate(KeyContext::from_name(context).unwrap())
}

/// The gpui keystrokes of `keys` written in the canonical spelling.
pub(crate) fn strokes(keys: &str) -> Vec<Keystroke> {
    keys.split(' ')
        .map(|stroke| Keystroke::parse_with_os(stroke, OperatingSystem::Windows).unwrap())
        .collect()
}

/// Every binding registered now that is no `NoAction`, as `(keystrokes, action, context)`; a
/// command's action is written `run <id>`, an editor action's `editor <id>`.
pub(crate) fn app_bindings(cx: &App) -> Vec<(Vec<Keystroke>, String, String)> {
    let keymap = cx.key_bindings();
    let keymap = keymap.borrow();
    keymap
        .bindings()
        .filter(|binding| !gpui::is_no_action(binding.action()))
        .map(|binding| {
            let any = binding.action().as_any();
            let action = match (
                any.downcast_ref::<hbs_shell::RunCommand>(),
                any.downcast_ref::<hbs_ui::editor::RunEditorAction>(),
            ) {
                (Some(command), _) => format!("run {}", command.id),
                (_, Some(editor)) => format!(
                    "editor {}",
                    hbs_ui::editor::editor_action_id(editor.action).unwrap_or("(no id)")
                ),
                _ => binding.action().name().to_owned(),
            };
            (
                binding
                    .keystrokes()
                    .iter()
                    .map(|key| key.inner().clone())
                    .collect(),
                action,
                binding
                    .predicate()
                    .map(|p| p.to_string())
                    .unwrap_or_default(),
            )
        })
        .collect()
}
