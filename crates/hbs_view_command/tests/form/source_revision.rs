use super::{Row, build};
use hbs_workspace::fixtures::{projection as given, snapshot_lf};

#[test]
fn source_preview_requires_the_answers_document_revision() {
    let doc = (*snapshot_lf("  main.on\n")).clone();
    let key = given::projected_analysis(&doc, given::projection_suite()).key;
    let answer = given::form_reply(
        given::form_request(1),
        key,
        doc.text.lines()[0].id,
        given::form_suite_set(),
    );
    let rows = |doc| build(hbs_ui::UiLanguage::English, &answer, &[], None, Some(doc));
    assert!(
        matches!(rows(&doc).editor.first(),Some(Row::Source(text)) if text.as_str()=="  main.on")
    );
    let mut buffer = hbs_text::TextBuffer::new((*doc.text).clone());
    buffer
        .apply(&[hbs_text::Patch {
            range: hbs_text::ByteRange { start: 0, end: 0 },
            text: "# changed ".into(),
        }])
        .unwrap();
    let doc = hbs_workspace::DocumentSnapshot {
        revision: buffer.revision(),
        ..doc.clone()
    };
    assert!(
        !rows(&doc)
            .editor
            .iter()
            .any(|row| matches!(row, Row::Source(_)))
    );
}
