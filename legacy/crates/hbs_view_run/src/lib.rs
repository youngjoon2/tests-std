//! Explicit MCP mock controls. All execution policy belongs to the supplied model.
mod panel;
mod presentation;
mod result_panel;
mod result_text;
use gpui::{App, AppContext, Entity, Window};
use hbs_project::{run_control::RunControlService, workspace::Workspace};
use hbs_ui::UiAppearance;
pub use panel::RunPanel;

/// Assembly owns both services for this window. Install application keymaps, then
/// `hbs_ui::install_text_input_keymap`, before constructing the window.
pub fn create(
    workspace: Entity<Workspace>,
    control: Entity<RunControlService>,
    appearance: Entity<UiAppearance>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<RunPanel> {
    cx.new(|cx| RunPanel::new(workspace, control, appearance, window, cx))
}

#[cfg(test)]
mod tests;
