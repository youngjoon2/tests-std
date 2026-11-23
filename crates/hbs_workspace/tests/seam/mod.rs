#![cfg(test)]
use crate::support::{Recorder, Scratch, Services, demo_project, product_place};
use gpui::TestAppContext;
use hbs_workspace::{
    AnalysisEvent, RegistryState,
    fixtures::{hold_registry, release_registry},
};

#[gpui::test]
fn held_registry_publishes_once_and_completions_keep_the_generation_they_used(
    cx: &mut TestAppContext,
) {
    let scratch = Scratch::new("registry-completion-seam");
    let packs = product_place(&scratch);
    let demo = demo_project(&scratch);
    let loose = scratch.write(&["work.hbt"], b"uses ");
    let services = Services::new(&packs, cx);
    services
        .documents
        .update(cx, |d, cx| d.open(&loose, cx))
        .unwrap_or_else(|error| panic!("{error:?}"));
    cx.run_until_parked();
    let (id, revision) = services.documents.read_with(cx, |d, _| {
        let id = d.ids()[0];
        (
            id,
            d.snapshot(id)
                .unwrap_or_else(|| panic!("open test missing"))
                .revision,
        )
    });
    let state = services.registries.read_with(cx, |r, _| r.state());
    let RegistryState::Ready(before) = state.as_ref() else {
        panic!("initial registry")
    };
    services.registries.update(cx, |r, _| hold_registry(r));
    services
        .project
        .update(cx, |p, cx| p.open_folder(&demo, cx))
        .unwrap_or_else(|error| panic!("{error:?}"));
    cx.run_until_parked();
    let held = services.registries.read_with(cx, |r, _| r.state());
    assert!(
        matches!(held.as_ref(),RegistryState::Loading{previous:Some(previous)} if previous.snapshot().generation==before.snapshot().generation)
    );
    let events = Recorder::<AnalysisEvent>::new(&services.analysis, cx);
    let pending = services
        .analysis
        .update(cx, |a, cx| a.complete(id, revision, 5, cx))
        .unwrap_or_else(|error| panic!("{error:?}"));
    services.registries.update(cx, release_registry);
    cx.run_until_parked();
    let current = services.registries.read_with(cx, |r, _| r.state());
    let RegistryState::Ready(after) = current.as_ref() else {
        panic!("released registry")
    };
    assert_ne!(after.snapshot().generation, before.snapshot().generation);
    let fresh = services
        .analysis
        .update(cx, |a, cx| a.complete(id, revision, 5, cx))
        .unwrap_or_else(|error| panic!("{error:?}"));
    cx.run_until_parked();
    let lists = events
        .take()
        .into_iter()
        .filter_map(|event| match event {
            AnalysisEvent::Completions(list) => Some(list),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(lists.len(), 2);
    let prior = lists
        .iter()
        .find(|l| l.request == pending)
        .unwrap_or_else(|| panic!("held completion missing"));
    let later = lists
        .iter()
        .find(|l| l.request == fresh)
        .unwrap_or_else(|| panic!("new completion missing"));
    assert_eq!(prior.registry, Some(before.snapshot().generation));
    assert_eq!(later.registry, Some(after.snapshot().generation));
    assert!(!prior.items.iter().any(|i| i.label.as_ref() == "demo.fan"));
    assert!(later.items.iter().any(|i| i.label.as_ref() == "demo.fan"));
    scratch.finish();
}
