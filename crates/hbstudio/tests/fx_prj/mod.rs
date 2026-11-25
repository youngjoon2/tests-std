//! Package FX-PRJ (FR-UXA-45, FR-GAP-19; judgment 96 wave 3, closing ADR 0032 Q) through the
//! assembly: the palette command `문제: 프로젝트 검사` brings the problems panel forward and checks
//! every test file of the open project with the chosen DUT profile. The service's own rules
//! stand in `hbs_workspace` (`tests/project_check`), the section's in `hbs_view_problems`
//! (`tests/problems/fx_prj.rs`); here is what only the assembled app shows: a file no tab has
//! open checked as `hbs check` checks it, the report turning `낡음` when the profile file is
//! saved, the bound on the number of files said with the number left, a finding's row opening
//! its file at its line, and the section's words in both languages.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{Entity, Focusable, TestAppContext};
use hbs_schema::Severity;
use hbs_text::{ByteRange, Patch};
use hbs_view_problems::{ProblemsView, ProjectFrame};
use hbs_workspace::{CheckedText, EditMerge, Freshness, Language};

use crate::lang::{assert_painted, set_language};
use crate::scenario::{self as editor, document_at, run_title};
use crate::support::{AppHarness, ScratchApp};

/// Copies the folder `from` into `to`, files and folders.
fn copy_tree(from: &Path, to: &Path) {
    if let Err(error) = fs::create_dir_all(to) {
        panic!("creating {} failed: {error}", to.display());
    }
    let entries = fs::read_dir(from).unwrap_or_else(|e| panic!("{}: {e}", from.display()));
    for entry in entries {
        let entry = entry.unwrap_or_else(|e| panic!("{}: {e}", from.display()));
        let target = to.join(entry.file_name());
        let kind = entry
            .file_type()
            .unwrap_or_else(|e| panic!("{}: {e}", entry.path().display()));
        if kind.is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), &target)
                .unwrap_or_else(|e| panic!("{}: {e}", entry.path().display()));
        }
    }
}

/// The scratch app with the std pack in its product place, the screen language Korean, and
/// `fill` writing its project; the assembly started with that folder open and settled.
fn launch(cx: &mut TestAppContext, scratch: &ScratchApp, fill: impl FnOnce(&Path)) -> AppHarness {
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    copy_tree(
        &hbs_workspace::fixtures::product_place(),
        scratch.product_place(),
    );
    fill(scratch.project_root());
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, scratch.inputs_with_packs())
        .unwrap_or_else(|error| panic!("starting assembly: {error:?}"));
    h.settle();
    let root = scratch.project_root().to_path_buf();
    h.update(|a, cx| a.open_folder(&root, cx))
        .unwrap_or_else(|error| panic!("opening the project: {error:?}"));
    h.settle();
    h
}

/// The regression project of the generality review (`fixtures/s8/multi_profile`).
fn multi_profile(root: &Path) {
    copy_tree(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/s8/multi_profile"),
        root,
    );
}

/// Chooses the DUT profile `duts/<name>.dut.toml` of the project.
fn choose(h: &mut AppHarness, scratch: &ScratchApp, name: &str) -> PathBuf {
    let profile = scratch.project_path(&format!("duts/{name}.dut.toml"));
    let chosen: Arc<Path> = Arc::from(profile.as_path());
    h.update(|a, cx| {
        a.models()
            .context()
            .update(cx, |context, cx| context.set(Some(chosen), None, None, cx))
    });
    h.settle();
    profile
}

/// Runs the palette command as a person does, in the window's language, and lets it end.
fn check_project(h: &mut AppHarness) {
    let title = h.read(
        |a, cx| match a.models().settings().read(cx).snapshot().language() {
            Language::English => "Problems: Check project",
            Language::Korean => "문제: 프로젝트 검사",
        },
    );
    run_title(h, title);
    h.settle();
    h.main_window().draw();
}

fn panel(h: &AppHarness) -> Entity<ProblemsView> {
    h.read(|a, _| a.problems_view())
        .unwrap_or_else(|| panic!("the problems panel is made"))
}

/// Scrolls the project section's tree to its row `id` and draws. The section's head has the
/// line of the files a declaration leaves out since FX-UI3, so a low panel shows a row fewer.
fn reveal(h: &mut AppHarness, id: &str) {
    let tree = h.cx.read(|cx| panel(h).read(cx).project_tree());
    h.main_window().update(|_, cx| {
        let selected = tree.update(cx, |t, cx| t.select(id, cx));
        assert_eq!(selected, Ok(()), "{id}");
    });
    h.main_window().draw();
}

fn project(h: &mut AppHarness) -> ProjectFrame {
    let view = panel(h);
    h.cx.read(|cx| view.read(cx).frame(cx).project)
}

/// `hbs check <file> --dut duts/nova_a.dut.toml`'s exit code for each test file, as
/// `crates/hbs_cli/tests/fx_gen` holds it.
const NOVA_A_EXITS: [(&str, i64); 13] = [
    ("all_boards", 0),
    ("broken", 1),
    ("cell", 0),
    ("code", 0),
    ("limits_orion", 0),
    ("limits_static", 1),
    ("listed", 0),
    ("negatives", 0),
    ("nova_can", 0),
    ("orion_io", 0),
    ("procedures", 0),
    ("selftest_listed", 1),
    ("signed", 0),
];

/// The place of the record of `tests/<name>.hbt` among the project section's files.
fn file_of(frame: &ProjectFrame, scratch: &ScratchApp, name: &str) -> usize {
    let path = scratch.project_path(&format!("tests/{name}.hbt"));
    let files = frame.files.clone().unwrap_or_default();
    files
        .iter()
        .position(|file| *file.path == *path)
        .unwrap_or_else(|| panic!("{name} is in the report"))
}

/// Acceptance 1 and 2. With nova_a chosen and no tab open, the palette's project check shows,
/// for every test file, the findings `hbs check` gives it: a counted one (error, unresolved)
/// exactly where `hbs check` exits 1, and for `selftest_listed` nova_a's missing role on line 1
/// and its missing `selftest` on line 11. The header says the scope and the input generations,
/// `현재`. Saving the profile file then makes the report `낡음`, kept as it was. Catches: the
/// panel's open documents alone (FR-UXA-45: before FX-PRJ no unopened file had a row), a check
/// with another input than `hbs check`'s, a report shown current after its profile changed.
#[gpui::test]
fn the_palette_checks_every_file_as_hbs_check_and_a_saved_profile_makes_it_stale(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("fx-prj-check");
    let mut h = launch(cx, &scratch, multi_profile);
    let nova_a = choose(&mut h, &scratch, "nova_a");
    check_project(&mut h);
    let shown = project(&mut h);
    // The three procedure files nova_base, nova_b and orion declare are left out (FX-UI3), and
    // the head of the section says so.
    assert_eq!(shown.header.as_ref(), "프로젝트 · 파일 15개");
    assert_eq!(
        shown.left_out.as_deref(),
        Some(
            "따로 검사하지 않은 파일 3개 · DUT 프로필의 절차 파일 3개 · 그것을 쓰는 테스트 파일의 검사가 읽음"
        )
    );
    assert_eq!(shown.freshness, Some(Freshness::Current));
    assert!(
        shown
            .generations
            .as_deref()
            .is_some_and(|g| g.starts_with("검사한 때 입력 세대 ")),
        "{:?}",
        shown.generations
    );
    let files = shown.files.clone().unwrap_or_default();
    for (name, exit) in NOVA_A_EXITS {
        let file = &files[file_of(&shown, &scratch, name)];
        assert_eq!(file.source, CheckedText::Disk, "{name}: no tab is open");
        let counted: Vec<(&str, u32)> = file
            .rows
            .iter()
            .filter(|r| matches!(r.severity, Severity::Error | Severity::Unresolved))
            .map(|r| (r.kind.as_ref(), r.line))
            .collect();
        assert_eq!(counted.is_empty(), exit == 0, "{name}: {counted:?}");
        if name == "selftest_listed" {
            assert_eq!(counted, [("role-undeclared", 1), ("unresolved", 11)]);
        }
    }
    // The bench layer row of the first file, scrolled to.
    reveal(&mut h, "project:0:layer:2");
    let painted: Vec<String> = project(&mut h)
        .painted
        .iter()
        .filter_map(|r| r.label.as_deref().map(str::to_owned))
        .collect();
    assert!(
        painted
            .iter()
            .any(|l| l.starts_with("DUT 프로필과 벤치 · nova_a.dut.toml: ")),
        "{painted:?}"
    );
    let mut main = h.main_window();
    main.draw();
    assert_painted(&mut main, &["프로젝트 · 파일 15개", "프로젝트 검사"], &[]);
    drop(main);
    // The profile file saved.
    let profile = editor::open(
        &mut h,
        &scratch,
        "duts/nova_a.dut.toml",
        hbs_workspace::NavTarget::Start,
    );
    assert_eq!(document_at(&h, &nova_a), profile);
    let documents = h.read(|a, _| a.models().documents().clone());
    h.cx.update(|cx| {
        let Some(snapshot) = documents.read(cx).snapshot(profile) else {
            panic!("the profile is open");
        };
        let end = snapshot.text.as_bytes().len();
        let edited = documents.update(cx, |d, cx| {
            d.edit(
                profile,
                snapshot.revision,
                &[Patch {
                    range: ByteRange { start: end, end },
                    text: "\n".to_owned(),
                }],
                EditMerge::NewStep,
                cx,
            )
        });
        assert!(edited.is_ok(), "{edited:?}");
        let saved = documents.update(cx, |d, cx| d.save(profile, cx));
        assert!(saved.is_ok(), "{saved:?}");
    });
    h.settle();
    h.main_window().draw();
    let stale = project(&mut h);
    assert_eq!(stale.freshness, Some(Freshness::Stale));
    assert_eq!(stale.generations, shown.generations, "the report is kept");
    assert_eq!(stale.files.map(|f| f.len()), Some(15));
    assert!(
        stale
            .painted
            .iter()
            .filter(|r| r.depth == 1)
            .all(|r| [&r.label, &r.detail]
                .iter()
                .any(|t| t.as_deref().is_some_and(|t| t.ends_with("낡음")))),
        "{:?}",
        stale.painted
    );
    drop(h);
    scratch.finish();
}

/// Acceptance 3. A project with three test files more than the bound checks the first ones and
/// says it is over, with how many were not checked, first in the section. Catches files cut
/// silently.
#[gpui::test]
fn a_project_over_the_bound_says_so_and_how_many_are_left(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-prj-bound");
    let limit = hbs_workspace::PROJECT_CHECK_FILES_MAX;
    let mut h = launch(cx, &scratch, |root| {
        let tests = root.join("tests");
        if let Err(error) = fs::create_dir_all(&tests) {
            panic!("{error}");
        }
        for n in 0..limit + 3 {
            let path = tests.join(format!("t{n:04}.hbt"));
            if let Err(error) = fs::write(&path, b"test T\n  wait 1 ms\n") {
                panic!("{}: {error}", path.display());
            }
        }
    });
    check_project(&mut h);
    let shown = project(&mut h);
    assert_eq!(shown.over, Some((limit, 3)));
    assert_eq!(shown.header.as_ref(), format!("프로젝트 · 파일 {limit}개"));
    assert_eq!(shown.files.map(|f| f.len()), Some(limit));
    let first = shown.painted.first().and_then(|r| r.label.clone());
    assert_eq!(
        first.as_deref(),
        Some(format!("테스트 파일이 상한 {limit}개를 넘음: 검사하지 않은 파일 3개").as_str())
    );
    assert!(
        shown.rows_built.is_some_and(|n| n < 100),
        "only the rows in view are made: {:?}",
        shown.rows_built
    );
    drop(h);
    scratch.finish();
}

/// Acceptance 4 and 5. Enter on the row of `selftest_listed`'s unresolved line, a file no tab
/// has open, opens it at line 11 in the editor. In English the section's header and button are
/// in English and no Korean word of it is painted. Catches a finding of an unopened file that
/// goes nowhere (the open documents' rows go only to open documents), a label in one language.
#[gpui::test]
fn a_finding_opens_its_unopened_file_at_its_line(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-prj-go");
    let mut h = launch(cx, &scratch, multi_profile);
    choose(&mut h, &scratch, "nova_a");
    check_project(&mut h);
    let shown = project(&mut h);
    let at = file_of(&shown, &scratch, "selftest_listed");
    let files = shown.files.clone().unwrap_or_default();
    let row = files[at]
        .rows
        .iter()
        .position(|r| r.kind.as_ref() == "unresolved" && r.line == 11)
        .unwrap_or_else(|| panic!("{:?}", files[at].rows));
    let path = scratch.project_path("tests/selftest_listed.hbt");
    let open = h.read(|a, cx| {
        let documents = a.models().documents().read(cx);
        documents
            .ids()
            .into_iter()
            .any(|id| documents.snapshot(id).is_some_and(|s| *s.path == *path))
    });
    assert!(!open, "the file is not open before");
    let tree = h.cx.read(|cx| panel(&h).read(cx).project_tree());
    h.main_window().update(|window, cx| {
        window.focus(&tree.read(cx).focus_handle(cx), cx);
        let selected = tree.update(cx, |t, cx| {
            t.select(&format!("project:{at}:finding:{row}"), cx)
        });
        assert_eq!(selected, Ok(()));
    });
    editor::press(&mut h, "enter");
    h.settle();
    h.main_window().draw();
    let doc = document_at(&h, &path);
    let text = editor::text(&h, doc);
    assert_eq!(editor::line_of(&text, editor::caret(&h, doc)), 11);
    assert_eq!(project(&mut h).message, None, "the line was reached");
    // English.
    set_language(&mut h, Language::English);
    let mut main = h.main_window();
    main.draw();
    assert_painted(
        &mut main,
        &["Project · 15 files", "Check project"],
        &["프로젝트 · 파일 15개", "프로젝트 검사"],
    );
    drop(main);
    // The bench layer row of the file, scrolled to.
    reveal(&mut h, &format!("project:{at}:layer:2"));
    let english = project(&mut h);
    assert!(
        english
            .generations
            .as_deref()
            .is_some_and(|g| g.starts_with("Checked at input generation ")),
        "{:?}",
        english.generations
    );
    assert!(
        english.painted.iter().any(|r| r
            .label
            .as_deref()
            .is_some_and(|l| l.starts_with("DUT profile and bench · nova_a.dut.toml: "))),
        "{:?}",
        english.painted
    );
    drop(h);
    scratch.finish();
}
