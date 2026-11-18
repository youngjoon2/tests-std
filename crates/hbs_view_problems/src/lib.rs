//! Separate, revision-bound Studio and hilbench inspection lists.
mod panel;
mod presentation;

use gpui::{App, AppContext, Entity, Window};
use hbs_project::workspace::Workspace;
use hbs_ui::UiAppearance;
pub use panel::ProblemsPanel;

/// Register in `Region::Bottom`, capturing the shared Workspace and UiAppearance:
/// `Panel::new("problems", "검사", Region::Bottom, move |window, cx| create(workspace.clone(), appearance.clone(), window, cx))`.
///
/// Assembly opens the project's RunService, obtains `inspections(cx)`, and forwards
/// each knowledge publication (including None) through `set_knowledge` before users
/// inspect. This view only obtains that existing service, tracks visible CSVs and
/// untracks closed documents. It creates no session, knowledge provider or settings.
/// Install all application keymaps, then `hbs_ui::install_text_input_keymap`, before
/// creating the window. This panel installs no key bindings.
pub fn create(
    workspace: Entity<Workspace>,
    appearance: Entity<UiAppearance>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<ProblemsPanel> {
    cx.new(|cx| ProblemsPanel::new(workspace, appearance, window, cx))
}

#[cfg(test)]
mod tests;
