//! Fixed registrations and hand evidence for the actual engine scenario.
use super::CONTRACT;
use crate::support::{code_spans, section, spec_table};
use hbstudio::fixtures::part4;
use hbstudio::{
    COMMANDS, COMMANDS_PART2, COMMANDS_STAGE3, COMMANDS_STAGE4, PANEL_RESULTS, PANEL_RUN,
};
use std::collections::HashSet;
#[test]
fn stage_four_uses_the_shell_keys_and_the_example_names() {
    assert_eq!(
        COMMANDS_STAGE4.map(|(id, title)| (id, title.korean)),
        part4::expected_commands_stage4()
    );
    assert_eq!([PANEL_RUN, PANEL_RESULTS], part4::PANELS);
    let mut ids = HashSet::new();
    for (id, _) in COMMANDS
        .into_iter()
        .chain(COMMANDS_PART2)
        .chain(COMMANDS_STAGE3)
        .chain(COMMANDS_STAGE4)
    {
        assert!(ids.insert(id), "{id}");
    }
    assert_eq!(
        COMMANDS_STAGE4.map(|(id, _)| id),
        [
            hbs_shell::RUN_START,
            hbs_shell::RUN_STOP,
            hbs_shell::RUN_RERUN
        ]
    );
    let contract = section(CONTRACT, "## 49.33 조립 4부");
    let table = spec_table(contract, &["id", "제목", "키", "동작"]).unwrap();
    assert_eq!(table.rows.len(), 3);
    for ((id, title), row) in COMMANDS_STAGE4.into_iter().zip(table.rows) {
        assert_eq!(code_spans(&row[0]), [id]);
        assert_eq!(code_spans(&row[1]), [title.korean]);
    }
    let design = include_str!("../../../../docs/design/14-example.md");
    for name in part4::TEST_TITLES {
        assert!(design.contains(name));
    }
    for id in part4::PANELS {
        assert!(contract.contains(id));
    }
}
