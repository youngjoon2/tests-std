//! Part 3 of contract 27 (`hbs_workspace.md` 27.30 to 27.33, the case list of 27.36 and the
//! readings of 27.40), package S2-G11: the registry and bench layers of the analysis, the
//! derived plan, the files read beside a document, the packs a document uses, the completion
//! with the context's profile, and the registry supply's new value when only its problems
//! changed.
//!
//! - `layers`: the registry and bench layers of a `.hbt` document against the error corpus and
//!   the example project, each reason a layer does not run, the plan only when all three ran,
//!   and a context change that makes the bench layer stale and then current again.
//! - `toml`: the registry layer of the TOML kinds: the decoder's findings with the name the
//!   command line gives, a document that is no tree, the bench layer that no TOML kind has.
//! - `beside`: the files read beside a document with their digests, read again only when the
//!   input generation changes, those open with unsaved edits, and their `Saved`.
//! - `packs`: the notes of the packs a document's `uses` and `call` lines use.
//! - `complete`: the cases of contract 25's table with the profile `ecu_a`, and the item that
//!   inserts the missing `uses` line in the same history step.
//! - `problems`: a build whose registry problems changed publishes a new value.
//! - `unicode`: a document whose path is not Unicode and that imports binds by neither layer,
//!   with the reason (package S2-RF-G, `hbs_workspace.md` 27.42 item 2).

mod beside;
mod complete;
mod layers;
mod packs;
mod problems;
mod toml;
mod unicode;

use std::path::Path;
use std::sync::Arc;

use gpui::TestAppContext;
use hbs_schema::Diagnostic;
use hbs_text::{ByteRange, Patch, Revision, TextDocument};
use hbs_workspace::{CheckLayer, DocumentAnalysis, DocumentId, EditMerge, Finding};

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

/// Opens the folder `root` in the project service and lets the scan and the registry build end.
fn open_folder(services: &Services, root: &Path, cx: &mut TestAppContext) {
    let opened = services
        .project
        .update(cx, |project, cx| project.open_folder(root, cx));
    assert_eq!(opened, Ok(()));
    cx.run_until_parked();
}

/// Sets the context's DUT profile to `dut` (no bench, no target) without letting anything run.
fn choose_profile(services: &Services, dut: Option<&Path>, cx: &mut TestAppContext) {
    services.context.update(cx, |context, cx| {
        context.set(dut.map(Arc::from), None, None, cx);
    });
}

/// Sets the context's DUT profile to `dut` and lets what follows end.
fn set_profile(services: &Services, dut: Option<&Path>, cx: &mut TestAppContext) {
    choose_profile(services, dut, cx);
    cx.run_until_parked();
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

/// The text of the open document `id`.
fn text_of(services: &Services, id: DocumentId, cx: &mut TestAppContext) -> Arc<TextDocument> {
    let snapshot = services
        .documents
        .read_with(cx, |documents, _| documents.snapshot(id));
    match snapshot {
        Some(snapshot) => Arc::clone(&snapshot.text),
        None => panic!("the document is open"),
    }
}

/// The current revision of the open document `id`.
fn revision(services: &Services, id: DocumentId, cx: &mut TestAppContext) -> Revision {
    let snapshot = services
        .documents
        .read_with(cx, |documents, _| documents.snapshot(id));
    match snapshot {
        Some(snapshot) => snapshot.revision,
        None => panic!("the document is open"),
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
    let base = revision(services, id, cx);
    let end = text_of(services, id, cx).as_bytes().len();
    let patch = Patch {
        range: ByteRange { start: end, end },
        text: text.to_owned(),
    };
    let edited = services.documents.update(cx, |documents, cx| {
        documents.edit(id, base, &[patch], EditMerge::NewStep, cx)
    });
    match edited {
        Ok(snapshot) => snapshot.revision,
        Err(error) => panic!("the edit is taken: {error:?}"),
    }
}

/// Saves document `id` and lets the write and what follows end.
fn save(services: &Services, id: DocumentId, cx: &mut TestAppContext) {
    let saved = services
        .documents
        .update(cx, |documents, cx| documents.save(id, cx));
    assert!(saved.is_ok(), "{saved:?}");
    cx.run_until_parked();
}

/// The findings of `layer`, as their diagnostics.
fn of_layer(analysis: &DocumentAnalysis, layer: CheckLayer) -> Vec<Diagnostic> {
    analysis
        .findings
        .iter()
        .filter(|finding| finding.layer == layer)
        .map(|finding| finding.diagnostic.clone())
        .collect()
}

/// A finding as a test reads it: its layer, its kind and the text it covers.
fn shown<'t>(finding: &Finding, text: &'t TextDocument) -> (CheckLayer, &'static str, &'t str) {
    let range = finding.diagnostic.range;
    (
        finding.layer,
        finding.diagnostic.kind.0,
        &text.as_str()[range.start..range.end],
    )
}

/// Reads the file at `path`; the test made it.
fn bytes_of(path: &Path) -> Vec<u8> {
    match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => panic!("reading {} failed: {error}", path.display()),
    }
}

/// Writes `bytes` to the file at `path` over what it holds, without the documents service.
fn overwrite(path: &Path, bytes: &[u8]) {
    if let Err(error) = std::fs::write(path, bytes) {
        panic!("writing {} failed: {error}", path.display());
    }
}

#[gpui::test]
fn review_binding_attributes_an_existing_unresolved_line_only_to_its_own_step(
    cx: &mut TestAppContext,
) {
    use crate::support::{Scratch, Services, product_place};
    let scratch = Scratch::new("review-binding-delta");
    let services = Services::new(&product_place(&scratch), cx);
    cx.run_until_parked();
    let bytes =
        b"hbt 1\ntest Example\n  step broken\n    wait\n    wait 1 s\n  step clear\n    wait 1 s\n";
    let path = scratch.write(&["example.hbt"], bytes);
    open(&services, &path, cx);
    let context = services
        .analysis
        .read_with(cx, |a, cx| a.review_context(cx))
        .unwrap();
    let base = hbs_text::TextDocument::parse(bytes).unwrap();
    let clear = hbs_text::TextDocument::parse(
        b"hbt 1\ntest Example\n  step broken\n    wait\n    wait 1 s\n  step clear\n    wait 2 s\n",
    )
    .unwrap();
    let accepted = context.compare(&path, &base, &path, &base, &clear).unwrap();
    assert!(!accepted.unknown_before.is_empty());
    assert!(accepted.unknown_after.is_empty(), "{accepted:?}");
    let broken = hbs_text::TextDocument::parse(
        b"hbt 1\ntest Example\n  step broken\n    wait\n    wait 2 s\n  step clear\n    wait 1 s\n",
    )
    .unwrap();
    assert!(
        !context
            .compare(&path, &base, &path, &base, &broken)
            .unwrap()
            .unknown_after
            .is_empty()
    );
}
