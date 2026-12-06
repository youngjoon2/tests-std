//! Package UXR-FLOW (review P12, L8): the project scope's rows have the open documents' grammar
//! (a finding under the summary of its own layer), a layer with no finding and a layer that is
//! `쓸 수 없음(이유)` stay, and a filter by severity and text hides findings while it says it is on
//! and how many it hides.

use super::frame;
use super::fx_prj::open_suite;
use hbs_view_problems::{LAYERS, ProblemsScope};

/// Check the project, select the `window-not-attached` finding of `suite.hbt`: its row is at
/// depth 2 and the nearest summary row above it is its own layer's; the file's header is at
/// depth 0 and open; the bench layer's `쓸 수 없음(DUT 프로필을 고르지 않음)` and a layer with no
/// finding (`… 0, … 0`) are rows at depth 1. Catches the old grammar (summaries and findings as
/// siblings at depth 1), a finding put under another layer, and a summary dropped for having
/// no finding or no result.
#[gpui::test]
fn the_project_rows_put_each_finding_under_its_own_layer(cx: &mut gpui::TestAppContext) {
    let mut h = open_suite(cx);
    assert_eq!(h.update(|v, w, cx| v.check_project(w, cx)), Ok(()));
    h.draw();
    let Some(files) = frame(&mut h).project.files else {
        panic!("the report's files");
    };
    let suite = &files[8];
    let row = suite
        .rows
        .iter()
        .position(|r| r.kind.as_ref() == "window-not-attached")
        .unwrap_or_else(|| panic!("{:?}", suite.rows));
    let layer = LAYERS[suite.rows[row].layer.index()].2;
    let tree = h.update(|v, _, _| v.project_tree());
    h.cx.update(|_, cx| {
        let selected = tree.update(cx, |t, cx| t.select(&format!("project:8:finding:{row}"), cx));
        assert_eq!(selected, Ok(()));
    });
    h.draw();
    let painted = frame(&mut h).project.painted;
    let at = painted
        .iter()
        .position(|r| r.selected)
        .unwrap_or_else(|| panic!("{painted:?}"));
    assert_eq!(painted[at].depth, 2, "{painted:?}");
    let summary = painted[..at]
        .iter()
        .rev()
        .find(|r| r.depth < 2)
        .unwrap_or_else(|| panic!("{painted:?}"));
    assert_eq!(summary.depth, 1);
    assert!(
        summary
            .label
            .as_deref()
            .is_some_and(|l| l.starts_with(&format!("{layer}: "))),
        "{summary:?} under {layer}"
    );
    let header = painted[..at]
        .iter()
        .rev()
        .find(|r| r.depth == 0)
        .unwrap_or_else(|| panic!("{painted:?}"));
    assert!(
        header
            .label
            .as_deref()
            .is_some_and(|l| l.ends_with("suite.hbt")),
        "{header:?}"
    );
    assert_eq!(header.expanded, Some(true));
    let labels: Vec<(u16, String)> = painted
        .iter()
        .map(|r| (r.depth, r.label.as_deref().unwrap_or_default().to_owned()))
        .collect();
    assert!(
        labels.contains(&(
            1,
            "DUT 프로필과 벤치: 쓸 수 없음(DUT 프로필을 고르지 않음)".to_owned()
        )),
        "{labels:?}"
    );
    assert!(
        labels
            .iter()
            .any(|(depth, l)| *depth == 1 && l.contains("문제 0, 경고 0")),
        "a layer with no finding keeps its row: {labels:?}"
    );
}

/// Hide the warnings, then keep only findings holding `window-not-attached`: in each scope the
/// rows lose exactly the hidden findings, the frame says the filter is on and how many it hides
/// (the line is drawn), the layer summaries keep their counts of every finding; turned off, no
/// line and no hidden count. Catches a filter that hides summaries or headers, a hidden count
/// that is not the number of findings missing, a filter on without its line, and a case-folded
/// or pattern match.
#[gpui::test]
fn the_filter_hides_findings_and_says_how_many(cx: &mut gpui::TestAppContext) {
    let mut h = open_suite(cx);
    let open = frame(&mut h);
    assert_eq!(open.hidden, None);
    assert!(h.cx.debug_bounds("problems-filter-line").is_none());
    let total: usize = open
        .files
        .as_ref()
        .map_or(0, |f| f.iter().map(|f| f.rows.len()).sum());
    assert!(total > 0, "the suite has findings");
    let summaries_before: Vec<String> = open
        .painted
        .iter()
        .filter(|r| r.depth == 1)
        .filter_map(|r| r.label.as_deref().map(str::to_owned))
        .collect();
    // Warnings hidden (the place of `Warning` in SEVERITIES is 1).
    h.update(|v, _, cx| v.set_severity_shown(1, false, cx));
    h.draw();
    let filtered = frame(&mut h);
    let warnings = filtered
        .files
        .as_ref()
        .map_or(0, |f| {
            f.iter()
                .flat_map(|f| f.rows.iter())
                .filter(|r| r.severity == hbs_schema::Severity::Warning)
                .count()
        });
    assert!(warnings > 0);
    assert_eq!(filtered.hidden, Some(warnings));
    assert!(h.cx.debug_bounds("problems-filter-line").is_some());
    let findings = |painted: &[hbs_ui::tree::TreeRowFrame]| {
        painted.iter().filter(|r| r.depth == 2).count()
    };
    assert_eq!(findings(&filtered.painted), total - warnings);
    let summaries_after: Vec<String> = filtered
        .painted
        .iter()
        .filter(|r| r.depth == 1)
        .filter_map(|r| r.label.as_deref().map(str::to_owned))
        .collect();
    assert_eq!(summaries_after, summaries_before, "summaries keep counts");
    // Every severity back, a text letter for letter.
    h.update(|v, _, cx| v.set_severity_shown(1, true, cx));
    h.update(|v, w, cx| v.set_filter_text("window-not-attached", w, cx))
        .unwrap_or_else(|e| panic!("{e:?}"));
    h.draw();
    let by_text = frame(&mut h);
    let kept = by_text.files.as_ref().map_or(0, |f| {
        f.iter()
            .flat_map(|f| f.rows.iter())
            .filter(|r| {
                r.kind.contains("window-not-attached") || r.message.contains("window-not-attached")
            })
            .count()
    });
    assert!(kept > 0);
    assert_eq!(by_text.hidden, Some(total - kept));
    assert_eq!(findings(&by_text.painted), kept);
    h.update(|v, w, cx| v.set_filter_text("WINDOW-NOT-ATTACHED", w, cx))
        .unwrap_or_else(|e| panic!("{e:?}"));
    h.draw();
    assert_eq!(frame(&mut h).hidden, Some(total), "no case folding");
    // The project scope is filtered by the same filter and counts its own hidden findings.
    h.update(|v, w, cx| v.set_filter_text("window-not-attached", w, cx))
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(h.update(|v, w, cx| v.check_project(w, cx)), Ok(()));
    h.draw();
    let project = frame(&mut h).project;
    let Some(files) = project.files else {
        panic!("the report's files");
    };
    let all: usize = files.iter().map(|f| f.rows.len()).sum();
    let matching: usize = files
        .iter()
        .flat_map(|f| f.rows.iter())
        .filter(|r| r.kind.contains("window-not-attached") || r.message.contains("window-not-attached"))
        .count();
    assert_eq!(project.hidden, Some(all - matching));
    assert!(h.cx.debug_bounds("problems-filter-line").is_some());
    assert_eq!(frame(&mut h).scope, ProblemsScope::Project);
    // Off: no line, no count.
    h.update(|v, w, cx| v.set_filter_text("", w, cx))
        .unwrap_or_else(|e| panic!("{e:?}"));
    h.draw();
    let off = frame(&mut h);
    assert_eq!((off.hidden, off.project.hidden), (None, None));
    assert!(h.cx.debug_bounds("problems-filter-line").is_none());
}

/// Enter on the project's bench layer `쓸 수 없음(DUT 프로필을 고르지 않음)` asks for the DUT
/// profile finder (`ProblemsEvent::PickDutProfile`); Enter on the text layer asks for nothing of
/// the kind. Catches a reason row that leads nowhere and a
/// next step said on rows it does not belong to.
#[gpui::test]
fn enter_on_a_layer_without_a_dut_profile_asks_for_the_finder(cx: &mut gpui::TestAppContext) {
    use gpui::Focusable;
    use hbs_view_problems::ProblemsEvent;
    use std::{cell::RefCell, rc::Rc};
    let mut h = open_suite(cx);
    assert_eq!(h.update(|v, w, cx| v.check_project(w, cx)), Ok(()));
    h.draw();
    let asked: Rc<RefCell<Vec<ProblemsEvent>>> = Rc::default();
    let sink = asked.clone();
    let view = h.view.clone();
    let _keep = h.cx.update(|_, cx| {
        cx.subscribe(&view, move |_, event: &ProblemsEvent, _| {
            sink.borrow_mut().push(*event)
        })
    });
    let tree = h.update(|v, _, _| v.project_tree());
    for (id, expected) in [
        ("project:8:layer:2", vec![ProblemsEvent::PickDutProfile]),
        ("project:8:layer:0", vec![]),
    ] {
        asked.borrow_mut().clear();
        h.cx.update(|window, cx| {
            let focus = tree.read(cx).focus_handle(cx);
            window.focus(&focus, cx);
            assert_eq!(tree.update(cx, |t, cx| t.select(id, cx)), Ok(()));
        });
        h.draw();
        h.cx.simulate_keystrokes("enter");
        h.draw();
        assert_eq!(*asked.borrow(), expected, "{id}");
    }
}
