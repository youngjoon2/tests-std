use super::Assembly;
use gpui::{App, AppContext, Context, Entity, Window};
use hbs_text::LineId;
use hbs_view_command::{AuthorClosed, AuthorDialog};
use hbs_workspace::DocumentId;
pub(super) const COMMAND: &str = "hbstudio.scenario.author";
impl Assembly {
    pub fn author_dialog(&self) -> Option<Entity<AuthorDialog>> {
        self.author.as_ref().map(|(view, _)| view.clone())
    }
    pub(super) fn author_focus_line(&self, id: DocumentId, cx: &App) -> Option<LineId> {
        let tab = self.tabs.get(&id)?;
        // In the steps view the editor opens on the chosen card, as its button does
        // (FR-UXA-20): the card a row belongs to, not the row.
        if self.shell.as_ref()?.read(cx).subview(&tab.tab).as_ref() == Some(&self.fixed.view_ids[1])
        {
            return tab.steps.as_ref()?.read(cx).frame(cx).card;
        }
        let frame = tab.view.read(cx).frame(cx);
        let doc = frame.text()?;
        let at = frame.selection().head;
        let i = doc.lines().partition_point(|l| l.range.end <= at);
        doc.lines()
            .get(i)
            .or_else(|| {
                doc.lines()
                    .last()
                    .filter(|l| l.ending == hbs_text::LineEnding::None)
            })
            .map(|l| l.id)
    }
    /// The analysis of `id` was published: a structure editor that waits for it opens now,
    /// unless the document was closed or another editor opened meanwhile (FR-ALL-25).
    pub(super) fn author_analysed(&mut self, id: DocumentId, cx: &mut Context<Self>) {
        let Some((waiting, line)) = self.author_waiting else {
            return;
        };
        if waiting != id {
            return;
        }
        if self.author.is_some() || !self.tabs.contains_key(&id) {
            self.author_waiting = None;
            return;
        }
        self.schedule_author(id, line, cx);
    }
    pub(super) fn schedule_author(
        &self,
        id: DocumentId,
        line: Option<LineId>,
        cx: &mut Context<Self>,
    ) {
        let Some(window) = self.main_window else {
            return;
        };
        let weak = cx.weak_entity();
        cx.defer(move |cx| {
            let _ = window.update(cx, |_, w, cx| {
                weak.update(cx, |a, cx| a.open_author(id, line, w, cx))
            });
        });
    }
    pub(super) fn open_author(
        &mut self,
        id: DocumentId,
        line: Option<LineId>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (Some(shell), Some(look), Some(analysis)) = (
            self.shell.clone(),
            self.main_appearance.clone(),
            self.models.analysis().cloned(),
        ) else {
            return;
        };
        let source = match analysis.read(cx).author_source(id) {
            Ok(v) => v,
            // The analysis is not done: the editor opens when it is, and the notice says so
            // (FR-ALL-25).
            Err(hbs_workspace::AnalysisError::AnalysisPending) => {
                self.author_waiting = Some((id, line));
                self.translated_notice(
                    crate::NoticeLevel::Warning,
                    |lang| {
                        lang.label(
                            "Scenario: Edit structure: Searching · it opens when the analysis is done",
                            "시나리오: 구조 편집: 찾는 중 · 분석이 끝나면 열립니다",
                        )
                    },
                    cx,
                );
                return;
            }
            Err(e) => {
                self.translated_notice(
                    crate::NoticeLevel::Warning,
                    |lang| {
                        hbs_workspace::document_words::analysis_error_in(
                            crate::text::model_language(lang),
                            &e,
                        )
                    },
                    cx,
                );
                return;
            }
        };
        self.author_waiting = None;
        let docs = self.models.documents.clone();
        let view = cx.new(|cx| AuthorDialog::new(source, line, docs, analysis, look, w, cx));
        let key = self.fixed.author_dialog.clone();
        let subscription = cx.subscribe_in(&view, w, move |s, _, _: &AuthorClosed, w, cx| {
            if let Some(shell) = s.shell.clone()
                && let Err(e) = shell.update(cx, |shell, cx| shell.close_dialog(&key, w, cx))
            {
                s.translated_notice(crate::NoticeLevel::Warning, |lang| e.text_in(lang), cx);
            }
            s.author = None;
        });
        match shell.update(cx, |s, cx| {
            s.open_dialog(self.fixed.author_dialog.clone(), view.clone(), w, cx)
        }) {
            Ok(()) => self.author = Some((view, subscription)),
            Err(e) => self.error_notice(crate::NoticeLevel::Warning, &e, cx),
        }
    }
}
