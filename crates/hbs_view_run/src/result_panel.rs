use crate::result_text::{Fact, Prepared, Rows, STAGES};
use gpui::{
    App, Context, Entity, FocusHandle, Focusable, PathPromptOptions, Render, ScrollHandle,
    SharedString, Subscription, Task, Window, div, prelude::*, px,
};
use hbs_project::{
    results::{ResultFileDisplay, SelectedResult},
    revision::RevisionStamp,
    rowlink::CurrentDocument,
    run::RunId,
    run_control::*,
    selection::SelectionTarget,
    workspace::{ProjectGeneration, Workspace},
};
use hbs_ui::{
    Button, FocusRegion, TruncatedLabel, UiAppearance, focus_handle, icons::Icon,
    list::VirtualList, theme::Token,
};
use std::{cell::RefCell, collections::HashMap, path::PathBuf, rc::Rc, sync::Arc};

const ACTIONS: [&str; 3] = ["RESULT 고르기", "다시 읽기", "다시 잇기"];
const UNKNOWN_ORIGIN: &str = "이 패널이 요청 당시 스냅샷을 모름: 다시 잇기 필요";

#[derive(Clone)]
pub(crate) struct DisplayToken {
    generation: ProjectGeneration,
    control: Arc<ControlSnapshot>,
    results: Arc<ResultControlSnapshot>,
    id: Option<RunId>,
}

struct Capture {
    serial: u64,
    stamp: Option<RevisionStamp>,
    previous: Option<Arc<SelectedResult>>,
    observed: Vec<ResultRequestId>,
    action: ResultAction,
    completed: bool,
}
struct Origin {
    selected: Arc<SelectedResult>,
    stamp: Option<RevisionStamp>,
}
#[derive(Default)]
struct Display {
    prepared: Option<Arc<Prepared>>,
    details: Vec<Fact>,
    rows: Rows,
    operations: Vec<Fact>,
}

pub(crate) struct ResultPanel {
    workspace: Entity<Workspace>,
    control: Entity<RunControlService>,
    appearance: Entity<UiAppearance>,
    region: FocusRegion,
    pub(crate) buttons: [FocusHandle; 13],
    pub(crate) lists: [Entity<VirtualList>; 5],
    display: Rc<RefCell<Display>>,
    token: DisplayToken,
    id: Option<RunId>,
    part: Option<usize>,
    candidate: Option<usize>,
    pub(crate) notice: SharedString,
    pub(crate) selection_reason: SharedString,
    source_number: SharedString,
    source_raw: SharedString,
    picker: bool,
    serial: u64,
    captures: HashMap<u64, Capture>,
    origins: HashMap<u64, Origin>,
    task: Option<Task<()>>,
    scroll: ScrollHandle,
    document: Option<Subscription>,
    _subscriptions: Vec<Subscription>,
}
impl Focusable for ResultPanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.region.focus_handle()
    }
}
impl ResultPanel {
    pub fn new(
        workspace: Entity<Workspace>,
        control: Entity<RunControlService>,
        appearance: Entity<UiAppearance>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let token = DisplayToken {
            generation: workspace.read(cx).project_generation().clone(),
            control: control.read(cx).snapshot().clone(),
            results: control.read(cx).result_snapshot().clone(),
            id: None,
        };
        let display = Rc::new(RefCell::new(Display::default()));
        let lists = std::array::from_fn(|kind| {
            let display = display.clone();
            let look = appearance.clone();
            cx.new(|cx| {
                let mut list = VirtualList::new(
                    0,
                    "제공 안 됨",
                    appearance.clone(),
                    [8, 11, 12, 16, 17][kind],
                    move |index, style, _, _| {
                        let data = display.borrow();
                        let fact = match kind {
                            0 => data
                                .prepared
                                .as_ref()
                                .filter(|p| index < p.count())
                                .map(|p| p.fact(index)),
                            1 => data.details.get(index).cloned(),
                            2 => data
                                .prepared
                                .as_ref()
                                .and_then(|p| p.links())
                                .and_then(|l| data.rows.row(index).and_then(|id| l.source.row(id)))
                                .map(|r| Fact::new("실행 당시 행", r.raw)),
                            3 => data
                                .prepared
                                .as_ref()
                                .and_then(|p| p.result.text.reasons.get(index))
                                .map(|r| Fact::new(r.source_text, &r.description)),
                            _ => data.operations.get(index).cloned(),
                        };
                        let Some(fact) = fact else {
                            return div().into_any_element();
                        };
                        observed(
                            div()
                                .flex()
                                .size_full()
                                .min_w_0()
                                .items_center()
                                .child(Icon::Info.draw(
                                    style.theme,
                                    Token::IconMuted,
                                    style.metrics,
                                ))
                                .child(fact.name.clone())
                                .child(TruncatedLabel::new(
                                    ("result-value", index),
                                    fact.value.clone(),
                                    look.clone(),
                                )),
                            &fact,
                        )
                        .into_any_element()
                    },
                    cx,
                );
                list.set_scrollbar(true, cx);
                list
            })
        });
        let buttons = [0, 1, 2, 3, 4, 5, 6, 7, 9, 10, 13, 14, 15].map(|i| focus_handle(i, cx));
        let mut subscriptions = vec![
            cx.observe(&control, |p, _, cx| p.refresh(cx)),
            cx.observe(&workspace, |p, _, cx| {
                p.observe_document(cx);
                p.refresh(cx);
            }),
            cx.observe(&appearance, |_, _, cx| cx.notify()),
            cx.subscribe(&lists[0], |p, _, e: &hbs_ui::list::ListSelection, cx| {
                p.choose_main(e.index, cx)
            }),
            cx.subscribe(&lists[2], |p, _, e: &hbs_ui::list::ListSelection, cx| {
                p.choose_candidate(e.index, cx)
            }),
        ];
        for (i, focus) in buttons.iter().enumerate() {
            subscriptions.push(cx.on_focus(focus, window, move |p, _, cx| {
                p.scroll.scroll_to_item(match i {
                    0..=2 => i,
                    3..=7 => 6,
                    8..=9 => 8,
                    10..=11 => 11,
                    _ => 14,
                });
                cx.notify();
            }));
        }
        for (i, list) in lists.iter().enumerate() {
            subscriptions.push(
                cx.on_focus(&list.focus_handle(cx), window, move |p, _, cx| {
                    p.scroll.scroll_to_item([7, 9, 10, 16, 18][i]);
                    cx.notify();
                }),
            );
        }
        let mut panel = Self {
            workspace,
            control,
            appearance,
            region: FocusRegion::new(17, cx),
            buttons,
            lists,
            display,
            token,
            id: None,
            part: None,
            candidate: None,
            notice: "".into(),
            selection_reason: UNKNOWN_ORIGIN.into(),
            source_number: "실행 당시 행 선택 안 됨".into(),
            source_raw: "".into(),
            picker: false,
            serial: 0,
            captures: HashMap::new(),
            origins: HashMap::new(),
            task: None,
            scroll: ScrollHandle::new(),
            document: None,
            _subscriptions: subscriptions,
        };
        panel.observe_document(cx);
        panel.refresh(cx);
        panel
    }
    fn observe_document(&mut self, cx: &mut Context<Self>) {
        self.document = self.workspace.read(cx).visible().cloned().map(|d| {
            cx.observe(&d, |p, _, cx| {
                p.refresh_selection(cx);
                cx.notify();
            })
        });
    }
    pub fn set_record(
        &mut self,
        id: Option<RunId>,
        generation: &ProjectGeneration,
        cx: &mut Context<Self>,
    ) {
        if self.workspace.read(cx).project_generation() != generation {
            return;
        }
        if self.id != id {
            self.id = id;
            self.part = None;
            self.candidate = None;
        }
        self.refresh(cx);
    }
    fn current_token(&self, cx: &App) -> DisplayToken {
        DisplayToken {
            generation: self.workspace.read(cx).project_generation().clone(),
            control: self.control.read(cx).snapshot().clone(),
            results: self.control.read(cx).result_snapshot().clone(),
            id: self.id,
        }
    }
    fn valid(&self, token: &DisplayToken, cx: &App) -> bool {
        self.workspace.read(cx).project_generation() == &token.generation
            && Arc::ptr_eq(self.control.read(cx).snapshot(), &token.control)
            && Arc::ptr_eq(self.control.read(cx).result_snapshot(), &token.results)
            && self.id == token.id
    }
    pub(crate) fn painted_token(&self) -> DisplayToken {
        self.token.clone()
    }
    fn refresh(&mut self, cx: &mut Context<Self>) {
        let token = self.current_token(cx);
        if token.generation != self.token.generation {
            self.id = None;
            self.part = None;
            self.candidate = None;
            self.captures.clear();
            self.origins.clear();
            self.notice = "".into();
        }
        let token = self.current_token(cx);
        for record in &token.control.records {
            if let Some(capture) = self.captures.get(&record.id.0)
                && capture.completed
                // The receipt can arrive before the prepared control snapshot.
                // Bind only an applied publication newly observed for this request;
                // never stamp an intermediate result from an earlier operation.
                && let Some(operation) = token.results.operations.iter().rev().find(|o| o.id == record.id)
                && operation.action == capture.action
                && matches!(operation.state, ResultActionState::Applied)
                && !capture.observed.contains(&operation.request)
                && token.results.operations.iter().filter(|o| o.id == record.id && !capture.observed.contains(&o.request)).count() == 1
                && let Some(selected) = &record.result.selected
                && selected.text.kind != ResultFileDisplay::Reading
                && capture
                    .previous
                    .as_ref()
                    .is_none_or(|p| !Arc::ptr_eq(p, selected))
            {
                self.origins.insert(
                    record.id.0,
                    Origin {
                        selected: selected.clone(),
                        stamp: capture.stamp.clone(),
                    },
                );
                self.captures.remove(&record.id.0);
            }
        }
        self.origins.retain(|id, origin| {
            token
                .control
                .records
                .iter()
                .find(|r| r.id.0 == *id)
                .and_then(|r| r.result.selected.as_ref())
                .is_some_and(|s| Arc::ptr_eq(s, &origin.selected))
        });
        self.captures.retain(|id, capture| {
            token.control.records.iter().any(|r| r.id.0 == *id)
                && !(capture.completed
                    && token
                        .results
                        .operations
                        .iter()
                        .filter(|o| o.id.0 == *id && !capture.observed.contains(&o.request))
                        .count()
                        > 1)
        });
        let result = token
            .control
            .records
            .iter()
            .find(|r| Some(r.id) == self.id)
            .map(|r| r.result.clone());
        let previous = self.display.borrow().prepared.clone();
        let operations = token.results.operations.clone();
        let work = cx.background_executor().spawn(async move {
            let prepared = result.map(|result| {
                if let Some(previous) = previous
                    && Arc::ptr_eq(&result, &previous.result)
                {
                    previous
                } else {
                    Arc::new(Prepared::new(result))
                }
            });
            let operations = operations
                .iter()
                .map(|o| {
                    Fact::new(
                        format!(
                            "기록 {} · {}",
                            o.id.0,
                            ACTIONS[match o.action {
                                ResultAction::Select => 0,
                                ResultAction::Reread => 1,
                                ResultAction::Relink => 2,
                            }]
                        ),
                        &o.description,
                    )
                })
                .collect();
            (prepared, operations)
        });
        self.task = Some(cx.spawn(async move |this, cx| {
            let (prepared, operations) = work.await;
            let _ = this.update(cx, |p, cx| {
                if !p.valid(&token, cx) {
                    return;
                }
                let changed = {
                    let data = p.display.borrow();
                    match (
                        data.prepared
                            .as_ref()
                            .and_then(|p| p.result.selected.as_ref()),
                        prepared.as_ref().and_then(|p| p.result.selected.as_ref()),
                    ) {
                        (Some(a), Some(b)) => !Arc::ptr_eq(a, b),
                        (None, None) => false,
                        _ => true,
                    }
                };
                if changed {
                    p.part = None;
                    p.candidate = None;
                }
                p.token = token;
                let retired = std::mem::replace(&mut p.display.borrow_mut().prepared, prepared);
                p.display.borrow_mut().operations = operations;
                p.update_lists(cx);
                if changed {
                    let index = p.display.borrow().prepared.as_ref().map(|d| d.stages[2]);
                    if let Some(index) = index {
                        p.lists[0].update(cx, |list, cx| {
                            let _ = list.select(index, cx);
                        });
                    }
                }
                if changed {
                    p.refresh_details(cx);
                } else {
                    p.refresh_selection(cx);
                }
                cx.background_executor()
                    .spawn(async move {
                        drop(retired);
                    })
                    .detach();
                cx.notify();
            });
        }));
        self.refresh_selection(cx);
        cx.notify();
    }
    fn update_lists(&self, cx: &mut Context<Self>) {
        let d = self.display.borrow();
        let counts = [
            d.prepared.as_ref().map_or(0, |p| p.count()),
            d.details.len(),
            d.rows.len(),
            d.prepared
                .as_ref()
                .map_or(0, |p| p.result.text.reasons.len()),
            d.operations.len(),
        ];
        for (list, count) in self.lists.iter().zip(counts) {
            list.update(cx, |list, cx| list.set_count(count, cx));
        }
    }
    pub(crate) fn choose_main(&mut self, index: usize, cx: &mut Context<Self>) {
        let part = self
            .display
            .borrow()
            .prepared
            .as_ref()
            .and_then(|p| p.parts.contains(&index).then(|| index - p.parts.start));
        if part != self.part {
            self.part = part;
            self.candidate = None;
            self.lists[2].update(cx, |l, cx| l.clear_selection(cx));
            self.refresh_details(cx);
        }
    }
    fn refresh_details(&mut self, cx: &mut Context<Self>) {
        let prepared = self.display.borrow().prepared.clone();
        let (details, rows) = prepared
            .as_ref()
            .zip(self.part)
            .map_or((vec![], Rows::None), |(p, i)| {
                (p.details(i), Rows::new(p.link(i)))
            });
        let mut d = self.display.borrow_mut();
        d.details = details;
        d.rows = rows;
        drop(d);
        self.update_lists(cx);
        self.refresh_source(cx);
    }
    fn choose_candidate(&mut self, index: usize, cx: &mut Context<Self>) {
        if index < self.display.borrow().rows.len() {
            self.candidate = Some(index);
        }
        self.refresh_source(cx);
    }
    fn refresh_source(&mut self, cx: &mut Context<Self>) {
        let data = self.display.borrow();
        let index = match data.rows {
            Rows::One(_) => Some(0),
            _ => self.candidate,
        };
        let row = index
            .and_then(|i| data.rows.row(i))
            .and_then(|r| data.prepared.as_ref()?.links()?.source.row(r));
        (self.source_number, self.source_raw) = row.map_or_else(
            || ("실행 당시 행 선택 안 됨".into(), "".into()),
            |r| {
                (
                    format!("실행 당시 물리 줄 {}", r.physical_line).into(),
                    r.raw.into(),
                )
            },
        );
        drop(data);
        self.refresh_selection(cx);
        cx.notify();
    }
    fn selection(
        &self,
        cx: &App,
    ) -> Result<(RevisionStamp, Arc<hbs_doc::Document>, SelectionTarget), &'static str> {
        let data = self.display.borrow();
        let prepared = data.prepared.as_ref().ok_or("실행 기록 없음")?;
        let links = prepared.links().ok_or("읽은 RESULT 바이트 없음")?;
        let id = self.id.ok_or("실행 기록 없음")?;
        let origin = self.origins.get(&id.0).ok_or(UNKNOWN_ORIGIN)?;
        if !prepared
            .result
            .selected
            .as_ref()
            .is_some_and(|s| Arc::ptr_eq(s, &origin.selected))
        {
            return Err(UNKNOWN_ORIGIN);
        }
        let workspace = self.workspace.read(cx);
        let document = workspace
            .visible()
            .ok_or("지금 문서 제공 안 됨: 실행 당시 행만")?
            .read(cx)
            .snapshot();
        if is_authoring(document.disk.path()) {
            return Err("형식 문서에서는 고를 수 없음: 실행 당시 행만");
        }
        if document.disk.path() != prepared.result.run.source.path {
            return Err("다른 문서가 보임: 실행 당시 행만");
        }
        let stamp = origin
            .stamp
            .as_ref()
            .ok_or("요청 때 문서 스냅샷 미확정: 다시 잇기 필요")?;
        if stamp.document_id() != document.stamp.document_id() {
            return Err("요청 때와 다른 문서: 다시 잇기 필요");
        }
        if stamp.editor_id() != document.stamp.editor_id() {
            return Err("요청 뒤 문서를 다시 읽음: 다시 잇기 필요");
        }
        if stamp != &document.stamp {
            return Err("요청 뒤 문서가 편집됨: 다시 잇기 필요");
        }
        if links.source.current_state != CurrentDocument::SameBytes {
            return Err(links.source.current_state.notice());
        }
        let target = match &data.rows {
            Rows::Many {
                target: Some(target),
                ..
            } => *target,
            Rows::One(row) => SelectionTarget::Row(
                links
                    .source
                    .row(*row)
                    .and_then(|r| r.current_row)
                    .ok_or("지금 문서 행 제공 안 됨")?,
            ),
            Rows::Many {
                ambiguous: true, ..
            } => {
                let row = self
                    .candidate
                    .and_then(|i| data.rows.row(i))
                    .ok_or("모호(후보 목록): 후보 하나를 먼저 고르세요")?;
                SelectionTarget::Row(
                    links
                        .source
                        .row(row)
                        .and_then(|r| r.current_row)
                        .ok_or("지금 문서 행 제공 안 됨")?,
                )
            }
            _ => return Err("이 줄은 현재 문서에 이을 수 없음"),
        };
        Ok((document.stamp.clone(), document.document.clone(), target))
    }
    fn refresh_selection(&mut self, cx: &App) {
        self.selection_reason = self
            .selection(cx)
            .err()
            .unwrap_or("지금 문서에서 고를 수 있음")
            .into();
    }
    pub(crate) fn select_current(&mut self, cx: &mut Context<Self>) {
        if !self.valid(&self.token, cx) {
            self.notice = "표시 갱신 중: 새 상태에서 다시 선택".into();
            self.refresh(cx);
            return;
        }
        match self.selection(cx) {
            Ok((stamp, document, target)) => {
                if let Some(project) = self.workspace.read(cx).project().cloned() {
                    let selection = project.read(cx).selection().clone();
                    selection.update(cx, |s, cx| s.select(stamp, document, target, cx));
                    self.notice = "지금 문서의 공유 선택을 바꿈".into();
                }
            }
            Err(reason) => self.notice = reason.into(),
        }
        self.refresh_selection(cx);
        cx.notify();
    }
    pub(crate) fn activate(&mut self, action: usize, token: DisplayToken, cx: &mut Context<Self>) {
        if !self.valid(&token, cx) {
            self.notice = "표시 갱신 중: 새 상태에서 다시 선택".into();
            self.refresh(cx);
            return;
        }
        let Some(id) = token.id else {
            return;
        };
        if action != 0 {
            self.submit(id, action, None, cx);
            return;
        }
        if self.picker {
            return;
        }
        self.picker = true;
        let response = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("RESULT 고르기".into()),
        });
        cx.spawn(async move |this, cx| {
            let result = match response.await {
                Ok(Ok(None)) => Ok(None),
                Ok(Ok(Some(mut paths))) if paths.len() == 1 => Ok(paths.pop()),
                Ok(Ok(Some(_))) => Err("파일 하나를 골라야 합니다".to_owned()),
                Ok(Err(error)) => Err(error.to_string()),
                Err(error) => Err(error.to_string()),
            };
            let _ = this.update(cx, |p, cx| {
                p.picker = false;
                match result {
                    Ok(Some(path))
                        if p.workspace.read(cx).project_generation() == &token.generation =>
                    {
                        p.submit(id, 0, Some(path), cx)
                    }
                    Ok(Some(_)) => p.notice = "프로젝트가 바뀜: RESULT 선택을 보내지 않음".into(),
                    Ok(None) => {}
                    Err(error) => p.notice = error.into(),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    fn submit(&mut self, id: RunId, action: usize, path: Option<PathBuf>, cx: &mut Context<Self>) {
        let observed = self
            .control
            .read(cx)
            .result_snapshot()
            .operations
            .iter()
            .map(|o| o.request.clone())
            .collect();
        let snapshot = self.control.read(cx).snapshot();
        let result = snapshot
            .records
            .iter()
            .find(|r| r.id == id)
            .map(|r| r.result.clone());
        let stamp = result
            .as_ref()
            .filter(|_| !self.captures.contains_key(&id.0))
            .and_then(|r| {
                let d = self.workspace.read(cx).visible()?.read(cx).snapshot();
                (d.disk.path() == r.run.source.path && !is_authoring(d.disk.path()))
                    .then(|| d.stamp.clone())
            });
        let receipt = self.control.update(cx, |s, cx| {
            match action {
                0 => match path {
                    Some(path) => s.select_result(id, path, cx),
                    None => return None,
                },
                1 => s.reread_result(id, cx),
                _ => s.relink_result(id, cx),
            }
            .into()
        });
        let Some(receipt) = receipt else {
            return;
        };
        match receipt {
            Err(error) => self.notice = error.description.into(),
            Ok(receipt) => {
                self.serial += 1;
                let serial = self.serial;
                let generation = self.workspace.read(cx).project_generation().clone();
                self.origins.remove(&id.0);
                self.captures.insert(
                    id.0,
                    Capture {
                        serial,
                        stamp,
                        previous: result.and_then(|r| r.selected.clone()),
                        observed,
                        action: [
                            ResultAction::Select,
                            ResultAction::Reread,
                            ResultAction::Relink,
                        ][action],
                        completed: false,
                    },
                );
                self.notice = "RESULT 요청 제출됨(파일 상태 확인 필요)".into();
                cx.spawn(async move |this, cx| {
                    let completed = receipt.await;
                    let _ = this.update(cx, |p, cx| {
                        if p.workspace.read(cx).project_generation() != &generation {
                            return;
                        }
                        if p.captures.get(&id.0).is_some_and(|c| c.serial == serial) {
                            if completed.is_ok() {
                                if let Some(c) = p.captures.get_mut(&id.0) {
                                    c.completed = true;
                                }
                            } else {
                                p.captures.remove(&id.0);
                            }
                        }
                        p.refresh(cx);
                    });
                })
                .detach();
            }
        }
        self.refresh_selection(cx);
        cx.notify();
    }
    fn adjacent_part(&mut self, next: bool, cx: &mut Context<Self>) {
        let Some(data) = self.display.borrow().prepared.clone() else {
            return;
        };
        let count = data.parts.len();
        if count == 0 {
            return;
        }
        let index = self.part.map_or(0, |i| {
            if next {
                (i + 1).min(count - 1)
            } else {
                i.saturating_sub(1)
            }
        });
        self.lists[0].update(cx, |l, cx| {
            let _ = l.select(data.parts.start + index, cx);
        });
        self.choose_main(data.parts.start + index, cx);
    }
    fn adjacent_candidate(&mut self, next: bool, cx: &mut Context<Self>) {
        let count = self.display.borrow().rows.len();
        if count == 0 {
            return;
        }
        let i = self.candidate.map_or(0, |i| {
            if next {
                (i + 1).min(count - 1)
            } else {
                i.saturating_sub(1)
            }
        });
        self.lists[2].update(cx, |l, cx| {
            let _ = l.select(i, cx);
        });
        self.choose_candidate(i, cx);
    }
}

impl Render for ResultPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let stale = !self.valid(&self.token, cx);
        let data = self.display.borrow();
        let label = |id: &'static str, value: SharedString| {
            observed(
                div()
                    .flex()
                    .min_w_0()
                    .flex_shrink_0()
                    .debug_selector(move || id.into())
                    .child(Icon::Info.draw(style.theme, Token::IconMuted, style.metrics))
                    .child(TruncatedLabel::new(
                        id,
                        value.clone(),
                        self.appearance.clone(),
                    )),
                &Fact::new(id, value),
            )
        };
        let mut body = div()
            .id("result-scroll")
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .flex()
            .flex_col()
            .size_full()
            .min_h_0();
        for (i, name) in ACTIONS.into_iter().enumerate() {
            let available = self.id.map(|id| self.token.results.record(id));
            let reason = match &available {
                Some(Ok(a)) => [&a.select, &a.reread, &a.relink][i]
                    .as_ref()
                    .err()
                    .map(|e| e.description.as_str()),
                Some(Err(e)) => Some(e.description.as_str()),
                None => Some("실행 기록 없음"),
            };
            let owner = cx.weak_entity();
            let token = self.painted_token();
            body = body.child(
                div()
                    .flex()
                    .flex_wrap()
                    .flex_shrink_0()
                    .child(
                        Button::new(
                            ("result-action", i),
                            name,
                            &self.buttons[i],
                            self.appearance.clone(),
                        )
                        .disabled(stale || reason.is_some() || (i == 0 && self.picker))
                        .on_activate(move |_, cx| {
                            let _ = owner.update(cx, |p, cx| p.activate(i, token.clone(), cx));
                        }),
                    )
                    .child(TruncatedLabel::new(
                        ("result-availability", i),
                        reason.unwrap_or("사용 가능"),
                        self.appearance.clone(),
                    )),
            );
        }
        body = body
            .child(label(
                "result-status",
                data.prepared.as_ref().map_or_else(
                    || "실행 기록 없음".into(),
                    |p| (&p.result.text.result_status).into(),
                ),
            ))
            .child(label(
                "result-association",
                data.prepared
                    .as_ref()
                    .and_then(|p| p.result.text.result.as_ref())
                    .map_or_else(
                        || "RESULT 고르지 않음".into(),
                        |s| s.association_notice.into(),
                    ),
            ))
            .child(label(
                "result-path",
                data.prepared
                    .as_ref()
                    .and_then(|p| p.result.text.result.as_ref())
                    .map_or_else(|| "경로 제공 안 됨".into(), |s| (&s.path).into()),
            ));
        let mut stages = div().flex().flex_wrap().flex_shrink_0();
        for (i, name) in STAGES.into_iter().enumerate() {
            let owner = cx.weak_entity();
            stages = stages.child(
                Button::new(
                    ("result-stage", i),
                    name,
                    &self.buttons[3 + i],
                    self.appearance.clone(),
                )
                .on_activate(move |_, cx| {
                    let _ = owner.update(cx, |p, cx| {
                        let index = p.display.borrow().prepared.as_ref().map(|d| d.stages[i]);
                        if let Some(index) = index {
                            p.lists[0].update(cx, |l, cx| {
                                let _ = l.select(index, cx);
                            });
                            p.choose_main(index, cx);
                        }
                    });
                }),
            );
        }
        let list = |i: usize, height: f32| {
            div()
                .flex_shrink_0()
                .h(px(style.metrics.row_height() * height))
                .child(self.lists[i].clone())
        };
        let nav = |first: usize, candidate: bool| {
            let mut row = div().flex().flex_wrap().flex_shrink_0();
            for (offset, name) in if candidate {
                ["이전 후보/행", "다음 후보/행"]
            } else {
                ["이전 RESULT 줄", "다음 RESULT 줄"]
            }
            .into_iter()
            .enumerate()
            {
                let owner = cx.weak_entity();
                row = row.child(
                    Button::new(
                        ("result-nav", first + offset),
                        name,
                        &self.buttons[first + offset],
                        self.appearance.clone(),
                    )
                    .on_activate(move |_, cx| {
                        let _ = owner.update(cx, |p, cx| {
                            if candidate {
                                p.adjacent_candidate(offset == 1, cx)
                            } else {
                                p.adjacent_part(offset == 1, cx)
                            }
                        });
                    }),
                );
            }
            row
        };
        let owner = cx.weak_entity();
        body = body
            .child(stages)
            .child(list(0, 7.))
            .child(nav(8, false))
            .child(list(1, 4.))
            .child(list(2, 4.))
            .child(nav(10, true))
            .child(label("result-source-number", self.source_number.clone()))
            .child(label("result-source-raw", self.source_raw.clone()))
            .child(
                Button::new(
                    "result-select-current",
                    "지금 문서에서 고르기",
                    &self.buttons[12],
                    self.appearance.clone(),
                )
                .disabled(stale || self.selection(cx).is_err())
                .on_activate(move |_, cx| {
                    let _ = owner.update(cx, |p, cx| p.select_current(cx));
                }),
            )
            .child(label(
                "result-selection-reason",
                self.selection_reason.clone(),
            ))
            .child(list(3, 4.))
            .child(label("result-notice", self.notice.clone()))
            .child(list(4, 3.));
        self.region
            .element("result-panel", style, body)
            .debug_selector(|| "result-panel".into())
            .h(px(700.))
            .max_h_full()
            .min_h_0()
            .min_w_0()
            .flex_shrink_0()
    }
}

fn is_authoring(path: &std::path::Path) -> bool {
    path.extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("hbtc"))
}

fn observed(element: gpui::Div, _fact: &Fact) -> gpui::Div {
    #[cfg(test)]
    {
        let fact = _fact.clone();
        element.relative().child(
            gpui::canvas(
                |_, _, _| {},
                move |_, _, _, _| {
                    PAINTED.with(|p| p.borrow_mut().push(fact.clone()));
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
    }
    #[cfg(not(test))]
    element
}

#[cfg(test)]
thread_local! { static PAINTED: RefCell<Vec<Fact>> = const { RefCell::new(Vec::new()) }; }
#[cfg(test)]
#[path = "result_tests.rs"]
mod tests;
