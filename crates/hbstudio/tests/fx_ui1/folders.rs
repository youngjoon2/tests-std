//! FR-UXA-3: the DUT profile, bench and target are choices of the open project (DUT-6,
//! `hbstudio.md` 49 "열린 프로젝트의" `*.dut.toml`).

use std::path::Path;
use std::sync::Arc;

use gpui::TestAppContext;
use hbs_workspace::{ContextSnapshot, Target};

use crate::lang::painted;
use crate::start::{launch, open_project};
use crate::support::{AppHarness, ScratchApp};

/// The DUT profile, the bench file, the target and the generation of the context.
type Choices = (Option<Arc<Path>>, Option<Arc<Path>>, Option<Target>, u64);

fn choices(h: &AppHarness) -> Choices {
    let snapshot: Arc<ContextSnapshot> = h.read(|a, cx| a.models().context().read(cx).snapshot());
    (
        snapshot.dut.clone(),
        snapshot.bench.clone(),
        snapshot.target,
        snapshot.generation,
    )
}

/// Catches choices that outlive their folder: with a DUT profile, a bench file and the target
/// chosen in the project folder, opening that folder again or a folder that holds them keeps
/// all three (and no new generation), and opening another folder clears all three, so the
/// status bar says `선택 안 됨` and no check or run uses the profile of the folder before.
/// Before FX-UI1 the other folder kept `DUT · board.dut.toml`.
#[gpui::test]
fn another_folder_clears_the_choices_of_the_folder_before(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1-folder-choices");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let other = scratch.root().join("other");
    scratch.write(&other.join("notes.txt"), b"other folder");
    let dut: Arc<Path> = Arc::from(scratch.project_path("duts/board.dut.toml").as_path());
    let bench: Arc<Path> = Arc::from(scratch.project_path("benches/desk.bench.toml").as_path());
    let context = h.read(|a, _| a.models().context().clone());
    context.update(&mut h.cx, |c, cx| {
        c.set(
            Some(dut.clone()),
            Some(bench.clone()),
            Some(Target::Bench),
            cx,
        )
    });
    h.settle();
    let chosen = choices(&h);
    let mut main = h.main_window();
    main.draw();
    assert!(painted(&mut main, "DUT · board.dut.toml"));
    for keeps in [
        scratch.project_root().to_path_buf(),
        scratch.root().to_path_buf(),
    ] {
        h.update(|a, cx| a.open_folder(&keeps, cx)).unwrap();
        h.settle();
        assert_eq!(choices(&h), chosen, "{}", keeps.display());
    }
    h.update(|a, cx| a.open_folder(&other, cx)).unwrap();
    h.settle();
    let (dut_now, bench_now, target_now, _) = choices(&h);
    assert_eq!((dut_now, bench_now, target_now), (None, None, None));
    main.draw();
    assert!(painted(&mut main, "DUT · 선택 안 됨"));
    assert!(painted(&mut main, "대상 · 선택 안 됨"));
    assert!(!painted(&mut main, "DUT · board.dut.toml"));
    drop(main);
    drop(h);
    scratch.finish();
}
