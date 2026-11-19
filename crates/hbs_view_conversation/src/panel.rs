use crate::{
    AllowOnce, CONTEXT, RejectOnce,
    details::{Action, Command, Detail, ViewState},
    presentation::{self, Choice, Prepared},
};
use gpui::{
    App, Context, Entity, FocusHandle, Focusable, Render, SharedString, Task, Window, div,
    prelude::*, px,
};
use hbs_project::{
    conversation::{launch::*, *},
    service::OpenedSource,
    workspace::Workspace,
};
use hbs_ui::{
    Button, FocusRegion, InputTextStyle, TextArea, TextAreaEvent, TruncatedLabel, UiAppearance,
    focus_handle, icons::Icon, list::VirtualList, restore_hidden_focus, theme::Token,
};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
    rc::Rc,
    sync::Arc,
};

type ChoiceKey = (TurnId, acp::PermissionToken, String);
#[derive(Default)]
struct Display {
    data: Prepared,
    handles: Vec<Option<FocusHandle>>,
}

pub struct ConversationPanel {
    workspace: Entity<Workspace>,
    pub(crate) service: Entity<ConversationService>,
    launch: Entity<LaunchService>,
    knowledge_executable: PathBuf,
    appearance: Entity<UiAppearance>,
    region: FocusRegion,
    pub(crate) buttons: [FocusHandle; 16],
    pub(crate) input: Entity<TextArea>,
    pub(crate) list: Entity<VirtualList>,
    display: Rc<RefCell<Display>>,
    choice_handles: BTreeMap<ChoiceKey, FocusHandle>,
    action_handles: BTreeMap<String, FocusHandle>,
    pub(crate) view: ViewState,
    navigation: Option<String>,
    return_to: Option<String>,
    deciding: BTreeSet<(TurnId, acp::PermissionToken)>,
    pub(crate) confirmation: Option<PreparedLaunch>,
    details: Option<LaunchDetails>,
    preparing: bool,
    prepare_task: Option<Task<()>>,
    render_task: Option<Task<()>>,
    generation: Arc<()>,
    desired: Option<(Arc<()>, Arc<ConversationSnapshot>)>,
    building: bool,
    pub(crate) attachments: Vec<AttachedDocument>,
    pending_names: BTreeSet<AttachmentId>,
    pub(crate) editing_queue: bool,
    pub(crate) notice: SharedString,
    pub(crate) header: Vec<SharedString>,
    picker: [SharedString; 3],
    ready: [bool; 3],
    confirmation_text: Vec<SharedString>,
    pub(crate) chips: Vec<Chip>,
    queued_text: SharedString,
    pub(crate) fake: bool,
    cancel_sent: bool,
    cancel_turn: Option<TurnId>,
}
#[path = "attachments.rs"]
pub(crate) mod attachments;
use attachments::Chip;
impl Focusable for ConversationPanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.region.focus_handle().clone()
    }
}
impl ConversationPanel {
    pub fn new(
        workspace: Entity<Workspace>,
        service: Entity<ConversationService>,
        launch: Entity<LaunchService>,
        knowledge_executable: PathBuf,
        appearance: Entity<UiAppearance>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let input = cx.new(|cx| {
            let mut input =
                TextArea::new(appearance.clone(), InputTextStyle::Content, 30, window, cx);
            // A fixed, one-line placeholder is within the kit's declared limits.
            let _ = input.set_placeholder(
                "시나리오를 입력하세요 · Enter 보내기 · Shift+Enter 줄바꿈",
                window,
                cx,
            );
            input
        });
        cx.subscribe_in(&input, window, |this, _, event, window, cx| match event {
            TextAreaEvent::Submitted(_) => this.send(window, cx),
            TextAreaEvent::Rejected(error) => {
                this.notice = error.to_string().into();
                cx.notify();
            }
            TextAreaEvent::RenderFailed(error) => {
                this.notice = error.clone();
                cx.notify();
            }
            TextAreaEvent::Cancelled => {
                if this.editing_queue {
                    this.editing_queue = false;
                    this.notice = "대기 글 편집 종료 · 입력은 유지됨".into();
                    cx.notify();
                }
            }
            TextAreaEvent::Changed(_) => {}
        })
        .detach();
        let display = Rc::new(RefCell::new(Display::default()));
        let rows = display.clone();
        let weak = cx.entity().downgrade();
        let row_appearance = appearance.clone();
        let list = cx.new(|cx| {
            let mut list = VirtualList::new(
                0,
                "대화 기록 없음",
                appearance.clone(),
                20,
                move |index, style, _, _| {
                    let display = rows.borrow();
                    let Some(row) = display.data.rows.get(index) else {
                        return div().into_any_element();
                    };
                    let mut content = div()
                        .flex()
                        .size_full()
                        .min_w_0()
                        .items_center()
                        .gap(px(style.metrics.space()))
                        .child(Icon::Info.draw(style.theme, Token::IconMuted, style.metrics))
                        .child(TruncatedLabel::new(
                            ("conversation-row", index),
                            row.text.clone(),
                            row_appearance.clone(),
                        ));
                    if let (Some(choice), Some(Some(focus))) =
                        (&row.choice, display.handles.get(index))
                    {
                        let choice = choice.clone();
                        let weak = weak.clone();
                        content = content.child(
                            Button::new(
                                ("permission", index),
                                "선택",
                                focus,
                                row_appearance.clone(),
                            )
                            .disabled(!choice.selectable)
                            .on_activate(move |window, cx| {
                                let _ = weak
                                    .update(cx, |this, cx| this.decide(choice.clone(), window, cx));
                            }),
                        );
                    }
                    if let (Some(action), Some(Some(focus))) =
                        (&row.action, display.handles.get(index))
                    {
                        let action = action.clone();
                        let weak = weak.clone();
                        content = content.child(
                            Button::new(
                                ("detail", index),
                                action.label.clone(),
                                focus,
                                row_appearance.clone(),
                            )
                            .on_activate(move |window, cx| {
                                let _ = weak.update(cx, |this, cx| {
                                    this.activate(action.clone(), window, cx)
                                });
                            }),
                        );
                    }
                    content.into_any_element()
                },
                cx,
            );
            list.set_scrollbar(true, cx);
            list
        });
        cx.observe_in(&service, window, |this, _, window, cx| {
            this.sync(window, cx)
        })
        .detach();
        cx.observe(&launch, |this, _, cx| this.sync_picker(cx))
            .detach();
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        let mut panel = Self {
            workspace,
            service,
            launch,
            knowledge_executable,
            appearance,
            region: FocusRegion::new(0, cx),
            buttons: std::array::from_fn(|i| focus_handle(i as isize, cx)),
            input,
            list,
            display,
            choice_handles: BTreeMap::new(),
            action_handles: BTreeMap::new(),
            view: ViewState::default(),
            navigation: None,
            return_to: None,
            deciding: BTreeSet::new(),
            confirmation: None,
            details: None,
            preparing: false,
            prepare_task: None,
            render_task: None,
            generation: Arc::new(()),
            desired: None,
            building: false,
            attachments: vec![],
            pending_names: BTreeSet::new(),
            editing_queue: false,
            notice: "".into(),
            header: vec![],
            picker: std::array::from_fn(|_| "확인 중".into()),
            ready: [false; 3],
            confirmation_text: vec![],
            chips: vec![],
            queued_text: "".into(),
            fake: false,
            cancel_sent: false,
            cancel_turn: None,
        };
        panel.sync_picker(cx);
        panel.sync(window, cx);
        panel
    }
    /// Explicit label for a specimen whose assembly injects process-free backends.
    /// This does not replace a failed installed service or alter launch behavior.
    pub fn mark_as_fixture(&mut self, cx: &mut Context<Self>) {
        self.fake = true;
        cx.notify();
    }

    fn sync_picker(&mut self, cx: &mut Context<Self>) {
        for (i, status) in self.launch.read(cx).statuses().iter().enumerate() {
            self.ready[i] = matches!(status.availability, Availability::Ready(_));
            self.picker[i] = match &status.availability {
                Availability::Checking => format!("{} · 확인 중", agent_name(status.agent)),
                Availability::Ready(details) => format!(
                    "{} · 요청 준비 가능 · {}",
                    details.agent_name,
                    details.verification()
                ),
                Availability::Unavailable(error) => format!(
                    "{} · {}",
                    agent_name(status.agent),
                    unavailable_description(error)
                ),
            }
            .into();
        }
        cx.notify();
    }
    pub(crate) fn choose(&mut self, agent: Agent, window: &mut Window, cx: &mut Context<Self>) {
        if self.preparing || self.confirmation.is_some() || !self.can_open(cx) {
            return;
        }
        if !self
            .launch
            .read(cx)
            .statuses()
            .iter()
            .any(|s| s.agent == agent && matches!(s.availability, Availability::Ready(_)))
        {
            return;
        }
        self.preparing = true;
        self.notice = "준비 중".into();
        let work = self
            .launch
            .read(cx)
            .prepare(agent, self.knowledge_executable.clone(), cx);
        self.prepare_task = Some(cx.spawn_in(window, async move |panel, cx| {
            let result = work.await;
            let _ = panel.update_in(cx, |this, window, cx| {
                this.preparing = false;
                match result {
                    Ok(prepared) => {
                        let notice = prepared.request.notice();
                        this.confirmation_text = vec![
                            notice.agent_name.clone().into(),
                            notice.inheritance().into(),
                            notice.isolation_verification().into(),
                        ];
                        if notice.isolation_options.is_empty() {
                            this.confirmation_text.push("넘기는 옵션 없음".into());
                        } else {
                            this.confirmation_text
                                .extend(notice.isolation_options.into_iter().map(Into::into));
                        }
                        this.confirmation = Some(prepared);
                        this.notice = "띄우기 전 확인".into();
                        for handle in &this.buttons[..3] {
                            restore_hidden_focus(handle, &this.buttons[3], window, cx);
                        }
                    }
                    Err(error) => this.notice = unavailable_description(&error).into(),
                }
                cx.notify();
            });
        }));
        cx.notify();
    }
    pub(crate) fn confirm(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(prepared) = self.confirmation.take() else {
            return;
        };
        self.confirmation_text.clear();
        self.details = Some(prepared.details);
        let result = self.service.update(cx, |s, cx| {
            s.open(
                prepared.request,
                Some(acp::LaunchConfirmation::UserConfirmedMcpInheritance),
                cx,
            )
        });
        self.show_result(result, cx);
        for hidden in &self.buttons[3..5] {
            restore_hidden_focus(hidden, &self.input.focus_handle(cx), window, cx);
        }
        self.sync(window, cx);
    }
    pub(crate) fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.confirmation = None;
        self.confirmation_text.clear();
        self.notice = "띄우기 취소 · 대화를 열지 않음".into();
        self.restore_confirmation_focus(window, cx);
        cx.notify();
    }
    fn restore_confirmation_focus(&self, window: &mut Window, cx: &mut App) {
        for hidden in &self.buttons[3..5] {
            restore_hidden_focus(hidden, &self.buttons[0], window, cx);
        }
    }
    fn can_open(&self, cx: &App) -> bool {
        matches!(
            self.service.read(cx).snapshot().stage,
            Stage::Closed | Stage::Ended | Stage::OpenFailed(_) | Stage::Unavailable(_)
        )
    }
    fn show_result<T>(&mut self, result: Result<T, Rejection>, cx: &mut Context<Self>) -> bool {
        match result {
            Ok(_) => {
                self.notice = "".into();
                cx.notify();
                true
            }
            Err(error) => {
                self.notice = error.to_string().into();
                cx.notify();
                false
            }
        }
    }
    pub(crate) fn remove_attachment(&mut self, cx: &mut Context<Self>) {
        self.attachments.clear();
        self.chips.clear();
        cx.notify();
    }
    pub(crate) fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Button activation during native composition is not a send either.
        if self.input.read(cx).composition().is_some() {
            return;
        }
        let draft = Draft {
            message: self.input.read(cx).value().to_owned(),
            attachments: self.attachments.clone(),
        };
        let result = if self.editing_queue {
            self.service
                .update(cx, |s, cx| s.edit_queued(draft, cx))
                .map(|_| None)
        } else {
            self.service.update(cx, |s, cx| s.send(draft, cx))
        };
        if matches!(result, Ok(Some(_))) {
            self.pending_names
                .extend(self.attachments.iter().map(|a| a.info().id));
        }
        if self.show_result(result, cx) {
            self.editing_queue = false;
            self.remove_attachment(cx);
            let _ = self
                .input
                .update(cx, |input, cx| input.set_value("", window, cx));
        }
        self.sync(window, cx);
    }
    pub(crate) fn edit_queue(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(draft) = self.service.read(cx).queued().cloned() else {
            return;
        };
        if !self.input.read(cx).value().is_empty() || !self.attachments.is_empty() {
            self.notice = "입력 중인 글과 첨부를 비운 뒤 대기 글을 편집하세요".into();
            cx.notify();
            return;
        }
        if self
            .input
            .update(cx, |input, cx| input.set_value(&draft.message, window, cx))
            .is_err()
        {
            return;
        }
        self.attachments = draft.attachments;
        self.refresh_chips(cx);
        self.editing_queue = true;
        window.focus(&self.input.focus_handle(cx), cx);
        cx.notify();
    }
    pub(crate) fn delete_queue(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.service.update(cx, |s, cx| s.delete_queued(cx));
        self.editing_queue = false;
        self.sync(window, cx);
    }
    pub(crate) fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.cancellation_started(cx) {
            return;
        }
        let result = self.service.update(cx, |s, cx| s.cancel(cx));
        if self.show_result(result, cx) {
            self.cancel_sent = true;
            self.cancel_turn = self
                .service
                .read(cx)
                .snapshot()
                .active
                .as_ref()
                .map(|a| a.id);
        }
        self.sync(window, cx);
    }
    pub(crate) fn send_now(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.cancellation_started(cx) {
            return;
        }
        let result = self.service.update(cx, |s, cx| s.send_now(cx));
        if self.show_result(result, cx) {
            self.cancel_sent = true;
            self.cancel_turn = self
                .service
                .read(cx)
                .snapshot()
                .active
                .as_ref()
                .map(|a| a.id);
        }
        self.sync(window, cx);
    }
    fn cancellation_started(&self, cx: &App) -> bool {
        self.cancel_sent
            || self
                .service
                .read(cx)
                .snapshot()
                .active
                .as_ref()
                .is_some_and(|active| !matches!(active.cancellation, CancelState::NotRequested))
    }
    pub(crate) fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(
            self.service.read(cx).snapshot().stage,
            Stage::Opening | Stage::Open | Stage::Unusable
        ) {
            return;
        }
        let result = self.service.update(cx, |s, cx| s.close(cx));
        self.show_result(result, cx);
        self.sync(window, cx);
    }
    fn decide(&mut self, choice: Choice, window: &mut Window, cx: &mut Context<Self>) {
        if !choice.selectable || self.deciding.contains(&(choice.turn, choice.token)) {
            return;
        }
        let result = self.service.update(cx, |s, cx| {
            s.decide(choice.turn, choice.token, choice.decision, cx)
        });
        if self.show_result(result, cx) {
            self.deciding.insert((choice.turn, choice.token));
        }
        self.sync(window, cx);
    }
    pub(crate) fn shortcut(&mut self, allow: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(active) = &self.service.read(cx).snapshot().active else {
            return;
        };
        let Some(permission) = active.pending_permissions.first() else {
            return;
        };
        let decision = if allow {
            let Some(option) = permission
                .options
                .iter()
                .find(|o| o.kind == acp::OptionKind::AllowOnce)
            else {
                self.notice = "allow_once 제공 안 됨: 허용할 수 없음".into();
                cx.notify();
                return;
            };
            acp::Decision::Select(option.id.clone())
        } else {
            acp::Decision::Reject
        };
        self.decide(
            Choice {
                turn: active.id,
                token: permission.token,
                decision,
                selectable: true,
            },
            window,
            cx,
        );
    }
    fn sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.refresh_labels(cx);
        let service = self.service.read(cx);
        let snapshot = service.snapshot();
        self.header = vec![
            match &snapshot.stage {
                Stage::Closed => "대화 닫힘".into(),
                Stage::Opening => "열기 중".into(),
                Stage::Open => format!(
                    "열림 · {} · 세션 {}",
                    service
                        .launch_notice()
                        .map_or("이름 제공 안 됨", |n| n.agent_name.as_str()),
                    snapshot
                        .opened
                        .as_ref()
                        .map_or("제공 안 됨", |o| o.session.id.as_str())
                ),
                Stage::Unusable => "사용 불가(대화 연결을 다시 쓸 수 없음)".into(),
                Stage::Closing => "대화 닫는 중".into(),
                Stage::Ended => "대화 끝남".into(),
                Stage::Unavailable(error) => error.to_string(),
                Stage::OpenFailed(error) => format!("열기 실패: {error}"),
            }
            .into(),
        ];
        if let Stage::OpenFailed(error) = &snapshot.stage
            && let Some(login) = self
                .details
                .as_ref()
                .and_then(|d| error.login_requirement(d))
        {
            self.header
                .push("사용 불가(벤더 CLI에서 로그인 필요)".into());
            if let Some(home) = &login.dedicated_home {
                self.header
                    .push(format!("Codex 전용 폴더: {}", home.display()).into());
                self.header.push(
                    "그 폴더의 CODEX_HOME·CODEX_PATH로 터미널에서 어댑터의 login 하위 명령을 실행"
                        .into(),
                );
            }
        }
        if let Some(knowledge) = service.opening_knowledge() {
            if matches!(self.view.detail, Some(Detail::Knowledge(..))) {
                self.view.detail = Some(Detail::Knowledge(
                    Some(knowledge.clone()),
                    service.knowledge_changed(),
                ));
            }
            self.header.push(
                if service.knowledge_changed() {
                    "열 때의 지식(지금 불러온 지식과 다름)"
                } else {
                    "열 때의 지식"
                }
                .into(),
            );
            self.header.push(
                format!(
                    "출처: {} · {} · 연동 미검증",
                    knowledge.source.executable.display(),
                    knowledge.source.root.display()
                )
                .into(),
            );
            self.header.push(
                knowledge
                    .surrogate
                    .as_ref()
                    .map_or_else(
                        || "대역 시나리오 제공 안 됨".into(),
                        |s| format!("대역 · {s}"),
                    )
                    .into(),
            );
        }
        if let Some(active) = &snapshot.active {
            if let Some(first) = active.pending_permissions.first() {
                self.header.push(
                    format!(
                        "확인 대기 · 단축키 대상: 도구 {} (첫 대기 요청)",
                        first.tool_call_id
                    )
                    .into(),
                );
            }
            if !matches!(active.cancellation, CancelState::NotRequested) {
                self.header.push(active.cancellation.description().into());
            }
            if active.dropped_decisions > 0 {
                self.header
                    .push(format!("앞부분 잘림 · 결정 {}개", active.dropped_decisions).into());
            }
        }
        if !service.is_turn_running() || self.cancel_turn != snapshot.active.as_ref().map(|a| a.id)
        {
            self.cancel_sent = false;
        }
        self.deciding.retain(|(turn, token)| {
            snapshot.active.as_ref().is_some_and(|a| {
                a.id == *turn && a.pending_permissions.iter().any(|p| p.token == *token)
            })
        });
        if let Some(report) = &snapshot.close {
            self.header.push(close_summary(report).into());
        }
        if let Some(Err(error)) = &snapshot.empty_root_cleanup {
            self.header.push(error.to_string().into());
        }
        if let Some(error) = service.last_rejection() {
            self.notice = format!("최근 요청 거절: {error}").into();
        }
        self.queued_text = service
            .queued()
            .map_or_else(|| "".into(), |d| format!("대기 글 · {}", d.message).into());
        if service.queued().is_none() && self.editing_queue {
            self.notice = "대기 글이 이미 처리됨 · 입력은 유지됨 · Escape로 편집 종료".into();
        }
        let snapshot = presentation::snapshot_arc(service);
        self.header = self
            .header
            .iter()
            .flat_map(|text| text.lines().map(|line| SharedString::from(line.to_owned())))
            .collect();
        self.generation = Arc::new(());
        self.desired = Some((self.generation.clone(), snapshot));
        self.start_build(window, cx);
        cx.notify();
    }
    fn start_build(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.building {
            return;
        }
        let Some((generation, snapshot)) = self.desired.take() else {
            return;
        };
        self.building = true;
        let view = self.view.clone();
        let work = cx.background_spawn(async move { presentation::prepare_view(&snapshot, &view) });
        self.render_task = Some(cx.spawn_in(window, async move |panel, cx| {
            let mut data = work.await;
            let _ = panel.update_in(cx, |this, window, cx| {
                this.building = false;
                if Arc::ptr_eq(&generation, &this.generation) {
                    let list = this.list.read(cx);
                    let old_count = list.count();
                    let frame = list.frame();
                    let follow = old_count == 0
                        || frame.painted.iter().any(|(i, bounds)| {
                            *i + 1 == old_count
                                && frame
                                    .viewport
                                    .is_some_and(|view| bounds.bottom() <= view.bottom() + px(1.))
                        });
                    let mut handles = Vec::with_capacity(data.rows.len());
                    let mut next = BTreeMap::new();
                    let mut next_actions = BTreeMap::new();
                    for row in &mut data.rows {
                        let mut handle = row.choice.as_mut().map(|choice| {
                            if this.deciding.contains(&(choice.turn, choice.token)) {
                                choice.selectable = false;
                            }
                            let id = match &choice.decision {
                                acp::Decision::Select(id) => format!("select:{id}"),
                                acp::Decision::Reject => "reject".into(),
                            };
                            let key = (choice.turn, choice.token, id);
                            let handle = this
                                .choice_handles
                                .remove(&key)
                                .unwrap_or_else(|| focus_handle(21, cx));
                            next.insert(key, handle.clone());
                            handle
                        });
                        if let Some(action) = &row.action {
                            let focus = this
                                .action_handles
                                .remove(&action.key)
                                .unwrap_or_else(|| focus_handle(21, cx));
                            next_actions.insert(action.key.clone(), focus.clone());
                            handle = Some(focus);
                        }
                        handles.push(handle);
                    }
                    let hidden = this
                        .choice_handles
                        .values()
                        .chain(this.action_handles.values())
                        .cloned()
                        .collect::<Vec<_>>();
                    for handle in &hidden {
                        restore_hidden_focus(handle, &this.input.focus_handle(cx), window, cx);
                    }
                    this.choice_handles = next;
                    this.action_handles = next_actions;
                    let navigation = this.navigation.take().and_then(|key| {
                        data.rows
                            .iter()
                            .position(|row| row.action.as_ref().is_some_and(|a| a.key == key))
                    });
                    let count = data.rows.len();
                    *this.display.borrow_mut() = Display { data, handles };
                    this.list.update(cx, |list, cx| {
                        list.set_count(count, cx);
                        if let Some(index) = navigation {
                            let _ = list.select(index, cx);
                        } else if follow && count > 0 {
                            let _ = list.select(count - 1, cx);
                        }
                    });
                    if let Some(index) = navigation
                        && let Some(Some(handle)) = this.display.borrow().handles.get(index)
                    {
                        window.focus(handle, cx);
                    }
                }
                this.start_build(window, cx);
                cx.notify();
            });
        }));
    }
    pub(crate) fn activate(&mut self, action: Action, window: &mut Window, cx: &mut Context<Self>) {
        match action.command {
            Command::Tool(key) => {
                if !self.view.expanded.remove(&key) {
                    self.view.expanded.insert(key);
                }
                self.navigation = Some(action.key);
            }
            Command::Raw(event) => {
                self.return_to = Some(action.key);
                self.view.detail = Some(Detail::Raw(event));
                self.navigation = Some("back".into());
            }
            Command::Back => {
                self.view.detail = None;
                self.navigation = self.return_to.take();
                if self.navigation.is_none() {
                    window.focus(&self.buttons[13], cx);
                }
            }
        }
        self.sync(window, cx);
    }
    pub(crate) fn knowledge(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let service = self.service.read(cx);
        self.view.detail = Some(Detail::Knowledge(
            service.opening_knowledge().cloned(),
            service.knowledge_changed(),
        ));
        self.return_to = None;
        self.navigation = Some("back".into());
        self.sync(window, cx);
    }
    #[cfg(test)]
    pub(crate) fn rows(&self) -> Vec<presentation::Row> {
        self.display.borrow().data.rows.clone()
    }
    #[cfg(test)]
    pub(crate) fn action_focus(&self, key: &str) -> Option<(usize, FocusHandle)> {
        let display = self.display.borrow();
        display.data.rows.iter().enumerate().find_map(|(i, row)| {
            row.action
                .as_ref()
                .filter(|action| action.key == key)
                .and_then(|_| display.handles[i].clone().map(|h| (i, h)))
        })
    }
    #[cfg(test)]
    pub(crate) fn texts(&self) -> Vec<SharedString> {
        self.display
            .borrow()
            .data
            .rows
            .iter()
            .map(|r| r.text.clone())
            .collect()
    }
    #[cfg(test)]
    pub(crate) fn choice_focus(&self, option: &str) -> Option<(usize, FocusHandle)> {
        let display = self.display.borrow();
        display.data.rows.iter().enumerate().find_map(|(i, row)| {
            row.choice
                .as_ref()
                .filter(
                    |choice| matches!(&choice.decision, acp::Decision::Select(id) if id == option),
                )
                .and_then(|_| display.handles[i].clone().map(|focus| (i, focus)))
        })
    }
}
fn agent_name(agent: Agent) -> &'static str {
    match agent {
        Agent::Claude => "Claude",
        Agent::Codex => "Codex",
        Agent::Copilot => "Copilot",
    }
}

impl Render for ConversationPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let service = self.service.read(cx);
        let openable = self.can_open(cx);
        let running = service.is_turn_running();
        let cancellation_started = self.cancellation_started(cx);
        let queued = service.queued().is_some();
        let closable = matches!(
            service.snapshot().stage,
            Stage::Opening | Stage::Open | Stage::Unusable
        );
        let sendable = matches!(service.snapshot().stage, Stage::Open);
        let usage = self.display.borrow().data.usage.clone();
        let mut header = div()
            .id("conversation-header")
            .flex()
            .flex_col()
            .min_w_0()
            .max_h(px(style.metrics.ui_font_size() * 12.))
            .overflow_y_scroll();
        header = header.child(if self.fake {
            "AI 대화 · 가짜 자료"
        } else {
            "AI 대화"
        });
        for (i, text) in self.header.iter().enumerate() {
            header = header.child(
                div()
                    .flex()
                    .min_w_0()
                    .child(Icon::Info.draw(style.theme, Token::IconMuted, style.metrics))
                    .child(TruncatedLabel::new(
                        ("conversation-state", i),
                        text.clone(),
                        self.appearance.clone(),
                    )),
            );
        }
        if service.opening_knowledge().is_some() {
            header =
                header.child(self.button(13, "열 때의 지식 자세히", false, cx, Self::knowledge));
        }
        if !self.notice.is_empty() {
            header = header.child(
                TruncatedLabel::new(
                    "conversation-notice",
                    self.notice.clone(),
                    self.appearance.clone(),
                )
                .color(Token::TextMuted),
            );
        }
        if openable && self.confirmation.is_none() {
            for (i, agent) in Agent::ALL.into_iter().enumerate() {
                let weak = cx.entity().downgrade();
                header = header.child(
                    Button::new(
                        ("agent", i),
                        self.picker[i].clone(),
                        &self.buttons[i],
                        self.appearance.clone(),
                    )
                    .disabled(!self.ready[i] || self.preparing)
                    .on_activate(move |window, cx| {
                        let _ = weak.update(cx, |s, cx| s.choose(agent, window, cx));
                    }),
                );
            }
        }
        if self.confirmation.is_some() {
            for (i, line) in self.confirmation_text.iter().enumerate() {
                header = header.child(TruncatedLabel::new(
                    ("launch-notice", i),
                    line.clone(),
                    self.appearance.clone(),
                ));
            }
            header = header
                .child(self.button(3, "띄우기", false, cx, Self::confirm))
                .child(self.button(4, "취소", false, cx, Self::dismiss));
        }
        let mut composer = div()
            .flex()
            .flex_col()
            .min_w_0()
            .flex_shrink_0()
            .gap(px(style.metrics.space()));
        if queued {
            composer = composer
                .child(TruncatedLabel::new(
                    "queued-text",
                    self.queued_text.clone(),
                    self.appearance.clone(),
                ))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(style.metrics.space()))
                        .child(self.button(9, "대기 글 편집", false, cx, Self::edit_queue))
                        .child(self.button(10, "대기 글 삭제", false, cx, Self::delete_queue))
                        .child(self.button(
                            11,
                            "지금 보내기",
                            cancellation_started,
                            cx,
                            Self::send_now,
                        )),
                )
                .child("지금 보내기: 현재 턴을 한 번 취소한 뒤 대기 글을 보냅니다");
        }
        if self.editing_queue {
            composer = composer.child("대기 글 편집 중 · 보내기로 저장 · Escape로 편집 종료");
        }
        if self.chips.is_empty() {
            composer = composer.child("첨부 없음");
        }
        for chip in &self.chips {
            let weak = cx.entity().downgrade();
            let id = chip.id;
            composer = composer.child(
                div()
                    .flex()
                    .min_w_0()
                    .child(TruncatedLabel::new(
                        ("attachment", id.0),
                        chip.text.clone(),
                        self.appearance.clone(),
                    ))
                    .child(
                        Button::new(
                            ("remove-attachment", id.0),
                            "떼기",
                            &chip.focus,
                            self.appearance.clone(),
                        )
                        .on_activate(move |window, cx| {
                            let _ = weak.update(cx, |s, cx| s.remove_chip(id, window, cx));
                        }),
                    ),
            );
        }
        composer = composer
            .child("범위는 안내입니다. 파일 전체가 붙으며 범위 밖 변경도 제안에 포함됩니다")
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(style.metrics.space()))
                    .child(
                        self.button(5, "보이는 CSV 붙이기", !sendable, cx, |s, _, cx| {
                            s.attach(cx)
                        }),
                    )
                    .child(self.button(
                        6,
                        "첨부 떼기",
                        self.attachments.is_empty(),
                        cx,
                        |s, _, cx| s.remove_attachment(cx),
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .child(self.button(
                        14,
                        "선택 TC·슬롯 붙이기",
                        !sendable,
                        cx,
                        |s, _, cx| s.attach_selection(cx),
                    ))
                    .child(self.button(
                        15,
                        "선택 범위 빼기",
                        self.attachments.is_empty(),
                        cx,
                        |s, _, cx| s.remove_selection(cx),
                    )),
            )
            .child(self.input.clone())
            .child(TruncatedLabel::new(
                "conversation-usage",
                usage,
                self.appearance.clone(),
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(style.metrics.space()))
                    .child(self.button(
                        7,
                        if self.editing_queue {
                            "대기 글 저장"
                        } else {
                            "보내기"
                        },
                        !sendable,
                        cx,
                        Self::send,
                    ))
                    .child(self.button(
                        8,
                        "정지",
                        !running || cancellation_started,
                        cx,
                        Self::cancel,
                    ))
                    .child(self.button(12, "대화 닫기", !closable, cx, Self::close)),
            );
        let content = div()
            .flex()
            .flex_col()
            .size_full()
            .min_w_0()
            .min_h_0()
            .gap(px(style.metrics.space()))
            .p(px(style.metrics.padding()))
            .bg(style.theme.color(Token::PanelBackground))
            .text_color(style.theme.color(Token::Text))
            .text_size(px(style.metrics.ui_font_size()))
            .child(header)
            .child(
                div()
                    .flex_1()
                    .min_h(px(style.metrics.row_height() * 3.))
                    .child(self.list.clone()),
            )
            .child(composer);
        self.region
            .element("conversation-panel", style, content)
            .size_full()
            .key_context(CONTEXT)
            .on_action(
                cx.listener(|this, _: &AllowOnce, window, cx| this.shortcut(true, window, cx)),
            )
            .on_action(
                cx.listener(|this, _: &RejectOnce, window, cx| this.shortcut(false, window, cx)),
            )
    }
}
impl ConversationPanel {
    fn button(
        &self,
        index: usize,
        label: &'static str,
        disabled: bool,
        cx: &Context<Self>,
        action: fn(&mut Self, &mut Window, &mut Context<Self>),
    ) -> Button {
        let weak = cx.entity().downgrade();
        Button::new(
            ("conversation-button", index),
            label,
            &self.buttons[index],
            self.appearance.clone(),
        )
        .disabled(disabled)
        .on_activate(move |window, cx| {
            let _ = weak.update(cx, |s, cx| action(s, window, cx));
        })
    }
}
