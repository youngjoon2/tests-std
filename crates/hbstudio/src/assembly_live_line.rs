//! Reveal a halted engine position only in the saved document with its exact input bytes.
use super::Assembly;
use crate::NoticeLevel;
use gpui::{AppContext, Context};
use hbs_runs::{DebugChanged, DebugState, Known, Phase, RunId, RunView};
use hbs_workspace::{DocumentId, NavTarget, OpenRequest};
use std::{collections::HashMap, sync::Arc};

pub(super) struct Halt {
    run: RunId,
    debug: Arc<DebugChanged>,
}
#[derive(Default)]
pub(super) struct LiveLine {
    observed: Option<(RunId, u64)>,
    desired: Option<(RunId, u64)>,
    pub(super) opening: HashMap<OpenRequest, Halt>,
}
impl LiveLine {
    pub(super) fn supersede(&mut self) {
        self.desired = None;
    }
    pub(super) fn current(&self, place: &Halt) -> bool {
        self.desired == Some((place.run, place.debug.token))
    }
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
            self.live_line.supersede();
            return;
        };
        let key = (run.id, debug.token);
        if self.live_line.observed == Some(key) {
            return;
        }
        self.live_line.observed = Some(key);
        self.live_line.desired = Some(key);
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
        let open = self
            .models
            .documents
            .update(cx, |d, cx| d.open(&file.path, cx));
        match open {
            Ok(request) => {
                self.live_line.opening.insert(
                    request,
                    Halt {
                        run: run.id,
                        debug: debug.clone(),
                    },
                );
            }
            Err(e) => self.translated_notice(
                NoticeLevel::Warning,
                |lang| crate::text::open_failed_text_in(lang, &file.path, &e),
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
        let debug = place.debug.clone();
        let target = cx.background_spawn(async move {
            let row = hbs_workspace::live_source_row(&doc, debug.step.as_ref()?)?;
            Some(doc.text.lines().get(row)?.id)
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
                if let Some(line) = line.filter(|_| same) {
                    if let Err(e) = this.try_show_document(id, &NavTarget::Line(line), true, cx) {
                        this.error_notice(NoticeLevel::Warning, &e, cx);
                    }
                } else {
                    this.translated_notice(
                        NoticeLevel::Warning,
                        |lang| {
                            lang.label(
                                "The execution location does not match the saved source",
                                "실행 위치와 저장 원문이 일치하지 않음",
                            )
                        },
                        cx,
                    );
                }
            });
        })
        .detach();
    }
}
