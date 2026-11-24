//! The bench panel projects engine observations outside paint (contract 38).
mod approval;
mod editor;
mod evidence;
mod setup;
pub use approval::{ApprovalClosed, ApprovalDialog, ApprovalPurpose, ConnectionReview};
pub use setup::{BenchSetupWizard, SetupWizardEvent};
mod rows;
pub use editor::{BenchEditor, BenchEditorEvent, BenchEditorServices};
use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, SharedString,
    Window, div, prelude::*,
};
use hbs_station::{BenchObservation, BenchPhase, BenchSnapshot, Known, Station, StationEvent};
use hbs_ui::{
    UiAppearance,
    tree::{Tree, TreeEvent, TreeFrame},
};
use rows::Rows;
use std::{collections::HashSet, rc::Rc, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BenchAction {
    Setup,
    OpenDocument,
    PickDocument,
    Preflight,
    Discover,
    Connect,
    Arm,
    Keep,
    MakeSafe,
    Close,
    IssuePermit,
}
impl BenchAction {
    const ITEMS: [(Self, &'static str, &'static str); 11] = [
        (Self::Setup, "bench-setup", "벤치 설정"),
        (Self::PickDocument, "bench-choose", "벤치 파일 고르기"),
        (Self::OpenDocument, "bench-page", "벤치 쪽"),
        (Self::Discover, "bench-discover", "탐색"),
        (Self::Preflight, "bench-inspect", "사전 점검"),
        (Self::Connect, "bench-connect", "연결"),
        (Self::Arm, "bench-arm", "무장"),
        (Self::Keep, "bench-keep", "무장 유지"),
        (Self::MakeSafe, "bench-safe", "안전 상태로"),
        (Self::IssuePermit, "bench-permit", "무인 실행 허가"),
        (Self::Close, "bench-close", "연결 닫기"),
    ];
    pub fn enabled(self, s: &BenchSnapshot) -> bool {
        let fresh = s.fresh();
        let state = s.current_observation().map(|r| &r.state);
        let armed = state == Some(&Known::Known(BenchPhase::Armed));
        match self {
            Self::OpenDocument => true,
            Self::PickDocument => s.connection.is_none() && s.pending.is_none(),
            Self::Setup | Self::Preflight | Self::Connect | Self::Discover => {
                fresh && s.connection.is_none()
            }
            Self::Arm => {
                fresh
                    && s.observation
                        .as_ref()
                        .is_some_and(|r| r.fingerprint.is_some())
                    && matches!(
                        state,
                        Some(Known::Known(
                            BenchPhase::Disarmed | BenchPhase::SafeConfirmed
                        ))
                    )
            }
            Self::Keep | Self::IssuePermit => fresh && armed,
            Self::MakeSafe => s.can_request_safety(),
            Self::Close => s.connection.is_some() && s.pending.is_none(),
        }
    }
}
pub struct BenchPanel {
    tree: Entity<Tree>,
    look: Entity<UiAppearance>,
    focus: [FocusHandle; 11],
    enabled: [bool; 11],
    safe_label: SharedString,
    detail: Option<SharedString>,
    report: Option<Arc<BenchObservation>>,
    collapsed: Arc<HashSet<SharedString>>,
    projection: Rc<()>,
    status: SharedString,
    countdown: Option<SharedString>,
    clock: Option<(std::time::Instant, hbs_station::BenchIdleTime)>,
    tick: Option<gpui::Task<()>>,
}
impl EventEmitter<BenchAction> for BenchPanel {}
impl Focusable for BenchPanel {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.tree.focus_handle(cx)
    }
}
impl BenchPanel {
    pub fn new(
        station: Entity<Station>,
        look: Entity<UiAppearance>,
        tab_index: isize,
        cx: &mut Context<Self>,
    ) -> Self {
        let tree = cx.new(|cx| Tree::new("표시할 장비 없음", look.clone(), tab_index, cx));
        cx.subscribe(&tree, |panel, _, event: &TreeEvent, cx| {
            if let TreeEvent::ToggleRequested { id, expand } = event {
                let collapsed = Arc::make_mut(&mut panel.collapsed);
                if *expand {
                    collapsed.remove(id);
                } else {
                    collapsed.insert(id.clone());
                }
                panel.project(cx);
            }
        })
        .detach();
        let mut panel = Self {
            tree,
            look,
            focus: std::array::from_fn(|i| hbs_ui::focus_handle(tab_index + 1 + i as isize, cx)),
            enabled: [false; 11],
            safe_label: "안전 상태로".into(),
            detail: None,
            report: None,
            collapsed: Arc::default(),
            projection: Rc::new(()),
            countdown: None,
            clock: None,
            tick: None,
            status: "".into(),
        };
        panel.refresh(&station.read(cx).snapshot().bench, cx);
        cx.subscribe(&station, |panel, _, event: &StationEvent, cx| {
            if let StationEvent::Changed(snapshot) = event {
                panel.refresh(&snapshot.bench, cx);
            }
        })
        .detach();
        panel
    }
    fn refresh(&mut self, snapshot: &BenchSnapshot, cx: &mut Context<Self>) {
        self.status = snapshot.status().into();
        if snapshot.preflight_stale {
            self.status = format!("{} · 사전 점검 · 낡음", self.status).into();
        }
        let clock = snapshot
            .observation
            .as_ref()
            .filter(|r| {
                !snapshot.stale
                    && !snapshot.selection_changed
                    && !r.closed
                    && Some(r.session) == snapshot.connection
                    && r.state == Known::Known(BenchPhase::Armed)
            })
            .and_then(|r| snapshot.idle_received.zip(r.idle_time));
        if self.clock != clock {
            self.clock = clock;
            self.tick = None;
            self.refresh_clock(std::time::Instant::now(), cx);
        }
        if self.clock.is_none() {
            self.countdown = snapshot
                .observation
                .as_ref()
                .filter(|r| !r.closed && r.state == Known::Known(BenchPhase::Armed))
                .map(|_| "유휴 한계 · 남은 시간 알 수 없음".into());
        }
        self.safe_label = snapshot.safety_request_unavailable().map_or_else(
            || "안전 상태로".into(),
            |reason| format!("안전 상태로 · 쓸 수 없음({reason})").into(),
        );
        self.enabled = BenchAction::ITEMS.map(|(action, _, _)| action.enabled(snapshot));
        let report = snapshot
            .observation
            .as_ref()
            .filter(|r| !r.closed)
            .or(snapshot.preflight.as_ref())
            .or(snapshot.observation.as_ref());
        self.detail = snapshot
            .error
            .as_deref()
            .map(|fault| fault.description().into())
            .or_else(|| {
                report
                    .and_then(|r| r.detail.as_deref())
                    .map(|reason| hbs_station::bench_reason(reason).into())
            });
        let changed = match (&self.report, report) {
            (Some(old), Some(new)) => !Arc::ptr_eq(old, new),
            (None, None) => false,
            _ => true,
        };
        if changed {
            self.report = report.cloned();
            self.project(cx);
        }
        cx.notify();
    }
    fn refresh_clock(&mut self, now: std::time::Instant, cx: &mut Context<Self>) {
        self.tick = None;
        self.countdown = None;
        let Some((received, sample)) = self.clock else {
            return;
        };
        let interval =
            std::time::Duration::from_nanos(sample.deadline_ns.saturating_sub(sample.observed_ns));
        let left = interval.saturating_sub(now.saturating_duration_since(received));
        self.countdown = Some(if left.is_zero() {
            "유휴 한계 도달 · 엔진 응답 대기".into()
        } else {
            format!(
                "유휴 한계까지 약 {}초 · 엔진 시각 기준",
                left.as_secs() + u64::from(left.subsec_nanos() != 0)
            )
            .into()
        });
        if !left.is_zero() {
            let delay = left.min(std::time::Duration::from_secs(1));
            self.tick = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(delay).await;
                let _ = this.update(cx, |this, cx| {
                    this.refresh_clock(std::time::Instant::now(), cx);
                    cx.notify();
                });
            }));
        }
    }
    fn project(&mut self, cx: &mut Context<Self>) {
        let stamp = Rc::new(());
        self.projection = stamp.clone();
        let report = self.report.clone();
        let collapsed = self.collapsed.clone();
        let work = cx.background_spawn(async move { Rows::prepare(report.as_deref(), &collapsed) });
        cx.spawn(async move |this, cx| {
            let rows = work.await;
            let _ = this.update(cx, |panel, cx| {
                if Rc::ptr_eq(&stamp, &panel.projection) {
                    panel
                        .tree
                        .update(cx, |tree, cx| tree.set_source(Rc::new(rows), cx));
                }
            });
        })
        .detach();
    }
    pub fn frame(&self, cx: &App) -> TreeFrame {
        self.tree.read(cx).frame()
    }
    pub fn status(&self) -> &str {
        &self.status
    }
}
impl Render for BenchPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut controls = div().flex().flex_wrap();
        for (i, (action, id, text)) in BenchAction::ITEMS.iter().copied().enumerate() {
            let this = cx.weak_entity();
            let label = if action == BenchAction::MakeSafe {
                self.safe_label.clone()
            } else {
                SharedString::from(text)
            };
            controls = controls.child(
                hbs_ui::Button::new(id, label, &self.focus[i], self.look.clone())
                    .disabled(!self.enabled[i])
                    .on_activate(move |_, cx| {
                        let _ = this.update(cx, |panel, cx| {
                            if panel.enabled[i] {
                                cx.emit(action)
                            }
                        });
                    }),
            );
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(self.status.clone())
            .children(self.countdown.clone())
            .children(self.detail.clone())
            .child(controls)
            .child(div().flex_1().min_h_0().child(self.tree.clone()))
    }
}

#[cfg(test)]
#[path = "../tests/panel/mod.rs"]
mod tests;
