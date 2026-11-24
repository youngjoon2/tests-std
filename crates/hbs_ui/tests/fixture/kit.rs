//! The fixtures `picker` and `rows`, and the G-3 tests of `PICKER_KEYMAP` and of the fixed
//! strings of the kit parts (row 1b of the contract package).
//!
//! The property tests check each fixture with small rules written here, never with the
//! code under test, so a fixture that contradicts S1-CG plan 3.2 to 3.5 fails on its own.

use crate::support::{code_spans, spec_table};
use hbs_ui::{
    UiPhrase,
    combobox::{COMBOBOX_NO_CANDIDATES, COMBOBOX_SEARCHING},
    fixtures::{
        Evidence,
        picker::{MatchCase, expected_picker_keymap, match_cases, order_cases},
        rows::{
            InvalidModalSpec, RowSource, expected_kit_strings, modal_specs_invalid, tab_items,
            table_columns_invalid, table_columns_valid, tree_rows_valid, tree_sources_invalid,
        },
    },
    menu::MENU_EMPTY,
    modal::{MODAL_CHOICES_MAX, ModalError},
    picker::{MatchRank, PICKER_KEYMAP, PICKER_SEARCHING},
    table::{ColumnWidth, TableColumn, TableError},
    tabs::{
        TAB_CLOSE_TOOLTIP, TAB_DIRTY_TOOLTIP, TAB_EMPTY, TAB_NEXT_TOOLTIP, TAB_PREVIOUS_TOOLTIP,
    },
    tree::{TreeError, TreeRow, TreeSource},
};
use std::collections::HashSet;

const REFERENCE: &str = include_str!("../../../../docs/spec/zed-reference.md");
const UX: &str = include_str!("../../../../docs/spec/ux.md");

/// The text of `document` from the heading line `heading` to the next heading of the same
/// or a higher level.
fn section<'a>(document: &'a str, heading: &str) -> &'a str {
    let start = document
        .find(heading)
        .unwrap_or_else(|| panic!("no heading {heading:?}"));
    let level = heading.chars().take_while(|c| *c == '#').count();
    let body = &document[start + heading.len()..];
    let end = body
        .match_indices("\n#")
        .find(|(at, _)| {
            let marks = body[at + 1..].chars().take_while(|c| *c == '#').count();
            marks <= level
        })
        .map_or(body.len(), |(at, _)| at);
    &body[..end]
}

fn fold(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

// --- G-3: the picker keymap ------------------------------------------------------------

#[test]
fn the_picker_keymap_equals_its_hand_written_copy() {
    let copy: Vec<_> = expected_picker_keymap()
        .into_iter()
        .map(|(key, action, _)| (key, action))
        .collect();
    assert_eq!(PICKER_KEYMAP.to_vec(), copy);
}

#[test]
fn every_picker_key_with_zed_evidence_is_that_row_of_reference_10_7() {
    let table = spec_table(REFERENCE, "### 10.7 Windows 기본 키").unwrap();
    let column = |name: &str| table.header.iter().position(|cell| cell == name).unwrap();
    let (action_at, key_at, context_at) = (column("동작"), column("키"), column("문맥"));
    let mut zed_rows = 0;
    for (key, _, evidence) in expected_picker_keymap() {
        let Evidence::Zed { action, context } = evidence else {
            continue;
        };
        zed_rows += 1;
        let found = table.rows.iter().any(|row| {
            code_spans(&row[action_at]).first() == Some(&action)
                && code_spans(&row[key_at]).contains(&key)
                && match context {
                    Some(context) => code_spans(&row[context_at]) == [context],
                    None => row[context_at] == "없음",
                }
        });
        assert!(
            found,
            "{key}: no row of 10.7 binds it to {action} in {context:?}"
        );
    }
    assert_eq!(zed_rows, 4, "down, up, enter and escape follow Zed");
}

#[test]
fn every_picker_key_of_ours_is_written_in_ux_2_1_2() {
    let palette = section(UX, "#### 2.1.2 명령 팔레트 (1단계)").to_lowercase();
    for (key, _, evidence) in expected_picker_keymap() {
        if evidence == Evidence::Ours {
            assert!(
                palette.contains(&format!("`{key}`")),
                "{key} is ours but ux.md 2.1.2 does not name it"
            );
        }
    }
}

#[test]
fn the_picker_keys_are_distinct() {
    let keys: HashSet<_> = expected_picker_keymap()
        .into_iter()
        .map(|(key, _, _)| key)
        .collect();
    assert_eq!(keys.len(), expected_picker_keymap().len());
}

// --- G-3: the fixed strings ------------------------------------------------------------

#[test]
fn the_fixed_strings_equal_their_hand_written_copies() {
    let copy = expected_kit_strings();
    let pair = |phrase: UiPhrase| [phrase.english, phrase.korean];
    assert_eq!(pair(TAB_DIRTY_TOOLTIP), copy.tab_dirty_tooltip);
    assert_eq!(pair(TAB_CLOSE_TOOLTIP), copy.tab_close_tooltip);
    assert_eq!(pair(TAB_PREVIOUS_TOOLTIP), copy.tab_previous_tooltip);
    assert_eq!(pair(TAB_NEXT_TOOLTIP), copy.tab_next_tooltip);
    assert_eq!(pair(TAB_EMPTY), copy.tab_empty);
    assert_eq!(pair(PICKER_SEARCHING), copy.picker_searching);
    assert_eq!(pair(COMBOBOX_SEARCHING), copy.combobox_searching);
    assert_eq!(pair(COMBOBOX_NO_CANDIDATES), copy.combobox_no_candidates);
    assert_eq!(pair(MENU_EMPTY), copy.menu_empty);
}

#[test]
fn the_fixed_strings_are_the_words_of_ux_md() {
    let copy = expected_kit_strings();
    let words = spec_table(UX, "## 3. 상태 낱말").unwrap();
    let document = words
        .rows
        .iter()
        .find(|row| row[0] == "문서")
        .expect("the axis 문서 of ux.md 3");
    // The label cell lists the words of the axis as the other rows do, `a / b`; the English
    // cell lists their pairs at the same places.
    let labels: Vec<&str> = document[1].split(" / ").collect();
    let english: Vec<&str> = document[2].split(" / ").collect();
    let [dirty_english, dirty_korean] = copy.tab_dirty_tooltip;
    let at = labels.iter().position(|word| *word == dirty_korean);
    assert!(
        at.is_some(),
        "{dirty_korean:?} is not a word of the axis 문서 of ux.md 3: {labels:?}"
    );
    assert_eq!(at.and_then(|at| english.get(at)), Some(&dirty_english));
    let tabs = section(UX, "#### 2.1.1 문서 탭과 가운데 영역 (1단계)");
    assert!(tabs.contains(&format!("`{dirty_korean}` 줄이 더 붙는다")));
    assert!(tabs.contains(&format!("툴팁은 `{}`다", copy.tab_close_tooltip[1])));
    let palette = section(UX, "#### 2.1.2 명령 팔레트 (1단계)");
    assert!(palette.contains(&format!("`{}`", copy.picker_searching[1])));
}

// --- the matcher cases -----------------------------------------------------------------

#[test]
fn every_expected_match_marks_the_query_in_order_on_character_boundaries() {
    for MatchCase {
        query,
        label,
        expected,
    } in match_cases()
    {
        let at = format!("{query:?} in {label:?}");
        assert!(!label.contains(['\r', '\n']), "{at}");
        let Some((rank, ranges)) = expected else {
            continue;
        };
        if query.is_empty() {
            assert_eq!((rank, ranges.len()), (MatchRank::Prefix, 0), "{at}");
            continue;
        }
        let mut end = None;
        for range in &ranges {
            assert!(range.start < range.end, "{at}: {range:?}");
            assert!(range.end <= label.len(), "{at}: {range:?}");
            assert!(
                label.is_char_boundary(range.start) && label.is_char_boundary(range.end),
                "{at}: {range:?}"
            );
            assert!(
                end.is_none_or(|end| range.start > end),
                "{at}: ranges overlap or touch"
            );
            end = Some(range.end);
        }
        let marked: String = ranges
            .iter()
            .flat_map(|range| label[range.clone()].chars())
            .map(fold)
            .collect();
        let wanted: String = query.chars().map(fold).collect();
        assert_eq!(marked, wanted, "{at}");
        let start = ranges[0].start;
        let before = label[..start].chars().next_back();
        match rank {
            MatchRank::Prefix => assert_eq!((ranges.len(), start), (1, 0), "{at}"),
            MatchRank::WordStart => {
                assert_eq!(ranges.len(), 1, "{at}");
                assert!(matches!(before, Some(' ' | ':')), "{at}");
            }
            MatchRank::Substring => {
                assert_eq!(ranges.len(), 1, "{at}");
                assert!(!matches!(before, None | Some(' ' | ':')), "{at}");
            }
            // One joined range would be a contiguous occurrence, which ranks higher.
            MatchRank::Scattered => assert!(ranges.len() > 1, "{at}"),
        }
    }
}

#[test]
fn the_matcher_cases_cover_every_rank_hangul_letter_case_and_no_match() {
    let cases = match_cases();
    for rank in [
        MatchRank::Prefix,
        MatchRank::WordStart,
        MatchRank::Substring,
        MatchRank::Scattered,
    ] {
        assert!(
            cases
                .iter()
                .any(|case| matches!(&case.expected, Some((r, _)) if *r == rank)),
            "{rank:?}"
        );
    }
    assert!(cases.iter().any(|case| case.expected.is_none()));
    let hangul = |text: &str| text.chars().any(|c| ('가'..='힣').contains(&c));
    assert!(cases.iter().any(|case| hangul(case.query)));
    assert!(
        cases
            .iter()
            .any(|case| case.query.chars().any(char::is_uppercase))
    );
    assert!(cases.iter().any(|case| case.query.contains(' ')));
}

#[test]
fn every_order_case_names_each_of_its_labels_at_most_once() {
    let cases = order_cases();
    for case in &cases {
        let labels: HashSet<_> = case.labels.iter().collect();
        assert_eq!(labels.len(), case.labels.len(), "{:?}", case.query);
        let mut seen = HashSet::new();
        for label in &case.order {
            assert!(case.labels.contains(label), "{:?}: {label}", case.query);
            assert!(seen.insert(label), "{:?}: {label} twice", case.query);
        }
        if case.query.is_empty() {
            assert_eq!(case.order, case.labels);
        }
    }
    assert!(cases.iter().any(|case| case.query.is_empty()));
    assert!(cases.iter().any(|case| case.order.is_empty()));
}

// --- tree rows -------------------------------------------------------------------------

/// The rules of `hbs_ui.md` 46.18 by their definitions, over the answers of a source: every
/// fault of every row as (row, fault). It reads every row and scans (the tree may not), and
/// takes the parent as the nearest earlier row one level less deep.
fn tree_faults(source: &RowSource) -> Vec<(usize, TreeError)> {
    let rows: Vec<Option<TreeRow>> = (0..source.len()).map(|index| source.row(index)).collect();
    let mut faults = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let Some(row) = row else {
            faults.push((index, TreeError::MissingRow { index }));
            continue;
        };
        let before = index.checked_sub(1).map(|before| rows[before].as_ref());
        if let Some(None) = before {
            faults.push((index, TreeError::MissingRow { index: index - 1 }));
            continue;
        }
        let deepest = before
            .flatten()
            .map_or(0, |before| u32::from(before.depth) + 1);
        if u32::from(row.depth) > deepest {
            faults.push((index, TreeError::DepthJump { index }));
        }
        let nearest = (0..index).rev().find(|&earlier| {
            rows[earlier]
                .as_ref()
                .is_some_and(|earlier| u32::from(earlier.depth) + 1 == u32::from(row.depth))
        });
        let parent = if row.depth == 0 { None } else { nearest };
        if source.parent(index) != parent {
            faults.push((index, TreeError::WrongParent { index }));
        }
        if source.position(&row.id) != Some(index) {
            faults.push((index, TreeError::DuplicateId { index }));
        }
        if row.label.trim().is_empty() {
            faults.push((index, TreeError::EmptyLabel { index }));
        }
    }
    faults
}

#[test]
fn the_valid_tree_rows_break_no_rule_and_show_every_kind_of_row() {
    let rows = tree_rows_valid();
    assert_eq!(
        tree_faults(&RowSource::new(rows.clone())),
        Vec::<(usize, TreeError)>::new()
    );
    assert!(rows.iter().any(|row| row.expanded == Some(true)));
    assert!(rows.iter().any(|row| row.expanded == Some(false)));
    assert!(rows.iter().any(|row| row.expanded.is_none()));
    assert!(rows.iter().any(|row| row.detail.is_some()));
    assert!(
        rows.windows(2)
            .any(|pair| pair[0].depth >= pair[1].depth + 2),
        "a step back of two levels"
    );
}

#[test]
fn each_invalid_tree_source_breaks_exactly_the_rule_its_error_names_at_its_row() {
    let cases = tree_sources_invalid();
    for case in &cases {
        assert_eq!(
            tree_faults(&case.source),
            [(case.row, case.error)],
            "{}",
            case.name
        );
    }
    // Every fault of the tree has a case.
    for fault in [
        "DepthJump",
        "DuplicateId",
        "EmptyLabel",
        "MissingRow",
        "WrongParent",
    ] {
        assert!(
            cases
                .iter()
                .any(|case| format!("{:?}", case.error).starts_with(fault)),
            "{fault}"
        );
    }
}

#[test]
fn the_row_source_answers_from_its_rows_and_counts_what_it_is_asked() {
    let source = RowSource::new(tree_rows_valid());
    assert_eq!(source.len(), tree_rows_valid().len());
    assert_eq!(source.rows(), tree_rows_valid());
    assert_eq!(source.row(4), Some(tree_rows_valid()[4].clone()));
    assert_eq!(source.row(8), None);
    assert_eq!(source.position("bench/power/voltage"), Some(4));
    assert_eq!(source.position("nothing"), None);
    assert_eq!(source.parent(4), Some(3));
    assert_eq!(source.parent(6), None);
    assert_eq!(source.asked_rows(), [4, 8]);
    assert_eq!(
        (
            source.rows_asked(),
            source.positions_asked(),
            source.parents_asked()
        ),
        (2, 2, 2)
    );
    source.forget_asked();
    assert_eq!(
        (
            source.rows_asked(),
            source.positions_asked(),
            source.parents_asked()
        ),
        (0, 0, 0)
    );
    assert!(source.asked_rows().is_empty());
    let source = RowSource::new(tree_rows_valid())
        .with_len(10)
        .with_parent(4, Some(0));
    assert_eq!(source.len(), 10);
    assert_eq!(source.row(9), None);
    assert_eq!(source.parent(4), Some(0));
}

// --- table columns ---------------------------------------------------------------------

/// The rules of `TableColumns::new` (S1-CG plan 3.3), every fault of every column.
fn column_faults(columns: &[TableColumn]) -> Vec<TableError> {
    if columns.is_empty() {
        return vec![TableError::NoColumns];
    }
    let mut faults = Vec::new();
    for (index, column) in columns.iter().enumerate() {
        if column.title.trim().is_empty() {
            faults.push(TableError::EmptyTitle { index });
        }
        if columns[..index].iter().any(|before| before.id == column.id) {
            faults.push(TableError::DuplicateColumn { index });
        }
        if let ColumnWidth::Rem(rem) = column.width
            && !(rem.is_finite() && rem > 0.)
        {
            faults.push(TableError::Width { index });
        }
    }
    faults
}

#[test]
fn the_valid_columns_break_no_rule_and_mix_both_widths() {
    let columns = table_columns_valid();
    assert_eq!(column_faults(&columns), Vec::<TableError>::new());
    assert!(columns.iter().any(|c| c.width == ColumnWidth::Flex));
    assert!(
        columns
            .iter()
            .any(|c| matches!(c.width, ColumnWidth::Rem(_)))
    );
}

#[test]
fn each_invalid_column_set_breaks_exactly_the_rule_its_error_names() {
    for case in table_columns_invalid() {
        assert_eq!(column_faults(&case.columns), [case.error], "{}", case.name);
    }
}

// --- modal contents --------------------------------------------------------------------

/// The rules of `ModalSpec::new` (S1-CG plan 3.4). Without answers no index can be valid,
/// so only `NoChoices` is counted then.
fn modal_faults(spec: &InvalidModalSpec) -> Vec<ModalError> {
    if spec.choices.is_empty() {
        return vec![ModalError::NoChoices];
    }
    let mut faults = Vec::new();
    if spec.choices.len() > MODAL_CHOICES_MAX {
        faults.push(ModalError::TooManyChoices);
    }
    let blank = |text: &str| text.trim().is_empty();
    if blank(&spec.title)
        || blank(&spec.message)
        || spec.detail.as_deref().is_some_and(blank)
        || spec.choices.iter().any(|choice| blank(choice))
    {
        faults.push(ModalError::EmptyText);
    }
    if spec.initial >= spec.choices.len() || spec.cancel >= spec.choices.len() {
        faults.push(ModalError::IndexOutOfRange);
    }
    faults
}

#[test]
fn each_invalid_modal_content_breaks_exactly_the_rule_its_error_names() {
    let cases = modal_specs_invalid();
    for case in &cases {
        assert_eq!(modal_faults(case), [case.error], "{}", case.name);
    }
    for error in [
        ModalError::NoChoices,
        ModalError::TooManyChoices,
        ModalError::EmptyText,
        ModalError::IndexOutOfRange,
    ] {
        assert!(cases.iter().any(|case| case.error == error), "{error:?}");
    }
}

// --- tab items -------------------------------------------------------------------------

#[test]
fn the_tab_items_spread_dirty_and_closable_tabs_over_several_pages() {
    let items = tab_items();
    assert!(items.iter().all(|item| !item.label.trim().is_empty()));
    assert!(items.iter().any(|item| item.dirty && item.closable));
    assert!(items.iter().any(|item| !item.closable));
    assert!(items.iter().any(|item| item.tooltip.is_some()));
    let dirty: Vec<usize> = (0..items.len()).filter(|&i| items[i].dirty).collect();
    // The second page of a strip that shows four or five tabs has dirty tabs on both sides.
    for page in [4..8, 5..10] {
        assert!(dirty.iter().any(|&i| i < page.start), "{page:?}");
        assert!(dirty.iter().any(|&i| i >= page.end), "{page:?}");
        assert!(page.end < items.len(), "{page:?}");
    }
}
