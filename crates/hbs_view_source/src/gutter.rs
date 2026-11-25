use super::*;
use hbs_ui::debug_display::GutterMark;
use hbs_workspace::{BreakpointError, BreakpointRow, BreakpointTarget};
use std::collections::BTreeMap;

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
        let lang = crate::model_language(self.appearance.read(cx).snapshot().language);
        let id = self.document;
        let docs = self.services.documents().read(cx);
        let Some(doc) = docs.snapshot(id) else {
            return;
        };
        let Some(entries) = docs.breakpoints(id) else {
            return;
        };
        let position = docs.live_step();
        // The rows the breakpoint list of the run panel draws too: one answer, so the gutter and
        // the list show the same state (package FX-BRK, judgment 1).
        let analysis = self.services.analysis().map(|service| service.read(cx));
        let Some(shown) = docs.shown_breakpoints(analysis, id) else {
            return;
        };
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
        let ticket = Arc::new(());
        self.gutter_work = Some(ticket.clone());
        let work = cx.background_spawn(async move {
            let row = position
                .as_deref()
                .and_then(|step| hbs_workspace::live_source_row(&doc, step));
            let (rows, reason) = shown();
            let mut marks = BTreeMap::new();
            let mut notes = Vec::new();
            for bp in rows.iter() {
                if let Some(origin) = bp.row {
                    let mark = match bp.target {
                        BreakpointTarget::Here => GutterMark::Breakpoint,
                        BreakpointTarget::Moved { row } => {
                            marks.entry(row).or_insert(GutterMark::Breakpoint);
                            GutterMark::Relocated
                        }
                        BreakpointTarget::Pending => GutterMark::Pending,
                        BreakpointTarget::Cleanup | BreakpointTarget::Unavailable(_) => {
                            GutterMark::Unavailable
                        }
                        BreakpointTarget::Lost => GutterMark::Unresolved,
                    };
                    marks.insert(origin, mark);
                }
            }
            for bp in rows.iter() {
                if let Some(why) = bp.target.reason_in(lang) {
                    notes.push(match bp.row {
                        Some(r) => hbs_schema::human_format!(
                            lang,
                            "Line {} · {why}",
                            "줄 {} · {why}",
                            r + 1
                        ),
                        None => why.into(),
                    });
                }
            }
            if let Some(reason) = reason {
                notes.push(reason.message_in(lang));
            }
            let note = (!notes.is_empty()).then(|| notes.join(" · "));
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
