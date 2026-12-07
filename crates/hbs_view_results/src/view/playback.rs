//! Record navigation keeps an independent cursor for each viewer.
use super::*;
use crate::RecordAction;
use hbs_runs::debug::{DebugCommand, RecordedLimit, RecordedPosition, RecordedWalk};
use hbs_schema::{ScopeSeg, StepRef};
use hbs_text::{LineLink, compare_lines};
use hbs_ui::UiPhrase;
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
        self.frame.walking = self.walk_open;
        let link = self
            .walk_link
            .as_ref()
            .filter(|(moves, _)| *moves == self.walk_moves)
            .map(|(_, words)| words.text(crate::model_language(lang)).to_owned());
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
            // The open walk's line in the document now, as the host found it (package UXR-W3K,
            // `ux.md` 7.2): `옮겨짐`, `사라짐`, or why it could not be compared.
            if let Some(link) = &link {
                label.push_str(&format!(" · {link}"));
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
        // A walk move of this view opens the walk (contract change UXR-C4, `ux.md` 7.2): the
        // debug keys then walk it wherever the focus goes.
        if !self.walk_open {
            self.walk_open = true;
            self.walk_moves += 1;
            self.update_position();
        }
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
                        this.message = None;
                        this.walk_moved(cx);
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
    /// The file and the bytes the run read for the line `step` of the record shown.
    fn recorded_file(
        &self,
        step: &StepRef,
    ) -> Result<(Arc<Path>, Arc<hbs_text::TextDocument>), ResultsViewError> {
        let reason = ResultsViewError::unavailable;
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
        Ok((path, bytes))
    }
    pub fn follow_position(&mut self, cx: &mut Context<Self>) -> Result<(), ResultsViewError> {
        let step = self
            .frame
            .position
            .as_ref()
            .and_then(|p| p.step.as_ref())
            .ok_or_else(|| {
                ResultsViewError::unavailable(
                    "no source line at the selected record position",
                    "고른 기록 위치에 원본 줄 없음",
                )
            })?;
        let (path, bytes) = self.recorded_file(step)?;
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

/// The selected record row has no row to walk from (package UXR-W3K).
const NO_ROW: UiPhrase = UiPhrase::new("no row selected", "고른 행 없음");
/// The selected row is no line the record walk stands at: an unrun test, a row of the
/// record's head (package UXR-W3K).
const NO_WALK_POINT: UiPhrase = UiPhrase::new(
    "the record walk does not stand at this row's line",
    "기록 걷기가 이 행의 줄에 서지 않음",
);

impl ResultsView {
    /// Whether the record walk is open (contract change UXR-C4, `ux.md` 7.2): while it is, the
    /// host gives this view the debug keys wherever the focus is.
    pub fn walk_open(&self) -> bool {
        self.walk_open
    }
    /// Closes the record walk (`ux.md` 7.2: `Shift+F5` with no run in progress, the start of a
    /// run, the opening of a plan replay). Where it stood stays the record's position: a walk
    /// move of this view opens it again from there. Nothing when it is closed.
    pub fn close_walk(&mut self, cx: &mut Context<Self>) {
        if !self.walk_open {
            return;
        }
        self.walk_open = false;
        self.walk_moves += 1;
        self.walk_link = None;
        self.update_position();
        cx.notify();
    }
    /// Where the open walk stands, for the host that shows its line in the source; `None` while
    /// the walk is closed or a move is being worked out.
    pub fn walk_target(&self) -> Option<crate::WalkTarget> {
        if !self.walk_open || self.moving {
            return None;
        }
        let step = self.frame.position.as_ref().and_then(|p| p.step.as_ref());
        let line = step.map(|step| {
            self.recorded_file(step)
                .map(|(path, recorded)| crate::WalkLine {
                    path,
                    recorded,
                    line: step.line,
                })
                .map_err(|error| crate::said(|lang| error.text_in(lang)))
        });
        Some(crate::WalkTarget {
            moves: self.walk_moves,
            line,
        })
    }
    /// What the host found of the walk's line in the document now, for the place of `moves`
    /// ([`crate::WalkTarget::moves`]): the word `옮겨짐` or `사라짐`, or why it could not compare;
    /// `None` for a line that is the same. The position line says it (`ux.md` 7.2). Words for
    /// another place are dropped.
    pub fn set_walk_link(
        &mut self,
        moves: u64,
        words: Option<LocalizedText>,
        cx: &mut Context<Self>,
    ) {
        if moves != self.walk_moves {
            return;
        }
        let link = words.map(|words| (moves, words));
        if self.walk_link != link {
            self.walk_link = link;
            self.update_position();
            cx.notify();
        }
    }
    /// Why `여기서 기록 걷기` cannot open the walk at the selected row now, in both languages;
    /// `None` while it can (`ux.md` 7.2 「판정 행에서 연다」).
    pub fn walk_from_reason(&self) -> Option<UiPhrase> {
        if self.record.is_none() {
            return Some(super::actions::NO_RECORD);
        }
        if self.cursor.is_none() {
            return Some(super::actions::NO_POSITION);
        }
        if self.moving {
            return Some(super::actions::MOVING);
        }
        match self.row_selected {
            None => Some(NO_ROW),
            Some(item) => self.walk_point_of(item).err(),
        }
    }
    /// `여기서 기록 걷기` / `Walk the record from here` (contract change UXR-C4, `ux.md` 7.2): opens
    /// the record walk at the line of the selected row, a failed verdict row or a passed one
    /// alike, as the first move of a walk. The row stays selected; the focus is the caller's.
    pub fn walk_from_selected(&mut self, cx: &mut Context<Self>) -> Result<(), ResultsViewError> {
        if let Some(reason) = self.walk_from_reason() {
            return Err(ResultsViewError::Unavailable(crate::said(|lang| {
                reason.text(lang).to_owned()
            })));
        }
        let index = self
            .row_selected
            .ok_or(NO_ROW)
            .and_then(|item| self.walk_point_of(item))
            .map_err(|reason| {
                ResultsViewError::Unavailable(crate::said(|lang| reason.text(lang).to_owned()))
            })?;
        if let Some(cursor) = self.cursor.as_mut() {
            cursor.select(index);
        }
        self.walk_open = true;
        self.message = None;
        self.walk_moved(cx);
        Ok(())
    }
    /// The walk's point at the line of the record row of item `item`: the first point at its
    /// line, else the point of its verdict event.
    fn walk_point_of(&self, item: usize) -> Result<usize, UiPhrase> {
        let walk = self.cursor.as_ref().ok_or(super::actions::NO_POSITION)?;
        let shown = self.frame.shown.as_ref().ok_or(super::actions::SEARCHING)?;
        let item = self.rows_data.items.get(item).ok_or(NO_ROW)?;
        let (step, events): (&StepRef, Vec<u64>) = match (item.result, item.cause) {
            (Some(i), _) => {
                let row = shown.rows.get(i).ok_or(NO_WALK_POINT)?;
                (&row.step, row.evidence.iter().map(|e| e.number).collect())
            }
            (None, Some(i)) => (&shown.causes.get(i).ok_or(NO_WALK_POINT)?.step, Vec::new()),
            (None, None) => return Err(NO_WALK_POINT),
        };
        walk.index_at_step(step)
            .or_else(|| events.into_iter().find_map(|n| walk.index_of_event(n)))
            .ok_or(NO_WALK_POINT)
    }
    /// The open walk moved (or opened at a row): the record's row of its line is selected and
    /// brought into view (`ux.md` 7.2 「따라온다」), the words of the line the host found before
    /// are dropped, and the position line is said again.
    fn walk_moved(&mut self, cx: &mut Context<Self>) {
        self.walk_moves += 1;
        self.walk_link = None;
        self.update_position();
        if self.walk_open
            && let Some(target) = self.walk_row()
        {
            self.select_item(target, cx);
        }
        cx.notify();
    }
    /// The item of the record row of the walk's place: the first result row of its line, else
    /// the first cause row of its line, else the result row whose verdict is its event. `None`
    /// when no row is of it (a line that judged nothing).
    fn walk_row(&self) -> Option<usize> {
        let point = self.cursor.as_ref()?.current()?;
        let shown = self.frame.shown.as_ref()?;
        let items = &self.rows_data.items;
        let step = point.step.as_ref()?;
        let of_result = |test: &dyn Fn(&crate::ResultRowRecord) -> bool| {
            items.iter().position(|item| {
                item.result
                    .and_then(|i| shown.rows.get(i))
                    .is_some_and(test)
            })
        };
        of_result(&|row| row.step == *step)
            .or_else(|| {
                items.iter().position(|item| {
                    item.cause
                        .and_then(|i| shown.causes.get(i))
                        .is_some_and(|row| row.step == *step)
                })
            })
            .or_else(|| of_result(&|row| row.evidence.iter().any(|e| e.number == point.number)))
    }
}
