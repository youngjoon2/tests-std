//! Package FX-AUTH (judgment 97): what the workspace keeps and makes for the authoring
//! conveniences.
//!
//! - The last DUT profile, bench file and target of each project folder in the UI state
//!   (`hbs_workspace.md` 27.8.1, FR-UXA-50, FR-GAP-21): the text of `choices.json` (a data file:
//!   it holds the `version` member), its bounds, and the context's memory and restore: a file
//!   still there is restored and marked, a file gone is not and says why, another folder has its
//!   own choices, a choice made meanwhile is not overwritten.
//! - The skeleton a new test file starts with (27.3.1, FR-UXA-58), in both languages: in the
//!   standard form, without a finding of the parser or of the static check, and the text of a
//!   created document.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{AppContext, TestAppContext};
use hbs_catalog::fixtures::std_registry;
use hbs_plan::{PlanInput, SourceFile};
use hbs_schema::Severity;
use hbs_schema::fixtures::digest;
use hbs_workspace::{
    ContextSnapshot, Documents, Language, NEW_TEST_TITLE, NotRestored, PROJECT_CHOICES_MAX,
    ProjectChoices, RememberedFile, RestoreFault, Restored, SessionState, Target, UiState,
    UiStateFault, WorkspaceContext, new_test_skeleton, standard_form, ui_state_from_text,
    ui_state_to_text,
};

use crate::support::Scratch;

const CHOICES: &[u8] = include_bytes!("choices.json");

fn path(text: &str) -> Arc<Path> {
    Arc::from(Path::new(text))
}

fn choices(
    folder: &str,
    dut: Option<&str>,
    bench: Option<&str>,
    target: Option<Target>,
) -> ProjectChoices {
    ProjectChoices {
        folder: path(folder),
        dut: dut.map(path),
        bench: bench.map(path),
        target,
    }
}

/// The state `choices.json` holds, written by hand.
fn choices_state() -> UiState {
    let project = r"C:\hbs-fixture\프로젝트 폴더";
    let other = r"C:\hbs-fixture\다른 폴더";
    UiState {
        conversation_choices: Default::default(),
        layout: None,
        layout_rejected: None,
        recent_folders: vec![path(project)],
        session: Some(SessionState {
            folder: path(project),
            open: Vec::new(),
            active: None,
            choices: vec![
                choices(
                    project,
                    Some(r"C:\hbs-fixture\프로젝트 폴더\duts\board.dut.toml"),
                    None,
                    Some(Target::Simulation),
                ),
                choices(
                    other,
                    None,
                    Some(r"C:\hbs-fixture\다른 폴더\desk.bench.toml"),
                    Some(Target::Bench),
                ),
            ],
            places: Vec::new(),
        }),
        expansions: Vec::new(),
        columns: Default::default(),
        breakpoints: Vec::new(),
    }
}

/// Catches choices that are not kept in the UI state, or kept in another form: the text of
/// `choices.json` reads as its state and that state writes the same bytes; a text without the
/// member (every text before FX-AUTH) reads as no choices.
#[test]
fn the_choices_of_each_folder_are_kept_in_the_session_text() {
    let state = choices_state();
    assert_eq!(ui_state_from_text(CHOICES), Ok(state.clone()));
    assert_eq!(ui_state_to_text(&state).unwrap().as_bytes(), CHOICES);
    let mut none = state.clone();
    if let Some(session) = &mut none.session {
        session.choices.clear();
    }
    let text = ui_state_to_text(&none).unwrap();
    assert!(
        !text.contains("choices"),
        "an empty list is not written: {text}"
    );
    assert_eq!(ui_state_from_text(text.as_bytes()), Ok(none));
}

/// Catches a text over the bounds read as a state: a folder listed twice, more than
/// `PROJECT_CHOICES_MAX` folders, a target that is no target word.
#[test]
fn choices_over_the_bounds_are_refused() {
    let text = std::str::from_utf8(CHOICES).unwrap();
    let start = text.find("\"choices\":[").unwrap() + "\"choices\":[".len();
    // The list ends before the session's `places` (version 2, package UXR-WORK).
    let end = text.rfind("],\"places\":").unwrap();
    let list = &text[start..end];
    let first = &list[..list.find("},{").unwrap() + 1];
    let twice = format!("{}{first},{list}{}", &text[..start], &text[end..]);
    assert!(matches!(
        ui_state_from_text(twice.as_bytes()),
        Err(UiStateFault::Malformed { .. })
    ));
    let many: Vec<String> = (0..=PROJECT_CHOICES_MAX)
        .map(|n| first.replace("프로젝트 폴더\",", &format!("폴더 {n}\",")))
        .collect();
    let too_many = format!("{}{}{}", &text[..start], many.join(","), &text[end..]);
    assert!(matches!(
        ui_state_from_text(too_many.as_bytes()),
        Err(UiStateFault::Malformed { .. })
    ));
    let word = text.replace("\"simulation\"", "\"sim\"");
    assert!(matches!(
        ui_state_from_text(word.as_bytes()),
        Err(UiStateFault::Malformed { .. })
    ));
}

/// Catches a restored mark that is not told, or that outlives a choice made after it: `restore`
/// marks what it gives, `set` keeps a mark only on a value it leaves as it was.
#[gpui::test]
fn a_restored_choice_is_marked_until_it_is_changed(cx: &mut TestAppContext) {
    let context = cx.new(WorkspaceContext::new);
    let dut = path(r"C:\hbs-fixture\a.dut.toml");
    let other = path(r"C:\hbs-fixture\b.dut.toml");
    let bench = path(r"C:\hbs-fixture\desk.bench.toml");
    context.update(cx, |c, cx| {
        c.restore(
            Some(dut.clone()),
            Some(bench.clone()),
            Some(Target::Bench),
            cx,
        )
    });
    let snapshot = context.read_with(cx, |c, _| c.snapshot());
    assert_eq!(
        *snapshot,
        ContextSnapshot {
            generation: 1,
            dut: Some(dut.clone()),
            bench: Some(bench.clone()),
            target: Some(Target::Bench),
            restored: Restored {
                dut: true,
                bench: true,
                target: true
            },
        }
    );
    context.update(cx, |c, cx| {
        c.set(
            Some(other.clone()),
            Some(bench.clone()),
            Some(Target::Bench),
            cx,
        )
    });
    let snapshot = context.read_with(cx, |c, _| c.snapshot());
    assert_eq!(
        snapshot.restored,
        Restored {
            dut: false,
            bench: true,
            target: true
        }
    );
    context.update(cx, |c, cx| {
        c.set(Some(other), None, Some(Target::Simulation), cx)
    });
    assert_eq!(
        context.read_with(cx, |c, _| c.snapshot().restored),
        Restored::default()
    );
}

/// Catches a memory that keeps a folder twice, loses the order, grows past its bound, or lets
/// folders with nothing chosen push the others out.
#[gpui::test]
fn the_memory_keeps_each_folder_once_most_recent_first(cx: &mut TestAppContext) {
    let context = cx.new(WorkspaceContext::new);
    let folder = |n: usize| format!(r"C:\hbs-fixture\폴더 {n}");
    let bench = r"C:\hbs-fixture\desk.bench.toml";
    context.update(cx, |c, _| {
        for n in 0..PROJECT_CHOICES_MAX + 3 {
            c.remember(choices(&folder(n), None, Some(bench), None));
        }
        c.remember(choices(
            &folder(PROJECT_CHOICES_MAX),
            Some(r"C:\hbs-fixture\x.dut.toml"),
            None,
            None,
        ));
    });
    let kept = context.read_with(cx, |c, _| c.remembered().to_vec());
    assert_eq!(kept.len(), PROJECT_CHOICES_MAX);
    assert_eq!(kept[0].folder, path(&folder(PROJECT_CHOICES_MAX)));
    assert!(kept[0].dut.is_some());
    assert_eq!(kept[1].folder, path(&folder(PROJECT_CHOICES_MAX + 2)));
    let mut seen = std::collections::HashSet::new();
    assert!(kept.iter().all(|c| seen.insert(c.folder.clone())));
    // Nothing chosen (a target alone restores nothing): the folder leaves the list, and the
    // oldest folders stay.
    context.update(cx, |c, _| {
        c.remember(choices(
            &folder(PROJECT_CHOICES_MAX),
            None,
            None,
            Some(Target::Bench),
        ));
        c.remember(choices(&folder(99), None, None, None));
    });
    let kept = context.read_with(cx, |c, _| c.remembered().to_vec());
    assert_eq!(kept.len(), PROJECT_CHOICES_MAX - 1);
    assert!(
        kept.iter()
            .all(|c| c.folder != path(&folder(PROJECT_CHOICES_MAX)))
    );
    assert!(kept.iter().all(|c| c.folder != path(&folder(99))));
    // A start takes the list as it was written, the first of a folder listed twice.
    let twice = vec![
        choices(
            &folder(1),
            Some(r"C:\hbs-fixture\first.dut.toml"),
            None,
            None,
        ),
        choices(
            &folder(1),
            Some(r"C:\hbs-fixture\second.dut.toml"),
            None,
            None,
        ),
    ];
    context.update(cx, |c, _| c.set_remembered(twice));
    let kept = context.read_with(cx, |c, _| c.remembered().to_vec());
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].dut, Some(path(r"C:\hbs-fixture\first.dut.toml")));
}

/// Opens `root` in `context`, looks at its remembered files and finishes the restore.
fn open_and_restore(
    cx: &mut TestAppContext,
    context: &gpui::Entity<WorkspaceContext>,
    root: &Path,
) -> Option<Vec<NotRestored>> {
    let request = context.update(cx, |c, _| c.open_project(Some(Arc::from(root))))?;
    let checked = request.check();
    Some(context.update(cx, |c, cx| c.finish_restore(checked, cx)))
}

/// Catches a restore that takes a file that is gone, chooses another in its place, says
/// nothing, or gives one project the choices of another (FR-UXA-50): the files still there
/// are restored and marked; a file gone is `NotRestored` with `Missing` and its choice stays
/// unchosen, and the target with it; another folder restores its own choices; the same folder
/// again asks nothing.
#[gpui::test]
fn the_remembered_files_still_there_are_restored(cx: &mut TestAppContext) {
    let scratch = Scratch::new("fx-auth-restore");
    let a = scratch.root().join("a");
    let b = scratch.root().join("b");
    let a_dut = scratch.write(&["a", "duts", "board.dut.toml"], b"schema = 1\n");
    let a_bench = scratch.write(&["a", "desk.bench.toml"], b"schema = 1\n");
    let b_dut = scratch.write(&["b", "other.dut.toml"], b"schema = 1\n");
    let gone: PathBuf = b.join("gone.bench.toml");
    let text = |p: &Path| p.to_str().unwrap().to_owned();
    let context = cx.new(WorkspaceContext::new);
    context.update(cx, |c, _| {
        c.set_remembered(vec![
            choices(
                &text(&a),
                Some(&text(&a_dut)),
                Some(&text(&a_bench)),
                Some(Target::Bench),
            ),
            choices(
                &text(&b),
                Some(&text(&b_dut)),
                Some(&text(&gone)),
                Some(Target::Bench),
            ),
        ])
    });
    let faults = open_and_restore(cx, &context, &a).expect("a request");
    assert_eq!(faults, Vec::new());
    let snapshot = context.read_with(cx, |c, _| c.snapshot());
    assert_eq!(
        (
            snapshot.dut.as_deref(),
            snapshot.bench.as_deref(),
            snapshot.target
        ),
        (
            Some(a_dut.as_path()),
            Some(a_bench.as_path()),
            Some(Target::Bench)
        )
    );
    assert_eq!(
        snapshot.restored,
        Restored {
            dut: true,
            bench: true,
            target: true
        }
    );
    assert!(
        context
            .update(cx, |c, _| c.open_project(Some(Arc::from(a.as_path()))))
            .is_none()
    );
    let faults = open_and_restore(cx, &context, &b).expect("b request");
    assert_eq!(
        faults,
        vec![NotRestored {
            folder: Arc::from(b.as_path()),
            file: RememberedFile::Bench,
            path: Arc::from(gone.as_path()),
            fault: RestoreFault::Missing,
        }]
    );
    let snapshot = context.read_with(cx, |c, _| c.snapshot());
    assert_eq!(
        (
            snapshot.dut.as_deref(),
            snapshot.bench.as_deref(),
            snapshot.target
        ),
        (Some(b_dut.as_path()), None, None)
    );
    assert_eq!(
        snapshot.restored,
        Restored {
            dut: true,
            bench: false,
            target: false
        }
    );
    // A folder that is no file: not taken either.
    let c_folder = scratch.root().join("c");
    let not_file = scratch.root().join("a").join("duts");
    context.update(cx, |c, _| {
        c.remember(choices(
            &text(&c_folder),
            Some(&text(&not_file)),
            None,
            None,
        ))
    });
    let faults = open_and_restore(cx, &context, &c_folder).expect("c request");
    assert_eq!(faults.len(), 1);
    assert_eq!(faults[0].fault, RestoreFault::NotAFile);
    drop(context);
    scratch.finish();
}

/// Catches a late restore that overwrites a choice made while it looked at the files, or
/// that restores into a folder opened after it.
#[gpui::test]
fn a_restore_overtaken_by_a_choice_or_a_folder_changes_nothing(cx: &mut TestAppContext) {
    let scratch = Scratch::new("fx-auth-stale");
    let a = scratch.root().join("a");
    let dut = scratch.write(&["a", "board.dut.toml"], b"schema = 1\n");
    let mine = scratch.write(&["a", "mine.dut.toml"], b"schema = 1\n");
    let text = |p: &Path| p.to_str().unwrap().to_owned();
    let context = cx.new(WorkspaceContext::new);
    let remembered = vec![choices(&text(&a), Some(&text(&dut)), None, None)];
    context.update(cx, |c, _| c.set_remembered(remembered.clone()));
    let request = context
        .update(cx, |c, _| c.open_project(Some(Arc::from(a.as_path()))))
        .unwrap();
    context.update(cx, |c, cx| {
        c.set(Some(Arc::from(mine.as_path())), None, None, cx)
    });
    let faults = context.update(cx, |c, cx| c.finish_restore(request.check(), cx));
    assert!(faults.is_empty());
    assert_eq!(
        context.read_with(cx, |c, _| c.snapshot().dut.clone()),
        Some(Arc::from(mine.as_path()))
    );
    let request = context.update(cx, |c, _| c.open_project(None)).map(|_| ());
    assert_eq!(request, None);
    context.update(cx, |c, _| c.set_remembered(remembered));
    let request = context
        .update(cx, |c, _| c.open_project(Some(Arc::from(a.as_path()))))
        .unwrap();
    let _ = context.update(cx, |c, _| c.open_project(Some(Arc::from(scratch.root()))));
    let before = context.read_with(cx, |c, _| c.snapshot());
    let faults = context.update(cx, |c, cx| c.finish_restore(request.check(), cx));
    assert!(faults.is_empty());
    assert!(Arc::ptr_eq(
        &before,
        &context.read_with(cx, |c, _| c.snapshot())
    ));
    drop(context);
    scratch.finish();
}

/// Catches a skeleton that guesses a role, a device or a value, that `hbs fmt` would change,
/// or that the parser or the static check finds fault with (FR-UXA-58): in each language, one
/// `test` line with the title of `NEW_TEST_TITLE`.
#[test]
fn the_skeleton_is_one_test_in_the_standard_form_without_a_finding() {
    let registry = std_registry();
    for (language, title) in [
        (Language::English, NEW_TEST_TITLE.0),
        (Language::Korean, NEW_TEST_TITLE.1),
    ] {
        let skeleton = new_test_skeleton(language);
        assert_eq!(skeleton.as_str(), format!("test {title}\n"));
        assert_eq!(standard_form(&skeleton), Ok(Vec::new()), "{language:?}");
        let script = hbs_script::parse(&skeleton);
        assert_eq!(script.diagnostics, Vec::new(), "{language:?}");
        let digest = digest('f');
        let files = [SourceFile::new(&skeleton, &script, &digest)];
        let plan = hbs_plan::build(&PlanInput {
            files: &files,
            pack_groups: &[],
            registry: &registry,
            dut: None,
            listed: &[],
        });
        let errors: Vec<_> = plan
            .diagnostics()
            .iter()
            .filter(|d| matches!(d.severity, Severity::Error | Severity::Unresolved))
            .collect();
        assert_eq!(
            errors,
            Vec::<&hbs_schema::Diagnostic>::new(),
            "{language:?}"
        );
        assert_eq!(plan.tests().len(), 1, "{language:?}");
        assert_eq!(plan.tests()[0].title, title);
    }
}

/// Catches a created document that does not start with the text it was given, or that holds
/// that text as an edit to undo (FR-UXA-58): `create_with` makes the document with the
/// skeleton, dirty, with nothing to undo, and writes no file.
#[gpui::test]
fn a_document_created_with_the_skeleton_starts_with_it(cx: &mut TestAppContext) {
    let scratch = Scratch::new("fx-auth-create");
    let file = scratch.root().join("first.hbt");
    let documents = cx.new(Documents::new);
    let events = crate::support::Recorder::<hbs_workspace::DocumentEvent>::new(&documents, cx);
    documents
        .update(cx, |d, cx| {
            d.create_with(&file, new_test_skeleton(Language::Korean), cx)
        })
        .unwrap();
    cx.run_until_parked();
    let id = events
        .take()
        .into_iter()
        .find_map(|event| match event {
            hbs_workspace::DocumentEvent::Created { id, .. } => Some(id),
            _ => None,
        })
        .expect("created");
    let snapshot = documents.read_with(cx, |d, _| d.snapshot(id).unwrap());
    assert_eq!(snapshot.text.as_str(), "test 새 테스트\n");
    assert!(snapshot.dirty);
    assert!(!snapshot.can_undo);
    assert!(!file.exists());
    drop(documents);
    scratch.finish();
}
