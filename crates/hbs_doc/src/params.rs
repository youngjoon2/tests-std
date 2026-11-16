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
}

#[derive(Debug)]
pub enum ParamLookup<'a> {
    Missing,
    Unique(&'a ParamPair),
    Ambiguous(Vec<&'a ParamPair>),
    Unresolved(Uncertainty),
}

impl Params {
    /// Exact text lookup only; makes no assertion about hilbench's key case equivalence.
    pub fn lookup(&self, key: &str) -> ParamLookup<'_> {
        let matches: Vec<_> = self
            .pairs
            .iter()
            .filter(|pair| pair.key.as_deref() == Some(key))
            .collect();
        match matches.as_slice() {
            [pair] => ParamLookup::Unique(pair),
            [] => match self.input {
                Input::Unresolved(reason) => ParamLookup::Unresolved(reason),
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

    let mut seen = BTreeMap::new();
    for index in 0..result.pairs.len() {
        if let Some(key) = result.pairs[index].key.clone() {
            if let Some(&previous) = seen.get(&key) {
                let reason = Uncertainty::DuplicateParamKey;
                for position in [previous, index] {
                    let entry: &mut ParamPair = &mut result.pairs[position];
                    entry.value = Input::Unresolved(reason);
                    diagnostics.push(Diagnostic {
                        severity: Severity::Unresolved,
                        kind: DiagnosticKind::Params(reason),
                        line,
                        span: entry.span,
                    });
                }
            } else {
                seen.insert(key, index);
            }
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
