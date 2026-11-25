//! Package FX-GEN-W (judgments D-19 to D-23, GEN-X-05): the bench layer of the regression
//! project of the generality review (`fixtures/s8/multi_profile`) holds a test against the same
//! profiles, procedure files and roles as `hbs check` does. The expectations are the ones
//! `crates/hbs_cli/tests/fx_gen` holds `hbs check` to for the same file and the same profile,
//! copied by hand: its exit code (0: no finding of severity error or unresolved; 1: some) and
//! the words it names. The lines are this project's, counted by hand. No `hbs.exe` is started.
//!
//! The three columns are the procedure group of a listed profile (D-19, D-22, D-23), a removed
//! profile (D-21) and a role only tests that do not apply use (D-20); the variants remove a
//! board and add one, as the command line's do. A bench file that names a removed profile is
//! warned on that name (GEN-X-05).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::TestAppContext;
use hbs_schema::language::Language;
use hbs_schema::{DiagnosticData, Severity};
use hbs_text::TextDocument;
use hbs_workspace::{CheckLayer, DocumentAnalysis, DocumentId, LayerState};

use super::{open, open_folder, published, set_profile, text_of};
use crate::support::{Scratch, Services, copy_folder, product_place};

/// The regression project, copied into the scratch folder as `project`.
fn project(scratch: &Scratch) -> PathBuf {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/s8/multi_profile");
    copy_folder(scratch, &fixture, "project")
}

/// One finding as the command line's check would count and say it: its kind, its 1-based line,
/// the profile its data names, and its English words.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Said {
    kind: &'static str,
    line: usize,
    profile: Option<String>,
    words: String,
}

/// The 1-based line of `offset` in `text`.
fn line_of(text: &TextDocument, offset: usize) -> usize {
    text.as_str()
        .get(..offset)
        .map_or(1, |head| head.matches('\n').count() + 1)
}

/// The findings of the registry and bench layers of `analysis` whose severity is in `of`, in
/// line order: what one binding of `hbs check` gives the test file.
fn said(analysis: &DocumentAnalysis, text: &TextDocument, of: &[Severity]) -> Vec<Said> {
    let mut found: Vec<Said> = analysis
        .findings
        .iter()
        .filter(|finding| finding.layer != CheckLayer::Text)
        .filter(|finding| of.contains(&finding.diagnostic.severity))
        .map(|finding| Said {
            kind: finding.diagnostic.kind.0,
            line: line_of(text, finding.diagnostic.range.start),
            profile: match &finding.diagnostic.data {
                DiagnosticData::Profile { profile, .. } => Some(profile.as_str().to_owned()),
                _ => None,
            },
            words: finding.diagnostic.message_in(Language::English).to_owned(),
        })
        .collect();
    found.sort_by_key(|said| said.line);
    found
}

/// The findings `hbs check` counts in its exit code (20.5 item 4).
const COUNTED: [Severity; 2] = [Severity::Error, Severity::Unresolved];

/// The open test files of the project, by name, each opened once.
struct Tests {
    project: PathBuf,
    open: HashMap<&'static str, DocumentId>,
}

impl Tests {
    fn new(project: &Path) -> Tests {
        Tests {
            project: project.to_path_buf(),
            open: HashMap::new(),
        }
    }

    /// The published analysis of `tests/<file>.hbt` with `duts/<dut>.dut.toml` in the context,
    /// and its text; all three layers ran.
    fn analysed(
        &mut self,
        services: &Services,
        file: &'static str,
        dut: &str,
        cx: &mut TestAppContext,
    ) -> (Arc<DocumentAnalysis>, Arc<TextDocument>) {
        let profile = self.project.join("duts").join(format!("{dut}.dut.toml"));
        set_profile(services, Some(&profile), cx);
        let id = match self.open.get(file) {
            Some(id) => *id,
            None => {
                let path = self.project.join("tests").join(format!("{file}.hbt"));
                let id = open(services, &path, cx);
                self.open.insert(file, id);
                id
            }
        };
        let analysis = published(services, id, cx);
        assert_eq!(
            analysis.layers,
            [const { LayerState::Done }; 3],
            "{file} × {dut}"
        );
        assert!(analysis.plan.is_some(), "{file} × {dut}");
        (analysis, text_of(services, id, cx))
    }

    /// The counted findings of `file` with `dut`: none where `hbs check` exits 0.
    fn counted(
        &mut self,
        services: &Services,
        file: &'static str,
        dut: &str,
        cx: &mut TestAppContext,
    ) -> Vec<Said> {
        let (analysis, text) = self.analysed(services, file, dut, cx);
        said(&analysis, &text, &COUNTED)
    }

    /// The findings of `file` with `dut` on a profile a `duts` line names that is not there or
    /// cannot be read (judgment D-21), whatever their severity.
    fn on_names(
        &mut self,
        services: &Services,
        file: &'static str,
        dut: &str,
        cx: &mut TestAppContext,
    ) -> Vec<Said> {
        let (analysis, text) = self.analysed(services, file, dut, cx);
        said(
            &analysis,
            &text,
            &[
                Severity::Error,
                Severity::Unresolved,
                Severity::Warning,
                Severity::Hint,
            ],
        )
        .into_iter()
        .filter(|said| said.kind.starts_with("dut-profile-"))
        .collect()
    }
}

/// The services over the product place with the copied project open.
fn services(scratch: &Scratch, project: &Path, cx: &mut TestAppContext) -> Services {
    let services = Services::new(&product_place(scratch), cx);
    cx.run_until_parked();
    open_folder(&services, project, cx);
    services
}

/// Column one (D-19, D-22, D-23): each listed profile is held against its own procedure files,
/// with the imports of a procedure file and a farther layer's procedure file, and its own roles.
/// `hbs check` exits 0 for `nova_can` on both nova boards (`dut.boot` of the listed board),
/// for `procedures` on every board (`settle` from the import of nova_base's procedure file,
/// `purge` from that farther layer), and 1 for `selftest_listed` on nova_a and on orion, where
/// it says nova_a's missing `selftest` and, on orion, nova_a's missing role with nova_a's name.
/// Catches: a listed profile bound without its procedure files (`unresolved` on line 26 of
/// `nova_can`), a farther layer or a procedure file's import not given to the plan (`unresolved`
/// on lines 12 and 18 of `procedures`), the old `build` without `ProcedureLayers`.
#[gpui::test]
fn a_listed_profile_is_held_against_its_own_procedures_and_roles(cx: &mut TestAppContext) {
    let scratch = Scratch::new("multi-profile-procedures");
    let project = project(&scratch);
    let services = services(&scratch, &project, cx);
    let mut tests = Tests::new(&project);
    for (file, dut) in [
        ("nova_can", "nova_a"),
        ("nova_can", "nova_b"),
        ("procedures", "nova_a"),
        ("procedures", "nova_b"),
        ("procedures", "orion"),
        ("all_boards", "nova_a"),
        ("all_boards", "nova_b"),
        ("all_boards", "orion"),
        ("listed", "nova_a"),
        ("listed", "orion"),
    ] {
        assert_eq!(
            tests.counted(&services, file, dut, cx),
            [],
            "{file} × {dut}: hbs check exits 0"
        );
    }
    // nova_b's plan expands `settle` from the import of its parent layer's procedure file
    // (D-22): `hbs plan` shows its `wait 12 ms`.
    let (analysis, _) = tests.analysed(&services, "procedures", "nova_b", cx);
    let Some(plan) = &analysis.plan else {
        panic!("procedures × nova_b has a plan");
    };
    assert!(hbs_plan::render(plan).contains("wait 12 ms"));
    let missing_selftest = "DUT profile nova_a: its procedure file has no group selftest.";
    let nova_a = tests.counted(&services, "selftest_listed", "nova_a", cx);
    assert_eq!(
        nova_a
            .iter()
            .map(|said| (said.kind, said.line))
            .collect::<Vec<_>>(),
        [("role-undeclared", 1), ("unresolved", 11)],
        "{nova_a:#?}"
    );
    assert!(nova_a[1].words.starts_with(missing_selftest), "{nova_a:#?}");
    let orion = tests.counted(&services, "selftest_listed", "orion", cx);
    assert_eq!(
        orion
            .iter()
            .map(|said| (said.kind, said.line, said.profile.as_deref()))
            .collect::<Vec<_>>(),
        [
            ("role-undeclared", 1, Some("nova_a")),
            ("unresolved", 11, Some("nova_a")),
        ],
        "{orion:#?}"
    );
    assert!(
        orion[0]
            .words
            .starts_with("DUT profile nova_a does not declare the role btn."),
        "{orion:#?}"
    );
    assert!(orion[1].words.starts_with(missing_selftest), "{orion:#?}");
    scratch.finish();
}

/// Column three (D-20): a role only tests that do not apply on the run's profile use is no
/// error. `hbs check` exits 0 for `nova_can` on orion (`uses can bus`), `orion_io` on both nova
/// boards (`uses lab.gpio btn`) and `limits_orion` on nova_a, and says no `role-undeclared`.
/// Catches: `role-undeclared` on a `uses` line of a role of the other board.
#[gpui::test]
fn a_role_only_skipped_tests_use_is_no_error(cx: &mut TestAppContext) {
    let scratch = Scratch::new("multi-profile-roles");
    let project = project(&scratch);
    let services = services(&scratch, &project, cx);
    let mut tests = Tests::new(&project);
    for (file, dut) in [
        ("nova_can", "orion"),
        ("orion_io", "nova_a"),
        ("orion_io", "nova_b"),
        ("orion_io", "orion"),
        ("limits_orion", "nova_a"),
    ] {
        assert_eq!(
            tests.counted(&services, file, dut, cx),
            [],
            "{file} × {dut}: hbs check exits 0"
        );
    }
    scratch.finish();
}

/// Column two and the variants (D-21, D-27's board added): nova_b and its procedure file
/// removed, the files that name it in `duts` warn on that name with its cause and nothing is
/// counted (`hbs check` exits 0 and says `warning[dut-profile-unknown] DUT profile nova_b:
/// missing (there is no profile of this name).`), on each `duts` line that names it; a file that
/// does not name it says nothing. A board added (nova_c extends nova_base) checks the common
/// files clean, and the boards there before answer as before. Catches: the layer that was
/// `ProfileNotLoaded` as a whole, a missing profile said as unreadable, a warning on a line
/// that does not name the profile.
#[gpui::test]
fn a_removed_board_is_a_warning_on_its_name_and_an_added_board_checks_clean(
    cx: &mut TestAppContext,
) {
    let scratch = Scratch::new("multi-profile-variants");
    let project = project(&scratch);
    let services = services(&scratch, &project, cx);
    for removed in ["nova_b.dut.toml", "nova_b.proc.hbt"] {
        if let Err(error) = std::fs::remove_file(project.join("duts").join(removed)) {
            panic!("removing {removed} failed: {error}");
        }
    }
    // A new scan is a new input generation: the files beside the documents are read again.
    open_folder(&services, &project, cx);
    let mut tests = Tests::new(&project);
    let missing = "DUT profile nova_b: missing (there is no profile of this name).";
    for (file, lines) in [("listed", &[10][..]), ("nova_can", &[25, 34][..])] {
        assert_eq!(
            tests.counted(&services, file, "nova_a", cx),
            [],
            "{file} × nova_a: hbs check exits 0"
        );
        let said = tests.on_names(&services, file, "nova_a", cx);
        assert_eq!(
            said.iter()
                .map(|said| (said.kind, said.line))
                .collect::<Vec<_>>(),
            lines
                .iter()
                .map(|line| ("dut-profile-unknown", *line))
                .collect::<Vec<_>>(),
            "{file}: {said:#?}"
        );
        for said in &said {
            assert!(said.words.starts_with(missing), "{said:#?}");
        }
    }
    assert_eq!(tests.counted(&services, "all_boards", "orion", cx), []);
    assert_eq!(tests.on_names(&services, "all_boards", "orion", cx), []);
    // A board added.
    let nova_c = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/s8/multi_profile_variants/added/duts/nova_c.dut.toml");
    if let Err(error) = std::fs::copy(&nova_c, project.join("duts").join("nova_c.dut.toml")) {
        panic!("copying nova_c failed: {error}");
    }
    open_folder(&services, &project, cx);
    for (file, dut) in [
        ("all_boards", "nova_c"),
        ("nova_can", "nova_c"),
        ("all_boards", "nova_a"),
    ] {
        assert_eq!(
            tests.counted(&services, file, dut, cx),
            [],
            "{file} × {dut}: hbs check exits 0"
        );
    }
    scratch.finish();
}

/// The saved run inputs of a test whose `duts` lines name another profile are the files the
/// command line's loader collects (`hbs_cli.md` 20.4 A8, A12; judgments D-19, D-21): after the
/// run's own files, each listed profile's chain, then its procedure files (nearest layer
/// first, each followed by the files its imports reach). With that profile removed, the inputs
/// are still ready and name none of its files. Catches: listed profiles' procedure files left
/// out of the digest (the app's digest then differs from the command line's), a removed listed
/// profile that makes the run inputs unavailable.
#[gpui::test]
fn the_run_inputs_name_the_listed_profiles_as_the_command_line_does(cx: &mut TestAppContext) {
    let scratch = Scratch::new("multi-profile-run-inputs");
    let project = project(&scratch);
    let services = services(&scratch, &project, cx);
    let mut tests = Tests::new(&project);
    let names = |services: &Services, tests: &Tests, cx: &mut TestAppContext| {
        let Some(id) = tests.open.get("nova_can").copied() else {
            panic!("nova_can is open");
        };
        let state = services.analysis.read_with(cx, |a, _| a.run_inputs(id));
        let hbs_workspace::RunInputsState::Ready(ready) = state else {
            panic!("the run inputs are not ready: {state:?}");
        };
        ready
            .files
            .iter()
            .map(|input| {
                input
                    .path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default()
            })
            .collect::<Vec<_>>()
    };
    tests.analysed(&services, "nova_can", "nova_a", cx);
    let own = [
        "nova_can.hbt",
        "nova_a.dut.toml",
        "nova_base.dut.toml",
        "nova.sim.toml",
        "common.hbt",
        "nova.proc.hbt",
        "family.hbt",
    ];
    let mut with_nova_b: Vec<&str> = own.to_vec();
    with_nova_b.extend([
        "nova_b.dut.toml",
        "nova_base.dut.toml",
        "nova_b.proc.hbt",
        "nova.proc.hbt",
        "family.hbt",
    ]);
    assert_eq!(names(&services, &tests, cx), with_nova_b);
    for removed in ["nova_b.dut.toml", "nova_b.proc.hbt"] {
        if let Err(error) = std::fs::remove_file(project.join("duts").join(removed)) {
            panic!("removing {removed} failed: {error}");
        }
    }
    open_folder(&services, &project, cx);
    tests.analysed(&services, "nova_can", "nova_a", cx);
    assert_eq!(names(&services, &tests, cx), own);
    scratch.finish();
}

/// GEN-X-05: a bench file whose `[dut.<name>.wiring]` names a profile the project does not have
/// is warned on that name, in its registry layer, with the profile's name in both languages; a
/// name the project has is not. The profile removed and the folder scanned again, the name
/// left behind is warned; the bench file's other findings are the decoder's. Catches: a bench
/// file not held against the project's profiles (before FX-GEN-W, no finding at all).
#[gpui::test]
fn a_bench_file_that_names_a_removed_profile_is_warned_on_that_name(cx: &mut TestAppContext) {
    let scratch = Scratch::new("multi-profile-bench");
    let project = project(&scratch);
    let bench = scratch.write(
        &["project", "benches", "desk.bench.toml"],
        b"schema = 1\nname = \"desk\"\n\n[dut.nova_a.wiring]\nmain = \"psu.ch1\"\n\n[dut.nova_b.wiring]\nmain = \"psu.ch1\"\n",
    );
    let services = services(&scratch, &project, cx);
    let id = open(&services, &bench, cx);
    let warned = |services: &Services, cx: &mut TestAppContext| {
        let analysis = published(services, id, cx);
        assert_eq!(
            analysis.layers[CheckLayer::Registry.index()],
            LayerState::Done
        );
        let text = text_of(services, id, cx);
        analysis
            .findings
            .iter()
            .filter(|finding| finding.diagnostic.kind.0 == "dut-profile-unknown")
            .map(|finding| {
                let range = finding.diagnostic.range;
                (
                    finding.layer,
                    finding.diagnostic.severity,
                    line_of(&text, range.start),
                    text.as_str()[range.start..range.end].to_owned(),
                    finding.diagnostic.message_in(Language::English).to_owned(),
                    finding.diagnostic.message_in(Language::Korean).to_owned(),
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(warned(&services, cx), []);
    if let Err(error) = std::fs::remove_file(project.join("duts").join("nova_b.dut.toml")) {
        panic!("removing nova_b failed: {error}");
    }
    open_folder(&services, &project, cx);
    assert_eq!(
        warned(&services, cx),
        [(
            CheckLayer::Registry,
            Severity::Warning,
            7,
            "nova_b".to_owned(),
            "DUT profile nova_b: missing (there is no profile of this name in the project)."
                .to_owned(),
            "DUT 프로필 `nova_b`이 없다(프로젝트에 이 이름의 프로필이 없다).".to_owned(),
        )]
    );
    scratch.finish();
}
