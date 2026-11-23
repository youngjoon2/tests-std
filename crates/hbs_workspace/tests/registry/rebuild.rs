//! When the supply builds again and when it gives a new generation (27.30 items 6 to 8): an
//! unchanged rescan, the `Saved` of a pack file and of the project file, a `Saved` of another
//! file, a closed folder, requests while a build runs, and a result for a folder that is no
//! longer open (G-10).

use std::sync::Arc;

use gpui::TestAppContext;
use hbs_catalog::Generation;
use hbs_catalog::fixtures::std_registry;
use hbs_workspace::{ProjectFileState, RegistryEvent, RegistryState};

use super::{append_and_save, open_document, open_folder, ready, states};
use crate::support::{
    Recorder, Scratch, Services, demo_project, example_project, files_under, product_place,
};

/// A rescan that finds the same packs builds again: `Loading` with the published registry,
/// then `Ready` with that very registry, no new generation and no new value.
#[gpui::test]
fn an_unchanged_rescan_gives_no_new_generation(cx: &mut TestAppContext) {
    let scratch = Scratch::new("registry-rescan");
    let packs = product_place(&scratch);
    let example = example_project(&scratch);
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    open_folder(&services, &example, cx);
    let before = ready(&services, cx);
    let events = Recorder::<RegistryEvent>::new(&services.registries, cx);
    let rescan = services
        .project
        .update(cx, |project, cx| project.rescan(cx));
    assert_eq!(rescan, Ok(()));
    cx.run_until_parked();
    let after = ready(&services, cx);
    assert_eq!(
        states(events.take()),
        [
            RegistryState::Loading {
                previous: Some(before.clone()),
            },
            RegistryState::Ready(before.clone()),
        ]
    );
    assert_eq!(after.snapshot().generation, before.snapshot().generation);
    assert!(Arc::ptr_eq(
        &after.snapshot().registry,
        &before.snapshot().registry
    ));
    scratch.finish();
}

/// A saved file under the project place and one under the product place build again; each
/// changed a listed file of its pack, so the content and the generation change.
#[gpui::test]
fn a_saved_pack_file_builds_a_new_generation(cx: &mut TestAppContext) {
    let scratch = Scratch::new("registry-pack-saved");
    let packs = product_place(&scratch);
    let demo = demo_project(&scratch);
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    open_folder(&services, &demo, cx);
    let first = ready(&services, cx);
    let events = Recorder::<RegistryEvent>::new(&services.registries, cx);
    let type_file = demo
        .join(".hbstudio")
        .join("packs")
        .join("demo")
        .join("types")
        .join("fan.type.toml");
    let id = open_document(&services, &type_file, cx);
    append_and_save(&services, id, "# 메모\n", cx);
    let second = ready(&services, cx);
    assert_eq!(
        states(events.take()),
        [
            RegistryState::Loading {
                previous: Some(first.clone()),
            },
            RegistryState::Ready(second.clone()),
        ]
    );
    assert_eq!(
        second.snapshot().generation,
        Generation(first.snapshot().generation.0 + 1)
    );
    assert_ne!(second.snapshot().content, first.snapshot().content);
    // A type file of the product place, found among its files: no test writes a path inside
    // the product place (`support::product_place`).
    let Some((relative, _)) = files_under(&packs)
        .into_iter()
        .find(|(path, _)| path.ends_with(".type.toml"))
    else {
        panic!("the product place holds a type file");
    };
    let product_file = relative
        .split('/')
        .fold(packs.clone(), |path, segment| path.join(segment));
    let id = open_document(&services, &product_file, cx);
    append_and_save(&services, id, "# 메모\n", cx);
    let third = ready(&services, cx);
    assert_eq!(events.take().len(), 2);
    assert_eq!(
        third.snapshot().generation,
        Generation(second.snapshot().generation.0 + 1)
    );
    assert_ne!(third.snapshot().content, second.snapshot().content);
    scratch.finish();
}

/// A saved project file builds again. A line feed added changes no pin and no pack, so the
/// content stays; the project file's text changed, so the generation rises.
#[gpui::test]
fn a_saved_project_file_builds_a_new_generation(cx: &mut TestAppContext) {
    let scratch = Scratch::new("registry-project-saved");
    let packs = product_place(&scratch);
    let example = example_project(&scratch);
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    open_folder(&services, &example, cx);
    let first = ready(&services, cx);
    let events = Recorder::<RegistryEvent>::new(&services.registries, cx);
    let id = open_document(&services, &example.join("hbstudio.toml"), cx);
    append_and_save(&services, id, "\n", cx);
    let second = ready(&services, cx);
    assert_eq!(events.take().len(), 2);
    assert_eq!(second.snapshot().content, first.snapshot().content);
    assert_eq!(
        second.snapshot().generation,
        Generation(first.snapshot().generation.0 + 1)
    );
    let (ProjectFileState::Read(before), ProjectFileState::Read(after)) =
        (first.project_file(), second.project_file())
    else {
        panic!("both read");
    };
    assert_eq!(format!("{}\n", before.text), *after.text);
    scratch.finish();
}

/// A saved file that is neither the project file nor under a pack place builds nothing.
#[gpui::test]
fn another_saved_file_builds_nothing(cx: &mut TestAppContext) {
    let scratch = Scratch::new("registry-other-saved");
    let packs = product_place(&scratch);
    let example = example_project(&scratch);
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    open_folder(&services, &example, cx);
    let before = services
        .registries
        .read_with(cx, |registries, _| registries.state());
    let events = Recorder::<RegistryEvent>::new(&services.registries, cx);
    let id = open_document(&services, &example.join("tests").join("boot.hbt"), cx);
    append_and_save(&services, id, "\n", cx);
    assert_eq!(events.take(), Vec::new());
    let after = services
        .registries
        .read_with(cx, |registries, _| registries.state());
    assert!(Arc::ptr_eq(&before, &after));
    scratch.finish();
}

/// Closing the folder builds without it: the project file is `NoFolder`, the registry the std
/// one, in a new generation.
#[gpui::test]
fn a_closed_folder_builds_without_it(cx: &mut TestAppContext) {
    let scratch = Scratch::new("registry-closed");
    let packs = crate::support::frozen_product_place(&scratch);
    let example = example_project(&scratch);
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    open_folder(&services, &example, cx);
    let open = ready(&services, cx);
    let events = Recorder::<RegistryEvent>::new(&services.registries, cx);
    services.project.update(cx, |project, cx| project.close(cx));
    cx.run_until_parked();
    let closed = ready(&services, cx);
    assert_eq!(events.take().len(), 2);
    assert_eq!(*closed.project_file(), ProjectFileState::NoFolder);
    hbs_files::fixtures::assert_archived_registry(&closed.snapshot().registry, std_registry());
    assert_eq!(
        closed.snapshot().generation,
        Generation(open.snapshot().generation.0 + 1)
    );
    scratch.finish();
}

/// Three requests while one build runs are two builds: the running one and one after it.
/// Each starts as `Loading` with the registry published last.
#[gpui::test]
fn requests_while_a_build_runs_are_merged_into_one(cx: &mut TestAppContext) {
    let scratch = Scratch::new("registry-merged");
    let packs = product_place(&scratch);
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    let published = ready(&services, cx);
    let events = Recorder::<RegistryEvent>::new(&services.registries, cx);
    services.registries.update(cx, |registries, cx| {
        registries.reload(cx);
        registries.reload(cx);
        registries.reload(cx);
    });
    let loading = services
        .registries
        .read_with(cx, |registries, _| registries.state());
    assert_eq!(
        *loading,
        RegistryState::Loading {
            previous: Some(published.clone()),
        }
    );
    cx.run_until_parked();
    let loading = RegistryState::Loading {
        previous: Some(published.clone()),
    };
    assert_eq!(
        states(events.take()),
        [
            loading.clone(),
            RegistryState::Ready(published.clone()),
            loading,
            RegistryState::Ready(published),
        ]
    );
    scratch.finish();
}

/// A build that ends after another folder was opened is not placed (G-10): the state stays
/// `Loading` and the next `Ready` is the new folder's.
#[gpui::test]
fn a_build_for_a_folder_no_longer_open_is_not_placed(cx: &mut TestAppContext) {
    let scratch = Scratch::new("registry-late");
    let packs = product_place(&scratch);
    let example = example_project(&scratch);
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    let published = ready(&services, cx);
    let events = Recorder::<RegistryEvent>::new(&services.registries, cx);
    services
        .registries
        .update(cx, |registries, cx| registries.reload(cx));
    let opened = services
        .project
        .update(cx, |project, cx| project.open_folder(&example, cx));
    assert_eq!(opened, Ok(()));
    cx.run_until_parked();
    let example_ready = ready(&services, cx);
    assert_eq!(
        states(events.take()),
        [
            RegistryState::Loading {
                previous: Some(published),
            },
            RegistryState::Ready(example_ready.clone()),
        ]
    );
    assert!(matches!(
        example_ready.project_file(),
        ProjectFileState::Read(_)
    ));
    scratch.finish();
}
