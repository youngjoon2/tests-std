use crate::DiagnosticKind;

/// Quote a whole DSL field (or one raw CSV physical line).
/// Normal fields cannot contain CR/LF; raw carries those bytes explicitly.
pub fn quote_value(value: &str) -> String {
    let mut output = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            _ => output.push(ch),
        }
    }
    output.push('"');
    output
}

#[derive(Clone, Copy)]
pub(crate) enum Notation {
    Token,
    Command,
    Params,
    Description,
}

/// Only syntax-sensitive values need whole-value quoting. Never trims a value.
pub(crate) fn encode(value: &str, notation: Notation) -> String {
    let quote = value.is_empty()
        || value.starts_with('"')
        || value.starts_with(' ')
        || value.ends_with(' ')
        || match notation {
            Notation::Token => value.contains([' ', '|']),
            Notation::Command => value.contains([' ', '|']) || value.starts_with(['#', '\t']),
            Notation::Params => value.contains('|') || value.starts_with('@'),
            Notation::Description => false,
        };
    if quote {
        quote_value(value)
    } else {
        value.to_owned()
    }
}

pub(crate) type SyntaxResult<T> = Result<T, (DiagnosticKind, usize)>;

pub(crate) struct Cursor<'a> {
    pub text: &'a str,
    pub at: usize,
}

impl<'a> Cursor<'a> {
    pub fn new(text: &'a str, at: usize) -> Self {
        Self { text, at }
    }

    pub fn rest(&self) -> &'a str {
        &self.text[self.at..]
    }

    pub fn spaces(&mut self) -> bool {
        let before = self.at;
        while self.rest().starts_with(' ') {
            self.at += 1;
        }
        before != self.at
    }

    pub fn end(&mut self) -> SyntaxResult<()> {
        self.spaces();
        if self.rest().is_empty() {
            Ok(())
        } else {
            Err((DiagnosticKind::UnexpectedText, self.at))
        }
    }

    pub fn token(&mut self, missing: DiagnosticKind) -> SyntaxResult<String> {
        if self.rest().is_empty() || self.rest().starts_with('|') {
            return Err((missing, self.at));
        }
        let start = self.at;
        let value = if self.rest().starts_with('"') {
            self.quoted()?
        } else {
            let len = self.rest().find([' ', '|']).unwrap_or(self.rest().len());
            self.at += len;
            self.text[start..self.at].to_owned()
        };
        if !self.rest().is_empty() && !self.rest().starts_with([' ', '|']) {
            return Err((DiagnosticKind::ExpectedSeparator, self.at));
        }
        check_cell(&value, start)?;
        Ok(value)
    }

    /// Params ends at the first bare |. Description consumes the rest.
    pub fn field(&mut self, params: bool) -> SyntaxResult<String> {
        self.spaces();
        let start = self.at;
        let value = if self.rest().starts_with('"') {
            let value = self.quoted()?;
            self.spaces();
            if !self.rest().is_empty() && !(params && self.rest().starts_with('|')) {
                return Err((DiagnosticKind::UnexpectedText, self.at));
            }
            value
        } else {
            let len = if params {
                self.rest().find('|').unwrap_or(self.rest().len())
            } else {
                self.rest().len()
            };
            self.at += len;
            self.text[start..self.at].trim_end_matches(' ').to_owned()
        };
        check_cell(&value, start)?;
        Ok(value)
    }

    pub fn quoted(&mut self) -> SyntaxResult<String> {
        let start = self.at;
        self.at += 1; // caller observed ASCII quote
        let mut value = String::new();
        while let Some(ch) = self.rest().chars().next() {
            self.at += ch.len_utf8();
            match ch {
                '"' => return Ok(value),
                '\\' => {
                    let escape_at = self.at - 1;
                    let Some(escaped) = self.rest().chars().next() else {
                        return Err((DiagnosticKind::InvalidEscape, escape_at));
                    };
                    self.at += escaped.len_utf8();
                    value.push(match escaped {
                        '"' => '"',
                        '\\' => '\\',
                        'n' => '\n',
                        'r' => '\r',
                        't' => '\t',
                        _ => return Err((DiagnosticKind::InvalidEscape, escape_at)),
                    });
                }
                _ => value.push(ch),
            }
        }
        Err((DiagnosticKind::UnterminatedQuote, start))
    }
}

fn check_cell(value: &str, start: usize) -> SyntaxResult<()> {
    if value.contains(['\r', '\n']) {
        Err((DiagnosticKind::CellLineBreak, start))
    } else {
        Ok(())
    }
}
