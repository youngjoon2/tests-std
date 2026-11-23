//! The person reviews the engine's observation. This view only sends a request.
use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, SharedString,
    Window, div, prelude::*, px,
};
use hbs_station::{
    BenchApproval, BenchEvidence, BenchObservation, BenchPermitRequest, BenchPhase, BenchRequest,
    Known, Station, status_text,
};
use hbs_ui::{
    Button, InputTextStyle, TextInput, UiAppearance, focus_handle,
    icons::Icon,
    modal::ModalSpec,
    tree::{Tree, TreeEvent, TreeFrame, TreeRow, TreeSource},
};
use std::{collections::BTreeSet, rc::Rc, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApprovalPurpose {
    Arm,
    Permit,
}
impl ApprovalPurpose {
    fn label(self) -> &'static str {
        match self {
            Self::Arm => "무장",
            Self::Permit => "무인 실행 허가 발급",
        }
    }
    fn valid(self, state: &Known<BenchPhase>) -> bool {
        matches!(
            (self, state),
            (
                Self::Arm,
                Known::Known(BenchPhase::Disarmed | BenchPhase::SafeConfirmed)
            ) | (Self::Permit, Known::Known(BenchPhase::Armed))
        )
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Exception {
    Protection,
    Safety,
}
struct Rows {
    items: Vec<(TreeRow, Option<(Exception, String)>)>,
}
impl TreeSource for Rows {
    fn len(&self) -> usize {
        self.items.len()
    }
    fn position(&self, id: &str) -> Option<usize> {
        let i = id.parse::<usize>().ok()?;
        (i < self.len()).then_some(i)
    }
    fn row(&self, i: usize) -> Option<TreeRow> {
        self.items.get(i).map(|(r, _)| r.clone())
    }
    fn parent(&self, _: usize) -> Option<usize> {
        None
    }
}
type Decisions = BTreeSet<(Exception, String)>;
impl Rows {
    fn push(&mut self, label: String, detail: String, action: Option<(Exception, String)>) {
        let id = self.items.len().to_string().into();
        self.items.push((
            TreeRow {
                id,
                depth: 0,
                label: label.into(),
                detail: Some(detail.into()),
                expanded: None,
                icon: Some(if action.is_some() {
                    Icon::Warning
                } else {
                    Icon::Info
                }),
            },
            action,
        ));
    }
    fn evidence(&mut self, device: Option<&hbs_station::BenchDevice>, e: &BenchEvidence) {
        let (label, value) = super::evidence::describe(device, e);
        self.push(label, value, None);
    }
    fn build(report: &BenchObservation, checks: Option<&Decisions>) -> Self {
        let mut rows = Self { items: vec![] };
        for e in &report.evidence {
            let device = e
                .subject
                .role
                .as_ref()
                .and_then(|role| {
                    report
                        .channels
                        .iter()
                        .find(|ch| ch.role.as_ref() == Some(role))
                })
                .and_then(|ch| report.devices.iter().find(|d| d.device == ch.device));
            rows.evidence(device, e);
        }
        for device in &report.devices {
            rows.push(
                device.device.clone(),
                format!(
                    "{} · {}",
                    status_text(&device.state),
                    status_text(&device.identity)
                ),
                None,
            );
            for e in &device.evidence {
                rows.evidence(Some(device), e);
            }
            for (kind, needed, label) in [
                (
                    Exception::Protection,
                    device.unreadable_protection,
                    "설정값을 확인할 수 없음",
                ),
                (
                    Exception::Safety,
                    device.unverified_safety,
                    "안전·EOF 검증 없음",
                ),
            ] {
                if needed == Some(false) {
                    continue;
                }
                let choice = (kind, device.device.clone());
                let state = if needed.is_none() {
                    "승인 요건 알 수 없음"
                } else if checks.is_none() {
                    "사람의 승인 필요"
                } else if checks.is_some_and(|checks| checks.contains(&choice)) {
                    "☑ 승인"
                } else {
                    "☐ 승인 안 함"
                };
                rows.push(
                    format!("{} · {label}", device.device),
                    state.into(),
                    needed.and_then(|v| (v && checks.is_some()).then_some(choice)),
                );
            }
        }
        for ch in &report.channels {
            rows.push(
                format!("{} · {} · {}", ch.device, ch.endpoint, ch.channel),
                format!(
                    "{} · {}",
                    ch.role.as_deref().unwrap_or("배선 없음"),
                    ch.outcome
                        .as_ref()
                        .map_or_else(|| "알 수 없음".into(), |v| status_text(v).into_owned())
                ),
                None,
            );
        }
        rows
    }
}
pub struct ApprovalClosed;
const SAFETY_NOTICE: &str = "소프트웨어는 비상 정지가 아니다.";
const HARDWARE_NOTICE: &str =
    "호스트가 멈추거나 프로세스 트리가 강제 종료되면 계측기 워치독과 OVP/OCP만 동작합니다.";
pub struct ApprovalDialog {
    station: Entity<Station>,
    purpose: ApprovalPurpose,
    report: Arc<BenchObservation>,
    tree: Entity<Tree>,
    rows: Option<Rc<Rows>>,
    epoch: Rc<()>,
    checks: Decisions,
    expiration: Entity<TextInput>,
    bundle: Entity<TextInput>,
    without_watchdog: bool,
    toggle: FocusHandle,
    cancel: FocusHandle,
    confirm: FocusHandle,
    message: Option<SharedString>,
    permit_refusal: Option<SharedString>,
    look: Entity<UiAppearance>,
}
impl ApprovalDialog {
    pub fn open(
        station: Entity<Station>,
        purpose: ApprovalPurpose,
        look: Entity<UiAppearance>,
        window: &mut Window,
        cx: &mut App,
    ) -> Result<Entity<Self>, String> {
        let bench = station.read(cx).snapshot().bench.clone();
        let report = bench
            .current_observation()
            .filter(|r| r.fingerprint.is_some() && purpose.valid(&r.state))
            .cloned()
            .ok_or("현재 연결의 무장 관찰이 필요함")?;
        Ok(cx.new(|cx| Self::new(station, purpose, report, look, window, cx)))
    }
    fn new(
        station: Entity<Station>,
        purpose: ApprovalPurpose,
        report: Arc<BenchObservation>,
        look: Entity<UiAppearance>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let tree = cx.new(|cx| Tree::new("표시할 근거 없음", look.clone(), 0, cx));
        let expiration =
            cx.new(|cx| TextInput::new(look.clone(), InputTextStyle::Content, 1, window, cx));
        let bundle =
            cx.new(|cx| TextInput::new(look.clone(), InputTextStyle::Content, 2, window, cx));
        for input in [&expiration, &bundle] {
            cx.subscribe(input, |_, _, event: &hbs_ui::TextInputEvent, cx| {
                if matches!(event, hbs_ui::TextInputEvent::Cancelled) {
                    cx.emit(ApprovalClosed);
                }
            })
            .detach();
        }
        cx.subscribe(&tree, |this, _, event: &TreeEvent, cx| {
            if let TreeEvent::Activated { id } = event
                && let Some(action) = this.rows.as_ref().and_then(|r| {
                    r.items
                        .get(id.parse::<usize>().ok()?)
                        .and_then(|(_, a)| a.clone())
                })
            {
                if !this.checks.remove(&action) {
                    this.checks.insert(action);
                }
                this.project(cx);
            }
        })
        .detach();
        let permit_refusal = if purpose == ApprovalPurpose::Permit {
            report.devices.iter().find(|d|report.channels.iter().any(|ch|ch.device==d.device && ch.role.is_some()) && (d.unverified_safety!=Some(false)||d.unreadable_protection!=Some(false)))
                .map(|d|format!("{} · 쓸 수 없음(무인 실행 허가에는 안전·EOF 검증과 보호 되읽기 확인이 필요함)",d.device).into())
        } else {
            None
        };
        let mut dialog = Self {
            station,
            purpose,
            report,
            tree,
            rows: None,
            epoch: Rc::new(()),
            checks: Decisions::new(),
            expiration,
            bundle,
            without_watchdog: false,
            toggle: focus_handle(3, cx),
            cancel: focus_handle(5, cx),
            confirm: focus_handle(4, cx),
            message: None,
            permit_refusal,
            look,
        };
        dialog.project(cx);
        dialog
    }
    fn project(&mut self, cx: &mut Context<Self>) {
        self.epoch = Rc::new(());
        let epoch = self.epoch.clone();
        let report = self.report.clone();
        let checks = (self.purpose == ApprovalPurpose::Arm).then(|| self.checks.clone());
        self.rows = None;
        let job = cx.background_spawn(async move { Rows::build(&report, checks.as_ref()) });
        cx.spawn(async move |this, cx| {
            let rows = Rc::new(job.await);
            let _ = this.update(cx, |v, cx| {
                if !Rc::ptr_eq(&epoch, &v.epoch) {
                    return;
                }
                v.tree.update(cx, |t, cx| t.set_source(rows.clone(), cx));
                v.rows = Some(rows);
                cx.notify();
            });
        })
        .detach();
    }
    pub fn frame(&self, cx: &App) -> TreeFrame {
        self.tree.read(cx).frame()
    }
    fn choose(&mut self, choice: usize, cx: &mut Context<Self>) {
        match self.answer(choice, cx) {
            Ok(()) => cx.emit(ApprovalClosed),
            Err(reason) => {
                self.message = Some(reason.into());
                cx.notify();
            }
        }
    }
    fn form_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mods = event.keystroke.modifiers;
        if mods.alt || mods.platform || mods.control || mods.function {
            return;
        }
        if event.keystroke.key == "escape" && !mods.shift {
            if !event.is_held {
                cx.emit(ApprovalClosed);
            }
            cx.stop_propagation();
            return;
        }
        if event.keystroke.key != "tab" {
            return;
        }
        let mut order = vec![self.cancel.clone(), self.tree.focus_handle(cx)];
        if self.purpose == ApprovalPurpose::Permit {
            order.extend([
                self.expiration.focus_handle(cx),
                self.bundle.focus_handle(cx),
                self.toggle.clone(),
            ]);
        }
        if self.permit_refusal.is_none() {
            order.push(self.confirm.clone());
        }
        let current = order.iter().position(|f| f.is_focused(window)).unwrap_or(0);
        let next = if mods.shift {
            (current + order.len() - 1) % order.len()
        } else {
            (current + 1) % order.len()
        };
        window.focus(&order[next], cx);
        cx.stop_propagation();
    }
    /// Validate the exact observation and selected device exceptions at activation.
    pub fn answer(&mut self, choice: usize, cx: &mut Context<Self>) -> Result<(), String> {
        if choice == 0 {
            return Ok(());
        }
        if choice != 1 {
            return Err("알 수 없는 무장 선택".into());
        }
        let bench = self.station.read(cx).snapshot().bench.clone();
        let r = &self.report;
        if !bench
            .current_observation()
            .is_some_and(|current| Arc::ptr_eq(current, r))
            || !self.purpose.valid(&r.state)
            || self.rows.is_none()
        {
            return Err("무장 관찰이 낡아 새로 확인해야 함".into());
        }
        if let Some(reason) = &self.permit_refusal {
            return Err(reason.to_string());
        }
        let mut approval = BenchApproval {
            session: r.session,
            fingerprint: r.fingerprint.clone().ok_or("안전 지문 없음")?,
            unreadable_protection: vec![],
            unverified_safety: vec![],
        };
        for d in &r.devices {
            if !r
                .channels
                .iter()
                .any(|ch| ch.device == d.device && ch.role.is_some())
            {
                continue;
            }
            for (kind, needed, approved) in [
                (
                    Exception::Protection,
                    d.unreadable_protection,
                    &mut approval.unreadable_protection,
                ),
                (
                    Exception::Safety,
                    d.unverified_safety,
                    &mut approval.unverified_safety,
                ),
            ] {
                match needed {
                    None => return Err(format!("{} · 장비별 승인 요건 알 수 없음", d.device)),
                    Some(true) if !self.checks.contains(&(kind, d.device.clone())) => {
                        return Err(format!("{} · 장비별 승인 필요", d.device));
                    }
                    Some(true) => approved.push(d.device.clone()),
                    Some(false) => {}
                }
            }
        }
        let req = match self.purpose {
            ApprovalPurpose::Arm => BenchRequest::Arm(approval),
            ApprovalPurpose::Permit => {
                let expires_utc = self
                    .expiration
                    .read(cx)
                    .value()
                    .trim()
                    .parse::<i64>()
                    .map_err(|_| "만료 UTC 초 필요")?;
                let value = self.bundle.read(cx).value().trim();
                let test_bundle = if value.is_empty() {
                    None
                } else {
                    Some(
                        hbs_schema::Digest::new(&format!("sha256:{value}"))
                            .ok_or("테스트 묶음 SHA-256 형식")?
                            .hex()
                            .into(),
                    )
                };
                BenchRequest::IssuePermit(BenchPermitRequest {
                    approval,
                    expires_utc,
                    without_watchdog: self.without_watchdog.then_some(true),
                    test_bundle,
                })
            }
        };
        self.station
            .update(cx, |s, cx| s.request_bench(req, cx))
            .map_err(|e| e.to_string())
    }
}
impl EventEmitter<ApprovalClosed> for ApprovalDialog {}
impl Focusable for ApprovalDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.cancel.clone()
    }
}
impl Render for ApprovalDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut view = div()
            .on_key_down(cx.listener(Self::form_key))
            .flex()
            .flex_col()
            .child(self.purpose.label())
            .children(
                [SAFETY_NOTICE, HARDWARE_NOTICE]
                    .map(|notice| div().debug_selector(move || notice.into()).child(notice)),
            )
            .child(div().h(px(250.)).child(self.tree.clone()));
        if self.purpose == ApprovalPurpose::Permit {
            let label: SharedString = if self.without_watchdog {
                "☑ 워치독 없는 무인 실행 허용"
            } else {
                "☐ 워치독 없는 무인 실행 허용"
            }
            .into();
            let this = cx.weak_entity();
            view = view
                .child("만료 시각 · UTC 초")
                .child(self.expiration.clone())
                .child("테스트 묶음 SHA-256 · 선택")
                .child(self.bundle.clone())
                .child(
                    Button::new("permit-no-watchdog", label, &self.toggle, self.look.clone())
                        .on_activate(move |_, cx| {
                            let _ = this.update(cx, |s, cx| {
                                s.without_watchdog = !s.without_watchdog;
                                cx.notify()
                            });
                        }),
                );
        }
        if let Some(reason) = self.message.as_ref().or(self.permit_refusal.as_ref()) {
            view = view.child(reason.clone());
        }
        let mut buttons = div().flex();
        for (choice, id, label, focus) in [
            (0, "approval-cancel", "취소", &self.cancel),
            (1, "approval-confirm", self.purpose.label(), &self.confirm),
        ] {
            let dialog = cx.weak_entity();
            buttons = buttons.child(
                Button::new(id, label, focus, self.look.clone())
                    .disabled(choice == 1 && self.permit_refusal.is_some())
                    .on_activate(move |_, cx| {
                        let _ = dialog.update(cx, |d, cx| d.choose(choice, cx));
                    }),
            );
        }
        view.child(buttons)
    }
}

/// Shows the successful inspection before opening any of its devices.
pub struct ConnectionReview {
    station: Entity<Station>,
    files: hbs_station::BenchFiles,
    context: Entity<hbs_workspace::WorkspaceContext>,
    generation: u64,
    report: Arc<BenchObservation>,
    tree: Entity<Tree>,
    ready: bool,
}
impl ConnectionReview {
    pub fn spec() -> Result<ModalSpec, String> {
        ModalSpec::new(
            "벤치 연결".into(),
            "장비별 열기 효과와 배선을 확인하세요.".into(),
            None,
            vec!["취소".into(), "연결".into()],
            0,
            0,
        )
        .map_err(|e| e.to_string())
    }
    pub fn new(
        station: Entity<Station>,
        context: Entity<hbs_workspace::WorkspaceContext>,
        files: hbs_station::BenchFiles,
        report: Arc<BenchObservation>,
        look: Entity<UiAppearance>,
        cx: &mut Context<Self>,
    ) -> Self {
        let tree = cx.new(|cx| Tree::new("표시할 장비 없음", look, 0, cx));
        let source = report.clone();
        let work = cx.background_spawn(async move { Rows::build(&source, None) });
        cx.spawn(async move |this, cx| {
            let rows = work.await;
            let _ = this.update(cx, |s, cx| {
                s.tree.update(cx, |t, cx| t.set_source(Rc::new(rows), cx));
                s.ready = true;
                cx.notify();
            });
        })
        .detach();
        let generation = context.read(cx).snapshot().generation;
        Self {
            station,
            context,
            generation,
            files,
            report,
            tree,
            ready: false,
        }
    }
    pub fn answer(&mut self, choice: usize, cx: &mut Context<Self>) -> Result<(), String> {
        if choice == 0 {
            return Ok(());
        }
        let snap = self.station.read(cx).snapshot();
        if choice != 1
            || !self.ready
            || self.context.read(cx).snapshot().generation != self.generation
            || snap.bench.stale
            || snap.bench.connection.is_some()
            || snap.bench.preflight_stale
            || snap.bench.pending.is_some()
            || !snap
                .bench
                .preflight
                .as_ref()
                .is_some_and(|r| Arc::ptr_eq(r, &self.report))
        {
            return Err("사전 점검이 낡아 새로 확인해야 함".into());
        }
        self.station
            .update(cx, |s, cx| {
                s.request_bench(BenchRequest::Connect(self.files.clone()), cx)
            })
            .map_err(|e| e.to_string())
    }
    pub fn frame(&self, cx: &App) -> TreeFrame {
        self.tree.read(cx).frame()
    }
}
impl Render for ConnectionReview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().h(px(280.)).child(self.tree.clone())
    }
}

#[cfg(all(test, feature = "fixtures"))]
#[path = "../tests/approval/mod.rs"]
mod tests;
