//! Windowless tests of the engine input and the joined stage-3 run (contract 49.33).
pub(crate) mod choices;
mod close;
mod events;
mod real;
mod resident;
mod stage_five;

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

#[gpui::test]
fn panels_and_registered_run_commands_report_the_absent_engine(cx: &mut gpui::TestAppContext) {
    use crate::{scenario, support::AppHarness};
    use hbs_shell::{OneLine, Region, ShellError};
    use hbstudio::fixtures::part4;
    let scratch = ScratchApp::new("joined-run-without-engine");
    let mut h = AppHarness::start(cx, scratch.inputs_with_packs()).unwrap();
    h.settle();
    let shell = scenario::shell(&h);
    let mut main = h.main_window();
    for panel in part4::PANELS {
        main.update(|w, cx| shell.update(cx, |s, cx| s.activate_panel(panel, false, w, cx)))
            .unwrap();
        main.draw();
        let state = main.update(|_, cx| shell.read(cx).state());
        assert_eq!(
            state.regions[Region::Bottom.index()]
                .active_panel
                .as_deref(),
            Some(panel)
        );
    }
    let settings = h.read(|a, _| a.models().settings().clone());
    for (lang, expected) in [
        (hbs_workspace::Language::English, "engine location unknown"),
        (hbs_workspace::Language::Korean, "엔진 자리를 모름"),
    ] {
        settings
            .update(&mut h.cx, |s, cx| {
                s.set(
                    hbs_workspace::SettingKey::Language,
                    hbs_workspace::SettingValue::Language(lang),
                    cx,
                )
            })
            .unwrap();
        h.settle();
        for (id, _) in part4::expected_commands_stage4() {
            let result = h
                .main_window()
                .update(|w, cx| shell.update(cx, |s, cx| s.run_command(id, w, cx)));
            assert_eq!(
                result,
                Err(ShellError::Unavailable {
                    id: id.into(),
                    reason: OneLine::new(expected).unwrap()
                })
            );
        }
    }
    assert!(h.read(|a, _| a.run_settings()).is_none());
    let snapshot = h.read(|a, cx| a.models().station().unwrap().read(cx).snapshot());
    assert_eq!(snapshot.generation, 0);
    assert_eq!(snapshot.session, hbs_station::SessionState::Idle);
    scratch.finish();
}
