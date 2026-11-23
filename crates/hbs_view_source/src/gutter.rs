use super::*;
use hbs_ui::debug_display::GutterMark;
use hbs_workspace::{Breakpoint, BreakpointError, BreakpointRow, BreakpointTarget, RunInputsState};
use std::collections::{BTreeMap, HashMap};

impl SourceView {
    pub fn toggle_current_breakpoint(
        &mut self,
        cx: &mut Context<Self>,
    ) -> Result<(), BreakpointError> {
        let held = self
            .held
            .borrow()
            .clone()
            .ok_or(BreakpointError::UnknownDocument)?;
        let offset = self.editor.read(cx).selection().head;
        let lines = held.text.lines();
        if lines.last().is_none_or(|last| {
            offset >= last.range.end && last.ending != hbs_text::LineEnding::None
        }) {
            return Err(BreakpointError::NoLine);
        }
        let row = lines
            .partition_point(|line| line.range.start <= offset)
            .saturating_sub(1);
        self.toggle_breakpoint_row(row, cx)
    }
    pub(super) fn toggle_breakpoint_row(
        &mut self,
        row: usize,
        cx: &mut Context<Self>,
    ) -> Result<(), BreakpointError> {
        let base = self
            .held
            .borrow()
            .as_ref()
            .ok_or(BreakpointError::UnknownDocument)?
            .revision;
        self.services.documents().update(cx, |d, cx| {
            d.toggle_breakpoint(self.document, base, row, cx)
        })
    }
    pub fn breakpoint_rows(&self) -> Arc<[BreakpointRow]> {
        self.debug_rows.clone()
    }
    pub(super) fn refresh_debug_gutter(&mut self, cx: &mut Context<Self>) {
        let id = self.document;
        let docs = self.services.documents().read(cx);
        let Some(doc) = docs.snapshot(id) else {
            return;
        };
        let Some(entries) = docs.breakpoints(id) else {
            return;
        };
        let position = docs.live_step();
        let scope = docs.debug_scope(id).cloned().unwrap_or_default();
        self.gutter_work = None;
        let generation = self.editor.read(cx).generation();
        if entries.entries().is_empty() && position.is_none() {
            self.debug_rows = Arc::from([]);
            self.debug_note = None;
            self.editor
                .update(cx, |e, cx| {
                    e.set_debug_gutter(generation, Arc::default(), None, cx)
                })
                .ok();
            cx.notify();
            return;
        }
        let analysis = self.services.analysis().and_then(|service| {
            let a = service.read(cx);
            let RunInputsState::Ready(saved) = a.run_inputs(id) else {
                return None;
            };
            Some((a.snapshot(id)?, saved))
        });
        let ticket = Arc::new(());
        self.gutter_work = Some(ticket.clone());
        let work = cx.background_spawn(async move {
            let row = position
                .as_deref()
                .and_then(|step| hbs_workspace::live_source_row(&doc, step));
            let resolved = analysis.map(|(a, saved)| {
                hbs_workspace::resolve_source_breakpoints(&doc, &a, &saved, entries.clone(), scope)
            });
            let mut marks = BTreeMap::new();
            let mut lost = 0;
            let (rows, reason) = match resolved {
                Some(Ok(r)) => {
                    for bp in r.rows.iter() {
                        if let Some(origin) = bp.row {
                            let mark = match bp.target {
                                BreakpointTarget::Here => GutterMark::Breakpoint,
                                BreakpointTarget::Moved { row } => {
                                    marks.entry(row).or_insert(GutterMark::Breakpoint);
                                    GutterMark::Relocated
                                }
                                _ => GutterMark::Unresolved,
                            };
                            marks.insert(origin, mark);
                        } else {
                            lost += 1;
                        }
                    }
                    (r.rows, None)
                }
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
                                Breakpoint::Set(line) => physical.get(&line).copied(),
                                Breakpoint::Lost(_) => None,
                            };
                            let target = if let Some(r) = row {
                                marks.insert(r, GutterMark::Unresolved);
                                BreakpointTarget::Pending
                            } else {
                                lost += 1;
                                BreakpointTarget::Lost
                            };
                            BreakpointRow { entry, row, target }
                        })
                        .collect();
                    (rows, other.and_then(Result::err))
                }
            };
            let note = if lost > 0 {
                Some(format!("위치 잃음 · {lost}"))
            } else {
                reason.map(|r| format!("중단점 · 쓸 수 없음({r})"))
            };
            (Arc::new(marks), row, rows, note)
        });
        cx.spawn(async move |this, cx| {
            let (marks, row, rows, note) = work.await;
            let _ = this.update(cx, |this, cx| {
                if !this
                    .gutter_work
                    .as_ref()
                    .is_some_and(|t| Arc::ptr_eq(t, &ticket))
                {
                    return;
                }
                this.gutter_work = None;
                match this
                    .editor
                    .update(cx, |e, cx| e.set_debug_gutter(generation, marks, row, cx))
                {
                    Ok(true) => {
                        this.debug_rows = rows;
                        this.debug_note = note.map(Into::into);
                        cx.notify();
                    }
                    Ok(false) => {}
                    Err(_) => this.notice(SourceNotice::Breakpoint(BreakpointError::NoLine), cx),
                }
            });
        })
        .detach();
    }
}
