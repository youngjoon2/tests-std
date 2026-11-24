//! The fixed strings of the palette, the shell commands and the unsaved-changes
//! confirmation, written by hand from S1-CG plan 3.6 and `ux.md` 2.1.1 and 2.1.2. A text the
//! shell shows in both languages is written `[English, Korean]` (ADR 0037 A).

/// The fixed strings of the palette and of the shell commands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShellStrings {
    /// The placeholder of the query field (Korean; the palette pairs it with `Run command`).
    pub palette_placeholder: &'static str,
    /// The list's text when no command matches (Korean; paired with `No matching commands`).
    pub palette_empty: &'static str,
    /// The four shell commands as `(id, [English, Korean] title, key hint)`, in palette order.
    pub commands: [(&'static str, [&'static str; 2], &'static str); 4],
    /// The reason of save and close while no document tab is active.
    pub no_document_tab: &'static str,
    /// The reason of next and previous while the strip has fewer than two entries.
    pub no_other_tab: &'static str,
}

pub fn expected_strings() -> ShellStrings {
    ShellStrings {
        palette_placeholder: "명령 실행",
        palette_empty: "일치하는 명령 없음",
        commands: [
            ("shell.tab.save", ["Tab: Save", "탭: 저장"], "Ctrl+S"),
            ("shell.tab.close", ["Tab: Close", "탭: 닫기"], "Ctrl+W"),
            (
                "shell.tab.next",
                ["Tab: Next tab", "탭: 다음 탭"],
                "Ctrl+PageDown",
            ),
            (
                "shell.tab.previous",
                ["Tab: Previous tab", "탭: 이전 탭"],
                "Ctrl+PageUp",
            ),
        ],
        no_document_tab: "열린 문서 탭 없음",
        no_other_tab: "옮겨 갈 탭 없음",
    }
}

/// The unsaved-changes confirmation as plain parts, to compare with the `ModalSpec` of
/// `Shell::confirmation()`: `initial` is the index of the answer focused when it is shown
/// and `cancel` the one `escape` chooses. Each text is `[English, Korean]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnsavedConfirm {
    pub title: [&'static str; 2],
    pub message: [String; 2],
    pub detail: [&'static str; 2],
    pub choices: [[&'static str; 2]; 3],
    pub initial: usize,
    pub cancel: usize,
}

/// The confirmation for a tab titled `title`.
pub fn expected_unsaved_confirm(title: &str) -> UnsavedConfirm {
    UnsavedConfirm {
        title: ["Unsaved changes", "저장 안 된 변경"],
        message: [
            ["Save changes to '", title, "'?"].concat(),
            ["'", title, "'의 변경 내용을 저장할까요?"].concat(),
        ],
        detail: [
            "Your changes will be lost if you discard them.",
            "저장하지 않으면 변경 내용이 사라집니다.",
        ],
        choices: [
            ["Save", "저장"],
            ["Discard", "저장 안 함"],
            ["Cancel", "취소"],
        ],
        initial: 2,
        cancel: 2,
    }
}
