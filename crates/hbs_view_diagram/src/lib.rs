//! Revision-bound Studio plan display. No execution semantics are inferred here.

mod drawing;
mod labels;
mod panel;
mod prepared;

pub use drawing::{DiagramFrame, DrawnRow, RowPaint};
pub use panel::{DIAGRAM_CONTEXT, DiagramPanel, DiagramState, KEYMAP, install_diagram_keymap};
pub use prepared::{DiagramRow, DiagramRowKind, Graphic, PreparedDiagram, prepare_analysis};

#[cfg(test)]
mod tests;
