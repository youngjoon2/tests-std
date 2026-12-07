//! FR-UXA-50, FR-GAP-21: the last DUT profile, bench file and target of each project folder are
//! kept in the UI state and come back after a restart, marked `되살림` in the status bar; a file
//! gone is not restored and the reason is told; another folder has its own choices
//! (`hbs_workspace.md` 27.8.1, `hbstudio.md` 49.10.1).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::TestAppContext;
use hbs_workspace::{
    ContextSnapshot, ProjectChoices, SessionState, Target, UiState, ui_state_from_text,
    ui_state_to_text,
};

use super::language;
use crate::scenario::{notices, shell};
use crate::support::{AppHarness, ScratchApp};

fn arc(path: &Path) -> Arc<Path> {
    Arc::from(path)
}

/// Writes the UI state of a last run: the session in `folder` with the choices given.
fn write_state(scratch: &ScratchApp, folder: &Path, choices: Vec<ProjectChoices>) {
    let state = UiState {
        conversation_choices: Default::default(),
        layout: None,
        layout_rejected: None,
        recent_folders: vec![arc(folder)],
        session: Some(SessionState {
            folder: arc(folder),
            open: Vec::new(),
            active: None,
            choices,
            places: Vec::new(),
        }),
        expansions: Vec::new(),
        columns: Default::default(),
        breakpoints: Vec::new(),
    };
    let text = ui_state_to_text(&state).unwrap();
    scratch.write(&scratch.ui_state_file(), text.as_bytes());
}

/// Starts the app over the scratch places and lets the session and its restore settle.
fn start(cx: &TestAppContext, scratch: &ScratchApp) -> AppHarness {
    let mut h = AppHarness::start(cx, scratch.inputs_with_packs()).unwrap();
    h.settle();
    h.main_window().draw();
    h.settle();
    h
}

fn context(h: &AppHarness) -> Arc<ContextSnapshot> {
    h.read(|a, cx| a.models().context().read(cx).snapshot())
}

/// The texts the status bar's DUT, bench and target buttons drew.
fn buttons(h: &mut AppHarness) -> [String; 3] {
    h.main_window().draw();
    let shell = shell(h);
    let shown = h.cx.read(|cx| shell.read(cx).frame().context_shown);
    shown.expect("the buttons").map(|label| label.to_string())
}

/// Writes a file of the project at `relative` and answers its path.
fn file(scratch: &ScratchApp, relative: &str) -> PathBuf {
    let path = scratch.project_path(relative);
    scratch.write(&path, b"schema = 1\n");
    path
}

/// Catches choices that are lost at a restart, restored without saying so, or still said to
/// be restored after the user chose again (FR-UXA-50, principle 7): the remembered DUT, bench
/// and target come back, each button ends with ` · 되살림` (` · Restored`), and choosing another
/// DUT drops the word from that button only. Before FX-AUTH a restart chose nothing.
#[gpui::test]
fn the_last_choices_of_the_folder_come_back_marked_restored(cx: &mut TestAppContext) {
    for (code, word) in [("ko", " · 되살림"), ("en", " · Restored")] {
        let scratch = ScratchApp::new(&format!("fx-auth-restore-{code}"));
        language(&scratch, code);
        scratch.write_scenario();
        let dut = file(&scratch, "duts/board.dut.toml");
        let bench = file(&scratch, "benches/desk.bench.toml");
        let root = scratch.project_root().to_path_buf();
        write_state(
            &scratch,
            &root,
            vec![ProjectChoices {
                folder: arc(&root),
                dut: Some(arc(&dut)),
                bench: Some(arc(&bench)),
                target: Some(Target::Bench),
            }],
        );
        let mut h = start(cx, &scratch);
        let now = context(&h);
        assert_eq!(
            (now.dut.as_deref(), now.bench.as_deref(), now.target),
            (
                Some(dut.as_path()),
                Some(bench.as_path()),
                Some(Target::Bench)
            ),
            "{code}"
        );
        let shown = buttons(&mut h);
        assert!(
            shown[0].starts_with("DUT · board.dut.toml"),
            "{code}: {shown:?}"
        );
        assert!(
            shown.iter().all(|label| label.ends_with(word)),
            "{code}: {shown:?}"
        );
        let other = file(&scratch, "duts/other.dut.toml");
        let models = h.read(|a, _| a.models().context().clone());
        models.update(&mut h.cx, |c, cx| {
            c.set(
                Some(arc(&other)),
                Some(arc(&bench)),
                Some(Target::Bench),
                cx,
            )
        });
        h.settle();
        let shown = buttons(&mut h);
        assert!(!shown[0].ends_with(word), "{code}: {shown:?}");
        assert!(
            shown[1].ends_with(word) && shown[2].ends_with(word),
            "{code}: {shown:?}"
        );
        drop(h);
        scratch.finish();
    }
}

/// Catches a restore that takes a file that is gone, chooses something in its place, or says
/// nothing (FR-UXA-50): with the remembered DUT profile gone, the DUT stays `선택 안 됨`, the
/// target is not restored either, the bench file that is there is, and a notice names the DUT
/// profile, its path and `파일 없음` (`No file`).
#[gpui::test]
fn a_remembered_file_that_is_gone_is_not_restored_and_says_why(cx: &mut TestAppContext) {
    for (code, unchosen, notice) in [
        (
            "ko",
            "DUT · 선택 안 됨",
            ("DUT 프로필 되살리지 않음: ", " · 파일 없음"),
        ),
        (
            "en",
            "DUT · Not selected",
            ("DUT profile not restored: ", " · No file"),
        ),
    ] {
        let scratch = ScratchApp::new(&format!("fx-auth-gone-{code}"));
        language(&scratch, code);
        scratch.write_scenario();
        let gone = scratch.project_path("duts/gone.dut.toml");
        let bench = file(&scratch, "benches/desk.bench.toml");
        let root = scratch.project_root().to_path_buf();
        write_state(
            &scratch,
            &root,
            vec![ProjectChoices {
                folder: arc(&root),
                dut: Some(arc(&gone)),
                bench: Some(arc(&bench)),
                target: Some(Target::Bench),
            }],
        );
        let mut h = start(cx, &scratch);
        let now = context(&h);
        assert_eq!(
            (now.dut.as_deref(), now.bench.as_deref(), now.target),
            (None, Some(bench.as_path()), None),
            "{code}"
        );
        let shown = buttons(&mut h);
        assert!(shown[0].starts_with(unchosen), "{code}: {shown:?}");
        let expected = format!("{}{}{}", notice.0, gone.display(), notice.1);
        assert!(
            notices(&h).iter().any(|(_, text)| *text == expected),
            "{code}: {expected} not in {:?}",
            notices(&h)
        );
        drop(h);
        scratch.finish();
    }
}

/// Catches one project's choices carried into another, or another folder's choices lost
/// (FR-GAP-21): opening the second folder restores its own DUT profile, not the first's;
/// opening the first again restores the first's; the UI state written at the quit holds both
/// folders' choices, the folder used last first.
#[gpui::test]
fn each_project_folder_restores_its_own_choices(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-auth-projects");
    language(&scratch, "ko");
    scratch.write_scenario();
    let a = scratch.project_root().to_path_buf();
    let a_dut = file(&scratch, "duts/a.dut.toml");
    let b = scratch.root().join("other-project");
    let b_dut = b.join("b.dut.toml");
    scratch.write(&b_dut, b"schema = 1\n");
    let remembered = |folder: &Path, dut: &Path| ProjectChoices {
        folder: arc(folder),
        dut: Some(arc(dut)),
        bench: None,
        target: Some(Target::Simulation),
    };
    write_state(
        &scratch,
        &a,
        vec![remembered(&a, &a_dut), remembered(&b, &b_dut)],
    );
    let mut h = start(cx, &scratch);
    assert_eq!(context(&h).dut.as_deref(), Some(a_dut.as_path()));
    for (folder, dut) in [(&b, &b_dut), (&a, &a_dut)] {
        h.update(|assembly, cx| assembly.open_folder(folder, cx))
            .unwrap();
        h.settle();
        let now = context(&h);
        assert_eq!(
            now.dut.as_deref(),
            Some(dut.as_path()),
            "{}",
            folder.display()
        );
        assert_eq!(now.target, Some(Target::Simulation));
        assert!(now.restored.dut && now.restored.target);
    }
    let mut main = h.main_window();
    main.simulate_close();
    drop(main);
    h.settle();
    let bytes = scratch.read(&scratch.ui_state_file()).unwrap();
    let state = ui_state_from_text(&bytes).unwrap();
    let session = state.session.expect("the session");
    assert_eq!(
        session.choices,
        vec![remembered(&a, &a_dut), remembered(&b, &b_dut)]
    );
    drop(h);
    scratch.finish();
}
