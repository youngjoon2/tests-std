use super::*;
use hbs_doc::RowId;
use hbs_plan::SlotKey;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceLocation {
    pub line: LineId,
    pub number: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceLocationError {
    NoPlan(Arc<PlanError>),
    NoCorrespondence,
    NotInCurrentPlan,
}

impl AuthoringSnapshot {
    fn location_plan(&self, origin: &RevisionStamp) -> Result<&GeneratedPlan, SourceLocationError> {
        let plan = self
            .plan
            .as_deref()
            .map_err(|error| SourceLocationError::NoPlan(error.clone()))?;
        if origin.document_id() != self.stamp.document_id()
            || origin.editor_id() != self.stamp.editor_id()
        {
            return Err(SourceLocationError::NoCorrespondence);
        }
        Ok(plan)
    }

    /// An older stamp may locate a surviving row only within the same generated lifetime.
    /// Raw CSV candidates use the physical source map without claiming row semantics.
    pub fn locate_row(
        &self,
        origin: &RevisionStamp,
        row: RowId,
    ) -> Result<SourceLocation, SourceLocationError> {
        let plan = self.location_plan(origin)?;
        let row = plan
            .document
            .row(row)
            .ok_or(SourceLocationError::NotInCurrentPlan)?;
        let id = plan
            .source_lines
            .get(row.line - 1)
            .copied()
            .flatten()
            .ok_or(SourceLocationError::NoCorrespondence)?;
        self.location(id)
    }

    /// All matching source slot headings, including empty and separated blocks.
    /// This traverses the source; call on a background executor, never during rendering.
    pub fn locate_slot(
        &self,
        origin: &RevisionStamp,
        slot: SlotKey,
    ) -> Result<Vec<SourceLocation>, SourceLocationError> {
        self.location_plan(origin)?;
        let mut result = Vec::new();
        for line in self.source.lines() {
            if let hbs_script::LineKind::Slot {
                number, tc_line, ..
            } = &line.kind
                && let hbs_script::LineKind::Tc { number: tc } =
                    &self.source.lines()[tc_line - 1].kind
                && *tc == slot.tc.to_string()
                && *number == slot.sequence.to_string()
            {
                let id = self
                    .source
                    .line_id(line.number)
                    .ok_or(SourceLocationError::NoCorrespondence)?;
                result.push(SourceLocation {
                    line: id,
                    number: line.number,
                });
            }
        }
        if result.is_empty() {
            Err(SourceLocationError::NotInCurrentPlan)
        } else {
            Ok(result)
        }
    }

    /// The line identity must belong to the supplied source stamp's editor lifetime.
    pub fn rows_for_line(
        &self,
        origin: &SourceStamp,
        line: LineId,
    ) -> Result<Vec<RowId>, SourceLocationError> {
        let plan = self
            .plan
            .as_deref()
            .map_err(|error| SourceLocationError::NoPlan(error.clone()))?;
        if origin.document_id() != self.stamp.document_id()
            || origin.editor_id() != self.stamp.editor_id()
        {
            return Err(SourceLocationError::NoCorrespondence);
        }
        let number = self
            .source
            .line_number(line)
            .ok_or(SourceLocationError::NotInCurrentPlan)?;
        let csv_line = plan
            .csv
            .map
            .source_to_csv
            .get(number - 1)
            .copied()
            .flatten();
        Ok(csv_line
            .and_then(|number| plan.document.lines().get(number - 1))
            .and_then(|line| match line.kind {
                hbs_doc::LineKind::Data(row) | hbs_doc::LineKind::Unresolved { row, .. } => {
                    Some(row)
                }
                _ => None,
            })
            .into_iter()
            .collect())
    }

    pub(super) fn location(&self, line: LineId) -> Result<SourceLocation, SourceLocationError> {
        self.source
            .line_number(line)
            .map(|number| SourceLocation { line, number })
            .ok_or(SourceLocationError::NoCorrespondence)
    }
}
