//! The files read beside a document (27.31 item 7, OD-34 (a)): the files its imports reach, the
//! context profile's chain, the procedure file it names and the listed profiles' chains, each
//! once with the digest of its saved bytes; read again when the input generation changes and
//! not on a keystroke; those open with unsaved edits named by `unsaved_inputs` and
//! `UnsavedInputs`; the `Saved` of one making the registry and bench layers stale.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui::TestAppContext;
use hbs_files::InputError;
use hbs_schema::Digest;
use hbs_workspace::{
    AnalysisEvent, AnalysisInput, CheckLayer, DocumentAnalysis, Excerpt, Freshness, LayerReason,
    LayerState, ProcedureProblem, ProfileProblem, freshness,
};

use super::{
    bytes_of, of_layer, open, open_folder, overwrite, published, save, set_profile, type_at_end,
};
use crate::support::{Recorder, Scratch, Services, example_project, product_place};

/// The inputs of an analysis as paths and digests.
fn read(analysis: &DocumentAnalysis) -> Vec<(PathBuf, Digest)> {
    analysis
        .inputs
        .iter()
        .map(|AnalysisInput { path, digest }| (path.to_path_buf(), digest.clone()))
        .collect()
}

/// A path with the digest of the bytes the file holds now.
fn on_disk(path: PathBuf) -> (PathBuf, Digest) {
    let digest = hbs_files::digest(&bytes_of(&path));
    (path, digest)
}

/// The import of the example's `boot.hbt`, as the import rule forms it from the importing file.
fn power(example: &Path) -> PathBuf {
    example
        .join("tests")
        .join("..")
        .join("commands")
        .join("power.hbt")
}

/// The example's `boot.hbt` with `ecu_a` in the context reads the file its import reaches, the
/// context's profile and the profile `ecu_b` its `duts` line lists, whose chain extends `ecu_a`:
/// each once, with the digest of its saved bytes, in the order first read.
#[gpui::test]
fn the_files_read_beside_a_document_are_its_inputs(cx: &mut TestAppContext) {
    let scratch = Scratch::new("derived-inputs");
    let packs = product_place(&scratch);
    let example = example_project(&scratch);
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    let duts = example.join("duts");
    set_profile(&services, Some(&duts.join("ecu_a.dut.toml")), cx);
    let id = open(&services, &example.join("tests").join("boot.hbt"), cx);
    let analysis = published(&services, id, cx);
    assert_eq!(
        read(&analysis),
        [
            on_disk(power(&example)),
            on_disk(duts.join("ecu_a.dut.toml")),
            on_disk(duts.join("ecu_b.dut.toml")),
        ]
    );
    // Without a profile only the import is read.
    set_profile(&services, None, cx);
    let analysis = published(&services, id, cx);
    assert_eq!(read(&analysis), [on_disk(power(&example))]);
    scratch.finish();
}

/// A keystroke parses and binds again from the bytes held: a file beside the document changed
/// on disk without a save of the documents service is not read again until the input
/// generation changes (a rescan); then the new bytes are read.
#[gpui::test]
fn a_keystroke_reads_nothing_beside_the_document_again(cx: &mut TestAppContext) {
    let scratch = Scratch::new("derived-no-reread");
    let packs = product_place(&scratch);
    let example = example_project(&scratch);
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    open_folder(&services, &example, cx);
    let duts = example.join("duts");
    let ecu_a = duts.join("ecu_a.dut.toml");
    set_profile(&services, Some(&ecu_a), cx);
    let id = open(&services, &example.join("tests").join("boot.hbt"), cx);
    let before = read(&published(&services, id, cx));
    let mut profile = bytes_of(&ecu_a);
    profile.extend_from_slice(b"# \xeb\x8b\xa4\xec\x8b\x9c \xec\x93\xb4 \xec\xa4\x84\n");
    overwrite(&ecu_a, &profile);
    let mut import = bytes_of(&power(&example));
    import.extend_from_slice(b"\n");
    overwrite(&power(&example), &import);
    let typed = type_at_end(&services, id, "\n", cx);
    cx.run_until_parked();
    let analysis = published(&services, id, cx);
    assert_eq!(analysis.key.revision, typed);
    assert_eq!(read(&analysis), before);
    let rescan = services
        .project
        .update(cx, |project, cx| project.rescan(cx));
    assert_eq!(rescan, Ok(()));
    cx.run_until_parked();
    let analysis = published(&services, id, cx);
    assert_eq!(
        read(&analysis),
        [
            (power(&example), hbs_files::digest(&import)),
            (ecu_a, hbs_files::digest(&profile)),
            on_disk(duts.join("ecu_b.dut.toml")),
        ]
    );
    scratch.finish();
}

/// A file beside the document opened and edited: `UnsavedInputs` names it and
/// `unsaved_inputs` answers it (the analysis was made from the saved bytes). Saved, it is no
/// longer named; the input generation rises, the registry and bench layers of the published
/// analysis are stale at once and the text layer is not, and the next analysis reads the saved
/// bytes.
#[gpui::test]
fn an_input_with_unsaved_edits_is_named_until_it_is_saved(cx: &mut TestAppContext) {
    let scratch = Scratch::new("derived-unsaved");
    let packs = product_place(&scratch);
    let example = example_project(&scratch);
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    let ecu_b = example.join("duts").join("ecu_b.dut.toml");
    set_profile(
        &services,
        Some(&example.join("duts").join("ecu_a.dut.toml")),
        cx,
    );
    let boot = open(&services, &example.join("tests").join("boot.hbt"), cx);
    let before = published(&services, boot, cx);
    let none: &[std::sync::Arc<Path>] = &[];
    let unsaved = |services: &Services, cx: &mut TestAppContext| {
        services
            .analysis
            .read_with(cx, |analysis, _| analysis.unsaved_inputs(boot))
    };
    assert_eq!(&*unsaved(&services, cx), none);
    let events = Recorder::<AnalysisEvent>::new(&services.analysis, cx);
    // The import, opened by its own path (not the path the import rule formed).
    let power_path = example.join("commands").join("power.hbt");
    let imported = open(&services, &power_path, cx);
    let profile = open(&services, &ecu_b, cx);
    let _ = events.take();
    type_at_end(&services, imported, "\n", cx);
    cx.run_until_parked();
    let named: Vec<_> = events
        .take()
        .into_iter()
        .filter(|event| matches!(event, AnalysisEvent::UnsavedInputs { id, .. } if *id == boot))
        .collect();
    let power_input = power(&example);
    assert_eq!(
        named,
        [AnalysisEvent::UnsavedInputs {
            id: boot,
            paths: std::sync::Arc::from([std::sync::Arc::from(power_input.as_path())]),
        }]
    );
    type_at_end(&services, profile, "\n", cx);
    cx.run_until_parked();
    let paths: Vec<PathBuf> = unsaved(&services, cx)
        .iter()
        .map(|path| path.to_path_buf())
        .collect();
    assert_eq!(paths, [power_input.clone(), ecu_b.clone()]);
    // Nothing was analysed again: the edits are not saved.
    assert!(std::sync::Arc::ptr_eq(
        &published(&services, boot, cx),
        &before
    ));
    // The freshness of the published analysis when its `Stale` comes.
    let seen: Rc<RefCell<Vec<[Freshness; 3]>>> = Rc::default();
    let _subscription = cx.update(|cx| {
        let seen = Rc::clone(&seen);
        let service = services.analysis.clone();
        cx.subscribe(&services.analysis, move |_, event: &AnalysisEvent, cx| {
            if let AnalysisEvent::Stale { id } = event
                && *id == boot
            {
                let analysis = service.read(cx);
                if let (Some(published), Some(now)) = (analysis.snapshot(boot), analysis.now(boot))
                {
                    seen.borrow_mut().push(freshness(&published.key, &now));
                }
            }
        })
    });
    let _ = events.take();
    save(&services, imported, cx);
    assert_eq!(
        *seen.borrow(),
        [[Freshness::Current, Freshness::Stale, Freshness::Stale]]
    );
    let after = published(&services, boot, cx);
    assert_eq!(after.key.inputs, before.key.inputs + 1);
    assert_eq!(after.key.revision, before.key.revision);
    let paths: Vec<PathBuf> = unsaved(&services, cx)
        .iter()
        .map(|path| path.to_path_buf())
        .collect();
    assert_eq!(paths, std::slice::from_ref(&ecu_b));
    assert_eq!(read(&after)[0], on_disk(power_input));
    let shown: Vec<_> = events
        .take()
        .into_iter()
        .filter_map(|event| match event {
            AnalysisEvent::UnsavedInputs { id, paths } if id == boot => Some(paths.len()),
            _ => None,
        })
        .collect();
    assert_eq!(shown, [1]);
    // Closed without saving: no file is open with unsaved edits.
    let closed = services
        .documents
        .update(cx, |documents, cx| documents.close(profile, cx));
    assert_eq!(closed, Ok(()));
    cx.run_until_parked();
    assert_eq!(&*unsaved(&services, cx), none);
    scratch.finish();
}

/// The procedure file a profile names is read beside the file of the layer that names it and is
/// an input; a `call dut.<name>` of a group in it binds. A procedure file that is not there
/// makes the profile one that cannot be used, for the procedure file's own reason with the
/// read's error (`hbs_workspace.md` 27.40 reading 4).
#[gpui::test]
fn the_procedure_file_of_the_profile_is_read_beside_it(cx: &mut TestAppContext) {
    let scratch = Scratch::new("derived-procedures");
    let packs = product_place(&scratch);
    let example = example_project(&scratch);
    let ecu_a = bytes_of(&example.join("duts").join("ecu_a.dut.toml"));
    let Ok(ecu_a) = String::from_utf8(ecu_a) else {
        panic!("ecu_a is UTF-8");
    };
    let named = ecu_a.replacen(
        "sim = \"ecu_a.sim.toml\"\n",
        "sim = \"ecu_a.sim.toml\"\nprocedures = \"절차.hbt\"\n",
        1,
    );
    assert_ne!(named, ecu_a);
    let profile = scratch.write(&["리그", "ecu_a.dut.toml"], named.as_bytes());
    let procedures = scratch.write(&["리그", "절차.hbt"], b"group reset_board\n  wait 1 s\n");
    let test = scratch.write(
        &["시험", "reset.hbt"],
        b"uses supply main\ntest Reset\n  call dut.reset_board\n",
    );
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    set_profile(&services, Some(&profile), cx);
    let id = open(&services, &test, cx);
    let analysis = published(&services, id, cx);
    assert_eq!(
        analysis.layers,
        [LayerState::Done, LayerState::Done, LayerState::Done]
    );
    assert_eq!(
        read(&analysis),
        [on_disk(profile.clone()), on_disk(procedures.clone())]
    );
    assert!(
        analysis
            .findings
            .iter()
            .all(|finding| finding.diagnostic.kind.0 != "unresolved"),
        "{:?}",
        analysis.findings
    );
    assert!(analysis.plan.is_some());
    // The procedure file gone (read again with the next input generation).
    if let Err(error) = std::fs::remove_file(&procedures) {
        panic!("removing {} failed: {error}", procedures.display());
    }
    let Some(folder) = test.parent() else {
        panic!("the test has a folder");
    };
    open_folder(&services, folder, cx);
    let analysis = published(&services, id, cx);
    let LayerState::Unavailable(LayerReason::DutProfileNotLoaded(ProfileProblem::Procedures(
        ProcedureProblem::Input(InputError::Read { path, .. }),
    ))) = &analysis.layers[CheckLayer::Bench.index()]
    else {
        panic!(
            "not loaded with the procedure file's read error: {:?}",
            analysis.layers
        );
    };
    assert_eq!(*path, procedures);
    assert_eq!(
        analysis.layers[CheckLayer::Registry.index()],
        LayerState::Done
    );
    assert!(of_layer(&analysis, CheckLayer::Bench).is_empty());
    assert_eq!(analysis.plan, None);
    assert_eq!(read(&analysis), [on_disk(profile)]);
    scratch.finish();
}

/// A procedure file that cannot be used for the other reasons of `hbs_cli.md` 20.4 A6 is its
/// own reason too, never an error of the chain (package S2-CG decision 32 item 3): a path the
/// path rule refuses is `Input(PathForm)` with the text as written, and bytes that are not UTF-8
/// are `NotText` with the file's path, the first byte that is not and the excerpt at it. Either
/// way the profile is not used: the registry layer ran, the bench layer has no finding and
/// there is no plan; the profile's file is read and is an input.
#[gpui::test]
fn a_procedure_file_that_cannot_be_used_is_its_own_reason(cx: &mut TestAppContext) {
    let scratch = Scratch::new("derived-procedures-unusable");
    let packs = product_place(&scratch);
    let example = example_project(&scratch);
    let ecu_a = bytes_of(&example.join("duts").join("ecu_a.dut.toml"));
    let Ok(ecu_a) = String::from_utf8(ecu_a) else {
        panic!("ecu_a is UTF-8");
    };
    let with_procedures = |written: &str| {
        let named = ecu_a.replacen(
            "sim = \"ecu_a.sim.toml\"\n",
            &format!("sim = \"ecu_a.sim.toml\"\nprocedures = \"{written}\"\n"),
            1,
        );
        assert_ne!(named, ecu_a);
        named
    };
    // A `\` is outside the path rule (`hbs_files::resolve_sibling`); in TOML it is written `\\`.
    let refused = scratch.write(
        &["경로", "ecu_a.dut.toml"],
        with_procedures("절차\\\\a.hbt").as_bytes(),
    );
    let not_text = scratch.write(
        &["글", "ecu_a.dut.toml"],
        with_procedures("절차.hbt").as_bytes(),
    );
    let procedures = scratch.write(&["글", "절차.hbt"], b"group reset_board\n  wait 1 s\xff\n");
    let test = scratch.write(
        &["시험", "reset.hbt"],
        b"uses supply main\ntest Reset\n  call dut.reset_board\n",
    );
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    let id = open(&services, &test, cx);
    let not_used = |analysis: &DocumentAnalysis, profile: &Path| {
        assert_eq!(
            analysis.layers[CheckLayer::Registry.index()],
            LayerState::Done
        );
        assert!(of_layer(analysis, CheckLayer::Bench).is_empty());
        assert_eq!(analysis.plan, None);
        assert_eq!(read(analysis), [on_disk(profile.to_path_buf())]);
    };
    let not_loaded = |problem: ProcedureProblem| {
        LayerState::Unavailable(LayerReason::DutProfileNotLoaded(
            ProfileProblem::Procedures(problem),
        ))
    };
    set_profile(&services, Some(&refused), cx);
    let analysis = published(&services, id, cx);
    let path_form = ProcedureProblem::Input(InputError::PathForm {
        text: "절차\\a.hbt".to_owned(),
    });
    assert_eq!(
        analysis.layers[CheckLayer::Bench.index()],
        not_loaded(path_form)
    );
    not_used(&analysis, &refused);
    set_profile(&services, Some(&not_text), cx);
    let analysis = published(&services, id, cx);
    // `group reset_board\n` is 18 bytes and `  wait 1 s` 10: the byte 0xFF is the 29th, column
    // 11 of line 2.
    let not_utf8 = ProcedureProblem::NotText {
        path: std::sync::Arc::from(procedures.as_path()),
        valid_up_to: 28,
        excerpt: Some(Box::new(Excerpt {
            line: 2,
            column: 11,
            text: "  wait 1 s\\xFF".to_owned(),
            cut_head: false,
            cut_tail: false,
        })),
    };
    assert_eq!(
        analysis.layers[CheckLayer::Bench.index()],
        not_loaded(not_utf8)
    );
    not_used(&analysis, &not_text);
    scratch.finish();
}
