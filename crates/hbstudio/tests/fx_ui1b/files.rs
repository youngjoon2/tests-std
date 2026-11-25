//! Opening files (FR-UXA-47, FR-UXA-48): a file already open comes forward as the user left
//! it, and a test file name in other letter case is told why it is no test file.

use gpui::TestAppContext;
use hbs_workspace::NavTarget;

use crate::scenario::{caret, caret_at, notices, open, start_scenario};
use crate::support::ScratchApp;

/// FR-UXA-47: catches an already open file whose caret goes to the start when the file finder
/// or the explorer chooses it (both open at `NavTarget::Start`). The caret put in the middle
/// of `boot.hbt` is where it was after another file was opened and `boot.hbt` chosen again.
/// Before FX-UI1b the caret went to byte 0.
#[gpui::test]
fn an_open_file_chosen_again_keeps_its_caret(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1b-open-keeps-caret");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = start_scenario(cx, &scratch, None);
    let boot = open(&mut h, &scratch, "tests/boot.hbt", NavTarget::Start);
    caret_at(&mut h, boot, 7);
    h.settle();
    open(&mut h, &scratch, "tests/complete.hbt", NavTarget::Start);
    let again = open(&mut h, &scratch, "tests/boot.hbt", NavTarget::Start);
    assert_eq!(again, boot);
    assert_eq!(caret(&h, boot), 7);
}

/// FR-UXA-48: catches a test file name in other letter case that opens as a plain document
/// without a word. `TC.CSV` opens, and a warning says it is no test file because its extension
/// is not lowercase; an import of it says the same instead of "choose a test file". Before
/// FX-UI1b nothing was said on opening and the import gave the general refusal.
#[gpui::test]
fn a_test_name_in_other_letter_case_is_told(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1b-letter-case");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let file = "tests/TC.CSV";
    scratch.write(&scratch.project_path(file), b"step,action\n");
    let mut h = start_scenario(cx, &scratch, None);
    open(&mut h, &scratch, file, NavTarget::Start);
    let path = scratch.project_path(file);
    let (_, last) = notices(&h).pop().unwrap();
    assert_eq!(
        last,
        format!(
            "{}: 테스트 파일이 아님: 확장자 .CSV는 소문자 .hbt나 .csv가 아님",
            path.display()
        )
    );
    let refused = hbs_workspace::scenario_file::format_of(&path).unwrap_err();
    assert_eq!(
        refused.message(hbs_workspace::Language::English),
        "Not a test file: the extension .CSV is not lowercase .hbt or .csv"
    );
    assert!(hbs_workspace::scenario_file::format_of(&scratch.project_path("tests/a.csv")).is_ok());
}
