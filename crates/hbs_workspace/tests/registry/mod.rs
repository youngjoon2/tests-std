//! The registry supply (contract 27 row b, part 2 of the service; `hbs_workspace.md` 27.30
//! and the case list of 27.36), package S2-G8. The N lane's folders are read from copies in a
//! scratch folder (`support`); the registries are compared with the hand-made ones of
//! `hbs_catalog::fixtures`.
//!
//! - `places`: what each folder gives: the product place alone, the example and the demo
//!   project, a folder below a project, a project without a pack folder, a broken manifest.
//! - `project_file`: a project file that cannot be used builds without the project.
//! - `rebuild`: when the supply builds again and when it gives a new generation, the merged
//!   requests, `Loading` and its `previous`, a result for a folder that is no longer open.
//! - `drivers`: the channels and identity fields of each bench driver's descriptor (FX-WIZ2).

mod drivers;
mod places;
mod project_file;
mod rebuild;

use std::path::Path;

use gpui::TestAppContext;
use hbs_text::{ByteRange, Patch};
use hbs_workspace::{DocumentId, EditMerge, RegistryEvent, RegistryReady, RegistryState};

use crate::support::Services;

/// The published registry; the state must be `Ready`.
fn ready(services: &Services, cx: &mut TestAppContext) -> RegistryReady {
    let state = services
        .registries
        .read_with(cx, |registries, _| registries.state());
    match &*state {
        RegistryState::Ready(ready) => ready.clone(),
        other => panic!("the registry is not ready: {other:?}"),
    }
}

/// Opens `root` as the folder and lets every scan and build end.
fn open_folder(services: &Services, root: &Path, cx: &mut TestAppContext) {
    let opened = services
        .project
        .update(cx, |project, cx| project.open_folder(root, cx));
    assert_eq!(opened, Ok(()));
    cx.run_until_parked();
}

/// The states the events carried, in order.
fn states(events: Vec<RegistryEvent>) -> Vec<RegistryState> {
    events
        .into_iter()
        .map(|RegistryEvent::Changed(state)| (*state).clone())
        .collect()
}

/// Opens the file at `path` as a document and lets the read end.
fn open_document(services: &Services, path: &Path, cx: &mut TestAppContext) -> DocumentId {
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

/// Adds `text` at the end of document `id`, saves it and lets the save and what follows end.
fn append_and_save(services: &Services, id: DocumentId, text: &str, cx: &mut TestAppContext) {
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
    assert!(edited.is_ok(), "{edited:?}");
    let saved = services
        .documents
        .update(cx, |documents, cx| documents.save(id, cx));
    assert!(saved.is_ok(), "{saved:?}");
    cx.run_until_parked();
    let saved = services
        .documents
        .read_with(cx, |documents, _| documents.snapshot(id));
    assert_eq!(saved.map(|snapshot| snapshot.dirty), Some(false));
}
