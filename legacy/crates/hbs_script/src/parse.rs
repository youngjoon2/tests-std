use crate::value::{Cursor, SyntaxResult};
use crate::{Diagnostic, DiagnosticKind as Kind, Document, Line, LineEnding, LineKind};

#[derive(Default)]
struct Context {
    tc: Option<usize>,
    slot: Option<usize>,
}

pub(crate) fn parse(source: &str) -> Document {
    let bom = source.starts_with('\u{feff}');
    let mut doc = Document {
        source: source.to_owned(),
        bom,
        lines: Vec::new(),
        diagnostics: Vec::new(),
        ids: Vec::new(),
        id_index: std::collections::HashMap::new(),
    };
    let mut at = if bom { 3 } else { 0 };
    let mut context = Context::default();
    while at < source.len() {
        let start = at;
        let length = source[at..].find(['\r', '\n']).unwrap_or(source.len() - at);
        let end = start + length;
        let (ending, width) = if source[end..].starts_with("\r\n") {
            (LineEnding::CrLf, 2)
        } else if source[end..].starts_with('\r') {
            (LineEnding::Cr, 1)
        } else if source[end..].starts_with('\n') {
            (LineEnding::Lf, 1)
        } else {
            (LineEnding::None, 0)
        };
        at = end + width;
        let number = doc.lines.len() + 1;
        let kind = match parse_line(&source[start..end], number, &mut context) {
            Ok(kind) => kind,
            Err((kind, offset)) => {
                doc.diagnostics
                    .push(diagnostic(source, start..end, number, kind, offset));
                LineKind::Invalid
            }
        };
        doc.lines.push(Line {
            number,
            content: start..end,
            full: start..at,
            ending,
            kind,
        });
    }
    check_raw_boundaries(&mut doc);
    doc.diagnostics
        .sort_by_key(|error| (error.line, error.column));
    doc.assign_ids((0..doc.lines.len()).map(crate::LineId).collect());
    doc
}

fn diagnostic(
    source: &str,
    range: std::ops::Range<usize>,
    line: usize,
    kind: Kind,
    offset: usize,
) -> Diagnostic {
    let text = &source[range.clone()];
    Diagnostic {
        kind,
        line,
        column: text[..offset].chars().count() + 1,
        byte_offset: range.start + offset,
        original: text.to_owned(),
    }
}

fn parse_line(text: &str, line: usize, context: &mut Context) -> SyntaxResult<LineKind> {
    if text.chars().all(|ch| matches!(ch, ' ' | '\t')) {
        return Ok(LineKind::Blank);
    }
    let indent = text.len() - text.trim_start_matches(' ').len();
    if text[indent..].starts_with('\t') {
        *context = Context::default();
        return Err((Kind::InvalidIndentation, indent));
    }
    let body = &text[indent..];
    if body.starts_with('#') {
        return Ok(LineKind::Comment {
            text: body.to_owned(),
        });
    }
    if indent == 0 && keyword(body, "raw") {
        return parse_raw(text);
    }
    match indent {
        0 => {
            *context = Context::default();
            if !keyword(body, "tc") {
                return Err((Kind::UnknownHeading, 0));
            }
            let mut cursor = Cursor::new(text, 2);
            cursor.spaces();
            let number = cursor.token(Kind::MissingTcNumber)?;
            cursor.end()?;
            context.tc = Some(line);
            Ok(LineKind::Tc { number })
        }
        2 => {
            context.slot = None;
            if !keyword(body, "slot") {
                return Err((Kind::UnknownHeading, indent));
            }
            let Some(tc_line) = context.tc else {
                return Err((Kind::SlotOutsideTc, indent));
            };
            let mut cursor = Cursor::new(text, indent + 4);
            cursor.spaces();
            let number = cursor.token(Kind::MissingSlotNumber)?;
            cursor.spaces();
            let window = if cursor.rest().is_empty() {
                None
            } else {
                if !keyword(cursor.rest(), "window") {
                    return Err((Kind::UnknownHeading, cursor.at));
                }
                cursor.at += 6;
                cursor.spaces();
                Some(cursor.token(Kind::MissingWindowValue)?)
            };
            cursor.end()?;
            context.slot = Some(line);
            Ok(LineKind::Slot {
                number,
                window,
                tc_line,
            })
        }
        4 => parse_row(text, context),
        _ => {
            *context = Context::default();
            Err((Kind::InvalidIndentation, indent))
        }
    }
}

fn keyword(text: &str, word: &str) -> bool {
    text == word
        || text
            .strip_prefix(word)
            .is_some_and(|tail| tail.starts_with(' '))
}

fn parse_row(text: &str, context: &Context) -> SyntaxResult<LineKind> {
    let (Some(tc_line), Some(slot_line)) = (context.tc, context.slot) else {
        return Err((Kind::RowOutsideSlot, 4));
    };
    let mut cursor = Cursor::new(text, 4);
    let command = cursor.token(Kind::EmptyCommand)?;
    if command.is_empty() {
        return Err((Kind::EmptyCommand, 4));
    }
    cursor.spaces();
    let window = if cursor.rest().starts_with('@') {
        cursor.at += 1;
        // @ and its value are adjacent; @"" explicitly overrides a slot with empty.
        if cursor.rest().starts_with(' ') {
            return Err((Kind::MissingWindowValue, cursor.at));
        }
        Some(cursor.token(Kind::MissingWindowValue)?)
    } else {
        None
    };
    let params = cursor.field(true)?;
    let description = if cursor.rest().starts_with('|') {
        cursor.at += 1;
        cursor.field(false)?
    } else {
        String::new()
    };
    cursor.end()?;
    Ok(LineKind::Row {
        command,
        params,
        window,
        description,
        tc_line,
        slot_line,
    })
}

fn parse_raw(text: &str) -> SyntaxResult<LineKind> {
    let mut cursor = Cursor::new(text, 3);
    cursor.spaces();
    if !cursor.rest().starts_with('"') {
        return Err((Kind::ExpectedRawQuote, cursor.at));
    }
    let start = cursor.at;
    let csv = cursor.quoted()?;
    cursor.end()?;
    if csv.is_empty() {
        return Err((Kind::EmptyRaw, start));
    }
    if let Some(end) = csv.find(['\r', '\n'])
        && !matches!(&csv[end..], "\r\n" | "\r" | "\n")
    {
        return Err((Kind::MultipleRawLines, start));
    }
    Ok(LineKind::Raw { csv })
}

fn check_raw_boundaries(doc: &mut Document) {
    let mut previous_raw: Option<&Line> = None;
    for line in &doc.lines {
        let starts_lf = match &line.kind {
            LineKind::Raw { csv } => csv.starts_with('\n'),
            LineKind::Blank => true,
            LineKind::Row { .. } | LineKind::Comment { .. } => false,
            _ => continue,
        };
        if let Some(previous) = previous_raw
            && let LineKind::Raw { csv } = &previous.kind
        {
            let problem = if !csv.ends_with(['\r', '\n']) {
                Some(Kind::RawWithoutTerminator)
            } else if csv.ends_with('\r') && starts_lf {
                Some(Kind::RawSplitCrLf)
            } else {
                None
            };
            if let Some(kind) = problem {
                doc.diagnostics.push(diagnostic(
                    &doc.source,
                    previous.content.clone(),
                    previous.number,
                    kind,
                    0,
                ));
            }
        }
        previous_raw = matches!(line.kind, LineKind::Raw { .. }).then_some(line);
    }
}
