//! One test per property of `hbs_shell::fixtures`, and the copy and evidence tests of `KEYMAP` against `ux.md` 7.1 and the reference tables 9.9 and 10.7 (S1-CG plan G-3), from contract 55 also 19.5.
//!
//! The property tests check each fixture with small rules written here, never with the
//! code under test, so a fixture that contradicts S1-CG plan 3.6 fails on its own. The
//! fixtures of contract 48 (`close_window`, `contract48`, `layout_text` and the two new key
//! rows with the evidence of reference 3.2) are tested in `contract48` (S2-CGa row 2), those
//! of contract 55 (the four new key rows with the evidence of reference 2.11 and 19.5, the
//! command ids) in `contract55` (S3-CGa row a0).

mod contract48;
mod contract55;

use crate::support::{code_spans, spec_table};
use hbs_shell::{
    COMMAND_TAB_CLOSE, COMMAND_TAB_NEXT, COMMAND_TAB_PREVIOUS, COMMAND_TAB_SAVE, KEYMAP,
    PALETTE_EMPTY, PALETTE_PLACEHOLDER, RESERVED_KEYS, SHELL_COMMANDS, UNAVAILABLE_NO_DOCUMENT_TAB,
    UNAVAILABLE_NO_OTHER_TAB, UNSAVED_CONFIRM_CANCEL, UNSAVED_CONFIRM_CHOICES,
    UNSAVED_CONFIRM_DETAIL, UNSAVED_CONFIRM_TITLE,
    fixtures::{
        Evidence, PaletteCase, expected_keymap_stage4, expected_strings, expected_unsaved_confirm,
        palette_cases,
    },
    unsaved_confirm_message_in,
};
use hbs_ui::{UiLanguage, UiPhrase};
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

/// A key as `ux.md` 7.1 compares it: letter case and `+` against `-` do not count.
fn normalized(key: &str) -> String {
    key.trim().to_lowercase().replace('+', "-")
}

fn fold(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

/// Whether the scalars of `query` appear in `title` in order, letter case ignored: the
/// widest sense in which a title matches.
fn in_order(query: &str, title: &str) -> bool {
    let mut title = title.chars().map(fold);
    query
        .chars()
        .map(fold)
        .all(|q| title.by_ref().any(|t| t == q))
}

// --- G-3: the shell keymap --------------------------------------------------------------

#[test]
fn the_keymap_equals_its_hand_written_copy() {
    let copy: Vec<_> = expected_keymap_stage4()
        .into_iter()
        .map(|(key, action, _)| (key, action))
        .chain([("ctrl-shift-r", hbs_shell::ShellAction::OpenReview)])
        .collect();
    assert_eq!(KEYMAP.to_vec(), copy);
}

#[test]
fn every_key_with_zed_evidence_is_that_row_of_reference_9_9_10_7_or_19_5() {
    let mut zed_rows = 0;
    for (key, _, evidence) in expected_keymap_stage4() {
        let Evidence::Zed {
            section,
            action,
            context,
        } = evidence
        else {
            continue;
        };
        zed_rows += 1;
        let heading = format!("### {section} Windows 기본 키");
        let table = spec_table(REFERENCE, &heading).unwrap();
        let column = |name: &str| table.header.iter().position(|cell| cell == name).unwrap();
        let (action_at, key_at, context_at) = (column("동작"), column("키"), column("문맥"));
        let found = table.rows.iter().any(|row| {
            code_spans(&row[action_at]).first() == Some(&action)
                && code_spans(&row[key_at]).contains(&key)
                && code_spans(&row[context_at]) == [context]
        });
        assert!(
            found,
            "{key}: no row of {section} binds it to {action} in {context}"
        );
    }
    assert_eq!(
        zed_rows, 9,
        "the seven keys of contract 46, ctrl-p of contract 48 and ctrl-shift-m of contract 55          follow a Windows key table of Zed"
    );
}

#[test]
fn every_key_is_a_row_of_ux_7_1_with_its_source() {
    let table = spec_table(UX, "### 7.1 키 [요구]").unwrap();
    assert!(
        table
            .rows
            .iter()
            .any(
                |r| r[0].replace('+', "-").to_ascii_lowercase() == hbs_shell::TEST_FORMAT_KEY
                    && r[1].contains("형식 보기 전환")
            )
    );
    for (key, _, evidence) in expected_keymap_stage4() {
        let row = table
            .rows
            .iter()
            .find(|row| row[0].split(" / ").any(|cell| normalized(cell) == key))
            .unwrap_or_else(|| panic!("{key} is not a key of ux.md 7.1"));
        let source = &row[2];
        match evidence {
            Evidence::Zed { section, .. }
            | Evidence::ZedKeyTable { section, .. }
            | Evidence::ZedDebuggerTable { section, .. } => assert!(
                source.contains(&format!("참고서 §{section}")),
                "{key}: ux.md 7.1 gives {source:?}, the copy reference {section}"
            ),
            Evidence::Ours => assert!(
                source.contains("`hbs_shell.md`"),
                "{key}: ux.md 7.1 gives {source:?} for a key of contract 4"
            ),
        }
    }
}

#[test]
fn the_keys_are_distinct_and_none_is_reserved() {
    let keys: HashSet<_> = expected_keymap_stage4()
        .into_iter()
        .map(|(key, _, _)| key)
        .collect();
    assert_eq!(keys.len(), 17);
    for key in keys {
        assert!(!RESERVED_KEYS.contains(&key), "{key}");
    }
    let ours: Vec<_> = expected_keymap_stage4()
        .into_iter()
        .filter(|(_, _, evidence)| *evidence == Evidence::Ours)
        .map(|(key, _, _)| key)
        .collect();
    assert_eq!(
        ours,
        [
            "ctrl-alt-right",
            "ctrl-alt-left",
            "ctrl-alt-m",
            "ctrl-shift-f12"
        ]
    );
}

// --- G-3: the fixed strings -------------------------------------------------------------

#[test]
fn the_fixed_strings_equal_their_hand_written_copies() {
    let copy = expected_strings();
    assert_eq!(PALETTE_PLACEHOLDER, copy.palette_placeholder);
    assert_eq!(PALETTE_EMPTY, copy.palette_empty);
    assert_eq!(
        SHELL_COMMANDS.map(|(id, title)| (id, [title.english, title.korean])),
        copy.commands.map(|(id, title, _)| (id, title))
    );
    assert_eq!(
        [
            COMMAND_TAB_SAVE,
            COMMAND_TAB_CLOSE,
            COMMAND_TAB_NEXT,
            COMMAND_TAB_PREVIOUS
        ],
        copy.commands.map(|(id, _, _)| id)
    );
    assert_eq!(UNAVAILABLE_NO_DOCUMENT_TAB, copy.no_document_tab);
    assert_eq!(UNAVAILABLE_NO_OTHER_TAB, copy.no_other_tab);
    let confirm = expected_unsaved_confirm("견본 시험.hbt");
    let pair = |phrase: UiPhrase| [phrase.english, phrase.korean];
    assert_eq!(pair(UNSAVED_CONFIRM_TITLE), confirm.title);
    assert_eq!(
        [UiLanguage::English, UiLanguage::Korean]
            .map(|language| unsaved_confirm_message_in(language, "견본 시험.hbt")),
        confirm.message
    );
    assert_eq!(pair(UNSAVED_CONFIRM_DETAIL), confirm.detail);
    assert_eq!(UNSAVED_CONFIRM_CHOICES.map(pair), confirm.choices);
    assert_eq!(
        (UNSAVED_CONFIRM_CANCEL, UNSAVED_CONFIRM_CANCEL),
        (confirm.initial, confirm.cancel)
    );
}

#[test]
fn the_palette_strings_are_the_words_of_ux_2_1_2() {
    let copy = expected_strings();
    let palette = section(UX, "#### 2.1.2 명령 팔레트 (1단계)");
    assert!(palette.contains(&format!("자리 문구는 `{}`", copy.palette_placeholder)));
    assert!(palette.contains(&format!("없을 때의 문구는 `{}`", copy.palette_empty)));
    for (_, [_, title], hint) in copy.commands {
        assert!(
            palette.contains(&format!("`{title}`(`{hint}`)")),
            "{title} ({hint})"
        );
    }
    for reason in [copy.no_document_tab, copy.no_other_tab] {
        assert!(
            palette.contains(&format!("`쓸 수 없음({reason})`")),
            "{reason}"
        );
    }
}

#[test]
fn the_confirmation_is_the_one_of_ux_2_1_1() {
    let copy = expected_unsaved_confirm("{title}");
    let tabs = section(UX, "#### 2.1.1 문서 탭과 가운데 영역 (1단계)");
    // ux.md is written in Korean: the Korean halves are its words.
    assert!(tabs.contains(&format!("| 제목 | `{}` |", copy.title[1])));
    assert!(tabs.contains(&format!("| 글 | `{}`.", copy.message[1])));
    assert!(tabs.contains(&format!("| 덧붙임 | `{}` |", copy.detail[1])));
    let choices = copy
        .choices
        .map(|[_, choice]| format!("`{choice}`"))
        .join(" / ");
    assert!(tabs.contains(&format!("| 단추(이 순서) | {choices} |")));
    let cancel = copy.choices[copy.cancel][1];
    assert!(tabs.contains(&format!(
        "포커스는 `{cancel}`에 있고 `Escape`도 `{cancel}`를 고른다"
    )));
}

#[test]
fn the_confirmation_names_its_tab_and_starts_on_the_answer_that_changes_nothing() {
    let confirm = expected_unsaved_confirm("벤치 시험 1.hbt");
    assert!(
        confirm
            .message
            .iter()
            .all(|message| message.contains("'벤치 시험 1.hbt'"))
    );
    assert_eq!(confirm.initial, confirm.cancel);
    assert_eq!(confirm.choices[confirm.cancel], ["Cancel", "취소"]);
    assert_eq!(confirm.choices.len(), 3);
}

// --- the palette cases ------------------------------------------------------------------

fn shell_ids() -> Vec<&'static str> {
    expected_strings()
        .commands
        .iter()
        .map(|(id, _, _)| *id)
        .collect()
}

fn title_of(case: &PaletteCase, id: &str) -> &'static str {
    case.registered
        .iter()
        .find(|(registered, _)| *registered == id)
        .map(|(_, title)| *title)
        .or_else(|| {
            expected_strings()
                .commands
                .iter()
                .find(|(shell, _, _)| *shell == id)
                .map(|(_, [_, title], _)| *title)
        })
        .unwrap_or_else(|| {
            panic!(
                "{}: {id} is neither registered nor a shell command",
                case.name
            )
        })
}

#[test]
fn every_case_lists_known_commands_once_and_registers_distinct_ids() {
    for case in palette_cases() {
        let expected: HashSet<_> = case.expected.iter().map(|(id, _)| *id).collect();
        assert_eq!(expected.len(), case.expected.len(), "{}", case.name);
        for (id, _) in &case.expected {
            title_of(&case, id);
        }
        let registered: HashSet<_> = case.registered.iter().map(|(id, _)| *id).collect();
        assert_eq!(registered.len(), case.registered.len(), "{}", case.name);
        for id in registered {
            assert!(!shell_ids().contains(&id), "{}: {id}", case.name);
        }
        for (id, reason) in &case.unavailable {
            assert!(
                case.registered
                    .iter()
                    .any(|(registered, _)| registered == id),
                "{}: {id}",
                case.name
            );
            assert!(one_line(reason), "{}: {id}", case.name);
        }
        let described: HashSet<_> = case.described.iter().map(|(id, _)| *id).collect();
        assert_eq!(described.len(), case.described.len(), "{}", case.name);
        for (id, description) in &case.described {
            assert!(
                case.registered
                    .iter()
                    .any(|(registered, _)| registered == id),
                "{}: {id} is described but not registered",
                case.name
            );
            assert!(one_line(description), "{}: {id}", case.name);
        }
        for (id, title) in &case.registered {
            assert!(one_line(title), "{}: {id}", case.name);
        }
    }
    assert!(
        palette_cases()
            .iter()
            .any(|case| !case.described.is_empty() && case.query.is_empty()),
        "a case shows descriptions"
    );
}

/// The rule of a title, a reason and a description: one line that is not blank (the lead's
/// answer to row 2, requests 1 and 3).
fn one_line(text: &str) -> bool {
    !text.trim().is_empty() && !text.contains(['\r', '\n'])
}

#[test]
fn an_empty_query_lists_the_registered_commands_and_then_the_shells_in_order() {
    let mut seen = 0;
    for case in palette_cases()
        .into_iter()
        .filter(|case| case.query.is_empty())
    {
        seen += 1;
        let mut order: Vec<_> = case.registered.iter().map(|(id, _)| *id).collect();
        order.extend(shell_ids());
        let listed: Vec<_> = case.expected.iter().map(|(id, _)| *id).collect();
        assert_eq!(listed, order, "{}", case.name);
    }
    assert!(seen >= 2);
}

/// The grade and the scalar of the first match of a contiguous match of `query` in `title`
/// (both lowercase), as `ux.md` 2.1.2 「팔레트 순서」 words them: a head (0), a word head after a
/// blank or `:` (1), a part (2). `None` without a contiguous match.
fn contiguous_grade(title: &str, query: &str) -> Option<(u8, usize)> {
    let scalars: Vec<char> = title.chars().collect();
    let wanted: Vec<char> = query.chars().collect();
    let at = |i: usize| scalars.get(i..i + wanted.len()) == Some(&wanted[..]);
    if at(0) {
        return Some((0, 0));
    }
    let starts: Vec<usize> = (0..scalars.len()).filter(|i| at(*i)).collect();
    if let Some(i) = starts
        .iter()
        .find(|i| **i > 0 && matches!(scalars[**i - 1], ' ' | ':'))
    {
        return Some((1, *i));
    }
    starts.first().map(|i| (2, *i))
}

#[test]
fn a_query_lists_contiguous_matches_by_grade_or_scattered_matches_in_registration_order() {
    for case in palette_cases()
        .into_iter()
        .filter(|case| !case.query.is_empty())
    {
        let mut all: Vec<_> = case.registered.iter().map(|(id, _)| *id).collect();
        all.extend(shell_ids());
        let query = case.query.to_lowercase();
        let mut graded: Vec<_> = all
            .iter()
            .enumerate()
            .filter_map(|(order, id)| {
                let (grade, start) = contiguous_grade(&title_of(&case, id).to_lowercase(), &query)?;
                Some(((grade, start, order), *id))
            })
            .collect();
        graded.sort();
        let mut expected: Vec<_> = graded.into_iter().map(|(_, id)| id).collect();
        if expected.is_empty() {
            expected.extend(
                all.into_iter()
                    .filter(|id| in_order(&query, title_of(&case, id))),
            );
        }
        let listed: Vec<_> = case.expected.iter().map(|(id, _)| *id).collect();
        assert_eq!(listed, expected, "{}", case.name);
    }
}

#[test]
fn every_reason_follows_the_availability_rules() {
    let strings = expected_strings();
    for case in palette_cases() {
        for (id, reason) in &case.expected {
            let expected = if *id == COMMAND_TAB_SAVE || *id == COMMAND_TAB_CLOSE {
                (case.document_tabs == 0).then_some(strings.no_document_tab)
            } else if *id == COMMAND_TAB_NEXT || *id == COMMAND_TAB_PREVIOUS {
                (case.center_panels + case.document_tabs < 2).then_some(strings.no_other_tab)
            } else {
                case.unavailable
                    .iter()
                    .find(|(unavailable, _)| unavailable == id)
                    .map(|(_, reason)| *reason)
            };
            assert_eq!(*reason, expected, "{}: {id}", case.name);
        }
    }
}

#[test]
fn the_cases_cover_both_strip_states_a_disabled_registered_command_and_no_match() {
    let cases = palette_cases();
    let names: HashSet<_> = cases.iter().map(|case| case.name).collect();
    assert_eq!(names.len(), cases.len());
    assert!(
        cases
            .iter()
            .any(|case| case.query.is_empty() && case.document_tabs == 0)
    );
    assert!(
        cases
            .iter()
            .any(|case| case.query.is_empty() && case.document_tabs > 0)
    );
    assert!(cases.iter().any(|case| !case.unavailable.is_empty()));
    assert!(
        cases
            .iter()
            .any(|case| !case.query.is_empty() && case.expected.is_empty())
    );
    assert!(cases.iter().any(|case| case.query.contains(' ')));
    let listed_where = |rule: &dyn Fn(&str, &str) -> bool| {
        cases.iter().any(|case| {
            case.expected
                .iter()
                .any(|(id, _)| rule(title_of(case, id), case.query))
        })
    };
    // Scattered: listed although the title does not hold the query in one piece.
    assert!(listed_where(&|title, query| !title
        .to_lowercase()
        .contains(&query.to_lowercase())));
    // Letter case: the title holds the query only when case is ignored.
    assert!(listed_where(&|title, query| !title.contains(query)
        && title.to_lowercase().contains(&query.to_lowercase())));
}
