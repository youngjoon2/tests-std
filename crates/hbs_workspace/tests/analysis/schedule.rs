//! Publication, staleness and the key (27.31): typing makes the published analysis stale at
//! once and the new revision's is published; a result for an older revision is dropped; the
//! input, registry and context generations each make it stale, `now` names the new values and
//! the text layer stays current; several documents are each published once; a closed document
//! leaves nothing behind.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use gpui::TestAppContext;
use hbs_catalog::Generation;
use hbs_workspace::fixtures::ANALYSIS_TEXT;
use hbs_workspace::{
    ANALYSES_RUNNING_MAX, AnalysisError, AnalysisEvent, DocumentId, Freshness, Now, freshness,
};

use super::{open, published, revision, type_at_end, updated};
use crate::support::{Recorder, Scratch, Services, files_under, product_place};

/// The `Stale` events, as their documents.
fn stale(events: &[AnalysisEvent]) -> Vec<DocumentId> {
    events
        .iter()
        .filter_map(|event| match event {
            AnalysisEvent::Stale { id } => Some(*id),
            _ => None,
        })
        .collect()
}

fn now(services: &Services, id: DocumentId, cx: &mut TestAppContext) -> Now {
    match services
        .analysis
        .read_with(cx, |analysis, _| analysis.now(id))
    {
        Some(now) => now,
        None => panic!("the document is open"),
    }
}

/// The example test opened over the product place, with its first analysis published.
fn example(prefix: &str, cx: &mut TestAppContext) -> (Scratch, Services, DocumentId) {
    let scratch = Scratch::new(prefix);
    let packs = product_place(&scratch);
    let path = scratch.write(&["tests", "전원 시험.hbt"], ANALYSIS_TEXT.as_bytes());
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    let id = open(&services, &path, cx);
    (scratch, services, id)
}

/// Typing makes the published analysis stale at once, before anything runs: the published
/// one stays, `now` names the new revision and every layer is `Stale`. Typing again before the
/// result came drops the result of the first edit: the one `Updated` is the last revision's.
#[gpui::test]
fn typing_makes_the_analysis_stale_and_drops_the_older_result(cx: &mut TestAppContext) {
    let (scratch, services, id) = example("analysis-typing", cx);
    let first = published(&services, id, cx);
    let events = Recorder::<AnalysisEvent>::new(&services.analysis, cx);
    let typed = type_at_end(&services, id, "  wait 1 s\n", cx);
    assert_eq!(stale(&events.take()), [id]);
    let still = published(&services, id, cx);
    assert!(Arc::ptr_eq(&still, &first));
    let current = now(&services, id, cx);
    assert_eq!(current.revision, typed);
    assert_eq!(freshness(&first.key, &current), [Freshness::Stale; 3]);
    let last = type_at_end(&services, id, "  wait 2 s\n", cx);
    assert_eq!(stale(&events.take()), [id]);
    cx.run_until_parked();
    let events = events.take();
    assert_eq!(updated(&events), [(id, last)]);
    assert_eq!(stale(&events), Vec::new());
    let analysis = published(&services, id, cx);
    assert_eq!(analysis.key.revision, last);
    assert_eq!(
        freshness(&analysis.key, &now(&services, id, cx)),
        [Freshness::Current; 3]
    );
    scratch.finish();
}

/// One input change: what it does to the published analysis of the example. The change is
/// stale at once (before the new analysis is published), `now` names the new value, and the
/// freshness of the old key is `expected`; then the new analysis is published with it, its
/// text layer equal to the old one.
fn after_change(
    services: &Services,
    id: DocumentId,
    change: impl FnOnce(&Services, &mut TestAppContext),
    expected: [Freshness; 3],
    cx: &mut TestAppContext,
) -> (Now, Now) {
    let before = published(services, id, cx);
    let old = now(services, id, cx);
    let events = Recorder::<AnalysisEvent>::new(&services.analysis, cx);
    change(services, cx);
    cx.run_until_parked();
    let events = events.take();
    let ours: Vec<&AnalysisEvent> = events
        .iter()
        .filter(|event| match event {
            AnalysisEvent::Stale { id: of } => *of == id,
            AnalysisEvent::Updated { id: of, .. } => *of == id,
            _ => false,
        })
        .collect();
    assert!(
        matches!(
            ours.as_slice(),
            [AnalysisEvent::Stale { .. }, AnalysisEvent::Updated { .. }]
        ),
        "{ours:?}"
    );
    let current = now(services, id, cx);
    assert_eq!(freshness(&before.key, &current), expected);
    let after = published(services, id, cx);
    assert_eq!(after.key.revision, before.key.revision);
    assert_eq!(
        (after.key.registry, after.key.inputs, after.key.context),
        (current.registry, current.inputs, current.context)
    );
    assert_eq!(after.tokens, before.tokens);
    assert_eq!(after.outline, before.outline);
    assert_eq!(after.findings, before.findings);
    (old, current)
}

/// A rescan raises the input generation: the registry and bench layers of the old key are
/// stale, the text layer is current. The registry did not change (the same packs).
#[gpui::test]
fn a_new_input_generation_makes_the_analysis_stale(cx: &mut TestAppContext) {
    let scratch = Scratch::new("analysis-inputs");
    let packs = product_place(&scratch);
    let folder = scratch.root().join("project");
    let path = scratch.write(&["project", "전원 시험.hbt"], ANALYSIS_TEXT.as_bytes());
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    let opened = services
        .project
        .update(cx, |project, cx| project.open_folder(&folder, cx));
    assert_eq!(opened, Ok(()));
    cx.run_until_parked();
    let id = open(&services, &path, cx);
    let (old, current) = after_change(
        &services,
        id,
        |services, cx| {
            let rescan = services
                .project
                .update(cx, |project, cx| project.rescan(cx));
            assert_eq!(rescan, Ok(()));
        },
        [Freshness::Current, Freshness::Stale, Freshness::Stale],
        cx,
    );
    assert!(current.inputs > old.inputs);
    assert_eq!(current.registry, old.registry);
    scratch.finish();
}

/// A registry of other content is a new generation: the registry and bench layers are stale.
#[gpui::test]
fn a_new_registry_generation_makes_the_analysis_stale(cx: &mut TestAppContext) {
    let (scratch, services, id) = example("analysis-registry", cx);
    let packs = scratch.root().join("packs");
    let (old, current) = after_change(
        &services,
        id,
        |services, cx| {
            change_a_type_file(&packs);
            services
                .registries
                .update(cx, |registries, cx| registries.reload(cx));
        },
        [Freshness::Current, Freshness::Stale, Freshness::Stale],
        cx,
    );
    assert_eq!(old.registry, Some(Generation(1)));
    assert_eq!(current.registry, Some(Generation(2)));
    assert_eq!(current.inputs, old.inputs);
    scratch.finish();
}

/// Adds a comment line to a type file of the product place `packs` on disk, as another program
/// would: the pack's digest changes.
fn change_a_type_file(packs: &Path) {
    let Some((relative, mut bytes)) = files_under(packs)
        .into_iter()
        .find(|(path, _)| path.ends_with(".type.toml"))
    else {
        panic!("the product place holds a type file");
    };
    let file = relative
        .split('/')
        .fold(packs.to_path_buf(), |path, segment| path.join(segment));
    bytes.extend_from_slice("# 다른 프로그램\n".as_bytes());
    if let Err(error) = fs::write(&file, bytes) {
        panic!("writing {} failed: {error}", file.display());
    }
}

/// A context change: only the bench layer is stale.
#[gpui::test]
fn a_new_context_makes_the_bench_layer_stale(cx: &mut TestAppContext) {
    let (scratch, services, id) = example("analysis-context", cx);
    let (old, current) = after_change(
        &services,
        id,
        |services, cx| {
            services
                .context
                .update(cx, |context, cx| context.set(None, None, None, cx));
        },
        [Freshness::Current, Freshness::Current, Freshness::Stale],
        cx,
    );
    assert_eq!(old.context, 0);
    assert_eq!(current.context, 1);
    scratch.finish();
}

/// More documents than run at once, opened and then edited twice each before anything runs:
/// each is published once at its first revision and once at its last, none is left out.
#[gpui::test]
fn every_document_is_analysed_however_many_wait(cx: &mut TestAppContext) {
    let scratch = Scratch::new("analysis-many");
    let packs = product_place(&scratch);
    let count = ANALYSES_RUNNING_MAX + 2;
    let paths: Vec<_> = (0..count)
        .map(|k| scratch.write(&["tests", &format!("t{k}.hbt")], ANALYSIS_TEXT.as_bytes()))
        .collect();
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    let events = Recorder::<AnalysisEvent>::new(&services.analysis, cx);
    services.documents.update(cx, |documents, cx| {
        for path in &paths {
            assert!(documents.open(path, cx).is_ok());
        }
    });
    cx.run_until_parked();
    let ids = services
        .documents
        .read_with(cx, |documents, _| documents.ids());
    assert_eq!(ids.len(), count);
    let mut first = updated(&events.take());
    first.sort_by_key(|(id, _)| ids.iter().position(|other| other == id));
    let opened: Vec<_> = ids
        .iter()
        .map(|id| (*id, revision(&services, *id, cx)))
        .collect();
    assert_eq!(first, opened);
    let mut last = Vec::new();
    for id in &ids {
        type_at_end(&services, *id, "  wait 1 s\n", cx);
        last.push((*id, type_at_end(&services, *id, "  wait 2 s\n", cx)));
    }
    cx.run_until_parked();
    let mut second = updated(&events.take());
    second.sort_by_key(|(id, _)| ids.iter().position(|other| other == id));
    assert_eq!(second, last);
    scratch.finish();
}

/// A closed document leaves nothing: no analysis, no `now`, no completion, and no event for
/// it afterwards, also when an input changes.
#[gpui::test]
fn a_closed_document_leaves_nothing(cx: &mut TestAppContext) {
    let (scratch, services, id) = example("analysis-closed", cx);
    let current = revision(&services, id, cx);
    let closed = services
        .documents
        .update(cx, |documents, cx| documents.close(id, cx));
    assert_eq!(closed, Ok(()));
    let events = Recorder::<AnalysisEvent>::new(&services.analysis, cx);
    services
        .context
        .update(cx, |context, cx| context.set(None, None, None, cx));
    cx.run_until_parked();
    assert_eq!(events.take(), Vec::new());
    services.analysis.read_with(cx, |analysis, _| {
        assert_eq!(analysis.snapshot(id), None);
        assert_eq!(analysis.now(id), None);
    });
    let asked = services
        .analysis
        .update(cx, |analysis, cx| analysis.complete(id, current, 0, cx));
    assert_eq!(asked, Err(AnalysisError::UnknownDocument));
    scratch.finish();
}
