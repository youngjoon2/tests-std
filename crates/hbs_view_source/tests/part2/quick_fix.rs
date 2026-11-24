//! Quick fixes (`hbs_view_source.md` 9.6, 9.11 "빠른 수정"): the menu's title, the accepted
//! fix as one history step with the expected bytes, a fix asked for while the text layer is
//! stale, and a refused fix.

use gpui::TestAppContext;
use hbs_script::FixRefusal;
use hbs_ui::editor::MenuPurpose;
use hbs_view_source::SourceNotice;
use hbs_workspace::FixState;
use hbs_workspace::fixtures::ANALYSIS_TEXT;

use super::given::{caret_at, example, menu, open_example, publish, rebased, span};
use crate::support::{InKorean, ScenarioHarness};

/// The example's text after the fix of its window: the window and its line one unit deeper.
const FIXED: &str = "uses supply main\ntest 전원 켜기\n  id power_on\n  main.on\n    within 1 s\n      expect main.output == on\n  step 끝\n";

/// Catches a fix menu without its title, or a fix applied in more than one step or with
/// other bytes: the window finding of the real analysis offers `창을 한 단계 들여 쓰기`;
/// `enter` applies it, one undo takes it back, and the saved bytes are the fixed text.
#[gpui::test]
fn the_fix_menu_has_its_title_and_the_fix_is_one_step(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-fix-apply");
    let id = open_example(&mut harness);
    let text = harness.snapshot(id).text.clone();
    let window = span(&text, 5, "within 1 s", 1);
    harness.focus_view();
    caret_at(&mut harness, window.start);
    harness.ui.keys("ctrl-.");
    let Some(shown) = menu(&mut harness) else {
        panic!("no quick-fix menu");
    };
    assert_eq!(shown.purpose, MenuPurpose::QuickFix);
    assert_eq!(shown.anchor, window.start);
    assert_eq!(shown.left_out, 0);
    let titles: Vec<&str> = shown.items.iter().map(|item| item.label.as_ref()).collect();
    assert_eq!(titles, vec!["창을 한 단계 들여 쓰기"]);
    harness.ui.keys("enter");
    assert_eq!(harness.snapshot(id).text.as_str(), FIXED);
    assert_eq!(menu(&mut harness), None);
    harness.ui.keys("ctrl-z");
    assert_eq!(harness.snapshot(id).text.as_str(), ANALYSIS_TEXT);
    harness.ui.keys("ctrl-y");
    assert_eq!(harness.save(id), FIXED.as_bytes());
    assert_eq!(harness.notices(), Vec::new());
    harness.finish();
}

/// Catches a fix offered or applied for a text its analysis was not made from: after a typed
/// character and before the next analysis, asking for the fix is the notice
/// `빠른 수정: 쓸 수 없음(분석이 낡음)`, no menu comes and the text stays.
#[gpui::test]
fn a_fix_asked_while_the_text_layer_is_stale_changes_nothing(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-fix-stale");
    let id = open_example(&mut harness);
    let text = harness.snapshot(id).text.clone();
    let window = span(&text, 5, "within 1 s", 1);
    let first_end = span(&text, 1, "main", 1).end;
    harness.focus_view();
    harness.notices();
    caret_at(&mut harness, first_end);
    // No pending work runs from here on: the analysis held stays the one before the space.
    harness.ui.press("space");
    let typed = harness.snapshot(id).text.as_str().to_owned();
    caret_at(&mut harness, window.start + 1);
    harness.ui.press("ctrl-.");
    assert_eq!(harness.notices(), vec![SourceNotice::FixStale]);
    assert_eq!(
        SourceNotice::FixStale.korean(),
        "빠른 수정: 쓸 수 없음(분석이 낡음)"
    );
    assert_eq!(menu(&mut harness), None);
    assert_eq!(harness.snapshot(id).text.as_str(), typed);
    harness.finish();
}

/// Catches a refused fix that is dropped or shown as "no fix": a finding whose fix was refused
/// (`NotOfThisDocument`) is the notice `빠른 수정: 쓸 수 없음(이 문서의 진단이 아님)`, and no menu
/// comes.
#[gpui::test]
fn a_refused_fix_is_a_notice(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-fix-refused");
    let id = open_example(&mut harness);
    let example = example();
    let mut done = (*example.done).clone();
    let mut findings = done.findings.to_vec();
    findings[0].fix = FixState::Refused(FixRefusal::NotOfThisDocument);
    done.findings = findings.into();
    let analysis = rebased(&mut harness, id, &example, &done);
    publish(&mut harness, id, &analysis);
    harness.ui.draw();
    let window = analysis.findings[0].diagnostic.range;
    harness.focus_view();
    harness.notices();
    caret_at(&mut harness, window.start);
    harness.ui.keys("ctrl-.");
    let notice = SourceNotice::FixRefused(FixRefusal::NotOfThisDocument);
    assert_eq!(harness.notices(), vec![notice.clone()]);
    assert_eq!(
        notice.korean(),
        "빠른 수정: 쓸 수 없음(이 문서의 진단이 아님)"
    );
    assert_eq!(menu(&mut harness), None);
    assert_eq!(harness.snapshot(id).text.as_str(), ANALYSIS_TEXT);
    harness.finish();
}
