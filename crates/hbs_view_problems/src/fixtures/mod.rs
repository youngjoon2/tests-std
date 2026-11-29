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

/// The panel's line of a registry layer that did not run because the project file is over its
/// input limit (package FU-LANG): the limit's words in the window's language after the file's
/// path. Catches the limit in English in a Korean window and the limit called the system's
/// message (`운영체제 원문`), as before FU-LANG, and a line in the other language.
#[test]
fn a_project_file_over_its_input_limit_is_said_in_the_windows_language() {
    use hbs_ui::UiLanguage::{English, Korean};
    use hbs_workspace::{
        CheckLayer, Freshness, InputLimitExceeded, LayerReason, ProjectFileFault,
        ProjectFileProblem,
    };
    let record = LayerRecord::Unavailable {
        reason: LayerReason::ProjectFile(ProjectFileFault::File {
            path: Arc::from(std::path::Path::new(
                r"C:\hbs-fixture\프로젝트\hbstudio.toml",
            )),
            problem: ProjectFileProblem::Limit(InputLimitExceeded::Line {
                line: 2,
                size: 65_537,
                limit: 65_536,
            }),
        }),
        freshness: Freshness::Current,
    };
    let line = |lang| crate::rows::layer_text(lang, CheckLayer::Registry, &record, None);
    assert_eq!(
        line(Korean),
        r"레지스트리: 쓸 수 없음(프로젝트 파일에 문제가 있음 · C:\hbs-fixture\프로젝트\hbstudio.toml: 쓸 수 없음(입력 한도): 2행 길이 65537바이트, 한도 65536바이트)"
    );
    assert_eq!(
        line(English),
        r"Registry: Unavailable (Problem with the project file · C:\hbs-fixture\프로젝트\hbstudio.toml: Unavailable (input limit): line 2 is 65537 bytes, limit 65536 bytes)"
    );
}
