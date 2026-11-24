//! The editor scenario of stage 2 (`hbs_view_source.md` 9.11; S2-CG plan 1.2 wave 3): each
//! case of `scenario_cases()`, step by step, over the real workspace services, the source
//! view and the outline panel. The text layer only (plan OD-45): nothing here looks at the
//! registry and bench layers.

use crate::support::korean::quick_fix_title;
use gpui::TestAppContext;
use hbs_text::TextDocument;
use hbs_ui::editor::MenuPurpose;
use hbs_view_source::StripKind;
use hbs_view_source::fixtures::scenario::{
    ExpectedMark, ExpectedRow, ScenarioCase, ScenarioStep, scenario_cases,
};
use hbs_workspace::{
    CheckLayer, DocumentId, NavTarget, Navigator, NavigatorEvent, RegistryState, TestKey,
};

use super::given::{
    caret_at, line_end, line_id, line_number, line_of, line_start, line_text, menu, paint, reveal,
};
use crate::support::ScenarioHarness;

/// The case named `name`.
fn case(name: &str) -> ScenarioCase {
    match scenario_cases().into_iter().find(|case| case.name == name) {
        Some(case) => case,
        None => panic!("scenario_cases() has no case {name:?}"),
    }
}

/// The text the opened view holds.
fn text(harness: &mut ScenarioHarness) -> std::sync::Arc<TextDocument> {
    match harness.frame().text() {
        Some(text) => std::sync::Arc::clone(text),
        None => panic!("the view shows no text"),
    }
}

/// Runs `case` from its first step to its last.
fn run(cx: &mut TestAppContext, case: &ScenarioCase) {
    let mut harness = ScenarioHarness::new(cx, &format!("vs-p2-scenario-{}", case.name));
    // The assembly's part of the outline's activation (`hbstudio.md` 49.4): the navigator's
    // request reveals the target in the document's view.
    let navigator = harness.services.navigator.clone();
    let requests = harness.ui.record::<Navigator, NavigatorEvent>(&navigator);
    let mut steps = case.steps.iter().peekable();
    let target = match steps.peek() {
        Some(ScenarioStep::RevealBeforeAnalysis { key, .. }) => NavTarget::Test(key.clone()),
        _ => NavTarget::Start,
    };
    // The open runs the pending work: by its end the first analysis may be published.
    let id = harness.open(case.path, target);
    assert_eq!(
        text(&mut harness).as_bytes(),
        case.initial.as_bytes(),
        "{}: the opened text",
        case.name
    );
    for step in steps {
        let name = format!("{}: {step:?}", case.name);
        match step {
            ScenarioStep::RevealBeforeAnalysis { key, line } => {
                reveal_before_analysis(&mut harness, key, *line, &name)
            }
            ScenarioStep::Settle => settle(&mut harness, id, &name),
            ScenarioStep::TextMarks(marks) => text_marks(&mut harness, id, marks, &name),
            ScenarioStep::Outline { rows, activate } => {
                outline(&mut harness, id, rows, *activate, &requests, &name)
            }
            ScenarioStep::MoveLine { line, by, after } => {
                move_line(&mut harness, *line, *by, after, &name)
            }
            ScenarioStep::PasteAtEnd { line, text } => paste_at_end(&mut harness, *line, text),
            ScenarioStep::StaleBeforeSettle => stale_before_settle(&mut harness, &name),
            ScenarioStep::QuickFix { line, kind, after } => {
                quick_fix(&mut harness, id, *line, kind, after, &name)
            }
            ScenarioStep::Complete {
                typed,
                labels,
                accept,
                after,
                ..
            } => complete(&mut harness, typed, labels, *accept, after, &name),
            ScenarioStep::Save { bytes } => {
                assert_eq!(harness.save(id), bytes.as_bytes(), "{name}");
            }
        }
    }
    harness.finish();
}

/// The reveal of the open waited for the first analysis and reported nothing; once it came,
/// the caret is at the start of the test's line and nothing waits.
fn reveal_before_analysis(harness: &mut ScenarioHarness, key: &TestKey, line: u32, name: &str) {
    let at_open = harness.frame_at_open();
    assert_eq!(harness.reveal_at_open(), Ok(()), "{name}");
    assert_eq!(at_open.pending_reveal(), Some(key), "{name}");
    assert_eq!(at_open.analysis(), None, "{name}: no analysis at the open");
    assert_eq!(
        at_open
            .strip()
            .iter()
            .map(|item| item.kind)
            .collect::<Vec<_>>(),
        vec![StripKind::Pending],
        "{name}: the strip before the first analysis"
    );
    harness.ui.draw();
    let text = text(harness);
    let frame = harness.frame();
    assert_eq!(frame.pending_reveal(), None, "{name}");
    let start = line_start(&text, line as usize);
    assert_eq!(frame.selection().head, start, "{name}: the caret");
    assert_eq!(frame.selection().anchor, start, "{name}: the caret");
    assert_eq!(harness.notices(), Vec::new(), "{name}: no notice");
}

/// The registry is ready and the analysis of the current revision is published and drawn.
fn settle(harness: &mut ScenarioHarness, id: DocumentId, name: &str) {
    harness.ui.draw();
    assert!(
        matches!(*harness.registry(), RegistryState::Ready(_)),
        "{name}: the registry is ready"
    );
    let revision = harness.snapshot(id).revision;
    let published = harness.analysis(id).map(|analysis| analysis.key.revision);
    assert_eq!(published, Some(revision), "{name}: published");
    let frame = harness.frame();
    assert_eq!(frame.revision(), Some(revision), "{name}");
    assert_eq!(
        frame.analysis().map(|key| key.revision),
        Some(revision),
        "{name}: drawn"
    );
}

/// The text layer's findings are `marks`, each under a mark the widget drew current; every
/// mark drawn lies within a finding of the published analysis.
fn text_marks(harness: &mut ScenarioHarness, id: DocumentId, marks: &[ExpectedMark], name: &str) {
    let Some(analysis) = harness.analysis(id) else {
        panic!("{name}: nothing published");
    };
    let text = text(harness);
    let found: Vec<ExpectedMark> = analysis
        .findings
        .iter()
        .filter(|finding| finding.layer == CheckLayer::Text)
        .map(|finding| ExpectedMark {
            kind: finding.diagnostic.kind.0,
            severity: finding.diagnostic.severity,
            line: line_of(&text, finding.diagnostic.range.start) as u32,
        })
        .collect();
    assert_eq!(found, marks, "{name}: the text layer's findings");
    let frame = harness.frame();
    let drawn = &frame.editor().marks;
    for finding in analysis
        .findings
        .iter()
        .filter(|finding| finding.layer == CheckLayer::Text)
    {
        let range = finding.diagnostic.range;
        assert!(
            drawn
                .iter()
                .any(|mark| mark.range.start == range.start && !mark.stale),
            "{name}: no current mark at {range:?}: {drawn:?}"
        );
    }
    for mark in drawn {
        assert!(!mark.stale, "{name}: a stale mark after settling");
        assert!(
            analysis.findings.iter().any(|finding| {
                let range = finding.diagnostic.range;
                range.start <= mark.range.start && mark.range.end <= range.end
            }),
            "{name}: a mark {mark:?} of no published finding"
        );
    }
}

/// The outline of the document, its rows and the activation of one.
fn outline(
    harness: &mut ScenarioHarness,
    id: DocumentId,
    rows: &[ExpectedRow],
    activate: usize,
    requests: &crate::support::Recorder<NavigatorEvent>,
    name: &str,
) {
    let text = text(harness);
    let frame = harness.outline_frame();
    assert_eq!(frame.document, Some(id), "{name}: the shared selection");
    assert!(!frame.stale, "{name}: not stale");
    assert_eq!(frame.message, None, "{name}");
    let shown: Vec<(String, u32, u32)> = frame
        .rows
        .iter()
        .map(|row| {
            let line = line_number(&text, row.line) as u32;
            (row.label.to_string(), row.depth, line)
        })
        .collect();
    let expected: Vec<(String, u32, u32)> = rows
        .iter()
        .map(|row| (row.label.to_owned(), row.depth, row.line))
        .collect();
    assert_eq!(shown, expected, "{name}: the rows");
    let Some(tree) = frame.tree else {
        panic!("{name}: the tree was not drawn");
    };
    assert!(!tree.empty, "{name}: the tree's rows");
    // Activate the row with the keys of the tree: to the first row, down, `enter`.
    requests.take();
    harness.focus_outline();
    harness.ui.keys("home");
    for _ in 0..activate {
        harness.ui.keys("down");
    }
    harness.ui.keys("enter");
    let asked: Vec<_> = requests
        .take()
        .into_iter()
        .filter_map(|event| match event {
            NavigatorEvent::Requested(request) => Some(request),
            NavigatorEvent::SelectionChanged(_) => None,
        })
        .collect();
    let path = harness.snapshot(id).path.clone();
    let line = line_id(&text, rows[activate].line as usize);
    assert_eq!(asked.len(), 1, "{name}: one request");
    assert_eq!(asked[0].path, path, "{name}: the request's document");
    assert_eq!(
        asked[0].target,
        NavTarget::Line(line),
        "{name}: the request's line"
    );
    let revealed = reveal(harness, &asked[0].target);
    assert_eq!(revealed, Ok(()), "{name}");
    harness.ui.draw();
    let caret = harness.frame().selection().head;
    let start = line_start(&text, rows[activate].line as usize);
    let content = line_text(&text, rows[activate].line as usize);
    let blank = content.len() - content.trim_start_matches([' ', '\t']).len();
    assert_eq!(caret, start + blank, "{name}: the caret at the row's line");
    harness.focus_view();
}

/// The line `line` moves by `by`: one history step, the line keeps its id.
fn move_line(harness: &mut ScenarioHarness, line: u32, by: i32, after: &[(u32, &str)], name: &str) {
    let before = text(harness);
    let moved = line_id(&before, line as usize);
    caret_at(harness, line_start(&before, line as usize));
    harness.focus_view();
    harness.ui.keys(if by < 0 { "alt-up" } else { "alt-down" });
    let moved_text = text(harness);
    let target = (line as i64 + i64::from(by)) as usize;
    assert_eq!(
        line_id(&moved_text, target),
        moved,
        "{name}: the moved line's id"
    );
    for (number, content) in after {
        assert_eq!(line_text(&moved_text, *number as usize), *content, "{name}");
    }
    one_step(harness, &before, &moved_text, name);
}

/// Undo gives `before` and redo gives `after` again: the last change was one history step.
fn one_step(
    harness: &mut ScenarioHarness,
    before: &TextDocument,
    after: &TextDocument,
    name: &str,
) {
    harness.ui.keys("ctrl-z");
    assert_eq!(text(harness).as_str(), before.as_str(), "{name}: one undo");
    harness.ui.keys("ctrl-y");
    assert_eq!(text(harness).as_str(), after.as_str(), "{name}: one redo");
}

/// Pastes `pasted` at the end of line `line`.
fn paste_at_end(harness: &mut ScenarioHarness, line: u32, pasted: &str) {
    let before = text(harness);
    caret_at(harness, line_end(&before, line as usize));
    harness.focus_view();
    harness.ui.set_clipboard(pasted);
    harness.ui.keys("ctrl-v");
    let after = text(harness);
    let at = line_end(&before, line as usize);
    let mut expected = before.as_str().to_owned();
    expected.insert_str(at, pasted);
    assert_eq!(after.as_str(), expected, "paste at the end of line {line}");
}

/// Before the next analysis is published: the strip shows the text layer stale and every
/// mark the widget draws is drawn stale.
fn stale_before_settle(harness: &mut ScenarioHarness, name: &str) {
    let frame = harness.frame();
    assert!(
        frame
            .strip()
            .iter()
            .any(|item| item.kind == StripKind::Stale(CheckLayer::Text)
                && item.text == "텍스트: 낡음"),
        "{name}: the strip {:?}",
        frame.strip()
    );
    paint(harness);
    let frame = harness.frame();
    let decorations = frame.editor().decorations;
    assert!(
        !decorations.present || decorations.stale,
        "{name}: the decorations drawn current"
    );
    assert!(
        frame.editor().marks.iter().all(|mark| mark.stale),
        "{name}: a mark drawn current"
    );
}

/// The quick fix of the finding of `kind` on line `line`: its menu row, then `enter`.
fn quick_fix(
    harness: &mut ScenarioHarness,
    id: DocumentId,
    line: u32,
    kind: &str,
    after: &[(u32, &str)],
    name: &str,
) {
    let before = text(harness);
    let Some(analysis) = harness.analysis(id) else {
        panic!("{name}: nothing published");
    };
    let Some(finding) = analysis.findings.iter().find(|finding| {
        finding.diagnostic.kind.0 == kind
            && line_of(&before, finding.diagnostic.range.start) == line as usize
    }) else {
        panic!("{name}: no finding {kind} on line {line}");
    };
    harness.focus_view();
    caret_at(harness, finding.diagnostic.range.start);
    // Keys without running pending work: the next step sees the text before the analysis.
    harness.ui.press("ctrl-.");
    let Some(shown) = menu(harness) else {
        panic!("{name}: no quick-fix menu");
    };
    assert_eq!(shown.purpose, MenuPurpose::QuickFix, "{name}");
    assert_eq!(shown.anchor, finding.diagnostic.range.start, "{name}");
    let titles: Vec<&str> = shown.items.iter().map(|item| item.label.as_ref()).collect();
    assert_eq!(titles, vec![quick_fix_title(kind)], "{name}: the menu");
    harness.ui.press("enter");
    let fixed = text(harness);
    for (number, content) in after {
        assert_eq!(line_text(&fixed, *number as usize), *content, "{name}");
    }
    harness.ui.press("ctrl-z");
    assert_eq!(text(harness).as_str(), before.as_str(), "{name}: one undo");
    harness.ui.press("ctrl-y");
    assert_eq!(text(harness).as_str(), fixed.as_str(), "{name}: one redo");
}

/// Types `typed` at the end of the text and settles: the menu shows `labels`; accepting row
/// `accept` gives `after` in one history step.
fn complete(
    harness: &mut ScenarioHarness,
    typed: &str,
    labels: &[String],
    accept: usize,
    after: &str,
    name: &str,
) {
    let before = text(harness);
    caret_at(harness, before.as_bytes().len());
    harness.focus_view();
    harness.ui.type_text(typed);
    let typed_text = text(harness);
    let Some(shown) = menu(harness) else {
        panic!("{name}: no completion menu");
    };
    assert_eq!(shown.purpose, MenuPurpose::Completion, "{name}");
    let shown_labels: Vec<String> = shown
        .items
        .iter()
        .map(|item| item.label.to_string())
        .collect();
    assert_eq!(shown_labels, labels, "{name}: the menu's labels");
    for _ in 0..accept {
        harness.ui.keys("down");
    }
    harness.ui.keys("enter");
    let accepted = text(harness);
    assert_eq!(accepted.as_str(), after, "{name}: the accepted item");
    assert_eq!(
        harness.frame().selection().head,
        after.len(),
        "{name}: the caret after the inserted text"
    );
    one_step(harness, &typed_text, &accepted, name);
}

#[gpui::test]
fn the_boot_case_runs_step_by_step(cx: &mut TestAppContext) {
    run(cx, &case("boot"));
}

#[gpui::test]
fn the_completion_case_runs_step_by_step(cx: &mut TestAppContext) {
    run(cx, &case("completion"));
}
