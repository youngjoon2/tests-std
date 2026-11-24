//! The fixtures `text`, `cases` and `keys`, and the G-3 tests of `EDITOR_KEYMAP` and
//! `FIND_BAR_KEYMAP` (row 1a of the contract package).

use crate::support::{code_spans, spec_table};
use gpui::Keystroke;
use hbs_ui::{
    InputError, UiLanguage,
    editor::{
        EDITOR_KEYMAP, EditKind, EditRequest, EditorError, EditorSource, FIND_BAR_KEYMAP,
        FIND_CASE_TOOLTIP, FIND_CLOSE_TOOLTIP, FIND_NEXT_TOOLTIP, FIND_NO_MATCH,
        FIND_PREVIOUS_TOOLTIP, FIND_QUERY_PLACEHOLDER, FIND_REPLACEMENT_PLACEHOLDER,
        FIND_SEARCHING, FIND_UNAVAILABLE_NO_MATCH, FIND_UNAVAILABLE_NO_QUERY,
        FIND_UNAVAILABLE_SEARCHING, HistoryStep, REPLACE_ALL_BUTTON, REPLACE_BUTTON, Selection,
        SourceLine, TextEdit, find_count_text,
    },
    fixtures::{
        Evidence,
        cases::{Step, editor_cases, utf16_reject_cases},
        keys::{expected_editor_keymap, expected_editor_strings, expected_find_bar_keymap},
        text::{HostCall, PlainText, RecordingHost, changed_range, split_lines, valid_offset},
    },
};
use std::collections::BTreeSet;

/// `(content, ending)` pairs of a text, as `PlainText::new` takes them.
type Pairs = &'static [(&'static str, &'static str)];
/// `(start, end, text)` replacements of a request.
type Edits = &'static [(usize, usize, &'static str)];

const REFERENCE: &str = include_str!("../../../../docs/spec/zed-reference.md");
const UX: &str = include_str!("../../../../docs/spec/ux.md");

// ---- G-3: the copy tests ----

#[test]
fn the_editor_keymap_equals_its_hand_written_copy() {
    let product: Vec<_> = EDITOR_KEYMAP.to_vec();
    let copy: Vec<_> = expected_editor_keymap()
        .into_iter()
        .map(|row| (row.key, row.action))
        .collect();
    assert_eq!(product, copy);
}

#[test]
fn the_find_bar_keymap_equals_its_hand_written_copy() {
    let product: Vec<_> = FIND_BAR_KEYMAP.to_vec();
    let copy: Vec<_> = expected_find_bar_keymap()
        .into_iter()
        .map(|row| (row.key, row.field, row.action))
        .collect();
    assert_eq!(product, copy);
}

#[test]
fn the_editor_strings_equal_their_hand_written_copy() {
    let expected = expected_editor_strings();
    let product = [
        FIND_QUERY_PLACEHOLDER,
        FIND_REPLACEMENT_PLACEHOLDER,
        FIND_SEARCHING,
        FIND_NO_MATCH,
        FIND_PREVIOUS_TOOLTIP,
        FIND_NEXT_TOOLTIP,
        FIND_CASE_TOOLTIP,
        FIND_CLOSE_TOOLTIP,
        REPLACE_BUTTON,
        REPLACE_ALL_BUTTON,
        FIND_UNAVAILABLE_NO_QUERY,
        FIND_UNAVAILABLE_SEARCHING,
        FIND_UNAVAILABLE_NO_MATCH,
    ]
    .map(|phrase| [phrase.english, phrase.korean]);
    let copy = [
        expected.query_placeholder,
        expected.replacement_placeholder,
        expected.searching,
        expected.no_match,
        expected.previous_tooltip,
        expected.next_tooltip,
        expected.case_tooltip,
        expected.close_tooltip,
        expected.replace_button,
        expected.replace_all_button,
        expected.unavailable_no_query,
        expected.unavailable_searching,
        expected.unavailable_no_match,
    ];
    assert_eq!(product, copy);
    for (active, total, complete, [english, korean]) in expected.counts {
        assert_eq!(
            find_count_text(UiLanguage::English, active, total, complete),
            english
        );
        assert_eq!(
            find_count_text(UiLanguage::Korean, active, total, complete),
            korean
        );
    }
}

// ---- G-3: the evidence test ----

/// The rows of reference 8.12: action (first code span), keys, context.
fn reference_rows() -> Vec<(String, Vec<String>, String)> {
    let table = spec_table(REFERENCE, "### 8.12 Windows 기본 키").unwrap();
    assert_eq!(table.header, ["묶음(절)", "동작", "키", "문맥", "줄"]);
    table
        .rows
        .iter()
        .map(|row| {
            let action = code_spans(&row[1])
                .first()
                .copied()
                .unwrap_or("")
                .to_owned();
            let keys = code_spans(&row[2]).into_iter().map(str::to_owned).collect();
            let context = code_spans(&row[3])
                .first()
                .copied()
                .unwrap_or(row[3].as_str())
                .to_owned();
            (action, keys, context)
        })
        .collect()
}

fn assert_evidence(rows: &[(String, Vec<String>, String)], key: &str, evidence: Evidence) {
    if let Evidence::Zed { action, context } = evidence {
        // `None` is the cell `없음`; no editor row has it, but the shared type allows it.
        let context = context.unwrap_or("없음");
        assert!(
            rows.iter()
                .any(|(a, keys, c)| a == action && c == context && keys.iter().any(|k| k == key)),
            "`{key}`: no row of reference 8.12 binds it to `{action}` in `{context}`"
        );
    }
}

#[test]
fn every_key_row_that_names_a_zed_binding_is_a_row_of_reference_8_12() {
    let rows = reference_rows();
    assert!(rows.len() > 50, "reference 8.12 has {} rows", rows.len());
    for row in expected_editor_keymap() {
        assert_evidence(&rows, row.key, row.evidence);
    }
    for row in expected_find_bar_keymap() {
        assert_evidence(&rows, row.key, row.evidence);
    }
    let ours: Vec<&str> = expected_editor_keymap()
        .iter()
        .filter(|row| row.evidence == Evidence::Ours)
        .map(|row| row.key)
        .chain(
            expected_find_bar_keymap()
                .iter()
                .filter(|row| row.evidence == Evidence::Ours)
                .map(|row| row.key),
        )
        .collect();
    // `ux.md` 4.1, "우리가 정한 키": exactly two rows are ours.
    assert_eq!(ours, ["escape", "shift-tab"]);
}

/// `Ctrl-Shift-P / F1` gives `ctrl-shift-p` and `f1`: letter case and `+` are not told apart.
fn ux_keys(cell: &str) -> Vec<String> {
    cell.split(" / ")
        .map(|key| key.trim().to_lowercase().replace('+', "-"))
        .collect()
}

#[test]
fn no_editor_key_is_a_key_of_ux_7_1_except_the_tab_row_that_names_the_editor() {
    let table = spec_table(UX, "### 7.1 키 [요구]").unwrap();
    assert_eq!(table.header, ["키", "동작", "근거"]);
    let keys = EDITOR_KEYMAP
        .iter()
        .map(|(key, _)| *key)
        .chain(FIND_BAR_KEYMAP.iter().map(|(key, _, _)| *key));
    let mut shared = BTreeSet::new();
    for key in keys {
        for row in &table.rows {
            if ux_keys(&row[0]).iter().any(|k| k == key) {
                assert_eq!(ux_keys(&row[0]), ["tab", "shift-tab"], "`{key}`");
                assert!(row[1].contains("문서 편집기"), "the tab row: {}", row[1]);
                shared.insert(key);
            }
        }
    }
    assert_eq!(shared, BTreeSet::from(["shift-tab", "tab"]));
}

#[test]
fn every_key_parses_and_no_key_has_two_rows() {
    let mut editor = BTreeSet::new();
    for (key, _) in EDITOR_KEYMAP {
        Keystroke::parse(key).unwrap();
        assert!(editor.insert(key), "`{key}` has two rows");
    }
    for (index, (key, field, _)) in FIND_BAR_KEYMAP.iter().enumerate() {
        Keystroke::parse(key).unwrap();
        assert!(
            !FIND_BAR_KEYMAP[..index]
                .iter()
                .any(|row| row.0 == *key && row.1 == *field),
            "`{key}` has two rows"
        );
    }
    for (key, field, _) in FIND_BAR_KEYMAP {
        if field.is_none() {
            assert_eq!(
                FIND_BAR_KEYMAP.iter().filter(|row| row.0 == key).count(),
                1,
                "`{key}` acts in either field and also in one of them"
            );
        }
    }
}

// ---- text: PlainText, split_lines, changed_range ----

fn line(start: usize, text: &'static str, ending: &'static str) -> SourceLine<'static> {
    SourceLine {
        start,
        text,
        ending,
    }
}

#[test]
fn plain_text_follows_the_line_rules_of_hbs_text() {
    let empty = PlainText::new(false, &[]);
    assert_eq!((empty.bytes(), empty.len(), empty.line_count()), ("", 0, 0));
    assert!(empty.is_empty());
    assert_eq!(empty.line(0), None);
    assert_eq!((empty.line_at(0), empty.line_at(1)), (Some(0), None));

    let lf = PlainText::new(false, &[("ab", "\n")]);
    assert_eq!(lf.bytes(), "ab\n");
    assert_eq!(lf.line(0), Some(line(0, "ab", "\n")));
    assert_eq!(lf.line(1), None);
    let at: Vec<_> = (0..=4).map(|offset| lf.line_at(offset)).collect();
    assert_eq!(at, [Some(0), Some(0), Some(0), Some(1), None]);

    let crlf = PlainText::new(false, &[("ab", "\r\n"), ("c", "")]);
    assert_eq!(crlf.bytes(), "ab\r\nc");
    assert_eq!(crlf.line(1), Some(line(4, "c", "")));
    let at: Vec<_> = (0..=6).map(|offset| crlf.line_at(offset)).collect();
    assert_eq!(
        at,
        [Some(0), Some(0), Some(0), Some(0), Some(1), Some(1), None]
    );

    let bom = PlainText::new(true, &[("a", "")]);
    assert_eq!((bom.bytes(), bom.len()), ("\u{feff}a", 4));
    assert_eq!(bom.line(0), Some(line(3, "a", "")));
    let at: Vec<_> = (0..=5).map(|offset| bom.line_at(offset)).collect();
    assert_eq!(at, [Some(0), Some(0), Some(0), Some(0), Some(0), None]);

    let only_bom = PlainText::new(true, &[("", "")]);
    assert_eq!(only_bom.line_count(), 1);
    assert_eq!(only_bom.line(0), Some(line(3, "", "")));
    assert_eq!(only_bom.line_at(3), Some(0));
    assert!(!only_bom.is_empty());
}

#[test]
fn plain_text_refuses_pairs_that_break_the_line_rules() {
    let refused: [(bool, Pairs); 7] = [
        (false, &[("a", "\r")]),
        (false, &[("a", ""), ("b", "")]),
        (false, &[("a\nb", "")]),
        (false, &[("a\r", "\n")]),
        (false, &[("", "")]),
        (true, &[]),
        (false, &[("\u{feff}a", "")]),
    ];
    for (bom, lines) in refused {
        let made = std::panic::catch_unwind(|| PlainText::new(bom, lines));
        assert!(made.is_err(), "{bom} {lines:?}");
    }
}

#[test]
fn split_lines_splits_as_hbs_text_does_and_keeps_every_byte() {
    let table: [(&str, bool, Pairs); 11] = [
        ("", false, &[]),
        ("a", false, &[("a", "")]),
        ("a\n", false, &[("a", "\n")]),
        ("\n", false, &[("", "\n")]),
        ("a\r\nb", false, &[("a", "\r\n"), ("b", "")]),
        ("a\rb\n", false, &[("a\rb", "\n")]),
        ("a\r", false, &[("a\r", "")]),
        ("a\r\r\n", false, &[("a\r", "\r\n")]),
        ("\u{feff}a", true, &[("a", "")]),
        ("\u{feff}", true, &[("", "")]),
        ("x\u{feff}", false, &[("x\u{feff}", "")]),
    ];
    for (text, bom, lines) in table {
        let split = split_lines(text);
        assert_eq!(split, PlainText::new(bom, lines), "{text:?}");
        assert_eq!(split.bytes(), text);
    }
}

#[test]
fn changed_range_is_the_smallest_replacement_on_scalar_boundaries() {
    let table = [
        ("ab", "axb", 1..2),
        ("axb", "ab", 1..1),
        ("ab", "ab", 2..2),
        ("aa", "aaa", 2..3),
        ("한", "한한", 3..6),
        ("a😀b", "a😁b", 1..5),
        ("", "ab", 0..2),
    ];
    for (from, to, range) in table {
        assert_eq!(changed_range(from, to), range, "{from:?} -> {to:?}");
    }
}

#[test]
fn a_valid_offset_avoids_the_byte_order_mark_crlf_and_split_scalars() {
    let text = PlainText::new(true, &[("한", "\r\n"), ("b", "")]);
    let valid: Vec<usize> = (0..=text.len())
        .filter(|&o| valid_offset(&text, o))
        .collect();
    // BOM 0..3, 한 3..6, CRLF 6..8, b 8..9.
    assert_eq!(valid, [3, 6, 8, 9]);
}

// ---- text: RecordingHost ----

fn request(edits: &[(usize, usize, &'static str)], continues: bool, after: usize) -> EditRequest {
    EditRequest {
        edits: edits
            .iter()
            .map(|&(start, end, text)| TextEdit {
                range: start..end,
                text: text.into(),
            })
            .collect(),
        kind: EditKind::Typing,
        continues,
        selection_after: Selection::caret(after),
        line_move: None,
    }
}

#[test]
fn the_host_applies_and_records_requests() {
    let host = RecordingHost::new(PlainText::new(false, &[("ab", "\n"), ("cd", "")]));
    let edit = request(&[(1, 1, "x"), (3, 5, "y\r\nz")], false, 2);
    let next = host.apply_edit(&edit).unwrap();
    assert_eq!(next.bytes(), "axb\ny\r\nz");
    assert_eq!(*next, split_lines("axb\ny\r\nz"));
    assert_eq!(host.bytes(), "axb\ny\r\nz");
    assert_eq!(
        host.requests(),
        [HostCall::Edit {
            request: edit,
            applied: true
        }]
    );
}

#[test]
fn the_host_refuses_once_after_refuse_next() {
    let host = RecordingHost::new(PlainText::new(false, &[("ab", "")]));
    host.refuse_next();
    assert!(
        host.apply_edit(&request(&[(0, 0, "x")], false, 1))
            .is_none()
    );
    assert!(
        host.apply_edit(&request(&[(0, 0, "y")], false, 1))
            .is_some()
    );
    host.refuse_next();
    assert!(host.apply_history(HistoryStep::Undo).is_none());
    let applied: Vec<bool> = host
        .requests()
        .iter()
        .map(|call| match call {
            HostCall::Edit { applied, .. } | HostCall::History { applied, .. } => *applied,
        })
        .collect();
    assert_eq!(applied, [false, true, false]);
    assert_eq!(host.bytes(), "yab");
}

#[test]
fn the_host_refuses_requests_with_bad_ranges() {
    let cases: [(PlainText, Edits); 7] = [
        (
            PlainText::new(false, &[("abc", "")]),
            &[(2, 3, ""), (0, 1, "")],
        ),
        (
            PlainText::new(false, &[("abc", "")]),
            &[(0, 2, ""), (1, 3, "")],
        ),
        (PlainText::new(false, &[("abc", "")]), &[(2, 1, "")]),
        (PlainText::new(false, &[("abc", "")]), &[(3, 4, "")]),
        (PlainText::new(false, &[("한", "")]), &[(0, 1, "")]),
        (
            PlainText::new(false, &[("a", "\r\n"), ("b", "")]),
            &[(2, 2, "x")],
        ),
        (PlainText::new(true, &[("a", "")]), &[(0, 0, "x")]),
    ];
    for (text, edits) in cases {
        let before = text.bytes().to_owned();
        let host = RecordingHost::new(text);
        assert!(
            host.apply_edit(&request(edits, false, 0)).is_none(),
            "{edits:?}"
        );
        assert_eq!(host.bytes(), before);
    }
}

#[test]
fn the_host_steps_through_its_history_with_the_changed_range() {
    let host = RecordingHost::new(PlainText::new(false, &[("ab", "")]));
    host.apply_edit(&request(&[(1, 1, "x")], false, 2)).unwrap();
    host.apply_edit(&request(&[(2, 3, "")], false, 2)).unwrap();
    assert_eq!(host.bytes(), "ax");
    let (text, changed) = host.apply_history(HistoryStep::Undo).unwrap();
    assert_eq!((text.bytes(), changed), ("axb", 2..3));
    let (text, changed) = host.apply_history(HistoryStep::Undo).unwrap();
    assert_eq!((text.bytes(), changed), ("ab", 1..1));
    assert!(host.apply_history(HistoryStep::Undo).is_none());
    let (text, changed) = host.apply_history(HistoryStep::Redo).unwrap();
    assert_eq!((text.bytes(), changed), ("axb", 1..2));
}

#[test]
fn the_host_joins_a_continued_request_to_the_newest_edit_only() {
    let host = RecordingHost::new(PlainText::new(false, &[("ab", "")]));
    host.apply_edit(&request(&[(1, 1, "x")], false, 2)).unwrap();
    host.apply_edit(&request(&[(2, 2, "y")], true, 3)).unwrap();
    let (text, _) = host.apply_history(HistoryStep::Undo).unwrap();
    assert_eq!(text.bytes(), "ab");
    // After an undo there is nothing to join: the continued request is a step of its own.
    host.apply_edit(&request(&[(1, 1, "z")], true, 2)).unwrap();
    let (text, _) = host.apply_history(HistoryStep::Undo).unwrap();
    assert_eq!(text.bytes(), "ab");
    assert!(host.apply_history(HistoryStep::Undo).is_none());
    assert!(host.apply_history(HistoryStep::Redo).is_some());
}

#[test]
fn the_host_forgets_its_history_when_the_text_is_set() {
    let host = RecordingHost::new(PlainText::new(false, &[("ab", "")]));
    host.apply_edit(&request(&[(1, 1, "x")], false, 2)).unwrap();
    host.set_text(PlainText::new(false, &[("cd", "")]));
    assert_eq!(host.bytes(), "cd");
    assert!(host.apply_history(HistoryStep::Undo).is_none());
    host.apply_edit(&request(&[(2, 2, "e")], true, 3)).unwrap();
    let (text, _) = host.apply_history(HistoryStep::Undo).unwrap();
    assert_eq!(text.bytes(), "cd");
}

// ---- cases: the hand-written values agree with each other ----

fn edits_of(call: &HostCall) -> Option<&EditRequest> {
    match call {
        HostCall::Edit { request, .. } => Some(request),
        HostCall::History { .. } => None,
    }
}

fn assert_selection(text: &PlainText, selection: Selection, at: &str) {
    for offset in [selection.anchor, selection.head] {
        assert!(
            valid_offset(text, offset),
            "{at}: {offset} is not a caret place in {:?}",
            text.bytes()
        );
    }
}

#[test]
fn every_case_has_a_unique_name_valid_lines_and_valid_selections() {
    let cases = editor_cases();
    let mut names = BTreeSet::new();
    for case in &cases {
        assert!(names.insert(case.name), "two cases named {:?}", case.name);
        let text = PlainText::new(case.bom, &case.lines);
        assert_selection(&text, case.selection, case.name);
        let end = split_lines(case.bytes);
        assert_eq!(end.bom(), case.bom, "{}", case.name);
        assert_selection(&end, case.selection_after, case.name);
        assert!(
            case.requests
                .iter()
                .filter_map(edits_of)
                .all(|request| !request.edits.is_empty()),
            "{}: a request without edits",
            case.name
        );
    }
}

#[test]
fn every_case_group_of_the_plan_has_cases() {
    let cases = editor_cases();
    for group in [
        "motion:",
        "selection:",
        "typing:",
        "tab:",
        "line break:",
        "delete backward:",
        "delete forward:",
        "word delete backward:",
        "word delete forward:",
        "indent:",
        "outdent:",
        "comment:",
        "move up:",
        "move down:",
        "duplicate down:",
        "duplicate up:",
        "paste:",
        "copy:",
        "cut:",
        "undo:",
        "redo:",
        "IME:",
        "pointer:",
        "source:",
        "owner edit:",
        "find:",
    ] {
        assert!(
            cases.iter().any(|case| case.name.starts_with(group)),
            "no case of {group}"
        );
    }
}

/// A source change the widget takes (one that is refused leaves the widget's text as it was).
fn is_taken_source(step: &Step) -> bool {
    matches!(step, Step::SetSource { result: Ok(()), .. })
}

#[test]
fn the_requests_of_every_case_lead_from_its_text_to_its_bytes() {
    for case in editor_cases() {
        let has_source_step = case.steps.iter().any(is_taken_source);
        let start = PlainText::new(case.bom, &case.lines);
        if has_source_step {
            // The order of host calls and source changes is the widget's; when no call
            // follows a source change, the text ends as the last change gave it.
            if case.requests.is_empty() {
                let Some(Step::SetSource { lines, .. }) =
                    case.steps.iter().rev().find(|step| is_taken_source(step))
                else {
                    unreachable!()
                };
                assert_eq!(
                    PlainText::new(case.bom, lines).bytes(),
                    case.bytes,
                    "{}",
                    case.name
                );
            }
            continue;
        }
        let host = RecordingHost::new(start);
        for call in &case.requests {
            let applied = match call {
                HostCall::Edit { applied, .. } | HostCall::History { applied, .. } => *applied,
            };
            if !applied {
                host.refuse_next();
            }
            match call {
                HostCall::Edit { request, .. } => {
                    if let Some(next) = host.apply_edit(request) {
                        assert_selection(&next, request.selection_after, case.name);
                    }
                }
                HostCall::History { step, .. } => {
                    host.apply_history(*step);
                }
            }
        }
        assert_eq!(host.requests(), case.requests, "{}", case.name);
        assert_eq!(host.bytes(), case.bytes, "{}", case.name);
    }
}

/// The step is a call of the owner that must return an error.
fn is_refused_call(step: &Step) -> bool {
    match step {
        Step::SetSource { result, .. } | Step::SetSelection { result, .. } => result.is_err(),
        Step::Answer { result, .. } | Step::OwnerEdit { result, .. } => result.is_err(),
        _ => false,
    }
}

#[test]
fn a_case_of_refused_calls_only_ends_as_it_started_and_reports_nothing() {
    let mut seen = 0;
    for case in editor_cases() {
        if case.steps.is_empty() || !case.steps.iter().all(is_refused_call) {
            continue;
        }
        seen += 1;
        let start = PlainText::new(case.bom, &case.lines);
        assert_eq!(case.bytes, start.bytes(), "{}", case.name);
        assert_eq!(case.selection_after, case.selection, "{}", case.name);
        assert!(case.requests.is_empty(), "{}", case.name);
        assert!(case.rejected.is_empty(), "{}", case.name);
        assert!(
            case.finds.is_empty() && case.replaces.is_empty(),
            "{}",
            case.name
        );
        assert_eq!(case.composition, None, "{}", case.name);
    }
    assert!(seen >= 10, "{seen} cases of refused calls only");
}

#[test]
fn an_owner_edit_the_host_refuses_is_a_value_and_one_rejection() {
    let mut seen = 0;
    for case in editor_cases() {
        for (index, step) in case.steps.iter().enumerate() {
            if let Step::OwnerEdit {
                result: Ok(false), ..
            } = step
            {
                seen += 1;
                assert_eq!(
                    index
                        .checked_sub(1)
                        .and_then(|before| case.steps.get(before)),
                    Some(&Step::RefuseNext),
                    "{}",
                    case.name
                );
                assert!(
                    case.rejected.contains(&EditorError::Refused),
                    "{}",
                    case.name
                );
            }
        }
    }
    assert!(seen >= 1);
}

/// The lead's answer e to row 3: a call that ended with `Err` leaves the typing run as it
/// was, so text typed right after it continues the run of the text typed right before it.
#[test]
fn text_typed_after_a_call_that_ended_with_an_error_continues_the_run() {
    let mut seen = 0;
    for case in editor_cases() {
        let around_an_error = case.steps.windows(3).any(|steps| {
            matches!(steps[0], Step::Commit(_))
                && is_refused_call(&steps[1])
                && matches!(steps[2], Step::Commit(_))
        });
        if !around_an_error {
            continue;
        }
        seen += 1;
        let typed: Vec<&EditRequest> = case
            .requests
            .iter()
            .filter_map(edits_of)
            .filter(|request| request.kind == EditKind::Typing)
            .collect();
        assert!(
            matches!(typed.as_slice(), [.., before, after] if !before.continues && after.continues),
            "{}",
            case.name
        );
    }
    assert!(seen >= 3, "{seen} cases of typing around an error");
}

/// The lead's answer c to row 3: once an answer to the current request was taken
/// (`Ok(true)`), a second answer to it is ignored like a late one (`Ok(false)`), whatever it
/// holds. An answer refused with an error took nothing, so the next answer is a first one.
#[test]
fn a_second_answer_to_an_answered_request_expects_a_late_answer() {
    let mut seen = 0;
    for case in editor_cases() {
        for steps in case.steps.windows(2) {
            let [
                Step::Answer { result: first, .. },
                Step::Answer { result: second, .. },
            ] = steps
            else {
                continue;
            };
            seen += 1;
            match first {
                Ok(true) => assert_eq!(second, &Ok(false), "{}", case.name),
                Err(_) => assert_ne!(second, &Ok(false), "{}", case.name),
                Ok(false) => {}
            }
        }
    }
    assert!(seen >= 4, "{seen} pairs of answers");
}

#[test]
fn cases_that_answer_or_replace_name_a_search_first() {
    for case in editor_cases() {
        let answers = case
            .steps
            .iter()
            .filter(|step| matches!(step, Step::Answer { .. }))
            .count();
        assert!(answers == 0 || !case.finds.is_empty(), "{}", case.name);
        assert!(
            case.replaces.is_empty() || answers > 0,
            "{}: a replace needs matches",
            case.name
        );
        for (index, find) in case.finds.iter().enumerate() {
            assert!(!find.query.is_empty(), "{}", case.name);
            if let Some(next) = case.finds.get(index + 1) {
                assert!(find.generation <= next.generation, "{}", case.name);
            }
        }
    }
}

// ---- cases: the UTF-16 ranges both inputs reject ----

#[test]
fn every_utf16_reject_case_breaks_the_rule_it_names() {
    for case in utf16_reject_cases() {
        let units: Vec<u16> = case.text.encode_utf16().collect();
        let place = |unit: usize| {
            if unit > units.len() {
                Err(InputError::InvalidRange)
            } else if unit > 0 && unit < units.len() && (0xDC00..=0xDFFF).contains(&units[unit]) {
                Err(InputError::SplitSurrogate)
            } else {
                Ok(())
            }
        };
        let found = if case.range.start > case.range.end {
            Err(InputError::InvalidRange)
        } else {
            place(case.range.start).and_then(|()| place(case.range.end))
        };
        assert_eq!(found, Err(case.error), "{}", case.name);
    }
}
