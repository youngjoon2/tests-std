use crate::{LayerRecord, rows::Input};
use std::sync::Arc;

#[test]
fn group_header_and_tooltip_reuse_the_saved_input_names() {
    use crate::rows::Rows;
    use hbs_ui::tree::TreeSource;
    use std::path::Path;

    let input = Input {
        document: hbs_workspace::fixtures::snapshot_lf("test Header"),
        analysis: None,
        now: None,
        unsaved: [Arc::from(Path::new("example.dut.toml"))].into(),
    };
    let rows = Rows::new(
        &[input],
        hbs_ui::UiLanguage::English,
        None,
        Default::default(),
        &crate::ProblemFilter::default(),
    )
    .unwrap();
    let first = rows.row(0).unwrap();
    let second = rows.row(0).unwrap();
    let detail = first.detail.unwrap();
    let again = second.detail.unwrap();
    assert!(detail.contains("Based on saved content: example.dut.toml"));
    assert_eq!(detail.as_ptr(), again.as_ptr());
    let tip = rows.row_tooltip(0).unwrap();
    let again = rows.row_tooltip(0).unwrap();
    assert!(tip.contains("Based on saved content: example.dut.toml"));
    assert_eq!(tip.as_ptr(), again.as_ptr());
}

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
        r"Registry: Unavailable (problem with the project file · C:\hbs-fixture\프로젝트\hbstudio.toml: Unavailable (input limit): line 2 is 65537 bytes, limit 65536 bytes)"
    );
}

/// The panel's line of a bench layer that did not run because a file of the DUT profile chain,
/// or the profile's procedure file, is over its input limit (package FU-LIM): the limit's words
/// in the window's language after the file. Catches the limit in English in a Korean window,
/// the limit called the system's message (`운영체제 원문` / `OS raw text`, as before FU-LIM), and
/// the chain's and the procedure file's words swapped.
#[test]
fn a_profile_chain_or_procedure_file_over_its_input_limit_is_said_in_the_windows_language() {
    use hbs_ui::UiLanguage::{English, Korean};
    use hbs_workspace::{
        ChainError, CheckLayer, Freshness, InputError, InputLimitExceeded, LayerReason,
        ProcedureProblem, ProfileProblem,
    };
    let record = |problem| LayerRecord::Unavailable {
        reason: LayerReason::DutProfileNotLoaded(problem),
        freshness: Freshness::Current,
    };
    let chain = record(ProfileProblem::Chain(ChainError::Input(
        InputError::Limit {
            path: std::path::PathBuf::from(r"C:\hbs-fixture\프로젝트\duts\base.dut.toml"),
            exceeded: InputLimitExceeded::Bytes {
                size: 2_097_153,
                limit: 2_097_152,
            },
        },
    )));
    let procedure = record(ProfileProblem::Procedures(ProcedureProblem::Input(
        InputError::Limit {
            path: std::path::PathBuf::from(r"C:\hbs-fixture\프로젝트\duts\절차.hbt"),
            exceeded: InputLimitExceeded::Line {
                line: 2,
                size: 65_537,
                limit: 65_536,
            },
        },
    )));
    let line = |lang, record| crate::rows::layer_text(lang, CheckLayer::Bench, record, None);
    assert_eq!(
        line(Korean, &chain),
        r"DUT 프로필과 벤치: 쓸 수 없음(DUT 프로필을 읽지 못함 · C:\hbs-fixture\프로젝트\duts\base.dut.toml · 쓸 수 없음(입력 한도): 크기 2097153바이트, 한도 2097152바이트)"
    );
    assert_eq!(
        line(English, &chain),
        r"DUT profile and bench: Unavailable (could not read the DUT profile · C:\hbs-fixture\프로젝트\duts\base.dut.toml · Unavailable (input limit): size 2097153 bytes, limit 2097152 bytes)"
    );
    assert_eq!(
        line(Korean, &procedure),
        r"DUT 프로필과 벤치: 쓸 수 없음(DUT 절차 파일을 읽지 못함 · C:\hbs-fixture\프로젝트\duts\절차.hbt · 쓸 수 없음(입력 한도): 2행 길이 65537바이트, 한도 65536바이트)"
    );
    assert_eq!(
        line(English, &procedure),
        r"DUT profile and bench: Unavailable (could not read the DUT procedure file · C:\hbs-fixture\프로젝트\duts\절차.hbt · Unavailable (input limit): line 2 is 65537 bytes, limit 65536 bytes)"
    );
}

/// The tooltip of a layer `쓸 수 없음(DUT 프로필을 고르지 않음)` ends in its next step (package
/// UXR-FLOW) in both languages; a layer unavailable for another reason, or one with counts,
/// has none. Catches a next step said where Enter does nothing.
#[test]
fn only_a_layer_without_a_dut_profile_says_its_next_step() {
    use crate::rows::{DUT_NEXT_STEP, with_next_step};
    use hbs_workspace::{Freshness, LayerReason};
    let none = LayerRecord::Unavailable {
        reason: LayerReason::NoDutProfile,
        freshness: Freshness::Current,
    };
    for (lang, step) in [
        (hbs_ui::UiLanguage::Korean, DUT_NEXT_STEP.1),
        (hbs_ui::UiLanguage::English, DUT_NEXT_STEP.0),
    ] {
        assert_eq!(with_next_step(lang, "x".into(), &none), format!("x{step}"));
        assert_eq!(
            with_next_step(lang, "x".into(), &LayerRecord::Searching),
            "x"
        );
    }
}
