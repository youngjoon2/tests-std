#![cfg(test)]
//! The read-only machine store accompanies explicit places. Only the pinned bytes are admitted.
use crate::support::{Scratch, copy_folder, example_project, product_place};
use gpui::{AppContext, Entity, TestAppContext};
use hbs_catalog::{PackPlace, PackState, PlaceProblem, RegistryProblem};
use hbs_workspace::{
    Documents, PackPlaceInputs, Project, Registries, RegistryReady, RegistryState, ScanLimits,
    StoreRoot,
};
use std::{fs, path::Path, sync::Arc};

fn ready(service: &Entity<Registries>, cx: &mut TestAppContext) -> RegistryReady {
    match service.read_with(cx, |r, _| r.state()).as_ref() {
        RegistryState::Ready(r) => r.clone(),
        other => panic!("{other:?}"),
    }
}
fn state(ready: &RegistryReady, id: &str) -> PackState {
    ready
        .snapshot()
        .registry
        .packs()
        .iter()
        .find(|pack| pack.selected && pack.id.as_str() == id)
        .unwrap_or_else(|| panic!("missing selected pack {id}"))
        .state
}

#[gpui::test]
fn exact_pin_and_machine_record_control_user_admission_without_changing_product_trust(
    cx: &mut TestAppContext,
) {
    let scratch = Scratch::new("workspace-trust");
    let product = product_place(&scratch);
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let user = copy_folder(&scratch, &repo.join("fixtures/s3/user/packs"), "user");
    let project_file = scratch.write(
        &["project", "hbstudio.toml"],
        include_bytes!("../../../../fixtures/s3/demo/hbstudio.toml"),
    );
    let project_dir = project_file
        .parent()
        .unwrap_or_else(|| panic!("project folder missing"));
    let trust = scratch.root().join("machine");
    fs::create_dir(&trust).unwrap_or_else(|error| panic!("{error:?}"));
    let file = trust.join("trust.json");
    let trusted = include_str!("../../../../fixtures/s3/demo/store/trust.json")
        .replace("\"project\"", "\"user\"");
    fs::write(&file, &trusted).unwrap_or_else(|error| panic!("{error:?}"));
    scratch.write(
        &["user", "unlisted", "1.0.0", "pack.toml"],
        b"invalid, never parsed",
    );
    let documents = cx.new(Documents::new);
    let project = cx.new(|cx| Project::new(documents.clone(), ScanLimits::PRODUCT, cx));
    let places = PackPlaceInputs::new(Arc::from(product.as_path()))
        .with_user(Arc::from(user.as_path()))
        .with_trust_root(StoreRoot::new(trust));
    let registries = cx.new(|cx| Registries::new(places, project.clone(), documents, cx));
    project
        .update(cx, |p, cx| p.open_folder(project_dir, cx))
        .unwrap_or_else(|error| panic!("{error:?}"));
    cx.run_until_parked();
    let admission = ready(&registries, cx);
    assert_eq!(state(&admission, "demo"), PackState::Enabled);
    assert_eq!(state(&admission, "std"), PackState::Product);
    assert!(admission.trust_problem().is_none());
    // The registry content digest over the lines of demo 0.2.0, std 0.7.1 and `pin demo.fan 1`,
    // hashed by hand (`hbs_files.md` 29.2 and 33, package LIC).
    assert_eq!(
        admission.snapshot().content.hex(),
        "48a34e57f5c18dd25587ab8afc59caca03ca5a55f564094af93eab53a972939e"
    );
    assert!(admission.snapshot().registry.problems().iter().any(|p|matches!(p,RegistryProblem::Place(PlaceProblem::NotPinned{place:PackPlace::User,folder}) if folder.contains("unlisted"))));
    let selected = admission
        .snapshot()
        .registry
        .packs()
        .iter()
        .filter(|p| p.selected && p.id.as_str() == "demo")
        .collect::<Vec<_>>();
    assert_eq!(selected.len(), 1);
    assert_eq!(selected[0].version, "0.2.0");
    // Make the unselected version's group bytes observably distinct despite sharing its id.
    let wrong = user.join("demo/0.1.0/commands/fan.hbt");
    fs::write(&wrong, b"group other\n  wait 7 ms\n").unwrap_or_else(|error| panic!("{error:?}"));
    registries.update(cx, |r, cx| r.reload(cx));
    cx.run_until_parked();
    let kept = ready(&registries, cx);
    let correct = fs::read(user.join("demo/0.2.0/commands/fan.hbt"))
        .unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(kept.pack_groups()[0].document.as_bytes(), correct);
    assert_eq!(kept.snapshot().content, admission.snapshot().content);

    fs::write(&file, b"not a trust record").unwrap_or_else(|error| panic!("{error:?}"));
    registries.update(cx, |r, cx| r.reload(cx));
    cx.run_until_parked();
    let broken = ready(&registries, cx);
    assert!(broken.trust_problem().is_some());
    assert_eq!(state(&broken, "demo"), PackState::NotEnabled);
    assert_eq!(state(&broken, "std"), PackState::Product);
    assert_ne!(kept.snapshot().generation, broken.snapshot().generation);

    fs::remove_file(&file).unwrap_or_else(|error| panic!("{error:?}"));
    registries.update(cx, |r, cx| r.reload(cx));
    cx.run_until_parked();
    assert_eq!(
        state(&ready(&registries, cx), "demo"),
        PackState::NotEnabled
    );

    // Changing a listed file of the accepted version keeps its identity and loses admission.
    fs::write(&file, &trusted).unwrap_or_else(|error| panic!("{error:?}"));
    let descriptor = user.join("demo/0.2.0/fan.driver.toml");
    let mut changed = fs::read(&descriptor).unwrap_or_else(|error| panic!("{error:?}"));
    changed.extend_from_slice(b"\n# example\n");
    fs::write(descriptor, changed).unwrap_or_else(|error| panic!("{error:?}"));
    registries.update(cx, |r, cx| r.reload(cx));
    cx.run_until_parked();
    let changed = ready(&registries, cx);
    assert_eq!(state(&changed, "demo"), PackState::Changed);
    assert_ne!(changed.snapshot().content, admission.snapshot().content);
    scratch.finish();
}

/// One version per admitted id lets the public loader's id/state argument represent the
/// exact same hand admission as the workspace. All three physical places are shared.
#[gpui::test]
fn direct_files_loader_and_workspace_agree_for_every_place_and_admission(cx: &mut TestAppContext) {
    use hbs_catalog::Registry;
    use hbs_files::{PackPlaces, load_registry, project_pack_place, registry_content_digest};
    use hbs_schema::{TypeName, UnitTable};
    let scratch = Scratch::new("workspace-direct-registry");
    let product = product_place(&scratch);
    let project_dir = example_project(&scratch);
    let file = project_dir.join(hbs_files::PROJECT_FILE);
    let text = include_str!("../../../../fixtures/s2/example/hbstudio.toml")
        .replace("[pack]", "[pack]\ndemo = \"=0.2.0\"");
    fs::write(&file, &text).unwrap_or_else(|e| panic!("project input: {e}"));
    let tree =
        hbs_files::parse_toml(text.as_bytes()).unwrap_or_else(|e| panic!("project tree: {e:?}"));
    let project_value = hbs_bench::decode_project(&tree)
        .value
        .unwrap_or_else(|| panic!("invalid hand project"));
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let user = scratch.root().join("user");
    fs::create_dir_all(user.join("demo")).unwrap_or_else(|e| panic!("user pack root: {e}"));
    copy_folder(
        &scratch,
        &repo.join("fixtures/s3/user/packs/demo/0.2.0"),
        "user/demo/0.2.0",
    );
    scratch.write(
        &["user", "unlisted", "1.0.0", "pack.toml"],
        b"unselected bytes",
    );
    let root = scratch.root().join("machine");
    fs::create_dir(&root).unwrap_or_else(|e| panic!("trust root: {e}"));
    let trust = root.join("trust.json");
    let admitted = include_str!("../../../../fixtures/s3/demo/store/trust.json")
        .replace("\"project\"", "\"user\"");
    fs::write(&trust, &admitted).unwrap_or_else(|e| panic!("hand trust record: {e}"));
    let documents = cx.new(Documents::new);
    let project = cx.new(|cx| Project::new(documents.clone(), ScanLimits::PRODUCT, cx));
    let supplied = PackPlaceInputs::new(Arc::from(product.as_path()))
        .with_user(Arc::from(user.as_path()))
        .with_trust_root(StoreRoot::new(root));
    let registries = cx.new(|cx| Registries::new(supplied, project.clone(), documents, cx));
    project
        .update(cx, |p, cx| p.open_folder(&project_dir, cx))
        .unwrap_or_else(|e| panic!("project open: {e:?}"));
    let places = PackPlaces {
        product: Some(product),
        user: Some(user.clone()),
        project: Some(project_pack_place(&project_dir)),
    };
    let demo = TypeName::new("demo").unwrap_or_else(|| panic!("demo pack id"));
    #[derive(Debug)]
    enum Case {
        Admitted,
        Changed,
        Invalid,
        Missing,
    }
    for (case, expected) in [
        (Case::Admitted, PackState::Enabled),
        (Case::Changed, PackState::Changed),
        (Case::Invalid, PackState::NotEnabled),
        (Case::Missing, PackState::NotEnabled),
    ] {
        match case {
            Case::Changed => {
                let descriptor = user.join("demo/0.2.0/fan.driver.toml");
                let mut bytes =
                    fs::read(&descriptor).unwrap_or_else(|e| panic!("descriptor read: {e}"));
                bytes.extend_from_slice(b"\n# example change\n");
                fs::write(descriptor, bytes).unwrap_or_else(|e| panic!("descriptor write: {e}"));
            }
            Case::Invalid => {
                fs::write(&trust, b"invalid").unwrap_or_else(|e| panic!("invalid fixture: {e}"))
            }
            Case::Missing => {
                fs::remove_file(&trust).unwrap_or_else(|e| panic!("remove trust fixture: {e}"))
            }
            Case::Admitted => {}
        }
        registries.update(cx, |r, cx| r.reload(cx));
        cx.run_until_parked();
        let published = ready(&registries, cx);
        let parts = load_registry(&places, Some(&project_value), &[(demo.clone(), expected)]);
        let direct = Registry::build(parts, UnitTable::product());
        assert_eq!(state(&published, "demo"), expected, "{case:?}");
        assert_eq!(state(&published, "std"), PackState::Product, "{case:?}");
        assert_eq!(
            state(&published, "acme.relay8"),
            PackState::NotEnabled,
            "{case:?}"
        );
        assert_eq!(
            published.snapshot().registry.as_ref(),
            &direct,
            "{case:?}: selections, states, declarations and discovery"
        );
        let selected = direct
            .packs()
            .iter()
            .filter(|p| p.selected)
            .map(|p| (p.id.clone(), p.version.clone(), p.digest.clone()))
            .collect::<Vec<_>>();
        assert_eq!(
            published.snapshot().content,
            registry_content_digest(&selected, direct.pins()),
            "{case:?}: content digest"
        );
        assert!(direct.problems().iter().any(|p|matches!(p,RegistryProblem::Place(PlaceProblem::NotPinned{place:PackPlace::User,folder}) if folder.contains("unlisted"))),"{case:?}");
    }
    scratch.finish();
}
