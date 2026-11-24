//! The copy test and the evidence test of the part-2 command table (S2-CG plan G-3, 7.4 item
//! 10; `hbstudio.md` 49.21, 49.26).

use hbstudio::fixtures::part1::expected_commands;
use hbstudio::fixtures::part2::expected_commands_part2;
use hbstudio::{COMMANDS, COMMANDS_PART2};

use super::UX;
use crate::support::{code_spans, section};

/// Catches a part-2 command whose id or title changed, or that moved in the order.
#[test]
fn the_part2_commands_are_the_fixture() {
    assert_eq!(
        COMMANDS_PART2
            .map(|(id, title)| (id, title.korean))
            .to_vec(),
        expected_commands_part2()
    );
}

/// Catches a part-2 command id that is also a part-1 id: two registrations of one command.
#[test]
fn the_part2_ids_are_new_ids() {
    for (id, _) in expected_commands_part2() {
        assert!(id.starts_with("hbstudio.editor."), "{id}");
        assert!(
            !expected_commands().iter().any(|(known, _)| *known == id),
            "{id} is a part-1 command"
        );
    }
    let mut ids: Vec<&str> = COMMANDS
        .iter()
        .chain(COMMANDS_PART2.iter())
        .map(|(id, _)| *id)
        .collect();
    let count = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), count);
}

/// Catches a title that is not the one `ux.md` 4.8 names for the command, in its order.
#[test]
fn the_part2_titles_are_the_palette_commands_of_ux_4_8() {
    let text = section(UX, "### 4.8 완성, 진단, outline (2단계)");
    let Some(line) = text
        .lines()
        .find(|line| line.starts_with("- 팔레트의 명령은"))
    else {
        panic!("ux.md 4.8 names no palette commands");
    };
    let titles: Vec<&str> = expected_commands_part2()
        .iter()
        .map(|(_, title)| *title)
        .collect();
    let named: Vec<&str> = code_spans(line)
        .into_iter()
        .filter(|span| span.starts_with("편집기: "))
        .collect();
    assert_eq!(titles, named);
}
