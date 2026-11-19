//! All forms and structural operations reduce to exact UTF-8 source patches.
use std::{
    collections::{HashMap, HashSet},
    ops::Range,
};

use crate::{Document, Edit, EditError, LineEnding, LineId, LinePosition, form};

pub(crate) struct Patch {
    pub range: Range<usize>,
    pub text: String,
}

pub(crate) fn apply_one(
    doc: &Document,
    edit: &Edit,
    next_id: &mut Option<usize>,
    touched: &mut HashSet<LineId>,
) -> Result<Option<Document>, EditError> {
    match edit {
        Edit::Replace { range, text } => {
            let result = replace(
                doc,
                vec![Patch {
                    range: range.clone(),
                    text: text.clone(),
                }],
                true,
                None,
                None,
                next_id,
            )?;
            if result.is_some() {
                for (line, id) in doc.lines.iter().zip(&doc.ids) {
                    if line.full.start < range.end && line.full.end > range.start
                        || (range.is_empty()
                            && line.full.start < range.start
                            && line.full.end > range.start)
                    {
                        touched.insert(*id);
                    }
                }
            }
            Ok(result)
        }
        Edit::SetField { line, field, value } => {
            let patch = form::field_patch(doc, *line, *field, value)?;
            apply_form(doc, *line, patch, next_id, touched)
        }
        Edit::SetWindow { line, value } => {
            let patch = form::window_patch(doc, *line, value.as_deref())?;
            apply_form(doc, *line, patch, next_id, touched)
        }
        Edit::InsertLine {
            at,
            value,
            separator,
        } => {
            let separator = separator_text(*separator)?;
            let at = position(doc, *at)?;
            let text = format!(
                "{}{}{separator}",
                boundary_prefix(doc, at, separator),
                form::new_line(value)?
            );
            replace(
                doc,
                vec![Patch {
                    range: at..at,
                    text,
                }],
                false,
                None,
                Some(doc.lines.len() + 1),
                next_id,
            )
        }
        Edit::DeleteLine { line } => {
            let range = doc
                .line(*line)
                .ok_or(EditError::MissingLine(*line))?
                .full
                .clone();
            touched.insert(*line);
            replace(
                doc,
                vec![Patch {
                    range,
                    text: String::new(),
                }],
                false,
                None,
                Some(doc.lines.len() - 1),
                next_id,
            )
        }
        Edit::DuplicateLine {
            line,
            at,
            separator,
        }
        | Edit::MoveLine {
            line,
            at,
            separator,
        } => {
            let separator = separator_text(*separator)?;
            let old = doc.line(*line).ok_or(EditError::MissingLine(*line))?;
            let at = position(doc, *at)?;
            let moving = matches!(edit, Edit::MoveLine { .. });
            if moving && (at == old.full.start || at == old.full.end) {
                return Ok(None);
            }
            let prefix = boundary_prefix(doc, at, separator);
            let mut text = format!("{prefix}{}", &doc.source()[old.full.clone()]);
            if old.ending == LineEnding::None && at < doc.source().len() {
                text.push_str(separator);
            }
            let mut patches = vec![Patch {
                range: at..at,
                text,
            }];
            let forced = if moving {
                touched.insert(*line);
                patches.push(Patch {
                    range: old.full.clone(),
                    text: String::new(),
                });
                Some((
                    *line,
                    if at > old.full.end {
                        at - old.full.len()
                    } else {
                        at
                    } + prefix.len(),
                ))
            } else {
                None
            };
            replace(
                doc,
                patches,
                false,
                forced,
                Some(doc.lines.len() + usize::from(!moving)),
                next_id,
            )
        }
    }
}

fn apply_form(
    doc: &Document,
    id: LineId,
    patch: Option<Patch>,
    next_id: &mut Option<usize>,
    touched: &mut HashSet<LineId>,
) -> Result<Option<Document>, EditError> {
    let Some(patch) = patch else {
        return Ok(None);
    };
    touched.insert(id);
    replace(doc, vec![patch], true, None, Some(doc.lines.len()), next_id)
}

fn separator_text(ending: LineEnding) -> Result<&'static str, EditError> {
    match ending {
        LineEnding::Lf => Ok("\n"),
        LineEnding::CrLf => Ok("\r\n"),
        _ => Err(EditError::InvalidSeparator(ending)),
    }
}
fn position(doc: &Document, at: LinePosition) -> Result<usize, EditError> {
    match at {
        LinePosition::Before(id) => doc
            .line(id)
            .map(|line| line.full.start)
            .ok_or(EditError::MissingLine(id)),
        LinePosition::After(id) => doc
            .line(id)
            .map(|line| line.full.end)
            .ok_or(EditError::MissingLine(id)),
        LinePosition::End => Ok(doc.source().len()),
    }
}
fn boundary_prefix<'a>(doc: &Document, at: usize, separator: &'a str) -> &'a str {
    if at == doc.source().len()
        && doc
            .lines
            .last()
            .is_some_and(|line| line.ending == LineEnding::None)
    {
        separator
    } else {
        ""
    }
}

fn replace(
    doc: &Document,
    mut patches: Vec<Patch>,
    inherit: bool,
    forced: Option<(LineId, usize)>,
    line_count: Option<usize>,
    next_id: &mut Option<usize>,
) -> Result<Option<Document>, EditError> {
    patches.sort_by_key(|patch| (patch.range.start, patch.range.end));
    let mut source = String::new();
    let mut cursor = 0;
    for patch in &patches {
        if patch.range.start < cursor || doc.source().get(patch.range.clone()).is_none() {
            return Err(EditError::InvalidRange(patch.range.clone()));
        }
        source.push_str(&doc.source()[cursor..patch.range.start]);
        source.push_str(&patch.text);
        cursor = patch.range.end;
    }
    source.push_str(&doc.source()[cursor..]);
    if source == doc.source() && forced.is_none() {
        return Ok(None);
    }
    let mut result = Document::from_text(&source);
    if line_count.is_some_and(|count| result.lines.len() != count || result.bom != doc.bom) {
        return Err(EditError::BoundaryCollision);
    }
    let mut ids = vec![None; result.lines.len()];
    let spans: HashMap<_, _> = result
        .lines
        .iter()
        .enumerate()
        .map(|(i, line)| ((line.content.start, line.content.end), i))
        .collect();
    let mut used = HashSet::new();
    if let Some((id, start)) = forced {
        let index = result
            .lines
            .iter()
            .position(|line| line.full.start == start)
            .ok_or(EditError::BoundaryCollision)?;
        ids[index] = Some(id);
        used.insert(id);
    }
    for (line, id) in doc.lines.iter().zip(&doc.ids) {
        if used.contains(id) {
            continue;
        }
        let mut offset = 0isize;
        let mut intact = true;
        for patch in &patches {
            if line.full.end <= patch.range.start {
                break;
            }
            if line.full.start >= patch.range.end {
                offset += patch.text.len() as isize - patch.range.len() as isize;
            } else {
                intact = false;
                break;
            }
        }
        if intact {
            let start = line.content.start.checked_add_signed(offset);
            let end = line.content.end.checked_add_signed(offset);
            if let (Some(start), Some(end)) = (start, end)
                && let Some(&index) = spans.get(&(start, end))
                && ids[index].is_none()
            {
                ids[index] = Some(*id);
                used.insert(*id);
            }
        }
    }
    if inherit {
        let mut offset = 0isize;
        for patch in &patches {
            let start = patch
                .range
                .start
                .checked_add_signed(offset)
                .ok_or_else(|| EditError::InvalidRange(patch.range.clone()))?;
            let end = start + patch.text.len();
            let old = doc.lines.iter().zip(&doc.ids).find(|(line, id)| {
                !used.contains(id)
                    && !(patch.text.is_empty()
                        && patch.range.start <= line.full.start
                        && patch.range.end >= line.full.end)
                    && line.full.start <= patch.range.end
                    && (line.full.end > patch.range.start
                        || (line.ending == LineEnding::None && line.full.end == patch.range.start))
            });
            let new = result.lines.iter().enumerate().find(|(index, line)| {
                ids[*index].is_none()
                    && if start == end {
                        line.full.start <= start
                            && line.full.end > start
                            && (line.full.start < start
                                || old.is_some_and(|(old, _)| old.full.end > patch.range.end))
                    } else {
                        line.full.start < end && line.full.end > start
                    }
            });
            if let (Some((_, id)), Some((index, _))) = (old, new) {
                ids[index] = Some(*id);
                used.insert(*id);
            }
            offset += patch.text.len() as isize - patch.range.len() as isize;
        }
    }
    let mut assigned = Vec::with_capacity(ids.len());
    for id in ids {
        assigned.push(match id {
            Some(id) => id,
            None => {
                let id = next_id.ok_or(EditError::IdentityExhausted)?;
                *next_id = id.checked_add(1);
                LineId(id)
            }
        });
    }
    result.assign_ids(assigned);
    Ok(Some(result))
}
