//! The four palette commands of part 2 (`hbstudio.md` 49.21; S2-CG plan 7.4 item 10, cut-11:
//! in their own file, apart from the part-1 table).
//!
//! Written by contract row c2: the ids and the titles. The assembly registers them after
//! `COMMANDS` (`assembly_register.rs`) and runs `SourceView::perform` on the active tab's view
//! (`assembly_commands.rs`; package S2-G10).

/// `편집기: 완성 보이기`: `perform(EditorAction::ShowCompletions)` (`ux.md` 4.8, key
/// `ctrl-space`).
pub const COMMAND_EDITOR_COMPLETIONS: &str = "hbstudio.editor.show_completions";
/// `편집기: 빠른 수정`: `perform(EditorAction::ShowQuickFixes)` (key `ctrl-.`).
pub const COMMAND_EDITOR_QUICK_FIX: &str = "hbstudio.editor.quick_fix";
/// `편집기: 다음 진단`: `perform(EditorAction::NextDiagnostic)` (key `f8`).
pub const COMMAND_EDITOR_NEXT_DIAGNOSTIC: &str = "hbstudio.editor.next_diagnostic";
/// `편집기: 이전 진단`: `perform(EditorAction::PreviousDiagnostic)` (key `shift-f8`).
pub const COMMAND_EDITOR_PREVIOUS_DIAGNOSTIC: &str = "hbstudio.editor.previous_diagnostic";

/// The commands of part 2 as (id, title in both languages), in the order the assembly
/// registers them after `COMMANDS` and the palette lists them (`ux.md` 4.8: "팔레트의 명령").
/// Each one is `쓸 수 없음(열린 문서 탭 없음)` while no document tab is active, like the part-1
/// editor commands.
pub const COMMANDS_PART2: [(&str, hbs_ui::UiPhrase); 4] = [
    (
        COMMAND_EDITOR_COMPLETIONS,
        hbs_ui::UiPhrase::new("Editor: Show completions", "편집기: 완성 보이기"),
    ),
    (
        COMMAND_EDITOR_QUICK_FIX,
        hbs_ui::UiPhrase::new("Editor: Quick fix", "편집기: 빠른 수정"),
    ),
    (
        COMMAND_EDITOR_NEXT_DIAGNOSTIC,
        hbs_ui::UiPhrase::new("Editor: Next diagnostic", "편집기: 다음 진단"),
    ),
    (
        COMMAND_EDITOR_PREVIOUS_DIAGNOSTIC,
        hbs_ui::UiPhrase::new("Editor: Previous diagnostic", "편집기: 이전 진단"),
    ),
];
