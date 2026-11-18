//! Slot cards display the revision-bound plan; execution semantics stay in hbs_plan.
mod candidates;
mod drawing;
mod panel;
mod presentation;
mod preview;

pub use drawing::{DrawnRow, RowPaint, SlotFrame};
pub use panel::editing::{EditFrame, PreviewPhase};
pub use panel::{KEYMAP, SLOT_CONTEXT, STRUCTURE_KEYMAP, SlotPanel, SlotState, install_keymap};
pub use presentation::{PreparedSlots, SlotRowKind, VisibleSlots};

use gpui::{App, AppContext, Entity, Window};
use hbs_project::workspace::Workspace;
use hbs_ui::UiAppearance;

/// Composition supplies appearance; the panel never creates defaults or reads settings.
pub fn create(
    workspace: Entity<Workspace>,
    appearance: Entity<UiAppearance>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<SlotPanel> {
    cx.new(|cx| SlotPanel::new(workspace, appearance, window, cx))
}

#[cfg(test)]
mod tests;
