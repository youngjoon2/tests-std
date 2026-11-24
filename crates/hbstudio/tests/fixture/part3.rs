//! Independent copies and document evidence for assembly part 3.
use super::{CONTRACT, SHELL, UX};
use crate::support::{code_spans, section, spec_table};
use hbs_shell::{PROBLEMS_SHOW, SHELL_COMMANDS};
use hbstudio::fixtures::part3::{expected_commands_stage3, expected_panels_stage3};
use hbstudio::{COMMANDS, COMMANDS_PART2, COMMANDS_STAGE3, PANEL_COMMAND, PANEL_PROBLEMS};
use std::collections::HashSet;

#[test]
fn part_three_adds_the_declared_commands_and_panels_in_order() {
    assert_eq!(
        COMMANDS_STAGE3
            .map(|(id, title)| (id, title.korean))
            .to_vec(),
        expected_commands_stage3()
    );
    assert_eq!([PANEL_COMMAND, PANEL_PROBLEMS], expected_panels_stage3());
    assert_eq!(COMMANDS_STAGE3[3].0, PROBLEMS_SHOW);
    let mut ids: HashSet<&str> = COMMANDS
        .iter()
        .chain(&COMMANDS_PART2)
        .map(|(id, _)| *id)
        .collect();
    ids.extend(SHELL_COMMANDS.iter().map(|(id, _, _)| *id));
    for (id, _) in COMMANDS_STAGE3 {
        assert!(ids.insert(id), "{id}");
    }
}

#[test]
fn each_part_three_title_and_panel_has_its_documented_source() {
    let contract = section(CONTRACT, "## 49.31 조립 3부");
    let table = spec_table(contract, &["id", "제목", "하는 일", "쓸 수 없을 때"])
        .expect("command table in 49.31");
    assert_eq!(table.rows.len(), expected_commands_stage3().len());
    for ((id, title), row) in expected_commands_stage3().into_iter().zip(&table.rows) {
        assert_eq!(code_spans(&row[0]), [id]);
        assert_eq!(code_spans(&row[1]), [title]);
        assert!(!row[2].is_empty() && !row[3].is_empty());
        if title.starts_with("보기: ") {
            assert!(UX.contains(title));
        }
    }
    assert!(SHELL.contains(PROBLEMS_SHOW));
    for panel in expected_panels_stage3() {
        assert!(contract.contains(panel));
    }
}
