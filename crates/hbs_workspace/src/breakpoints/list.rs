//! What the breakpoint list of the run and debug panel reads from the workspace (package FX-BRK,
//! FR-GAP-23, FR-UXB-30). The list keeps no breakpoint of its own (FX-BRK judgment 1): it reads
//! the sets `Documents` holds and changes them through `Documents`, as the gutter does.
//!
//! - [`BreakpointRow::shown`] is what a document's breakpoints are now on the screen. The gutter
//!   and the list both draw this one answer, so they show the same state.
//! - [`Documents::shown_breakpoints`] takes what that answer is made from on the foreground.
//! - [`Documents::breakpoint_documents`], [`Documents::clear_breakpoints`]: the documents the
//!   list shows, and taking every breakpoint off after the person confirmed it.
//! - [`Documents::document_file`], [`Documents::file_on_disk`], [`Documents::file_inside`]:
//!   where a document's file stands, so that the list shows a breakpoint of a deleted file, or of
//!   a file outside the open folder, with that fact (FX-BRK judgment 3).
use super::{BreakpointError, BreakpointRow, BreakpointTarget, SourceBreakpoints};
use crate::{
    Analysis, DocumentAnalysis, DocumentId, DocumentSnapshot, Documents, IoFailure, RunInputs,
    RunInputsState,
};
use gpui::Context;
use hbs_debug::{Breakpoint, Breakpoints};
use std::{collections::HashMap, io::ErrorKind, path::Path, sync::Arc};

impl BreakpointRow {
    /// The rows of one document's breakpoints as the screen shows them, in the order of the
    /// document's set, and why they could not be resolved against a plan.
    ///
    /// - With `live` (the document takes part in a debug run, `Documents::live_breakpoints`):
    ///   the rows the engine accepted, or every row `Pending` while the engine has not yet
    ///   accepted the current set (`중단점 확인 대기`).
    /// - Without it: the rows resolved against the saved input of `analysis` and the selection
    ///   `scope`, or every row `Pending` with the resolution's error when that cannot be done.
    ///
    /// A `Lost` entry, or a `Set` whose line is not in `doc`, is `Lost` with no row. Blocking:
    /// the caller runs it on its background executor.
    pub fn shown(
        doc: &DocumentSnapshot,
        entries: &Arc<Breakpoints>,
        live: Option<Option<Arc<SourceBreakpoints>>>,
        analysis: Option<(Arc<DocumentAnalysis>, Arc<RunInputs>)>,
        scope: hbs_plan::Selection,
    ) -> (Arc<[BreakpointRow]>, Option<BreakpointError>) {
        let resolved = match live {
            Some(accepted) => accepted.map(Ok),
            None => analysis.map(|(analysis, saved)| {
                super::resolve_source_breakpoints(doc, &analysis, &saved, entries.clone(), scope)
                    .map(Arc::new)
            }),
        };
        match resolved {
            Some(Ok(resolved)) => (resolved.rows.clone(), None),
            other => {
                let physical: HashMap<_, _> = doc
                    .text
                    .lines()
                    .iter()
                    .enumerate()
                    .map(|(i, l)| (l.id, i))
                    .collect();
                let rows = entries
                    .entries()
                    .iter()
                    .copied()
                    .map(|entry| {
                        let row = match entry {
                            Breakpoint::Set(line) | Breakpoint::Off(line) => {
                                physical.get(&line).copied()
                            }
                            Breakpoint::Lost(_) => None,
                        };
                        // A breakpoint turned off is never resolved: it waits for nothing.
                        let target = match (row, entry) {
                            (None, _) => BreakpointTarget::Lost,
                            (Some(_), Breakpoint::Off(_)) => BreakpointTarget::Off,
                            (Some(_), _) => BreakpointTarget::Pending,
                        };
                        BreakpointRow { entry, row, target }
                    })
                    .collect();
                (rows, other.and_then(Result::err))
            }
        }
    }
}

impl Documents {
    /// Takes on the foreground what [`BreakpointRow::shown`] makes the rows of document `id`
    /// from: its text, its set, its part in a debug run, its debug selection and, from
    /// `analysis`, its published analysis with its saved run input. The returned work makes the
    /// rows; run it on the background executor. `None` when no open document has this id.
    pub fn shown_breakpoints(
        &self,
        analysis: Option<&Analysis>,
        id: DocumentId,
    ) -> Option<
        impl FnOnce() -> (Arc<[BreakpointRow]>, Option<BreakpointError>) + Send + 'static + use<>,
    > {
        let doc = self.snapshot(id)?;
        let entries = self.breakpoints(id)?;
        let live = self.live_breakpoints(id);
        let scope = self.debug_scope(id).cloned().unwrap_or_default();
        let analysis = analysis.and_then(|analysis| {
            let RunInputsState::Ready(saved) = analysis.run_inputs(id) else {
                return None;
            };
            Some((analysis.snapshot(id)?, saved))
        });
        Some(move || BreakpointRow::shown(&doc, &entries, live, analysis, scope))
    }

    /// The open documents that hold at least one breakpoint, in opening order.
    pub fn breakpoint_documents(&self) -> Vec<DocumentId> {
        self.ids()
            .into_iter()
            .filter(|id| {
                self.breakpoints(*id)
                    .is_some_and(|set| !set.entries().is_empty())
            })
            .collect()
    }

    /// The canonical path of the file of an open document: for a document whose file was
    /// deleted after it was opened, the path it had; for a created document whose file does not
    /// exist yet, the canonical folder with the file name. `None` when no open document has this
    /// id.
    pub fn document_file(&self, id: DocumentId) -> Option<Arc<Path>> {
        self.file(id).map(Arc::from)
    }

    /// Takes every breakpoint off the documents `expected` names, when each of them still holds
    /// exactly the set named with it (`Arc::ptr_eq`): what the person confirmed. Otherwise
    /// nothing changes and the answer is `Stale` (a set changed after it was counted), or
    /// `UnknownDocument` (the document was closed). Like `remove_breakpoint`, one
    /// `BreakpointChange` follows each breakpoint taken off; no edit, undo step or dirty bit.
    pub fn clear_breakpoints(
        &mut self,
        expected: &[(DocumentId, Arc<Breakpoints>)],
        cx: &mut Context<Self>,
    ) -> Result<(), BreakpointError> {
        for (id, set) in expected {
            let now = self
                .breakpoints(*id)
                .ok_or(BreakpointError::UnknownDocument)?;
            if !Arc::ptr_eq(&now, set) {
                return Err(BreakpointError::Stale);
            }
        }
        for (id, _) in expected {
            while let Some(now) = self
                .breakpoints(*id)
                .filter(|set| !set.entries().is_empty())
            {
                let last = now.entries().len() - 1;
                self.remove_breakpoint(*id, &now, last, cx)?;
            }
        }
        Ok(())
    }

    /// Blocking: whether a file is at `file` (`Ok(true)`), no file is there (`Ok(false)`: the
    /// system did not find it, or a folder stands there), or the system could not say (`Err`
    /// with its words). Run it on the background executor.
    pub fn file_on_disk(file: &Path) -> Result<bool, IoFailure> {
        match std::fs::metadata(file) {
            Ok(found) => Ok(found.is_file()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
            Err(error) => Err(crate::disk::io_failure(&error)),
        }
    }

    /// Blocking: the 0-based row each of `kept` stands on in the file `file` now, by the strict
    /// rule (`ux.md` 7.2: line `n` holds the kept text), `None` for one that does not stand; the
    /// failure of the read when the file cannot be read as a document (package UXR-W3M). Run it
    /// on the background executor.
    pub fn kept_lines(
        file: &Path,
        kept: &[crate::KeptBreakpoint],
    ) -> Result<Vec<Option<usize>>, crate::OpenError> {
        let text = crate::disk::read_document(file)?;
        Ok(kept
            .iter()
            .map(|one| {
                super::kept::stands_in(&text, one)
                    .and_then(|_| usize::try_from(one.line.checked_sub(1)?).ok())
            })
            .collect())
    }
    /// Blocking: whether the canonical path `file` lies inside `folder` once the file system
    /// resolved that (`Documents::document_file` is canonical; an open folder's root need not
    /// be). `Err`: the folder could not be resolved. Run it on the background executor.
    pub fn file_inside(file: &Path, folder: &Path) -> Result<bool, IoFailure> {
        std::fs::canonicalize(folder)
            .map(|root| file.starts_with(root))
            .map_err(|error| crate::disk::io_failure(&error))
    }
}
