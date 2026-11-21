//! The model entities a source view works with (S2-CG plan 5.3; G-14: row c2 adds
//! `with_analysis` without breaking a caller).

use gpui::Entity;
use hbs_workspace::{Analysis, Documents, Navigator};

/// The workspace services a [`SourceView`](crate::SourceView) and an
/// [`OutlineView`](crate::OutlineView) use. The assembly makes one and gives a clone to every
/// view; the fields are private so that a later row can add a service with a builder method.
#[derive(Clone)]
pub struct SourceServices {
    documents: Entity<Documents>,
    /// The shared selection: the view reports its caret's line to it and the outline follows
    /// it (`hbs_view_source.md` 9.7, 9.8).
    navigator: Entity<Navigator>,
    /// The analysis whose tokens, findings, completions and outline the views show; `None`:
    /// views without language help (`hbs_view_source.md` 9.2).
    analysis: Option<Entity<Analysis>>,
}

impl SourceServices {
    /// The services of part 1: the documents and the shared selection of one workspace,
    /// without the analysis service.
    pub fn new(documents: Entity<Documents>, navigator: Entity<Navigator>) -> Self {
        SourceServices {
            documents,
            navigator,
            analysis: None,
        }
    }

    /// The same services with the analysis service of the same workspace (contract row c2;
    /// `hbs_view_source.md` 9.2): the views built with them show its tokens, findings,
    /// completions and outline. A second call replaces the service of the first.
    pub fn with_analysis(self, analysis: Entity<Analysis>) -> Self {
        SourceServices {
            analysis: Some(analysis),
            ..self
        }
    }

    /// The documents service the view edits through.
    pub(crate) fn documents(&self) -> &Entity<Documents> {
        &self.documents
    }

    /// The shared selection and navigation requests.
    pub(crate) fn navigator(&self) -> &Entity<Navigator> {
        &self.navigator
    }

    /// The analysis service; `None` for views without language help.
    pub(crate) fn analysis(&self) -> Option<&Entity<Analysis>> {
        self.analysis.as_ref()
    }
}
