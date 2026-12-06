//! The registry and bench layers of a `.hbt` document (27.32 item 1): the error corpus of design
//! 6.9 bound without a profile and with `ecu_a`, the plans of the example project against the
//! reference plan texts, every reason a layer does not run, and the bench layer made stale by a
//! context change and then current again.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{AppContext, TestAppContext};
use hbs_catalog::Generation;
use hbs_files::{ChainError, InputError};
use hbs_plan::fixtures::{
    TEXT_PLAN_DEMO_FAN, TEXT_PLAN_EX_BOOT_ECU_A, TEXT_PLAN_EX_BOOT_ECU_B, TEXT_PLAN_S1_BOOT,
    TEXT_PLAN_S2_FLASH, TEXT_PLAN_S3_CYCLE, TEXT_PLAN_STREAM_FAULTS, TEXT_PLAN_SUITE, error_corpus,
};
use hbs_schema::{Diagnostic, Layer, Severity};
use hbs_script::fixtures::{TEXT_ERRORS_BOOT, TEXT_ERRORS_CYCLE, token};
use hbs_text::{ByteRange, TextDocument};
use hbs_workspace::{
    Analysis, AnalysisEvent, CheckLayer, DocumentAnalysis, Documents, FixState, Freshness,
    LayerReason, LayerState, PackPlaceInputs, ProfileProblem, Project, ProjectFileFault,
    ProjectFileProblem, Registries, ScanLimits, WorkspaceContext, freshness,
};

use super::{
    bytes_of, choose_profile, of_layer, open, open_folder, published, set_profile, shown, text_of,
    type_at_end,
};
use crate::support::{Recorder, Scratch, Services, demo_project, example_project, product_place};

/// The name the token helper reports in a panic.
const CASE: &str = "derived layers";

/// The diagnostics in a fixed order, to compare two lists as sets with their repeats.
fn sorted(mut diagnostics: Vec<Diagnostic>) -> Vec<Diagnostic> {
    diagnostics.sort_by_key(|diagnostic| {
        (
            diagnostic.range.start,
            diagnostic.range.end,
            diagnostic.kind.0,
        )
    });
    diagnostics
}

/// The cause of a project file at `path` the TOML parser refused, as the registry supply found
/// it (the scratch writes `schema = ` with no value): the error is the parser's own.
fn not_toml(path: &std::path::Path) -> ProjectFileFault {
    let error = match hbs_files::parse_toml(b"schema = \n") {
        Err(error) => error,
        Ok(_) => panic!("the parser takes `schema = `"),
    };
    ProjectFileFault::File {
        path: Arc::from(path),
        problem: ProjectFileProblem::NotToml(error),
    }
}

/// The binding findings contract 25's hand-made corpus table gives for `file` with its profile
/// (`hbs_plan::fixtures::error_corpus`).
fn corpus_binding(file: &str) -> Vec<Diagnostic> {
    let Some(corpus) = error_corpus()
        .into_iter()
        .find(|corpus| corpus.file == file)
    else {
        panic!("the corpus table has no {file}");
    };
    corpus
        .diagnostics()
        .into_iter()
        .filter(|diagnostic| diagnostic.layer == Layer::Binding)
        .collect()
}

/// The profiles `ecu_a` and `ecu_b` of the example project, copied into the folder `name` of
/// the scratch folder: the run's profile and the one a `duts` line lists are beside each other
/// (OD-41). The answer is the path of `ecu_a`.
fn profiles(scratch: &Scratch, example: &std::path::Path, name: &str) -> std::path::PathBuf {
    let duts = example.join("duts");
    scratch.write(
        &[name, "ecu_b.dut.toml"],
        &bytes_of(&duts.join("ecu_b.dut.toml")),
    );
    scratch.write(
        &[name, "ecu_a.dut.toml"],
        &bytes_of(&duts.join("ecu_a.dut.toml")),
    )
}

/// The registry layer of the corpus file `boot.hbt` is what the binding without a profile adds
/// to the parse (OD-45 (a)): the lines of design 6.9 that need no profile, each without a fix
/// function; the text layer keeps the parse's findings alone, and no finding is there twice.
/// With no profile in the context the bench layer does not run and there is no plan.
#[gpui::test]
fn the_registry_layer_is_the_binding_without_a_profile(cx: &mut TestAppContext) {
    let scratch = Scratch::new("derived-registry-layer");
    let packs = product_place(&scratch);
    let path = scratch.write(&["오류 말뭉치", "boot.hbt"], TEXT_ERRORS_BOOT.as_bytes());
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    let id = open(&services, &path, cx);
    let analysis = published(&services, id, cx);
    let text = text_of(&services, id, cx);
    assert_eq!(
        analysis.layers,
        [
            LayerState::Done,
            LayerState::Done,
            LayerState::Unavailable(LayerReason::NoDutProfile),
        ]
    );
    assert_eq!(analysis.key.registry, Some(Generation(1)));
    assert_eq!(
        of_layer(&analysis, CheckLayer::Text),
        hbs_script::parse(&text).diagnostics
    );
    let registry: Vec<_> = analysis
        .findings
        .iter()
        .filter(|finding| finding.layer == CheckLayer::Registry)
        .map(|finding| shown(finding, &text))
        .collect();
    let layer = CheckLayer::Registry;
    assert_eq!(
        registry,
        [
            (layer, "unresolved", "acme.chamber"),
            (layer, "unit-missing", "2"),
            (layer, "left-held", "main.on"),
            (layer, "needs-window", "uart.line"),
            (layer, "unit-unknown", "Ms"),
            (layer, "needs-hold", "expect main.current in 0.1 A .. 0.5 A"),
            (layer, "path-needs-raw", "\"scripts\\reset.cmm\""),
        ]
    );
    // Each at the place of its line in the corpus (lines 6, 10, 11, 12, 13, 17, 21).
    let at: Vec<_> = of_layer(&analysis, CheckLayer::Registry)
        .iter()
        .map(|diagnostic| diagnostic.range)
        .collect();
    assert_eq!(
        at,
        [
            token(CASE, &text, 6, "acme.chamber", 1),
            token(CASE, &text, 10, "2", 2),
            token(CASE, &text, 11, "main.on", 1),
            token(CASE, &text, 12, "uart.line", 1),
            token(CASE, &text, 13, "Ms", 1),
            token(CASE, &text, 17, "expect main.current in 0.1 A .. 0.5 A", 1),
            token(CASE, &text, 21, "\"scripts\\reset.cmm\"", 1),
        ]
    );
    for finding in analysis.findings.iter() {
        if finding.layer != CheckLayer::Text {
            assert_eq!(finding.fix, FixState::NoFixFunction, "{finding:?}");
        }
    }
    assert!(of_layer(&analysis, CheckLayer::Bench).is_empty());
    assert_eq!(analysis.plan, None);
    assert!(analysis.inputs.is_empty());
    scratch.finish();
}

/// With `ecu_a` in the context the bench layer is what the binding with the profile adds to the
/// one without (27.38 reading 5): for `boot.hbt` the role `box` the profile does not declare and
/// the relay `ign` it leaves held; `cycle.hbt` has none, since its listed profile `ecu_b` keeps
/// `ecu_a`'s `alive_id` (judgment D-27: `[var]` merges key by key; before, the value was
/// missing there). The two layers together are the binding lines of contract 25's corpus
/// table, each once.
#[gpui::test]
fn the_bench_layer_is_what_the_profile_adds(cx: &mut TestAppContext) {
    let scratch = Scratch::new("derived-bench-layer");
    let packs = product_place(&scratch);
    let example = example_project(&scratch);
    let boot = scratch.write(&["오류 말뭉치", "boot.hbt"], TEXT_ERRORS_BOOT.as_bytes());
    let cycle = scratch.write(&["오류 말뭉치", "cycle.hbt"], TEXT_ERRORS_CYCLE.as_bytes());
    let ecu_a = profiles(&scratch, &example, "프로필 폴더");
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    set_profile(&services, Some(&ecu_a), cx);
    let id = open(&services, &boot, cx);
    let analysis = published(&services, id, cx);
    let text = text_of(&services, id, cx);
    assert_eq!(
        analysis.layers,
        [LayerState::Done, LayerState::Done, LayerState::Done]
    );
    let bench: Vec<_> = analysis
        .findings
        .iter()
        .filter(|finding| finding.layer == CheckLayer::Bench)
        .map(|finding| (shown(finding, &text), finding.fix.clone()))
        .collect();
    assert_eq!(
        bench,
        [
            (
                (CheckLayer::Bench, "role-undeclared", "box"),
                FixState::NoFixFunction
            ),
            (
                (CheckLayer::Bench, "left-held", "ign.close"),
                FixState::NoFixFunction
            ),
        ]
    );
    let at: Vec<_> = of_layer(&analysis, CheckLayer::Bench)
        .iter()
        .map(|diagnostic| diagnostic.range)
        .collect();
    assert_eq!(
        at,
        [
            token(CASE, &text, 6, "box", 1),
            token(CASE, &text, 15, "ign.close", 1),
        ]
    );
    let bound = |analysis: &DocumentAnalysis| {
        let mut both = of_layer(analysis, CheckLayer::Registry);
        both.extend(of_layer(analysis, CheckLayer::Bench));
        sorted(both)
    };
    assert_eq!(bound(&analysis), sorted(corpus_binding("boot.hbt")));
    let id = open(&services, &cycle, cx);
    let analysis = published(&services, id, cx);
    let text = text_of(&services, id, cx);
    let found: Vec<_> = analysis
        .findings
        .iter()
        .map(|finding| shown(finding, &text))
        .collect();
    assert_eq!(found, [(CheckLayer::Registry, "left-held", "main.on")]);
    assert_eq!(bound(&analysis), sorted(corpus_binding("cycle.hbt")));
    scratch.finish();
}

/// When all three layers ran, the plan is the bench layer's: for each test of the example
/// project and the demo project with its profile, its plan text is the reference plan text of
/// the command line (`fixtures/s2/plans/`), and the example test `suite.hbt` has the bench
/// finding of the relay `ign` it leaves held.
#[gpui::test]
fn the_plan_is_the_bench_layer_s_when_all_three_ran(cx: &mut TestAppContext) {
    let scratch = Scratch::new("derived-plans");
    let packs = product_place(&scratch);
    let example = example_project(&scratch);
    let demo = demo_project(&scratch);
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    open_folder(&services, &example, cx);
    let duts = example.join("duts");
    let cases = [
        ("ecu_a", "s1_boot.hbt", TEXT_PLAN_S1_BOOT),
        ("ecu_a", "s2_flash.hbt", TEXT_PLAN_S2_FLASH),
        ("ecu_a", "s3_cycle.hbt", TEXT_PLAN_S3_CYCLE),
        ("ecu_a", "suite.hbt", TEXT_PLAN_SUITE),
        ("ecu_a", "stream_faults.hbt", TEXT_PLAN_STREAM_FAULTS),
        ("ecu_a", "boot.hbt", TEXT_PLAN_EX_BOOT_ECU_A),
        ("ecu_b", "boot.hbt", TEXT_PLAN_EX_BOOT_ECU_B),
    ];
    for (profile, file, expected) in cases {
        set_profile(
            &services,
            Some(&duts.join(format!("{profile}.dut.toml"))),
            cx,
        );
        let id = open(&services, &example.join("tests").join(file), cx);
        let analysis = published(&services, id, cx);
        assert_eq!(
            analysis.layers,
            [LayerState::Done, LayerState::Done, LayerState::Done],
            "{file} with {profile}"
        );
        let Some(plan) = &analysis.plan else {
            panic!("{file} with {profile}: no plan");
        };
        assert_eq!(hbs_plan::render(plan), expected, "{file} with {profile}");
        if file == "suite.hbt" {
            let text = text_of(&services, id, cx);
            let bench: Vec<_> = analysis
                .findings
                .iter()
                .filter(|finding| finding.layer == CheckLayer::Bench)
                .map(|finding| shown(finding, &text))
                .collect();
            assert_eq!(bench, [(CheckLayer::Bench, "left-held", "ign.close")]);
        }
    }
    // A test that calls a pack group: its command file is in the plan.
    open_folder(&services, &demo, cx);
    set_profile(
        &services,
        Some(&demo.join("duts").join("rig_a.dut.toml")),
        cx,
    );
    let id = open(&services, &demo.join("tests").join("fan.hbt"), cx);
    let analysis = published(&services, id, cx);
    let Some(plan) = &analysis.plan else {
        panic!("fan.hbt: no plan: {:?}", analysis.layers);
    };
    assert_eq!(hbs_plan::render(plan), TEXT_PLAN_DEMO_FAN);
    scratch.finish();
}

/// A context profile that cannot be read, and one whose layer has an error, make the bench layer
/// `DutProfileNotLoaded` with the chain's error or the file's findings; the registry layer still
/// runs, and there is no plan and no bench finding.
#[gpui::test]
fn a_context_profile_that_cannot_be_used_is_said_so(cx: &mut TestAppContext) {
    let scratch = Scratch::new("derived-profile-unusable");
    let packs = product_place(&scratch);
    let example = example_project(&scratch);
    let test = scratch.write(&["오류 말뭉치", "boot.hbt"], TEXT_ERRORS_BOOT.as_bytes());
    let missing = scratch.root().join("프로필 폴더").join("missing.dut.toml");
    // `ecu_a`'s bytes under another file name: its `name` is not the name of its file.
    let ecu_a = bytes_of(&example.join("duts").join("ecu_a.dut.toml"));
    let misnamed = scratch.write(&["프로필 폴더", "ecu_c.dut.toml"], &ecu_a);
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    let id = open(&services, &test, cx);
    set_profile(&services, Some(&missing), cx);
    let analysis = published(&services, id, cx);
    let LayerState::Unavailable(LayerReason::DutProfileNotLoaded(ProfileProblem::Chain(
        ChainError::Input(InputError::Read { path, .. }),
    ))) = &analysis.layers[CheckLayer::Bench.index()]
    else {
        panic!("not loaded with the read error: {:?}", analysis.layers);
    };
    assert_eq!(path, &missing);
    // The reason names its cause, so the file is on screen without opening it (FR-UXA-44:
    // before FX-UI1b it was `DUT 프로필을 읽지 못함` alone).
    let korean = hbs_schema::language::Language::Korean;
    let text = bench_reason_text(&analysis, korean);
    assert!(
        text.starts_with("DUT 프로필을 읽지 못함 · ")
            && text.contains(&missing.display().to_string()),
        "{text}"
    );
    assert_eq!(
        analysis.layers[CheckLayer::Registry.index()],
        LayerState::Done
    );
    assert_eq!(analysis.plan, None);
    assert!(of_layer(&analysis, CheckLayer::Bench).is_empty());
    assert!(analysis.inputs.is_empty());
    set_profile(&services, Some(&misnamed), cx);
    let analysis = published(&services, id, cx);
    let LayerState::Unavailable(LayerReason::DutProfileNotLoaded(ProfileProblem::Findings(found))) =
        &analysis.layers[CheckLayer::Bench.index()]
    else {
        panic!("not loaded with the findings: {:?}", analysis.layers);
    };
    let [file] = &found[..] else {
        panic!("the findings of one file: {found:?}");
    };
    assert_eq!(*file.path, *misnamed);
    assert_eq!(file.text.as_bytes(), ecu_a);
    let document = match TextDocument::parse(&ecu_a) {
        Ok(document) => document,
        Err(error) => panic!("ecu_a is UTF-8: {error:?}"),
    };
    let kinds: Vec<_> = file
        .diagnostics
        .iter()
        .map(|diagnostic| (diagnostic.kind.0, diagnostic.range))
        .collect();
    assert_eq!(
        kinds,
        [("name-mismatch", token(CASE, &document, 2, "\"ecu_a\"", 1))]
    );
    // The first error finding with its file and line is the cause (FR-UXA-44).
    assert_eq!(
        bench_reason_text(&analysis, korean),
        format!(
            "DUT 프로필을 읽지 못함 · ecu_c.dut.toml:2: {}",
            file.diagnostics[0].message_in(korean)
        )
    );
    assert_eq!(analysis.plan, None);
    assert!(of_layer(&analysis, CheckLayer::Bench).is_empty());
    scratch.finish();
}

/// The text of the bench layer's reason in `language`.
fn bench_reason_text(
    analysis: &DocumentAnalysis,
    language: hbs_schema::language::Language,
) -> String {
    match &analysis.layers[CheckLayer::Bench.index()] {
        LayerState::Unavailable(reason) => {
            hbs_workspace::layer_reason_with_cause_in(reason, language)
        }
        LayerState::Done => panic!("the bench layer ran"),
    }
}

/// A profile a `duts` line names that is not beside the context's profile (judgment D-21,
/// package FX-GEN-W): the bench layer runs, and the plan says `dut-profile-unknown` on that name
/// with the profile's name, a warning; the files read are inputs. One that is there and cannot
/// be read is `dut-profile-unreadable` with its cause. Before FX-GEN-W the whole layer was
/// `ProfileNotLoaded` and no finding of the bench layer was there.
#[gpui::test]
fn a_listed_profile_that_is_missing_or_unreadable_is_said_on_its_name(cx: &mut TestAppContext) {
    let scratch = Scratch::new("derived-listed-missing");
    let packs = product_place(&scratch);
    let example = example_project(&scratch);
    let ecu_a = bytes_of(&example.join("duts").join("ecu_a.dut.toml"));
    let alone = scratch.write(&["프로필 하나", "ecu_a.dut.toml"], &ecu_a);
    let beside = scratch.write(&["프로필 둘", "ecu_a.dut.toml"], &ecu_a);
    scratch.write(
        &["프로필 둘", "ecu_b.dut.toml"],
        b"schema = 1\nname = \"ecu_b\"\nextends = \"nowhere\"\n",
    );
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    set_profile(&services, Some(&alone), cx);
    let id = open(&services, &example.join("tests").join("boot.hbt"), cx);
    let text = text_of(&services, id, cx);
    let said = |analysis: &DocumentAnalysis| -> Vec<(&'static str, Severity, ByteRange)> {
        analysis
            .findings
            .iter()
            .filter(|finding| finding.diagnostic.kind.0.starts_with("dut-profile-"))
            .map(|finding| {
                assert_eq!(finding.layer, CheckLayer::Bench, "{finding:?}");
                (
                    finding.diagnostic.kind.0,
                    finding.diagnostic.severity,
                    finding.diagnostic.range,
                )
            })
            .collect()
    };
    let analysis = published(&services, id, cx);
    assert_eq!(analysis.layers, [const { LayerState::Done }; 3]);
    assert!(analysis.plan.is_some());
    assert_eq!(
        said(&analysis),
        [(
            "dut-profile-unknown",
            Severity::Warning,
            token(CASE, &text, 19, "ecu_b", 1)
        )]
    );
    let english = hbs_schema::language::Language::English;
    let message = |analysis: &DocumentAnalysis| {
        analysis
            .findings
            .iter()
            .find(|finding| finding.diagnostic.kind.0.starts_with("dut-profile-"))
            .map(|finding| finding.diagnostic.message_in(english).to_owned())
            .unwrap_or_default()
    };
    assert!(
        message(&analysis).starts_with(
            "DUT profile ecu_b: missing (there is no profile of this name). The test runs on the other profiles of this line."
        ),
        "{}",
        message(&analysis)
    );
    let read: Vec<_> = analysis
        .inputs
        .iter()
        .map(|input| input.path.to_path_buf())
        .collect();
    assert_eq!(
        read,
        [
            example
                .join("tests")
                .join("..")
                .join("commands")
                .join("power.hbt"),
            alone,
        ]
    );
    set_profile(&services, Some(&beside), cx);
    let analysis = published(&services, id, cx);
    assert_eq!(analysis.layers, [const { LayerState::Done }; 3]);
    assert_eq!(
        said(&analysis),
        [(
            "dut-profile-unreadable",
            Severity::Warning,
            token(CASE, &text, 19, "ecu_b", 1)
        )]
    );
    let words = message(&analysis);
    assert!(
        words.starts_with("DUT profile ecu_b: could not read it: ")
            && words.contains("nowhere.dut.toml"),
        "{words}"
    );
    scratch.finish();
}

/// A project file that cannot be used: nothing of that folder is bound (27.30 item 3), so both
/// layers are `ProjectFile` also with a profile in the context; the key names no registry,
/// nothing is read beside the document, no pack is noted and there is no plan.
#[gpui::test]
fn a_project_file_that_cannot_be_used_binds_nothing(cx: &mut TestAppContext) {
    let scratch = Scratch::new("derived-project-file");
    let packs = product_place(&scratch);
    let example = example_project(&scratch);
    let ecu_a = profiles(&scratch, &example, "프로필 폴더");
    scratch.write(&["프로젝트", "hbstudio.toml"], b"schema = \n");
    let test = scratch.write(
        &["프로젝트", "tests", "boot.hbt"],
        TEXT_ERRORS_BOOT.as_bytes(),
    );
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    open_folder(&services, &scratch.root().join("프로젝트"), cx);
    set_profile(&services, Some(&ecu_a), cx);
    let id = open(&services, &test, cx);
    let analysis = published(&services, id, cx);
    let project_file = LayerState::Unavailable(LayerReason::ProjectFile(not_toml(
        &scratch.root().join("프로젝트").join("hbstudio.toml"),
    )));
    assert_eq!(
        analysis.layers,
        [LayerState::Done, project_file.clone(), project_file]
    );
    // The cause is on screen with the reason, in both languages (FX-GEN-W; FX-UI1b request 2).
    for language in [
        hbs_schema::language::Language::Korean,
        hbs_schema::language::Language::English,
    ] {
        let LayerState::Unavailable(reason) = &analysis.layers[CheckLayer::Registry.index()] else {
            panic!("the registry layer did not run");
        };
        let text = hbs_workspace::layer_reason_with_cause_in(reason, language);
        let (words, _) = text.split_once(" · ").unwrap_or_default();
        assert_eq!(
            words,
            hbs_workspace::layer_reason_text_in(reason, language),
            "{text}"
        );
        assert!(text.contains("hbstudio.toml: "), "{text}");
    }
    assert_eq!(analysis.key.registry, None);
    assert!(
        analysis
            .findings
            .iter()
            .all(|finding| finding.layer == CheckLayer::Text)
    );
    assert!(analysis.inputs.is_empty());
    assert!(analysis.pack_notes.is_empty());
    assert_eq!(analysis.plan, None);
    scratch.finish();
}

/// A document analysed while the first registry is being built is `RegistryLoading`; when the
/// build ends with a project file that cannot be used, the key's registry stays `None`, and the
/// document is analysed again: its layers say `ProjectFile`, not the first reason.
#[gpui::test]
fn a_first_build_with_a_project_file_problem_is_analysed_again(cx: &mut TestAppContext) {
    let scratch = Scratch::new("derived-first-build");
    let packs = product_place(&scratch);
    scratch.write(&["프로젝트", "hbstudio.toml"], b"schema = \n");
    let test = scratch.write(
        &["프로젝트", "a.hbt"],
        b"uses supply main\ntest T\n  main.on\n",
    );
    let documents = cx.new(Documents::new);
    let asked = documents.update(cx, |documents, cx| documents.open(&test, cx));
    assert!(asked.is_ok());
    cx.run_until_parked();
    let Some(id) = documents.read_with(cx, |documents, _| documents.ids().first().copied()) else {
        panic!("the document opened");
    };
    let project = cx.new(|cx| Project::new(documents.clone(), ScanLimits::PRODUCT, cx));
    let Some(folder) = test.parent() else {
        panic!("the test has a folder");
    };
    let opened = project.update(cx, |project, cx| project.open_folder(folder, cx));
    assert_eq!(opened, Ok(()));
    let context = cx.new(WorkspaceContext::new);
    let places = PackPlaceInputs::new(Arc::from(packs.as_path()));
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
    let reasons: Rc<RefCell<Vec<LayerState>>> = Rc::default();
    let _subscription = cx.update(|cx| {
        let reasons = Rc::clone(&reasons);
        cx.subscribe(&analysis, move |_, event: &AnalysisEvent, _| {
            if let AnalysisEvent::Updated { analysis, .. } = event {
                reasons
                    .borrow_mut()
                    .push(analysis.layers[CheckLayer::Registry.index()].clone());
            }
        })
    });
    cx.run_until_parked();
    let seen = reasons.borrow().clone();
    assert_eq!(
        seen.first(),
        Some(&LayerState::Unavailable(LayerReason::RegistryLoading))
    );
    let Some(last) = analysis.read_with(cx, |analysis, _| analysis.snapshot(id)) else {
        panic!("published");
    };
    let project_file = LayerState::Unavailable(LayerReason::ProjectFile(not_toml(
        &scratch.root().join("프로젝트").join("hbstudio.toml"),
    )));
    assert_eq!(
        last.layers,
        [LayerState::Done, project_file.clone(), project_file]
    );
    assert_eq!(last.key.registry, None);
    scratch.finish();
}

/// The cause each kind of project file fault gives after the reason's words, in both languages
/// (package FX-GEN-W, FX-UI1b request 2; `hbs_workspace.md` 27.40.1 item 5): the search's own
/// words or the system's after the OS raw marker (package UXR-FIN2), the file's read error, its first error finding with its line and how
/// many more. Catches: a fault shown without its cause, a cause in one language only, the
/// words of another fault, an exceeded input limit in English or called the system's message
/// (package FU-LANG).
#[test]
fn each_project_file_fault_is_said_after_the_reason_in_both_languages() {
    use hbs_files::FindProjectError;
    use hbs_schema::language::Language;
    let path = std::path::Path::new(r"C:\hbs-fixture\프로젝트\hbstudio.toml");
    let findings = |text: &str, at: &str| {
        let start = text.find(at).unwrap_or_else(|| panic!("{at} in {text}"));
        let error = |message: &str| {
            Diagnostic::paired(
                Severity::Error,
                Layer::Structure,
                hbs_schema::DiagnosticKind("key-unknown"),
                ByteRange {
                    start,
                    end: start + at.len(),
                },
                hbs_schema::language::LocalizedText::raw(message.to_owned()),
                hbs_schema::DiagnosticData::None,
            )
        };
        hbs_workspace::FileFindings {
            path: Arc::from(path),
            diagnostics: Arc::from([error("first"), error("second")]),
            text: Arc::from(text),
        }
    };
    let cases = [
        (
            ProjectFileFault::Search(FindProjectError::NotAbsolute),
            "The open folder's path is not absolute",
            "연 폴더의 경로가 절대 경로가 아님",
        ),
        (
            ProjectFileFault::Search(FindProjectError::ParentSegment),
            "The open folder's path has a .. segment",
            "연 폴더의 경로에 .. 조각이 있음",
        ),
        (
            ProjectFileFault::Search(FindProjectError::Read {
                path: std::path::PathBuf::from(r"C:\hbs-fixture"),
                detail: "access denied".to_owned(),
            }),
            // The system's message after its raw marker (package UXR-FIN2).
            r"C:\hbs-fixture: OS raw text: access denied",
            r"C:\hbs-fixture: 운영체제 원문: access denied",
        ),
        (
            ProjectFileFault::File {
                path: Arc::from(path),
                problem: ProjectFileProblem::Unreadable(hbs_workspace::IoFailure {
                    kind: std::io::ErrorKind::PermissionDenied,
                    os_code: Some(5),
                    message: "access denied (os error 5)".to_owned(),
                }),
            },
            r"C:\hbs-fixture\프로젝트\hbstudio.toml: OS raw text: access denied (os error 5)",
            r"C:\hbs-fixture\프로젝트\hbstudio.toml: 운영체제 원문: access denied (os error 5)",
        ),
        // The exceeded input limit in the reason's language, as the limit's words and not as
        // the system's message (package FU-LANG).
        (
            ProjectFileFault::File {
                path: Arc::from(path),
                problem: ProjectFileProblem::Limit(hbs_workspace::InputLimitExceeded::Bytes {
                    size: 2_097_153,
                    limit: 2_097_152,
                }),
            },
            r"C:\hbs-fixture\프로젝트\hbstudio.toml: Unavailable (input limit): size 2097153 bytes, limit 2097152 bytes",
            r"C:\hbs-fixture\프로젝트\hbstudio.toml: 쓸 수 없음(입력 한도): 크기 2097153바이트, 한도 2097152바이트",
        ),
        (
            ProjectFileFault::File {
                path: Arc::from(path),
                problem: ProjectFileProblem::Limit(hbs_workspace::InputLimitExceeded::Line {
                    line: 3,
                    size: 65_537,
                    limit: 65_536,
                }),
            },
            r"C:\hbs-fixture\프로젝트\hbstudio.toml: Unavailable (input limit): line 3 is 65537 bytes, limit 65536 bytes",
            r"C:\hbs-fixture\프로젝트\hbstudio.toml: 쓸 수 없음(입력 한도): 3행 길이 65537바이트, 한도 65536바이트",
        ),
        (
            ProjectFileFault::File {
                path: Arc::from(path),
                problem: ProjectFileProblem::Decode(findings("schema = 1\nwhat = 2\n", "what")),
            },
            "hbstudio.toml:2: first and 1 more",
            "hbstudio.toml:2: first 외 1건",
        ),
    ];
    for (fault, english, korean) in cases {
        let reason = LayerReason::ProjectFile(fault);
        assert_eq!(
            hbs_workspace::layer_reason_with_cause_in(&reason, Language::English),
            format!("problem with the project file · {english}")
        );
        assert_eq!(
            hbs_workspace::layer_reason_with_cause_in(&reason, Language::Korean),
            format!("프로젝트 파일에 문제가 있음 · {korean}")
        );
        // The short words stay without the cause.
        assert_eq!(
            hbs_workspace::layer_reason_text_in(&reason, Language::Korean),
            "프로젝트 파일에 문제가 있음"
        );
    }
}

/// A context change makes the bench layer stale at once, and only it (27.31 item 6); the next
/// analysis makes it current again, run with the new profile. Taking the profile away again
/// makes it `NoDutProfile`.
#[gpui::test]
fn a_context_change_makes_the_bench_layer_stale_then_current(cx: &mut TestAppContext) {
    let scratch = Scratch::new("derived-context");
    let packs = product_place(&scratch);
    let example = example_project(&scratch);
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    let id = open(&services, &example.join("tests").join("boot.hbt"), cx);
    let before = published(&services, id, cx);
    assert_eq!(
        before.layers[CheckLayer::Bench.index()],
        LayerState::Unavailable(LayerReason::NoDutProfile)
    );
    let events = Recorder::<AnalysisEvent>::new(&services.analysis, cx);
    choose_profile(
        &services,
        Some(&example.join("duts").join("ecu_a.dut.toml")),
        cx,
    );
    assert_eq!(events.take(), [AnalysisEvent::Stale { id }]);
    let fresh = |services: &Services, analysis: &DocumentAnalysis, cx: &mut TestAppContext| {
        let Some(now) = services
            .analysis
            .read_with(cx, |service, _| service.now(id))
        else {
            panic!("open");
        };
        freshness(&analysis.key, &now)
    };
    assert_eq!(
        fresh(&services, &before, cx),
        [Freshness::Current, Freshness::Current, Freshness::Stale]
    );
    cx.run_until_parked();
    let after = published(&services, id, cx);
    assert_eq!(after.key.context, before.key.context + 1);
    assert_eq!(after.key.revision, before.key.revision);
    assert_eq!(fresh(&services, &after, cx), [Freshness::Current; 3]);
    assert_eq!(
        after.layers,
        [LayerState::Done, LayerState::Done, LayerState::Done]
    );
    assert!(after.plan.is_some());
    // The same revision: its text layer is the published one.
    assert!(Arc::ptr_eq(&after.tokens, &before.tokens));
    let _ = events.take();
    choose_profile(&services, None, cx);
    assert_eq!(events.take(), [AnalysisEvent::Stale { id }]);
    cx.run_until_parked();
    let without = published(&services, id, cx);
    assert_eq!(
        without.layers[CheckLayer::Bench.index()],
        LayerState::Unavailable(LayerReason::NoDutProfile)
    );
    assert_eq!(without.plan, None);
    // A keystroke while the profile is chosen again: the text and all layers stale at once.
    choose_profile(
        &services,
        Some(&example.join("duts").join("ecu_a.dut.toml")),
        cx,
    );
    cx.run_until_parked();
    let chosen = published(&services, id, cx);
    let _ = events.take();
    type_at_end(&services, id, "\n", cx);
    assert_eq!(events.take(), [AnalysisEvent::Stale { id }]);
    assert_eq!(fresh(&services, &chosen, cx), [Freshness::Stale; 3]);
    cx.run_until_parked();
    scratch.finish();
}
