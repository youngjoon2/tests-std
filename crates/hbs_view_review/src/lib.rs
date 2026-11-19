//! Review marks are local UI state; only explicit confirmation submits an edit.
mod panel;
mod presentation;
mod text;

use gpui::{App, AppContext, Entity, KeyBinding, Window, actions};
use hbs_project::{conversation::ConversationService, workspace::Workspace};
use hbs_ui::UiAppearance;
pub use panel::ReviewPanel;

pub const CONTEXT: &str = "HbsReview";
actions!(hbs_review, [Accept, Reject, AcceptAll, RejectAll]);

/// Assembly calls this before the kit's input keymap, once per application.
pub fn install_keymap(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("alt-y", Accept, Some(CONTEXT)),
        KeyBinding::new("ctrl-alt-z", Reject, Some(CONTEXT)),
        KeyBinding::new("shift-alt-y", AcceptAll, Some(CONTEXT)),
        KeyBinding::new("shift-alt-z", RejectAll, Some(CONTEXT)),
    ]);
}

/// Register in the bottom region with this window's existing services.
pub fn create(
    workspace: Entity<Workspace>,
    conversation: Entity<ConversationService>,
    appearance: Entity<UiAppearance>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<ReviewPanel> {
    cx.new(|cx| ReviewPanel::new(workspace, conversation, appearance, window, cx))
}

#[cfg(test)]
mod tests;
