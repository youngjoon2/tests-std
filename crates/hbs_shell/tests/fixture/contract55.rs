//! One test per property of the fixtures of contract 55, the four new rows of
//! `expected_keymap_stage3` and `expected_contract55_strings` (S3-CGa row a0; G plan 4.2, 5.1),
//! checked with small rules written here, never with the code under test; the copy tests of
//! the command ids; and their evidence in `ux.md` 7.1 and 12 and in the reference tables 2.11
//! and 19.5 (G plan G-3). The copy test of all sixteen rows against `KEYMAP` and the evidence
//! tests of the "Windows 기본 키" rows are the ones of stage 1 in the parent module.

use super::{REFERENCE, UX, normalized, section, shell_ids};
use crate::support::{code_spans, spec_table};
use hbs_shell::{
    FILE_FINDER, PROBLEMS_SHOW, RESERVED_KEYS, RUN_RERUN, RUN_START, RUN_STOP, SETTINGS_OPEN,
    ShellAction,
    fixtures::{Evidence, expected_contract55_strings, expected_keymap, expected_keymap_stage3},
};
use std::collections::HashSet;

/// The actions contract 55 adds.
const NEW_ACTIONS: [ShellAction; 4] = [
    ShellAction::RunStart,
    ShellAction::RunStop,
    ShellAction::RunRerun,
    ShellAction::ShowProblems,
];

// --- the four new key rows ---------------------------------------------------------------

#[test]
fn the_keymap_keeps_the_twelve_keys_of_stage_2_and_ends_with_the_four_of_contract_55() {
    let rows = expected_keymap_stage3();
    assert_eq!(rows.len(), 16);
    // The twelve rows of contracts 4, 46 and 48 keep their places, actions and evidence.
    assert_eq!(rows[..12], expected_keymap()[..]);
    let last: Vec<_> = rows[12..]
        .iter()
        .map(|(key, action, _)| (*key, *action))
        .collect();
    assert_eq!(
        last,
        [
            ("f4", ShellAction::RunStart),
            ("shift-f5", ShellAction::RunStop),
            ("ctrl-shift-f5", ShellAction::RunRerun),
            ("ctrl-shift-m", ShellAction::ShowProblems),
        ]
    );
    for (key, action, _) in &rows[..12] {
        assert!(!NEW_ACTIONS.contains(action), "{key}");
    }
    // Each new action has one key.
    for action in NEW_ACTIONS {
        assert_eq!(
            rows.iter().filter(|(_, row, _)| *row == action).count(),
            1,
            "{action:?}"
        );
    }
}

#[test]
fn the_reference_tables_of_the_new_keys_have_the_expected_columns() {
    let debugger = spec_table(REFERENCE, "### 2.11 디버거").unwrap();
    assert_eq!(
        debugger.header,
        ["키", "동작", "문맥(언제 동작하는가)", "줄"]
    );
    let problems = spec_table(REFERENCE, "### 19.5 Windows 기본 키").unwrap();
    assert_eq!(problems.header, ["묶음(절)", "동작", "키", "문맥", "출처"]);
}

#[test]
fn every_key_with_debugger_table_evidence_is_that_row_of_reference_2_11() {
    let mut seen = 0;
    for (key, _, evidence) in expected_keymap_stage3() {
        let Evidence::ZedDebuggerTable {
            section,
            action,
            context,
            line,
        } = evidence
        else {
            continue;
        };
        seen += 1;
        assert_eq!(section, "2.11", "{key}");
        let table = spec_table(REFERENCE, "### 2.11 디버거").unwrap();
        // The key cell is the key in the reference's notation: `Shift-F5` is `shift-f5`.
        let rows: Vec<_> = table
            .rows
            .iter()
            .filter(|row| normalized(&row[0]) == key)
            .collect();
        assert_eq!(rows.len(), 1, "{key}: one row of 2.11 gives the key");
        let row = rows[0];
        assert_eq!(code_spans(&row[1]).first(), Some(&action), "{key}");
        assert_eq!(row[2], context, "{key}");
        assert_eq!(row[3], line, "{key}");
    }
    assert_eq!(
        seen, 3,
        "f4, shift-f5 and ctrl-shift-f5 follow the table of 2.11"
    );
}

#[test]
fn the_tables_the_new_keys_cite_are_reference_tables_of_ux_12() {
    // Reference 1.1 counts the table of 2.11 among its key tables, and `ux.md` 12 ("키") says
    // the reference's tables are the key tables of reference 1.1 and, from contract 55, the
    // "Windows 기본 키" tables of 19.5 to 24.5.
    let reference = section(REFERENCE, "### 1.1 따르는 범위");
    assert!(
        reference
            .lines()
            .any(|line| line.starts_with("| 키 표(2.11절,")),
        "reference 1.1 lists the table of 2.11 as a key table"
    );
    let checks = spec_table(UX, "## 12. 기계 검사와 소유자 확인").unwrap();
    let keys = checks
        .rows
        .iter()
        .find(|row| row[0] == "키")
        .expect("the row 키 of ux.md 12");
    assert!(keys[1].contains("참고서 §1.1이 적은 키 표"), "{}", keys[1]);
    for table in ["§19.5", "§20.6", "§21.4", "§22.5", "§23.4", "§24.5"] {
        assert!(
            keys[1].contains(table),
            "ux.md 12 names {table}: {}",
            keys[1]
        );
    }
    for (key, action, evidence) in expected_keymap_stage3() {
        if !NEW_ACTIONS.contains(&action) {
            continue;
        }
        match evidence {
            Evidence::ZedDebuggerTable { section, .. } => assert_eq!(section, "2.11", "{key}"),
            Evidence::Zed { section, .. } => {
                assert!(keys[1].contains(&format!("§{section}")), "{key}")
            }
            other => panic!("{key}: a key of contract 55 has the evidence {other:?}"),
        }
    }
}

// --- ux.md 7.1 ------------------------------------------------------------------------------

#[test]
fn ux_7_1_counts_sixteen_shell_keys() {
    let keys = section(UX, "### 7.1 키 [요구]");
    assert!(keys.contains("셸의 고정 키는 열여섯 줄이다"));
    assert_eq!(expected_keymap_stage3().len(), 16);
}

#[test]
fn ux_7_1_reserves_the_unmodified_keys_of_reserved_keys_and_no_key_of_the_map() {
    let keys = section(UX, "### 7.1 키 [요구]");
    assert!(keys.contains("셸이 예약한 디버거 키는 수식 없는 F5, F6, F9, F10, F11이다"));
    assert_eq!(RESERVED_KEYS, ["f5", "f6", "f9", "f10", "f11"]);
    let map: HashSet<_> = expected_keymap_stage3()
        .into_iter()
        .map(|(key, _, _)| key)
        .collect();
    for key in RESERVED_KEYS {
        assert!(!map.contains(key), "{key}");
    }
    // The modified keys of F5 are keys of the map, not reserved ones (G plan OD-13 (a)).
    assert!(map.contains("shift-f5") && map.contains("ctrl-shift-f5"));
}

#[test]
fn no_shell_key_is_a_key_ux_7_1_says_is_not_taken() {
    // The table "2단계 키 표에서 가져오지 않는 Zed의 키" at the end of 7.1: its second cell
    // names the keys not taken. `ctrl-shift-m` left it with contract 55 (G plan OD-14 (a)).
    let keys = section(UX, "### 7.1 키 [요구]");
    let start = keys
        .find("**2단계 키 표에서 가져오지 않는 Zed의 키**")
        .expect("the table of keys not taken");
    let rows: Vec<_> = keys[start..]
        .lines()
        .filter(|line| line.starts_with("| §"))
        .collect();
    assert!(rows.iter().any(|row| row.starts_with("| §13.7 ")));
    for (key, _, _) in expected_keymap_stage3() {
        for row in &rows {
            let not_taken = row.split(" | ").nth(1).unwrap_or_default();
            assert!(
                !code_spans(not_taken).contains(&key),
                "{key} is a shell key and ux.md 7.1 says it is not taken: {row}"
            );
        }
    }
}

// --- the command ids ----------------------------------------------------------------------

#[test]
fn the_contract_55_command_ids_equal_their_hand_written_copies() {
    let copy = expected_contract55_strings();
    assert_eq!(RUN_START, copy.run_start);
    assert_eq!(RUN_STOP, copy.run_stop);
    assert_eq!(RUN_RERUN, copy.run_rerun);
    assert_eq!(PROBLEMS_SHOW, copy.problems_show);
}

#[test]
fn the_command_ids_of_the_new_keys_are_in_the_shell_namespace_distinct_and_not_shell_commands() {
    let copy = expected_contract55_strings();
    let ids = [
        copy.run_start,
        copy.run_stop,
        copy.run_rerun,
        copy.problems_show,
    ];
    let mut all: HashSet<_> = [FILE_FINDER, SETTINGS_OPEN].into_iter().collect();
    for id in ids {
        assert!(id.starts_with("shell."), "{id}");
        assert!(
            !shell_ids().contains(&id),
            "{id} is registered by the assembly, not one of the shell's four"
        );
        assert!(all.insert(id), "{id} is the id of another key's command");
    }
}
