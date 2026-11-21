//! The hand-written copy of the part-2 command table of the assembly (S2-CG plan 7.4 item 10,
//! 8.1, G-3; written by contract row c2, in its own file, plan cut-11).
//!
//! Written by hand from `ux.md` 4.8 ("팔레트의 명령") and `hbstudio.md` 49.21, not copied from
//! the product constants: a wave package can change `COMMANDS_PART2` but not this copy.

/// The commands of part 2 as (id, title), in their order.
pub fn expected_commands_part2() -> Vec<(&'static str, &'static str)> {
    vec![
        ("hbstudio.editor.show_completions", "편집기: 완성 보이기"),
        ("hbstudio.editor.quick_fix", "편집기: 빠른 수정"),
        ("hbstudio.editor.next_diagnostic", "편집기: 다음 진단"),
        ("hbstudio.editor.previous_diagnostic", "편집기: 이전 진단"),
    ]
}
