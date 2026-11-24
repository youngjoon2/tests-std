//! One test per function and value of contract row c1 that works now and keeps working
//! (`hbs_view_source.md` 2, 4, 7). Nothing here sees a stage stub (S2-CG decisions 9) or
//! pins an answer that package S2-G2 or S2-G9 changes (plan G-16). Contract row c2's are in
//! `part2`.

mod part2;

use gpui::{AppContext, EventEmitter, Focusable, Render, SharedString, TestAppContext};
use hbs_ui::editor::{EditorError, EditorOptions, LineBreak};
use hbs_ui::{InputError, UiLanguage};
use hbs_view_source::{
    ERROR_UNKNOWN_DOCUMENT, NOTICE_TARGET_GONE, SOURCE_COMMENT_PREFIX, SOURCE_DEFAULT_LINE_BREAK,
    SOURCE_INDENT_DEFAULT, SourceNotice, SourceServices, SourceView, SourceViewError,
    SourceViewEvent,
};
use hbs_workspace::fixtures::{DOC_CRLF_BOM, DOC_LF, FILE_NAMES};
use hbs_workspace::{DocumentEvent, Documents};

use crate::support::{InKorean, Scratch, SourceHarness};

/// The kit errors the text tests run over: a refusal of the host, an input-core error and one
/// with a value in its text.
const KIT_ERRORS: [EditorError; 4] = [
    EditorError::Refused,
    EditorError::ClipboardNul,
    EditorError::Input(InputError::Composing),
    EditorError::InvalidMatch { index: 3 },
];

#[test]
fn the_three_options_are_values_the_kit_accepts() {
    let options = EditorOptions::new(
        SOURCE_INDENT_DEFAULT,
        Some(SOURCE_COMMENT_PREFIX.into()),
        SOURCE_DEFAULT_LINE_BREAK,
    );
    let Ok(options) = options else {
        panic!("the kit refused the view's options: {options:?}");
    };
    assert_eq!(options.indent_width(), 2);
    assert_eq!(options.comment_prefix(), Some("#"));
    assert_eq!(options.line_break(), LineBreak::Lf);
}

#[test]
fn a_notice_shows_the_kit_text_or_its_own() {
    for lang in [UiLanguage::English, UiLanguage::Korean] {
        for error in KIT_ERRORS {
            assert_eq!(
                SourceNotice::Rejected(error).text(lang),
                error.message_in(lang)
            );
        }
    }
    let kit_text = SharedString::from("글꼴이 이 글자를 그리지 못했습니다\r\n둘째 줄");
    assert_eq!(
        SourceNotice::RenderFailed(kit_text.clone()).korean(),
        kit_text.as_ref()
    );
    assert_eq!(SourceNotice::TargetGone.korean(), NOTICE_TARGET_GONE);
    assert_eq!(
        SourceViewEvent::Notice(SourceNotice::TargetGone),
        SourceViewEvent::Notice(SourceNotice::TargetGone)
    );
}

#[test]
fn an_error_shows_the_kit_text_or_its_own() {
    assert_eq!(
        SourceViewError::UnknownDocument.korean(),
        ERROR_UNKNOWN_DOCUMENT
    );
    for lang in [UiLanguage::English, UiLanguage::Korean] {
        for error in KIT_ERRORS {
            assert_eq!(
                SourceViewError::Editor(error).text_in(lang),
                error.message_in(lang)
            );
        }
    }
}

#[test]
fn the_view_types_have_the_contract_traits() {
    fn view<T: Render + Focusable + EventEmitter<SourceViewEvent>>() {}
    fn clone<T: Clone>() {}
    fn value<T: Clone + std::fmt::Debug + Eq>() {}
    view::<SourceView>();
    clone::<SourceServices>();
    value::<SourceViewError>();
    value::<SourceNotice>();
    value::<SourceViewEvent>();
    value::<hbs_view_source::SourceViewFrame>();
}

#[gpui::test]
fn each_view_reports_the_document_it_was_built_for(cx: &mut TestAppContext) {
    let mut harness = SourceHarness::open(cx, "vs-surface-two", DOC_LF);
    let other = Scratch::new("vs-surface-other");
    let path = other.write(&FILE_NAMES, DOC_CRLF_BOM);
    let recorder = harness
        .ui
        .record::<Documents, DocumentEvent>(&harness.documents.clone());
    let request = harness.documents(|documents, cx| documents.open(&path, cx));
    assert!(request.is_ok(), "opening the second file: {request:?}");
    harness.ui.park();
    let second = recorder.take().into_iter().find_map(|event| match event {
        DocumentEvent::Opened { id, .. } => Some(id),
        _ => None,
    });
    let Some(second) = second else {
        panic!("the second file did not open");
    };
    assert_ne!(second, harness.id);
    let services = SourceServices::new(harness.documents.clone(), harness.navigator.clone());
    let appearance = harness.ui.appearance.clone();
    let view = harness.ui.cx.update(|window, cx| {
        cx.new(|cx| SourceView::new(services, second, appearance, 1, window, cx))
    });
    let first = harness.id;
    assert_eq!(harness.ui.read(|view, _| view.document()), first);
    assert_eq!(harness.frame().document(), first);
    let (document, frame) = harness
        .ui
        .cx
        .update(|_, cx| (view.read(cx).document(), view.read(cx).frame(cx)));
    assert_eq!(document, second);
    assert_eq!(frame.document(), second);
    harness.finish();
    other.finish();
}

#[gpui::test]
fn the_view_takes_focus_with_its_handle(cx: &mut TestAppContext) {
    let mut harness = SourceHarness::open(cx, "vs-surface-focus", DOC_LF);
    assert!(!harness.ui.part_focused());
    harness.ui.focus_part();
    assert!(harness.ui.part_focused());
    harness.finish();
}

#[gpui::test]
fn gutter_and_caret_share_document_breakpoints_without_dirtying_the_saved_input(
    cx: &mut TestAppContext,
) {
    let mut view = SourceHarness::open(cx, "gutter-toggle", b"test Sample\n  wait 1 ms\n");
    view.ui.draw();
    let before = view.snapshot();
    let widget = view.widget();
    view.ui.update(|_, _, cx| {
        widget.update(cx, |e, cx| {
            let g = e.generation();
            assert!(!e.request_gutter_breakpoint(g + 1, 0, cx));
            assert!(!e.request_gutter_breakpoint(g, 400, cx));
            assert!(e.request_gutter_breakpoint(g, 0, cx));
        })
    });
    view.ui.draw();
    let rows = view.ui.read(|v, _| v.breakpoint_rows());
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].row, Some(0));
    assert_eq!(rows[0].target, hbs_workspace::BreakpointTarget::Pending);
    view.ui
        .update(|v, _, cx| v.toggle_current_breakpoint(cx).unwrap());
    view.ui.draw();
    assert!(view.ui.read(|v, _| v.breakpoint_rows()).is_empty());
    let after = view.snapshot();
    assert_eq!(before.revision, after.revision);
    assert!(!after.dirty);
}
