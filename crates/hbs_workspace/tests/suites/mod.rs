//! Package SUITE-G (ADR 0058, `hbs_workspace.md` "SUITE-G"): the run suite files of a project.
//! The scan reads what each suite file declares, its paths resolved as the engine resolves them,
//! or the first error of its decoder where it stands; an open suite document shows the decoder's
//! findings; and the run input digest the workspace puts together for a suite run is the one the
//! engine checks. The project is the regression project `fixtures/s1/project` with
//! `fixtures/s11/suites/project` laid over it, as `hbs_cli`'s suite tests lay it; the refused
//! suites are the hand files of `fixtures/s11/suites/refused`. No `hbs.exe` is started.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::TestAppContext;
use hbs_schema::StopOn;
use hbs_schema::language::Language;
use hbs_workspace::{ProjectState, ProjectSuite, RunInputsState, SuiteFacts};

use crate::support::{Scratch, Services, copy_folder, frozen_product_place};

/// The repository's file `relative`.
fn fixture(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(relative)
}

/// Copies the file `from` to `to`; the test made the folder.
fn copy(from: &Path, to: &Path) {
    if let Err(error) = fs::copy(from, to) {
        panic!("copying {} failed: {error}", from.display());
    }
}

/// The regression project with the suite project laid over it, and the refused suites (with the
/// scope file one of them names) in its `suites` folder.
fn project(scratch: &Scratch) -> PathBuf {
    let project = copy_folder(scratch, &fixture("fixtures/s1/project"), "project");
    let suites = project.join("suites");
    if let Err(error) = fs::create_dir(&suites) {
        panic!("creating {} failed: {error}", suites.display());
    }
    for name in ["nightly.suite.toml", "common.hbt"] {
        copy(
            &fixture("fixtures/s11/suites/project/suites").join(name),
            &suites.join(name),
        );
    }
    for name in [
        "duplicate_entry.suite.toml",
        "name.suite.toml",
        "path_form.suite.toml",
        "scope_test.suite.toml",
        "scope_test.hbt",
        "stop_word.suite.toml",
    ] {
        copy(
            &fixture("fixtures/s11/suites/refused").join(name),
            &suites.join(name),
        );
    }
    project
}

/// The services over the frozen product place (the packs of `hbs_cli`'s frozen install) with
/// `project` open, the scan and the registry built.
fn services(scratch: &Scratch, project: &Path, cx: &mut TestAppContext) -> Services {
    let services = Services::new(&frozen_product_place(scratch), cx);
    cx.run_until_parked();
    super::derived::open_folder(&services, project, cx);
    services
}

/// What the placed scan read of the suite file `name` in the project's `suites` folder.
fn scanned(services: &Services, name: &str, cx: &mut TestAppContext) -> ProjectSuite {
    let state = services.project.read_with(cx, |project, _| project.state());
    let ProjectState::Ready(snapshot) = state.as_ref() else {
        panic!("the scan is not placed: {state:?}");
    };
    let relative = Path::new("suites").join(name);
    let entry = (0u32..)
        .zip(snapshot.entries())
        .find(|(_, entry)| *entry.path == *relative)
        .map(|(number, _)| number)
        .unwrap_or_else(|| panic!("{name} is not listed"));
    match snapshot.suite(entry) {
        Some(suite) => suite.clone(),
        None => panic!("{name} has no suite facts"),
    }
}

/// Acceptance (탐색기의 묶음 파일): the scan reads `nightly.suite.toml` as the engine decodes and
/// resolves it: its name, its two entries in entry order as the absolute paths of the test files
/// under the project (the suite's `../tests/...` taken), its scope file beside it, its stop policy
/// and no DUT profile. Each refused suite is unavailable with the first error of its decoder at
/// the line and column of its hand diagnostics (`*.diag`), in both languages; the suite whose
/// scope file holds a test decodes (that is the plan's refusal, `suite-scope-test`, not the
/// file's). Catches: an entry resolved from the project root or with its `..` kept (the engine
/// refuses it, `suite_entries`), the entries reordered, a refused suite shown as readable or with
/// another place, a file other than a suite read as one.
#[gpui::test]
fn the_scan_reads_each_suite_file_as_the_engine_decodes_it(cx: &mut TestAppContext) {
    let scratch = Scratch::new("suite-g-scan");
    let project = project(&scratch);
    let services = services(&scratch, &project, cx);
    let ProjectSuite::Ready(nightly) = scanned(&services, "nightly.suite.toml", cx) else {
        panic!("nightly is not read");
    };
    let at = |relative: &str| Arc::from(std::path::absolute(project.join(relative)).unwrap());
    assert_eq!(
        *nightly,
        SuiteFacts {
            name: Arc::from("nightly"),
            entries: vec![
                hbs_workspace::SuiteEntryFacts {
                    file: at("tests/fail_current.hbt"),
                    tags: Arc::from([]),
                    tests: Arc::from([]),
                },
                hbs_workspace::SuiteEntryFacts {
                    file: at("tests/pass.hbt"),
                    tags: Arc::from([]),
                    tests: Arc::from([]),
                },
            ]
            .into(),
            scope: Some(at("suites/common.hbt")),
            stop_on: Arc::from([StopOn::Fail]),
            duts: None,
        }
    );
    for (name, place) in [
        ("duplicate_entry.suite.toml", "8:8 · "),
        ("name.suite.toml", "2:8 · "),
        ("path_form.suite.toml", "5:8 · "),
        ("stop_word.suite.toml", "3:12 · "),
    ] {
        let ProjectSuite::Unavailable(words) = scanned(&services, name, cx) else {
            panic!("{name} is read as a suite");
        };
        for lang in Language::ALL {
            let text = words.text(lang);
            assert!(
                text.starts_with(place) && text.len() > place.len(),
                "{name}: {text}"
            );
        }
        assert_ne!(words.english, words.korean, "{name}: one language only");
    }
    let ProjectSuite::Ready(scope_test) = scanned(&services, "scope_test.suite.toml", cx) else {
        panic!("scope_test does not decode");
    };
    assert_eq!(scope_test.scope, Some(at("suites/scope_test.hbt")));
    scratch.finish();
}

/// Acceptance (엔진 제어의 묶음 시작): the run input digest the workspace puts together for the
/// run of `nightly` on `board_a` from the read of the suite and the prepared inputs of its two
/// entries is the hand digest the engine accepts (`fixtures/s11/suites/start.lines`, body 1,
/// `input_sha256`), and the read names the suite file and its scope file with the digests of the
/// hand record's header. Catches: the scope's line or the suite's line left out, the entries'
/// digests in another order, each entry's own digest taken for the suite's (the engine refuses
/// the start with `digest_mismatch`).
#[gpui::test]
fn a_suite_runs_digest_is_the_one_the_engine_checks(cx: &mut TestAppContext) {
    let scratch = Scratch::new("suite-g-digest");
    let project = project(&scratch);
    let services = services(&scratch, &project, cx);
    super::derived::set_profile(
        &services,
        Some(&project.join("duts").join("board_a.dut.toml")),
        cx,
    );
    let mut readies = Vec::new();
    for test in ["fail_current.hbt", "pass.hbt"] {
        let id = super::derived::open(&services, &project.join("tests").join(test), cx);
        match services.analysis.read_with(cx, |a, _| a.run_inputs(id)) {
            RunInputsState::Ready(ready) => readies.push(ready),
            other => panic!("{test}: {other:?}"),
        }
    }
    let read = hbs_workspace::read_suite(&project.join("suites").join("nightly.suite.toml"))
        .unwrap_or_else(|words| panic!("{words:?}"));
    let digests: Vec<&str> = read.files().map(|file| file.digest.as_str()).collect();
    assert_eq!(
        digests,
        [
            "sha256:4525ab372d6cf15d4a9e56aca5db3beb423c21a2addf3554e69b44d981e482b5",
            "sha256:362952ef82d3f8b9fa055be0059fedfc25c541425929c63096d1e1e9f4b05253",
        ]
    );
    let digest = hbs_workspace::suite_run_digest(&read, &readies).unwrap();
    assert_eq!(
        digest.as_str(),
        "sha256:25d0d49a8d26c5d6ec953b9879adf5b03c7b09c1b54c07dd46c7a0a2dee50181"
    );
    // The entries in the other order are another run: the digest differs.
    readies.reverse();
    assert_ne!(
        hbs_workspace::suite_run_digest(&read, &readies).unwrap(),
        digest
    );
    assert_eq!(hbs_workspace::suite_run_digest(&read, &[]), None);
    scratch.finish();
}

/// Acceptance (묶음 파일의 진단): an open suite document's registry layer is the suite decoder's
/// findings with the name its file name gives: the unknown stop word where it stands, the name
/// that is not the file's. A readable suite has none. Catches: a suite document read as `Other`
/// (no finding at all), the decoder run without the file's name (no `name-mismatch`).
#[gpui::test]
fn an_open_suite_document_shows_its_decoders_findings(cx: &mut TestAppContext) {
    let scratch = Scratch::new("suite-g-findings");
    let project = project(&scratch);
    let services = services(&scratch, &project, cx);
    for (name, kind, covered) in [
        ("stop_word.suite.toml", "word-unknown", "\"warn\""),
        ("name.suite.toml", "name-mismatch", "\"nightly\""),
    ] {
        let id = super::derived::open(&services, &project.join("suites").join(name), cx);
        let analysis = super::derived::published(&services, id, cx);
        let text = super::derived::text_of(&services, id, cx);
        let found: Vec<(&str, &str)> = analysis
            .findings
            .iter()
            .map(|finding| {
                let range = finding.diagnostic.range;
                (
                    finding.diagnostic.kind.0,
                    &text.as_str()[range.start..range.end],
                )
            })
            .collect();
        assert!(found.contains(&(kind, covered)), "{name}: {found:?}");
    }
    let id = super::derived::open(
        &services,
        &project.join("suites").join("nightly.suite.toml"),
        cx,
    );
    let analysis = super::derived::published(&services, id, cx);
    assert!(analysis.findings.is_empty(), "{:?}", analysis.findings);
    scratch.finish();
}
