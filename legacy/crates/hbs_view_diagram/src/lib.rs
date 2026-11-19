//! Revision-bound Studio plan display. No execution semantics are inferred here.

mod drawing;
mod labels;
mod panel;
mod prepared;

pub use drawing::{DiagramFrame, DrawnRow, RowPaint};
pub use panel::{DIAGRAM_CONTEXT, DiagramPanel, DiagramState, KEYMAP, install_diagram_keymap};
pub use prepared::{DiagramRow, DiagramRowKind, Graphic, PreparedDiagram, prepare_analysis};

/// Assemble the diagram with the window's shared appearance and visible document.
pub fn create(
    workspace: gpui::Entity<hbs_project::workspace::Workspace>,
    appearance: gpui::Entity<hbs_ui::UiAppearance>,
    window: &mut gpui::Window,
    cx: &mut gpui::App,
) -> gpui::Entity<DiagramPanel> {
    use gpui::AppContext;
    cx.new(|cx| DiagramPanel::for_workspace(workspace, appearance, window, cx))
}

#[cfg(test)]
mod tests;
