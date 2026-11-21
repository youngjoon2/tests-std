//! A test seam (contract row c2; S2-CG decisions 15; `hbs_view_source.md` 8): the widget of a
//! source view, so that the test harness can call the widget's input handler the way an input
//! method does (`mark`, `commit`, `unmark` of `tests/support`, in the form of the kit's
//! harness). The view hands out no widget, and gpui's test platform has no public input-method
//! entry; this function is the one way, and only tests can name it (`tools/README.md`,
//! "Fixture paths").

use gpui::Entity;
use hbs_ui::editor::DocumentEditor;

use crate::SourceView;

/// The kit's document editor inside `view`.
pub fn editor_of(view: &SourceView) -> Entity<DocumentEditor> {
    view.widget().clone()
}
