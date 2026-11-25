use crate::{LayerRecord, rows::Input};
use std::sync::Arc;

#[test]
fn outdated_findings_are_not_located_in_a_shorter_revision() {
    let hand = hbs_workspace::fixtures::analysis_example();
    let mut doc = (*hand.snapshot).clone();
    let mut edit = hbs_text::TextBuffer::new((*doc.text).clone());
    edit.apply(&[hbs_text::Patch {
        range: hbs_text::ByteRange {
            start: 0,
            end: doc.text.as_bytes().len(),
        },
        text: "x".into(),
    }])
    .unwrap();
    doc.revision = edit.revision();
    doc.text = edit.snapshot();
    let group = Input {
        document: Arc::new(doc),
        analysis: Some(hand.done),
        now: None,
        unsaved: std::sync::Arc::from([]),
    }
    .group(hbs_ui::UiLanguage::Korean)
    .unwrap();
    assert!(group.rows.is_empty());
    assert!(
        group
            .layers
            .iter()
            .all(|layer| matches!(layer, LayerRecord::Searching))
    );
}
