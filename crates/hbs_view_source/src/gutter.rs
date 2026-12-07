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
    /// The place of the plan replay in this document, from the host (FX-REPLAY; `hbs_debug.md`
    /// 4.2): `line` gets the gutter's mark of the running position, and the strip shows
    /// `words` (`계획 · n줄`). A stale replay has `words` (`계획 · 낡음`) and no `line`: its
    /// place is not drawn as a current one. `None` and `None`: no replay place here.
    pub fn set_plan_position(
        &mut self,
        line: Option<LineId>,
        words: Option<hbs_schema::language::LocalizedText>,
        cx: &mut Context<Self>,
    ) {
        if self.plan_line == line && self.plan_words == words {
            return;
        }
        self.plan_line = line;
        self.plan_words = words;
        self.refresh_debug_gutter(cx);
    }
    /// The plan replay's place as the view holds it (`set_plan_position`), and the words its
    /// strip shows now.
    pub fn plan_position(&self) -> (Option<LineId>, Option<gpui::SharedString>) {
        (self.plan_line, self.plan_note.clone())
    }
    pub(super) fn refresh_debug_gutter(&mut self, cx: &mut Context<Self>) {
        let lang = crate::model_language(self.appearance.read(cx).snapshot().language);
        // The replay's words in the window's language, made here and not while drawing.
        self.plan_note = self
            .plan_words
            .as_ref()
            .map(|words| words.text(lang).to_owned().into());
        let id = self.document;
        let docs = self.services.documents().read(cx);
        let Some(doc) = docs.snapshot(id) else {
            return;
        };
        let Some(entries) = docs.breakpoints(id) else {
            return;
        };
        let position = docs.live_step();
        let plan = self.plan_line;
        // The rows the breakpoint list of the run panel draws too: one answer, so the gutter and
        // the list show the same state (package FX-BRK, judgment 1).
        let analysis = self.services.analysis().map(|service| service.read(cx));
        let Some(shown) = docs.shown_breakpoints(analysis, id) else {
            return;
        };
        self.gutter_work = None;
        let generation = self.editor.read(cx).generation();
        if entries.entries().is_empty() && position.is_none() && plan.is_none() {
            self.debug_rows = Arc::from([]);
            self.debug_note = None;
            self.editor
                .update(cx, |e, cx| {
                    e.set_mark_words(generation, Arc::default(), cx);
                    e.set_debug_gutter(generation, Arc::default(), None, cx)
                })
                .ok();
            cx.notify();
            return;
        }
        let ticket = Arc::new(());
        self.gutter_work = Some(ticket.clone());
        let work = cx.background_spawn(async move {
            // The running position, or else the plan replay's: the same mark (FX-REPLAY). A run
            // ends the replay, so the two are never both there.
            let row = position
                .as_deref()
                .and_then(|step| hbs_workspace::live_source_row(&doc, step))
                .or_else(|| plan.and_then(|line| doc.text.line(line)?.number.checked_sub(1)));
            let (rows, reason) = shown();
            let mut marks = BTreeMap::new();
            let mut words = BTreeMap::new();
            let mut notes = Vec::new();
            for bp in rows.iter() {
                if let Some(origin) = bp.row {
                    let mark = match bp.target {
                        BreakpointTarget::Here | BreakpointTarget::Kept => GutterMark::Breakpoint,
                        BreakpointTarget::Moved { row } => {
                            marks.entry(row).or_insert(GutterMark::Breakpoint);
                            GutterMark::Relocated
                        }
                        BreakpointTarget::Pending => GutterMark::Pending,
                        BreakpointTarget::Cleanup | BreakpointTarget::Unavailable(_) => {
                            GutterMark::Unavailable
                        }
                        BreakpointTarget::Lost => GutterMark::Unresolved,
                        // The empty mark of a breakpoint turned off (`ux.md` 7.2).
                        BreakpointTarget::Off => GutterMark::Off,
                    };
                    marks.insert(origin, mark);
                    // The state's word is the mark's tooltip (`ux.md` 7.2), and it is in the
                    // document group's breakpoint notice.
                    if let Some(word) = bp.target.reason_in(lang) {
                        words.insert(origin, gpui::SharedString::from(word));
                    }
                }
            }
            for bp in rows.iter() {
                if let Some(why) = bp.target.reason_in(lang) {
                    notes.push(match bp.row {
                        Some(r) => hbs_schema::human_format!(
                            lang,
                            "line {} · {why}",
                            "{}줄 · {why}",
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
            (Arc::new(marks), Arc::new(words), row, rows, note)
        });
        cx.spawn(async move |this, cx| {
            let (marks, words, row, rows, note) = work.await;
            let _ = this.update(cx, |this, cx| {
                if !this
                    .gutter_work
                    .as_ref()
                    .is_some_and(|t| Arc::ptr_eq(t, &ticket))
                {
                    return;
                }
                this.gutter_work = None;
                let taken = this.editor.update(cx, |e, cx| {
                    let taken = e.set_debug_gutter(generation, marks, row, cx);
                    if taken == Ok(true) {
                        e.set_mark_words(generation, words, cx);
                    }
                    taken
                });
                match taken {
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
