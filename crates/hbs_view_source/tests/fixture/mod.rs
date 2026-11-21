//! The copy test and the evidence test of the part-1 values and texts (plan G-3;
//! `hbs_view_source.md` 8). The copy is `hbs_view_source::fixtures::part1`, written by hand;
//! the evidence is the documents that state each value, read with `include_str!`. Contract row
//! c2's copies, evidence and the properties of the scenario fixture are in `part2`.

mod part2;

use hbs_ui::editor::LineBreak;
use hbs_view_source::fixtures::part1::{
    Fact, Source, expected_message_rows, expected_part1_values, part1_quotes,
};
use hbs_view_source::{
    ERROR_UNKNOWN_DOCUMENT, NOTICE_TARGET_GONE, SOURCE_COMMENT_PREFIX, SOURCE_DEFAULT_LINE_BREAK,
    SOURCE_INDENT_DEFAULT,
};

const DESIGN_6: &str = include_str!("../../../../docs/design/06-script-format.md");
const UX: &str = include_str!("../../../../docs/spec/ux.md");
const CONTRACT: &str = include_str!("../../../../docs/interfaces/hbs_view_source.md");

/// The heading of the message table in the contract document.
const MESSAGE_HEADING: &str = "## 4. 알림과 오류의 글";

/// The lines after the heading line `heading` (written exactly) and before the next heading.
fn section<'a>(document: &'a str, heading: &str) -> Vec<&'a str> {
    let mut lines = document.lines();
    if !lines.by_ref().any(|line| line.trim_end() == heading) {
        panic!("no heading {heading:?}");
    }
    lines.take_while(|line| !line.starts_with('#')).collect()
}

/// The cells of a table row, trimmed. The rows read here hold no escaped `|`.
fn cells(row: &str) -> Vec<&str> {
    let inner = row.trim().trim_start_matches('|').trim_end_matches('|');
    inner.split('|').map(str::trim).collect()
}

#[test]
fn the_part1_values_equal_their_hand_written_copy() {
    let expected = expected_part1_values();
    assert_eq!(SOURCE_INDENT_DEFAULT, expected.indent_default);
    assert_eq!(SOURCE_COMMENT_PREFIX, expected.comment_prefix);
    assert_eq!(SOURCE_DEFAULT_LINE_BREAK, expected.line_break);
    assert_eq!(NOTICE_TARGET_GONE, expected.notice_target_gone);
    assert_eq!(ERROR_UNKNOWN_DOCUMENT, expected.error_unknown_document);
    assert_eq!(
        expected_message_rows(),
        [
            ("NOTICE_TARGET_GONE", NOTICE_TARGET_GONE),
            ("ERROR_UNKNOWN_DOCUMENT", ERROR_UNKNOWN_DOCUMENT),
        ]
    );
}

#[test]
fn each_option_is_stated_under_its_heading_in_the_quoted_document() {
    let values = expected_part1_values();
    let quotes = part1_quotes();
    for fact in [Fact::IndentDefault, Fact::CommentPrefix, Fact::LineBreak] {
        assert!(
            quotes.iter().any(|quote| quote.fact == fact),
            "no quote for {fact:?}"
        );
    }
    for quote in quotes {
        let document = match quote.source {
            Source::Design6 => DESIGN_6,
            Source::Ux => UX,
        };
        let lines = section(document, quote.heading);
        assert!(
            lines.iter().any(|line| line.contains(quote.sentence)),
            "{:?} is not under {:?}",
            quote.sentence,
            quote.heading
        );
        let value = match quote.fact {
            Fact::IndentDefault => format!("{}칸", values.indent_default),
            Fact::CommentPrefix => format!("`{}`", values.comment_prefix),
            Fact::LineBreak => match values.line_break {
                LineBreak::Lf => "LF".to_owned(),
                LineBreak::CrLf => "CRLF".to_owned(),
            },
        };
        assert!(
            quote.sentence.contains(&value),
            "{:?} does not state {value:?}",
            quote.sentence
        );
    }
}

#[test]
fn each_text_is_the_row_of_its_constant_in_the_contract_message_table() {
    let rows: Vec<Vec<&str>> = section(CONTRACT, MESSAGE_HEADING)
        .into_iter()
        .filter(|line| line.trim_start().starts_with('|'))
        .map(cells)
        .collect();
    assert!(!rows.is_empty(), "no table under {MESSAGE_HEADING:?}");
    for (name, text) in expected_message_rows() {
        let row = rows.iter().find(|row| {
            row.first()
                .is_some_and(|cell| cell.contains(&format!("`{name}`")))
        });
        let Some(row) = row else {
            panic!("no row of `{name}` under {MESSAGE_HEADING:?}");
        };
        assert_eq!(
            row.get(1).copied(),
            Some(format!("`{text}`").as_str()),
            "the text of `{name}`"
        );
    }
}
