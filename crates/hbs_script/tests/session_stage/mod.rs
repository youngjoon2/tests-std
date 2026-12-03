//! Contract change P3-C1 (ADR 0061 and ADR 0062; `hbs_script.md` 33): the hand fixtures of the
//! session forms before package P3-N1 reads them. The parser of this stage refuses each `update`
//! head line as `unknown-keyword`; a handle read is the source of every condition and gives no
//! finding; `$secret.<name>` is still a reference of a name and a field. Package P3-N1 replaces
//! this test with the nodes of the forms and the findings of
//! `fixtures/s15/session/syntax/refused.diag`.

use hbs_script::parse;
use hbs_script::session::UPDATE;

use crate::support::document_of;

const SESSION_HBT: &str = include_str!("../../../../fixtures/s15/session/syntax/session.hbt");
const REFUSED_HBT: &str = include_str!("../../../../fixtures/s15/session/syntax/refused.hbt");
const REFUSED_DIAG: &str = include_str!("../../../../fixtures/s15/session/syntax/refused.diag");

/// The findings of `parse` as (line, kind, covered text).
fn found(text: &str) -> Vec<(usize, &'static str, String)> {
    let script = parse(&document_of(text));
    script
        .diagnostics
        .iter()
        .map(|diagnostic| {
            let line = text[..diagnostic.range.start].matches('\n').count() + 1;
            (
                line,
                diagnostic.kind.0,
                text[diagnostic.range.start..diagnostic.range.end].to_owned(),
            )
        })
        .collect()
}

/// The lines whose head word is `update`, as the findings of this stage give them.
fn update_heads(text: &str) -> Vec<(usize, &'static str, String)> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| line.trim_start().split(' ').next() == Some(UPDATE))
        .map(|(at, _)| (at + 1, "unknown-keyword", UPDATE.to_owned()))
        .collect()
}

/// Each `update` line of the corpus is one `unknown-keyword` finding at its head word and the
/// file has no other finding: the handle reads (`hb.state`, `prof.row`), the aggregate reads,
/// the `table` path and `$secret.diag_key` are lines of this stage already. Catches a corpus
/// line that is broken for another reason (it would not show the form to package P3-N1), and a
/// parser of this stage that reads an `update` line as something else.
#[test]
fn the_parser_of_this_stage_refuses_each_update_line_only() {
    assert_eq!(found(SESSION_HBT), update_heads(SESSION_HBT));
    assert_eq!(update_heads(SESSION_HBT).len(), 3);
}

/// The refused file's `update` lines are `unknown-keyword` at this stage, and its one other
/// finding is the reference of three names (`$secret.diag.key`, `line-invalid` before and after
/// P3-N1); `$secret` alone is still a name. Catches a refused line that is broken in another way
/// than the hand table says.
#[test]
fn the_refused_file_is_refused_at_this_stage_only_for_its_new_lines() {
    let mut expected = update_heads(REFUSED_HBT);
    expected.push((18, "line-invalid", "bus.unlock key=$secret.diag.key".to_owned()));
    expected.sort();
    let mut found = found(REFUSED_HBT);
    found.sort();
    assert_eq!(found, expected);
}

/// Every line of a hand `.diag` table names its place twice, as line and column and as a byte
/// range: the two agree, the range stands in one line, and the lines are in the order of their
/// ranges. Catches a hand table whose numbers were counted on another text.
fn assert_diag_places(text: &str, diag: &str) {
    let mut lines = diag.lines();
    assert_eq!(lines.next(), Some("hbs-diag 1"));
    let mut last = 0;
    for line in lines {
        let cells: Vec<&str> = line.split(' ').collect();
        let [place, _severity, _layer, _kind, range] = cells.as_slice() else {
            panic!("five cells: {line}");
        };
        let number = |text: &str| -> usize {
            text.parse()
                .unwrap_or_else(|error| panic!("{text} in {line}: {error}"))
        };
        let Some((row, column)) = place.split_once(':') else {
            panic!("a place: {line}");
        };
        let Some((start, end)) = range.split_once("..") else {
            panic!("a range: {line}");
        };
        let (row, column, start, end) = (number(row), number(column), number(start), number(end));
        let line_start: usize = text
            .split_inclusive('\n')
            .take(row - 1)
            .map(str::len)
            .sum();
        assert_eq!(start, line_start + column - 1, "{line}");
        assert!(start < end, "{line}");
        assert!(!text[start..end].contains('\n'), "{line}");
        assert!(start >= last, "{line}");
        last = start;
    }
}

/// The hand table of the parser's findings of package P3-N1 is placed on the refused file.
#[test]
fn the_hand_table_of_the_refused_file_is_placed_on_it() {
    assert_diag_places(REFUSED_HBT, REFUSED_DIAG);
}
