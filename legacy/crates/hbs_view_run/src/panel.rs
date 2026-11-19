use crate::presentation::{self, Prepared};
use gpui::{
    App, Context, Entity, FocusHandle, Focusable, Render, ScrollHandle, SharedString, Subscription,
    Task, Window, div, prelude::*, px,
};
use hbs_project::{
    run::RunId,
    run_control::*,
    workspace::{ProjectGeneration, Workspace},
};
use hbs_ui::{
    Button, FocusRegion, InputTextStyle, TextInput, TextInputEvent, TruncatedLabel, UiAppearance,
    focus_handle, icons::Icon, list::VirtualList, theme::Token,
};
use std::{cell::RefCell, path::PathBuf, rc::Rc, sync::Arc};

const INPUT_NAMES: [&str; 3] = ["bench_config (경로)", "elf_path (경로)", "report (문자열)"];
const ACTION_NAMES: [&str; 4] = ["취소", "다시 관찰", "관찰 멈춤", "해소"];

pub struct RunPanel {
    pub(crate) results: Entity<crate::result_panel::ResultPanel>,
    workspace: Entity<Workspace>,
    control: Entity<RunControlService>,
    appearance: Entity<UiAppearance>,
    region: FocusRegion,
    pub(crate) inputs: [Entity<TextInput>; 3],
    confirmed: [Option<String>; 3],
    confirmed_text: [SharedString; 3],
    editing: [bool; 3],
    pub(crate) buttons: [FocusHandle; 13],
    pub(crate) list: Entity<VirtualList>,
    pub(crate) display: Rc<RefCell<Arc<Prepared>>>,
    source: Arc<ControlSnapshot>,
    generation: ProjectGeneration,
    awaiting_project: Option<Arc<ControlSnapshot>>,
    selected: Option<RunId>,
    selected_index: Option<usize>,
    forget_confirmation: Option<RunId>,
    pub(crate) notice: SharedString,
    target: SharedString,
    task: Option<Task<()>>,
    scroll: ScrollHandle,
    _subscriptions: Vec<Subscription>,
    fixture: bool,
    #[cfg(test)]
    pub(crate) renders: usize,
}

impl Focusable for RunPanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.region.focus_handle()
    }
}

impl RunPanel {
    pub fn new(
        workspace: Entity<Workspace>,
        control: Entity<RunControlService>,
        appearance: Entity<UiAppearance>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::build(workspace, control, appearance, false, window, cx)
    }

    /// Uses the same services and controls, with a permanent fake-data heading.
    pub fn for_fixture(
        workspace: Entity<Workspace>,
        control: Entity<RunControlService>,
        appearance: Entity<UiAppearance>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::build(workspace, control, appearance, true, window, cx)
    }

    fn build(
        workspace: Entity<Workspace>,
        control: Entity<RunControlService>,
        appearance: Entity<UiAppearance>,
        fixture: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let source = control.read(cx).snapshot().clone();
        // Initial projection is deliberately empty; large histories are prepared
        // by refresh's background task, never in the constructor or render.
        let display = Rc::new(RefCell::new(Arc::new(presentation::prepare(
            &ControlSnapshot {
                start: source.start.clone(),
                records: vec![],
                operations: vec![],
                next_query_at: source.next_query_at,
                sampled_at: source.sampled_at,
                failure: source.failure.clone(),
                integration_notice: source.integration_notice,
                result_notice: source.result_notice,
            },
        ))));
        let rows = display.clone();
        let row_appearance = appearance.clone();
        let list = cx.new(|cx| {
            let mut list = VirtualList::new(
                0,
                "실행 기록 없음",
                appearance.clone(),
                8,
                move |index, style, _, _| {
                    let data = rows.borrow();
                    let Some(record) = data.records.get(index) else {
                        return div().into_any_element();
                    };
                    div()
                        .flex()
                        .size_full()
                        .min_w_0()
                        .items_center()
                        .child(Icon::Info.draw(style.theme, Token::IconMuted, style.metrics))
                        .child(TruncatedLabel::new(
                            ("run-record", index),
                            record.title.clone(),
                            row_appearance.clone(),
                        ))
                        .into_any_element()
                },
                cx,
            );
            list.set_scrollbar(true, cx);
            list
        });
        let inputs = std::array::from_fn(|index| {
            cx.new(|cx| {
                let mut input = TextInput::new(
                    appearance.clone(),
                    InputTextStyle::Ui,
                    index as isize * 2,
                    window,
                    cx,
                );
                let _ = input.set_placeholder("입력 후 Enter로 확정", window, cx);
                input
            })
        });
        let mut subscriptions = vec![
            cx.observe(&control, |this, _, cx| this.refresh(cx)),
            cx.observe(&workspace, |this, _, cx| this.refresh(cx)),
            cx.observe(&appearance, |_, _, cx| cx.notify()),
            cx.subscribe(&list, |this, _, event: &hbs_ui::list::ListSelection, cx| {
                this.choose(event.index, cx)
            }),
        ];
        for (index, input) in inputs.iter().enumerate() {
            subscriptions.push(cx.subscribe(input, move |this, _, event, cx| {
                match event {
                    TextInputEvent::Confirmed(text) => this.confirm(index, text.to_string()),
                    TextInputEvent::Changed(text) => {
                        this.editing[index] =
                            this.confirmed[index].as_deref().unwrap_or("") != text.as_ref()
                    }
                    TextInputEvent::Rejected(error) => this.notice = error.to_string().into(),
                    TextInputEvent::RenderFailed(error) => this.notice = error.clone(),
                    TextInputEvent::Cancelled => {}
                }
                cx.notify();
            }));
        }
        let buttons = [1, 3, 5, 6, 7, 9, 10, 11, 12, 13, 14, 15, 16].map(|i| focus_handle(i, cx));
        for (index, input) in inputs.iter().enumerate() {
            subscriptions.push(
                cx.on_focus(&input.focus_handle(cx), window, move |p, _, cx| {
                    p.scroll.scroll_to_item(1 + index);
                    cx.notify();
                }),
            );
        }
        for (index, button) in buttons.iter().enumerate() {
            subscriptions.push(cx.on_focus(button, window, move |p, _, cx| {
                let data = p.display.borrow();
                let list =
                    10 + usize::from(data.start.connection_help) + data.operations.len().max(1);
                let item = match index {
                    0..=2 => index + 1,
                    3..=4 => 4,
                    5..=6 => list + 1,
                    7..=10 => list + 16 + index - 7,
                    _ => list + 21,
                };
                p.scroll.scroll_to_item(item);
                cx.notify();
            }));
        }
        subscriptions.push(cx.on_focus(&list.focus_handle(cx), window, |p, _, cx| {
            let data = p.display.borrow();
            p.scroll.scroll_to_item(
                10 + usize::from(data.start.connection_help) + data.operations.len().max(1),
            );
            cx.notify();
        }));
        let results = cx.new(|cx| {
            crate::result_panel::ResultPanel::new(
                workspace.clone(),
                control.clone(),
                appearance.clone(),
                window,
                cx,
            )
        });
        subscriptions.push(
            cx.on_focus_in(&results.focus_handle(cx), window, |p, _, cx| {
                let data = p.display.borrow();
                let base =
                    10 + usize::from(data.start.connection_help) + data.operations.len().max(1);
                let item = base
                    + if p.selected_index.is_some() {
                        21 + usize::from(p.forget_confirmation.is_some())
                    } else {
                        2
                    };
                p.scroll.scroll_to_item(item);
                cx.notify();
            }),
        );
        let generation = workspace.read(cx).project_generation().clone();
        let mut this = Self {
            results,
            workspace,
            control,
            appearance,
            region: FocusRegion::new(0, cx),
            inputs,
            confirmed: std::array::from_fn(|_| None),
            confirmed_text: std::array::from_fn(|_| "확정 값: 제공 안 됨".into()),
            editing: [false; 3],
            buttons,
            list,
            display,
            source,
            generation,
            awaiting_project: None,
            selected: None,
            selected_index: None,
            forget_confirmation: None,
            notice: "".into(),
            target: "보이는 문서 없음".into(),
            task: None,
            scroll: ScrollHandle::new(),
            _subscriptions: subscriptions,
            fixture,
            #[cfg(test)]
            renders: 0,
        };
        this.refresh(cx);
        this
    }

    fn confirm(&mut self, index: usize, value: String) {
        // Only the empty string clears. Do not trim spaces or normalize paths.
        self.confirmed[index] = (!value.is_empty()).then_some(value);
        self.confirmed_text[index] = self.confirmed[index].as_ref().map_or_else(
            || "확정 값: 제공 안 됨".into(),
            |text| format!("확정 값: {text}").into(),
        );
        self.editing[index] = false;
    }

    fn clear(&mut self, index: usize, cx: &mut Context<Self>) {
        self.confirm(index, String::new());
        self.editing[index] = !self.inputs[index].read(cx).value().is_empty();
        cx.notify();
    }

    pub(crate) fn confirmed_inputs(&self) -> ConfirmedInputs {
        ConfirmedInputs {
            bench_config: self.confirmed[0].as_ref().map(PathBuf::from),
            elf_path: self.confirmed[1].as_ref().map(PathBuf::from),
            report: self.confirmed[2].clone(),
        }
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        let workspace = self.workspace.read(cx);
        if workspace.project_generation() != &self.generation {
            self.awaiting_project = Some(self.source.clone());
            self.generation = workspace.project_generation().clone();
            self.selected = None;
            self.selected_index = None;
            self.forget_confirmation = None;
            self.notice = "".into();
        }
        self.target = workspace.visible().map_or_else(
            || "보이는 문서 없음".into(),
            |d| {
                d.read(cx)
                    .snapshot()
                    .disk
                    .path()
                    .display()
                    .to_string()
                    .into()
            },
        );
        let snapshot = self.control.read(cx).snapshot().clone();
        if self
            .awaiting_project
            .as_ref()
            .is_some_and(|old| Arc::ptr_eq(old, &snapshot))
        {
            self.task = None;
            cx.notify();
            return;
        }
        let generation = self.generation.clone();
        let worker_snapshot = snapshot.clone();
        let work = cx
            .background_executor()
            .spawn(async move { Arc::new(presentation::prepare(&worker_snapshot)) });
        self.task = Some(cx.spawn(async move |this, cx| {
            let prepared = work.await;
            let _ = this.update(cx, |this, cx| {
                if !Arc::ptr_eq(this.control.read(cx).snapshot(), &snapshot)
                    || this.workspace.read(cx).project_generation() != &generation
                {
                    return;
                }
                this.awaiting_project = None;
                let index = this
                    .selected
                    .and_then(|id| prepared.records.iter().position(|r| r.id == id))
                    .or_else(|| (!prepared.records.is_empty()).then_some(0));
                let selected = index.map(|i| prepared.records[i].id);
                if selected != this.selected {
                    this.forget_confirmation = None;
                }
                this.selected = selected;
                this.selected_index = index;
                this.results
                    .update(cx, |p, cx| p.set_record(selected, &generation, cx));
                let retired = std::mem::replace(&mut *this.display.borrow_mut(), prepared.clone());
                let old = std::mem::replace(&mut this.source, snapshot);
                this.list.update(cx, |list, cx| {
                    list.clear_selection(cx);
                    list.set_count(prepared.records.len(), cx);
                    if let Some(index) = index {
                        let _ = list.select(index, cx);
                    }
                });
                cx.background_executor()
                    .spawn(async move {
                        drop((retired, old));
                    })
                    .detach();
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn choose(&mut self, index: usize, cx: &mut Context<Self>) {
        let id = self.display.borrow().records.get(index).map(|r| r.id);
        if self.selected != id {
            self.forget_confirmation = None;
        }
        self.selected = id;
        self.selected_index = id.map(|_| index);
        self.results
            .update(cx, |p, cx| p.set_record(id, &self.generation, cx));
        cx.notify();
    }

    fn adjacent(&mut self, next: bool, cx: &mut Context<Self>) {
        let count = self.display.borrow().records.len();
        if count == 0 {
            return;
        }
        let index = self.selected_index.unwrap_or(0);
        let index = if next {
            (index + 1).min(count - 1)
        } else {
            index.saturating_sub(1)
        };
        self.list.update(cx, |list, cx| {
            let _ = list.select(index, cx);
        });
        self.choose(index, cx);
    }

    pub(crate) fn request(&mut self, action: Action, cx: &mut Context<Self>) {
        // A stale painted row may have the same local ID in a different project.
        // Do not turn that click into an action against the new snapshot.
        if !Arc::ptr_eq(self.control.read(cx).snapshot(), &self.source)
            || self.workspace.read(cx).project_generation() != &self.generation
            || self.awaiting_project.is_some()
        {
            self.notice = "표시 갱신 중: 새 상태에서 다시 선택".into();
            self.refresh(cx);
            return;
        }
        let inputs = self.confirmed_inputs();
        let result = self.control.update(cx, |service, cx| match action {
            Action::Start => service.start(inputs, cx),
            Action::Cancel(id) => service.cancel(id, cx),
            Action::Resume(id) => service.resume_observing(id, cx),
            Action::StopObserving => service.stop_observing(cx),
            Action::Forget(id) => service.forget(id, cx),
            Action::Query(_) => Ok(()),
        });
        self.notice = match result {
            Ok(()) => "조작 제출됨(완료를 뜻하지 않음)".into(),
            Err(error) => error.description.into(),
        };
        cx.notify();
    }

    fn action(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(id) = self.selected else {
            return;
        };
        match index {
            0 => self.request(Action::Cancel(id), cx),
            1 => self.request(Action::Resume(id), cx),
            2 => self.request(Action::StopObserving, cx),
            _ => {
                self.forget_confirmation = Some(id);
                cx.notify();
            }
        }
    }
}

impl Render for RunPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(test)]
        {
            self.renders += 1;
        }
        let style = self.appearance.read(cx).snapshot();
        let data = self.display.borrow().clone();
        let stale = !Arc::ptr_eq(self.control.read(cx).snapshot(), &self.source)
            || self.awaiting_project.is_some()
            || self.workspace.read(cx).project_generation() != &self.generation;
        if self.selected_index.is_none() {
            for focus in &self.buttons[7..] {
                hbs_ui::restore_hidden_focus(focus, &self.buttons[4], window, cx);
            }
        } else if self.forget_confirmation.is_none() {
            for focus in &self.buttons[11..] {
                hbs_ui::restore_hidden_focus(focus, &self.buttons[10], window, cx);
            }
        }
        let label = |id: &'static str, text: SharedString| {
            div()
                .debug_selector(move || id.into())
                .flex()
                .min_w_0()
                .flex_shrink_0()
                .child(Icon::Info.draw(style.theme, Token::IconMuted, style.metrics))
                .child(TruncatedLabel::new(id, text, self.appearance.clone()))
        };
        let mut header = div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .child(label("run-integration", data.integration_notice.into()))
            .child(label("run-result-notice", data.result_notice.into()));
        if self.fixture {
            header = header.child("가짜 자료 · 실행 패널 개발용 견본");
        }
        let mut body = div()
            .id("run-scroll")
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(label("run-target", self.target.clone()));
        for (index, name) in INPUT_NAMES.iter().enumerate() {
            let owner = cx.weak_entity();
            body = body.child(
                div()
                    .flex()
                    .flex_col()
                    .flex_shrink_0()
                    .min_w_0()
                    .child(*name)
                    .child(
                        div()
                            .flex()
                            .min_w_0()
                            .child(div().flex_1().min_w_0().child(self.inputs[index].clone()))
                            .child(
                                Button::new(
                                    ("run-clear", index),
                                    "확정 지우기",
                                    &self.buttons[index],
                                    self.appearance.clone(),
                                )
                                .on_activate(move |_, cx| {
                                    let _ = owner.update(cx, |p, cx| p.clear(index, cx));
                                }),
                            ),
                    )
                    .child(TruncatedLabel::new(
                        ("run-confirmed", index),
                        self.confirmed_text[index].clone(),
                        self.appearance.clone(),
                    ))
                    .child(if self.editing[index] {
                        "편집 중 · 실행에는 확정 값만 사용"
                    } else {
                        "Enter로 확정 · 빈 글은 제공 안 됨"
                    }),
            );
        }
        let owner = cx.weak_entity();
        let refresh = owner.clone();
        body = body
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .flex_shrink_0()
                    .child(
                        Button::new(
                            "run-start",
                            "실행",
                            &self.buttons[3],
                            self.appearance.clone(),
                        )
                        .disabled(stale || !data.start.enabled)
                        .on_activate(move |_, cx| {
                            let _ = owner.update(cx, |p, cx| p.request(Action::Start, cx));
                        }),
                    )
                    .child(
                        Button::new(
                            "run-refresh",
                            "조건 다시 확인",
                            &self.buttons[4],
                            self.appearance.clone(),
                        )
                        .on_activate(move |_, cx| {
                            let _ = refresh.update(cx, |p, cx| {
                                p.control.update(cx, |s, cx| s.refresh_availability(cx));
                            });
                        }),
                    ),
            )
            .child(label("run-availability", data.start.text.clone()));
        if data.start.connection_help {
            body = body.child(presentation::CONNECTION_HELP);
        }
        body = body.child(label("run-schedule", data.schedule.into()));
        if data.operations.is_empty() {
            body = body.child("대기 중인 조작 없음");
        }
        for (index, operation) in data.operations.iter().enumerate() {
            body = body.child(TruncatedLabel::new(
                ("run-operation", index),
                operation.clone(),
                self.appearance.clone(),
            ));
        }
        body = body
            .child(label("run-failure", data.failure.clone()))
            .child(label("run-notice", self.notice.clone()))
            .child("실행 기록 · 최근 기록부터 · 선택한 기록의 상태와 조작")
            .child(
                div()
                    .h(px(style.metrics.row_height() * 5.))
                    .flex_shrink_0()
                    .child(self.list.clone()),
            );
        let previous = cx.weak_entity();
        let next = previous.clone();
        body = body.child(
            div()
                .flex()
                .flex_wrap()
                .flex_shrink_0()
                .child(
                    Button::new(
                        "run-previous",
                        "이전 기록",
                        &self.buttons[5],
                        self.appearance.clone(),
                    )
                    .disabled(self.selected_index.is_none_or(|i| i == 0))
                    .on_activate(move |_, cx| {
                        let _ = previous.update(cx, |p, cx| p.adjacent(false, cx));
                    }),
                )
                .child(
                    Button::new(
                        "run-next",
                        "다음 기록",
                        &self.buttons[6],
                        self.appearance.clone(),
                    )
                    .disabled(
                        self.selected_index
                            .is_none_or(|i| i + 1 >= data.records.len()),
                    )
                    .on_activate(move |_, cx| {
                        let _ = next.update(cx, |p, cx| p.adjacent(true, cx));
                    }),
                ),
        );
        if let Some(record) = self.selected_index.and_then(|i| data.records.get(i)) {
            body = body.child(label("run-selected", record.title.clone()));
            for (index, (name, text)) in record.lines.iter().enumerate() {
                body = body.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .flex_shrink_0()
                        .min_w_0()
                        .child(Icon::Info.draw(style.theme, Token::IconMuted, style.metrics))
                        .child(*name)
                        .child(TruncatedLabel::new(
                            ("run-fact", index),
                            text.clone(),
                            self.appearance.clone(),
                        )),
                );
            }
            body = body.child(label("run-record-notice", data.result_notice.into()));
            for (index, action) in record.actions.iter().enumerate() {
                let owner = cx.weak_entity();
                body = body.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .flex_shrink_0()
                        .min_w_0()
                        .child(
                            Button::new(
                                ("run-action", index),
                                ACTION_NAMES[index],
                                &self.buttons[7 + index],
                                self.appearance.clone(),
                            )
                            .disabled(stale || !action.enabled)
                            .on_activate(move |_, cx| {
                                let _ = owner.update(cx, |p, cx| p.action(index, cx));
                            }),
                        )
                        .child(TruncatedLabel::new(
                            ("run-reason", index),
                            action.text.clone(),
                            self.appearance.clone(),
                        )),
                );
            }
            body = body.child(presentation::FORGET_HELP);
            if self.forget_confirmation == Some(record.id) {
                let owner = cx.weak_entity();
                let back = owner.clone();
                let id = record.id;
                body = body.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .flex_shrink_0()
                        .child(
                            Button::new(
                                "run-forget-confirm",
                                "기록 지우기 확인",
                                &self.buttons[11],
                                self.appearance.clone(),
                            )
                            .disabled(stale || !record.actions[3].enabled)
                            .on_activate(move |window, cx| {
                                let _ = owner.update(cx, |p, cx| {
                                    p.forget_confirmation = None;
                                    window.focus(&p.buttons[6], cx);
                                    p.request(Action::Forget(id), cx);
                                });
                            }),
                        )
                        .child(
                            Button::new(
                                "run-forget-back",
                                "돌아가기",
                                &self.buttons[12],
                                self.appearance.clone(),
                            )
                            .on_activate(move |window, cx| {
                                let _ = back.update(cx, |p, cx| {
                                    p.forget_confirmation = None;
                                    window.focus(&p.buttons[10], cx);
                                    cx.notify();
                                });
                            }),
                        ),
                );
            }
        }
        body = body.child(self.results.clone());
        let content = div()
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .min_w_0()
            .bg(style.theme.color(Token::PanelBackground))
            .text_color(style.theme.color(Token::Text))
            .child(header)
            .child(body);
        self.region.element("run-panel", style, content).size_full()
    }
}
