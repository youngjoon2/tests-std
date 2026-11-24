//! What contract row c2 delivers working in the assembly (`hbstudio.md` 49.20, 49.27): the
//! registry supply and the analysis of the models, made exactly when the inputs name pack
//! places, over the same documents and project. Nothing here sees how package S2-G10 wires
//! them (plan G-16).

use gpui::TestAppContext;

use crate::support::{AppHarness, ScratchApp};

/// Catches models that make a registry supply without pack places (a place made up) or that
/// make none with them.
#[gpui::test]
fn the_models_hold_the_registry_supply_and_the_analysis_only_with_pack_places(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("hbstudio-surface-part2");
    let harness = match AppHarness::start(cx, scratch.inputs()) {
        Ok(harness) => harness,
        Err(error) => panic!("the start was refused: {error:?}"),
    };
    let (registries, analysis) = harness.read(|assembly, _| {
        (
            assembly.models().registries().is_some(),
            assembly.models().analysis().is_some(),
        )
    });
    assert!(!registries, "a registry supply without pack places");
    assert!(!analysis, "an analysis without a registry supply");
    scratch.finish();
}

/// Catches pack places that the models drop.
#[gpui::test]
fn pack_places_give_the_models_both_services(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-surface-part2-packs");
    scratch.write_scenario();
    let mut harness = match AppHarness::start(cx, scratch.inputs_with_packs()) {
        Ok(harness) => harness,
        Err(error) => panic!("the start was refused: {error:?}"),
    };
    let (registries, analysis) = harness.read(|assembly, _| {
        (
            assembly.models().registries().cloned(),
            assembly.models().analysis().cloned(),
        )
    });
    assert!(registries.is_some());
    assert!(analysis.is_some());
    // The window still opens on the UI-state read alone (49.3 item 2).
    harness.settle();
    assert!(harness.read(|assembly, _| assembly.main_window().is_some()));
    scratch.finish();
}
