//! Record navigation keeps an independent cursor for each viewer.
use super::*;
use hbs_runs::debug::{DebugCommand, RecordedLimit, RecordedPosition, RecordedWalk};
use hbs_schema::{ScopeSeg, StepRef};
use hbs_text::{LineLink, compare_lines};
use hbs_workspace::{Breakpoints, DocumentSnapshot};
use std::collections::HashSet;

fn actions(lang: hbs_ui::UiLanguage) -> [(DebugCommand, &'static str, &'static str); 5] {
    [
        (
            DebugCommand::Continue,
            "record-continue",
            lang.label("Continue", "계속"),
        ),
        (DebugCommand::StepOver, "record-over", "Step Over"),
        (DebugCommand::StepIn, "record-in", "Step In"),
        (DebugCommand::StepOut, "record-out", "Step Out"),
        (
            DebugCommand::Stop,
            "record-end",
            lang.label("Go to end of record", "기록 끝으로"),
        ),
    ]
}

fn marks(
    lang: hbs_ui::UiLanguage,
    walk: &RecordedWalk,
    record: &RunResults,
    documents: &[(Arc<DocumentSnapshot>, Arc<Breakpoints>)],
    aliases: &HashMap<Arc<Path>, DocumentId>,
) -> Result<HashSet<StepRef>, String> {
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
                .map_err(|e| e.message_in(crate::model_language(lang)))?
                .ok_or(lang.label("Recorded input bytes unavailable", "기록 입력 바이트 없음"))?;
            let links = compare_lines(&old, &doc.text).map_err(|_| {
                lang.label(
                    "Unavailable (comparison limit exceeded)",
                    "쓸 수 없음(비교 한도를 넘음)",
                )
                .to_owned()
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
    pub(super) fn update_position(&mut self) {
        let lang = self.language;
        self.frame.position = self
            .cursor
            .as_ref()
            .and_then(|walk| walk.current().cloned());
        self.position_label = self.cursor.as_ref().and_then(|walk| {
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
            Some(
                hbs_ui::ui_format!(
                    lang,
                    "Record · {} · event {} · {} · {}",
                    "기록 · {} · 사건 {} · {} · {}",
                    words::source(lang, walk.source),
                    p.number,
                    at,
                    position
                )
                .into(),
            )
        });
    }
    pub fn record_command(
        &mut self,
        cmd: DebugCommand,
        cx: &mut Context<Self>,
    ) -> Result<(), ResultsViewError> {
        let lang = self.language;
        let unavailable = |s: &str| ResultsViewError::Unavailable(s.into());
        if self.moving {
            return Err(unavailable(
                lang.label("Locating record position", "기록 위치를 찾는 중"),
            ));
        }
        let mut walk = self.cursor.clone().ok_or_else(|| {
            unavailable(lang.label("No record position selected", "고른 기록 위치 없음"))
        })?;
        let record = self
            .record
            .clone()
            .ok_or_else(|| unavailable(lang.label("No record selected", "고른 기록 없음")))?;
        let docs = self.services.documents.read(cx);
        let documents = docs
            .ids()
            .into_iter()
            .filter_map(|id| Some((docs.snapshot(id)?, docs.breakpoints(id)?)))
            .collect::<Vec<_>>();
        let aliases = self.aliases.clone();
        let g = self.generation;
        let task = cx.background_spawn(async move {
            let marks = if cmd == DebugCommand::Stop {
                HashSet::new()
            } else {
                marks(lang, &walk, &record, &documents, &aliases)?
            };
            walk.advance(cmd, &marks).map_err(|e| {
                match e {
                    RecordedLimit::Incomplete => {
                        lang.label("Incomplete record", crate::RECORD_INCOMPLETE)
                    }
                    RecordedLimit::NothingRunning => {
                        lang.label("No running target", "실행 중인 대상 없음")
                    }
                    RecordedLimit::End => lang.label("End of record", "기록 끝"),
                }
                .to_owned()
            })?;
            Ok::<_, String>(walk)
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
                        this.frame.message = None;
                    }
                    Err(e) => this.notice(e, cx),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
        Ok(())
    }
    pub fn follow_position(&mut self, cx: &mut Context<Self>) -> Result<(), ResultsViewError> {
        let lang = self.language;
        let reason = |s: &str| ResultsViewError::Unavailable(s.into());
        let step = self
            .frame
            .position
            .as_ref()
            .and_then(|p| p.step.as_ref())
            .ok_or_else(|| {
                reason(lang.label(
                    "No source line at the selected record position",
                    "고른 기록 위치에 원본 줄 없음",
                ))
            })?;
        let record = self
            .record
            .as_ref()
            .ok_or_else(|| reason(lang.label("No record selected", "고른 기록 없음")))?;
        let path: Arc<Path> = record
            .input_path(&step.input)
            .filter(|p| p.is_absolute())
            .ok_or_else(|| {
                reason(lang.label(
                    "Original path unavailable in record",
                    "기록의 원본 경로 없음",
                ))
            })?
            .as_ref()
            .into();
        let bytes = record
            .input_text(&step.input)
            .map_err(ResultsViewError::Record)?
            .ok_or_else(|| {
                reason(lang.label(
                    "Original bytes unavailable in record",
                    "기록의 원본 바이트 없음",
                ))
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
    pub(super) fn record_toolbar(&self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        let lang = self.language;
        let position = self.frame.position.as_ref()?;
        let end = position.position == RecordedPosition::End;
        let generation = self.generation;
        let mut controls = div().flex().flex_wrap();
        for (i, (cmd, id, label)) in actions(lang).into_iter().enumerate() {
            let view = cx.weak_entity();
            controls = controls.child(
                hbs_ui::Button::new(id, label, &self.actions[i], self.appearance.clone())
                    .disabled(end || self.moving)
                    .on_activate(move |_, cx| {
                        let _ = view.update(cx, |v, cx| {
                            if v.generation == generation
                                && let Err(e) = v.record_command(cmd, cx)
                            {
                                v.notice(e.text_in(v.language), cx);
                            }
                        });
                    }),
            );
        }
        let view = cx.weak_entity();
        controls = controls.child(
            hbs_ui::Button::new(
                "record-source",
                lang.label("Source line", "원본 줄"),
                &self.actions[5],
                self.appearance.clone(),
            )
            .disabled(position.step.is_none() || self.moving)
            .on_activate(move |_, cx| {
                let _ = view.update(cx, |v, cx| {
                    if v.generation == generation
                        && let Err(e) = v.follow_position(cx)
                    {
                        v.notice(e.text_in(v.language), cx);
                    }
                });
            }),
        );
        Some(
            div()
                .flex()
                .flex_col()
                .children(self.position_label.clone())
                .child(controls)
                .into_any_element(),
        )
    }
}
