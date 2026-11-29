//! The editor paint uses the bundled family for both alphabets.
use crate::{
    UiAppearance,
    editor::{DocumentEditor, EditorOptions, LineBreak},
    fixtures::text::{PlainText, RecordingHost},
};
use gpui::{AppContext, TestAppContext, px};
use std::rc::Rc;

#[gpui::test]
fn source_rows_paint_korean_and_english_in_d2coding(cx: &mut TestAppContext) {
    let mut app = TestAppContext::build_with_text_system(
        cx.dispatcher.clone(),
        None,
        gpui_platform::current_platform(false).text_system(),
    );
    let (editor, cx) = app.add_window_view(|window, cx| {
        crate::install_fonts(cx).unwrap();
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        let host = Rc::new(RecordingHost::new(PlainText::new(
            false,
            &[("한글_Abc", "")],
        )));
        let source = host.source();
        let options = EditorOptions::new(4, None, LineBreak::Lf).unwrap();
        DocumentEditor::new(appearance, options, source, host, 1, window, cx)
    });
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
        let rows = &editor.read(cx).view.rows;
        assert_eq!(rows.len(), 1);
        let segments = &rows[0].layout.segments;
        assert_eq!(segments.len(), 1);
        let text = &segments[0].line;
        assert_eq!(text.text.as_ref(), "한글_Abc");
        assert_eq!(text.font_size, px(15.));
        assert!(!text.runs.is_empty());
        for run in &text.runs {
            assert_eq!(
                cx.text_system()
                    .get_font_for_id(run.font_id)
                    .unwrap()
                    .family
                    .as_ref(),
                "D2Coding"
            );
        }
    });
}
