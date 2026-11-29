//! The decorations (`hbs_view_source.md` 9.4 items 2 and 3, 9.11 "장식"): token colours by
//! the table of 9.3, mark styles and words, the order of marks with one start, decorations
//! built for a text the widget no longer holds, decorations the kit refuses, and the indent
//! unit of the first analysis (four, TOML's two, one the kit refuses).

use std::sync::Arc;

use gpui::{AppContext, Entity, TestAppContext};
use hbs_schema::{DiagnosticKind, Severity};
use hbs_text::Patch;
use hbs_ui::editor::{EditorError, MarkStyle, MenuPurpose};
use hbs_ui::theme::Token;
use hbs_view_source::{SourceNotice, SourceServices, SourceView};
use hbs_workspace::fixtures::ANALYSIS_TEXT;
use hbs_workspace::{
    Analysis, AnalysisEvent, DocumentAnalysis, Documents, FixState, NavTarget, PackPlaceInputs,
    Project, Registries, ScanLimits, WorkspaceContext,
};

use super::given::{
    caret_at, example, menu, moved, open_example, open_file, publish, rebased, span,
};
use crate::support::{ScenarioHarness, SourceHarness};

/// Catches a token drawn in another colour kind than the table of 9.3 gives its class, or a
/// class without a kind drawn coloured: the tokens the widget paints for the example are its
/// tokens with a kind, each in the theme token of that kind.
#[gpui::test]
fn the_tokens_are_drawn_in_their_colour_kinds(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-deco-tokens");
    let id = open_example(&mut harness);
    let example = example();
    let analysis = rebased(&mut harness, id, &example, &example.done);
    publish(&mut harness, id, &analysis);
    harness.ui.draw();
    let text = harness.snapshot(id).text.clone();
    let at = |line: usize, needle: &str, token: Token| (span(&text, line, needle, 1), token);
    let expected = vec![
        at(1, "uses", Token::SyntaxKeyword),
        at(1, "main", Token::SyntaxVariable),
        at(2, "test", Token::SyntaxKeyword),
        at(2, "전원 켜기", Token::SyntaxString),
        at(3, "id", Token::SyntaxKeyword),
        at(3, "power_on", Token::SyntaxVariable),
        at(4, "main", Token::SyntaxVariable),
        at(4, "on", Token::SyntaxFunction),
        at(5, "within", Token::SyntaxKeyword),
        at(5, "1", Token::SyntaxNumber),
        at(5, "s", Token::SyntaxNumber),
        at(6, "expect", Token::SyntaxKeyword),
        at(6, "main", Token::SyntaxVariable),
        at(6, "output", Token::SyntaxFunction),
        at(6, "on", Token::SyntaxNumber),
        at(7, "step", Token::SyntaxKeyword),
        at(7, "끝", Token::SyntaxString),
    ];
    assert_eq!(harness.frame().editor().tokens, expected);
    harness.finish();
}

/// Catches a mark in the wrong style or with the wrong word: each severity of the example's
/// window finding gives its style (an unresolved line the error style) and its word in the
/// widget's message strip.
#[gpui::test]
fn each_severity_has_its_mark_style_and_word(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-deco-severity");
    let id = open_example(&mut harness);
    let example = example();
    let window = example.done.findings[0].diagnostic.range;
    for (severity, style, word) in [
        (Severity::Error, MarkStyle::Error, "문제"),
        (Severity::Warning, MarkStyle::Warning, "경고"),
        (Severity::Unresolved, MarkStyle::Unresolved, "풀리지 않음"),
        (Severity::Hint, MarkStyle::Hint, "힌트"),
    ] {
        let mut done = (*example.done).clone();
        let mut findings = done.findings.to_vec();
        findings[0].diagnostic.severity = severity;
        done.findings = findings.into();
        let analysis = rebased(&mut harness, id, &example, &done);
        publish(&mut harness, id, &analysis);
        harness.ui.draw();
        caret_at(&mut harness, window.start);
        harness.ui.draw();
        let frame = harness.frame();
        let mark = frame
            .editor()
            .marks
            .iter()
            .find(|mark| mark.range.start == window.start);
        assert_eq!(mark.map(|mark| mark.style), Some(style), "{severity:?}");
        let message = frame.editor().mark_message.as_ref();
        assert_eq!(
            message.map(|message| message.label.as_ref()),
            Some(word),
            "{severity:?}"
        );
    }
    harness.finish();
}

/// Catches marks that are not ascending by start, or that lose the order of their findings
/// for one start, or a mark index taken for a finding index: findings given out of order
/// (a hint on line 2 last) are drawn by start, the two with one start in their findings'
/// order, and the quick fix of the first one under the caret is that finding's.
#[gpui::test]
fn marks_with_one_start_keep_the_order_of_their_findings(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-deco-order");
    let id = open_example(&mut harness);
    let example = example();
    let text = harness.snapshot(id).text.clone();
    let mut done = (*example.done).clone();
    // The window finding (a warning with a fix), an error over the same range without one,
    // and a hint on the test's title, in this order.
    let window = done.findings[0].clone();
    let mut error = window.clone();
    error.diagnostic.severity = Severity::Error;
    error.diagnostic.kind = DiagnosticKind("an-error-here");
    error.fix = FixState::NoFix;
    let mut hint = window.clone();
    hint.diagnostic.severity = Severity::Hint;
    hint.diagnostic.kind = DiagnosticKind("a-hint-before");
    let title = span(&text, 2, "전원 켜기", 1);
    hint.diagnostic.range = hbs_text::ByteRange {
        start: title.start,
        end: title.end,
    };
    hint.fix = FixState::NoFix;
    done.findings = Arc::from([window.clone(), error, hint]);
    let analysis = rebased(&mut harness, id, &example, &done);
    publish(&mut harness, id, &analysis);
    harness.ui.draw();
    let drawn: Vec<(usize, MarkStyle)> = harness
        .frame()
        .editor()
        .marks
        .iter()
        .map(|mark| (mark.mark, mark.style))
        .collect();
    assert_eq!(
        drawn,
        vec![
            (0, MarkStyle::Hint),
            (1, MarkStyle::Warning),
            (2, MarkStyle::Error)
        ]
    );
    caret_at(&mut harness, window.diagnostic.range.start);
    harness.ui.draw();
    let message = harness.frame().editor().mark_message.clone();
    assert_eq!(
        message.map(|message| message.label.to_string()),
        Some("경고".to_owned())
    );
    harness.focus_view();
    caret_at(&mut harness, window.diagnostic.range.start);
    harness.ui.keys("ctrl-.");
    let shown = menu(&mut harness);
    assert_eq!(
        shown.as_ref().map(|menu| menu.purpose),
        Some(MenuPurpose::QuickFix)
    );
    let titles: Vec<String> = shown.map_or_else(Vec::new, |menu| {
        menu.items
            .iter()
            .map(|item| item.label.to_string())
            .collect()
    });
    assert_eq!(titles, vec!["창을 한 단계 들여 쓰기".to_owned()]);
    harness.finish();
}

/// An analysis service over a documents service of its own, which never analyses the
/// harness's document: the view sees only the events a test emits.
fn quiet_analysis(harness: &mut SourceHarness) -> Entity<Analysis> {
    let place = Arc::from(harness.path.as_path());
    harness.ui.cx.update(|_, cx| {
        let documents = cx.new(Documents::new);
        let project = cx.new(|cx| Project::new(documents.clone(), ScanLimits::PRODUCT, cx));
        let context = cx.new(WorkspaceContext::new);
        let registries = cx.new(|cx| {
            Registries::new(
                PackPlaceInputs::new(place),
                project.clone(),
                documents.clone(),
                cx,
            )
        });
        cx.new(|cx| Analysis::new(documents, project, registries, context, cx))
    })
}

/// Catches decorations given to a widget that took another text since they were started
/// (the generation taken at the end, not at the start): an analysis of the held revision is
/// taken, then the text changes before its decorations are built, and the widget keeps the
/// decorations it had.
#[gpui::test]
fn decorations_for_a_text_the_widget_left_are_dropped(cx: &mut TestAppContext) {
    let mut harness = SourceHarness::open(cx, "vs-p2-deco-late", ANALYSIS_TEXT.as_bytes());
    let quiet = quiet_analysis(&mut harness);
    let services = SourceServices::new(harness.documents.clone(), harness.navigator.clone())
        .with_analysis(quiet.clone());
    let id = harness.id;
    let appearance = harness.ui.appearance.clone();
    let view = harness
        .ui
        .cx
        .update(|window, cx| cx.new(|cx| SourceView::new(services, id, appearance, 7, window, cx)));
    let example = example();
    let emit = |harness: &mut SourceHarness, analysis: &Arc<DocumentAnalysis>| {
        let event = AnalysisEvent::Updated {
            id,
            analysis: Arc::clone(analysis),
        };
        harness
            .ui
            .cx
            .update(|_, cx| quiet.update(cx, |_, cx| cx.emit(event)));
    };
    let frame = |harness: &mut SourceHarness| harness.ui.cx.update(|_, cx| view.read(cx).frame(cx));
    // Taken and built: the widget holds them.
    let registry = example.done.key.registry;
    let first = moved(&example, &example.done, &harness.snapshot(), registry, 0, 0);
    emit(&mut harness, &first);
    harness.ui.park();
    assert_eq!(frame(&mut harness).analysis(), Some(&first.key));
    // Taken, then the text changes before the build ends: dropped.
    let second = moved(&example, &example.done, &harness.snapshot(), registry, 1, 1);
    emit(&mut harness, &second);
    let end = harness.snapshot().text.as_bytes().len();
    harness.edit_outside(&[Patch {
        range: hbs_text::ByteRange { start: end, end },
        text: "\n".to_owned(),
    }]);
    harness.ui.park();
    let after = frame(&mut harness);
    assert_ne!(after.generation(), 0, "the widget took the new text");
    assert_eq!(after.analysis(), Some(&first.key));
    harness.finish();
}

/// Catches a view that keeps the two spaces of part 1 after the first analysis: in a file
/// indented by four, `tab` on an empty line inserts four spaces.
#[gpui::test]
fn the_first_analysis_gives_the_files_indent_unit(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-deco-indent");
    let bytes = b"uses supply main\ntest Four\n    main.on\n";
    let id = open_file(&mut harness, "tests/four.hbt", bytes, NavTarget::Start);
    assert_eq!(
        harness
            .analysis(id)
            .and_then(|analysis| analysis.indent_unit),
        Some(4)
    );
    harness.focus_view();
    caret_at(&mut harness, bytes.len());
    harness.ui.keys("tab");
    assert_eq!(
        harness.snapshot(id).text.as_str(),
        "uses supply main\ntest Four\n    main.on\n    "
    );
    harness.finish();
}

/// Catches a unit-less analysis given another width than `SOURCE_INDENT_DEFAULT` (the tab
/// stop of 4, for example): a TOML file indented by four keeps two spaces.
#[gpui::test]
fn a_toml_file_keeps_two_spaces(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-deco-toml");
    let bytes = b"[ecu]\n    name = 1\n";
    let id = open_file(&mut harness, "duts/four.dut.toml", bytes, NavTarget::Start);
    assert_eq!(
        harness.analysis(id).map(|analysis| analysis.indent_unit),
        Some(None)
    );
    harness.focus_view();
    caret_at(&mut harness, bytes.len());
    harness.ui.keys("tab");
    assert_eq!(
        harness.snapshot(id).text.as_str(),
        "[ecu]\n    name = 1\n  "
    );
    harness.finish();
}

/// Catches a decoration build whose refusal is dropped: an analysis whose token spans overlap
/// is the notice `Rejected(InvalidSpan)`, and the widget keeps the decorations it had.
#[gpui::test]
fn decorations_the_kit_refuses_are_a_notice(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-deco-refused");
    let id = open_example(&mut harness);
    let before = harness.frame().analysis().copied();
    assert!(before.is_some());
    harness.notices();
    let example = example();
    let mut done = (*example.done).clone();
    let mut tokens = done.tokens.to_vec();
    tokens.insert(1, tokens[0]);
    done.tokens = tokens.into();
    let analysis = rebased(&mut harness, id, &example, &done);
    publish(&mut harness, id, &analysis);
    harness.ui.draw();
    assert_eq!(
        harness.notices(),
        vec![SourceNotice::Rejected(EditorError::InvalidSpan {
            index: 1
        })]
    );
    assert_eq!(harness.frame().analysis().copied(), before);
    harness.finish();
}

/// Catches an indent unit the kit refuses that is dropped, given anyway, or reported on every
/// analysis: a file indented by ten is one notice `Rejected(Options)`, the next analysis of
/// the same unit none, and `tab` still inserts two spaces.
#[gpui::test]
fn an_indent_unit_the_kit_refuses_is_one_notice(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-deco-unit");
    let bytes = b"uses supply main\ntest Ten\n          main.on\n";
    let id = open_file(&mut harness, "tests/ten.hbt", bytes, NavTarget::Start);
    assert_eq!(
        harness
            .analysis(id)
            .and_then(|analysis| analysis.indent_unit),
        Some(10)
    );
    assert_eq!(
        harness.notices(),
        vec![SourceNotice::Rejected(EditorError::Options)]
    );
    harness.focus_view();
    caret_at(&mut harness, bytes.len());
    harness.ui.keys("tab");
    assert_eq!(
        harness.snapshot(id).text.as_str(),
        "uses supply main\ntest Ten\n          main.on\n  "
    );
    assert_eq!(harness.notices(), Vec::new());
    harness.finish();
}
