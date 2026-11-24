//! Part-3 assembly scenarios (contract 49.31).
mod edits;
mod views;

use crate::scenario::{caret_at, focus_view, notices, open, press, start_scenario};
use crate::support::ScratchApp;
use gpui::TestAppContext;
use hbs_view_source::fixtures::refused::wrong_document_fix;
use hbs_workspace::{NavTarget, fixtures::ANALYSIS_TEXT};
use hbstudio::NoticeLevel;
use hbstudio::fixtures::part3::publish_refused_fix;

#[gpui::test]
fn refused_fix_from_the_assembled_analysis_is_an_error(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("stage3-quick-fix");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    scratch.write_stage3_project();
    let mut harness = start_scenario(cx, &scratch, None);
    let relative = "tests/refused.hbt";
    scratch.write(&scratch.project_path(relative), ANALYSIS_TEXT.as_bytes());
    let id = open(&mut harness, &scratch, relative, NavTarget::Start);
    let range = harness
        .update(|assembly, cx| publish_refused_fix(assembly, id, wrong_document_fix(), cx))
        .expect("a text finding with a quick fix");
    harness.main_window().draw();
    focus_view(&mut harness, id);
    caret_at(&mut harness, id, range.start);
    press(&mut harness, "ctrl-.");
    assert_eq!(
        notices(&harness),
        [(
            NoticeLevel::Error,
            "빠른 수정: 쓸 수 없음(이 문서의 진단이 아님)".to_owned()
        )]
    );
    drop(harness);
    scratch.finish();
}

/// The project fixture has to participate in the real project and registry load. A file on disk
/// that the parser rejects cannot exercise profile-based completion in the next row.
#[gpui::test]
fn the_example_project_pack_is_selected_by_the_assembled_registry(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("stage3-project-pack");
    scratch.write_stage3_project();
    let harness = start_scenario(cx, &scratch, None);
    let state = crate::scenario::registry(&harness);
    let hbs_workspace::RegistryState::Ready(ready) = state.as_ref() else {
        panic!("project registry did not finish loading");
    };
    assert!(matches!(
        ready.project_file(),
        hbs_workspace::ProjectFileState::Read(_)
    ));
    assert!(
        ready.snapshot().registry.packs().iter().any(|pack| {
            pack.id.as_str() == "example" && pack.version == "1.0.0" && pack.selected
        }),
        "{:?}",
        ready.snapshot().registry.problems()
    );
    assert!(
        ready
            .snapshot()
            .registry
            .types()
            .iter()
            .any(|ty| ty.id.name.as_str() == "example.marker")
    );
    drop(harness);
    scratch.finish();
}

/// The source-only assembly still opens the document. The optional analysis panels do not
/// acquire an entity or render a substitute when no pack places were supplied (decision 54).
#[gpui::test]
fn without_pack_places_the_document_opens_without_analysis_panels(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("stage3-without-pack-places");
    scratch.write_scenario();
    let mut harness = crate::support::AppHarness::start(cx, scratch.inputs()).unwrap();
    harness.settle();
    harness
        .update(|assembly, cx| assembly.open_folder(scratch.project_root(), cx))
        .unwrap();
    harness.settle();
    let id = open(
        &mut harness,
        &scratch,
        hbs_view_source::fixtures::scenario::BOOT_PATH,
        NavTarget::Start,
    );
    assert!(crate::scenario::frame(&harness, id).text().is_some());
    assert!(
        harness.read(|assembly, _| assembly.models().analysis().is_none()
            && assembly.command_view().is_none()
            && assembly.problems_view().is_none())
    );
    drop(harness);
    scratch.finish();
}
