//! The registry layer of the TOML kinds (27.32 item 2): the decoder of the kind over the tree,
//! with the name the command line's loader gives (a profile's by its file name, a manifest's by
//! its folder); a document that is no tree has nothing to decode; no TOML kind has a bench
//! layer.

use gpui::TestAppContext;
use hbs_catalog::Generation;
use hbs_script::fixtures::token;
use hbs_workspace::{CheckLayer, FileKind, FixState, LayerReason, LayerState, ProjectFileFault};

use super::{bytes_of, open, published, shown, text_of};
use crate::support::{Scratch, Services, demo_project, example_project, product_place};

/// The name the token helper reports in a panic.
const CASE: &str = "derived toml";

/// A profile is decoded as a layer with the name its file name gives: `ecu_a`'s bytes under
/// `ecu_c.dut.toml` are a `name-mismatch` at its `name`, a finding of the registry layer
/// without a fix function; under `ecu_a.dut.toml` they have no finding. The layers are
/// `[Done, Done, NotThisKind]`, bound against the registry of generation 1.
#[gpui::test]
fn a_profile_is_decoded_with_the_name_of_its_file(cx: &mut TestAppContext) {
    let scratch = Scratch::new("derived-toml-profile");
    let packs = product_place(&scratch);
    let example = example_project(&scratch);
    let bytes = bytes_of(&example.join("duts").join("ecu_a.dut.toml"));
    let misnamed = scratch.write(&["프로필", "ecu_c.dut.toml"], &bytes);
    let named = scratch.write(&["프로필", "ecu_a.dut.toml"], &bytes);
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    let id = open(&services, &misnamed, cx);
    let analysis = published(&services, id, cx);
    let text = text_of(&services, id, cx);
    let not_this_kind = LayerState::Unavailable(LayerReason::NotThisKind);
    assert_eq!(analysis.kind, FileKind::DutProfile);
    assert_eq!(
        analysis.layers,
        [LayerState::Done, LayerState::Done, not_this_kind.clone()]
    );
    assert_eq!(analysis.key.registry, Some(Generation(1)));
    let found: Vec<_> = analysis
        .findings
        .iter()
        .map(|finding| (shown(finding, &text), finding.fix.clone()))
        .collect();
    assert_eq!(
        found,
        [(
            (CheckLayer::Registry, "name-mismatch", "\"ecu_a\""),
            FixState::NoFixFunction
        )]
    );
    assert_eq!(
        analysis.findings[0].diagnostic.range,
        token(CASE, &text, 2, "\"ecu_a\"", 1)
    );
    let id = open(&services, &named, cx);
    let analysis = published(&services, id, cx);
    assert_eq!(
        analysis.layers,
        [LayerState::Done, LayerState::Done, not_this_kind]
    );
    assert!(analysis.findings.is_empty(), "{:?}", analysis.findings);
    assert!(analysis.inputs.is_empty());
    assert_eq!(analysis.plan, None);
    scratch.finish();
}

/// A pack manifest is decoded with the name of its folder as the id it must have: the demo
/// pack's manifest in a folder of another name is a `name-mismatch` at its `id`, in its own
/// folder it has no finding.
#[gpui::test]
fn a_manifest_is_decoded_with_the_name_of_its_folder(cx: &mut TestAppContext) {
    let scratch = Scratch::new("derived-toml-manifest");
    let packs = product_place(&scratch);
    let demo = demo_project(&scratch);
    let own = demo
        .join(".hbstudio")
        .join("packs")
        .join("demo")
        .join("pack.toml");
    let bytes = bytes_of(&own);
    let elsewhere = scratch.write(&["다른 폴더", "pack.toml"], &bytes);
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    let id = open(&services, &elsewhere, cx);
    let analysis = published(&services, id, cx);
    let text = text_of(&services, id, cx);
    assert_eq!(analysis.kind, FileKind::PackManifest);
    let found: Vec<_> = analysis
        .findings
        .iter()
        .map(|finding| shown(finding, &text))
        .collect();
    assert_eq!(found, [(CheckLayer::Registry, "name-mismatch", "\"demo\"")]);
    let id = open(&services, &own, cx);
    let analysis = published(&services, id, cx);
    assert_eq!(
        analysis.layers[CheckLayer::Registry.index()],
        LayerState::Done
    );
    assert!(analysis.findings.is_empty(), "{:?}", analysis.findings);
    scratch.finish();
}

/// Every TOML kind of the N lane's folders runs its decoder in the registry layer and has no
/// bench layer: the example project's project file, bench, model and profiles and a std type
/// file, each without a finding.
#[gpui::test]
fn every_toml_kind_has_a_registry_layer_and_no_bench_layer(cx: &mut TestAppContext) {
    let scratch = Scratch::new("derived-toml-kinds");
    let packs = product_place(&scratch);
    let example = example_project(&scratch);
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    let files = [
        (example.join("hbstudio.toml"), FileKind::Project),
        (
            example.join("benches").join("desk3.bench.toml"),
            FileKind::Bench,
        ),
        (
            example.join("duts").join("ecu_a.sim.toml"),
            FileKind::SimModel,
        ),
        (
            example.join("duts").join("ecu_b.dut.toml"),
            FileKind::DutProfile,
        ),
        (
            packs.join("std").join("types").join("supply.type.toml"),
            FileKind::TypeFile,
        ),
        (packs.join("std").join("pack.toml"), FileKind::PackManifest),
    ];
    for (path, kind) in files {
        let id = open(&services, &path, cx);
        let analysis = published(&services, id, cx);
        assert_eq!(analysis.kind, kind, "{}", path.display());
        assert_eq!(
            analysis.layers,
            [
                LayerState::Done,
                LayerState::Done,
                LayerState::Unavailable(LayerReason::NotThisKind),
            ],
            "{}",
            path.display()
        );
        assert!(
            analysis.findings.is_empty(),
            "{}: {:?}",
            path.display(),
            analysis.findings
        );
    }
    scratch.finish();
}

/// A TOML document the parser refuses gives its decoder nothing to read: the registry layer is
/// `NotToml`, not "no finding", and the bench layer `NotThisKind`.
#[gpui::test]
fn a_toml_document_that_is_no_tree_has_nothing_to_decode(cx: &mut TestAppContext) {
    let scratch = Scratch::new("derived-toml-refused");
    let packs = product_place(&scratch);
    let path = scratch.write(&["benches", "desk.bench.toml"], b"name = \"a\"\nport = \n");
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    let id = open(&services, &path, cx);
    let analysis = published(&services, id, cx);
    assert!(analysis.not_toml.is_some());
    assert_eq!(
        analysis.layers,
        [
            LayerState::Done,
            LayerState::Unavailable(LayerReason::NotToml),
            LayerState::Unavailable(LayerReason::NotThisKind),
        ]
    );
    // The refusal's own finding is the text layer's; the decoder found nothing.
    assert!(
        analysis
            .findings
            .iter()
            .all(|finding| finding.layer == CheckLayer::Text
                && finding.diagnostic.kind.0 == "toml-syntax")
    );
    // The same file once it is a tree: the decoder reads it.
    let text = text_of(&services, id, cx);
    let edited = services.documents.update(cx, |documents, cx| {
        documents.edit(
            id,
            analysis.key.revision,
            &[hbs_text::Patch {
                range: token(CASE, &text, 2, "port = ", 1),
                text: String::new(),
            }],
            hbs_workspace::EditMerge::NewStep,
            cx,
        )
    });
    assert!(edited.is_ok(), "{edited:?}");
    cx.run_until_parked();
    let analysis = published(&services, id, cx);
    assert_eq!(analysis.not_toml, None);
    assert_eq!(
        analysis.layers[CheckLayer::Registry.index()],
        LayerState::Done
    );
    scratch.finish();
}

/// In a folder whose project file cannot be used, a TOML document that is no tree is still
/// `NotToml`: that it has nothing to decode is a fact of the file, whatever the registry
/// (`hbs_workspace.md` 27.40 reading 5); one that is a tree is `ProjectFile`.
#[gpui::test]
fn no_tree_comes_before_the_reason_of_the_registry(cx: &mut TestAppContext) {
    let scratch = Scratch::new("derived-toml-project-file");
    let packs = product_place(&scratch);
    scratch.write(&["프로젝트", "hbstudio.toml"], b"schema = \n");
    let refused = scratch.write(
        &["프로젝트", "benches", "desk.bench.toml"],
        b"name = \"a\"\nport = \n",
    );
    let tree = scratch.write(
        &["프로젝트", "benches", "rig.bench.toml"],
        b"name = \"rig\"\n",
    );
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    super::open_folder(&services, &scratch.root().join("프로젝트"), cx);
    let not_this_kind = LayerState::Unavailable(LayerReason::NotThisKind);
    let id = open(&services, &refused, cx);
    let analysis = published(&services, id, cx);
    assert_eq!(
        analysis.layers,
        [
            LayerState::Done,
            LayerState::Unavailable(LayerReason::NotToml),
            not_this_kind.clone(),
        ]
    );
    let id = open(&services, &tree, cx);
    let analysis = published(&services, id, cx);
    assert_eq!(analysis.layers[0], LayerState::Done);
    assert!(
        matches!(
            &analysis.layers[1],
            LayerState::Unavailable(LayerReason::ProjectFile(ProjectFileFault::File { .. }))
        ),
        "{:?}",
        analysis.layers
    );
    assert_eq!(analysis.layers[2], not_this_kind);
    assert!(analysis.findings.is_empty());
    scratch.finish();
}
