//! Only the displayed run and observation token authorize a live control.
use crate::{ActionState, RunPanel, RunPanelError, launch::error, panel::button_text};
use gpui::{AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, div};
use hbs_runs::{
    DebugChanged, DebugOperation, DebugState, Known, Phase, RunId, RunTarget, RunView,
    debug::{DebugCommand, DebugUnavailable},
};
use hbs_schema::ClockName;
use hbs_ui::{Button, icons::Icon};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

const COMMANDS: [(DebugCommand, &str, &str); 5] = [
    (DebugCommand::Continue, "debug-continue", "계속"),
    (DebugCommand::Pause, "debug-pause", "일시 정지"),
    (DebugCommand::StepOver, "debug-over", "Step Over"),
    (DebugCommand::StepIn, "debug-in", "Step In"),
    (DebugCommand::StepOut, "debug-out", "Step Out"),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugFrame {
    pub id: RunId,
    pub observation: Arc<DebugChanged>,
    pub position: SharedString,
    pub timestamp: SharedString,
    pub bench_power: Option<SharedString>,
    pub remaining: Option<SharedString>,
    pub actions: [ActionState; 5],
    pub stop: ActionState,
    pub keep: ActionState,
}
fn held(d: &DebugChanged) -> bool {
    matches!(
        d.state,
        Known::Known(DebugState::Paused | DebugState::AtFailure | DebugState::AtBreakpoint)
    )
}
impl DebugFrame {
    pub(super) fn hold_interval(&self, run: &RunView) -> Option<Duration> {
        if run.phase == Phase::Ended
            || !matches!(run.request.target, RunTarget::Bench { .. })
            || !held(&self.observation)
        {
            return None;
        }
        let (Known::Known(ClockName::Engine), at) = self.observation.at.as_ref()? else {
            return None;
        };
        Some(Duration::from_nanos(
            self.observation.until?.0.checked_sub(at.0)?,
        ))
    }
}
fn reason_text(reason: DebugUnavailable) -> &'static str {
    use DebugUnavailable::*;
    match reason {
        NothingRunning => "진행 중인 실행 없음",
        PlanEnd => "계획 끝",
        Stale => "낡음",
        RoundsUnknown => "반복 횟수 알 수 없음",
        AlreadyEnded => "끝남",
        NotHalted => "실행 중",
        AlreadyHalted => "이미 멈춘 실행",
        StopRequested => "정지 요청됨",
        StateUnknown => "디버그 상태 알 수 없음",
    }
}
fn action(run: &RunView, command: DebugCommand) -> ActionState {
    run.debug_action(command).map_or_else(
        |r| ActionState::Unavailable(reason_text(r).into()),
        |_| ActionState::Enabled,
    )
}
pub(super) fn frame(run: &RunView) -> Option<DebugFrame> {
    let d = run.debug.as_ref()?;
    let state = match &d.state {
        _ if run.phase == Phase::Ended => "끝남".to_owned(),
        Known::Known(x) => match x {
            DebugState::Running => "실행 중",
            DebugState::Paused => "일시 정지",
            DebugState::AtBreakpoint => "일시 정지 · 중단점",
            DebugState::AtFailure => "일시 정지 · 실패 또는 오류",
            DebugState::StopRequested => "정지 요청됨",
            DebugState::Ended => "끝남",
        }
        .into(),
        Known::Unrecognized(raw) => format!("이 버전이 모르는 값 {raw}"),
    };
    let position = if run.phase == Phase::Ended {
        state
    } else if let Some(step) = &d.step {
        format!("{state} · 실행 중 위치 · 줄 {}", step.line)
    } else {
        state
    };
    let timestamp = match &d.at {
        Some((clock, n)) => {
            let clock = match clock {
                Known::Known(c) => match c {
                    ClockName::Virtual => "가상".to_owned(),
                    ClockName::Engine => "엔진".into(),
                    ClockName::Adapter => "어댑터".into(),
                    ClockName::Device => "장비".into(),
                },
                Known::Unrecognized(v) => format!("이 버전이 모르는 값 {v}"),
            };
            format!("관찰 시각 · {} ns · {clock} 시계", n.0)
        }
        None => "관찰 시각 알 수 없음".into(),
    };
    let keep = if run.phase != Phase::Ended
        && held(d)
        && matches!(run.request.target, RunTarget::Bench { .. })
        && d.until.is_some()
        && matches!(&d.at,Some((Known::Known(ClockName::Engine),at)) if Some(*at)<=d.until)
    {
        ActionState::Enabled
    } else {
        ActionState::Unavailable("기한 있는 벤치 일시 정지 없음".into())
    };
    Some(DebugFrame {
        id: run.id,
        observation: d.clone(),
        position: position.into(),
        timestamp: timestamp.into(),
        bench_power: (run.phase != Phase::Ended
            && matches!(&run.request.target, RunTarget::Bench { .. })
            && held(d))
        .then(|| "벤치 일시 정지 중 · 장비 전원 공급 중".into()),
        remaining: None,
        actions: COMMANDS.map(|(op, _, _)| action(run, op)),
        stop: action(run, DebugCommand::Stop),
        keep,
    })
}
pub(super) fn remaining(span: Duration, elapsed: Duration) -> SharedString {
    let left = span.saturating_sub(elapsed);
    if left.is_zero() {
        "일시 정지 한계 도달 · 엔진 관찰 대기".into()
    } else {
        format!(
            "일시 정지 한계까지 약 {}초 · 엔진 시계 기준",
            left.as_secs() + u64::from(left.subsec_nanos() != 0)
        )
        .into()
    }
}
impl RunPanel {
    pub fn refresh_clock(&mut self, now: Instant, cx: &mut Context<Self>) {
        self.tick = None;
        let Some((received, span)) = self.clock else {
            return;
        };
        let Some(d) = &mut self.frame.debug else {
            return;
        };
        let elapsed = now.saturating_duration_since(received);
        d.remaining = Some(remaining(span, elapsed));
        let delay = span.saturating_sub(elapsed).min(Duration::from_secs(1));
        if !delay.is_zero() {
            self.tick = Some(cx.spawn(async move |view, cx| {
                cx.background_executor().timer(delay).await;
                let _ = view.update(cx, |v, cx| {
                    v.refresh_clock(Instant::now(), cx);
                    cx.notify();
                });
            }));
        }
    }
    pub fn debug_command(
        &mut self,
        command: DebugCommand,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        let run = self
            .snapshot
            .current
            .as_ref()
            .ok_or_else(|| error("진행 중인 실행 없음"))?;
        let d = self
            .frame
            .debug
            .as_ref()
            .ok_or_else(|| error("디버그 관찰 없음"))?;
        let op = run
            .debug_action(command)
            .map_err(|reason| error(reason_text(reason)))?;
        self.send_debug(d.id, d.observation.token, op, cx)
    }
    pub(super) fn send_debug(
        &mut self,
        id: RunId,
        token: u64,
        op: DebugOperation,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        self.services()
            .runs()
            .update(cx, |runs, cx| runs.debug_control(id, token, op, None, cx))
            .map_err(|e| error(e.to_string()))
    }
    pub(super) fn debug_toolbar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.frame.debug.as_ref()?;
        let mut controls = div().flex().flex_wrap();
        let current = self.snapshot.current.as_ref()?;
        for (i, (id, label, state, op)) in COMMANDS
            .iter()
            .enumerate()
            .map(|(i, (cmd, id, label))| {
                (*id, *label, &d.actions[i], current.debug_action(*cmd).ok())
            })
            .chain(std::iter::once((
                "debug-keep",
                "정지 유지",
                &d.keep,
                Some(DebugOperation::KeepPaused),
            )))
            .enumerate()
        {
            let (run, token) = (d.id, d.observation.token);
            let this = cx.weak_entity();
            controls = controls.child(
                Button::new(
                    id,
                    button_text(label, Some(state)),
                    &self.focus[3 + i],
                    self.appearance.clone(),
                )
                .disabled(state != &ActionState::Enabled)
                .on_activate(move |_, cx| {
                    if let Some(op) = op {
                        let _ = this.update(cx, |v, cx| {
                            if let Err(e) = v.send_debug(run, token, op, cx) {
                                v.notice(e.to_string(), cx);
                            }
                        });
                    }
                }),
            );
        }
        Some(
            div()
                .flex()
                .flex_col()
                .child(crate::label(
                    d.position.clone(),
                    Icon::Info,
                    &self.appearance,
                ))
                .children(d.bench_power.clone())
                .child(d.timestamp.clone())
                .children(d.remaining.clone())
                .child(controls)
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zero_local_time_still_waits_for_an_engine_observation() {
        let span = Duration::from_millis(1100);
        assert!(remaining(span, Duration::from_millis(50)).contains("2초"));
        assert!(remaining(span, Duration::from_millis(1099)).contains("1초"));
        assert_eq!(
            remaining(span, span),
            "일시 정지 한계 도달 · 엔진 관찰 대기"
        );
    }
}
