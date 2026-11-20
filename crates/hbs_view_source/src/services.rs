//! The model entities a source view works with (S2-CG plan 5.3; G-14: row c2 adds
//! `with_analysis` without breaking a caller).

use gpui::Entity;
use hbs_workspace::{Documents, Navigator};

/// The workspace services a [`SourceView`](crate::SourceView) uses. The assembly makes one and
/// gives a clone to every view; the fields are private so that a later row can add a service
/// with a builder method.
#[derive(Clone)]
pub struct SourceServices {
    documents: Entity<Documents>,
    // Part 2 (plan 5.3 item 13): the view reports the caret's line to the shared selection.
    // The view of part 1 does not use it.
    _navigator: Entity<Navigator>,
}

impl SourceServices {
    /// The services of part 1: the documents and the shared selection of one workspace.
    pub fn new(documents: Entity<Documents>, navigator: Entity<Navigator>) -> Self {
        SourceServices {
            documents,
            _navigator: navigator,
        }
    }

    /// The documents service the view edits through.
    pub(crate) fn documents(&self) -> &Entity<Documents> {
        &self.documents
    }
}
