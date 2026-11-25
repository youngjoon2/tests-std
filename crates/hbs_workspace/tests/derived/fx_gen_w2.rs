//! Package FX-GEN-W2: the workspace puts the input of a test file together with the command
//! line's function (`hbs_plan::assemble`), over the regression project of the generality review
//! (`fixtures/s8/multi_profile`). The saved run inputs name every procedure file in the command
//! line's order (FX-GEN-W request 1, FX-GEN2 request 3), the completion and the form read the
//! farther layers (FX-GEN-W request 3), the profile document shows the findings of its chain's
//! resolution (FX-GEN-W request 5), a listed profile's reason is in the window's language
//! (FX-GEN-W request 2), the structural editor takes a code command of a pack in development
//! (FX-DOC1 request 6d) and checks an insertion against the input put together again. No
//! `hbs.exe` is started.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{AppContext, TestAppContext};
use hbs_schema::Severity;
use hbs_schema::language::Language;
use hbs_script::WritePlace;
use hbs_workspace::{
    Analysis, AnalysisEvent, AuthorOp, CandidateKind, CheckLayer, Documents, PackPlaceInputs,
    Project, Registries, RegistryState, RunInputsState, ScanLimits, StoreRoot, WorkspaceContext,
};

use super::{open, open_folder, published, revision, set_profile, text_of};
use crate::support::{Recorder, Scratch, Services, copy_folder, product_place};

/// The regression project, copied into the scratch folder as `project`.
fn project(scratch: &Scratch) -> PathBuf {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/s8/multi_profile");
    copy_folder(scratch, &fixture, "project")
}

/// The services over the product place with `project` open.
fn services(scratch: &Scratch, project: &Path, cx: &mut TestAppContext) -> Services {
    let services = Services::new(&product_place(scratch), cx);
    cx.run_until_parked();
    open_folder(&services, project, cx);
    services
}

/// The digest of the bytes of `relative` in `project`, by `hbs_files::digest` (SHA-256).
fn digest_of(project: &Path, relative: &str) -> hbs_schema::Digest {
    match fs::read(project.join(relative)) {
        Ok(bytes) => hbs_files::digest(&bytes),
        Err(error) => panic!("reading {relative} failed: {error}"),
    }
}

/// Acceptance 1 (FX-GEN-W request 1, FX-GEN2 request 3, judgment D-22): the saved run inputs
/// of `tests/procedures.hbt` name the procedure files `crates/hbs_cli/tests/fx_gen/fx_gen2.rs`
/// (`procedures`) writes in the record's header, in its order: on nova_b its own
/// `nova_b.proc.hbt`, then nova_base's `nova.proc.hbt` and the `family.hbt` that file imports;
/// on nova_a the last two. The digest is the run input digest of the lines of `hbs_files.md`
/// 29.3 in the command line's A12 order, written here by hand: the test, the chain leaf first,
/// the model, every procedure file, the listed profile's chain and its procedure files, the
/// registry. Catches: the nearest layer's procedure file alone (the code before FX-GEN-W2: the
/// digest differs from the command line's and `hbs.exe` refuses the run with `digest_mismatch`),
/// another order of the layers, a procedure file's import left out.
#[gpui::test]
fn the_saved_run_inputs_name_every_procedure_file_as_the_command_line_does(
    cx: &mut TestAppContext,
) {
    let scratch = Scratch::new("fx-gen-w2-run-inputs");
    let project = project(&scratch);
    let services = services(&scratch, &project, cx);
    let content =
        services
            .registries
            .read_with(cx, |registries, _| match registries.state().as_ref() {
                RegistryState::Ready(ready) => ready.snapshot().content.clone(),
                other => panic!("the registry is not ready: {other:?}"),
            });
    let test = project.join("tests").join("procedures.hbt");
    let id = open(&services, &test, cx);
    for (dut, own, listed_chain, listed_procedures) in [
        (
            "nova_b",
            &[
                "duts/nova_b.proc.hbt",
                "duts/nova.proc.hbt",
                "duts/family.hbt",
            ][..],
            ["duts/nova_a.dut.toml", "duts/nova_base.dut.toml"],
            &["duts/nova.proc.hbt", "duts/family.hbt"][..],
        ),
        (
            "nova_a",
            &["duts/nova.proc.hbt", "duts/family.hbt"][..],
            ["duts/nova_b.dut.toml", "duts/nova_base.dut.toml"],
            &[
                "duts/nova_b.proc.hbt",
                "duts/nova.proc.hbt",
                "duts/family.hbt",
            ][..],
        ),
    ] {
        let leaf = format!("duts/{dut}.dut.toml");
        set_profile(&services, Some(&project.join(&leaf)), cx);
        let state = services.analysis.read_with(cx, |a, _| a.run_inputs(id));
        let RunInputsState::Ready(ready) = state else {
            panic!("{dut}: the run inputs are not ready: {state:?}");
        };
        // The files in the order of `RunInputs::files`: the test, the chain, the model, the
        // procedure files, then the listed profile's chain and its procedure files.
        let mut expected: Vec<PathBuf> = vec![
            project.join("tests/procedures.hbt"),
            project.join(&leaf),
            project.join("duts/nova_base.dut.toml"),
            project.join("duts/nova.sim.toml"),
        ];
        expected.extend(own.iter().map(|file| project.join(file)));
        expected.extend(listed_chain.iter().map(|file| project.join(file)));
        expected.extend(listed_procedures.iter().map(|file| project.join(file)));
        let named: Vec<PathBuf> = ready
            .files
            .iter()
            .map(|input| {
                // The import closure of a procedure file names the file as `read_import` formed
                // it (`duts\.\family.hbt`): the same file, compared by its components.
                input
                    .path
                    .components()
                    .filter(|c| *c != std::path::Component::CurDir)
                    .collect()
            })
            .collect();
        assert_eq!(named, expected, "{dut}");
        let tests = [digest_of(&project, "tests/procedures.hbt")];
        let chain = [
            digest_of(&project, &leaf),
            digest_of(&project, "duts/nova_base.dut.toml"),
        ];
        let sim = digest_of(&project, "duts/nova.sim.toml");
        let procedure: Vec<_> = own.iter().map(|file| digest_of(&project, file)).collect();
        let listed: Vec<_> = listed_chain
            .iter()
            .chain(listed_procedures)
            .map(|file| digest_of(&project, file))
            .collect();
        let by_hand = hbs_files::run_inputs_digest(&hbs_files::RunInputs {
            tests: &tests,
            dut: &chain,
            sim: Some(&sim),
            imports: &[],
            procedure: Some(&procedure),
            listed: &listed,
            registry: &content,
        });
        assert_eq!(ready.digest, by_hand, "{dut}");
    }
    scratch.finish();
}

/// Asks for the completion at `offset` of the current revision of `id` and answers the labels of
/// its group candidates.
fn group_candidates(
    services: &Services,
    id: hbs_workspace::DocumentId,
    offset: usize,
    cx: &mut TestAppContext,
) -> Vec<String> {
    let base = revision(services, id, cx);
    let events = Recorder::<AnalysisEvent>::new(&services.analysis, cx);
    let asked = services
        .analysis
        .update(cx, |analysis, cx| analysis.complete(id, base, offset, cx));
    assert!(asked.is_ok(), "{asked:?}");
    cx.run_until_parked();
    let lists: Vec<_> = events
        .take()
        .into_iter()
        .filter_map(|event| match event {
            AnalysisEvent::Completions(list) => Some(list),
            _ => None,
        })
        .collect();
    let [list] = lists.as_slice() else {
        panic!("one answer per request: {lists:?}");
    };
    list.items
        .iter()
        .filter(|item| item.kind == CandidateKind::Group)
        .map(|item| item.label.to_string())
        .collect()
}

/// Acceptance 2 and the form (FX-GEN-W request 3, judgment D-22): with nova_b in the context,
/// `call dut.` offers nova_b's own `boot`, then the farther layer's `purge` and the `settle` its
/// procedure file imports, each once; the form of `call dut.purge chamber=vessel` (line 18 of
/// `procedures.hbt`), whose group only the farther layer has, is that group's, with its
/// parameter `chamber`. Catches: the completion of the nearest layer's procedure file alone
/// (only `dut.boot`, the code before FX-GEN-W2), a form bound without the farther layers
/// (`Unresolved`).
#[gpui::test]
fn a_farther_layers_group_is_a_dut_candidate_and_its_call_has_its_form(cx: &mut TestAppContext) {
    let scratch = Scratch::new("fx-gen-w2-complete");
    let project = project(&scratch);
    let typed = b"uses supply main\nuses lab.cell vessel\ntest T\n  call dut.";
    let file = scratch.write(&["project", "tests", "typed.hbt"], typed);
    let services = services(&scratch, &project, cx);
    set_profile(
        &services,
        Some(&project.join("duts").join("nova_b.dut.toml")),
        cx,
    );
    let id = open(&services, &file, cx);
    assert_eq!(
        group_candidates(&services, id, typed.len(), cx),
        ["dut.boot", "dut.purge", "dut.settle"]
    );
    let procedures = open(&services, &project.join("tests").join("procedures.hbt"), cx);
    let text = text_of(&services, procedures, cx);
    let line = text.lines()[17].id;
    assert_eq!(
        text.text(text.lines()[17].content),
        Some("  call dut.purge chamber=vessel")
    );
    let events = Recorder::<AnalysisEvent>::new(&services.analysis, cx);
    let base = revision(&services, procedures, cx);
    let asked = services
        .analysis
        .update(cx, |a, cx| a.form(procedures, base, line, cx));
    assert!(asked.is_ok(), "{asked:?}");
    cx.run_until_parked();
    let answers: Vec<_> = events
        .take()
        .into_iter()
        .filter_map(|event| match event {
            AnalysisEvent::Form(answer) => Some(answer),
            _ => None,
        })
        .collect();
    let [answer] = answers.as_slice() else {
        panic!("one form answer: {answers:?}");
    };
    let Ok(hbs_plan::FormAnswer::Resolved(form)) = &answer.value else {
        panic!("the form of the call: {:?}", answer.value);
    };
    assert!(
        matches!(
            &form.command,
            hbs_plan::FormCommand::Call { name, origin: hbs_plan::CallOrigin::Procedure { .. } }
                if name.as_str() == "dut.purge"
        ),
        "{:?}",
        form.command
    );
    assert_eq!(
        form.fields
            .iter()
            .map(|field| field.name.as_str())
            .collect::<Vec<_>>(),
        ["chamber"]
    );
    scratch.finish();
}

/// Acceptance 3 (FX-GEN-W request 5, judgment D-27): the added board nova_c extends nova_base
/// and writes `features = ["can_bus"]`, which leaves out nova_base's `nova_family`. Its profile
/// document's registry layer shows the resolution's hint `features-dropped` on line 4, the range
/// of the `features` value, naming `nova_family (nova_base)` in both languages: the line `hbs
/// check --dut nova_c.dut.toml` writes it on (`crates/hbs_cli/tests/fx_gen`,
/// `an_added_board_runs_the_common_files_and_names_the_features_it_drops`). nova_a, which
/// writes no features, has no such hint. Catches: the profile document decoded alone (no
/// finding of the chain, the code before FX-GEN-W2), the hint on another line.
#[gpui::test]
fn the_profile_document_shows_the_chains_hint_on_the_line_hbs_check_writes(
    cx: &mut TestAppContext,
) {
    let scratch = Scratch::new("fx-gen-w2-chain");
    let project = project(&scratch);
    let nova_c = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/s8/multi_profile_variants/added/duts/nova_c.dut.toml");
    let added = project.join("duts").join("nova_c.dut.toml");
    if let Err(error) = fs::copy(&nova_c, &added) {
        panic!("copying nova_c failed: {error}");
    }
    let services = services(&scratch, &project, cx);
    let hints = |path: &Path, cx: &mut TestAppContext| {
        let id = open(&services, path, cx);
        let analysis = published(&services, id, cx);
        let text = text_of(&services, id, cx);
        analysis
            .findings
            .iter()
            .filter(|finding| finding.diagnostic.kind.0 == "features-dropped")
            .map(|finding| {
                let range = finding.diagnostic.range;
                (
                    finding.layer,
                    finding.diagnostic.severity,
                    text.position(range.start).map(|at| at.line),
                    text.text(range).map(str::to_owned),
                    finding.diagnostic.message_in(Language::English).to_owned(),
                    finding.diagnostic.message_in(Language::Korean).to_owned(),
                )
            })
            .collect::<Vec<_>>()
    };
    let said = hints(&added, cx);
    let [(layer, severity, line, range, english, korean)] = said.as_slice() else {
        panic!("one hint: {said:?}");
    };
    assert_eq!(
        (*layer, *severity, *line, range.as_deref()),
        (
            CheckLayer::Registry,
            Severity::Hint,
            Some(4),
            Some("[\"can_bus\"]")
        )
    );
    assert!(english.contains("nova_family (nova_base)"), "{english}");
    assert!(
        korean.contains("물려받은 기능") && korean.contains("nova_family (nova_base)"),
        "{korean}"
    );
    assert_eq!(hints(&project.join("duts").join("nova_a.dut.toml"), cx), []);
    scratch.finish();
}

/// FX-GEN-W request 2: a profile a `duts` line names that cannot be used (nova_b extends itself)
/// is a warning on its name whose reason is in the window's language: the Korean sentence holds
/// the Korean cause and not the English one. Catches: the one English reason of
/// `Listed::NotLoaded` inside the Korean sentence (the code before FX-GEN-W2).
#[gpui::test]
fn an_unreadable_listed_profile_is_said_in_each_language(cx: &mut TestAppContext) {
    let scratch = Scratch::new("fx-gen-w2-reason");
    let project = project(&scratch);
    scratch.write(
        &["project", "duts", "nova_b.dut.toml"],
        b"schema = 1\nname = \"nova_b\"\nextends = \"nova_b\"\n",
    );
    let services = services(&scratch, &project, cx);
    set_profile(
        &services,
        Some(&project.join("duts").join("nova_a.dut.toml")),
        cx,
    );
    let id = open(&services, &project.join("tests").join("listed.hbt"), cx);
    let analysis = published(&services, id, cx);
    let text = text_of(&services, id, cx);
    let found: Vec<_> = analysis
        .findings
        .iter()
        .filter(|finding| finding.diagnostic.kind.0 == "dut-profile-unreadable")
        .collect();
    let [finding] = found.as_slice() else {
        panic!("one warning: {found:?}");
    };
    assert_eq!(
        text.position(finding.diagnostic.range.start)
            .map(|at| at.line),
        Some(10)
    );
    let english = finding.diagnostic.message_in(Language::English);
    let korean = finding.diagnostic.message_in(Language::Korean);
    assert!(english.contains("profile inheritance cycle"), "{english}");
    assert!(korean.contains("프로필 상속 순환"), "{korean}");
    assert!(!korean.contains("profile inheritance cycle"), "{korean}");
    scratch.finish();
}

/// FX-DOC1 request 6d: a code command of a pack in development (`개발 중`: a development
/// admission of the project's pack folder in the machine's trust record) can be chosen in the
/// structural editor, as the pre-check and `packs::command::selected` take it, and says the
/// pack's state beside it. Catches: the code command disabled with `개발 중` (the code before
/// FX-GEN-W2).
#[gpui::test]
fn a_code_command_of_a_pack_in_development_can_be_chosen_with_its_state(cx: &mut TestAppContext) {
    let scratch = Scratch::new("fx-gen-w2-development");
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/s5/demo");
    let folder = copy_folder(&scratch, &fixture, "project");
    let product = product_place(&scratch);
    let store = scratch.root().join("machine");
    if let Err(error) = fs::create_dir(&store) {
        panic!("the trust root: {error}");
    }
    let development = hbs_files::project_pack_place(&folder).join("demo");
    let record = format!(
        "{{\"store_revision\":1,\"admissions\":[{{\"pack_name\":\"demo\",\"pack_version\":\"0.3.0\",\"pack_place\":\"project\",\"listed_digest\":\"sha256:{}\",\"interpreter_path\":null,\"development_folder\":\"{}\"}}]}}",
        "a".repeat(64),
        development.display().to_string().replace('\\', "\\\\")
    );
    if let Err(error) = fs::write(store.join("trust.json"), record) {
        panic!("the trust record: {error}");
    }
    let documents = cx.new(Documents::new);
    let project = cx.new(|cx| Project::new(documents.clone(), ScanLimits::PRODUCT, cx));
    let context = cx.new(WorkspaceContext::new);
    let places =
        PackPlaceInputs::new(Arc::from(product.as_path())).with_trust_root(StoreRoot::new(store));
    let registries = cx.new(|cx| Registries::new(places, project.clone(), documents.clone(), cx));
    let analysis = cx.new(|cx| {
        Analysis::new(
            documents.clone(),
            project.clone(),
            registries.clone(),
            context.clone(),
            cx,
        )
    });
    let services = Services {
        documents,
        project,
        context,
        registries,
        analysis,
    };
    cx.run_until_parked();
    open_folder(&services, &folder, cx);
    let state =
        services
            .registries
            .read_with(cx, |registries, _| match registries.state().as_ref() {
                RegistryState::Ready(ready) => ready
                    .snapshot()
                    .registry
                    .packs()
                    .iter()
                    .find(|pack| pack.selected && pack.id.as_str() == "demo")
                    .map(|pack| pack.state),
                _ => None,
            });
    assert_eq!(state, Some(hbs_catalog::PackState::Development));
    let path = folder.join("tests").join("author.hbt");
    if let Err(error) = fs::write(&path, b"uses demo.fan cooler\ntest Example\n  wait 1 ms\n") {
        panic!("the test file: {error}");
    }
    let id = open(&services, &path, cx);
    let text = text_of(&services, id, cx);
    let source = match services.analysis.read_with(cx, |a, _| a.author_source(id)) {
        Ok(source) => source,
        Err(error) => panic!("no author source: {error:?}"),
    };
    let choices = match source.choices(WritePlace::Inside(text.lines()[1].id)) {
        Ok(choices) => choices,
        Err(error) => panic!("no choices: {error:?}"),
    };
    let Some(row) = choices.iter().find(|c| c.label == "call demo.spin_sample") else {
        panic!(
            "no spin_sample among {:?}",
            choices.iter().map(|c| &c.label).collect::<Vec<_>>()
        );
    };
    assert!(row.disabled.is_none(), "{:?}", row.disabled);
    let note = row.note.as_ref().map(|note| {
        (
            note.text(hbs_workspace::Language::English),
            note.text(hbs_workspace::Language::Korean),
        )
    });
    assert_eq!(
        note,
        Some((
            "In development · demo".to_owned(),
            "개발 중 · demo".to_owned()
        ))
    );
    scratch.finish();
}

/// Judgment 1 of the brief (the structural editor's check calls `assemble`): an inserted `call
/// lab.charge` in a document that called no pack group is checked against the input put
/// together again around the edited document, which reaches that pack group's command file; the
/// insertion is taken. Catches: the check against the analysed input with its pack group files
/// as they were (the inserted call `unresolved`, the insertion refused: the code before
/// FX-GEN-W2).
#[gpui::test]
fn an_inserted_call_of_a_pack_group_the_document_did_not_reach_is_taken(cx: &mut TestAppContext) {
    let scratch = Scratch::new("fx-gen-w2-insert");
    let project = project(&scratch);
    let file = scratch.write(
        &["project", "tests", "insert.hbt"],
        b"uses lab.cell vessel\ntest T\n  wait 1 ms\n",
    );
    let services = services(&scratch, &project, cx);
    set_profile(
        &services,
        Some(&project.join("duts").join("nova_a.dut.toml")),
        cx,
    );
    let id = open(&services, &file, cx);
    let text = text_of(&services, id, cx);
    let place = WritePlace::Inside(text.lines()[1].id);
    let source = match services.analysis.read_with(cx, |a, _| a.author_source(id)) {
        Ok(source) => source,
        Err(error) => panic!("no author source: {error:?}"),
    };
    let choices = match source.choices(place) {
        Ok(choices) => choices,
        Err(error) => panic!("no choices: {error:?}"),
    };
    let Some(row) = choices.iter().find(|c| c.label == "call lab.charge") else {
        panic!(
            "no charge among {:?}",
            choices.iter().map(|c| &c.label).collect::<Vec<_>>()
        );
    };
    let prepared = source.prepare(
        AuthorOp::Insert(place),
        Some(row),
        &["vessel".to_owned(), "1 kPa".to_owned()],
    );
    let change = match prepared {
        Ok(change) => change,
        Err(refusal) => panic!(
            "refused: {}",
            refusal.text(hbs_workspace::Language::English)
        ),
    };
    assert!(
        change
            .patches
            .iter()
            .any(|patch| patch.text.contains("call lab.charge chamber=vessel")),
        "{change:?}"
    );
    scratch.finish();
}
