//! Raw lines needed when the static plan could not bind a source expression.

use crate::{CheckLayer, DocumentAnalysis, LayerState, TokenClass};
use hbs_schema::Severity;
use hbs_text::{LineId, TextDocument};
use std::collections::BTreeSet;

/// Returns source lines in file order. Only references classified by the parser
/// can require a DUT. Text literals, comments and titles cannot produce such a line.
pub fn unresolved_plan_lines(analysis: &DocumentAnalysis, text: &TextDocument) -> Vec<LineId> {
    let mut lines = BTreeSet::new();
    let mut add = |offset| {
        if let Some(position) = text.position(offset) {
            lines.insert(position.line);
        }
    };
    for finding in analysis
        .findings
        .iter()
        .filter(|f| f.diagnostic.severity == Severity::Unresolved)
    {
        add(finding.diagnostic.range.start);
    }
    if matches!(
        analysis.layers[CheckLayer::Bench.index()],
        LayerState::Unavailable(_)
    ) {
        for token in analysis.tokens.iter() {
            if token.class == TokenClass::Script(hbs_script::TokenClass::Reference)
                && text
                    .text(token.range)
                    .is_some_and(|raw| raw.starts_with("$dut."))
            {
                add(token.range.start);
            }
        }
    }
    lines
        .into_iter()
        .map(|line| text.lines()[line - 1].id)
        .collect()
}
