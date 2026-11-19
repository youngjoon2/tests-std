//! All mutations reduce to source replacements. No CSV model is serialized back to a file.
use std::collections::{BTreeMap, HashSet};
use std::fmt;
use std::sync::Arc;

use crate::{
    Cell, Column, DiffApplyError, Document, DocumentDiff, HeaderStatus, Input, LineEnding,
    LineKind, Row, RowId, Span, Uncertainty,
};

/// Monotone within one Editor, including undo/redo. Not a content hash or a global identity.
///
/// Display is a human-readable label: `r0`, `r1`, etc. Equal revisions in one Editor have
/// equal labels; different revisions have different labels, even when their content is equal.
/// Labels do not identify a document or Editor lifetime and are not persistent identifiers
/// across application runs. Compare revisions/stamps, not labels, to determine freshness.
///
/// Display is not a serialization format; parsing or restoring a Revision is not supported.
///
/// ```compile_fail,E0277
/// let _revision = "r1".parse::<hbs_doc::Revision>();
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Revision(u64);

impl fmt::Display for Revision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "r{}", self.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EditOutcome {
    pub changed: bool,
    pub revision: Revision,
}

/// Insertion at an established data-row boundary, or at EOF after all comments/blank lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowPosition {
    Before(RowId),
    /// Immediately after this row's full physical line, before any following comments/blank lines.
    /// At unterminated EOF, the edit prepends its explicit separator to the inserted bytes.
    /// Does not assign comments/blank lines to a row, slot, or test case.
    After(RowId),
    End,
}

/// Ordered commands in a single atomic transaction. Coordinates refer to the preceding command's
/// result. Pair indices are zero-based. Row numbers/TC/Sequence are never renumbered.
#[derive(Clone, Debug)]
pub enum Edit {
    Replace {
        span: Span,
        text: String,
    },
    SetCell {
        row: RowId,
        column: Column,
        value: String,
    },
    SetParamValue {
        row: RowId,
        index: usize,
        value: String,
    },
    RenameParam {
        row: RowId,
        index: usize,
        key: String,
    },
    InsertParam {
        row: RowId,
        index: usize,
        key: String,
        value: String,
    },
    RemoveParam {
        row: RowId,
        index: usize,
    },
    /// TC, Sequence, Command, Params text, WindowTime (or legacy Timeout), Description.
    /// Values are decoded strings, not raw CSV. Params text must use the supported HC-150 grammar.
    InsertRow {
        at: RowPosition,
        values: [String; 6],
        separator: LineEnding,
    },
    DeleteRow {
        row: RowId,
    },
    DuplicateRow {
        row: RowId,
        at: RowPosition,
        separator: LineEnding,
    },
    MoveRow {
        row: RowId,
        at: RowPosition,
        separator: LineEnding,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditError {
    InvalidSpan(Span),
    MissingRow(RowId),
    UnavailableColumn {
        row: RowId,
        column: Column,
    },
    UnsupportedColumn(Column),
    UnavailableHeader,
    UnresolvedParams {
        row: RowId,
        reason: Uncertainty,
    },
    ParamIndex {
        row: RowId,
        index: usize,
    },
    /// A form value has no established notation. Raw Replace remains available.
    Notation(Uncertainty),
    InvalidSeparator(LineEnding),
    /// A source row or insertion boundary is not established. Raw Replace remains available.
    UnresolvedRowBoundary {
        row: RowId,
        reason: Uncertainty,
    },
    RowUnavailableAtDestination(RowId),
    IdentityExhausted,
    RevisionExhausted,
}

impl fmt::Display for EditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "document edit rejected: {self:?}")
    }
}
impl std::error::Error for EditError {}

/// One source, one history for raw/form/batched edits. Snapshots are immutable and shared; history
/// has no truncation limit. The model layer decides when to release an Editor.
#[derive(Debug)]
pub struct Editor {
    document: Arc<Document>,
    undo: Vec<Arc<Document>>,
    redo: Vec<Arc<Document>>,
    revision: Revision,
    next_id: Option<usize>,
}

impl Editor {
    pub fn new(document: Document) -> Self {
        let next_id = document
            .rows()
            .iter()
            .map(|row| row.id.0)
            .max()
            .map_or(Some(1), |id| id.checked_add(1));
        Self {
            document: Arc::new(document),
            undo: Vec::new(),
            redo: Vec::new(),
            revision: Revision(0),
            next_id,
        }
    }

    pub fn document(&self) -> &Document {
        &self.document
    }
    /// Cheap immutable snapshot, useful for saved-content equality and background derivations.
    pub fn snapshot(&self) -> Arc<Document> {
        Arc::clone(&self.document)
    }
    pub fn revision(&self) -> Revision {
        self.revision
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn apply(&mut self, edits: &[Edit]) -> Result<EditOutcome, EditError> {
        let mut current = Arc::clone(&self.document);
        let mut next_id = self.next_id;
        for edit in edits {
            if let Some(document) = apply_one(&current, edit, &mut next_id)? {
                current = Arc::new(document);
            }
        }
        self.publish(current, next_id)
    }

    /// Apply selected diff indices against the exact base bytes, in one raw-edit history step.
    /// Selection order is immaterial; duplicates and unknown indices are explicit rejections.
    pub fn apply_diff(
        &mut self,
        diff: &DocumentDiff,
        selected: &[usize],
    ) -> Result<EditOutcome, DiffApplyError> {
        let patches = diff
            .selected_patches(&self.document, selected)?
            .into_iter()
            .map(|(span, text)| Patch { span, text })
            .collect();
        let mut next_id = self.next_id;
        let current =
            replace(&self.document, patches, None, &mut next_id).map_err(DiffApplyError::Edit)?;
        match current {
            Some(document) => self
                .publish(Arc::new(document), next_id)
                .map_err(DiffApplyError::Edit),
            None => Ok(self.outcome(false)),
        }
    }

    fn publish(
        &mut self,
        current: Arc<Document>,
        next_id: Option<usize>,
    ) -> Result<EditOutcome, EditError> {
        // A byte/identity-neutral transaction does not invalidate redo or allocate a revision.
        let changed = !current.same_content(&self.document)
            || !current
                .rows()
                .iter()
                .map(|r| r.id)
                .eq(self.document.rows().iter().map(|r| r.id));
        if changed {
            let revision = self.next_revision()?;
            self.undo
                .push(std::mem::replace(&mut self.document, current));
            self.redo.clear();
            self.next_id = next_id;
            self.revision = revision;
        }
        Ok(self.outcome(changed))
    }

    pub fn undo(&mut self) -> Result<EditOutcome, EditError> {
        if self.undo.is_empty() {
            return Ok(self.outcome(false));
        }
        let revision = self.next_revision()?;
        if let Some(document) = self.undo.pop() {
            self.redo
                .push(std::mem::replace(&mut self.document, document));
            self.revision = revision;
        }
        Ok(self.outcome(true))
    }

    pub fn redo(&mut self) -> Result<EditOutcome, EditError> {
        if self.redo.is_empty() {
            return Ok(self.outcome(false));
        }
        let revision = self.next_revision()?;
        if let Some(document) = self.redo.pop() {
            self.undo
                .push(std::mem::replace(&mut self.document, document));
            self.revision = revision;
        }
        Ok(self.outcome(true))
    }

    fn next_revision(&self) -> Result<Revision, EditError> {
        self.revision
            .0
            .checked_add(1)
            .map(Revision)
            .ok_or(EditError::RevisionExhausted)
    }
    fn outcome(&self, changed: bool) -> EditOutcome {
        EditOutcome {
            changed,
            revision: self.revision,
        }
    }
}

struct Patch {
    span: Span,
    text: String,
}

fn apply_one(
    doc: &Document,
    edit: &Edit,
    next_id: &mut Option<usize>,
) -> Result<Option<Document>, EditError> {
    match edit {
        Edit::Replace { span, text } => replace(
            doc,
            vec![Patch {
                span: *span,
                text: text.clone(),
            }],
            None,
            next_id,
        ),
        Edit::SetCell { row, column, value } => {
            if !matches!(
                column,
                Column::Tc
                    | Column::Sequence
                    | Column::Command
                    | Column::WindowTime
                    | Column::Description
            ) {
                return Err(EditError::UnsupportedColumn(*column));
            }
            check_line(value)?;
            let cell = cell(doc, *row, *column)?;
            if cell.decoded() == Ok(value.as_str()) {
                return Ok(None);
            }
            let quoted = doc.source()[cell.span().start..].starts_with('"');
            // A first-column # must not turn a data row into a physical comment.
            let text = csv_value(
                value,
                quoted || (*column == Column::Tc && value.trim_start().starts_with('#')),
            );
            replace(
                doc,
                vec![Patch {
                    span: cell.span(),
                    text,
                }],
                None,
                next_id,
            )
        }
        Edit::SetParamValue { row, index, value } => {
            let text = param_value(value)?;
            let row_data = params_row(doc, *row)?;
            let pair = row_data
                .params
                .pairs
                .get(*index)
                .ok_or(EditError::ParamIndex {
                    row: *row,
                    index: *index,
                })?;
            // Preserve redundant existing quotes on a semantic no-op.
            let same = match &pair.value {
                Input::Empty => value.is_empty(),
                Input::Value(crate::ParamValue::ZeroLiteral) => value == "0",
                Input::Value(crate::ParamValue::FalseLiteral) => value == "false",
                Input::Value(crate::ParamValue::Text(old)) => value == old,
                _ => false,
            };
            if same {
                return Ok(None);
            }
            param_change(doc, *row, pair.value_span, &text, next_id)
        }
        Edit::RenameParam { row, index, key } => {
            check_key(key)?;
            let pair =
                params_row(doc, *row)?
                    .params
                    .pairs
                    .get(*index)
                    .ok_or(EditError::ParamIndex {
                        row: *row,
                        index: *index,
                    })?;
            if pair.key.as_deref() == Some(key) {
                return Ok(None);
            }
            param_change(doc, *row, pair.key_span, key, next_id)
        }
        Edit::InsertParam {
            row,
            index,
            key,
            value,
        } => {
            check_key(key)?;
            let value = param_value(value)?;
            let row_data = params_row(doc, *row)?;
            let pairs = &row_data.params.pairs;
            if *index > pairs.len() {
                return Err(EditError::ParamIndex {
                    row: *row,
                    index: *index,
                });
            }
            let cell = cell(doc, *row, Column::Params)?;
            let (span, text) = if pairs.is_empty() {
                (
                    cell.source_span(0, cell.decoded().map_err(EditError::Notation)?.len()),
                    format!("{key}={value}"),
                )
            } else if *index == pairs.len() {
                let end = pairs[pairs.len() - 1].span.end;
                (Span { start: end, end }, format!(";{key}={value}"))
            } else {
                let start = pairs[*index].span.start;
                (Span { start, end: start }, format!("{key}={value};"))
            };
            param_change(doc, *row, Some(span), &text, next_id)
        }
        Edit::RemoveParam { row, index } => {
            let pairs = &params_row(doc, *row)?.params.pairs;
            let pair = pairs.get(*index).ok_or(EditError::ParamIndex {
                row: *row,
                index: *index,
            })?;
            let span = if let Some(next) = pairs.get(index + 1) {
                Span {
                    start: pair.span.start,
                    end: next.span.start,
                }
            } else if *index > 0 {
                Span {
                    start: pairs[index - 1].span.end,
                    end: pair.span.end,
                }
            } else {
                pair.span
            };
            param_change(doc, *row, Some(span), "", next_id)
        }
        Edit::InsertRow {
            at,
            values,
            separator,
        } => {
            let header = doc
                .header()
                .filter(|h| h.status != HeaderStatus::Unresolved)
                .ok_or(EditError::UnavailableHeader)?;
            let ending = separator_text(*separator)?;
            for value in values {
                check_line(value)?;
            }
            let content = values
                .iter()
                .enumerate()
                .map(|(i, value)| csv_value(value, i == 0 && value.trim_start().starts_with('#')))
                .collect::<Vec<_>>()
                .join(",");
            // Validate the supplied Params notation without interpreting command/number semantics.
            let sample = Document::from_text(&format!(
                "{}\n{content}",
                doc.text(header.span).ok_or(EditError::UnavailableHeader)?
            ));
            if let Some(row) = sample.rows().first() {
                if let Input::Unresolved(reason) = row.params.input {
                    return Err(EditError::Notation(reason));
                }
            } else {
                return Err(EditError::UnavailableHeader);
            }
            let position = position(doc, *at)?;
            let prefix = boundary_prefix(doc, position, ending);
            replace(
                doc,
                vec![Patch {
                    span: Span {
                        start: position,
                        end: position,
                    },
                    text: format!("{prefix}{content}{ending}"),
                }],
                None,
                next_id,
            )
        }
        Edit::DeleteRow { row } => {
            let span = row_span(doc, *row)?;
            replace(
                doc,
                vec![Patch {
                    span,
                    text: String::new(),
                }],
                None,
                next_id,
            )
        }
        Edit::DuplicateRow { row, at, separator } | Edit::MoveRow { row, at, separator } => {
            let ending = separator_text(*separator)?;
            let span = row_span(doc, *row)?;
            let position = position(doc, *at)?;
            let moving = matches!(edit, Edit::MoveRow { .. });
            if moving && (position == span.start || position == span.end) {
                return Ok(None);
            }
            let line = &doc.lines()[get_row(doc, *row)?.line - 1];
            let mut text = doc.source()[span.start..span.end].to_owned();
            if line.ending == LineEnding::None && position < doc.source().len() {
                text.push_str(ending);
            }
            let prefix = boundary_prefix(doc, position, ending);
            let mut patches = vec![Patch {
                span: Span {
                    start: position,
                    end: position,
                },
                text: format!("{prefix}{text}"),
            }];
            // Explicit move correspondence, independent of repeated/identical row contents.
            let moved = if moving {
                patches.push(Patch {
                    span,
                    text: String::new(),
                });
                Some((
                    *row,
                    if position > span.end {
                        position - (span.end - span.start)
                    } else {
                        position
                    } + prefix.len(),
                ))
            } else {
                None
            };
            let result = replace(doc, patches, moved, next_id)?;
            if !moving
                && let Some(result) = &result
                && !result.rows().iter().any(|r| {
                    r.span.start == position + prefix.len() && row_span(result, r.id).is_ok()
                })
            {
                return Err(EditError::RowUnavailableAtDestination(*row));
            }
            Ok(result)
        }
    }
}

fn get_row(doc: &Document, id: RowId) -> Result<&Row, EditError> {
    doc.row(id).ok_or(EditError::MissingRow(id))
}
fn cell(doc: &Document, row: RowId, column: Column) -> Result<&Cell, EditError> {
    get_row(doc, row)?
        .cell(column)
        .ok_or(EditError::UnavailableColumn { row, column })
}
fn params_row(doc: &Document, row: RowId) -> Result<&Row, EditError> {
    cell(doc, row, Column::Params)?;
    let data = get_row(doc, row)?;
    if let Input::Unresolved(reason) = data.params.input {
        return Err(EditError::UnresolvedParams { row, reason });
    }
    Ok(data)
}
fn row_span(doc: &Document, id: RowId) -> Result<Span, EditError> {
    let row = get_row(doc, id)?;
    let line = &doc.lines()[row.line - 1];
    let reason = match line.kind {
        LineKind::Unresolved { reason, .. } => Some(reason),
        _ => row.cells.iter().find_map(|cell| cell.decoded().err()),
    };
    if let Some(reason) = reason {
        return Err(EditError::UnresolvedRowBoundary { row: id, reason });
    }
    Ok(line.span)
}
fn position(doc: &Document, at: RowPosition) -> Result<usize, EditError> {
    match at {
        RowPosition::Before(id) => Ok(row_span(doc, id)?.start),
        RowPosition::After(id) => Ok(row_span(doc, id)?.end),
        RowPosition::End => {
            // EOF can still be inside an open quote, including one without a final newline.
            // Physical offsets alone do not establish a CSV record boundary (HC-146).
            if let Some(line) = doc.lines().last()
                && let LineKind::Data(id) | LineKind::Unresolved { row: id, .. } = line.kind
            {
                row_span(doc, id)?;
            }
            Ok(doc.source().len())
        }
    }
}
fn check_line(value: &str) -> Result<(), EditError> {
    if value.contains(['\r', '\n']) {
        return Err(EditError::Notation(Uncertainty::QuotedLineBreak));
    }
    Ok(())
}
fn check_param(value: &str) -> Result<(), EditError> {
    check_line(value)?;
    if value.contains('"') {
        return Err(EditError::Notation(Uncertainty::ParamsQuoteSyntax));
    }
    if value.contains('\'') {
        return Err(EditError::Notation(Uncertainty::SingleQuotedParams));
    }
    if value.trim() != value {
        return Err(EditError::Notation(Uncertainty::SurroundingWhitespace));
    }
    Ok(())
}
fn check_key(key: &str) -> Result<(), EditError> {
    check_param(key)?;
    if key.is_empty() || key.contains([';', '=']) {
        return Err(EditError::Notation(Uncertainty::InvalidParamPair));
    }
    Ok(())
}
fn param_value(value: &str) -> Result<String, EditError> {
    check_param(value)?;
    Ok(if value.contains([';', '=']) {
        format!("\"{value}\"")
    } else {
        value.to_owned()
    })
}
fn csv_value(value: &str, force_quote: bool) -> String {
    if force_quote || value.contains([',', '"']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}
fn separator_text(ending: LineEnding) -> Result<&'static str, EditError> {
    match ending {
        LineEnding::Lf => Ok("\n"),
        LineEnding::CrLf => Ok("\r\n"),
        _ => Err(EditError::InvalidSeparator(ending)),
    }
}
fn boundary_prefix<'a>(doc: &Document, position: usize, separator: &'a str) -> &'a str {
    if position == doc.source().len()
        && doc
            .lines()
            .last()
            .is_some_and(|l| l.ending == LineEnding::None)
    {
        separator
    } else {
        ""
    }
}

fn param_change(
    doc: &Document,
    row: RowId,
    span: Option<Span>,
    text: &str,
    next_id: &mut Option<usize>,
) -> Result<Option<Document>, EditError> {
    let cell = cell(doc, row, Column::Params)?;
    let span = span.ok_or(EditError::UnresolvedParams {
        row,
        reason: Uncertainty::InvalidParamPair,
    })?;
    let decoded_span = cell
        .decoded_span(span)
        .ok_or(EditError::InvalidSpan(span))?;
    let mut decoded = cell.decoded().map_err(EditError::Notation)?.to_owned();
    decoded.replace_range(decoded_span.start..decoded_span.end, text);
    let quoted = doc.source()[cell.span().start..].starts_with('"');
    let patch = if quoted {
        Patch {
            span,
            text: text.replace('"', "\"\""),
        }
    } else if decoded.contains([',', '"']) {
        Patch {
            span: cell.span(),
            text: csv_value(&decoded, true),
        }
    } else {
        Patch {
            span,
            text: text.to_owned(),
        }
    };
    let result = replace(doc, vec![patch], None, next_id)?;
    if let Some(result) = &result {
        let data = get_row(result, row)?;
        if let Input::Unresolved(reason) = data.params.input {
            return Err(EditError::Notation(reason));
        }
    }
    Ok(result)
}

/// Reparse the exact edited bytes, then attach identities. Untouched physical rows are matched by
/// their translated full spans, never by text/TC/Sequence. Only the first affected row survives
/// a raw split/merge/replacement; further fragments get fresh IDs.
fn replace(
    doc: &Document,
    mut patches: Vec<Patch>,
    moved: Option<(RowId, usize)>,
    next_id: &mut Option<usize>,
) -> Result<Option<Document>, EditError> {
    patches.sort_by_key(|p| (p.span.start, p.span.end));
    let mut cursor = 0;
    let mut source = String::new();
    for patch in &patches {
        if patch.span.start < cursor || doc.text(patch.span).is_none() {
            return Err(EditError::InvalidSpan(patch.span));
        }
        source.push_str(&doc.source()[cursor..patch.span.start]);
        source.push_str(&patch.text);
        cursor = patch.span.end;
    }
    source.push_str(&doc.source()[cursor..]);
    if source == doc.source() && moved.is_none() {
        return Ok(None);
    }
    let mut result = Document::from_text(&source);
    let mut ids = vec![None; result.rows().len()];
    let spans: BTreeMap<_, _> = result
        .rows()
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let span = result.lines()[r.line - 1].span;
            ((span.start, span.end), i)
        })
        .collect();
    let mut used = HashSet::new();
    if let Some((id, start)) = moved {
        let (i, _) = result
            .rows()
            .iter()
            .enumerate()
            .find(|(_, r)| r.span.start == start && row_span(&result, r.id).is_ok())
            .ok_or(EditError::RowUnavailableAtDestination(id))?;
        ids[i] = Some(id);
        used.insert(id);
    }
    for row in doc.rows() {
        if used.contains(&row.id) || moved.is_some_and(|(id, _)| id == row.id) {
            continue;
        }
        let span = doc.lines()[row.line - 1].span;
        let mut offset = 0isize;
        let mut intact = true;
        for patch in &patches {
            if span.end <= patch.span.start {
                break;
            }
            if span.start >= patch.span.end {
                offset += patch.text.len() as isize - (patch.span.end - patch.span.start) as isize;
            } else {
                intact = false;
                break;
            }
        }
        if intact {
            let start = span.start.checked_add_signed(offset);
            let end = span.end.checked_add_signed(offset);
            if let (Some(start), Some(end)) = (start, end)
                && let Some(&i) = spans.get(&(start, end))
                && ids[i].is_none()
            {
                ids[i] = Some(row.id);
                used.insert(row.id);
            }
        }
    }
    let mut offset = 0isize;
    for patch in &patches {
        let start = patch
            .span
            .start
            .checked_add_signed(offset)
            .ok_or(EditError::InvalidSpan(patch.span))?;
        let end = start + patch.text.len();
        // Explicit row move has its own correspondence; deletion must not donate its ID.
        if moved.is_none() || patch.span.start == patch.span.end {
            let old = doc.rows().iter().find(|r| {
                let line = &doc.lines()[r.line - 1];
                !used.contains(&r.id)
                    && !(patch.text.is_empty()
                        && patch.span.start <= line.span.start
                        && patch.span.end >= line.span.end)
                    && line.span.start <= patch.span.end
                    && (line.span.end > patch.span.start
                        || (line.ending == LineEnding::None && line.span.end == patch.span.start))
            });
            let new = result.rows().iter().enumerate().find(|(i, r)| {
                let line = &result.lines()[r.line - 1];
                ids[*i].is_none()
                    && if start == end {
                        line.span.start <= start
                            && line.span.end > start
                            && (line.span.start < start
                                || old.is_some_and(|old| {
                                    doc.lines()[old.line - 1].span.end > patch.span.end
                                }))
                    } else {
                        line.span.start < end && line.span.end > start
                    }
            });
            if let (Some(old), Some((i, _))) = (old, new) {
                ids[i] = Some(old.id);
                used.insert(old.id);
            }
        }
        offset += patch.text.len() as isize - (patch.span.end - patch.span.start) as isize;
    }
    let mut assigned = Vec::with_capacity(ids.len());
    for id in ids {
        assigned.push(match id {
            Some(id) => id,
            None => {
                let id = next_id.ok_or(EditError::IdentityExhausted)?;
                *next_id = id.checked_add(1);
                RowId(id)
            }
        });
    }
    result.assign_ids(&assigned);
    Ok(Some(result))
}
