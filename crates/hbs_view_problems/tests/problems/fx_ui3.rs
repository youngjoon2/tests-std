//! Package FX-UI3 (FR judgment 96 on the FX-PRJ requests 1 and 3): the words of the project
//! section's line of the files a declaration leaves out, and of why a check would not start (the
//! palette's reason of `문제: 프로젝트 검사`), in both languages.
use hbs_ui::UiLanguage::{English, Korean};
use hbs_view_problems::{
    PROJECT_NO_FOLDER, PROJECT_SCANNING, left_out_text_in, project_refusal_reason_in,
    project_refusal_text_in,
};
use hbs_workspace::{LeftOut, NotOnItsOwn, ProjectCheckRefusal};
use std::{path::Path, sync::Arc};

fn left_out(why: NotOnItsOwn) -> LeftOut {
    LeftOut {
        path: Arc::from(Path::new(r"C:\EXAMPLE\project\duts\example.proc.hbt")),
        why,
    }
}

/// The head of the project section says how many files were left out, how many of each
/// declaration and that the check of a test file that uses one reads it; nothing when none was.
/// Catches a count of one kind only, a line in one language, and a line shown for a report that
/// left nothing out.
#[test]
fn the_left_out_line_counts_each_declaration_in_both_languages() {
    let files = [
        left_out(NotOnItsOwn::ProcedureFile),
        left_out(NotOnItsOwn::PackGroupFile),
        left_out(NotOnItsOwn::ProcedureFile),
    ];
    assert_eq!(
        left_out_text_in(Korean, &files).as_deref(),
        Some(
            "따로 검사하지 않은 파일 3개 · DUT 프로필의 절차 파일 2개 · 팩의 그룹 명령 파일 1개 · 그것을 쓰는 테스트 파일의 검사가 읽음"
        )
    );
    assert_eq!(
        left_out_text_in(English, &files).as_deref(),
        Some(
            "Files not checked on their own: 3 · procedure files of DUT profiles: 2 · group command files of packs: 1 · the checks of the test files that use them read them"
        )
    );
    assert_eq!(
        left_out_text_in(Korean, &files[1..2]).as_deref(),
        Some(
            "따로 검사하지 않은 파일 1개 · 팩의 그룹 명령 파일 1개 · 그것을 쓰는 테스트 파일의 검사가 읽음"
        )
    );
    assert_eq!(left_out_text_in(Korean, &[]), None);
}

/// The reason without its `쓸 수 없음(…)` is the palette's, the same words as the panel's line.
/// Catches the palette and the panel saying a refusal in other words.
#[test]
fn a_refusal_has_one_reason_for_the_palette_and_the_panel() {
    for (refusal, phrase) in [
        (ProjectCheckRefusal::NoFolder, PROJECT_NO_FOLDER),
        (ProjectCheckRefusal::Scanning, PROJECT_SCANNING),
    ] {
        for lang in [English, Korean] {
            let reason = project_refusal_reason_in(lang, &refusal);
            assert_eq!(reason, phrase.text(lang));
            assert!(
                project_refusal_text_in(lang, &refusal).contains(&reason),
                "{lang:?}"
            );
        }
    }
}
