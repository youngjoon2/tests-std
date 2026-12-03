//! Contract change SLOT-C (ADR 0067; `hbs_script.md` 32): the hand fixture of the slot forms
//! before package SLOT-N1 reads them. The file keeps its bytes (every document does), and the
//! parser of this stage refuses each new head line as `unknown-keyword` and nothing else: the
//! lines under a refused `slot` line are not read, the other lines of the file are. Package
//! SLOT-N1 replaces this test with the nodes of the forms and the findings of
//! `fixtures/s13/slot/syntax/refused.diag`.

use hbs_script::parse;
use hbs_script::slot::{SLOT, THEN};

use crate::support::document_of;

const SLOT_HBT: &str = include_str!("../../../../fixtures/s13/slot/syntax/slot.hbt");

/// Each `slot` and `then` line of the fixture is one `unknown-keyword` finding at its head
/// word, and the file has no other finding. Catches a parser of this stage that reads a slot
/// line as something else (a line run without its time), and a fixture line that is broken for
/// another reason (it would not show the new form to package SLOT-N1).
#[test]
fn the_parser_of_this_stage_refuses_each_new_head_line_only() {
    let document = document_of(SLOT_HBT);
    let script = parse(&document);
    let found: Vec<(usize, &str)> = script
        .diagnostics
        .iter()
        .map(|diagnostic| {
            let line = SLOT_HBT[..diagnostic.range.start].matches('\n').count() + 1;
            (line, diagnostic.kind.0)
        })
        .collect();
    let heads: Vec<(usize, &str)> = SLOT_HBT
        .lines()
        .enumerate()
        .filter(|(_, line)| {
            let word = line.trim_start().split(' ').next().unwrap_or_default();
            word == SLOT || word == THEN
        })
        .map(|(at, _)| (at + 1, "unknown-keyword"))
        .collect();
    // The two `then` lines 27 and 28 stand under the `expect` line under the refused `slot`
    // line 25: they are not read, so they have no finding of their own.
    let refused: Vec<(usize, &str)> = heads
        .into_iter()
        .filter(|(line, _)| !matches!(line, 27 | 28))
        .collect();
    assert_eq!(found, refused);
    for diagnostic in &script.diagnostics {
        let word = &SLOT_HBT[diagnostic.range.start..diagnostic.range.end];
        assert!(word == SLOT || word == THEN, "{word}");
    }
}
