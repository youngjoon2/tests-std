//! The two cases of `scenario_cases()` through the assembly (`hbstudio.md` 49.26 "이은
//! 시나리오"; S2-CG plan 1.2 wave 3): the document opened by `open_document` with a test
//! target asked before the first analysis, the steps typed into the tab's source view, the
//! rows of the registered outline panel and their `enter` going through the assembly, the
//! quick fix, the next and previous diagnostic and the completion also through the palette's
//! commands, and the bytes saved by `ctrl-s`. The text layer only (plan OD-45); the `uses`
//! step is not here (S2-CG decisions 29 item 2).

use std::cell::RefCell;
use std::rc::Rc;

use crate::support::korean::quick_fix_title;
use gpui::TestAppContext;
use hbs_text::TextDocument;
use hbs_ui::editor::MenuPurpose;
use hbs_view_source::fixtures::scenario::{
    ExpectedMark, ExpectedRow, ScenarioCase, ScenarioStep, scenario_cases,
};
use hbs_view_source::{OutlineState, SourceViewFrame, StripKind};
use hbs_workspace::{CheckLayer, DocumentEvent, DocumentId, NavTarget, RegistryState, TestKey};

use super::{
    OUTLINE_PANEL, analysis, caret, caret_at, focus_view, frame, line_end, line_id, line_number,
    line_of, line_start, line_text, menu, menu_labels, notices, outline, outline_frame, press,
    registry, run_title, set_clipboard, shell, snapshot, start_scenario, text, type_scalars,
};
use crate::support::{AppHarness, ScratchApp};

/// The case named `name`.
fn case(name: &str) -> ScenarioCase {
    match scenario_cases().into_iter().find(|case| case.name == name) {
        Some(case) => case,
        None => panic!("scenario_cases() has no case {name:?}"),
    }
}

/// Runs `case` from its first step to its last, through the assembly.
fn run(cx: &mut TestAppContext, case: &ScenarioCase) {
    let scratch = ScratchApp::new(&format!("hbstudio-scenario-{}", case.name));
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    // The outline is the left region's panel, as a run that showed it last leaves the layout.
    let mut h = start_scenario(cx, &scratch, Some(OUTLINE_PANEL));
    let mut steps = case.steps.iter().peekable();
    let target = match steps.peek() {
        Some(ScenarioStep::RevealBeforeAnalysis { key, .. }) => NavTarget::Test(key.clone()),
        _ => NavTarget::Start,
    };
    let (id, at_open) = open_watching(&mut h, &scratch, case.path, target);
    assert_eq!(
        text(&h, id).as_bytes(),
        case.initial.as_bytes(),
        "{}: the opened text",
        case.name
    );
    for step in steps {
        let name = format!("{}: {step:?}", case.name);
        match step {
            ScenarioStep::RevealBeforeAnalysis { key, line } => {
                reveal_before_analysis(&mut h, id, &at_open, key, *line, &name)
            }
            ScenarioStep::Settle => settle(&mut h, id, &name),
            ScenarioStep::TextMarks(marks) => text_marks(&mut h, id, marks, &name),
            ScenarioStep::Outline { rows, activate } => {
                outline_rows(&mut h, id, rows, *activate, &name)
            }
            ScenarioStep::MoveLine { line, by, after } => {
                move_line(&mut h, id, *line, *by, after, &name)
            }
            ScenarioStep::PasteAtEnd { line, text } => paste_at_end(&mut h, id, *line, text),
            ScenarioStep::StaleBeforeSettle => stale_before_settle(&mut h, id, &name),
            ScenarioStep::QuickFix { line, kind, after } => {
                quick_fix(&mut h, id, *line, kind, after, &name)
            }
            ScenarioStep::Complete {
                typed,
                labels,
                accept,
                after,
                ..
            } => complete(&mut h, id, typed, labels, *accept, after, &name),
            ScenarioStep::Save { bytes } => save(&mut h, &scratch, case.path, bytes, &name),
        }
    }
    // One document, one tab: nothing the steps did opened a second one.
    assert_eq!(
        h.cx.read(|cx| shell(&h).read(cx).tabs().len()),
        1,
        "{}",
        case.name
    );
    drop(h);
    scratch.finish();
}

/// Opens the project file `relative` with `target` through `open_document` and lets it
/// settle. The second value is the frame of its view right after the assembly made the view
/// and revealed `target`, in the same event's handling: before any analysis of it ran.
fn open_watching(
    h: &mut AppHarness,
    scratch: &ScratchApp,
    relative: &str,
    target: NavTarget,
) -> (DocumentId, Option<SourceViewFrame>) {
    let path = scratch.project_path(relative);
    let at_open: Rc<RefCell<Option<SourceViewFrame>>> = Rc::default();
    let documents = h.read(|assembly, _| assembly.models().documents().clone());
    let assembly = h.assembly.clone();
    let slot = Rc::clone(&at_open);
    // Subscribed after the assembly: it runs after the assembly handled the same `Opened`.
    let watching = h.cx.update(|cx| {
        cx.subscribe(&documents, move |_, event: &DocumentEvent, cx| {
            if let DocumentEvent::Opened { id, .. } = event {
                let assembly = assembly.read(cx);
                let view = assembly
                    .tab_of(*id)
                    .and_then(|tab| assembly.source_view(&tab));
                if let Some(view) = view
                    && slot.borrow().is_none()
                {
                    *slot.borrow_mut() = Some(view.read(cx).frame(cx));
                }
            }
        })
    });
    h.update(|assembly, cx| assembly.open_document(&path, target, cx));
    h.settle();
    drop(watching);
    let id = super::document_at(h, &path);
    let frame = at_open.borrow_mut().take();
    (id, frame)
}

/// The test reveal of the open waited for the first analysis and reported nothing; once the
/// analysis came, the caret is at the start of the test's line and nothing waits.
fn reveal_before_analysis(
    h: &mut AppHarness,
    id: DocumentId,
    at_open: &Option<SourceViewFrame>,
    key: &TestKey,
    line: u32,
    name: &str,
) {
    let Some(at_open) = at_open else {
        panic!("{name}: no view when the document opened");
    };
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
    h.main_window().draw();
    let text = text(h, id);
    let frame = frame(h, id);
    assert_eq!(frame.pending_reveal(), None, "{name}");
    let start = line_start(&text, line as usize);
    assert_eq!(frame.selection().head, start, "{name}: the caret");
    assert_eq!(frame.selection().anchor, start, "{name}: the caret");
    assert_eq!(notices(h), Vec::new(), "{name}: no notice");
}

/// The registry is ready and the analysis of the current revision is published and drawn.
fn settle(h: &mut AppHarness, id: DocumentId, name: &str) {
    h.main_window().draw();
    assert!(
        matches!(*registry(h), RegistryState::Ready(_)),
        "{name}: the registry is ready"
    );
    let revision = snapshot(h, id).revision;
    let published = analysis(h, id).map(|analysis| analysis.key.revision);
    assert_eq!(published, Some(revision), "{name}: published");
    let frame = frame(h, id);
    assert_eq!(frame.revision(), Some(revision), "{name}");
    assert_eq!(
        frame.analysis().map(|key| key.revision),
        Some(revision),
        "{name}: drawn"
    );
}

/// The text layer's findings are `marks`, each under a mark the widget drew current; every
/// mark drawn lies within a finding of the published analysis.
fn text_marks(h: &mut AppHarness, id: DocumentId, marks: &[ExpectedMark], name: &str) {
    let Some(analysis) = analysis(h, id) else {
        panic!("{name}: nothing published");
    };
    let text = text(h, id);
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
    let frame = frame(h, id);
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

/// The registered outline panel follows the document (the shared selection the view sets),
/// shows `rows`, and `enter` on row `activate` reaches the view through the assembly.
fn outline_rows(
    h: &mut AppHarness,
    id: DocumentId,
    rows: &[ExpectedRow],
    activate: usize,
    name: &str,
) {
    let mut main = h.main_window();
    main.draw();
    let active = h.cx.read(|cx| shell(h).read(cx).frame().active_panels);
    assert_eq!(
        active[hbs_shell::Region::Left.index()].as_deref(),
        Some(OUTLINE_PANEL),
        "{name}: the outline is the left panel"
    );
    let text = text(h, id);
    let frame = outline_frame(h);
    assert_eq!(frame.state, OutlineState::Rows, "{name}");
    assert_eq!(frame.document, Some(id), "{name}: the shared selection");
    assert!(!frame.stale, "{name}: not stale");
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
        panic!("{name}: the outline's tree was not drawn");
    };
    assert!(!tree.empty, "{name}: the tree's rows");
    // The tree's keys: to the first row, down, `enter`. The panel asks the navigator; the
    // assembly opens the document (its tab already is) and reveals the line.
    let outline = outline(h);
    let handle = main.update(|_, cx| gpui::Focusable::focus_handle(outline.read(cx), cx));
    main.focus(&handle);
    main.keys("home");
    for _ in 0..activate {
        main.keys("down");
    }
    main.keys("enter");
    let line = rows[activate].line as usize;
    let content = line_text(&text, line);
    let blank = content.len() - content.trim_start_matches([' ', '\t']).len();
    assert_eq!(
        caret(h, id),
        line_start(&text, line) + blank,
        "{name}: the caret at the row's line"
    );
    assert_eq!(
        h.cx.read(|cx| shell(h).read(cx).active_tab()),
        h.read(|assembly, _| assembly.tab_of(id)),
        "{name}: the document's tab is active"
    );
    focus_view(h, id);
}

/// The line `line` moves by `by` with the editor's key: the line keeps its id, one history
/// step.
fn move_line(
    h: &mut AppHarness,
    id: DocumentId,
    line: u32,
    by: i32,
    after: &[(u32, &str)],
    name: &str,
) {
    let before = text(h, id);
    let moved = line_id(&before, line as usize);
    caret_at(h, id, line_start(&before, line as usize));
    focus_view(h, id);
    h.main_window()
        .keys(if by < 0 { "alt-up" } else { "alt-down" });
    let moved_text = text(h, id);
    let target = (i64::from(line) + i64::from(by)) as usize;
    assert_eq!(
        line_id(&moved_text, target),
        moved,
        "{name}: the moved line's id"
    );
    for (number, content) in after {
        assert_eq!(line_text(&moved_text, *number as usize), *content, "{name}");
    }
    one_step(h, id, &before, &moved_text, name);
}

/// Undo gives `before` and redo gives `after` again: the last change was one history step.
fn one_step(
    h: &mut AppHarness,
    id: DocumentId,
    before: &TextDocument,
    after: &TextDocument,
    name: &str,
) {
    h.main_window().keys("ctrl-z");
    assert_eq!(text(h, id).as_str(), before.as_str(), "{name}: one undo");
    h.main_window().keys("ctrl-y");
    assert_eq!(text(h, id).as_str(), after.as_str(), "{name}: one redo");
}

/// Pastes `pasted` at the end of line `line`.
fn paste_at_end(h: &mut AppHarness, id: DocumentId, line: u32, pasted: &str) {
    let before = text(h, id);
    caret_at(h, id, line_end(&before, line as usize));
    focus_view(h, id);
    set_clipboard(h, pasted);
    h.main_window().keys("ctrl-v");
    let after = text(h, id);
    let mut expected = before.as_str().to_owned();
    expected.insert_str(line_end(&before, line as usize), pasted);
    assert_eq!(after.as_str(), expected, "paste at the end of line {line}");
}

/// Before the next analysis is published: the strip shows the text layer stale and every mark
/// the widget draws is drawn stale.
fn stale_before_settle(h: &mut AppHarness, id: DocumentId, name: &str) {
    let frame_now = frame(h, id);
    assert!(
        frame_now
            .strip()
            .iter()
            .any(|item| item.kind == StripKind::Stale(CheckLayer::Text)
                && item.text == "텍스트: 낡음"),
        "{name}: the strip {:?}",
        frame_now.strip()
    );
    // A paint, and nothing else: the window before the next analysis arrives.
    h.main_window().draw_now();
    let frame_now = frame(h, id);
    let decorations = frame_now.editor().decorations;
    assert!(
        !decorations.present || decorations.stale,
        "{name}: the decorations drawn current"
    );
    assert!(
        frame_now.editor().marks.iter().all(|mark| mark.stale),
        "{name}: a mark drawn current"
    );
}

/// The finding of `kind` on line `line`: the palette's `편집기: 다음 진단` and `편집기: 이전
/// 진단` put the caret on it; `편집기: 빠른 수정` shows its one fix; `enter` takes it.
fn quick_fix(
    h: &mut AppHarness,
    id: DocumentId,
    line: u32,
    kind: &str,
    after: &[(u32, &str)],
    name: &str,
) {
    let before = text(h, id);
    let Some(published) = analysis(h, id) else {
        panic!("{name}: nothing published");
    };
    let Some(finding) = published.findings.iter().find(|finding| {
        finding.diagnostic.kind.0 == kind
            && line_of(&before, finding.diagnostic.range.start) == line as usize
    }) else {
        panic!("{name}: no finding {kind} on line {line}");
    };
    let start = finding.diagnostic.range.start;
    // The diagnostic commands: from the start of the text and from its end, the one mark.
    focus_view(h, id);
    caret_at(h, id, 0);
    run_title(h, "편집기: 다음 진단");
    h.main_window().draw();
    assert_eq!(caret(h, id), start, "{name}: 편집기: 다음 진단");
    caret_at(h, id, before.as_bytes().len());
    run_title(h, "편집기: 이전 진단");
    h.main_window().draw();
    assert_eq!(caret(h, id), start, "{name}: 편집기: 이전 진단");
    // The command shows the fix of the mark under the caret; nothing pending runs after it.
    run_title(h, "편집기: 빠른 수정");
    let Some(shown) = menu(h, id) else {
        panic!("{name}: no quick-fix menu");
    };
    assert_eq!(shown.purpose, MenuPurpose::QuickFix, "{name}");
    assert_eq!(shown.anchor, start, "{name}");
    let titles: Vec<&str> = shown.items.iter().map(|item| item.label.as_ref()).collect();
    assert_eq!(titles, vec![quick_fix_title(kind)], "{name}: the menu");
    press(h, "enter");
    let fixed = text(h, id);
    for (number, content) in after {
        assert_eq!(line_text(&fixed, *number as usize), *content, "{name}");
    }
    press(h, "ctrl-z");
    assert_eq!(text(h, id).as_str(), before.as_str(), "{name}: one undo");
    press(h, "ctrl-y");
    assert_eq!(text(h, id).as_str(), fixed.as_str(), "{name}: one redo");
    assert_eq!(notices(h), Vec::new(), "{name}: no notice");
}

/// Types `typed` at the end of the text one scalar at a time: the menu shows `labels`. Closed,
/// the palette's `편집기: 완성 보이기` shows it again; row `accept` gives `after` in one
/// history step.
fn complete(
    h: &mut AppHarness,
    id: DocumentId,
    typed: &str,
    labels: &[String],
    accept: usize,
    after: &str,
    name: &str,
) {
    let before = text(h, id);
    caret_at(h, id, before.as_bytes().len());
    focus_view(h, id);
    type_scalars(h, typed);
    h.main_window().draw();
    let typed_text = text(h, id);
    let Some(shown) = menu(h, id) else {
        panic!("{name}: no completion menu after typing");
    };
    assert_eq!(shown.purpose, MenuPurpose::Completion, "{name}");
    assert_eq!(menu_labels(h, id), labels, "{name}: the menu's labels");
    h.main_window().keys("escape");
    assert_eq!(menu(h, id), None, "{name}: escape closes the menu");
    // The command asks for the completions at the caret, as `ctrl-space` does.
    run_title(h, "편집기: 완성 보이기");
    h.main_window().draw();
    let Some(shown) = menu(h, id) else {
        panic!("{name}: no completion menu after the command");
    };
    assert_eq!(shown.purpose, MenuPurpose::Completion, "{name}");
    assert_eq!(menu_labels(h, id), labels, "{name}: the command's labels");
    for _ in 0..accept {
        h.main_window().keys("down");
    }
    h.main_window().keys("enter");
    let accepted = text(h, id);
    assert_eq!(accepted.as_str(), after, "{name}: the accepted item");
    assert_eq!(
        caret(h, id),
        after.len(),
        "{name}: the caret after the inserted text"
    );
    one_step(h, id, &typed_text, &accepted, name);
    assert_eq!(notices(h), Vec::new(), "{name}: no notice");
}

/// `ctrl-s` in the view writes the document: the file holds `bytes`.
fn save(h: &mut AppHarness, scratch: &ScratchApp, relative: &str, bytes: &str, name: &str) {
    let id = super::document_at(h, &scratch.project_path(relative));
    focus_view(h, id);
    h.main_window().keys("ctrl-s");
    h.settle();
    let snapshot = snapshot(h, id);
    assert!(!snapshot.dirty, "{name}: saved");
    assert_eq!(
        scratch.read(&scratch.project_path(relative)).as_deref(),
        Some(bytes.as_bytes()),
        "{name}: the file's bytes"
    );
}

/// Catches an assembly that does not give the views and the outline panel the analysis, or
/// does not join the panel's activation, the commands and the save to the scenario's steps.
#[gpui::test]
fn the_boot_case_runs_through_the_assembly(cx: &mut TestAppContext) {
    run(cx, &case("boot"));
}

/// Catches an assembly whose views do not answer typed completions or the palette's
/// `편집기: 완성 보이기` with the labels of contract 25's table.
#[gpui::test]
fn the_completion_case_runs_through_the_assembly(cx: &mut TestAppContext) {
    run(cx, &case("completion"));
}
