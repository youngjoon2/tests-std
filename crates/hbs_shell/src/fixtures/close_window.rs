//! The window-close confirmation written by hand (S2-CG plan 6.4; written by S2-CGa row 2):
//! its title, its three answers with the cancel index, and the message for one, eight and
//! eleven titles of dirty tabs.
//!
//! Written from `ux.md` 2.1.1 ("창을 닫을 때") and `hbs_shell.md` 48.6: the titles in strip
//! order, each in quotes and separated by `, `, at most eight of them and `외 {n}개` for the
//! rest, then `의 변경 내용을 저장할까요?`, the ending of the unsaved-changes confirmation.
//! The titles are invented.

/// The window-close confirmation as plain parts, to compare with the `ModalSpec` the shell
/// shows: `initial` is the index of the answer focused when it is shown and `cancel` the one
/// `escape` chooses. The title and the answers are `[English, Korean]` (ADR 0037 A); the
/// messages are the Korean ones, and `english_messages` the English ones.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CloseWindow {
    pub title: [&'static str; 2],
    pub choices: [[&'static str; 2]; 3],
    pub initial: usize,
    pub cancel: usize,
    /// How many titles the message names before `외 {n}개`.
    pub names_max: usize,
    /// The titles of the dirty tabs in strip order, and the message for them.
    pub messages: Vec<(Vec<&'static str>, &'static str)>,
    /// The English message for the titles of the same row of `messages`.
    pub english_messages: Vec<&'static str>,
}

pub fn expected_close_window() -> CloseWindow {
    CloseWindow {
        title: ["Unsaved changes", "저장 안 된 변경"],
        choices: [
            ["Save all", "모두 저장"],
            ["Discard", "저장 안 함"],
            ["Cancel", "취소"],
        ],
        english_messages: vec![
            "Save changes to '벤치 시험 1.hbt'?",
            "Save changes to '가.hbt', '나.hbt', '다.hbt', '라.hbt', '마.hbt', '바.hbt', \
             '사.hbt', 'settings.toml'?",
            "Save changes to '가.hbt', '나.hbt', '다.hbt', '라.hbt', '마.hbt', '바.hbt', \
             '사.hbt', '아.hbt' and 3 more?",
        ],
        initial: 2,
        cancel: 2,
        names_max: 8,
        messages: vec![
            (
                vec!["벤치 시험 1.hbt"],
                "'벤치 시험 1.hbt'의 변경 내용을 저장할까요?",
            ),
            (
                vec![
                    "가.hbt",
                    "나.hbt",
                    "다.hbt",
                    "라.hbt",
                    "마.hbt",
                    "바.hbt",
                    "사.hbt",
                    "settings.toml",
                ],
                "'가.hbt', '나.hbt', '다.hbt', '라.hbt', '마.hbt', '바.hbt', '사.hbt', \
                 'settings.toml'의 변경 내용을 저장할까요?",
            ),
            (
                vec![
                    "가.hbt", "나.hbt", "다.hbt", "라.hbt", "마.hbt", "바.hbt", "사.hbt", "아.hbt",
                    "자.hbt", "차.hbt", "카.hbt",
                ],
                "'가.hbt', '나.hbt', '다.hbt', '라.hbt', '마.hbt', '바.hbt', '사.hbt', \
                 '아.hbt' 외 3개의 변경 내용을 저장할까요?",
            ),
        ],
    }
}
