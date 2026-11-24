//! Record navigation keeps an independent cursor for each viewer.
use super::*;
use hbs_runs::debug::{DebugCommand, RecordedLimit, RecordedPosition, RecordedWalk};
use hbs_schema::{ScopeSeg, StepRef};
use hbs_text::{LineLink, compare_lines};
use hbs_workspace::{Breakpoints, DocumentSnapshot};
use std::collections::HashSet;

const ACTIONS: [(DebugCommand, &str, &str); 5] = [
    (DebugCommand::Continue, "record-continue", "계속"),
    (DebugCommand::StepOver, "record-over", "Step Over"),
    (DebugCommand::StepIn, "record-in", "Step In"),
    (DebugCommand::StepOut, "record-out", "Step Out"),
    (DebugCommand::Stop, "record-end", "기록 끝으로"),
];

fn marks(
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
            let Some(path) = record::input_path(record, &input.digest) else {
                continue;
            };
            if path != doc.path.as_ref() && aliases.get(path) != Some(&doc.id) {
                continue;
            }
            let old = record
                .input_text(&input.digest)
                .map_err(|e| e.to_string())?
                .ok_or("기록 입력 바이트 없음")?;
            let links = compare_lines(&old, &doc.text)
                .map_err(|_| "쓸 수 없음(비교 한도를 넘음)".to_owned())?;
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
        self.frame.position = self
            .cursor
            .as_ref()
            .and_then(|walk| walk.current().cloned());
        self.position_label = self.cursor.as_ref().and_then(|walk| {
            let p = walk.current()?;
            let at = p
                .time
                .zip(p.clock)
                .map(|(n, c)| format!("{} ns · {} 시계", n.0, words::clock(c)))
                .unwrap_or_else(|| "시각 알 수 없음".into());
            let position = match &p.position {
                RecordedPosition::End => "기록 끝".into(),
                RecordedPosition::Frames(frames) => frames
                    .iter()
                    .map(|f| {
                        if f.iteration.is_empty() {
                            f.title.clone()
                        } else {
                            format!(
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
                format!(
                    "기록 · {} · 사건 {} · {} · {}",
                    words::source(walk.source),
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
        let unavailable = |s: &str| ResultsViewError::Unavailable(s.into());
        if self.moving {
            return Err(unavailable("기록 위치를 찾는 중"));
        }
        let mut walk = self
            .cursor
            .clone()
            .ok_or_else(|| unavailable("고른 기록 위치 없음"))?;
        let record = self
            .record
            .clone()
            .ok_or_else(|| unavailable("고른 기록 없음"))?;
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
                marks(&walk, &record, &documents, &aliases)?
            };
            walk.advance(cmd, &marks).map_err(|e| {
                match e {
                    RecordedLimit::Incomplete => crate::RECORD_INCOMPLETE,
                    RecordedLimit::NothingRunning => "실행 중인 대상 없음",
                    RecordedLimit::End => "기록 끝",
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
        let reason = |s: &str| ResultsViewError::Unavailable(s.into());
        let step = self
            .frame
            .position
            .as_ref()
            .and_then(|p| p.step.as_ref())
            .ok_or_else(|| reason("고른 기록 위치에 원본 줄 없음"))?;
        let record = self
            .record
            .as_ref()
            .ok_or_else(|| reason("고른 기록 없음"))?;
        let path: Arc<Path> = record::input_path(record, &step.input)
            .filter(|p| p.is_absolute())
            .ok_or_else(|| reason("기록의 원본 경로 없음"))?
            .into();
        let bytes = record
            .input_text(&step.input)
            .map_err(|e| ResultsViewError::Unavailable(e.to_string().into()))?
            .ok_or_else(|| reason("기록의 원본 바이트 없음"))?;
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
        let position = self.frame.position.as_ref()?;
        let end = position.position == RecordedPosition::End;
        let generation = self.generation;
        let mut controls = div().flex().flex_wrap();
        for (i, (cmd, id, label)) in ACTIONS.into_iter().enumerate() {
            let view = cx.weak_entity();
            controls = controls.child(
                hbs_ui::Button::new(id, label, &self.actions[i], self.appearance.clone())
                    .disabled(end || self.moving)
                    .on_activate(move |_, cx| {
                        let _ = view.update(cx, |v, cx| {
                            if v.generation == generation
                                && let Err(e) = v.record_command(cmd, cx)
                            {
                                v.notice(e.to_string(), cx);
                            }
                        });
                    }),
            );
        }
        let view = cx.weak_entity();
        controls = controls.child(
            hbs_ui::Button::new(
                "record-source",
                "원본 줄",
                &self.actions[5],
                self.appearance.clone(),
            )
            .disabled(position.step.is_none() || self.moving)
            .on_activate(move |_, cx| {
                let _ = view.update(cx, |v, cx| {
                    if v.generation == generation
                        && let Err(e) = v.follow_position(cx)
                    {
                        v.notice(e.to_string(), cx);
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
