use crate::{
    ActionState, OUTCOME_UNKNOWN, RunFrame, RunPanelError, RunPanelEvent, RunServices, STAGE,
    launch::{Launch, LaunchEvent, error},
};
use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, Subscription,
    Window, div, prelude::*,
};
use hbs_runs::{EndCause, FrameKind, Known, Phase, RunsEvent, RunsSnapshot};
use hbs_station::{SessionState, StationEvent};
use hbs_ui::{Button, UiAppearance, focus_handle, focus_scope, icons::Icon, theme::Token};
use std::sync::Arc;

pub struct RunPanel {
    services: RunServices,
    appearance: Entity<UiAppearance>,
    focus: [FocusHandle; 3],
    frame: RunFrame,
    snapshot: Arc<RunsSnapshot>,
    launch: Entity<Launch>,
    positions: Arc<[gpui::SharedString]>,
    _subscriptions: Vec<Subscription>,
}
pub fn create_run_panel(
    s: RunServices,
    a: Entity<UiAppearance>,
    tab_index: isize,
    _: &mut Window,
    cx: &mut App,
) -> Entity<RunPanel> {
    let launch = s.launch(cx);
    cx.new(|cx| {
        let subs = vec![
            cx.subscribe(
                &s.runs,
                |this: &mut RunPanel, _, e: &RunsEvent, cx| match e {
                    RunsEvent::Changed(snapshot) => {
                        let _ = this.show(snapshot.clone(), cx);
                    }
                    RunsEvent::ControlError { detail, .. } => this.notice(detail.to_string(), cx),
                    _ => {}
                },
            ),
            cx.subscribe(&s.context, |this: &mut RunPanel, _, _, cx| {
                let _ = this.show(this.snapshot.clone(), cx);
            }),
            cx.subscribe(
                &s.station,
                |this: &mut RunPanel, _, _: &StationEvent, cx| {
                    let _ = this.show(this.snapshot.clone(), cx);
                },
            ),
            cx.subscribe(
                &launch,
                |this: &mut RunPanel, _, e: &LaunchEvent, cx| match e {
                    LaunchEvent::Failed(msg) => this.notice(msg.to_string(), cx),
                    _ => {
                        let _ = this.show(this.snapshot.clone(), cx);
                    }
                },
            ),
        ];
        let snapshot = s.runs.read(cx).snapshot();
        let mut view = RunPanel {
            services: s,
            appearance: a,
            focus: std::array::from_fn(|i| focus_handle(tab_index + i as isize, cx)),
            launch,
            snapshot: snapshot.clone(),
            positions: Arc::from([]),
            frame: RunFrame {
                stage: STAGE,
                phase: None,
                status: None,
                dut: None,
                frames: None,
                start: None,
                stop: None,
                rerun: None,
                message: None,
            },
            _subscriptions: subs,
        };
        let _ = view.show(snapshot, cx);
        view
    })
}
impl RunPanel {
    pub fn services(&self) -> &RunServices {
        &self.services
    }
    pub fn frame(&self) -> RunFrame {
        self.frame.clone()
    }
    pub fn show(
        &mut self,
        snapshot: Arc<RunsSnapshot>,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        let current = snapshot.current.as_deref();
        let phase = current.map(|r| r.phase);
        let status = current.map(|r| match r.phase {
            Phase::Starting => "시작 중".to_owned(),
            Phase::Running => "실행 중".to_owned(),
            Phase::StopRequested => "정지 요청됨".to_owned(),
            Phase::Ended => match r.outcome.as_ref().map(|o| &o.cause) {
                Some(EndCause::Finished) => "끝남".into(),
                Some(EndCause::Stopped) => "정지 완료".into(),
                Some(EndCause::Refused(reason)) => reason.message.clone(),
                Some(EndCause::EngineEnded(r)) => format!("엔진 종료 · {r:?}"),
                Some(EndCause::ClientError(r)) => format!("제어 오류 · {r:?}"),
                Some(EndCause::OutcomeUnknown(r)) => format!("{OUTCOME_UNKNOWN} · {r:?}"),
                Some(other) => format!("이 버전이 모르는 값 {other:?}"),
                None => "끝남 · 결과 제공 안 됨".into(),
            },
        });
        let st = self.services.station.read(cx).snapshot();
        let start =
            if phase.is_some_and(|p| p != Phase::Ended) || self.launch.read(cx).work.is_some() {
                disabled("다른 실행이 진행 중임")
            } else if let Err(e) = &st.engine {
                disabled(&e.to_string())
            } else if !matches!(st.session, SessionState::Idle | SessionState::Ended(_)) {
                disabled("엔진 세션이 열려 있음")
            } else {
                ActionState::Enabled
            };
        let stop = if phase == Some(Phase::Running) {
            ActionState::Enabled
        } else if phase == Some(Phase::StopRequested) {
            disabled("정지가 이미 요청됨")
        } else {
            disabled("정지할 실행 없음")
        };
        let rerun = if snapshot.last.is_none() {
            disabled("마지막 실행 없음")
        } else {
            start.clone()
        };
        self.positions = current
            .map(|r| {
                r.frames
                    .iter()
                    .map(|f| {
                        let kind = match &f.kind {
                            Known::Known(FrameKind::Test) => "테스트",
                            Known::Known(FrameKind::Group) => "그룹",
                            Known::Known(FrameKind::Step) => "step",
                            Known::Unrecognized(word) => {
                                return format!("이 버전이 모르는 값 {word} · {}", f.title).into();
                            }
                        };
                        let mut label =
                            format!("실행 중 · {kind} · {} · 줄 {}", f.title, f.step.line);
                        for n in &f.iteration {
                            label.push_str(&format!(" · {n}회"));
                        }
                        label.into()
                    })
                    .collect()
            })
            .unwrap_or_default();
        self.frame = RunFrame {
            stage: STAGE,
            phase,
            status: status.map(Into::into),
            dut: current.map_or_else(
                || self.services.context.read(cx).snapshot().dut.clone(),
                |r| r.request.profile_chain.first().map(|f| f.path.clone()),
            ),
            frames: current.map(|r| r.frames.clone()),
            start: Some(start),
            stop: Some(stop),
            rerun: Some(rerun),
            message: self.frame.message.clone(),
        };
        self.snapshot = snapshot;
        cx.notify();
        Ok(())
    }
    pub fn stop(&mut self, _: &mut Window, cx: &mut Context<Self>) -> Result<(), RunPanelError> {
        available(self.frame.stop.as_ref())?;
        let id = self
            .snapshot
            .current
            .as_ref()
            .ok_or_else(|| error("정지할 실행 없음"))?
            .id;
        self.services
            .runs
            .update(cx, |r, cx| r.stop(id, cx))
            .map_err(|e| error(e.to_string()))
    }
    pub fn rerun(&mut self, _: &mut Window, cx: &mut Context<Self>) -> Result<(), RunPanelError> {
        available(self.frame.rerun.as_ref())?;
        let last = self
            .snapshot
            .last
            .as_ref()
            .ok_or_else(|| error("마지막 실행 없음"))?;
        self.launch.update(cx, |l, cx| l.rerun(last, cx))
    }
    fn notice(&mut self, s: String, cx: &mut Context<Self>) {
        self.frame.message = Some(s.clone().into());
        cx.emit(RunPanelEvent::Notice(s.into()));
        cx.notify();
    }
}
fn disabled(s: &str) -> ActionState {
    ActionState::Unavailable(Arc::from(s))
}
fn available(s: Option<&ActionState>) -> Result<(), RunPanelError> {
    match s {
        Some(ActionState::Enabled) => Ok(()),
        Some(ActionState::Unavailable(r)) => Err(error(r.clone())),
        None => Err(error("찾는 중")),
    }
}
pub(super) fn button_text(label: &str, s: Option<&ActionState>) -> String {
    match s {
        Some(ActionState::Enabled) => label.into(),
        Some(ActionState::Unavailable(r)) => format!("{label} · 쓸 수 없음({r})"),
        None => format!("{label} · 찾는 중"),
    }
}
impl EventEmitter<RunPanelEvent> for RunPanel {}
impl Focusable for RunPanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus[0].clone()
    }
}
impl Render for RunPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let mut toolbar = div().flex();
        let cells = [
            ("시작", self.frame.start.as_ref()),
            ("정지", self.frame.stop.as_ref()),
            ("마지막 실행 다시", self.frame.rerun.as_ref()),
        ];
        for (i, (label, state)) in cells.into_iter().enumerate() {
            let this = cx.weak_entity();
            toolbar = toolbar.child(
                Button::new(
                    ("run-action", i),
                    button_text(label, state),
                    &self.focus[i],
                    self.appearance.clone(),
                )
                .disabled(state != Some(&ActionState::Enabled))
                .on_activate(move |w, cx| {
                    let _ = this.update(cx, |v, cx| {
                        let result = match i {
                            0 => {
                                cx.emit(RunPanelEvent::Settings);
                                Ok(())
                            }
                            1 => v.stop(w, cx),
                            _ => v.rerun(w, cx),
                        };
                        if let Err(e) = result {
                            v.notice(e.to_string(), cx);
                        }
                    });
                }),
            );
        }
        let status = self
            .frame
            .status
            .as_deref()
            .unwrap_or("진행 중인 실행 없음");
        let icon = if status.starts_with(OUTCOME_UNKNOWN) {
            crate::OUTCOME_UNKNOWN_ICON
        } else {
            Icon::Info
        };
        focus_scope("run-panel", &self.focus[0], style)
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .child(STAGE)
            .child(
                self.frame
                    .dut
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "DUT 프로필을 고르지 않음".into()),
            )
            .child(
                div()
                    .flex()
                    .child(icon.draw(style.theme, Token::Text, style.metrics))
                    .child(status.to_owned()),
            )
            .child(toolbar)
            .children(self.positions.iter().cloned())
            .children(self.frame.message.clone())
    }
}
