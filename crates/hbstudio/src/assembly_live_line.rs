//! Reveal a halted engine position only in the saved document with its exact input bytes, and
//! the plan replay's place in the document whose plan it walks (FX-REPLAY).
use super::Assembly;
use crate::NoticeLevel;
use gpui::{AppContext, Context};
use hbs_runs::{DebugState, Known, Phase, RunId, RunView};
use hbs_schema::{StepRef, language::LocalizedText};
use hbs_text::LineId;
use hbs_workspace::{DocumentId, NavTarget, OpenRequest, SelectionSnapshot, ViewTag};
use std::{collections::HashMap, path::Path, sync::Arc};

/// Whose place a reveal shows: a halted run's (its id and observation token) or the plan
/// replay's (the number of its change).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Origin {
    Run(RunId, u64),
    Plan(u64),
}
pub(super) struct Halt {
    origin: Origin,
    step: Arc<StepRef>,
}
#[derive(Default)]
pub(super) struct LiveLine {
    observed: Option<(RunId, u64)>,
    desired: Option<Origin>,
    pub(super) opening: HashMap<OpenRequest, Halt>,
    /// The number of the plan replay's last change, and the shared selection's tag of its
    /// reveals (FX-REPLAY).
    plan_changes: u64,
    plan_tag: Option<ViewTag>,
    /// The document whose views show the plan replay's place now.
    marked: Option<DocumentId>,
    /// The plan replay's place as the source views hold it: its document, line and words.
    plan_mark: Option<(DocumentId, Option<LineId>, LocalizedText)>,
    /// The open record walk's place in the source (package UXR-W3K, `ux.md` 7.2): its document,
    /// line and words `기록 · {n}줄`. The walk and a replay are never open together; the source
    /// shows the replay's place before the walk's.
    record_mark: Option<(DocumentId, LineId, LocalizedText)>,
}
impl LiveLine {
    pub(super) fn supersede(&mut self) {
        self.desired = None;
    }
    /// A run that is not halted shows no place: a reveal of a run that waits is dropped. The
    /// plan replay's waits on.
    fn supersede_run(&mut self) {
        if matches!(self.desired, Some(Origin::Run(..))) {
            self.desired = None;
        }
    }
    pub(super) fn current(&self, place: &Halt) -> bool {
        self.desired == Some(place.origin)
    }
    /// The document whose source shows the record walk's place now.
    pub(super) fn record_marked(&self) -> Option<DocumentId> {
        self.record_mark.as_ref().map(|(document, _, _)| *document)
    }
}
/// The words of the plan replay's place in a document's views: the position word `계획` with
/// its line, or `계획 · 낡음` without one (`ux.md` 3).
pub(super) fn plan_words(line: Option<usize>) -> LocalizedText {
    use hbs_schema::language::{Language, StatusWord};
    let words = |lang: Language| {
        let plan = hbs_plan::words::POSITION.text(lang);
        match line {
            Some(number) => {
                hbs_schema::human_format!(lang, "{plan} · line {number}", "{plan} · {number}줄")
            }
            None => format!("{plan} · {}", StatusWord::Stale.text(lang)),
        }
    };
    let [english, korean] = [Language::English, Language::Korean].map(words);
    LocalizedText { english, korean }
}
impl Assembly {
    pub(super) fn track_live_line(&mut self, run: &RunView, cx: &mut Context<Self>) {
        let Some(debug) = run.debug.as_ref().filter(|debug| {
            run.phase == Phase::Running
                && matches!(
                    debug.state,
                    Known::Known(
                        DebugState::AtBreakpoint | DebugState::Paused | DebugState::AtFailure
                    )
                )
        }) else {
            self.live_line.supersede_run();
            return;
        };
        let key = (run.id, debug.token);
        if self.live_line.observed == Some(key) {
            return;
        }
        self.live_line.observed = Some(key);
        let origin = Origin::Run(run.id, debug.token);
        self.live_line.desired = Some(origin);
        let Some(step) = &debug.step else {
            return;
        };
        let mut files = std::iter::once(&run.request.file)
            .chain(run.request.inputs.iter())
            .filter(|f| f.digest == step.input);
        let Some(file) = files.next() else {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    lang.label(
                        "No input file for the current execution location",
                        "실행 위치의 입력 파일 없음",
                    )
                },
                cx,
            );
            return;
        };
        if files.any(|f| f.path != file.path) {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    lang.label(
                        "Multiple input files for the current execution location",
                        "실행 위치의 입력 파일이 여러 개임",
                    )
                },
                cx,
            );
            return;
        }
        let path = file.path.clone();
        self.open_halt(&path, origin, Arc::new(step.clone()), cx);
    }
    /// Asks the documents service for the file of a place; its answer reveals the place.
    fn open_halt(
        &mut self,
        path: &Path,
        origin: Origin,
        step: Arc<StepRef>,
        cx: &mut Context<Self>,
    ) {
        let open = self.models.documents.update(cx, |d, cx| d.open(path, cx));
        match open {
            Ok(request) => {
                self.live_line
                    .opening
                    .insert(request, Halt { origin, step });
            }
            Err(e) => self.translated_notice(
                NoticeLevel::Warning,
                |lang| crate::text::open_failed_text_in(lang, path, &e),
                cx,
            ),
        }
    }
    pub(super) fn match_live_line(&mut self, place: Halt, id: DocumentId, cx: &mut Context<Self>) {
        if !self.live_line.current(&place) {
            return;
        }
        let Some(doc) = self.models.documents.read(cx).snapshot(id) else {
            return;
        };
        let revision = doc.revision;
        let step = place.step.clone();
        // The bytes of the document must be the place's bytes (its digest), on the background
        // executor: a document with other bytes gets no place.
        let target = cx.background_spawn(async move {
            let row = hbs_workspace::live_source_row(&doc, &step)?;
            Some((row, doc.text.lines().get(row)?.id))
        });
        cx.spawn(async move |this, cx| {
            let line = target.await;
            let _ = this.update(cx, |this, cx| {
                if !this.live_line.current(&place) {
                    return;
                }
                let same = this
                    .models
                    .documents
                    .read(cx)
                    .snapshot(id)
                    .is_some_and(|doc| !doc.dirty && doc.revision == revision);
                match (place.origin, line.filter(|_| same)) {
                    (Origin::Run(..), Some((_, line))) => {
                        if let Err(e) = this.try_show_document(id, &NavTarget::Line(line), true, cx)
                        {
                            this.error_notice(NoticeLevel::Warning, &e, cx);
                        }
                    }
                    (Origin::Run(..), None) => this.translated_notice(
                        NoticeLevel::Warning,
                        |lang| {
                            lang.label(
                                "The execution location does not match the saved source",
                                "실행 위치와 저장 원문이 일치하지 않음",
                            )
                        },
                        cx,
                    ),
                    (Origin::Plan(_), Some((row, line))) => {
                        this.show_plan_line(id, row, line, revision, cx)
                    }
                    (Origin::Plan(_), None) => this.translated_notice(
                        NoticeLevel::Warning,
                        |lang| {
                            lang.label(
                                "The plan replay position does not match the source",
                                "계획 재생 위치와 원문이 일치하지 않음",
                            )
                        },
                        cx,
                    ),
                }
            });
        })
        .detach();
    }

    /// The run panel's plan replay changed (FX-REPLAY): its place is revealed in the document of
    /// its line, and marked there in the source's gutter, the step cards and the diagram with the
    /// word `계획`. A stale replay keeps its words (`계획 · 낡음`) and loses its mark; an ended
    /// one leaves nothing.
    pub(super) fn plan_replay_changed(&mut self, cx: &mut Context<Self>) {
        self.live_line.plan_changes += 1;
        let frame = self.run_panel().and_then(|panel| panel.read(cx).replay());
        let Some(frame) = frame else {
            if matches!(self.live_line.desired, Some(Origin::Plan(_))) {
                self.live_line.desired = None;
            }
            self.mark_plan(None, None, None, cx);
            return;
        };
        // An open plan replay closes the record walk (contract change UXR-C4, `ux.md` 7.2): one
        // key walks one thing.
        if let Some(results) = self.results_view()
            && results.read(cx).walk_open()
        {
            results.update(cx, |view, cx| view.close_walk(cx));
        }
        let place = frame.step.clone().zip(frame.file.clone());
        match place.filter(|_| !frame.stale) {
            Some((step, path)) => {
                let origin = Origin::Plan(self.live_line.plan_changes);
                self.live_line.desired = Some(origin);
                self.open_halt(&path, origin, Arc::new(step), cx);
            }
            None => {
                if matches!(self.live_line.desired, Some(Origin::Plan(_))) {
                    self.live_line.desired = None;
                }
                // Stale, at the end or without a known place: the words only, in the document
                // that showed the place (else the replay's own document).
                let document = self.live_line.marked.unwrap_or(frame.document);
                let words = frame.stale.then(|| plan_words(None));
                self.mark_plan(Some(document), None, words, cx);
            }
        }
    }

    /// Shows the replay's line `line` of the document `id`: its tab comes forward in the
    /// subview it shows, and the line becomes the shared selection, which the source, the step
    /// cards and the diagram follow, as they follow a running position's reveal.
    fn show_plan_line(
        &mut self,
        id: DocumentId,
        row: usize,
        line: LineId,
        revision: hbs_text::Revision,
        cx: &mut Context<Self>,
    ) {
        if let Err(e) = self.try_show_document(id, &NavTarget::Start, false, cx) {
            self.error_notice(NoticeLevel::Warning, &e, cx);
        }
        let navigator = self.models.navigator.clone();
        let tag = *self
            .live_line
            .plan_tag
            .get_or_insert_with(|| navigator.update(cx, |n, _| n.new_tag()));
        navigator.update(cx, |n, cx| {
            n.select(
                SelectionSnapshot {
                    document: id,
                    line,
                    range: None,
                    revision,
                    by: tag,
                },
                cx,
            )
        });
        self.mark_plan(Some(id), Some(line), Some(plan_words(Some(row + 1))), cx);
    }

    /// Gives the plan replay's place to the views of every open document: `line` and `words` to
    /// those of `document`, nothing to the others. A source without the replay's place shows the
    /// record walk's when it has it ([`Assembly::give_source_places`]).
    fn mark_plan(
        &mut self,
        document: Option<DocumentId>,
        line: Option<LineId>,
        words: Option<LocalizedText>,
        cx: &mut Context<Self>,
    ) {
        self.live_line.marked = document.filter(|_| words.is_some());
        self.live_line.plan_mark = document.zip(words.clone()).map(|(d, w)| (d, line, w));
        self.give_source_places(cx);
        let tabs: Vec<_> = self
            .tabs
            .iter()
            .map(|(id, open)| (*id, open.steps.clone(), open.diagram.clone()))
            .collect();
        for (id, steps, diagram) in tabs {
            let (line, words) = if Some(id) == document {
                (line, words.clone())
            } else {
                (None, None)
            };
            if let Some(steps) = steps {
                steps.update(cx, |v, cx| v.set_plan_position(line, words.clone(), cx));
            }
            if let Some(diagram) = diagram {
                diagram.update(cx, |v, cx| v.set_plan_position(line, words, cx));
            }
        }
    }

    /// Gives the record walk's place to the source views (package UXR-W3K, `ux.md` 7.2): `mark`
    /// is its document, line and words, `None` when the walk shows no line. The step cards and
    /// the diagram are not marked: the contract names the source.
    pub(super) fn mark_record(
        &mut self,
        mark: Option<(DocumentId, LineId, LocalizedText)>,
        cx: &mut Context<Self>,
    ) {
        if self.live_line.record_mark == mark {
            return;
        }
        self.live_line.record_mark = mark;
        self.give_source_places(cx);
    }

    /// The place each source view shows in its gutter and its words: the plan replay's in its
    /// document, else the record walk's in its document, else none. The two are never open
    /// together (contract change UXR-C4); a closing one gives its place up here.
    fn give_source_places(&mut self, cx: &mut Context<Self>) {
        let views: Vec<_> = self
            .tabs
            .iter()
            .map(|(id, open)| (*id, open.view.clone()))
            .collect();
        for (id, source) in views {
            let (line, words) = match (&self.live_line.plan_mark, &self.live_line.record_mark) {
                (Some((document, line, words)), _) if *document == id => {
                    (*line, Some(words.clone()))
                }
                (_, Some((document, line, words))) if *document == id => {
                    (Some(*line), Some(words.clone()))
                }
                _ => (None, None),
            };
            source.update(cx, |v, cx| v.set_plan_position(line, words, cx));
        }
    }
}
