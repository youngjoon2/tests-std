//! Bounded batches are shared across snapshots. Reception never opens a device.
use crate::{BenchPhase, BenchSnapshot, StationError};
use hbs_engine_client::{ClientEvent, DebugState, Known, Target};
pub use hbs_engine_client::{ManualArgument, ManualCompletion, manual_argument};
pub use hbs_engine_client::{
    ManualAt, ManualBinding, ManualKind, ManualLimit, ManualRequest, ManualResult, ManualTarget,
    MonitorIssue, MonitorIssueKind, MonitorReading, MonitorUpdate,
};
use std::{collections::VecDeque, sync::Arc};
const HISTORY_BATCHES: usize = 128;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MonitorSnapshot {
    pub session: Option<u64>,
    pub batches: VecDeque<Arc<MonitorUpdate>>,
    /// Missing measurement batches and losses declared in delivered batches.
    pub missing_batches: u64,
    pub reported_loss: u64,
    /// Previously received batches evicted by this viewer's history bound.
    pub evicted: u64,
}
impl MonitorSnapshot {
    pub(crate) fn for_session(session: u64) -> Self {
        Self {
            session: Some(session),
            ..Self::default()
        }
    }
    fn push(&mut self, next: Arc<MonitorUpdate>) -> bool {
        let current = self.batches.back().map_or(0, |b| b.sequence);
        if self.session != Some(next.session) || next.sequence <= current {
            return false;
        }
        self.missing_batches = self
            .missing_batches
            .saturating_add(next.sequence - current - 1);
        self.reported_loss = self.reported_loss.saturating_add(next.lost);
        if self.batches.len() == HISTORY_BATCHES {
            self.batches.pop_front();
            self.evicted = self.evicted.saturating_add(1);
        }
        self.batches.push_back(next);
        true
    }
}
impl BenchSnapshot {
    pub(super) fn observe_monitor(&mut self, event: &ClientEvent) -> bool {
        match event {
            ClientEvent::Monitor(value) if self.connection == Some(value.session) => {
                Arc::make_mut(&mut self.monitor).push(value.clone())
            }
            ClientEvent::Debug(d)
                if self.connection.is_some() && d.target == Known::Known(Target::Bench) =>
            {
                let halt = matches!(
                    d.state,
                    Known::Known(
                        DebugState::Paused | DebugState::AtFailure | DebugState::AtBreakpoint
                    )
                )
                .then(|| (d.run.clone(), d.token));
                if self.halt == halt {
                    return false;
                }
                self.halt = halt;
                true
            }
            ClientEvent::Finished(_) | ClientEvent::Ended(_) => self.halt.take().is_some(),
            _ => false,
        }
    }
    pub fn halted_position(&self) -> Option<ManualAt> {
        self.halt.as_ref().map(|(run, token)| ManualAt::Halted {
            run: run.clone(),
            token: *token,
        })
    }
    pub fn manual_available(&self, req: &ManualRequest) -> Result<(), StationError> {
        let fail = |s: &str| StationError::ManualUnavailable(s.into());
        let report = self
            .current_observation()
            .ok_or_else(|| fail("현재 벤치 연결의 관찰 없음"))?;
        if report.session != req.session || report.revision != Some(req.revision) {
            return Err(StationError::BenchDataStale);
        }
        if let ManualTarget::Endpoint { limits, .. } = &req.target
            && limits.is_empty()
        {
            return Err(fail("수동 세션 한계 없음"));
        }
        if report.state == Known::Known(BenchPhase::Running) {
            return Err(fail("실행 중"));
        }
        match &req.kind {
            Known::Unrecognized(word) => return Err(fail(&format!("이 버전이 모르는 값 {word}"))),
            Known::Known(ManualKind::Invoke)
                if !matches!(
                    report.state,
                    Known::Known(BenchPhase::Armed | BenchPhase::Paused)
                ) =>
            {
                return Err(fail("무장 또는 일시 정지 확인 필요"));
            }
            _ => {}
        }
        match &req.at {
            ManualAt::Idle { .. }
                if self.halt.is_none()
                    && matches!(
                        report.state,
                        Known::Known(
                            BenchPhase::Armed | BenchPhase::Disarmed | BenchPhase::SafeConfirmed
                        )
                    ) =>
            {
                Ok(())
            }
            ManualAt::Halted { run, token }
                if report.state == Known::Known(BenchPhase::Paused)
                    && self
                        .halt
                        .as_ref()
                        .is_some_and(|(r, t)| r == run && t == token) =>
            {
                Ok(())
            }
            _ => Err(fail("실행 위치 또는 벤치 상태가 바뀜")),
        }
    }
}
