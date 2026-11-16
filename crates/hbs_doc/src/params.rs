use std::collections::BTreeMap;

use crate::{Assumption, Cell, Diagnostic, DiagnosticKind, Input, Severity, Span, Uncertainty};

/// Lexical states, not catalog-derived bool/number types.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParamValue {
    ZeroLiteral,
    FalseLiteral,
    Text(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamPair {
    pub span: Span,
    pub key_span: Option<Span>,
    pub value_span: Option<Span>,
    pub key: Option<String>,
    pub value: Input<ParamValue>,
}

#[derive(Clone, Debug)]
pub struct Params {
    pub input: Input<()>,
    pub pairs: Vec<ParamPair>,
    pub assumptions: &'static [Assumption],
    line: usize,
}

#[derive(Debug)]
pub enum ParamLookup<'a> {
    Missing,
    Unique(&'a ParamPair),
    Ambiguous(Vec<&'a ParamPair>),
    Unresolved {
        reason: Uncertainty,
        candidates: Vec<&'a ParamPair>,
        /// Query-dependent uncertainty, in the original document's coordinates.
        diagnostics: Vec<Diagnostic>,
    },
}

impl Params {
    /// Never resolves a case variant as either an exact match or an absent key (HC-150).
    pub fn lookup(&self, key: &str) -> ParamLookup<'_> {
        let query_case = case_candidate_key(key);
        let matches: Vec<_> = self
            .pairs
            .iter()
            .filter(|pair| {
                pair.key
                    .as_deref()
                    .is_some_and(|stored| case_candidate_key(stored) == query_case)
            })
            .collect();
        if matches.iter().any(|pair| pair.key.as_deref() != Some(key)) {
            return ParamLookup::Unresolved {
                reason: Uncertainty::ParamKeyCase,
                diagnostics: matches
                    .iter()
                    .map(|pair| Diagnostic {
                        severity: Severity::Unresolved,
                        kind: DiagnosticKind::Params(Uncertainty::ParamKeyCase),
                        line: self.line,
                        span: pair.span,
                    })
                    .collect(),
                candidates: matches,
            };
        }
        match matches.as_slice() {
            [pair] => ParamLookup::Unique(pair),
            [] => match self.input {
                Input::Unresolved(reason) => ParamLookup::Unresolved {
                    reason,
                    candidates: Vec::new(),
                    diagnostics: Vec::new(),
                },
                _ => ParamLookup::Missing,
            },
            _ => ParamLookup::Ambiguous(matches),
        }
    }

    pub(crate) fn unavailable(reason: Uncertainty) -> Self {
        Self {
            input: Input::Unresolved(reason),
            pairs: Vec::new(),
            assumptions: &[],
            line: 0,
        }
    }
}

pub(crate) fn parse(cell: &Cell, line: usize, diagnostics: &mut Vec<Diagnostic>) -> Params {
    let mut result = Params {
        input: Input::Value(()),
        pairs: Vec::new(),
        assumptions: &[
            Assumption::Hc146Csv,
            Assumption::Hc147Header,
            Assumption::Hc150Params,
        ],
        line,
    };
    let text = match cell.input() {
        Input::Value(text) => text,
        Input::Empty => {
            result.input = Input::Empty;
            return result;
        }
        Input::DashAsEmpty => {
            result.input = Input::DashAsEmpty;
            result.assumptions = &[
                Assumption::Hc146Csv,
                Assumption::Hc147Header,
                Assumption::Hc148Dash,
            ];
            return result;
        }
        Input::Unresolved(reason) => return Params::unavailable(reason),
    };
    let bytes = text.as_bytes();
    let mut start = 0;
    let mut quoted = false;
    let mut single_quote = false;
    for (end, &byte) in bytes.iter().enumerate() {
        if byte == b'\'' {
            single_quote = true;
        }
        if byte == b'"' {
            quoted = !quoted;
        }
        if byte == b';' && !quoted && !single_quote {
            result
                .pairs
                .push(pair(cell, text, start, end, None, line, diagnostics));
            start = end + 1;
        }
    }
    let problem = if single_quote {
        Some(Uncertainty::SingleQuotedParams)
    } else if quoted {
        Some(Uncertainty::ParamsQuoteSyntax)
    } else {
        None
    };
    result.pairs.push(pair(
        cell,
        text,
        start,
        text.len(),
        problem,
        line,
        diagnostics,
    ));

    let mut groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (index, entry) in result.pairs.iter().enumerate() {
        if let Some(key) = &entry.key {
            groups
                .entry(case_candidate_key(key))
                .or_default()
                .push(index);
        }
    }
    for positions in groups.values().filter(|positions| positions.len() > 1) {
        let first = &result.pairs[positions[0]].key;
        let reason = if positions
            .iter()
            .all(|&index| &result.pairs[index].key == first)
        {
            Uncertainty::DuplicateParamKey
        } else {
            Uncertainty::ParamKeyCase
        };
        for &index in positions {
            let entry = &mut result.pairs[index];
            entry.value = Input::Unresolved(reason);
            diagnostics.push(Diagnostic {
                severity: Severity::Unresolved,
                kind: DiagnosticKind::Params(reason),
                line,
                span: entry.span,
            });
        }
    }
    if let Some(reason) = result.pairs.iter().find_map(|pair| match pair.value {
        Input::Unresolved(reason) => Some(reason),
        _ => None,
    }) {
        result.input = Input::Unresolved(reason);
    }
    result
}

// Used only to flag a potential case equivalence, never to choose a value or rewrite a key.
// Upper then lower also catches Unicode case expansions such as sharp-s vs SS.
fn case_candidate_key(key: &str) -> String {
    key.to_uppercase().to_lowercase()
}

fn pair(
    cell: &Cell,
    text: &str,
    start: usize,
    end: usize,
    problem: Option<Uncertainty>,
    line: usize,
    diagnostics: &mut Vec<Diagnostic>,
) -> ParamPair {
    let segment = &text[start..end];
    let span = cell.source_span(start, end);
    let mut pair = ParamPair {
        span,
        key_span: None,
        value_span: None,
        key: None,
        value: Input::Unresolved(Uncertainty::InvalidParamPair),
    };
    let mut unresolved = problem;
    let mut invalid = None;
    if segment.is_empty() {
        unresolved = Some(Uncertainty::EmptyParamPair);
    } else if let Some(equal) = segment.find('=') {
        let key = &segment[..equal];
        let value = &segment[equal + 1..];
        pair.key_span = Some(cell.source_span(start, start + equal));
        pair.value_span = Some(cell.source_span(start + equal + 1, end));
        if key.is_empty() {
            invalid = Some(DiagnosticKind::ParamsMissingKey);
        } else {
            pair.key = Some(key.to_owned());
        }
        if key.trim() != key || value.trim() != value {
            unresolved = Some(Uncertainty::SurroundingWhitespace);
        }
        let decoded = if value.starts_with('"') && value.ends_with('"') && value.len() >= 2 {
            &value[1..value.len() - 1]
        } else {
            value
        };
        if key.contains('"') || decoded.contains('"') {
            unresolved = Some(Uncertainty::ParamsQuoteSyntax);
        }
        pair.value = match decoded {
            "" => Input::Empty,
            "0" => Input::Value(ParamValue::ZeroLiteral),
            "false" => Input::Value(ParamValue::FalseLiteral),
            value => Input::Value(ParamValue::Text(value.to_owned())),
        };
    } else {
        invalid = Some(DiagnosticKind::ParamsMissingEquals);
    }
    if let Some(kind) = invalid {
        diagnostics.push(Diagnostic {
            severity: Severity::Error,
            kind,
            line,
            span,
        });
        pair.value = Input::Unresolved(Uncertainty::InvalidParamPair);
    }
    if let Some(reason) = unresolved {
        diagnostics.push(Diagnostic {
            severity: Severity::Unresolved,
            kind: DiagnosticKind::Params(reason),
            line,
            span,
        });
        pair.value = Input::Unresolved(reason);
    }
    pair
}
