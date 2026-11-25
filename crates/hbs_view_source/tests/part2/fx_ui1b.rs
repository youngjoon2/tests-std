//! Package FX-UI1b: an explicit completion with no candidate (FR-UXA-52), a list made for
//! another chosen DUT profile (GEN-X-06), and the breakpoints' note as a state label in the
//! window's language (FR-UXA-24, FR-UXA-25).

use std::path::Path;
use std::sync::Arc;

use gpui::TestAppContext;
use hbs_view_source::SourceNotice;
use hbs_view_source::fixtures::scenario::{COMPLETE_INITIAL, COMPLETE_PATH};
use hbs_workspace::NavTarget;

use super::given::{caret_at, menu, menu_labels};
use crate::support::{InKorean, ScenarioHarness};

fn open_complete(harness: &mut ScenarioHarness) -> hbs_workspace::DocumentId {
    let id = harness.open(COMPLETE_PATH, NavTarget::Start);
    caret_at(harness, COMPLETE_INITIAL.len());
    harness.focus_view();
    id
}

/// Catches an explicit request with nothing to offer that gives no sign, as a key that did not
/// work gives none (FR-UXA-52), while a typed request stays silent (`ux.md` 4.8): after `mx`
/// nothing matches and nothing is said; Ctrl+Space then says `완성: 후보 없음`.
#[gpui::test]
fn an_explicit_request_with_no_candidate_says_so(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-fx-ui1b-none");
    open_complete(&mut harness);
    harness.notices();
    harness.ui.type_text("mx");
    assert_eq!(menu(&mut harness), None);
    assert_eq!(harness.notices(), Vec::new());
    harness.ui.keys("ctrl-space");
    assert_eq!(menu(&mut harness), None);
    let notices = harness.notices();
    assert_eq!(notices, vec![SourceNotice::NoCompletions]);
    assert_eq!(notices[0].korean(), "완성: 후보 없음");
    harness.finish();
}

/// Catches a list made for the DUT profile chosen before shown or taken after the choice
/// changed (GEN-X-06): an explicit request is answered after the context changed, and no menu
/// comes; a new request gives the new context's list.
#[gpui::test]
fn a_list_made_for_another_dut_profile_is_dropped(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-fx-ui1b-context");
    open_complete(&mut harness);
    harness.notices();
    harness.ui.press("ctrl-space");
    let context = harness.services.context.clone();
    let profile: Arc<Path> = Arc::from(harness.path("duts/other.dut.toml").as_path());
    harness
        .ui
        .cx
        .update(|_, cx| context.update(cx, |c, cx| c.set(Some(profile), None, None, cx)));
    harness.ui.draw();
    assert_eq!(menu(&mut harness), None);
    harness.ui.keys("ctrl-space");
    assert!(!menu_labels(&mut harness).is_empty());
    harness.finish();
}

/// Catches the breakpoints' note drawn as bare words, or left in the language it was made in
/// (FR-UXA-24, FR-UXA-25): a breakpoint on line 2 before any run is `줄 2 · 중단점 확인 대기`
/// with the warning icon, and `Line 2 · Breakpoint awaiting confirmation` after the window's
/// language becomes English.
#[gpui::test]
fn the_breakpoints_note_is_a_label_in_the_windows_language(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-fx-ui1b-breakpoint");
    let id = open_complete(&mut harness);
    let documents = harness.services.documents.clone();
    let revision = harness.snapshot(id).revision;
    let toggled = harness.ui.cx.update(|_, cx| {
        documents.update(cx, |documents, cx| {
            documents.toggle_breakpoint(id, revision, 1, cx)
        })
    });
    assert_eq!(toggled, Ok(()));
    harness.ui.draw();
    assert!(
        harness
            .ui
            .cx
            .debug_bounds("status:triangle-alert.svg:줄 2 · 중단점 확인 대기")
            .is_some()
    );
    harness.set_language(hbs_ui::UiLanguage::English);
    harness.ui.draw();
    assert!(
        harness
            .ui
            .cx
            .debug_bounds("status:triangle-alert.svg:Line 2 · Breakpoint awaiting confirmation")
            .is_some()
    );
    harness.finish();
}

/// Catches `$dut.` values offered without the profile they come from, so that a test whose
/// `duts` names other profiles gets them as if they were its own (GEN-R-7): with `ecu_a`
/// chosen, each `$dut.` item after `voltage=$dut.` says `ecu_a.dut.toml` beside it (before
/// FX-UI1b the row had no second text).
#[gpui::test]
fn the_dut_values_name_the_profile_they_come_from(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-fx-ui1b-profile");
    super::given::write_project_file(
        &harness,
        "duts/ecu_a.dut.toml",
        include_bytes!("../../../../fixtures/s2/example/duts/ecu_a.dut.toml"),
    );
    super::given::write_project_file(
        &harness,
        "duts/ecu_a.sim.toml",
        include_bytes!("../../../../fixtures/s2/example/duts/ecu_a.sim.toml"),
    );
    let context = harness.services.context.clone();
    let profile: Arc<Path> = Arc::from(harness.path("duts/ecu_a.dut.toml").as_path());
    harness
        .ui
        .cx
        .update(|_, cx| context.update(cx, |c, cx| c.set(Some(profile), None, None, cx)));
    harness.ui.draw();
    let bytes = b"uses supply main\ntest T\n  main.set voltage=$dut.";
    super::given::open_file(&mut harness, "tests/values.hbt", bytes, NavTarget::Start);
    caret_at(&mut harness, bytes.len());
    harness.focus_view();
    harness.ui.keys("ctrl-space");
    let Some(shown) = menu(&mut harness) else {
        panic!("no menu after $dut.");
    };
    let values: Vec<_> = shown
        .items
        .iter()
        .filter(|item| item.label.starts_with("$dut."))
        .collect();
    assert!(!values.is_empty(), "{:?}", shown.items);
    for item in values {
        assert_eq!(
            item.detail.as_deref(),
            Some("ecu_a.dut.toml"),
            "{}",
            item.label
        );
    }
    harness.finish();
}
