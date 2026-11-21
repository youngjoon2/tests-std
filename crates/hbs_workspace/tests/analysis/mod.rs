//! The analysis of open documents (contract 27 row b, part 2 of the service: the text layer,
//! the key, the schedule, fixes and completion; `hbs_workspace.md` 27.31 to 27.34 and the case
//! list of 27.36), package S2-G8. What the registry and bench layers hold is part 3's (package
//! S2-G11, module `derived`): these tests do not look at it (S2-CG plan 10.2).
//!
//! - `text`: the text layer of each kind: the example test against `analysis_example().done`,
//!   a TOML document and one the parser refuses, a file of no kind and a TOML file without a
//!   name pattern, the oddities of TS-3 with their fixes applied.
//! - `schedule`: publication, `Stale`, the key and `now` against each input, dropped results,
//!   several documents, a closed document.
//! - `complete`: the completion table of contract 25, the packs of items, the refusals, one
//!   answer per request, the imports read from their saved bytes.

mod complete;
mod schedule;
mod text;

use std::path::Path;
use std::sync::Arc;

use gpui::TestAppContext;
use hbs_text::{ByteRange, Patch, Revision};
use hbs_workspace::{AnalysisEvent, DocumentAnalysis, DocumentId, EditMerge};

use crate::support::Services;

/// Opens the file at `path` as a document and lets the read and what follows end.
fn open(services: &Services, path: &Path, cx: &mut TestAppContext) -> DocumentId {
    let asked = services
        .documents
        .update(cx, |documents, cx| documents.open(path, cx));
    assert!(asked.is_ok(), "{asked:?}");
    cx.run_until_parked();
    let found = services.documents.read_with(cx, |documents, _| {
        documents.ids().into_iter().find(|id| {
            documents
                .snapshot(*id)
                .is_some_and(|snapshot| *snapshot.path == *path)
        })
    });
    match found {
        Some(id) => id,
        None => panic!("{} did not open", path.display()),
    }
}

/// The current revision of document `id`.
fn revision(services: &Services, id: DocumentId, cx: &mut TestAppContext) -> Revision {
    let snapshot = services
        .documents
        .read_with(cx, |documents, _| documents.snapshot(id));
    match snapshot {
        Some(snapshot) => snapshot.revision,
        None => panic!("the document is open"),
    }
}

/// The published analysis of `id`; there must be one.
fn published(
    services: &Services,
    id: DocumentId,
    cx: &mut TestAppContext,
) -> Arc<DocumentAnalysis> {
    let analysis = services
        .analysis
        .read_with(cx, |analysis, _| analysis.snapshot(id));
    match analysis {
        Some(analysis) => analysis,
        None => panic!("the document has a published analysis"),
    }
}

/// Types `text` at the end of document `id` as one edit, without letting anything run, and
/// answers the new revision.
fn type_at_end(
    services: &Services,
    id: DocumentId,
    text: &str,
    cx: &mut TestAppContext,
) -> Revision {
    let Some(snapshot) = services
        .documents
        .read_with(cx, |documents, _| documents.snapshot(id))
    else {
        panic!("the document is open");
    };
    let end = snapshot.text.as_bytes().len();
    let patch = Patch {
        range: ByteRange { start: end, end },
        text: text.to_owned(),
    };
    let edited = services.documents.update(cx, |documents, cx| {
        documents.edit(id, snapshot.revision, &[patch], EditMerge::NewStep, cx)
    });
    match edited {
        Ok(snapshot) => snapshot.revision,
        Err(error) => panic!("the edit is taken: {error:?}"),
    }
}

/// The `Updated` events, as their document and the revision of their key.
fn updated(events: &[AnalysisEvent]) -> Vec<(DocumentId, Revision)> {
    events
        .iter()
        .filter_map(|event| match event {
            AnalysisEvent::Updated { id, analysis } => Some((*id, analysis.key.revision)),
            _ => None,
        })
        .collect()
}
