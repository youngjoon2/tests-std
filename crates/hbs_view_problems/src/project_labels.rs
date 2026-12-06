//! The words of the panel's project section (package FX-PRJ). Labels in English and Korean; the
//! state words are those of `ux.md` 3 (`찾는 중`, `현재`, `낡음`, `쓸 수 없음(이유)`), no new
//! one.

use hbs_workspace::{
    CheckedText, LeftOut, NotOnItsOwn, OpenError, ProjectCheckKey, ProjectCheckRefusal,
};

/// The project section's name before a check, in English and Korean.
pub const PROJECT: (&str, &str) = ("Project", "프로젝트");
/// The label of the section's button and the palette command's second half.
pub const CHECK_PROJECT: (&str, &str) = ("Check project", "프로젝트 검사");
/// The project tree's line when the check found no test file under the project folder.
pub const PROJECT_NO_TEST_FILES: (&str, &str) = (
    "No test files in the project",
    "프로젝트에 테스트 파일 없음",
);
/// Which text of a file the check read.
pub const CHECKED_EDITOR: (&str, &str) = ("Editor text", "편집기의 글");
pub const CHECKED_DISK: (&str, &str) = ("File on disk", "디스크의 파일");

/// The section's header: `프로젝트 · 파일 {n}개` for a report of `files` files, `프로젝트`
/// without one.
pub fn project_header_in(lang: hbs_ui::UiLanguage, files: Option<usize>) -> String {
    match files {
        Some(n) => {
            let noun = hbs_ui::english_noun(n, "file", "files");
            hbs_ui::ui_format!(lang, "Project · {n} {noun}", "프로젝트 · 파일 {n}개")
        }
        None => lang.label(PROJECT.0, PROJECT.1).to_owned(),
    }
}

/// The input generations a report was made with (`ProjectCheckKey`): the workspace input
/// generation, the registry's (or that the files bound against none) and the context's.
pub fn project_generations_in(lang: hbs_ui::UiLanguage, key: &ProjectCheckKey) -> String {
    let registry = match key.registry {
        Some(generation) => hbs_ui::ui_format!(
            lang,
            "registry generation {}",
            "레지스트리 세대 {}",
            generation.0
        ),
        None => lang.label("no registry", "레지스트리 없음").to_owned(),
    };
    hbs_ui::ui_format!(
        lang,
        "Checked at input generation {} · {registry} · context generation {}",
        "검사한 때 입력 세대 {} · {registry} · 문맥 세대 {}",
        key.inputs,
        key.context
    )
}

/// The line of the files a declaration says are no test files of their own (FX-UI3, FR judgment
/// 96 on the FX-PRJ request 3), at the head of the project section: how many, how many of each
/// declaration, and that the check of a test file that uses one reads it.
/// `따로 검사하지 않은 파일 4개 · DUT 프로필의 절차 파일 3개 · 팩의 그룹 명령 파일 1개 · 그것을 쓰는
/// 테스트 파일의 검사가 읽음`. `None` when the check left none out.
pub fn left_out_text_in(lang: hbs_ui::UiLanguage, left_out: &[LeftOut]) -> Option<String> {
    if left_out.is_empty() {
        return None;
    }
    let count = |why: NotOnItsOwn| left_out.iter().filter(|file| file.why == why).count();
    let mut text = hbs_ui::ui_format!(
        lang,
        "Files not checked on their own: {}",
        "따로 검사하지 않은 파일 {}개",
        left_out.len()
    );
    let procedures = count(NotOnItsOwn::ProcedureFile);
    if procedures > 0 {
        text.push_str(&hbs_ui::ui_format!(
            lang,
            " · procedure files of DUT profiles: {procedures}",
            " · DUT 프로필의 절차 파일 {procedures}개"
        ));
    }
    let groups = count(NotOnItsOwn::PackGroupFile);
    if groups > 0 {
        text.push_str(&hbs_ui::ui_format!(
            lang,
            " · group command files of packs: {groups}",
            " · 팩의 그룹 명령 파일 {groups}개"
        ));
    }
    text.push_str(lang.label(
        " · the checks of the test files that use them read them",
        " · 그것을 쓰는 테스트 파일의 검사가 읽음",
    ));
    Some(text)
}

/// Which text of a file the check read: `편집기의 글` or `디스크의 파일`.
pub fn checked_text_in(lang: hbs_ui::UiLanguage, source: CheckedText) -> &'static str {
    match source {
        CheckedText::Editor { .. } => lang.label(CHECKED_EDITOR.0, CHECKED_EDITOR.1),
        CheckedText::Disk => lang.label(CHECKED_DISK.0, CHECKED_DISK.1),
    }
}

/// The note of the files past the count bound: the bound and how many were not checked.
pub fn over_limit_text_in(lang: hbs_ui::UiLanguage, limit: usize, left: usize) -> String {
    let noun = hbs_ui::english_noun(left, "file", "files");
    hbs_ui::ui_format!(
        lang,
        "More test files than the limit of {limit}: {left} {noun} not checked",
        "테스트 파일이 상한 {limit}개를 넘음: 검사하지 않은 파일 {left}개"
    )
}

/// The note of a scan that did not list the whole folder: the files past its bound are not
/// known, so not checked.
pub fn truncated_scan_text_in(lang: hbs_ui::UiLanguage, limit: usize) -> String {
    hbs_ui::ui_format!(
        lang,
        "The folder has more than {limit} entries: files past them are not known and not checked",
        "폴더의 항목이 {limit}개를 넘음: 그 뒤의 파일은 알지 못해 검사하지 않음"
    )
}

/// `쓸 수 없음(이유)` of a file whose saved bytes could not be opened as a document.
pub fn not_read_text_in(lang: hbs_ui::UiLanguage, error: &OpenError) -> String {
    let model = crate::rows::model_language(lang);
    hbs_schema::language::unavailable(
        model,
        &hbs_workspace::document_words::open_error_system_text_in(model, error),
    )
}

/// Why a project check does not start: no folder is open.
pub const PROJECT_NO_FOLDER: hbs_ui::UiPhrase =
    hbs_ui::UiPhrase::new("no folder open", "열린 폴더 없음");
/// Why a project check does not start: the folder is being scanned.
pub const PROJECT_SCANNING: hbs_ui::UiPhrase =
    hbs_ui::UiPhrase::new("the folder is being scanned", "폴더를 훑는 중");

/// Why a project check was not started, or would not start now: `열린 폴더 없음`,
/// `폴더를 훑는 중`, `폴더를 읽지 못함: <이유>`. The panel's line wraps it in `쓸 수 없음(이유)`
/// ([`project_refusal_text_in`]); the palette's row of `문제: 프로젝트 검사` says the same reason
/// while the command is disabled (FX-UI3).
pub fn project_refusal_reason_in(
    lang: hbs_ui::UiLanguage,
    refusal: &ProjectCheckRefusal,
) -> String {
    let model = crate::rows::model_language(lang);
    match refusal {
        ProjectCheckRefusal::NoFolder => PROJECT_NO_FOLDER.text(lang).to_owned(),
        ProjectCheckRefusal::Scanning => PROJECT_SCANNING.text(lang).to_owned(),
        ProjectCheckRefusal::FolderUnreadable(failure) => hbs_ui::ui_format!(
            lang,
            "could not read the folder: {}",
            "폴더를 읽지 못함: {}",
            hbs_workspace::document_words::system_text_in(model, failure)
        ),
        other => hbs_workspace::document_words::unknown_text_in(model, other),
    }
}

/// `쓸 수 없음(이유)` of a project check that was not started.
pub fn project_refusal_text_in(lang: hbs_ui::UiLanguage, refusal: &ProjectCheckRefusal) -> String {
    let model = crate::rows::model_language(lang);
    hbs_schema::language::unavailable(model, &project_refusal_reason_in(lang, refusal))
}
