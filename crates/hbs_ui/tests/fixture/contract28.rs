//! The fixture `completion` and the G-3 tests of `COMPLETION_KEYMAP`: the copy test against
//! `fixtures::completion` and the evidence test against the reference's completion section
//! and `ux.md` 7.1 (S2-CGa row 1; S2-CG plan 5.4, 5.5).
//!
//! The same two tests for `LANGUAGE_KEYMAP` (reference 12.6 and 13.7) and the copy test of
//! the strings and bounds of contract 28's kit share; the stale word is also read from
//! `ux.md` 3. Further properties: every menu key is a key of the editor table, so it stays
//! protected and acts as there without a menu; no language key is a key of the editor, the
//! find bar or the shell (`ux.md` 7.1).

use crate::support::{SpecTable, code_spans, spec_table};
use gpui::Keystroke;
use hbs_ui::{
    UiLanguage, UiPhrase,
    editor::{
        COMPLETION_KEYMAP, DECORATION_PENDING_EDITS_MAX, DECORATION_SPANS_MAX, EDITOR_KEYMAP,
        FIND_BAR_KEYMAP, LANGUAGE_KEYMAP, MARK_MESSAGE_LINES_MAX, MARK_STALE_LABEL, MENU_ITEMS_MAX,
        MENU_LEFT_OUT, mark_more_lines_text,
    },
    fixtures::completion::{
        SiteEvidence, expected_completion_keymap, expected_contract28_strings,
        expected_language_keymap,
    },
};
use std::collections::BTreeSet;

const REFERENCE: &str = include_str!("../../../../docs/spec/zed-reference.md");
const UX: &str = include_str!("../../../../docs/spec/ux.md");

// ---- G-3: the copy tests ----

#[test]
fn the_completion_keymap_equals_its_hand_written_copy() {
    let copy: Vec<_> = expected_completion_keymap()
        .into_iter()
        .map(|row| (row.key, row.action))
        .collect();
    assert_eq!(COMPLETION_KEYMAP.to_vec(), copy);
}

#[test]
fn the_language_keymap_equals_its_hand_written_copy() {
    let copy: Vec<_> = expected_language_keymap()
        .into_iter()
        .map(|row| (row.key, row.action))
        .collect();
    assert_eq!(LANGUAGE_KEYMAP.to_vec(), copy);
}

#[test]
fn the_strings_and_bounds_equal_their_hand_written_copy() {
    let expected = expected_contract28_strings();
    let pair = |phrase: UiPhrase| [phrase.english, phrase.korean];
    assert_eq!(pair(MENU_LEFT_OUT), expected.menu_left_out);
    assert_eq!(pair(MARK_STALE_LABEL), expected.mark_stale_label);
    for (more, [english, korean]) in expected.more_lines {
        assert_eq!(mark_more_lines_text(UiLanguage::English, more), english);
        assert_eq!(mark_more_lines_text(UiLanguage::Korean, more), korean);
    }
    assert_eq!(DECORATION_SPANS_MAX, expected.decoration_spans_max);
    assert_eq!(
        DECORATION_PENDING_EDITS_MAX,
        expected.decoration_pending_edits_max
    );
    assert_eq!(MARK_MESSAGE_LINES_MAX, expected.mark_message_lines_max);
    assert_eq!(MENU_ITEMS_MAX, expected.menu_items_max);
}

// ---- G-3: the evidence tests ----

/// One row of a reference table of sections 12 to 17: the 동작 cell's first code span (or
/// the whole cell), the keys of the 키 cell, the 문맥 cell's code span (or the whole cell),
/// the 출처 cell.
struct ReferenceRow {
    action: String,
    keys: Vec<String>,
    key_cell: String,
    context: String,
    source: String,
}

fn reference_rows(table: &str) -> Vec<ReferenceRow> {
    let heading = format!("### {table} Windows 기본 키");
    let SpecTable { header, rows } = spec_table(REFERENCE, &heading).unwrap();
    assert_eq!(
        header,
        ["묶음(절)", "동작", "키", "문맥", "출처"],
        "{table}"
    );
    let first_span_or_cell = |cell: &String| {
        code_spans(cell)
            .first()
            .map_or_else(|| cell.clone(), |span| (*span).to_owned())
    };
    rows.iter()
        .map(|row| ReferenceRow {
            action: first_span_or_cell(&row[1]),
            keys: code_spans(&row[2]).into_iter().map(str::to_owned).collect(),
            key_cell: row[2].clone(),
            context: first_span_or_cell(&row[3]),
            source: row[4].clone(),
        })
        .collect()
}

fn assert_evidence(key: &str, evidence: SiteEvidence) {
    match evidence {
        SiteEvidence::Zed {
            table,
            action,
            context,
            mark,
        } => assert!(
            reference_rows(table).iter().any(|row| row.action == action
                && row.context == context
                && row.keys.iter().any(|k| k == key)
                && row.source.contains(mark)),
            "`{key}`: no row of reference {table} binds it to {action:?} in {context:?} \
             with the mark {mark}"
        ),
        SiteEvidence::Ours { table, gap } => {
            let rows = reference_rows(table);
            let gaps: Vec<_> = rows.iter().filter(|row| row.action == gap).collect();
            assert!(!gaps.is_empty(), "`{key}`: no row {gap:?} in {table}");
            assert!(
                gaps.iter().all(|row| row.key_cell == "확인하지 못함"),
                "`{key}`: the reference gives a key for {gap:?}, so it is not ours"
            );
        }
    }
}

#[test]
fn every_menu_key_row_is_a_row_of_reference_12_6_or_ours_where_it_gives_no_key() {
    for row in expected_completion_keymap() {
        assert_evidence(row.key, row.evidence);
    }
    let ours: Vec<&str> = expected_completion_keymap()
        .iter()
        .filter(|row| matches!(row.evidence, SiteEvidence::Ours { .. }))
        .map(|row| row.key)
        .collect();
    // Decision 6 of S2-CG: closing the menu is ours.
    assert_eq!(ours, ["escape"]);
}

#[test]
fn every_language_key_row_is_a_row_of_reference_12_6_or_13_7_or_ours_where_they_give_none() {
    for row in expected_language_keymap() {
        assert_evidence(row.key, row.evidence);
    }
    let ours: Vec<&str> = expected_language_keymap()
        .iter()
        .filter(|row| matches!(row.evidence, SiteEvidence::Ours { .. }))
        .map(|row| row.key)
        .collect();
    // Decision 6 of S2-CG: the next and previous diagnostic keys are ours.
    assert_eq!(ours, ["f8", "shift-f8"]);
}

#[test]
fn the_stale_word_is_the_word_of_the_freshness_axis_of_ux_3() {
    let table = spec_table(UX, "## 3. 상태 낱말").unwrap();
    assert_eq!(table.header, ["축", "라벨", "English", "근거"]);
    let freshness = table
        .rows
        .iter()
        .find(|row| row[0] == "신선도")
        .expect("ux.md 3 has the axis 신선도");
    // The Korean word and its English pair stand at the same place of the two columns.
    let korean: Vec<&str> = freshness[1].split(" / ").collect();
    let english: Vec<&str> = freshness[2].split(" / ").collect();
    let at = korean
        .iter()
        .position(|word| *word == MARK_STALE_LABEL.korean)
        .unwrap_or_else(|| panic!("{korean:?}"));
    assert_eq!(
        english.get(at),
        Some(&MARK_STALE_LABEL.english),
        "{english:?}"
    );
}

// ---- the keys against the other tables ----

/// `Ctrl-Shift-P / F1` gives `ctrl-shift-p` and `f1`: letter case and `+` are not told apart.
fn ux_keys(cell: &str) -> Vec<String> {
    cell.split(" / ")
        .map(|key| key.trim().to_lowercase().replace('+', "-"))
        .collect()
}

#[test]
fn every_key_parses_and_no_key_has_two_rows() {
    let mut menu = BTreeSet::new();
    for (key, _) in COMPLETION_KEYMAP {
        Keystroke::parse(key).unwrap();
        assert!(menu.insert(key), "`{key}` has two menu rows");
    }
    let mut language = BTreeSet::new();
    for (key, _) in LANGUAGE_KEYMAP {
        Keystroke::parse(key).unwrap();
        assert!(language.insert(key), "`{key}` has two language rows");
    }
}

#[test]
fn every_menu_key_is_a_key_of_the_editor_table() {
    for (key, _) in COMPLETION_KEYMAP {
        assert!(
            EDITOR_KEYMAP.iter().any(|(editor, _)| *editor == key),
            "`{key}` is not a key of EDITOR_KEYMAP"
        );
    }
}

#[test]
fn no_language_key_is_a_key_of_the_editor_the_find_bar_or_the_shell() {
    let shell = spec_table(UX, "### 7.1 키 [요구]").unwrap();
    assert_eq!(shell.header, ["키", "동작", "근거"]);
    for (key, _) in LANGUAGE_KEYMAP {
        assert!(
            !EDITOR_KEYMAP.iter().any(|(editor, _)| *editor == key),
            "`{key}` is in EDITOR_KEYMAP"
        );
        assert!(
            !FIND_BAR_KEYMAP.iter().any(|(bar, _, _)| *bar == key),
            "`{key}` is in FIND_BAR_KEYMAP"
        );
        for row in &shell.rows {
            assert!(
                !ux_keys(&row[0]).iter().any(|k| k == key),
                "`{key}` is a key of ux.md 7.1: {}",
                row[0]
            );
        }
    }
}
