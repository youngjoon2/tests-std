//! The quick fixes of the findings that have one (contract 22, design 6.2, 6.3, 6.5 and 6.9,
//! `hbs_script.md` 24): one fix per finding, as patches for the snapshot it was given.

use hbs_schema::Diagnostic;
use hbs_text::{ByteRange, Line, Patch, TextDocument};

use crate::kind::ScriptKind;
use crate::lines::{Shape, entries, indentation, shape};
use crate::node::Script;
use crate::scan::Scan;

/// Why a diagnostic has no fix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FixRefusal {
    /// The kind has no fix, or the fix does not apply to these bytes.
    NoFix,
    /// The diagnostic is not one of this script of this document.
    NotOfThisDocument,
}

/// The one fix of a diagnostic of this crate, as patches (`hbs_script.md` 24).
///
/// `script` is the script of `document`, and the diagnostic must be one of its diagnostics
/// (`NotOfThisDocument` otherwise). The kinds with a fix are `tab-in-indent`, `tab-in-line`,
/// `space-not-ascii`, `quote-not-ascii`, `unit-not-ascii` and `window-not-attached`; every
/// other kind is `NoFix`. The patches are in document order.
pub fn quick_fix(
    document: &TextDocument,
    script: &Script,
    diagnostic: &Diagnostic,
) -> Result<Vec<Patch>, FixRefusal> {
    if !script.diagnostics.contains(diagnostic) || document.text(diagnostic.range).is_none() {
        return Err(FixRefusal::NotOfThisDocument);
    }
    let unit = script.indent_unit.unwrap_or(2);
    let line = || {
        let lines = document.lines();
        let at = lines.partition_point(|line| line.range.start <= diagnostic.range.start);
        at.checked_sub(1)
            .and_then(|at| lines.get(at))
            .ok_or(FixRefusal::NotOfThisDocument)
    };
    let patches = match diagnostic.kind.0 {
        name if name == ScriptKind::TabInIndent.as_str() => tabs_at_line_heads(document, unit),
        name if name == ScriptKind::TabInLine.as_str() => {
            letters_outside_quotes(document, line()?, |letter| (letter == '\t').then_some(" "))
        }
        name if name == ScriptKind::SpaceNotAscii.as_str() => {
            letters_outside_quotes(document, line()?, |letter| {
                matches!(letter, '\u{a0}' | '\u{3000}').then_some(" ")
            })
        }
        name if name == ScriptKind::QuoteNotAscii.as_str() => curly_quotes(document, line()?),
        name if name == ScriptKind::UnitNotAscii.as_str() => unit_letters(document, diagnostic)?,
        name if name == ScriptKind::WindowNotAttached.as_str() => {
            window_one_level_deeper(document, script, line()?, unit)
        }
        _ => return Err(FixRefusal::NoFix),
    };
    if patches.is_empty() {
        return Err(FixRefusal::NoFix);
    }
    Ok(patches)
}

/// Every tab in the indentation of every line of the file becomes one unit of spaces (the
/// batch fix of design 6.2).
fn tabs_at_line_heads(document: &TextDocument, unit: usize) -> Vec<Patch> {
    let source = document.as_str();
    let spaces = " ".repeat(unit);
    let mut patches = Vec::new();
    for line in document.lines() {
        let head = indentation(document, line);
        for (offset, byte) in source.as_bytes()[head.start..head.end].iter().enumerate() {
            if *byte == b'\t' {
                let at = head.start + offset;
                patches.push(Patch {
                    range: ByteRange {
                        start: at,
                        end: at + 1,
                    },
                    text: spaces.clone(),
                });
            }
        }
    }
    patches
}

/// The letters of one line outside its quoted stretches, its title and its comment that
/// `replace` gives a replacement for, each replaced. A title line has none: its title runs to
/// the end of the line. Where a letter stands is decided on the line as it is, so a pair of
/// curly quotes is replaced together.
fn letters_outside_quotes(
    document: &TextDocument,
    line: &Line,
    replace: impl Fn(char) -> Option<&'static str>,
) -> Vec<Patch> {
    let source = document.as_str();
    let start = indentation(document, line).end;
    let end = line.content.end;
    let first_word = source[start..end].split(' ').next().unwrap_or_default();
    if matches!(first_word, "test" | "about" | "step") {
        return Vec::new();
    }
    let scan = Scan::read(source, start, end, true);
    let mut patches = Vec::new();
    for token in &scan.tokens {
        let quoted = scan.quoted_in(*token);
        for (offset, letter) in source[token.start..token.end].char_indices() {
            let at = token.start + offset;
            if quoted
                .iter()
                .any(|stretch| stretch.range.start <= at && at < stretch.range.end)
            {
                continue;
            }
            if let Some(text) = replace(letter) {
                patches.push(Patch {
                    range: ByteRange {
                        start: at,
                        end: at + letter.len_utf8(),
                    },
                    text: text.to_owned(),
                });
            }
        }
    }
    patches
}

/// The curly quotes of one line that open or close a quoted stretch, each made the ASCII
/// quote it stands for. The line is read as if every curly quote were that ASCII quote, so a
/// pair changes together and a `#` between the two is a letter of the stretch, not the start
/// of a comment: `text=“BOOT # OK”` becomes `text="BOOT # OK"`. Inside a stretch that an
/// ASCII quote opened, a curly quote is a letter and stays. A title line has none.
fn curly_quotes(document: &TextDocument, line: &Line) -> Vec<Patch> {
    #[derive(Clone, Copy)]
    enum At {
        Code,
        /// In a stretch; `curly` when a curly quote opened it.
        Double {
            curly: bool,
        },
        Single {
            curly: bool,
        },
    }
    let source = document.as_str();
    let start = indentation(document, line).end;
    let end = line.content.end;
    let first_word = source[start..end].split(' ').next().unwrap_or_default();
    if matches!(first_word, "test" | "about" | "step") {
        return Vec::new();
    }
    let mut patches = Vec::new();
    let mut at = At::Code;
    let mut token_start = true;
    let mut letters = source[start..end].char_indices().peekable();
    while let Some((offset, letter)) = letters.next() {
        let ascii = match letter {
            '\u{201c}' | '\u{201d}' => Some("\""),
            '\u{2018}' | '\u{2019}' => Some("'"),
            _ => None,
        };
        let mut change = |text: &str| {
            let from = start + offset;
            patches.push(Patch {
                range: ByteRange {
                    start: from,
                    end: from + letter.len_utf8(),
                },
                text: text.to_owned(),
            });
        };
        at = match (at, letter, ascii) {
            (At::Code, ' ', _) => At::Code,
            (At::Code, '#', _) if token_start => break,
            (At::Code, '"', _) => At::Double { curly: false },
            (At::Code, '\'', _) => At::Single { curly: false },
            (At::Code, _, Some(text)) => {
                change(text);
                if text == "\"" {
                    At::Double { curly: true }
                } else {
                    At::Single { curly: true }
                }
            }
            (At::Double { .. }, '\\', _) => {
                letters.next();
                at
            }
            (At::Double { .. }, '"', _) => At::Code,
            (At::Double { curly: true }, _, Some("\"")) => {
                change("\"");
                At::Code
            }
            (At::Single { .. }, '\'', _) => {
                if letters.next_if(|&(_, next)| next == '\'').is_some() {
                    at
                } else {
                    At::Code
                }
            }
            (At::Single { curly: true }, _, Some("'")) => {
                change("'");
                At::Code
            }
            _ => at,
        };
        token_start = matches!(at, At::Code) && letter == ' ';
    }
    patches
}

/// The ASCII spelling of one letter of a unit outside ASCII: `µ` and `μ` as `u`, `Ω` and
/// `Ω` as `ohm`, `℃` as `degC`, the Kelvin sign as `K`, the full-width `％` as `%`, and the
/// squared unit letters of the input methods (`㎃`, `㎷`, `㎳`, `㎑`, ...) that spell a unit
/// of the product table of design 6.3 (`hbs_script.md` 24).
fn unit_letter(letter: char) -> Option<&'static str> {
    const SPELLED: [(char, &str); 24] = [
        ('\u{b5}', "u"),
        ('\u{3bc}', "u"),
        ('\u{2126}', "ohm"),
        ('\u{3a9}', "ohm"),
        ('\u{2103}', "degC"),
        ('\u{212a}', "K"),
        ('\u{ff05}', "%"),
        ('\u{3382}', "uA"),
        ('\u{3383}', "mA"),
        ('\u{3386}', "MB"),
        ('\u{3390}', "Hz"),
        ('\u{3391}', "kHz"),
        ('\u{3392}', "MHz"),
        ('\u{3393}', "GHz"),
        ('\u{33b1}', "ns"),
        ('\u{33b2}', "us"),
        ('\u{33b3}', "ms"),
        ('\u{33b6}', "uV"),
        ('\u{33b7}', "mV"),
        ('\u{33b8}', "kV"),
        ('\u{33bd}', "mW"),
        ('\u{33be}', "kW"),
        ('\u{33c0}', "kohm"),
        ('\u{33c1}', "Mohm"),
    ];
    SPELLED
        .iter()
        .find(|(of, _)| *of == letter)
        .map(|(_, spelled)| *spelled)
}

/// The unit of the finding with its letters outside ASCII spelled in ASCII: the letters of
/// [`unit_letter`], a full-width Latin letter as its ASCII letter, and `°C` as `degC`. Any
/// other letter outside ASCII has no fix.
fn unit_letters(
    document: &TextDocument,
    diagnostic: &Diagnostic,
) -> Result<Vec<Patch>, FixRefusal> {
    let written = document
        .text(diagnostic.range)
        .ok_or(FixRefusal::NotOfThisDocument)?;
    let mut text = String::with_capacity(written.len());
    let mut letters = written.chars().peekable();
    while let Some(letter) = letters.next() {
        let full_width = matches!(letter, '\u{ff21}'..='\u{ff3a}' | '\u{ff41}'..='\u{ff5a}');
        if letter.is_ascii() {
            text.push(letter);
        } else if letter == '\u{b0}'
            && letters
                .next_if(|&next| matches!(next, 'C' | '\u{ff23}'))
                .is_some()
        {
            text.push_str("degC");
        } else if full_width {
            let ascii = char::from_u32(u32::from(letter) - 0xfee0).ok_or(FixRefusal::NoFix)?;
            text.push(ascii);
        } else {
            text.push_str(unit_letter(letter).ok_or(FixRefusal::NoFix)?);
        }
    }
    Ok(vec![Patch {
        range: diagnostic.range,
        text,
    }])
}

/// One unit of spaces in front of the `within` line of the finding and of every line of its
/// subtree that is not blank (design 6.5 and 6.9).
fn window_one_level_deeper(
    document: &TextDocument,
    script: &Script,
    line: &Line,
    unit: usize,
) -> Vec<Patch> {
    let all = entries(script, document);
    let Some(entry) = all.iter().position(|entry| entry.node.line == line.id) else {
        return Vec::new();
    };
    let lines = document.lines();
    let (Some(first), Some(last)) = (all[entry].line, all[all[entry].last].line) else {
        return Vec::new();
    };
    let spaces = " ".repeat(unit);
    lines
        .iter()
        .take(last + 1)
        .skip(first)
        .filter(|line| shape(document, line) != Shape::Blank)
        .map(|line| Patch {
            range: ByteRange {
                start: line.content.start,
                end: line.content.start,
            },
            text: spaces.clone(),
        })
        .collect()
}
