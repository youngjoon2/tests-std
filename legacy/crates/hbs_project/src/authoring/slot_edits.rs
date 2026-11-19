//! Translate once at the model boundary; all writes remain one source Editor transaction.
use super::*;
use crate::derived::CatalogGeneration;
use crate::slots::{self, *};
use hbs_catalog::Catalog;
use hbs_doc::{Column, RowId};
use hbs_plan::{EditSession, SlotKey, compare_edits};
use hbs_script::{Edit, Field, LineEnding, LineKind, LinePosition, NewLine};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewSourceLine {
    pub line: LineId,
    pub number: usize,
    pub source: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceLineChange {
    pub before: PreviewSourceLine,
    pub after: PreviewSourceLine,
}
#[derive(Debug)]
pub struct AuthoringSlotPreview {
    pub(crate) edits: Vec<Edit>,
    pub(crate) base: SourceStamp,
    changed: Vec<SourceLineChange>,
    inserted: Vec<PreviewSourceLine>,
    removed: Vec<PreviewSourceLine>,
    moved: Vec<SourceLineChange>,
    reparented: Vec<LineId>,
    csv: Arc<[u8]>,
}
impl AuthoringSlotPreview {
    pub fn base(&self) -> &SourceStamp {
        &self.base
    }
    pub fn changed_lines(&self) -> &[SourceLineChange] {
        &self.changed
    }
    pub fn inserted_lines(&self) -> &[PreviewSourceLine] {
        &self.inserted
    }
    pub fn removed_lines(&self) -> &[PreviewSourceLine] {
        &self.removed
    }
    pub fn moved_lines(&self) -> &[SourceLineChange] {
        &self.moved
    }
    pub fn reparented(&self) -> &[LineId] {
        &self.reparented
    }
    pub fn generated_csv(&self) -> &[u8] {
        &self.csv
    }
}
impl From<hbs_script::EditError> for SlotError {
    fn from(error: hbs_script::EditError) -> Self {
        Self::AuthoringEdit(error)
    }
}

fn plan(snapshot: &AuthoringSnapshot) -> Result<&GeneratedPlan, SlotError> {
    snapshot
        .plan
        .as_deref()
        .map_err(|error| SlotError::AuthoringPlan(error.clone()))
}
fn source_id(source: &hbs_script::Document, number: usize) -> Result<LineId, SlotError> {
    source
        .line_id(number)
        .ok_or(SlotError::SourceCorrespondence)
}
fn row_line(snapshot: &AuthoringSnapshot, row: RowId) -> Result<LineId, SlotError> {
    let plan = plan(snapshot)?;
    let row = plan
        .document
        .row(row)
        .ok_or(hbs_doc::EditError::MissingRow(row))?;
    plan.source_lines
        .get(row.line - 1)
        .copied()
        .flatten()
        .ok_or(SlotError::SourceCorrespondence)
}
fn at_slot(
    snapshot: &AuthoringSnapshot,
    slot: SlotKey,
    at: SlotPosition,
) -> Result<LinePosition, SlotError> {
    let rows = slots::slot_rows(&plan(snapshot)?.document, slot)?;
    match at {
        SlotPosition::Before(row) if rows.contains(&row) => {
            Ok(LinePosition::Before(row_line(snapshot, row)?))
        }
        SlotPosition::Before(row) => Err(SlotError::RowOutsideSlot { row, slot }),
        SlotPosition::End => Ok(LinePosition::After(row_line(
            snapshot,
            *rows.last().ok_or(SlotError::MissingSlot(slot))?,
        )?)),
    }
}
fn at_document(
    snapshot: &AuthoringSnapshot,
    at: DocumentPosition,
) -> Result<LinePosition, SlotError> {
    Ok(match at {
        DocumentPosition::Before(row) => LinePosition::Before(row_line(snapshot, row)?),
        DocumentPosition::After(row) => LinePosition::After(row_line(snapshot, row)?),
        DocumentPosition::End => LinePosition::End,
    })
}
fn boundary(source: &hbs_script::Document, at: LinePosition) -> Result<usize, SlotError> {
    match at {
        LinePosition::Before(line) => source.line_number(line).map(|n| n - 1),
        LinePosition::After(line) => source.line_number(line),
        LinePosition::End => Some(source.lines().len()),
    }
    .ok_or(SlotError::SourceCorrespondence)
}
fn separator(
    source: &hbs_script::Document,
    at: LinePosition,
    choice: Option<Newline>,
) -> Result<LineEnding, SlotError> {
    let boundary = boundary(source, at)?;
    for line in [
        boundary.checked_sub(1).and_then(|i| source.lines().get(i)),
        source.lines().get(boundary),
    ]
    .into_iter()
    .flatten()
    {
        match line.ending {
            LineEnding::None => {}
            LineEnding::Lf | LineEnding::CrLf => return Ok(line.ending),
            ending => return Err(hbs_script::EditError::InvalidSeparator(ending).into()),
        }
    }
    match choice {
        Some(Newline::Lf) => Ok(LineEnding::Lf),
        Some(Newline::CrLf) => Ok(LineEnding::CrLf),
        None => Err(SlotError::NewlineRequired),
    }
}
fn ending(ending: LineEnding) -> &'static str {
    match ending {
        LineEnding::Lf => "\n",
        LineEnding::CrLf => "\r\n",
        LineEnding::Cr => "\r",
        LineEnding::None => "",
    }
}
fn headers(source: &hbs_script::Document, line: LineId) -> Result<(usize, usize), SlotError> {
    match &source
        .line(line)
        .ok_or(SlotError::SourceCorrespondence)?
        .kind
    {
        LineKind::Row {
            tc_line, slot_line, ..
        } => Ok((*tc_line, *slot_line)),
        _ => Err(hbs_script::EditError::UnavailableField {
            line,
            field: Field::Number,
        }
        .into()),
    }
}
fn header_values(
    source: &hbs_script::Document,
    tc: usize,
    slot: usize,
) -> Result<(String, String, Option<String>), SlotError> {
    match (&source.lines()[tc - 1].kind, &source.lines()[slot - 1].kind) {
        (LineKind::Tc { number: tc }, LineKind::Slot { number, window, .. }) => {
            Ok((tc.clone(), number.clone(), window.clone()))
        }
        _ => Err(SlotError::SourceCorrespondence),
    }
}
fn heading_text(tc: &str, slot: &str, window: Option<&str>, separator: LineEnding) -> String {
    let eol = ending(separator);
    let window = window
        .map(|value| format!(" window {}", hbs_script::quote_value(value)))
        .unwrap_or_default();
    format!(
        "tc {}{eol}  slot {}{window}{eol}",
        hbs_script::quote_value(tc),
        hbs_script::quote_value(slot)
    )
}
fn insert_text(
    source: &hbs_script::Document,
    at: LinePosition,
    mut text: String,
    separator: LineEnding,
) -> Result<Edit, SlotError> {
    let index = boundary(source, at)?;
    let offset = source
        .lines()
        .get(index)
        .map_or(source.as_bytes().len(), |line| line.full.start);
    if index == source.lines().len()
        && source
            .lines()
            .last()
            .is_some_and(|line| line.ending == LineEnding::None)
    {
        text.insert_str(0, ending(separator));
    }
    Ok(Edit::Replace {
        range: offset..offset,
        text,
    })
}

// A raw payload remains raw; the existing CSV editor owns its field/Params notation.
fn raw_edit(
    snapshot: &AuthoringSnapshot,
    row: RowId,
    command: &SlotCommand,
) -> Result<Edit, SlotError> {
    let generated = plan(snapshot)?;
    let mut editor = hbs_doc::Editor::new(generated.document.as_ref().clone());
    editor.apply(&slots::translate(&generated.document, command)?)?;
    let changed = editor
        .document()
        .row(row)
        .ok_or(SlotError::SourceCorrespondence)?;
    let csv = &editor.document().source()
        [changed.span.start..editor.document().lines()[changed.line - 1].span.end];
    let line = snapshot
        .source
        .line(row_line(snapshot, row)?)
        .ok_or(SlotError::SourceCorrespondence)?;
    Ok(Edit::Replace {
        range: line.content.clone(),
        text: format!("raw {}", hbs_script::quote_value(csv)),
    })
}

fn slot_headings(snapshot: &AuthoringSnapshot, slot: SlotKey) -> Result<Vec<usize>, SlotError> {
    let mut result = Vec::new();
    let tc = slot.tc.to_string();
    let sequence = slot.sequence.to_string();
    for line in snapshot.source.lines() {
        if let LineKind::Slot {
            number, tc_line, ..
        } = &line.kind
            && *number == sequence
            && matches!(&snapshot.source.lines()[tc_line - 1].kind, LineKind::Tc { number } if *number == tc)
        {
            result.push(line.number);
        }
    }
    if result.is_empty() {
        Err(SlotError::MissingSlot(slot))
    } else {
        Ok(result)
    }
}
fn tc_headings(snapshot: &AuthoringSnapshot, tc: u64) -> Result<Vec<usize>, SlotError> {
    let number = tc.to_string();
    let result: Vec<_> = snapshot
        .source
        .lines()
        .iter()
        .filter(|line| matches!(&line.kind, LineKind::Tc { number: n } if *n == number))
        .map(|line| line.number)
        .collect();
    if result.is_empty() {
        Err(SlotError::MissingTestCase(tc))
    } else {
        Ok(result)
    }
}
fn block_end(source: &hbs_script::Document, first: usize, tc: bool) -> usize {
    source
        .lines()
        .iter()
        .skip(first)
        .find(|line| {
            matches!(line.kind, LineKind::Tc { .. })
                || (!tc && matches!(line.kind, LineKind::Slot { .. }))
        })
        .map_or(source.lines().len(), |line| line.number - 1)
}

fn translate(snapshot: &AuthoringSnapshot, command: &SlotCommand) -> Result<Vec<Edit>, SlotError> {
    let source = &snapshot.source;
    let generated = plan(snapshot)?;
    let mut edits = Vec::new();
    match command {
        SlotCommand::SetRow { row, field, value } => {
            let line = row_line(snapshot, *row)?;
            if matches!(
                source.line(line).map(|line| &line.kind),
                Some(LineKind::Raw { .. })
            ) {
                edits.push(raw_edit(snapshot, *row, command)?);
            } else {
                edits.push(match field {
                    RowField::WindowTime => Edit::SetWindow {
                        line,
                        value: Some(value.clone()),
                    },
                    RowField::Command | RowField::Description => Edit::SetField {
                        line,
                        field: if *field == RowField::Command {
                            Field::Command
                        } else {
                            Field::Description
                        },
                        value: value.clone(),
                    },
                });
            }
        }
        SlotCommand::Param { row, .. } => {
            let line = row_line(snapshot, *row)?;
            if matches!(
                source.line(line).map(|line| &line.kind),
                Some(LineKind::Raw { .. })
            ) {
                edits.push(raw_edit(snapshot, *row, command)?);
            } else {
                let mut editor = hbs_doc::Editor::new(generated.document.as_ref().clone());
                editor.apply(&slots::translate(&generated.document, command)?)?;
                let value = editor
                    .document()
                    .row(*row)
                    .and_then(|row| row.cell(Column::Params))
                    .ok_or(SlotError::SourceCorrespondence)?
                    .decoded()
                    .map_err(hbs_doc::EditError::Notation)?;
                edits.push(Edit::SetField {
                    line,
                    field: Field::Params,
                    value: value.to_owned(),
                });
            }
        }
        SlotCommand::SetWindow { slot, value } => {
            for number in slot_headings(snapshot, *slot)? {
                edits.push(Edit::SetWindow {
                    line: source_id(source, number)?,
                    value: Some(value.clone()),
                });
            }
        }
        SlotCommand::DeleteRow { row } => edits.push(Edit::DeleteLine {
            line: row_line(snapshot, *row)?,
        }),
        SlotCommand::DuplicateRow { row, newline } => {
            let line = row_line(snapshot, *row)?;
            let at = LinePosition::After(line);
            edits.push(Edit::DuplicateLine {
                line,
                at,
                separator: separator(source, at, *newline)?,
            });
        }
        SlotCommand::InsertRow {
            slot,
            at,
            row,
            newline,
        } => {
            let at = at_slot(snapshot, *slot, *at)?;
            let separator = separator(source, at, *newline)?;
            let value = if row.command.is_empty() {
                let csv = empty_csv_row(
                    &Numbers {
                        tc: slot.tc.to_string(),
                        sequence: slot.sequence.to_string(),
                    },
                    row,
                )?;
                NewLine::Raw { csv }
            } else {
                NewLine::Row {
                    command: row.command.clone(),
                    params: row.params.clone(),
                    window: Some(row.window_time.clone()),
                    description: row.description.clone(),
                }
            };
            edits.push(Edit::InsertLine {
                at,
                value,
                separator,
            });
        }
        SlotCommand::MoveRow {
            slot,
            row,
            at,
            newline,
        } => {
            if !slots::slot_rows(&generated.document, *slot)?.contains(row) {
                return Err(SlotError::RowOutsideSlot {
                    row: *row,
                    slot: *slot,
                });
            }
            let line = row_line(snapshot, *row)?;
            let at = at_slot(snapshot, *slot, *at)?;
            let anchor = match at {
                LinePosition::Before(id) | LinePosition::After(id) => id,
                LinePosition::End => return Err(SlotError::SourceCorrespondence),
            };
            if headers(source, line)?.1 != headers(source, anchor)?.1 {
                return Err(SlotError::DifferentSlotBlock);
            }
            edits.push(Edit::MoveLine {
                line,
                at,
                separator: separator(source, at, *newline)?,
            });
        }
        SlotCommand::Renumber {
            target: NumberTarget::Row(row),
            numbers,
        } => {
            let line = row_line(snapshot, *row)?;
            if matches!(
                source.line(line).map(|line| &line.kind),
                Some(LineKind::Raw { .. })
            ) {
                edits.push(raw_edit(snapshot, *row, command)?);
            } else {
                let (tc, slot) = headers(source, line)?;
                let (old_tc, old_slot, window) = header_values(source, tc, slot)?;
                let new_tc = numbers.tc.as_ref().unwrap_or(&old_tc);
                let new_slot = numbers.sequence.as_ref().unwrap_or(&old_slot);
                if *new_tc != old_tc || *new_slot != old_slot {
                    let before = LinePosition::Before(line);
                    let after = LinePosition::After(line);
                    let sep = separator(source, before, None)?;
                    // Insert in reverse byte order. Both anchors are pre-existing identities.
                    edits.push(insert_text(
                        source,
                        after,
                        heading_text(&old_tc, &old_slot, window.as_deref(), sep),
                        sep,
                    )?);
                    edits.push(insert_text(
                        source,
                        before,
                        heading_text(new_tc, new_slot, window.as_deref(), sep),
                        sep,
                    )?);
                }
            }
        }
        SlotCommand::Renumber { target, numbers } => {
            let headings = match target {
                NumberTarget::Slot(slot) => slot_headings(snapshot, *slot)?,
                NumberTarget::TestCase(tc) => tc_headings(snapshot, *tc)?,
                NumberTarget::Row(_) => return Err(SlotError::SourceCorrespondence),
            };
            if matches!(target, NumberTarget::Slot(_))
                && let Some(new_tc) = &numbers.tc
            {
                // A shared parent TC cannot be renamed for only one of its slots.
                // Isolate each selected block; restore the next sibling's original TC.
                for number in headings.iter().rev() {
                    let LineKind::Slot { tc_line, .. } = source.lines()[number - 1].kind else {
                        return Err(SlotError::SourceCorrespondence);
                    };
                    let LineKind::Tc { number: old_tc } = &source.lines()[tc_line - 1].kind else {
                        return Err(SlotError::SourceCorrespondence);
                    };
                    if old_tc == new_tc {
                        continue;
                    }
                    let before = LinePosition::Before(source_id(source, *number)?);
                    let sep = separator(source, before, None)?;
                    let end = block_end(source, *number, false);
                    if let Some(line) = source.lines().get(end)
                        && matches!(line.kind, LineKind::Slot { .. })
                    {
                        edits.push(insert_text(
                            source,
                            LinePosition::Before(source_id(source, line.number)?),
                            format!("tc {}{}", hbs_script::quote_value(old_tc), ending(sep)),
                            sep,
                        )?);
                    }
                    edits.push(insert_text(
                        source,
                        before,
                        format!("tc {}{}", hbs_script::quote_value(new_tc), ending(sep)),
                        sep,
                    )?);
                }
            }
            for number in headings {
                if let Some(value) = if matches!(target, NumberTarget::TestCase(_)) {
                    &numbers.tc
                } else {
                    &numbers.sequence
                } {
                    edits.push(Edit::SetField {
                        line: source_id(source, number)?,
                        field: Field::Number,
                        value: value.clone(),
                    });
                }
                if matches!(target, NumberTarget::TestCase(_))
                    && let Some(value) = &numbers.sequence
                {
                    for line in source
                        .lines()
                        .iter()
                        .take(block_end(source, number, true))
                        .skip(number)
                    {
                        if matches!(line.kind, LineKind::Slot { .. }) {
                            edits.push(Edit::SetField {
                                line: source_id(source, line.number)?,
                                field: Field::Number,
                                value: value.clone(),
                            });
                        }
                    }
                }
            }
        }
        SlotCommand::DeleteSlot { slot } => {
            delete_blocks(source, &slot_headings(snapshot, *slot)?, false, &mut edits)?
        }
        SlotCommand::DeleteTestCase { tc } => {
            delete_blocks(source, &tc_headings(snapshot, *tc)?, true, &mut edits)?
        }
        SlotCommand::DuplicateSlot {
            slot,
            numbers,
            newline,
        } => {
            duplicate_blocks(
                snapshot,
                &slot_headings(snapshot, *slot)?,
                false,
                numbers,
                *newline,
                &mut edits,
            )?;
        }
        SlotCommand::DuplicateTestCase {
            tc,
            new_tc,
            newline,
        } => {
            duplicate_blocks(
                snapshot,
                &tc_headings(snapshot, *tc)?,
                true,
                &Numbers {
                    tc: new_tc.clone(),
                    sequence: String::new(),
                },
                *newline,
                &mut edits,
            )?;
        }
        SlotCommand::NewSlot {
            numbers,
            at,
            newline,
        }
        | SlotCommand::NewTestCase {
            numbers,
            at,
            newline,
        } => {
            let at = at_document(snapshot, *at)?;
            let sep = separator(source, at, *newline)?;
            let mut text = heading_text(&numbers.tc, &numbers.sequence, None, sep);
            text.push_str(&format!(
                "raw {}{}",
                hbs_script::quote_value(&empty_csv_row(numbers, &NewRow::default())?),
                ending(sep)
            ));
            let index = boundary(source, at)?;
            if let Some(line) = source.lines().get(index)
                && !matches!(line.kind, LineKind::Tc { .. })
            {
                for previous in source.lines()[..index].iter().rev() {
                    match &previous.kind {
                        LineKind::Row {
                            tc_line, slot_line, ..
                        } => {
                            let (tc, slot, window) = header_values(source, *tc_line, *slot_line)?;
                            text.push_str(&heading_text(&tc, &slot, window.as_deref(), sep));
                            break;
                        }
                        LineKind::Slot { tc_line, .. } => {
                            let (tc, slot, window) =
                                header_values(source, *tc_line, previous.number)?;
                            text.push_str(&heading_text(&tc, &slot, window.as_deref(), sep));
                            break;
                        }
                        LineKind::Tc { number } => {
                            text.push_str(&format!(
                                "tc {}{}",
                                hbs_script::quote_value(number),
                                ending(sep)
                            ));
                            break;
                        }
                        _ => {}
                    }
                }
            }
            edits.push(insert_text(source, at, text, sep)?);
        }
    }
    Ok(edits)
}

fn empty_csv_row(numbers: &Numbers, row: &NewRow) -> Result<String, SlotError> {
    let mut editor = hbs_doc::Editor::new(hbs_doc::Document::from_text(
        "TC#,Sequence,Command,Params,WindowTime,Description\n",
    ));
    editor.apply(&[hbs_doc::Edit::InsertRow {
        at: hbs_doc::RowPosition::End,
        values: [
            numbers.tc.clone(),
            numbers.sequence.clone(),
            row.command.clone(),
            row.params.clone(),
            row.window_time.clone(),
            row.description.clone(),
        ],
        separator: hbs_doc::LineEnding::Lf,
    }])?;
    let line = editor
        .document()
        .lines()
        .get(1)
        .ok_or(SlotError::SourceCorrespondence)?;
    Ok(editor.document().source()[line.span.start..line.span.end].to_owned())
}
fn delete_blocks(
    source: &hbs_script::Document,
    headings: &[usize],
    tc: bool,
    edits: &mut Vec<Edit>,
) -> Result<(), SlotError> {
    for first in headings.iter().rev() {
        for number in (*first..=block_end(source, *first, tc)).rev() {
            edits.push(Edit::DeleteLine {
                line: source_id(source, number)?,
            });
        }
    }
    Ok(())
}
fn duplicate_blocks(
    snapshot: &AuthoringSnapshot,
    headings: &[usize],
    tc: bool,
    numbers: &Numbers,
    newline: Option<Newline>,
    edits: &mut Vec<Edit>,
) -> Result<(), SlotError> {
    let source = &snapshot.source;
    let last = *headings.last().ok_or(SlotError::SourceCorrespondence)?;
    let end = block_end(source, last, tc);
    let at = LinePosition::After(source_id(source, end)?);
    let sep = separator(source, at, newline)?;
    let mut copy = hbs_script::Editor::new(source.as_ref().clone());
    let changes = headings
        .iter()
        .map(|number| {
            Ok(Edit::SetField {
                line: source_id(source, *number)?,
                field: Field::Number,
                value: if tc {
                    numbers.tc.clone()
                } else {
                    numbers.sequence.clone()
                },
            })
        })
        .collect::<Result<Vec<_>, SlotError>>()?;
    copy.apply(&changes)?;
    let mut text = String::new();
    for (index, first) in headings.iter().enumerate() {
        if !tc {
            text.push_str(&format!(
                "tc {}{}",
                hbs_script::quote_value(&numbers.tc),
                ending(sep)
            ));
        }
        let end = block_end(source, *first, tc);
        let lines = copy.document().lines();
        text.push_str(
            &copy.document().source()[lines[first - 1].full.start..lines[end - 1].full.end],
        );
        if lines[end - 1].ending == LineEnding::None
            && (index + 1 < headings.len() || end < source.lines().len())
        {
            text.push_str(ending(sep));
        }
    }
    if !tc
        && let Some(line) = source.lines().get(end)
        && let LineKind::Slot { tc_line, .. } = line.kind
        && let LineKind::Tc { number } = &source.lines()[tc_line - 1].kind
    {
        text.push_str(&format!(
            "tc {}{}",
            hbs_script::quote_value(number),
            ending(sep)
        ));
    }
    edits.push(insert_text(source, at, text, sep)?);
    Ok(())
}

fn source_line(
    source: &hbs_script::Document,
    line: &hbs_script::Line,
) -> Result<PreviewSourceLine, SlotError> {
    Ok(PreviewSourceLine {
        line: source_id(source, line.number)?,
        number: line.number,
        source: source.source()[line.full.clone()].to_owned(),
    })
}
fn csv_row(document: &hbs_doc::Document, row: &hbs_doc::Row) -> PreviewRow {
    let line = &document.lines()[row.line - 1];
    PreviewRow {
        id: row.id,
        source: document.source()[line.span.start..line.span.end].to_owned(),
    }
}

/// Apply key-ordered patches to a single CSV edit session. Each surviving changed
/// physical line is its own patch, so Editor never donates one row ID to several rows.
/// Deletion and insertion are separate operations even when they occupy the same gap.
fn reconcile(
    session: &mut EditSession,
    before_keys: &[Option<LineId>],
    after_keys: &[Option<LineId>],
    csv: &hbs_script::GeneratedCsv,
) -> Result<(), SlotError> {
    let document = session.editor().document();
    let before_index: HashMap<_, _> = before_keys
        .iter()
        .enumerate()
        .map(|(i, key)| (*key, i))
        .collect();
    let after_set: HashSet<_> = after_keys.iter().copied().collect();
    let anchors: Vec<_> = after_keys
        .iter()
        .enumerate()
        .filter_map(|(i, key)| before_index.get(key).map(|j| (*j, i)))
        .collect();
    if !anchors.windows(2).all(|pair| pair[0].0 < pair[1].0)
        || before_keys
            .iter()
            .filter(|key| after_set.contains(key))
            .count()
            != anchors.len()
    {
        return Err(SlotError::SourceCorrespondence);
    }
    let target = std::str::from_utf8(&csv.bytes).map_err(|_| SlotError::SourceCorrespondence)?;
    let old_start = |index: usize| {
        document
            .lines()
            .get(index)
            .map_or(document.as_bytes().len(), |line| line.span.start)
    };
    let new_start = |index: usize| {
        csv.map
            .csv_to_source
            .get(index)
            .map_or(csv.bytes.len(), |line| line.bytes.start)
    };
    let mut groups = Vec::<Vec<hbs_doc::Edit>>::new();
    let (mut old, mut new) = (0, 0);
    for (a, b) in anchors
        .into_iter()
        .chain([(before_keys.len(), after_keys.len())])
    {
        let mut gap = Vec::new();
        if old != a {
            gap.push(hbs_doc::Edit::Replace {
                span: hbs_doc::Span {
                    start: old_start(old),
                    end: old_start(a),
                },
                text: String::new(),
            });
        }
        if new != b {
            gap.push(hbs_doc::Edit::Replace {
                span: hbs_doc::Span {
                    start: old_start(old),
                    end: old_start(old),
                },
                text: target[new_start(new)..new_start(b)].to_owned(),
            });
        }
        if !gap.is_empty() {
            groups.push(gap);
        }
        if a < before_keys.len() {
            let span = document.lines()[a].span;
            let target_line = &target[csv.map.csv_to_source[b].bytes.clone()];
            if document.source()[span.start..span.end] != *target_line {
                groups.push(vec![hbs_doc::Edit::Replace {
                    span,
                    text: target_line.to_owned(),
                }]);
            }
        }
        old = a + 1;
        new = b + 1;
    }
    let edits = groups.into_iter().rev().flatten().collect::<Vec<_>>();
    session.apply(&edits)?;
    if session.editor().document().as_bytes() != csv.bytes {
        return Err(SlotError::SourceCorrespondence);
    }
    Ok(())
}

pub(super) fn prepare(
    snapshot: &AuthoringSnapshot,
    generation: CatalogGeneration,
    catalog: Option<&Catalog>,
    command: &SlotCommand,
) -> Result<SlotPreview, SlotError> {
    let plan = plan(snapshot)?;
    let edits = translate(snapshot, command)?;
    let mut editor = hbs_script::Editor::new(snapshot.source.as_ref().clone());
    let outcome = editor.apply(&edits)?;
    let csv = editor
        .document()
        .generate()
        .map_err(|error| SlotError::AuthoringPlan(Arc::new(PlanError::Diagnostics(error))))?;
    let after_keys = csv
        .map
        .csv_to_source
        .iter()
        .map(|line| {
            line.source_line
                .map(|number| source_id(editor.document(), number))
                .transpose()
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut session = EditSession::new(plan.document.as_ref().clone());
    let before = session.snapshot(catalog);
    let mut keys = plan.source_lines.to_vec();
    if let SlotCommand::MoveRow { row, .. } = command {
        let old_index = plan
            .document
            .row(*row)
            .ok_or(SlotError::SourceCorrespondence)?
            .line
            - 1;
        session.apply(&slots::translate(&plan.document, command)?)?;
        let new_index = session
            .editor()
            .document()
            .row(*row)
            .ok_or(SlotError::SourceCorrespondence)?
            .line
            - 1;
        let key = keys.remove(old_index);
        keys.insert(new_index, key);
    }
    reconcile(&mut session, &keys, &after_keys, &csv)?;
    let after = session.snapshot(catalog);
    let updated = session.editor().document();
    let mut cells = Vec::new();
    let mut removed = Vec::new();
    for row in plan.document.rows() {
        let Some(new_row) = updated.row(row.id) else {
            removed.push(csv_row(&plan.document, row));
            continue;
        };
        for column in hbs_script::COLUMNS {
            if let (Some(old), Some(new)) = (row.cell(column), new_row.cell(column)) {
                let before = &plan.document.source()[old.span().start..old.span().end];
                let after = &updated.source()[new.span().start..new.span().end];
                if before != after {
                    cells.push(CellChange {
                        row: row.id,
                        column,
                        before: before.to_owned(),
                        after: after.to_owned(),
                        before_value: old.decoded().map(str::to_owned),
                        after_value: new.decoded().map(str::to_owned),
                    });
                }
            }
        }
    }
    let inserted = updated
        .rows()
        .iter()
        .filter(|row| plan.document.row(row.id).is_none())
        .map(|row| csv_row(updated, row))
        .collect();
    let mut moved = Vec::new();
    if let SlotCommand::MoveRow { row, .. } = command
        && outcome.changed
    {
        let before = plan
            .document
            .row(*row)
            .ok_or(SlotError::SourceCorrespondence)?;
        let after = updated.row(*row).ok_or(SlotError::SourceCorrespondence)?;
        moved.push(RowMove {
            row: *row,
            before_line: before.line,
            after_line: after.line,
        });
    }
    let mut changed_lines = Vec::new();
    let mut removed_lines = Vec::new();
    for line in snapshot.source.lines() {
        let before = source_line(&snapshot.source, line)?;
        if let Some(line) = editor.document().line(before.line) {
            let after = source_line(editor.document(), line)?;
            if before.source != after.source {
                changed_lines.push(SourceLineChange { before, after });
            }
        } else {
            removed_lines.push(before);
        }
    }
    let mut inserted_lines = Vec::new();
    for line in editor.document().lines() {
        let line = source_line(editor.document(), line)?;
        if snapshot.source.line(line.line).is_none() {
            inserted_lines.push(line);
        }
    }
    let mut moved_lines = Vec::new();
    if let SlotCommand::MoveRow { row, .. } = command
        && outcome.changed
    {
        let id = row_line(snapshot, *row)?;
        let before = snapshot
            .source
            .line(id)
            .ok_or(SlotError::SourceCorrespondence)?;
        let after = editor
            .document()
            .line(id)
            .ok_or(SlotError::SourceCorrespondence)?;
        moved_lines.push(SourceLineChange {
            before: source_line(&snapshot.source, before)?,
            after: source_line(editor.document(), after)?,
        });
    }
    Ok(SlotPreview {
        edits: Vec::new(),
        stamp: plan.stamp.clone(),
        catalog_generation: generation,
        changed: outcome.changed,
        cells,
        inserted,
        removed,
        moved,
        impacts: compare_edits(&before, &after),
        authoring: Some(AuthoringSlotPreview {
            edits,
            base: snapshot.stamp.clone(),
            changed: changed_lines,
            inserted: inserted_lines,
            removed: removed_lines,
            moved: moved_lines,
            reparented: outcome.reparented,
            csv: csv.bytes.into(),
        }),
    })
}
