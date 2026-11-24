use crate::{
    ActionState, RunFrame, RunPanelError, RunPanelEvent, RunServices, STAGE,
    launch::{Launch, LaunchEvent, error},
};
use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, Subscription,
    Window, div, prelude::*,
};
use hbs_runs::{EndCause, FrameKind, Known, Phase, RunsEvent, RunsSnapshot};
use hbs_station::{SessionState, StationEvent};
use hbs_ui::{Button, UiAppearance, focus_handle, focus_scope, icons::Icon};
use std::sync::Arc;

pub struct RunPanel {
    pub(super) services: RunServices,
    pub(super) appearance: Entity<UiAppearance>,
    pub(super) focus: [FocusHandle; 9],
    pub(super) tick: Option<gpui::Task<()>>,
    pub(super) clock: Option<(std::time::Instant, std::time::Duration)>,
    pub(super) frame: RunFrame,
    pub(super) snapshot: Arc<RunsSnapshot>,
    launch: Entity<Launch>,
    positions: Arc<[gpui::SharedString]>,
    _subscriptions: Vec<Subscription>,
}
pub fn create_run_panel(
    s: RunServices,
    a: Entity<UiAppearance>,
    tab_index: isize,
    window: &mut Window,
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
            cx.subscribe_in(
                &launch,
                window,
                |this: &mut RunPanel, _, e: &LaunchEvent, window, cx| match e {
                    LaunchEvent::State(crate::WorkStep::Review)
                        if this.launch.read(cx).review_for_rerun =>
                    {
                        this.focus[1].focus(window, cx);
                        cx.notify();
                    }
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
            tick: None,
            clock: None,
            frame: RunFrame {
                debug: None,
                stage: STAGE.into(),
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
            Phase::Ended => r.outcome.as_ref().map_or_else(
                || "끝남 · 결과 알 수 없음".into(),
                |outcome| outcome.message(),
            ),
        });
        let st = self.services.station.read(cx).snapshot();
        let start =
            if phase.is_some_and(|p| p != Phase::Ended) || self.launch.read(cx).work.is_some() {
                disabled("다른 실행이 진행 중임")
            } else if !self.services.station.read(cx).can_attempt_launch()
                && let Err(e) = &st.engine
            {
                disabled(&e.to_string())
            } else if !matches!(
                st.session,
                SessionState::Idle | SessionState::Ended(_) | SessionState::Ready
            ) {
                disabled("엔진 세션이 열려 있음")
            } else {
                ActionState::Enabled
            };
        let debug = current.and_then(crate::debug_controls::frame);
        let stop = if let Some(frame) = &debug {
            frame.stop.clone()
        } else if phase == Some(Phase::Running) {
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
                let frames = debug
                    .as_ref()
                    .map(|d| d.observation.frames.as_slice())
                    .unwrap_or(r.frames.as_ref());
                frames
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
        let stage = current.map_or_else(
            || STAGE.into(),
            |run| {
                let recorded = run.outcome.as_ref().and_then(|o| o.results.as_ref().ok());
                match recorded {
                    Some(record) => hbs_runs::stage_text(
                        record.header().target,
                        record.refusal().map(|r| r.stage),
                    ),
                    None => hbs_runs::stage_text(run.request.target.source(), None),
                }
            },
        );
        let frames = current.map(|r| {
            debug.as_ref().map_or_else(
                || r.frames.clone(),
                |d| Arc::from(d.observation.frames.as_slice()),
            )
        });
        let clock = current
            .and_then(|r| {
                debug
                    .as_ref()
                    .and_then(|d| d.hold_interval(r))
                    .zip(r.debug_received)
            })
            .map(|(interval, received)| (received, interval));
        self.frame = RunFrame {
            debug,
            stage,
            phase,
            status: status.map(Into::into),
            dut: current.map_or_else(
                || self.services.context.read(cx).snapshot().dut.clone(),
                |r| r.request.profile_chain.first().map(|f| f.path.clone()),
            ),
            frames,
            start: Some(start),
            stop: Some(stop),
            rerun: Some(rerun),
            message: self.frame.message.clone(),
        };
        self.snapshot = snapshot;
        if self.clock != clock {
            self.clock = clock;
            self.refresh_clock(std::time::Instant::now(), cx);
        } else if let Some(d) = &mut self.frame.debug {
            d.remaining = self.clock.map(|(at, span)| {
                crate::debug_controls::remaining(
                    span,
                    std::time::Instant::now().saturating_duration_since(at),
                )
            });
        }
        cx.notify();
        Ok(())
    }
    pub fn stop(&mut self, _: &mut Window, cx: &mut Context<Self>) -> Result<(), RunPanelError> {
        if let Some(d) = &self.frame.debug {
            return self.send_debug(
                d.id,
                d.observation.token,
                hbs_runs::DebugOperation::Stop,
                cx,
            );
        }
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
    pub(super) fn notice(&mut self, s: String, cx: &mut Context<Self>) {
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
        if let Some(surface) = crate::review::surface(
            true,
            &self.launch,
            &self.appearance,
            &self.focus[0],
            &self.focus[1],
            cx,
        ) {
            return surface;
        }
        let mut toolbar = div().flex().flex_wrap();
        let cells = [
            ("시작", self.frame.start.as_ref()),
            ("정지", self.frame.stop.as_ref()),
            ("마지막 실행 다시", self.frame.rerun.as_ref()),
        ];
        for (i, (label, state)) in cells.into_iter().enumerate() {
            let this = cx.weak_entity();
            let drawn = self
                .frame
                .debug
                .as_ref()
                .map(|d| (d.id, d.observation.token));
            toolbar = toolbar.child(
                Button::new(
                    ["run-start", "run-stop", "run-rerun"][i],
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
                            1 => match drawn {
                                Some((id, token)) => {
                                    v.send_debug(id, token, hbs_runs::DebugOperation::Stop, cx)
                                }
                                None => v.stop(w, cx),
                            },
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
        let icon = match self.snapshot.current.as_deref() {
            Some(run) if run.phase == Phase::StopRequested => Icon::Warning,
            Some(run) if run.phase == Phase::Ended => {
                match run.outcome.as_ref().map(|o| &o.cause) {
                    Some(EndCause::OutcomeUnknown(_)) => crate::OUTCOME_UNKNOWN_ICON,
                    Some(
                        EndCause::ClientError(_) | EndCause::EngineEnded(_) | EndCause::Refused(_),
                    ) => Icon::Error,
                    Some(EndCause::Stopped) => Icon::Warning,
                    _ => Icon::Info,
                }
            }
            _ => Icon::Info,
        };
        focus_scope("run-panel", &self.focus[0], style)
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .child(crate::label(
                self.frame.stage.clone(),
                Icon::Info,
                &self.appearance,
            ))
            .child(
                self.frame
                    .dut
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "DUT 프로필을 고르지 않음".into()),
            )
            .child(crate::label(status.to_owned(), icon, &self.appearance))
            .child(toolbar)
            .children(self.debug_toolbar(cx))
            .children(
                self.positions
                    .iter()
                    .cloned()
                    .map(|text| crate::label(text, Icon::Info, &self.appearance)),
            )
            .children(
                self.frame
                    .message
                    .clone()
                    .map(|text| crate::label(text, Icon::Warning, &self.appearance)),
            )
            .into_any_element()
    }
}
