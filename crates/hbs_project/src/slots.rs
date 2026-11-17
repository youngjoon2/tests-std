//! Source-neutral slot commands. Only this module translates them into CSV edits.
use crate::{derived::CatalogGeneration, revision::RevisionStamp};
use hbs_catalog::Catalog;
use hbs_doc::{Column, Document, Edit, EditError, LineEnding, Row, RowId, RowPosition};
use hbs_plan::{EditImpacts, EditSession, SlotKey, compare_edits};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowField {
    Command,
    WindowTime,
    Description,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParamCommand {
    SetValue {
        index: usize,
        value: String,
    },
    Rename {
        index: usize,
        key: String,
    },
    Insert {
        index: usize,
        key: String,
        value: String,
    },
    Remove {
        index: usize,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotPosition {
    Before(RowId),
    End,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocumentPosition {
    Before(RowId),
    After(RowId),
    End,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Newline {
    Lf,
    CrLf,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumberTarget {
    Row(RowId),
    Slot(SlotKey),
    TestCase(u64),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NumberChange {
    pub tc: Option<String>,
    pub sequence: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Numbers {
    pub tc: String,
    pub sequence: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NewRow {
    pub command: String,
    pub params: String,
    pub window_time: String,
    pub description: String,
}

/// Numbers and values are literal text, never inferred from command knowledge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SlotCommand {
    SetRow {
        row: RowId,
        field: RowField,
        value: String,
    },
    Param {
        row: RowId,
        command: ParamCommand,
    },
    SetWindow {
        slot: SlotKey,
        value: String,
    },
    InsertRow {
        slot: SlotKey,
        at: SlotPosition,
        row: NewRow,
        newline: Option<Newline>,
    },
    DeleteRow {
        row: RowId,
    },
    DuplicateRow {
        row: RowId,
        newline: Option<Newline>,
    },
    MoveRow {
        slot: SlotKey,
        row: RowId,
        at: SlotPosition,
        newline: Option<Newline>,
    },
    Renumber {
        target: NumberTarget,
        numbers: NumberChange,
    },
    DuplicateSlot {
        slot: SlotKey,
        numbers: Numbers,
        newline: Option<Newline>,
    },
    DeleteSlot {
        slot: SlotKey,
    },
    DuplicateTestCase {
        tc: u64,
        new_tc: String,
        newline: Option<Newline>,
    },
    DeleteTestCase {
        tc: u64,
    },
    NewSlot {
        numbers: Numbers,
        at: DocumentPosition,
        newline: Option<Newline>,
    },
    NewTestCase {
        numbers: Numbers,
        at: DocumentPosition,
        newline: Option<Newline>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SlotError {
    Edit(EditError),
    MissingSlot(SlotKey),
    MissingTestCase(u64),
    RowOutsideSlot { row: RowId, slot: SlotKey },
    NewlineRequired,
    Stale,
    Superseded,
    NotReady,
    AlreadySubmitted,
    AuthoringEdit(hbs_script::EditError),
    AuthoringPlan(Arc<crate::authoring::PlanError>),
    SourceCorrespondence,
    DifferentSlotBlock,
}

impl From<EditError> for SlotError {
    fn from(error: EditError) -> Self {
        Self::Edit(error)
    }
}
impl std::fmt::Display for SlotError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "slot command: {self:?}")
    }
}
impl std::error::Error for SlotError {}

/// Opaque identity of one request, scoped to its open document.
#[derive(Clone, Debug)]
pub struct SlotPreviewId(Arc<()>);
impl SlotPreviewId {
    pub(crate) fn new() -> Self {
        Self(Arc::new(()))
    }
}
impl PartialEq for SlotPreviewId {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl Eq for SlotPreviewId {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellChange {
    pub row: RowId,
    pub column: Column,
    /// Exact source spelling, including CSV quotes. Decoded text is separate.
    pub before: String,
    pub after: String,
    pub before_value: Result<String, hbs_doc::Uncertainty>,
    pub after_value: Result<String, hbs_doc::Uncertainty>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewRow {
    /// Inserted IDs belong ONLY to this preview, never to the eventual live edit.
    pub id: RowId,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowMove {
    pub row: RowId,
    pub before_line: usize,
    pub after_line: usize,
}

/// Read-only prepared data; no caller can forge or alter the edits being accepted.
#[derive(Debug)]
pub struct SlotPreview {
    pub(crate) edits: Vec<Edit>,
    pub(crate) stamp: RevisionStamp,
    pub(crate) catalog_generation: CatalogGeneration,
    pub(crate) changed: bool,
    pub(crate) cells: Vec<CellChange>,
    pub(crate) inserted: Vec<PreviewRow>,
    pub(crate) removed: Vec<PreviewRow>,
    pub(crate) moved: Vec<RowMove>,
    pub(crate) impacts: EditImpacts,
    pub(crate) authoring: Option<crate::authoring::AuthoringSlotPreview>,
}

impl SlotPreview {
    pub fn stamp(&self) -> &RevisionStamp {
        &self.stamp
    }
    pub fn catalog_generation(&self) -> &CatalogGeneration {
        &self.catalog_generation
    }
    pub fn changed(&self) -> bool {
        self.changed
    }
    pub fn cells(&self) -> &[CellChange] {
        &self.cells
    }
    pub fn inserted(&self) -> &[PreviewRow] {
        &self.inserted
    }
    pub fn removed(&self) -> &[PreviewRow] {
        &self.removed
    }
    pub fn moved(&self) -> &[RowMove] {
        &self.moved
    }
    pub fn impacts(&self) -> &EditImpacts {
        &self.impacts
    }
    pub fn authoring(&self) -> Option<&crate::authoring::AuthoringSlotPreview> {
        self.authoring.as_ref()
    }
}

#[derive(Debug)]
pub enum SlotPreviewStatus {
    Calculating,
    Ready(Arc<SlotPreview>),
    Failed(SlotError),
    Submitted(Arc<SlotPreview>),
}

#[derive(Debug)]
pub struct SlotPreviewState {
    pub id: SlotPreviewId,
    pub stamp: RevisionStamp,
    pub catalog_generation: CatalogGeneration,
    pub status: SlotPreviewStatus,
}

const COLUMNS: [Column; 6] = [
    Column::Tc,
    Column::Sequence,
    Column::Command,
    Column::Params,
    Column::WindowTime,
    Column::Description,
];

fn row(doc: &Document, id: RowId) -> Result<&Row, SlotError> {
    doc.row(id).ok_or_else(|| EditError::MissingRow(id).into())
}
fn value(doc: &Document, id: RowId, column: Column) -> Result<String, SlotError> {
    Ok(row(doc, id)?
        .cell(column)
        .ok_or(EditError::UnavailableColumn { row: id, column })?
        .decoded()
        .map_err(EditError::Notation)?
        .to_owned())
}
pub(crate) fn slot_rows(doc: &Document, key: SlotKey) -> Result<&[RowId], SlotError> {
    doc.test_cases()
        .iter()
        .find(|tc| tc.number == key.tc)
        .and_then(|tc| tc.slots.iter().find(|slot| slot.sequence == key.sequence))
        .map(|slot| slot.rows.as_slice())
        .ok_or(SlotError::MissingSlot(key))
}
fn tc_rows(doc: &Document, number: u64) -> Result<Vec<RowId>, SlotError> {
    let tc = doc
        .test_cases()
        .iter()
        .find(|tc| tc.number == number)
        .ok_or(SlotError::MissingTestCase(number))?;
    let mut rows = tc
        .slots
        .iter()
        .flat_map(|slot| slot.rows.iter().copied())
        .collect::<Vec<_>>();
    // The TC index groups slots; restore file order, including interleaved occurrences.
    rows.sort_by_key(|id| doc.row(*id).map(|row| row.line));
    Ok(rows)
}
fn at_slot(doc: &Document, slot: SlotKey, at: SlotPosition) -> Result<RowPosition, SlotError> {
    let rows = slot_rows(doc, slot)?;
    match at {
        SlotPosition::Before(id) if rows.contains(&id) => Ok(RowPosition::Before(id)),
        SlotPosition::Before(row) => Err(SlotError::RowOutsideSlot { row, slot }),
        SlotPosition::End => rows
            .last()
            .copied()
            .map(RowPosition::After)
            .ok_or(SlotError::MissingSlot(slot)),
    }
}
fn at_document(at: DocumentPosition) -> RowPosition {
    match at {
        DocumentPosition::Before(row) => RowPosition::Before(row),
        DocumentPosition::After(row) => RowPosition::After(row),
        DocumentPosition::End => RowPosition::End,
    }
}
fn separator(
    doc: &Document,
    at: RowPosition,
    choice: Option<Newline>,
) -> Result<LineEnding, SlotError> {
    let boundary = match at {
        RowPosition::Before(id) => row(doc, id)?.line - 1,
        RowPosition::After(id) => row(doc, id)?.line,
        RowPosition::End => doc.lines().len(),
    };
    let preceding = boundary.checked_sub(1).and_then(|i| doc.lines().get(i));
    for line in [preceding, doc.lines().get(boundary)].into_iter().flatten() {
        match line.ending {
            LineEnding::None => {}
            LineEnding::Lf | LineEnding::CrLf => return Ok(line.ending),
            ending => return Err(EditError::InvalidSeparator(ending).into()),
        }
    }
    match choice {
        Some(Newline::Lf) => Ok(LineEnding::Lf),
        Some(Newline::CrLf) => Ok(LineEnding::CrLf),
        None => Err(SlotError::NewlineRequired),
    }
}
fn new_values(numbers: &Numbers, row: &NewRow) -> [String; 6] {
    [
        numbers.tc.clone(),
        numbers.sequence.clone(),
        row.command.clone(),
        row.params.clone(),
        row.window_time.clone(),
        row.description.clone(),
    ]
}
fn duplicate_group(
    doc: &Document,
    rows: &[RowId],
    numbers: &NumberChange,
    newline: Option<Newline>,
) -> Result<Vec<Edit>, SlotError> {
    let Some(&last) = rows.last() else {
        return Ok(Vec::new());
    };
    let at = RowPosition::After(last);
    let separator = separator(doc, at, newline)?;
    let mut edits = Vec::with_capacity(rows.len());
    // Reverse insertion at a stable ORIGINAL anchor avoids depending on preview-created IDs.
    for &id in rows.iter().rev() {
        let mut values = [
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
        ];
        for (i, column) in COLUMNS.iter().enumerate() {
            values[i] = value(doc, id, *column)?;
        }
        if let Some(tc) = &numbers.tc {
            values[0] = tc.clone();
        }
        if let Some(sequence) = &numbers.sequence {
            values[1] = sequence.clone();
        }
        edits.push(Edit::InsertRow {
            at,
            values,
            separator,
        });
    }
    Ok(edits)
}

pub(crate) fn translate(doc: &Document, command: &SlotCommand) -> Result<Vec<Edit>, SlotError> {
    let edits = match command {
        SlotCommand::SetRow { row, field, value } => vec![Edit::SetCell {
            row: *row,
            column: match field {
                RowField::Command => Column::Command,
                RowField::WindowTime => Column::WindowTime,
                RowField::Description => Column::Description,
            },
            value: value.clone(),
        }],
        SlotCommand::Param { row, command } => vec![match command {
            ParamCommand::SetValue { index, value } => Edit::SetParamValue {
                row: *row,
                index: *index,
                value: value.clone(),
            },
            ParamCommand::Rename { index, key } => Edit::RenameParam {
                row: *row,
                index: *index,
                key: key.clone(),
            },
            ParamCommand::Insert { index, key, value } => Edit::InsertParam {
                row: *row,
                index: *index,
                key: key.clone(),
                value: value.clone(),
            },
            ParamCommand::Remove { index } => Edit::RemoveParam {
                row: *row,
                index: *index,
            },
        }],
        SlotCommand::SetWindow { slot, value: new } => {
            let mut edits = Vec::new();
            for &row in slot_rows(doc, *slot)? {
                if value(doc, row, Column::WindowTime)? != *new {
                    edits.push(Edit::SetCell {
                        row,
                        column: Column::WindowTime,
                        value: new.clone(),
                    });
                }
            }
            edits
        }
        SlotCommand::InsertRow {
            slot,
            at,
            row,
            newline,
        } => {
            let at = at_slot(doc, *slot, *at)?;
            let id = *slot_rows(doc, *slot)?
                .first()
                .ok_or(SlotError::MissingSlot(*slot))?;
            let numbers = Numbers {
                tc: value(doc, id, Column::Tc)?,
                sequence: value(doc, id, Column::Sequence)?,
            };
            vec![Edit::InsertRow {
                at,
                values: new_values(&numbers, row),
                separator: separator(doc, at, *newline)?,
            }]
        }
        SlotCommand::DeleteRow { row } => vec![Edit::DeleteRow { row: *row }],
        SlotCommand::DuplicateRow { row, newline } => {
            let at = RowPosition::After(*row);
            vec![Edit::DuplicateRow {
                row: *row,
                at,
                separator: separator(doc, at, *newline)?,
            }]
        }
        SlotCommand::MoveRow {
            slot,
            row,
            at,
            newline,
        } => {
            if !slot_rows(doc, *slot)?.contains(row) {
                return Err(SlotError::RowOutsideSlot {
                    row: *row,
                    slot: *slot,
                });
            }
            let at = at_slot(doc, *slot, *at)?;
            vec![Edit::MoveRow {
                row: *row,
                at,
                separator: separator(doc, at, *newline)?,
            }]
        }
        SlotCommand::Renumber { target, numbers } => {
            let rows = match target {
                NumberTarget::Row(id) => {
                    row(doc, *id)?;
                    vec![*id]
                }
                NumberTarget::Slot(key) => slot_rows(doc, *key)?.to_vec(),
                NumberTarget::TestCase(tc) => tc_rows(doc, *tc)?,
            };
            rows.into_iter()
                .flat_map(|row| {
                    [
                        (Column::Tc, &numbers.tc),
                        (Column::Sequence, &numbers.sequence),
                    ]
                    .into_iter()
                    .filter_map(move |(column, value)| {
                        value.as_ref().map(|value| Edit::SetCell {
                            row,
                            column,
                            value: value.clone(),
                        })
                    })
                })
                .collect()
        }
        SlotCommand::DuplicateSlot {
            slot,
            numbers,
            newline,
        } => duplicate_group(
            doc,
            slot_rows(doc, *slot)?,
            &NumberChange {
                tc: Some(numbers.tc.clone()),
                sequence: Some(numbers.sequence.clone()),
            },
            *newline,
        )?,
        SlotCommand::DeleteSlot { slot } => slot_rows(doc, *slot)?
            .iter()
            .map(|&row| Edit::DeleteRow { row })
            .collect(),
        SlotCommand::DuplicateTestCase {
            tc,
            new_tc,
            newline,
        } => duplicate_group(
            doc,
            &tc_rows(doc, *tc)?,
            &NumberChange {
                tc: Some(new_tc.clone()),
                sequence: None,
            },
            *newline,
        )?,
        SlotCommand::DeleteTestCase { tc } => tc_rows(doc, *tc)?
            .into_iter()
            .map(|row| Edit::DeleteRow { row })
            .collect(),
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
            let at = at_document(*at);
            vec![Edit::InsertRow {
                at,
                values: new_values(numbers, &NewRow::default()),
                separator: separator(doc, at, *newline)?,
            }]
        }
    };
    Ok(edits)
}

fn preview_row(doc: &Document, row: &Row) -> PreviewRow {
    PreviewRow {
        id: row.id,
        source: doc.source()
            [doc.lines()[row.line - 1].span.start..doc.lines()[row.line - 1].span.end]
            .to_owned(),
    }
}

pub(crate) fn prepare(
    document: &Document,
    stamp: RevisionStamp,
    catalog_generation: CatalogGeneration,
    catalog: Option<&Catalog>,
    command: &SlotCommand,
) -> Result<SlotPreview, SlotError> {
    let edits = translate(document, command)?;
    let mut session = EditSession::new(document.clone());
    let before = session.snapshot(catalog);
    let outcome = session.apply(&edits)?;
    let after = session.snapshot(catalog);
    let updated = session.editor().document();
    let mut cells = Vec::new();
    let mut removed = Vec::new();
    for row in document.rows() {
        let Some(new_row) = updated.row(row.id) else {
            removed.push(preview_row(document, row));
            continue;
        };
        for column in COLUMNS {
            if let (Some(old), Some(new)) = (row.cell(column), new_row.cell(column)) {
                let old_text = &document.source()[old.span().start..old.span().end];
                let new_text = &updated.source()[new.span().start..new.span().end];
                if old_text != new_text {
                    cells.push(CellChange {
                        row: row.id,
                        column,
                        before: old_text.to_owned(),
                        after: new_text.to_owned(),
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
        .filter(|row| document.row(row.id).is_none())
        .map(|row| preview_row(updated, row))
        .collect();
    let mut moved = Vec::new();
    if let SlotCommand::MoveRow { row: id, .. } = command
        && outcome.changed
        && let (Some(before), Some(after)) = (document.row(*id), updated.row(*id))
    {
        moved.push(RowMove {
            row: *id,
            before_line: before.line,
            after_line: after.line,
        });
    }
    Ok(SlotPreview {
        edits,
        stamp,
        catalog_generation,
        changed: outcome.changed,
        cells,
        inserted,
        removed,
        moved,
        impacts: compare_edits(&before, &after),
        authoring: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separator_uses_following_physical_line_when_there_is_no_preceding_line() {
        let doc = Document::from_text("1,1,Fake,,,first\r\n1,1,Fake,,,second\n");
        let at = RowPosition::Before(doc.rows()[0].id);
        // T075 decision 5: a supplied LF cannot override the adjacent CRLF.
        assert_eq!(separator(&doc, at, Some(Newline::Lf)), Ok(LineEnding::CrLf));
    }
}
