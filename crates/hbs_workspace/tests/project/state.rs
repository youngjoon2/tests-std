//! The states of the project service (`hbs_workspace.md` 27.4 items 1 to 3, 12 to 14): refusals
//! that change nothing; `Scanning` with the previous snapshot of a rescan and without it at
//! first; one scan at a time, requests made while one runs merged into one, a stopped scan
//! never placed; `close`; the input generation on `Saved`, at the end of a scan and when the
//! folder changes or closes; the rescans after `Created` and after a created document's first
//! save.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use gpui::TestAppContext;
use hbs_workspace::fixtures::{DOC_LF, FILE_NAMES};
use hbs_workspace::{EditMerge, ProjectError, ProjectEvent, ProjectState, ScanLimits};

use super::{ended, file, listed, open_folder, project, ready, scan, split};
use crate::documents::{edit, open, save};
use crate::documents2::create;
use crate::support::{EventLog, Scratch, write_project};

/// The calls that cannot do anything refuse or do nothing, and emit nothing: a relative root,
/// a rescan and a close with no folder open.
#[gpui::test]
fn the_refused_calls_change_nothing(cx: &mut TestAppContext) {
    let (_documents, project, events) = project(ScanLimits::PRODUCT, cx);
    let before = project.read_with(cx, |project, _| project.state());

    let relative = project.update(cx, |project, cx| {
        project.open_folder(Path::new("프로젝트 폴더"), cx)
    });
    assert_eq!(relative, Err(ProjectError::NotAbsolute));
    let rescan = project.update(cx, |project, cx| project.rescan(cx));
    assert_eq!(rescan, Err(ProjectError::NoFolder));
    project.update(cx, |project, cx| project.close(cx));
    cx.run_until_parked();

    assert_eq!(events.take(), Vec::<ProjectEvent>::new());
    assert!(Arc::ptr_eq(
        &before,
        &project.read_with(cx, |project, _| project.state())
    ));
    assert_eq!(project.read_with(cx, |project, _| project.inputs()), 0);
}

/// A rescan is `Scanning` with the last snapshot of the root as `previous` (the first scan had
/// none), then `Ready` with a snapshot of a later generation. A file another program added is
/// seen only after the rescan.
#[gpui::test]
fn a_rescan_shows_the_previous_snapshot_while_it_runs(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-rescan");
    write_project(&scratch);
    let root = scratch.root().to_path_buf();
    let (_documents, project, events) = project(ScanLimits::PRODUCT, cx);
    let first = scan(&project, &events, &root, cx);
    fs::write(root.join("추가.hbt"), b"").unwrap();
    cx.run_until_parked();
    assert_eq!(
        events.take(),
        Vec::<ProjectEvent>::new(),
        "no file watching"
    );

    let rescanned = project.update(cx, |project, cx| project.rescan(cx));
    assert_eq!(rescanned, Ok(()));
    match events.take().as_slice() {
        [ProjectEvent::Changed(state)] => match &**state {
            ProjectState::Scanning {
                root: scanning,
                previous: Some(previous),
            } => {
                assert_eq!(scanning.as_ref(), root.as_path());
                assert!(Arc::ptr_eq(previous, &first));
            }
            other => panic!("not scanning with the previous snapshot: {other:?}"),
        },
        other => panic!("unexpected events {other:?}"),
    }
    cx.run_until_parked();
    let second = ended(events.take(), 3);
    assert!(second.generation() > first.generation());
    assert_eq!(listed(&second).last(), Some(&file(&["추가.hbt"])));
    scratch.finish();
}

/// Requests made while a scan runs stop it and merge into one scan of the last folder asked
/// for: only that scan's result is placed, never the stopped one's. A rescan of the folder
/// that is being scanned leaves the state as it is.
#[gpui::test]
fn requests_while_a_scan_runs_merge_and_the_stopped_scan_is_not_placed(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-scan-merge");
    let first_root = scratch.root().join("첫 폴더");
    let last_root = scratch.root().join("둘째 폴더");
    fs::create_dir_all(first_root.join("a")).unwrap();
    fs::create_dir_all(&last_root).unwrap();
    fs::write(last_root.join("b.hbt"), b"").unwrap();
    let (_documents, project, events) = project(ScanLimits::PRODUCT, cx);

    open_folder(&project, &first_root, cx);
    open_folder(&project, &last_root, cx);
    let rescanned = project.update(cx, |project, cx| project.rescan(cx));
    assert_eq!(rescanned, Ok(()));
    let scanning = |root: &Path| {
        ProjectEvent::Changed(Arc::new(ProjectState::Scanning {
            root: Arc::from(root),
            previous: None,
        }))
    };
    assert_eq!(
        events.take(),
        [
            scanning(&first_root),
            ProjectEvent::InputsChanged(1),
            scanning(&last_root),
            ProjectEvent::InputsChanged(2),
        ]
    );
    cx.run_until_parked();
    // `ended` also checks that every later snapshot is of the same root: nothing of the
    // stopped scan of the first folder is placed.
    let snapshot = ended(events.take(), 3);
    assert_eq!(snapshot.root().as_ref(), last_root.as_path());
    assert_eq!(listed(&snapshot), [file(&["b.hbt"])]);
    scratch.finish();
}

/// `close` makes the state `NoFolder` at once and stops a scan that runs: its result never
/// comes. A folder opened after a close has no previous snapshot.
#[gpui::test]
fn close_shows_no_folder_and_stops_the_scan(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-scan-close");
    write_project(&scratch);
    let root = scratch.root().to_path_buf();
    let (_documents, project, events) = project(ScanLimits::PRODUCT, cx);

    open_folder(&project, &root, cx);
    project.update(cx, |project, cx| project.close(cx));
    let no_folder = ProjectEvent::Changed(Arc::new(ProjectState::NoFolder));
    assert_eq!(
        events.take()[2..],
        [no_folder.clone(), ProjectEvent::InputsChanged(2)]
    );
    cx.run_until_parked();
    assert_eq!(events.take(), Vec::<ProjectEvent>::new());
    assert_eq!(
        *project.read_with(cx, |project, _| project.state()),
        ProjectState::NoFolder
    );

    scan(&project, &events, &root, cx);
    project.update(cx, |project, cx| project.close(cx));
    assert_eq!(events.take(), [no_folder, ProjectEvent::InputsChanged(5)]);
    // `scan` checks that the folder opened again has no previous snapshot.
    scan(&project, &events, &root, cx);
    scratch.finish();
}

/// The input generation rises on every `Saved` of any document, also one outside the folder
/// and with no folder open, and not on a failed save.
#[gpui::test]
fn every_saved_document_raises_the_input_generation(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-scan-inputs");
    let path = scratch.write(&FILE_NAMES, DOC_LF);
    let (documents, project, events) = project(ScanLimits::PRODUCT, cx);
    let log = EventLog::new(&documents, cx);
    let id = open(&documents, &log, &path, cx);
    edit(&documents, id, &[(0, 0, "# ")], EditMerge::NewStep, cx);
    log.take();

    save(&documents, &log, id, cx);
    assert_eq!(split(&events.take()).1, [1]);
    fs::write(&path, b"changed").unwrap();
    save(&documents, &log, id, cx);
    assert_eq!(
        split(&events.take()).1,
        Vec::<u64>::new(),
        "the save failed"
    );
    assert_eq!(project.read_with(cx, |project, _| project.inputs()), 1);
    scratch.finish();
}

/// After `Created` the open folder is scanned again (the new document has no file yet), and
/// after the first save of a created document it is scanned again and lists the new file. A
/// later save of it raises the input generation only.
#[gpui::test]
fn a_created_document_rescans_when_created_and_when_first_saved(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-scan-created");
    write_project(&scratch);
    let root = scratch.root().to_path_buf();
    let (documents, project, events) = project(ScanLimits::PRODUCT, cx);
    let log = EventLog::new(&documents, cx);
    let first = scan(&project, &events, &root, cx);

    let path = root.join("새 시험.hbt");
    // Only the states and the input generations this part guarantees are asserted; a later
    // part may place more snapshots on document events (S2-CG plan G-16).
    let scanning = |state: &ProjectState| matches!(state, ProjectState::Scanning { .. });
    let last_ready = |states: &[Arc<ProjectState>]| match states.last() {
        Some(state) => ready(state),
        None => panic!("no state"),
    };
    let id = create(&documents, &log, &path, cx);
    let (states, raised) = split(&events.take());
    assert!(matches!(
        &*states[0],
        ProjectState::Scanning { previous: Some(previous), .. } if Arc::ptr_eq(previous, &first)
    ));
    assert_eq!(raised, [3], "the end of the rescan");
    let after_create = last_ready(&states);
    assert_eq!(listed(&after_create), listed(&first));
    assert!(after_create.generation() > first.generation());

    edit(
        &documents,
        id,
        &[(0, 0, "test 새 시험\n")],
        EditMerge::NewStep,
        cx,
    );
    log.take();
    save(&documents, &log, id, cx);
    let (states, raised) = split(&events.take());
    assert_eq!(raised, [4, 5], "the save, then the end of the rescan");
    assert!(states.iter().any(|state| scanning(state)));
    let after_save = last_ready(&states);
    assert!(after_save.generation() > after_create.generation());
    assert!(listed(&after_save).contains(&file(&["새 시험.hbt"])));

    edit(&documents, id, &[(0, 0, "# ")], EditMerge::NewStep, cx);
    log.take();
    save(&documents, &log, id, cx);
    let (states, raised) = split(&events.take());
    assert_eq!(raised, [6]);
    assert!(!states.iter().any(|state| scanning(state)), "no rescan");
    scratch.finish();
}

#[gpui::test]
fn saving_a_parent_profile_refreshes_the_inherited_roles(cx: &mut TestAppContext) {
    let scratch = Scratch::new("profile-parent-save");
    let parent_text = "schema = 1\nname = \"base\"\n";
    let path = scratch.write(&["base.dut.toml"], parent_text.as_bytes());
    scratch.write(
        &["sub.dut.toml"],
        b"schema = 1\nname = \"sub\"\nextends = \"base\"\n",
    );
    let (documents, project, events) = project(ScanLimits::PRODUCT, cx);
    let first = scan(&project, &events, scratch.root(), cx);
    let roles = |s: &hbs_workspace::ProjectSnapshot| {
        let index = s
            .entries()
            .iter()
            .position(|e| e.path.as_ref() == Path::new("sub.dut.toml"))
            .unwrap() as u32;
        let Some(hbs_workspace::ProjectProfile::Ready { roles, .. }) = s.profile(index) else {
            panic!("inherited profile unavailable: {:?}", s.profile(index))
        };
        roles
            .iter()
            .map(|(name, ty)| (name.to_string(), ty.to_string()))
            .collect::<Vec<_>>()
    };
    assert!(roles(&first).is_empty());
    let log = EventLog::new(&documents, cx);
    let id = open(&documents, &log, &path, cx);
    edit(
        &documents,
        id,
        &[(
            parent_text.len(),
            parent_text.len(),
            "[role.link]\ntype = \"console\"\n",
        )],
        EditMerge::NewStep,
        cx,
    );
    log.take();
    save(&documents, &log, id, cx);
    cx.run_until_parked();
    let state = project.read_with(cx, |p, _| p.state());
    assert_eq!(
        roles(&ready(&state)),
        [("link".to_owned(), "console".to_owned())]
    );
    scratch.finish();
}
