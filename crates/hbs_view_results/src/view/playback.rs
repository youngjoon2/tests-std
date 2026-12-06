//! Record navigation keeps an independent cursor for each viewer.
use super::*;
use crate::RecordAction;
use hbs_runs::debug::{DebugCommand, RecordedLimit, RecordedPosition, RecordedWalk};
use hbs_schema::{ScopeSeg, StepRef};
use hbs_text::{LineLink, compare_lines};
use hbs_workspace::{Breakpoints, DocumentSnapshot};
use std::collections::HashSet;

/// A move of the record walk: one of the walk's commands, one step back, or back to the
/// record's start (FX-RES).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Walk {
    Advance(DebugCommand),
    Back,
    Start,
}

fn actions(lang: hbs_ui::UiLanguage) -> [(RecordAction, &'static str, &'static str); 7] {
    [
        (
            RecordAction::Start,
            "record-start",
            lang.label("Go to start", "처음으로"),
        ),
        (
            RecordAction::StepBack,
            "record-back",
            lang.label("Step Back", "한 걸음 뒤로"),
        ),
        (
            RecordAction::Continue,
            "record-continue",
            lang.label("Continue", "계속"),
        ),
        (RecordAction::StepOver, "record-over", "Step Over"),
        (RecordAction::StepIn, "record-in", "Step In"),
        (RecordAction::StepOut, "record-out", "Step Out"),
        (
            RecordAction::End,
            "record-end",
            lang.label("Go to end of record", "기록 끝으로"),
        ),
    ]
}

fn marks(
    walk: &RecordedWalk,
    record: &RunResults,
    documents: &[(Arc<DocumentSnapshot>, Arc<Breakpoints>)],
    aliases: &HashMap<Arc<Path>, DocumentId>,
) -> Result<HashSet<StepRef>, LocalizedText> {
    let mut steps = HashSet::new();
    for (doc, marks) in documents {
        if marks.entries().is_empty() {
            continue;
        }
        for input in record.inputs() {
            let Some(path) = record.input_path(&input.digest) else {
                continue;
            };
            if path.as_ref() != doc.path.as_ref() && aliases.get(path.as_ref()) != Some(&doc.id) {
                continue;
            }
            let old = record
                .input_text(&input.digest)
                .map_err(|e| crate::said(|lang| e.message_in(crate::model_language(lang))))?
                .ok_or_else(|| LocalizedText {
                    english: "Recorded input bytes unavailable".to_owned(),
                    korean: "기록 입력 바이트 없음".to_owned(),
                })?;
            let links = compare_lines(&old, &doc.text).map_err(|_| LocalizedText {
                english: "Unavailable (comparison limit exceeded)".to_owned(),
                korean: "쓸 수 없음(비교 한도를 넘음)".to_owned(),
            })?;
            for p in walk.points() {
                let Some(step) = p
                    .step
                    .as_ref()
                    .filter(|s| s.input == input.digest && !s.path.contains(&ScopeSeg::Teardown))
                else {
                    continue;
                };
                let Some(LineLink::Same(id) | LineLink::Moved(id)) = usize::try_from(step.line)
                    .ok()
                    .and_then(|n| n.checked_sub(1))
                    .and_then(|n| links.get(n))
                else {
                    continue;
                };
                if marks.contains(*id) {
                    let mut plain = step.clone();
                    plain.path.retain(|s| !matches!(s, ScopeSeg::Iter(_)));
                    steps.insert(plain);
                }
            }
        }
    }
    Ok(steps)
}

impl ResultsView {
    /// Commands shown in the panel's More menu. The selected records and the window language
    /// can both change between openings. The header's actions are here too (the filter, the
    /// failure navigation and the three exports), so what a narrow header hides is still there
    /// (review L11).
    pub fn more_actions(&self) -> Vec<(RecordAction, gpui::SharedString)> {
        let lang = self.language;
        [
            (
                RecordAction::FailuresOnly,
                lang.label("Failures only", "실패만 보기"),
            ),
            (
                RecordAction::PreviousFailure,
                lang.label("Previous failure row", "이전 실패"),
            ),
            (
                RecordAction::NextFailure,
                lang.label("Next failure row", "다음 실패"),
            ),
            (
                RecordAction::ExportJunit,
                lang.label("Export JUnit XML", "JUnit XML로 내보내기"),
            ),
            (
                RecordAction::ExportCsv,
                lang.label("Export CSV", "CSV로 내보내기"),
            ),
            (
                RecordAction::ExportLines,
                lang.label("Export line CSV", "줄 단위 CSV로 내보내기"),
            ),
            (
                RecordAction::SourceLine,
                lang.label("Source line", "원본 줄"),
            ),
        ]
        .into_iter()
        .map(|(action, label)| (action, gpui::SharedString::from(label)))
        .chain([(RecordAction::Remove, self.removal_label())])
        .collect()
    }

    pub(super) fn update_position(&mut self) {
        let lang = self.language;
        let record = self.record.as_deref();
        self.frame.position = self
            .cursor
            .as_ref()
            .and_then(|walk| walk.current().cloned());
        self.frame.position_words = self.cursor.as_ref().and_then(|walk| {
            let p = walk.current()?;
            let at = p
                .time
                .zip(p.clock)
                .map(|(n, c)| {
                    hbs_ui::ui_format!(
                        lang,
                        "{} · {} clock",
                        "{} · {} 시계",
                        words::nanos_text(n.0),
                        words::clock(lang, c)
                    )
                })
                .unwrap_or_else(|| lang.label("Unknown time", "시각 알 수 없음").into());
            let position = match &p.position {
                RecordedPosition::End => lang.label("End of record", "기록 끝").into(),
                RecordedPosition::Frames(frames) if frames.is_empty() => {
                    lang.label("No recorded frame", "기록된 프레임 없음").into()
                }
                RecordedPosition::Frames(frames) => frames
                    .iter()
                    .map(|f| {
                        if f.iteration.is_empty() {
                            f.title.clone()
                        } else {
                            hbs_ui::ui_format!(
                                lang,
                                "{} · iteration {}",
                                "{} · 반복 {}",
                                f.title,
                                f.iteration
                                    .iter()
                                    .map(ToString::to_string)
                                    .collect::<Vec<_>>()
                                    .join(" › ")
                            )
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" › "),
            };
            let mut label = hbs_ui::ui_format!(
                lang,
                "Record · {} · event {} · {} · {}",
                "기록 · {} · 사건 {} · {} · {}",
                words::source(lang, walk.source),
                p.number,
                at,
                position
            );
            // At a `let` line, what it took its value from (FX-UI2e): the record walk shows the
            // row's words, found by the line's number.
            if let Some(line) = record.and_then(|r| r.let_line(p.number)) {
                label.push_str(&format!(" · {}", words::binding(lang, line)));
            }
            Some(label.into())
        });
    }
    pub fn record_command(
        &mut self,
        cmd: DebugCommand,
        cx: &mut Context<Self>,
    ) -> Result<(), ResultsViewError> {
        self.walk_record(Walk::Advance(cmd), cx)
    }
    /// Moves this view's record walk on the background executor (a move can read the rest of
    /// the record). A walk only reads the record: nothing is sent to the engine or a device, and
    /// a point the walk comes back to shows what it showed before (FX-RES, judgment 97 5).
    pub(super) fn walk_record(
        &mut self,
        step: Walk,
        cx: &mut Context<Self>,
    ) -> Result<(), ResultsViewError> {
        let unavailable = ResultsViewError::unavailable;
        if self.moving {
            return Err(unavailable(
                "locating record position",
                "기록 위치를 찾는 중",
            ));
        }
        let mut walk = self
            .cursor
            .clone()
            .ok_or_else(|| unavailable("no record position selected", "고른 기록 위치 없음"))?;
        let record = self
            .record
            .clone()
            .ok_or_else(|| unavailable("no record selected", "고른 기록 없음"))?;
        let docs = self.services.documents.read(cx);
        let documents = docs
            .ids()
            .into_iter()
            .filter_map(|id| Some((docs.snapshot(id)?, docs.breakpoints(id)?)))
            .collect::<Vec<_>>();
        let aliases = self.aliases.clone();
        let g = self.generation;
        let task = cx.background_spawn(async move {
            let moved = match step {
                Walk::Advance(cmd) => {
                    let marks = if cmd == DebugCommand::Stop {
                        HashSet::new()
                    } else {
                        marks(&walk, &record, &documents, &aliases)?
                    };
                    walk.advance(cmd, &marks).map(|_| ())
                }
                Walk::Back => walk.step_back().map(|_| ()),
                Walk::Start => walk.to_start().map(|_| ()),
            };
            moved.map_err(|e| {
                crate::said(|lang| {
                    match e {
                        RecordedLimit::Incomplete => {
                            lang.label("Incomplete record", crate::RECORD_INCOMPLETE)
                        }
                        RecordedLimit::NothingRunning => {
                            lang.label("No running target", "실행 중인 대상 없음")
                        }
                        RecordedLimit::End => lang.label("End of record", "기록 끝"),
                        RecordedLimit::Start => super::actions::AT_START.text(lang),
                    }
                    .to_owned()
                })
            })?;
            Ok::<_, LocalizedText>(walk)
        });
        self.moving = true;
        cx.spawn(async move |this, cx| {
            let next = task.await;
            let _ = this.update(cx, |this, cx| {
                if this.generation != g {
                    return;
                }
                this.moving = false;
                match next {
                    Ok(cursor) => {
                        this.cursor = Some(cursor);
                        this.update_position();
                        this.message = None;
                    }
                    Err(e) => this.notice_said(e, cx),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
        Ok(())
    }
    pub fn follow_position(&mut self, cx: &mut Context<Self>) -> Result<(), ResultsViewError> {
        let reason = ResultsViewError::unavailable;
        let step = self
            .frame
            .position
            .as_ref()
            .and_then(|p| p.step.as_ref())
            .ok_or_else(|| {
                reason(
                    "no source line at the selected record position",
                    "고른 기록 위치에 원본 줄 없음",
                )
            })?;
        let record = self
            .record
            .as_ref()
            .ok_or_else(|| reason("no record selected", "고른 기록 없음"))?;
        let path: Arc<Path> = record
            .input_path(&step.input)
            .filter(|p| p.is_absolute())
            .ok_or_else(|| {
                reason(
                    "original path unavailable in record",
                    "기록의 원본 경로 없음",
                )
            })?
            .as_ref()
            .into();
        let bytes = record
            .input_text(&step.input)
            .map_err(ResultsViewError::Record)?
            .ok_or_else(|| {
                reason(
                    "original bytes unavailable in record",
                    "기록의 원본 바이트 없음",
                )
            })?;
        let number = self.services.navigator.update(cx, |nav, cx| {
            nav.request_line(path.clone(), bytes, step.line, cx)
        });
        self.pending = Some(LineRequest {
            number,
            row: None,
            path,
        });
        Ok(())
    }
    /// The record walk's buttons, when the record has a walk: they go in the view's one row of
    /// buttons (FX-RES), so that the rows keep their place.
    pub(super) fn walk_buttons(&self, cx: &mut Context<Self>) -> Vec<hbs_ui::Button> {
        let lang = self.language;
        actions(lang)
            .into_iter()
            .zip([
                Icon::GoToStart,
                Icon::StepBack,
                Icon::Run,
                Icon::StepOver,
                Icon::StepInto,
                Icon::StepOut,
                Icon::GoToEnd,
            ])
            .map(|((action, id, label), icon)| {
                let shortcut = match action {
                    RecordAction::Continue => Some("F5"),
                    RecordAction::StepOver => Some("F10"),
                    RecordAction::StepIn => Some("F11"),
                    RecordAction::StepOut => Some("Shift+F11"),
                    _ => None,
                };
                let title =
                    shortcut.map_or_else(|| label.to_owned(), |key| format!("{label} ({key})"));
                self.action_button(action, id, label, cx)
                    .icon_only(icon)
                    .tooltip_label(title)
            })
            .collect()
    }
    /// Where the record walk stands, under the buttons.
    pub(super) fn position_line(&self) -> Option<gpui::SharedString> {
        self.frame.position.as_ref()?;
        self.frame.position_words.clone()
    }
}
