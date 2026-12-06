//! What each folder gives (27.30 items 1 to 5, 9): the product place alone, the example and the
//! demo project, a folder below a project, a project without a pack folder, a broken manifest.

use std::fs;
use std::sync::Arc;

use gpui::TestAppContext;
use hbs_catalog::fixtures::{
    demo_snapshot, digest_example_registry, registry_demo, std_registry, std_snapshot,
};
use hbs_catalog::{CommandId, Generation, PackPlace, PackState, PartProblem, RegistryProblem};
use hbs_schema::fixtures::type_name;
use hbs_script::fixtures::{TEXT_DEMO_SPIN_UP, digest_demo_spin_up};
use hbs_text::TextDocument;
use hbs_workspace::{
    FileFindings, PackGroupFile, ProjectFileState, RegistryEvent, RegistryState, excerpt,
};

use super::{open_folder, ready, states};
use crate::support::{Recorder, Scratch, Services, demo_project, example_project};

/// The product place alone: the first build is `Loading` without a previous registry, then
/// `Ready` with generation 1, the content of `std_snapshot()` and the registry
/// `std_registry()`; no folder, so the project file is `NoFolder` and there is no pack group.
#[gpui::test]
fn the_product_place_alone_gives_the_std_registry(cx: &mut TestAppContext) {
    let scratch = Scratch::new("registry-product");
    let packs = crate::support::frozen_product_place(&scratch);
    let services = Services::new(&packs, cx);
    let events = Recorder::<RegistryEvent>::new(&services.registries, cx);
    let loading = services
        .registries
        .read_with(cx, |registries, _| registries.state());
    assert_eq!(*loading, RegistryState::Loading { previous: None });
    cx.run_until_parked();
    let ready = ready(&services, cx);
    assert_eq!(states(events.take()), [RegistryState::Ready(ready.clone())]);
    let expected = std_snapshot();
    assert_eq!(ready.snapshot().generation, Generation(1));
    assert_eq!(ready.snapshot().content, expected.content);
    hbs_files::fixtures::assert_archived_registry(&ready.snapshot().registry, std_registry());
    assert_eq!(*ready.project_file(), ProjectFileState::NoFolder);
    assert!(ready.pack_groups().is_empty());
    scratch.finish();
}

/// The example project: its project file is read (no finding), its five `[type]` pins hold,
/// and its pack `acme.relay8` is found in the project place, not enabled. The folder changed
/// the content, so the generation rose.
#[gpui::test]
fn the_example_project_reads_its_project_file_and_its_pack(cx: &mut TestAppContext) {
    let scratch = Scratch::new("registry-example");
    let packs = crate::support::frozen_product_place(&scratch);
    let example = example_project(&scratch);
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    open_folder(&services, &example, cx);
    let ready = ready(&services, cx);
    let file = example.join("hbstudio.toml");
    let text = match fs::read_to_string(&file) {
        Ok(text) => text,
        Err(error) => panic!("reading {} failed: {error}", file.display()),
    };
    assert_eq!(
        *ready.project_file(),
        ProjectFileState::Read(FileFindings {
            path: Arc::from(file.as_path()),
            diagnostics: Arc::from([]),
            text: Arc::from(text.as_str()),
        })
    );
    assert_eq!(ready.snapshot().generation, Generation(2));
    assert_eq!(ready.snapshot().content, digest_example_registry());
    let registry = &ready.snapshot().registry;
    let pins: Vec<(&str, u32)> = registry
        .pins()
        .iter()
        .map(|(name, major)| (name.as_str(), *major))
        .collect();
    assert_eq!(
        pins,
        [
            ("supply", 1),
            ("relay", 1),
            ("debugger", 1),
            ("console", 1),
            ("can", 1)
        ]
    );
    let packs: Vec<(&str, &[PackPlace], PackState)> = registry
        .packs()
        .iter()
        .map(|pack| (pack.id.as_str(), pack.places.as_slice(), pack.state))
        .collect();
    assert_eq!(
        packs,
        [
            (
                "acme.relay8",
                &[PackPlace::Project][..],
                PackState::NotEnabled
            ),
            (
                "std",
                &[PackPlace::Product][..],
                PackState::ProductUnverified
            ),
        ]
    );
    assert!(ready.pack_groups().is_empty());
    scratch.finish();
}

/// The demo project: the registry of `registry_demo()` with the content of `demo_snapshot()`,
/// its pack `demo` not enabled, and the command file of its group `demo.spin_up` read and
/// parsed beside it.
#[gpui::test]
fn the_demo_project_gives_its_pack_group_file(cx: &mut TestAppContext) {
    let scratch = Scratch::new("registry-demo");
    let packs = crate::support::frozen_product_place(&scratch);
    let demo = demo_project(&scratch);
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    open_folder(&services, &demo, cx);
    let ready = ready(&services, cx);
    hbs_files::fixtures::assert_archived_registry(&ready.snapshot().registry, registry_demo());
    assert_eq!(ready.snapshot().content, demo_snapshot().content);
    let state = ready
        .snapshot()
        .registry
        .packs()
        .iter()
        .find(|pack| pack.id.as_str() == "demo")
        .map(|pack| pack.state);
    assert_eq!(state, Some(PackState::NotEnabled));
    let document = match TextDocument::parse(TEXT_DEMO_SPIN_UP.as_bytes()) {
        Ok(document) => document,
        Err(error) => panic!("the group file is text: {error:?}"),
    };
    let script = hbs_script::parse(&document);
    // Package UXR-NAV: the file's path is its pack's folder with the listed file, a file there.
    let path = ready
        .pack_groups()
        .first()
        .and_then(|group| group.path.clone());
    assert!(
        path.as_deref()
            .is_some_and(|path| path.ends_with("commands/fan.hbt") && path.is_file()),
        "{path:?}"
    );
    assert_eq!(
        **ready.pack_groups(),
        [PackGroupFile {
            id: CommandId {
                name: type_name("demo.spin_up"),
                major: Some(1),
            },
            file: Arc::from("commands/fan.hbt"),
            path,
            document: Arc::new(document),
            script: Arc::new(script),
            digest: digest_demo_spin_up(),
        }]
    );
    assert!(matches!(ready.project_file(), ProjectFileState::Read(_)));
    scratch.finish();
}

/// A folder below a project folder: the project is the ancestor that holds `hbstudio.toml`,
/// with its pins and its pack place.
#[gpui::test]
fn a_folder_below_a_project_finds_the_project_above_it(cx: &mut TestAppContext) {
    let scratch = Scratch::new("registry-below");
    let packs = crate::support::frozen_product_place(&scratch);
    let example = example_project(&scratch);
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    open_folder(&services, &example.join("tests"), cx);
    let ready = ready(&services, cx);
    let ProjectFileState::Read(findings) = ready.project_file() else {
        panic!("the project file is read: {:?}", ready.project_file());
    };
    assert_eq!(*findings.path, *example.join("hbstudio.toml"));
    assert_eq!(ready.snapshot().content, digest_example_registry());
    assert!(
        ready
            .snapshot()
            .registry
            .packs()
            .iter()
            .any(|pack| pack.id.as_str() == "acme.relay8")
    );
    scratch.finish();
}

/// A project without `.hbstudio\packs`: no project place is given, so the registry has no
/// problem about it; with no pin and no project pack it is `std_registry()`.
#[gpui::test]
fn a_project_without_a_pack_folder_gives_no_project_place(cx: &mut TestAppContext) {
    let scratch = Scratch::new("registry-no-packs");
    let packs = crate::support::frozen_product_place(&scratch);
    scratch.write(&["project", "hbstudio.toml"], b"schema = 1\n");
    scratch.write(&["project", "tests", "a.hbt"], b"test A\n  wait 1 s\n");
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    open_folder(&services, &scratch.root().join("project"), cx);
    let ready = ready(&services, cx);
    assert!(matches!(ready.project_file(), ProjectFileState::Read(_)));
    hbs_files::fixtures::assert_archived_registry(&ready.snapshot().registry, std_registry());
    scratch.finish();
}

/// A pack whose manifest is no TOML is left out, its problem carries the text so that the
/// excerpt of the place can be made, and the other packs stay.
#[gpui::test]
fn a_broken_manifest_leaves_out_that_pack_only(cx: &mut TestAppContext) {
    let scratch = Scratch::new("registry-broken");
    let packs = crate::support::frozen_product_place(&scratch);
    let example = example_project(&scratch);
    let manifest = b"id = \"broken\"\nversion = \n";
    let broken = scratch.write(
        &["example", ".hbstudio", "packs", "broken", "pack.toml"],
        manifest,
    );
    assert!(broken.starts_with(&example));
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    open_folder(&services, &example, cx);
    let ready = ready(&services, cx);
    let registry = &ready.snapshot().registry;
    let ids: Vec<&str> = registry
        .packs()
        .iter()
        .map(|pack| pack.id.as_str())
        .collect();
    assert_eq!(ids, ["acme.relay8", "std"]);
    let problem = registry
        .problems()
        .iter()
        .find_map(|problem| match problem {
            RegistryProblem::Pack {
                place: PackPlace::Project,
                folder,
                problem,
            } if folder == "broken" => Some(problem),
            _ => None,
        });
    let Some(PartProblem::NotToml {
        file,
        range: Some(range),
        text,
        ..
    }) = problem
    else {
        panic!("the broken pack's problem: {:?}", registry.problems());
    };
    assert_eq!(file, "pack.toml");
    assert_eq!(text.as_bytes(), manifest);
    let shown = excerpt(text.as_bytes(), *range);
    assert_eq!(shown.map(|shown| shown.line), Some(2));
    scratch.finish();
}
