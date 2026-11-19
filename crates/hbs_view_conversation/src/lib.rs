//! Workspace conversation UI. Assembly owns the services and their lifetime.
mod details;
mod labels;
mod panel;
mod presentation;

use gpui::{App, AppContext, Entity, KeyBinding, Window, actions};
use hbs_project::{
    conversation::{ConversationService, launch::LaunchService},
    workspace::Workspace,
};
use hbs_ui::UiAppearance;
pub use panel::ConversationPanel;
use std::path::PathBuf;

pub const CONTEXT: &str = "HbsConversation";
actions!(hbs_conversation, [AllowOnce, RejectOnce]);

/// Call with other application keymaps, before install_text_input_keymap.
/// Constructors and render never install bindings.
pub fn install_keymap(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("shift-alt-a", AllowOnce, Some(CONTEXT)),
        KeyBinding::new("shift-alt-x", RejectOnce, Some(CONTEXT)),
    ]);
}

pub fn create(
    workspace: Entity<Workspace>,
    conversation: Entity<ConversationService>,
    launch: Entity<LaunchService>,
    knowledge_executable: PathBuf,
    appearance: Entity<UiAppearance>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<ConversationPanel> {
    cx.new(|cx| {
        ConversationPanel::new(
            workspace,
            conversation,
            launch,
            knowledge_executable,
            appearance,
            window,
            cx,
        )
    })
}

#[cfg(test)]
mod tests;
