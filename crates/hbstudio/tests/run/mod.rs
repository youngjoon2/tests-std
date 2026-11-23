//! Windowless tests of the engine input and the joined stage-3 run (contract 49.33).
use crate::support::ScratchApp;
use hbstudio::{AppInputs, EnginePlace};

#[test]
fn a_start_keeps_the_exact_engine_place_and_a_later_one_replaces_it() {
    let scratch = ScratchApp::new("stage4-engine-input");
    let inputs = AppInputs::new(Ok(scratch.folders().clone()));
    assert!(inputs.engine().is_none());
    let first = EnginePlace::new(scratch.root().join("first.exe")).unwrap();
    let second = EnginePlace::new(scratch.root().join("second.exe")).unwrap();
    let inputs = inputs.with_engine(first.clone());
    assert_eq!(inputs.engine(), Some(&first));
    assert_eq!(inputs.with_engine(second.clone()).engine(), Some(&second));
    scratch.finish();
}

#[test]
fn the_example_is_copied_to_the_scratch_install_before_any_session() {
    let scratch = ScratchApp::new("stage4-scratch-copy");
    let inputs = crate::support::engine::install(&scratch);
    assert!(inputs.engine().unwrap().path().is_file());
    let test = scratch.project_path(hbstudio::fixtures::part4::TEST_PATH);
    let text = std::fs::read_to_string(test).unwrap();
    assert_eq!(
        text.lines()
            .nth(hbstudio::fixtures::part4::FIRST_TEST_LINE - 1),
        Some("test Boot banner and current")
    );
    assert!(
        scratch
            .project_path(hbstudio::fixtures::part4::DUT_PATH)
            .is_file()
    );
    scratch.finish();
}
