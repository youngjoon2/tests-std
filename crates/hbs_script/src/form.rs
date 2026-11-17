//! Locate value lexemes with the same cursor as the reader, then patch only them.
use std::ops::Range;

use crate::edit_source::Patch;
use crate::value::{Cursor, Notation, encode};
use crate::{
    DiagnosticKind as Kind, Document, EditError, Field, Line, LineId, LineKind, NewLine,
    quote_value,
};

struct Layout {
    number: Option<Range<usize>>,
    command: Option<Range<usize>>,
    params: Option<Range<usize>>,
    description: Option<Range<usize>>,
    window: Option<Range<usize>>,
    window_at: usize,
}

fn layout(text: &str, kind: &LineKind, id: LineId) -> Result<Layout, EditError> {
    let mut result = Layout {
        number: None,
        command: None,
        params: None,
        description: None,
        window: None,
        window_at: 0,
    };
    let mut cursor = Cursor::new(
        text,
        match kind {
            LineKind::Tc { .. } => 2,
            LineKind::Slot { .. } => 6,
            LineKind::Row { .. } => 4,
            _ => return Err(EditError::InvalidLine(id)),
        },
    );
    cursor.spaces();
    let first = token_range(&mut cursor).map_err(|_| EditError::InvalidLine(id))?;
    result.window_at = first.end;
    match kind {
        LineKind::Tc { .. } => result.number = Some(first),
        LineKind::Slot { window, .. } => {
            result.number = Some(first);
            cursor.spaces();
            if window.is_some() {
                let start = cursor.at;
                cursor.at += 6;
                cursor.spaces();
                token_range(&mut cursor).map_err(|_| EditError::InvalidLine(id))?;
                result.window = Some(start..cursor.at);
            }
        }
        LineKind::Row { window, .. } => {
            result.command = Some(first);
            cursor.spaces();
            if window.is_some() {
                let start = cursor.at;
                cursor.at += 1;
                token_range(&mut cursor).map_err(|_| EditError::InvalidLine(id))?;
                result.window = Some(start..cursor.at);
            }
            cursor.spaces();
            let start = cursor.at;
            cursor.field(true).map_err(|_| EditError::InvalidLine(id))?;
            result.params = Some(start..trimmed_end(text, start, cursor.at));
            if cursor.rest().starts_with('|') {
                cursor.at += 1;
                cursor.spaces();
                let start = cursor.at;
                cursor
                    .field(false)
                    .map_err(|_| EditError::InvalidLine(id))?;
                result.description = Some(start..trimmed_end(text, start, cursor.at));
            }
        }
        _ => {}
    }
    Ok(result)
}

fn trimmed_end(text: &str, start: usize, end: usize) -> usize {
    start + text[start..end].trim_end_matches(' ').len()
}
fn token_range(cursor: &mut Cursor<'_>) -> Result<Range<usize>, (Kind, usize)> {
    let start = cursor.at;
    cursor.token(Kind::UnexpectedText)?;
    Ok(start..cursor.at)
}

pub(crate) fn check_cell(value: &str) -> Result<(), EditError> {
    if value.contains(['\r', '\n']) {
        Err(EditError::CellLineBreak)
    } else {
        Ok(())
    }
}
fn check_command(value: &str) -> Result<(), EditError> {
    check_cell(value)?;
    if value.is_empty() {
        Err(EditError::EmptyCommand)
    } else {
        Ok(())
    }
}

fn absolute(line: &Line, range: Range<usize>, text: String) -> Patch {
    Patch {
        range: line.content.start + range.start..line.content.start + range.end,
        text,
    }
}

pub(crate) fn field_patch(
    doc: &Document,
    id: LineId,
    field: Field,
    value: &str,
) -> Result<Option<Patch>, EditError> {
    let line = doc.line(id).ok_or(EditError::MissingLine(id))?;
    let (old, notation) = match (&line.kind, field) {
        (LineKind::Tc { number } | LineKind::Slot { number, .. }, Field::Number) => {
            (number, Notation::Token)
        }
        (LineKind::Row { command, .. }, Field::Command) => (command, Notation::Command),
        (LineKind::Row { params, .. }, Field::Params) => (params, Notation::Params),
        (LineKind::Row { description, .. }, Field::Description) => {
            (description, Notation::Description)
        }
        _ => return Err(EditError::UnavailableField { line: id, field }),
    };
    check_cell(value)?;
    if field == Field::Command {
        check_command(value)?;
    }
    if old == value {
        return Ok(None);
    }
    let text = &doc.source()[line.content.clone()];
    let layout = layout(text, &line.kind, id)?;
    let range = match field {
        Field::Number => layout.number,
        Field::Command => layout.command,
        Field::Params => layout.params,
        Field::Description => layout.description,
    };
    let encoded = encode(value, notation);
    let (range, replacement) = match range {
        Some(range) if field == Field::Params && range.is_empty() => {
            // An omitted Params may touch the command/window or the bare |.
            (range, format!(" {encoded} "))
        }
        Some(range) => (range, encoded),
        None if field == Field::Description => (text.len()..text.len(), format!(" | {encoded}")),
        None => return Err(EditError::UnavailableField { line: id, field }),
    };
    Ok(Some(absolute(line, range, replacement)))
}

pub(crate) fn window_patch(
    doc: &Document,
    id: LineId,
    value: Option<&str>,
) -> Result<Option<Patch>, EditError> {
    let line = doc.line(id).ok_or(EditError::MissingLine(id))?;
    let (old, prefix) = match &line.kind {
        LineKind::Slot { window, .. } => (window.as_deref(), "window "),
        LineKind::Row { window, .. } => (window.as_deref(), "@"),
        _ => return Err(EditError::UnavailableWindow(id)),
    };
    if let Some(value) = value {
        check_cell(value)?;
    }
    if old == value {
        return Ok(None);
    }
    let text = &doc.source()[line.content.clone()];
    let layout = layout(text, &line.kind, id)?;
    let replacement = value
        .map(|value| format!("{prefix}{}", encode(value, Notation::Token)))
        .unwrap_or_default();
    let (range, replacement) = if let Some(range) = layout.window {
        (range, replacement)
    } else {
        (
            layout.window_at..layout.window_at,
            format!(" {replacement}"),
        )
    };
    Ok(Some(absolute(line, range, replacement)))
}

pub(crate) fn new_line(value: &NewLine) -> Result<String, EditError> {
    let token = |value: &str| -> Result<String, EditError> {
        check_cell(value)?;
        Ok(encode(value, Notation::Token))
    };
    Ok(match value {
        NewLine::Tc { number } => format!("tc {}", token(number)?),
        NewLine::Slot { number, window } => {
            let mut text = format!("  slot {}", token(number)?);
            if let Some(window) = window {
                text.push_str(&format!(" window {}", token(window)?));
            }
            text
        }
        NewLine::Row {
            command,
            params,
            window,
            description,
        } => {
            check_command(command)?;
            check_cell(params)?;
            check_cell(description)?;
            let mut text = format!("    {}", encode(command, Notation::Command));
            if let Some(window) = window {
                text.push_str(&format!(" @{}", token(window)?));
            }
            if !params.is_empty() {
                text.push_str(&format!(" {}", encode(params, Notation::Params)));
            }
            if !description.is_empty() {
                text.push_str(&format!(
                    " | {}",
                    encode(description, Notation::Description)
                ));
            }
            text
        }
        NewLine::Comment { text } => {
            check_cell(text)?;
            if !text.starts_with('#') {
                return Err(EditError::InvalidComment);
            }
            text.clone()
        }
        NewLine::Blank => String::new(),
        NewLine::Raw { csv } => {
            if csv.is_empty() {
                return Err(EditError::InvalidRaw(Kind::EmptyRaw));
            }
            if let Some(end) = csv.find(['\r', '\n'])
                && !matches!(&csv[end..], "\r\n" | "\r" | "\n")
            {
                return Err(EditError::InvalidRaw(Kind::MultipleRawLines));
            }
            format!("raw {}", quote_value(csv))
        }
    })
}
