//! Only the displayed run and observation token authorize a live control.
use crate::{ActionState, RunPanel, RunPanelError, launch::error};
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

pub(crate) const BUTTONS: [(Icon, &str); 5] = [
    (Icon::Run, "F5"),
    (Icon::Pause, "F6"),
    (Icon::StepOver, "F10"),
    (Icon::DownArrow, "F11"),
    (Icon::UpArrow, "Shift+F11"),
];
/// The debug toolbar's five operations with their button ids and labels: a run's toolbar and
/// the plan replay's (`replay.rs`) are the same buttons.
pub(crate) fn commands(
    lang: hbs_ui::UiLanguage,
) -> [(DebugCommand, &'static str, &'static str); 5] {
    [
        (
            DebugCommand::Continue,
            "debug-continue",
            lang.label("Continue", "계속"),
        ),
        // The operation of `ux.md` 7.1 (`Continue, Pause, Stop`; the key table's F6 `일시 정지`),
        // not the debug state word `Paused`.
        (
            DebugCommand::Pause,
            "debug-pause",
            lang.label("Pause", "일시 정지"),
        ),
        (DebugCommand::StepOver, "debug-over", "Step Over"),
        (DebugCommand::StepIn, "debug-in", "Step In"),
        (DebugCommand::StepOut, "debug-out", "Step Out"),
    ]
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugFrame {
    pub id: RunId,
    pub observation: Arc<DebugChanged>,
    pub state: SharedString,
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
/// The name of a clock (ux.md 3: every time names its clock), for the debug toolbar's
/// observation time and the inspection's times (FX-LIVE).
pub(crate) fn clock_text(lang: hbs_ui::UiLanguage, clock: &Known<ClockName>) -> String {
    match clock {
        Known::Known(c) => match c {
            ClockName::Virtual => lang.label("Virtual", "가상").to_owned(),
            ClockName::Engine => hbs_schema::language::StatusWord::Engine
                .label_with(lang.labels())
                .into(),
            ClockName::Adapter => lang.label("Adapter", "어댑터").into(),
            ClockName::Device => lang.label("Device", "장비").into(),
        },
        Known::Unrecognized(v) => format!(
            "{} {v}",
            hbs_schema::language::StatusWord::ValueUnknownToThisVersion.label_with(lang.labels())
        ),
    }
}
/// The words of a debug operation's reason, for a run and for the plan replay alike.
pub(crate) fn reason_text(lang: hbs_ui::UiLanguage, reason: DebugUnavailable) -> &'static str {
    use DebugUnavailable::*;
    match reason {
        NothingRunning => hbs_schema::language::StatusWord::NoActiveRun.label_with(lang.labels()),
        PlanEnd => lang.label("End of plan", "계획 끝"),
        Stale => hbs_schema::language::StatusWord::Stale.label_with(lang.labels()),
        RoundsUnknown => lang.label("Iteration count unknown", "반복 횟수 알 수 없음"),
        AlreadyEnded => hbs_schema::language::StatusWord::Finished.label_with(lang.labels()),
        NotHalted => hbs_schema::language::StatusWord::Running.label_with(lang.labels()),
        AlreadyHalted => lang.label("Run already paused", "이미 멈춘 실행"),
        StopRequested => hbs_schema::language::StatusWord::StopRequested.label_with(lang.labels()),
        StateUnknown => lang.label("Debug state unknown", "디버그 상태 알 수 없음"),
        // The second stop was accepted: the Stop is off with the reason the run panel gives a
        // run that is not a debug run (S3-C decisions 93.3).
        StopAlreadyRequested => crate::panel::STOP_ALREADY_REQUESTED.text(lang),
    }
}
fn action(lang: hbs_ui::UiLanguage, run: &RunView, command: DebugCommand) -> ActionState {
    run.debug_action(command).map_or_else(
        |r| ActionState::Unavailable(reason_text(lang, r).into()),
        |_| ActionState::Enabled,
    )
}
pub(super) fn frame(lang: hbs_ui::UiLanguage, run: &RunView) -> Option<DebugFrame> {
    let d = run.debug.as_ref()?;
    let state = match &d.state {
        // The run's own end words: `정지 완료`, `끝남 · 제어 상실 · …` (FR-UXB-14), the run
        // panel's and the monitor's (`RunView::state_words`).
        _ if run.phase == Phase::Ended => run.state_words(crate::model_language(lang)),
        Known::Known(x) => match x {
            DebugState::Running => {
                hbs_schema::language::StatusWord::Running.label_with(lang.labels())
            }
            DebugState::Paused => {
                hbs_schema::language::StatusWord::Paused.label_with(lang.labels())
            }
            DebugState::AtBreakpoint => {
                hbs_schema::language::StatusWord::PausedBreakpoint.label_with(lang.labels())
            }
            DebugState::AtFailure => {
                hbs_schema::language::StatusWord::PausedFailureOrError.label_with(lang.labels())
            }
            DebugState::StopRequested => {
                hbs_schema::language::StatusWord::StopRequested.label_with(lang.labels())
            }
            DebugState::Ended => {
                hbs_schema::language::StatusWord::Finished.label_with(lang.labels())
            }
        }
        .into(),
        Known::Unrecognized(raw) => format!(
            "{} {raw}",
            hbs_schema::language::StatusWord::ValueUnknownToThisVersion.label_with(lang.labels())
        ),
    };
    let state_word = SharedString::from(state.clone());
    let position = if run.phase == Phase::Ended {
        state
    } else if let Some(step) = &d.step {
        // The file of the line too: a group of another file can hold it (FR-UXB-26).
        hbs_ui::ui_format!(
            lang,
            "{state} · Execution position · {}",
            "{state} · 실행 중 위치 · {}",
            crate::line_place(lang, &run.request, step)
        )
    } else {
        state
    };
    let timestamp = match &d.at {
        Some((clock, n)) => {
            let clock = clock_text(lang, clock);
            // In its largest unit, exactly, with its clock (FR-UXB-26).
            hbs_ui::ui_format!(
                lang,
                "Observation time · {} · {clock} clock",
                "관찰 시각 · {} · {clock} 시계",
                hbs_runs::time_text::nanos_text(n.0)
            )
        }
        None => lang
            .label("Observation time unknown", "관찰 시각 알 수 없음")
            .into(),
    };
    let keep = if run.phase != Phase::Ended
        && held(d)
        && matches!(run.request.target, RunTarget::Bench { .. })
        && d.until.is_some()
        && matches!(&d.at,Some((Known::Known(ClockName::Engine),at)) if Some(*at)<=d.until)
    {
        ActionState::Enabled
    } else {
        ActionState::Unavailable(
            lang.label("No timed bench pause", "기한 있는 벤치 일시 정지 없음")
                .into(),
        )
    };
    Some(DebugFrame {
        id: run.id,
        observation: d.clone(),
        state: state_word,
        position: position.into(),
        timestamp: timestamp.into(),
        bench_power: (run.phase != Phase::Ended
            && matches!(&run.request.target, RunTarget::Bench { .. })
            && held(d))
        .then(|| {
            lang.label(
                "Bench paused · Device powered",
                "벤치 일시 정지 중 · 장비 전원 공급 중",
            )
            .into()
        }),
        remaining: None,
        actions: commands(lang).map(|(op, _, _)| action(lang, run, op)),
        stop: action(lang, run, DebugCommand::Stop),
        keep,
    })
}
pub(super) fn remaining(
    lang: hbs_ui::UiLanguage,
    span: Duration,
    elapsed: Duration,
) -> SharedString {
    let left = span.saturating_sub(elapsed);
    if left.is_zero() {
        hbs_schema::language::StatusWord::PauseLimitReachedAwaitingEngineObservation
            .label_with(lang.labels())
            .into()
    } else {
        hbs_ui::ui_format!(
            lang,
            "About {} s until pause limit · Engine clock",
            "일시 정지 한계까지 약 {}초 · 엔진 시계 기준",
            left.as_secs() + u64::from(left.subsec_nanos() != 0)
        )
        .into()
    }
}
impl RunPanel {
    pub fn refresh_clock(&mut self, now: Instant, cx: &mut Context<Self>) {
        let lang = self.appearance.read(cx).snapshot().language;
        self.tick = None;
        let Some((received, span)) = self.clock else {
            return;
        };
        let Some(d) = &mut self.frame.debug else {
            return;
        };
        let elapsed = now.saturating_duration_since(received);
        d.remaining = Some(remaining(lang, span, elapsed));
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
        let run = self.snapshot.current.as_ref().ok_or_else(|| {
            error(crate::words(|lang| {
                hbs_schema::language::StatusWord::NoActiveRun.label_with(lang.labels())
            }))
        })?;
        let d = self.frame.debug.as_ref().ok_or_else(|| {
            error(crate::words(|lang| {
                lang.label("No debug observation", "디버그 관찰 없음")
            }))
        })?;
        let op = run
            .debug_action(command)
            .map_err(|reason| error(crate::words(|lang| reason_text(lang, reason))))?;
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
            .map_err(|e| {
                error(crate::words(|lang| {
                    e.reason_in(crate::model_language(lang))
                }))
            })
    }
    pub(super) fn debug_toolbar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let lang = self.appearance.read(cx).snapshot().language;
        let debug = self.frame.debug.as_ref();
        let mut controls = div().flex().items_center();
        for (i, (cmd, id, label)) in commands(lang).into_iter().enumerate() {
            let (icon, key) = BUTTONS[i];
            let unavailable = debug.map_or_else(
                || {
                    Some(
                        lang.label(
                            "Unavailable (no active debug run)",
                            "쓸 수 없음(디버그 실행 없음)",
                        )
                        .into(),
                    )
                },
                |d| crate::panel::reason(lang, Some(&d.actions[i])),
            );
            let action = debug.and_then(|d| {
                Some((
                    d.id,
                    d.observation.token,
                    self.snapshot.current.as_ref()?.debug_action(cmd).ok()?,
                ))
            });
            let v = cx.weak_entity();
            controls = controls.child(
                Button::new(
                    id,
                    format!("{label}  {key}"),
                    &self.focus[3 + i],
                    self.appearance.clone(),
                )
                .icon_only(icon)
                .disabled_reason(unavailable)
                .on_activate(move |_, cx| {
                    if let Some((id, token, op)) = action {
                        let _ = v.update(cx, |p, cx| {
                            if let Err(e) = p.send_debug(id, token, op, cx) {
                                p.notice(crate::words(|lang| e.text(lang)), cx);
                            }
                        });
                    }
                }),
            );
        }
        if let Some(d) = debug.filter(|d| d.remaining.is_some()) {
            let (id, token) = (d.id, d.observation.token);
            let v = cx.weak_entity();
            controls = controls.child(
                Button::new(
                    "debug-keep",
                    hbs_schema::language::StatusWord::ExtendPause.label_with(lang.labels()),
                    &self.focus[8],
                    self.appearance.clone(),
                )
                .disabled_reason(crate::panel::reason(lang, Some(&d.keep)))
                .on_activate(move |_, cx| {
                    let _ = v.update(cx, |p, cx| {
                        if let Err(e) = p.send_debug(id, token, DebugOperation::KeepPaused, cx) {
                            p.notice(crate::words(|l| e.text(l)), cx);
                        }
                    });
                }),
            );
        }
        Some(controls.into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zero_local_time_still_waits_for_an_engine_observation() {
        let span = Duration::from_millis(1100);
        assert!(
            remaining(hbs_ui::UiLanguage::Korean, span, Duration::from_millis(50)).contains("2초")
        );
        assert!(
            remaining(
                hbs_ui::UiLanguage::Korean,
                span,
                Duration::from_millis(1099)
            )
            .contains("1초")
        );
        assert_eq!(
            remaining(hbs_ui::UiLanguage::Korean, span, span),
            "일시 정지 한계 도달 · 엔진 관찰 대기"
        );
    }
}
