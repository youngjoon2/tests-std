//! Package FX-PRJ (FR-UXA-45, FR-GAP-19; judgment 96 wave 3, closing ADR 0032 Q): the project
//! check (`hbs_workspace.md` 27.32.1). On request it checks every test file under the project
//! folder with the context's DUT profile by the function the analysis of an open document runs;
//! an open document in its editor text, any other file in its saved bytes. The report keeps the
//! input generations it was made with and turns stale, never cleared and never run again by
//! itself, when a checked file, the profile, the registry or the saved files change. The count
//! of files is bounded and what is over is counted; a new request ends the one that runs.
//!
//! The expectations of the regression project are the ones `crates/hbs_cli/tests/fx_gen` holds
//! `hbs check` to for the same file and the same profile, copied by hand (as
//! `tests/derived/multi_profile.rs` does for an open document): `hbs check` exits 1 exactly
//! when the file has a finding of severity error or unresolved.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{AppContext, Entity, TestAppContext};
use hbs_schema::Severity;
use hbs_schema::language::Language;
use hbs_text::{ByteRange, Patch, TextDocument};
use hbs_workspace::{
    CheckLayer, CheckedText, DocumentId, EditMerge, FileCheck, Finding, Freshness, LayerState,
    NotOnItsOwn, OpenError, ProjectCheck, ProjectCheckEvent, ProjectCheckPhase,
    ProjectCheckRefusal, ProjectCheckReport, ProjectCheckSnapshot,
};

use crate::support::{Recorder, Scratch, Services, copy_folder, product_place};

mod fx_ui3;

/// The regression project of the generality review, copied as `project`.
fn multi_profile(scratch: &Scratch) -> PathBuf {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/s8/multi_profile");
    copy_folder(scratch, &fixture, "project")
}

/// The services over the product place with `root` open and scanned.
fn services(scratch: &Scratch, root: &Path, cx: &mut TestAppContext) -> Services {
    let services = Services::new(&product_place(scratch), cx);
    cx.run_until_parked();
    open_folder(&services, root, cx);
    services
}

fn open_folder(services: &Services, root: &Path, cx: &mut TestAppContext) {
    let opened = services
        .project
        .update(cx, |project, cx| project.open_folder(root, cx));
    assert_eq!(opened, Ok(()));
    cx.run_until_parked();
}

fn set_profile(services: &Services, dut: Option<&Path>, cx: &mut TestAppContext) {
    services.context.update(cx, |context, cx| {
        context.set(dut.map(Arc::from), None, None, cx);
    });
    cx.run_until_parked();
}

fn open(services: &Services, path: &Path, cx: &mut TestAppContext) -> DocumentId {
    let asked = services
        .documents
        .update(cx, |documents, cx| documents.open(path, cx));
    assert!(asked.is_ok(), "{asked:?}");
    cx.run_until_parked();
    let found = services.documents.read_with(cx, |documents, _| {
        documents.ids().into_iter().find(|id| {
            documents
                .snapshot(*id)
                .is_some_and(|snapshot| *snapshot.path == *path)
        })
    });
    match found {
        Some(id) => id,
        None => panic!("{} did not open", path.display()),
    }
}

/// Appends `text` to the open document `id` as one edit and lets what follows end.
fn append(services: &Services, id: DocumentId, text: &str, cx: &mut TestAppContext) {
    let snapshot = services
        .documents
        .read_with(cx, |documents, _| documents.snapshot(id));
    let Some(snapshot) = snapshot else {
        panic!("the document is open");
    };
    let end = snapshot.text.as_bytes().len();
    let edited = services.documents.update(cx, |documents, cx| {
        documents.edit(
            id,
            snapshot.revision,
            &[Patch {
                range: ByteRange { start: end, end },
                text: text.to_owned(),
            }],
            EditMerge::NewStep,
            cx,
        )
    });
    assert!(edited.is_ok(), "{edited:?}");
    cx.run_until_parked();
}

fn check_of(services: &Services, cx: &mut TestAppContext) -> Entity<ProjectCheck> {
    services
        .analysis
        .read_with(cx, |analysis, _| analysis.project_check())
}

/// Asks for a check and lets it end.
fn check(check: &Entity<ProjectCheck>, cx: &mut TestAppContext) -> Result<(), ProjectCheckRefusal> {
    let asked = check.update(cx, |check, cx| check.check(cx));
    cx.run_until_parked();
    asked
}

fn snapshot(check: &Entity<ProjectCheck>, cx: &mut TestAppContext) -> Arc<ProjectCheckSnapshot> {
    check.read_with(cx, |check, _| check.snapshot())
}

fn report(check: &Entity<ProjectCheck>, cx: &mut TestAppContext) -> Arc<ProjectCheckReport> {
    match &snapshot(check, cx).report {
        Some(report) => Arc::clone(report),
        None => panic!("the check has a report"),
    }
}

/// The path of `file` relative to `root`, segments joined with `/`.
fn relative(root: &Path, file: &Path) -> String {
    match file.strip_prefix(root) {
        Ok(inside) => inside
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/"),
        Err(_) => panic!("{} is outside {}", file.display(), root.display()),
    }
}

/// The 1-based line of `offset` in `text`.
fn line_of(text: &TextDocument, offset: usize) -> usize {
    text.as_str()
        .get(..offset)
        .map_or(1, |head| head.matches('\n').count() + 1)
}

/// The findings `hbs check` counts in its exit code (error and unresolved): kind, line, the
/// profile its data names and its English words, in line order.
fn counted(text: &TextDocument, findings: &[Finding]) -> Vec<(String, usize, String)> {
    let mut found: Vec<(String, usize, String)> = findings
        .iter()
        .filter(|f| {
            matches!(
                f.diagnostic.severity,
                Severity::Error | Severity::Unresolved
            )
        })
        .map(|f| {
            (
                f.diagnostic.kind.0.to_owned(),
                line_of(text, f.diagnostic.range.start),
                f.diagnostic.message_in(Language::English).to_owned(),
            )
        })
        .collect();
    found.sort_by_key(|(_, line, _)| *line);
    found
}

/// `hbs check <file> --dut duts/nova_a.dut.toml`'s exit code for each test file of the project,
/// as `crates/hbs_cli/tests/fx_gen` holds it (the second code of each cell).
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

/// Acceptance 1: every test file under the project folder is checked with the context's profile
/// as `hbs check` checks it. A file no document has open is read from its saved bytes and has a
/// counted finding exactly where `hbs check` exits 1; `selftest_listed` says what `hbs check`
/// says of it, on the same lines (nova_a's missing `selftest` and its role `btn`). A file open in
/// the editor is checked in the editor's text, unsaved, with the findings its open document's
/// analysis has. Catches: a file checked without the profile's procedures or the listed
/// profiles (a counted finding on an exit-0 file), a check of the saved bytes of an open
/// document, a file of the project left out.
#[gpui::test]
fn every_test_file_is_checked_as_hbs_check_checks_it(cx: &mut TestAppContext) {
    let scratch = Scratch::new("project-check-files");
    let project = multi_profile(&scratch);
    let services = services(&scratch, &project, cx);
    set_profile(
        &services,
        Some(&project.join("duts").join("nova_a.dut.toml")),
        cx,
    );
    let listed = open(&services, &project.join("tests").join("listed.hbt"), cx);
    append(&services, listed, "\ntest Edited\n  wait 1 ms\n", cx);
    let check_entity = check_of(&services, cx);
    assert_eq!(snapshot(&check_entity, cx).report, None);
    assert_eq!(check(&check_entity, cx), Ok(()));
    let state = snapshot(&check_entity, cx);
    assert_eq!(state.phase, ProjectCheckPhase::Idle);
    assert_eq!(state.freshness, Some(Freshness::Current));
    let report = report(&check_entity, cx);
    assert_eq!(*report.folder, *project);
    assert_eq!(report.left, 0);
    assert_eq!(
        report.dut.as_deref(),
        Some(project.join("duts").join("nova_a.dut.toml").as_path())
    );
    let names: Vec<String> = report
        .files
        .iter()
        .map(|file| relative(&project, &file.path))
        .collect();
    let mut tests: Vec<String> = NOVA_A_EXITS
        .iter()
        .map(|(name, _)| format!("tests/{name}.hbt"))
        .collect();
    tests.sort();
    // The procedure files the profiles declare are no test files of their own (FX-UI3): they
    // are left out, with their declaration. `family.hbt` and `common.hbt` are imported, which
    // declares nothing of what they are, so they are checked.
    let mut expected = vec![
        "commands/common.hbt".to_owned(),
        "duts/family.hbt".to_owned(),
    ];
    expected.extend(tests);
    assert_eq!(
        names, expected,
        "every .hbt under the project no declaration leaves out, in the scan's order"
    );
    let left_out: Vec<(String, NotOnItsOwn)> = report
        .left_out
        .iter()
        .map(|file| (relative(&project, &file.path), file.why))
        .collect();
    assert_eq!(
        left_out,
        [
            ("duts/nova.proc.hbt".to_owned(), NotOnItsOwn::ProcedureFile),
            (
                "duts/nova_b.proc.hbt".to_owned(),
                NotOnItsOwn::ProcedureFile
            ),
            ("duts/orion.proc.hbt".to_owned(), NotOnItsOwn::ProcedureFile),
        ]
    );
    let live = services
        .analysis
        .read_with(cx, |analysis, _| analysis.snapshot(listed));
    let Some(live) = live else {
        panic!("the open document has an analysis");
    };
    let editor_text = services.documents.read_with(cx, |documents, _| {
        documents
            .snapshot(listed)
            .map(|snapshot| snapshot.text.clone())
    });
    for (name, exit) in NOVA_A_EXITS {
        let file = report
            .files
            .iter()
            .find(|file| relative(&project, &file.path) == format!("tests/{name}.hbt"))
            .unwrap_or_else(|| panic!("{name} is in the report"));
        let FileCheck::Checked {
            text,
            findings,
            layers,
            profile,
        } = &file.check
        else {
            panic!("{name} was checked: {:?}", file.check);
        };
        assert_eq!(**layers, [const { LayerState::Done }; 3], "{name}");
        assert_eq!(
            profile.as_deref(),
            Some(project.join("duts").join("nova_a.dut.toml").as_path())
        );
        let counted = counted(text, findings);
        assert_eq!(counted.is_empty(), exit == 0, "{name}: {counted:#?}");
        if name == "listed" {
            assert_eq!(
                file.source,
                CheckedText::Editor {
                    document: listed,
                    revision: live.key.revision,
                }
            );
            assert_eq!(Some(text), editor_text.as_ref());
            assert!(text.as_str().contains("test Edited"));
            assert_eq!(*findings, live.findings, "the open document's findings");
        } else {
            assert_eq!(file.source, CheckedText::Disk, "{name}");
            let saved = std::fs::read(&*file.path).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(text.as_bytes(), saved.as_slice(), "{name}");
        }
        if name == "selftest_listed" {
            assert_eq!(
                counted
                    .iter()
                    .map(|(kind, line, _)| (kind.as_str(), *line))
                    .collect::<Vec<_>>(),
                [("role-undeclared", 1), ("unresolved", 11)],
                "{counted:#?}"
            );
            assert!(
                counted[1]
                    .2
                    .starts_with("DUT profile nova_a: its procedure file has no group selftest."),
                "{counted:#?}"
            );
        }
    }
    let bench = findings_in(&report, "tests/selftest_listed.hbt", &project)
        .iter()
        .filter(|finding| finding.layer == CheckLayer::Bench)
        .count();
    assert!(bench > 0, "the bench layer's findings are in the report");
    scratch.finish();
}

fn findings_in<'r>(report: &'r ProjectCheckReport, file: &str, root: &Path) -> &'r [Finding] {
    let found = report
        .files
        .iter()
        .find(|checked| relative(root, &checked.path) == file);
    match found.map(|checked| &checked.check) {
        Some(FileCheck::Checked { findings, .. }) => findings,
        other => panic!("{file}: {other:?}"),
    }
}

/// Acceptance 2: a report turns stale, and stays, when what it was made from changes: another
/// DUT profile chosen, the profile file saved, an open checked file edited, the pack registry
/// built again with another pack. Nothing runs again by itself and the report is not cleared;
/// a new request makes a current one. Catches: a report that stays current after a change, one
/// that is dropped or checked again without a request.
#[gpui::test]
fn a_report_is_stale_after_a_change_and_kept(cx: &mut TestAppContext) {
    let scratch = Scratch::new("project-check-stale");
    let project = multi_profile(&scratch);
    let services = services(&scratch, &project, cx);
    let nova_a = project.join("duts").join("nova_a.dut.toml");
    set_profile(&services, Some(&nova_a), cx);
    let check_entity = check_of(&services, cx);
    let events = Recorder::<ProjectCheckEvent>::new(&check_entity, cx);
    let fresh = |cx: &mut TestAppContext| {
        assert_eq!(check(&check_entity, cx), Ok(()));
        let state = snapshot(&check_entity, cx);
        assert_eq!(state.freshness, Some(Freshness::Current));
        events.take();
        report(&check_entity, cx)
    };
    let stale = |made: &Arc<ProjectCheckReport>, cx: &mut TestAppContext| {
        let state = snapshot(&check_entity, cx);
        assert_eq!(state.freshness, Some(Freshness::Stale));
        assert_eq!(
            state.phase,
            ProjectCheckPhase::Idle,
            "nothing runs by itself"
        );
        let kept = state.report.as_ref().is_some_and(|r| Arc::ptr_eq(r, made));
        assert!(kept, "the report is kept as it was");
    };
    // Another profile.
    let made = fresh(cx);
    set_profile(
        &services,
        Some(&project.join("duts").join("nova_b.dut.toml")),
        cx,
    );
    stale(&made, cx);
    assert!(!events.take().is_empty(), "the change is told");
    // The profile file changed and saved.
    set_profile(&services, Some(&nova_a), cx);
    let made = fresh(cx);
    let profile = open(&services, &nova_a, cx);
    assert_eq!(
        snapshot(&check_entity, cx).freshness,
        Some(Freshness::Current)
    );
    append(&services, profile, "\n", cx);
    let saved = services
        .documents
        .update(cx, |documents, cx| documents.save(profile, cx));
    assert!(saved.is_ok(), "{saved:?}");
    cx.run_until_parked();
    stale(&made, cx);
    // An open checked file edited, not saved.
    let made = fresh(cx);
    let test = open(&services, &project.join("tests").join("cell.hbt"), cx);
    assert_eq!(
        snapshot(&check_entity, cx).freshness,
        Some(Freshness::Current)
    );
    append(&services, test, "\n", cx);
    stale(&made, cx);
    // The registry built again with a changed pack (no save, no scan).
    let made = fresh(cx);
    let type_file = project
        .join(".hbstudio")
        .join("packs")
        .join("lab")
        .join("types")
        .join("gauge.type.toml");
    let mut bytes = std::fs::read(&type_file).unwrap_or_else(|e| panic!("{e}"));
    bytes.extend_from_slice(b"\n# changed\n");
    std::fs::write(&type_file, bytes).unwrap_or_else(|e| panic!("{e}"));
    services
        .registries
        .update(cx, |registries, cx| registries.reload(cx));
    cx.run_until_parked();
    stale(&made, cx);
    scratch.finish();
}

/// Acceptance 3 and the file bound: a project with more test files than the bound checks the
/// first ones in the scan's order and counts the others; a file whose saved bytes cannot be
/// opened (over `DOCUMENT_MAX_BYTES`, not UTF-8) is in the report with why, not checked.
/// Catches: files cut silently, a file over the size bound read whole or dropped.
#[gpui::test]
fn the_files_past_the_bound_are_counted_and_an_unreadable_file_says_why(cx: &mut TestAppContext) {
    let scratch = Scratch::new("project-check-bound");
    let root = scratch.root().join("bounded");
    for name in ["a", "b", "c", "d", "e"] {
        scratch.write(
            &["bounded", "tests", &format!("{name}.hbt")],
            b"test T\n  wait 1 ms\n",
        );
    }
    let services = services(&scratch, &root, cx);
    let bounded = cx.new(|cx| {
        ProjectCheck::with_limit(
            services.documents.clone(),
            services.project.clone(),
            services.registries.clone(),
            services.context.clone(),
            3,
            cx,
        )
    });
    assert_eq!(check(&bounded, cx), Ok(()));
    let made = report(&bounded, cx);
    assert_eq!(
        made.files
            .iter()
            .map(|file| relative(&root, &file.path))
            .collect::<Vec<_>>(),
        ["tests/a.hbt", "tests/b.hbt", "tests/c.hbt"]
    );
    assert_eq!((made.limit, made.left), (3, 2));
    // The product's bound, and files that cannot be opened.
    assert_eq!(hbs_workspace::PROJECT_CHECK_FILES_MAX, 500);
    let too_large = vec![b'#'; usize::try_from(hbs_workspace::DOCUMENT_MAX_BYTES).unwrap_or(0) + 1];
    scratch.write(&["bounded", "tests", "f.hbt"], &too_large);
    scratch.write(&["bounded", "tests", "g.hbt"], b"test \xff\n");
    open_folder(&services, &root, cx);
    let unbounded = check_of(&services, cx);
    assert_eq!(check(&unbounded, cx), Ok(()));
    let made = report(&unbounded, cx);
    assert_eq!(made.left, 0);
    let not_read: Vec<(String, OpenError)> = made
        .files
        .iter()
        .filter_map(|file| match &file.check {
            FileCheck::NotRead(error) => Some((relative(&root, &file.path), error.clone())),
            FileCheck::Checked { .. } => None,
        })
        .collect();
    assert_eq!(
        not_read,
        [
            (
                "tests/f.hbt".to_owned(),
                OpenError::TooLarge {
                    bytes: hbs_workspace::DOCUMENT_MAX_BYTES + 1,
                    limit: hbs_workspace::DOCUMENT_MAX_BYTES,
                },
            ),
            (
                "tests/g.hbt".to_owned(),
                OpenError::InvalidUtf8 {
                    valid_up_to: 5,
                    error_len: Some(1),
                },
            ),
        ]
    );
    assert_eq!(made.files.len(), 7);
    scratch.finish();
}

/// A new request ends the check that runs: only its report is published. Another folder drops
/// the report; no folder and a scan that runs refuse with their reason, and the scan's end makes
/// the phase idle again. Catches: two reports of one folder published in turn, a report of a
/// folder no longer open, a refusal kept after its cause ended.
#[gpui::test]
fn a_new_request_ends_the_running_one_and_another_folder_drops_the_report(cx: &mut TestAppContext) {
    let scratch = Scratch::new("project-check-requests");
    let first = scratch.root().join("first");
    let second = scratch.root().join("second");
    scratch.write(&["first", "tests", "a.hbt"], b"test A\n  wait 1 ms\n");
    scratch.write(&["second", "tests", "b.hbt"], b"test B\n  wait 1 ms\n");
    let services = Services::new(&product_place(&scratch), cx);
    cx.run_until_parked();
    let check_entity = check_of(&services, cx);
    assert_eq!(check(&check_entity, cx), Err(ProjectCheckRefusal::NoFolder));
    assert_eq!(
        snapshot(&check_entity, cx).phase,
        ProjectCheckPhase::Refused(ProjectCheckRefusal::NoFolder)
    );
    // A scan that runs.
    let opened = services
        .project
        .update(cx, |project, cx| project.open_folder(&first, cx));
    assert_eq!(opened, Ok(()));
    let asked = check_entity.update(cx, |check, cx| check.check(cx));
    assert_eq!(asked, Err(ProjectCheckRefusal::Scanning));
    cx.run_until_parked();
    assert_eq!(snapshot(&check_entity, cx).phase, ProjectCheckPhase::Idle);
    // Two requests in a row: the first is ended, one report is published.
    let events = Recorder::<ProjectCheckEvent>::new(&check_entity, cx);
    for _ in 0..2 {
        let asked = check_entity.update(cx, |check, cx| check.check(cx));
        assert_eq!(asked, Ok(()));
    }
    assert_eq!(
        snapshot(&check_entity, cx).phase,
        ProjectCheckPhase::Running
    );
    cx.run_until_parked();
    let reports: Vec<_> = events
        .take()
        .into_iter()
        .filter_map(|ProjectCheckEvent::Changed(state)| state.report.clone())
        .collect();
    assert_eq!(reports.len(), 1, "{reports:#?}");
    assert_eq!(snapshot(&check_entity, cx).phase, ProjectCheckPhase::Idle);
    // Another folder.
    open_folder(&services, &second, cx);
    let state = snapshot(&check_entity, cx);
    assert_eq!((state.report.clone(), state.freshness), (None, None));
    assert_eq!(check(&check_entity, cx), Ok(()));
    let made = report(&check_entity, cx);
    assert_eq!(
        made.files
            .iter()
            .map(|file| relative(&second, &file.path))
            .collect::<Vec<_>>(),
        ["tests/b.hbt"]
    );
    scratch.finish();
}
