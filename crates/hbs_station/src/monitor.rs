//! Bounded batches are shared across snapshots. Reception never opens a device.
use crate::{BenchPhase, BenchSnapshot, StationError, StationSnapshot};
use hbs_engine_client::{ClientEvent, ClockName, DebugState, Known, Nanos, Target};
pub use hbs_engine_client::{ManualArgument, ManualCompletion, ValueKind, manual_argument};
pub use hbs_engine_client::{
    ManualAt, ManualBinding, ManualKind, ManualLimit, ManualRequest, ManualResult, ManualTarget,
    MonitorIssue, MonitorIssueKind, MonitorReading, MonitorSession, MonitorUpdate,
};
use std::{collections::VecDeque, sync::Arc};
mod verification;
mod words;
pub use verification::{BASE_CAPABILITY, BenchReading, bench_readings, capability_verification};
pub use words::{ReadingText, reading_text_in, reading_text_parts_in, verification_level_in};
const HISTORY_BATCHES: usize = 128;
/// How many manual results of a bench connection the station keeps (UXR-C4) [출발점]: the oldest
/// is dropped and counted; its event stays in the record. A code constant, not a setting.
pub const MANUAL_RESULTS_KEPT: usize = 16;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MonitorSnapshot {
    /// Whose batches these are: a bench connection or a simulation run (FX-SIMMON).
    pub session: Option<MonitorSession>,
    pub batches: VecDeque<Arc<MonitorUpdate>>,
    /// Missing measurement batches and losses declared in delivered batches.
    pub missing_batches: u64,
    pub reported_loss: u64,
    /// Previously received batches evicted by this viewer's history bound.
    pub evicted: u64,
    /// The console lines of those evicted batches (UXR-C4): lines received and no longer kept.
    /// Never mixed with `missing_batches` and `reported_loss`, whose lines are not known.
    pub console_evicted: u64,
    /// Which run monitor of the station this is (MON-FIX): the station numbers the run monitors
    /// it opens 1, 2, … in the order of their first batches, so two runs of one id (in two
    /// engine sessions, or one after the other in one) are two numbers. A bench connection's
    /// monitor and a snapshot the station did not open have 0.
    pub opened: u64,
    /// A run's monitor whose run the engine said finished (its `run.finished`, MON-FIX): the
    /// engine sends every batch of a run before it, so a later batch of the same id in the same
    /// engine session is the next run's and opens its own monitor. Never set on a bench
    /// connection's monitor.
    pub finished: bool,
}
impl MonitorSnapshot {
    pub(crate) fn for_session(session: MonitorSession) -> Self {
        Self {
            session: Some(session),
            ..Self::default()
        }
    }
    /// The last value of each field of each role reading the batches hold, in role, reading
    /// and field order (FX-LIVE: the role readings a debug halt shows). A batch evicted by the
    /// history bound is not among them.
    pub fn last_readings(&self) -> Vec<&MonitorReading> {
        let mut last = std::collections::BTreeMap::new();
        for reading in self.batches.iter().flat_map(|batch| &batch.readings) {
            last.insert(
                (
                    reading.role.as_str(),
                    reading.reading.as_str(),
                    reading.field.as_str(),
                ),
                reading,
            );
        }
        last.into_values().collect()
    }
    /// The console lines of the kept batches, oldest first (UXR-C4): in the batches' order and,
    /// within one, the lines' order, each with the facts of its batch.
    pub fn console_lines(&self) -> impl Iterator<Item = ConsoleLine<'_>> {
        self.batches.iter().flat_map(|batch| {
            batch.console.iter().map(move |text| ConsoleLine {
                sequence: batch.sequence,
                at: batch.at,
                clock: &batch.clock,
                device: batch.device.as_deref(),
                text,
            })
        })
    }
    fn push(&mut self, next: Arc<MonitorUpdate>) -> bool {
        let current = self.batches.back().map_or(0, |b| b.sequence);
        if self.session.as_ref() != Some(&next.session) || next.sequence <= current {
            return false;
        }
        self.missing_batches = self
            .missing_batches
            .saturating_add(next.sequence - current - 1);
        self.reported_loss = self.reported_loss.saturating_add(next.lost);
        if self.batches.len() == HISTORY_BATCHES {
            let lines = self.batches.pop_front().map_or(0, |b| b.console.len());
            self.evicted = self.evicted.saturating_add(1);
            self.console_evicted = self
                .console_evicted
                .saturating_add(u64::try_from(lines).unwrap_or(u64::MAX));
        }
        self.batches.push_back(next);
        true
    }
}

/// One console line a monitor keeps ([`MonitorSnapshot::console_lines`]): the text as received,
/// with its batch's sequence, the host's observation time of the batch on the clock it names (not
/// the time the device wrote the line), and the device of a bench's batch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConsoleLine<'a> {
    pub sequence: u64,
    pub at: Nanos,
    pub clock: &'a Known<ClockName>,
    pub device: Option<&'a str>,
    pub text: &'a str,
}

/// One manual operation of a bench connection (UXR-C4): the request as it was sent and the
/// engine's answer to it. A `done` read whose answer has no `readings` has values the station
/// does not know; an answer of any other outcome has none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManualEntry {
    pub request: ManualRequest,
    pub result: ManualResult,
}

/// The manual results of the current bench connection in the order their answers came (UXR-C4):
/// the last [`MANUAL_RESULTS_KEPT`], and how many older ones were dropped. A new connection
/// begins an empty list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ManualResults {
    pub kept: VecDeque<Arc<ManualEntry>>,
    pub dropped: u64,
}
impl ManualResults {
    pub(super) fn push(&mut self, entry: ManualEntry) {
        if self.kept.len() == MANUAL_RESULTS_KEPT {
            self.kept.pop_front();
            self.dropped = self.dropped.saturating_add(1);
        }
        self.kept.push_back(Arc::new(entry));
    }
}

/// The monitor of a simulation run (FX-SIMMON, FR judgment 97): the run's batches as its
/// engine session delivered them, kept after the run ended and after its engine session
/// ended, until the first batch of another session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunMonitor {
    /// The engine session (the station's generation) whose run this is.
    pub generation: u64,
    /// The run's id, as the engine names it.
    pub run: Arc<str>,
    pub monitor: Arc<MonitorSnapshot>,
}

/// Whose values the monitor shows (FX-SIMMON): the session whose first batch came last. Its
/// header names it; the other session's batches stay where they are and do not join its strips.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MonitorShown {
    #[default]
    Bench,
    Run,
}

/// Whose monitor [`StationSnapshot::monitor_of`] gives (FX-LIVE).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MonitorOf<'a> {
    /// A simulation run: its engine session, its id as the engine names it, and the least number
    /// the station may have given its own run monitor ([`StationSnapshot::next_run_monitor`] when
    /// the run was asked to start, MON-FIX2): a monitor of the same engine session and id with a
    /// smaller number is an earlier run's of that id.
    Run {
        generation: u64,
        run: &'a str,
        from: u64,
    },
    /// A bench run: the generation of its connection.
    Bench(u64),
}

/// The values the monitor shows: the current bench connection's, or a simulation run's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShownMonitor<'a> {
    Bench(&'a Arc<MonitorSnapshot>),
    Run(&'a RunMonitor),
}
impl<'a> ShownMonitor<'a> {
    pub fn snapshot(self) -> &'a Arc<MonitorSnapshot> {
        match self {
            Self::Bench(monitor) => monitor,
            Self::Run(run) => &run.monitor,
        }
    }
}

impl RunMonitor {
    /// This can be the monitor of the run of the engine session `generation` and the id `run`
    /// that was asked to start when the station's next run monitor was to have the number `from`
    /// (MON-FIX2): the engine session and the id are the run's, and the station opened this
    /// monitor after that run was asked to start. A monitor opened before is an earlier run's:
    /// within one engine session a run id repeats once the run of that id finished, so the id
    /// alone does not tell the next run from the ended one until the next run's first batch. A
    /// later run of the id asks with a greater number: of two runs whose numbers both pass, the
    /// monitor is the later run's.
    pub fn is_of(&self, generation: u64, run: &str, from: u64) -> bool {
        self.generation == generation && *self.run == *run && self.monitor.opened >= from
    }
}

impl StationSnapshot {
    /// The number the station gives the next run monitor it opens (MON-FIX2): one more than the
    /// number of the last one, 1 before any. A run asked to start now has its own monitor, once
    /// its first batch comes, at this number or later; any run monitor the station holds now is
    /// an earlier run's. Whoever starts a run reads it right before the start and keeps it with
    /// the run (`hbs_runs::RunView::monitor_from`).
    pub fn next_run_monitor(&self) -> u64 {
        self.run_monitor
            .as_ref()
            .map_or(0, |m| m.monitor.opened)
            .saturating_add(1)
    }
    /// The values the monitor shows (FX-SIMMON): the session whose first batch came last, a
    /// bench connection's or a simulation run's. Before any run batch, the bench connection's.
    pub fn monitor(&self) -> ShownMonitor<'_> {
        match (&self.monitor_shown, &self.run_monitor) {
            (MonitorShown::Run, Some(run)) => ShownMonitor::Run(run),
            _ => ShownMonitor::Bench(&self.bench.monitor),
        }
    }
    /// The monitor of one run, whichever the monitor panel shows (FX-LIVE): a simulation run's
    /// by its engine session and id and a number from the least its run monitor may have
    /// (MON-FIX2), a bench run's by its connection's generation. `None` when the station holds no
    /// batch of that session.
    pub fn monitor_of(&self, of: &MonitorOf<'_>) -> Option<&Arc<MonitorSnapshot>> {
        match of {
            MonitorOf::Run {
                generation,
                run,
                from,
            } => self
                .run_monitor
                .as_ref()
                .filter(|m| m.is_of(*generation, run, *from))
                .map(|m| &m.monitor),
            MonitorOf::Bench(session) => Some(&self.bench.monitor)
                .filter(|m| m.session == Some(MonitorSession::Bench(*session))),
        }
    }
    /// A control event of the engine session `generation` for the monitor and the manual
    /// position. A bench batch goes to the current connection's monitor as before; a run's
    /// batch to that run's monitor, which a batch of another run replaces: another id, another
    /// engine session, or the same id after the run's `run.finished` (MON-FIX). The first batch
    /// of a session makes it the shown one. `true` when the snapshot changed.
    pub(super) fn observe_monitor(&mut self, generation: u64, event: &ClientEvent) -> bool {
        let ClientEvent::Monitor(batch) = event else {
            let finished = match event {
                ClientEvent::Finished(end) => self.run_finished(generation, &end.run),
                _ => false,
            };
            return self.bench.observe_monitor(event) | finished;
        };
        match &batch.session {
            MonitorSession::Bench(_) => {
                let first = self.bench.monitor.batches.is_empty();
                let pushed = self.bench.observe_monitor(event);
                if pushed && first {
                    self.monitor_shown = MonitorShown::Bench;
                }
                pushed
            }
            MonitorSession::Run(run) => {
                // A finished run takes no batch: one of its id is the next run's (MON-FIX).
                let same = self.run_monitor.as_ref().is_some_and(|m| {
                    m.generation == generation && *m.run == **run && !m.monitor.finished
                });
                let mut monitor = match self.run_monitor.take() {
                    Some(m) if same => m,
                    kept => {
                        let mut fresh = MonitorSnapshot::for_session(batch.session.clone());
                        fresh.opened = kept
                            .as_ref()
                            .map_or(0, |m| m.monitor.opened)
                            .saturating_add(1);
                        let mut next = RunMonitor {
                            generation,
                            run: run.as_str().into(),
                            monitor: Arc::new(fresh),
                        };
                        // A batch that is no first one of a run this station never saw start
                        // still opens its monitor: the gap before it is its lost batches.
                        if !Arc::make_mut(&mut next.monitor).push(batch.clone()) {
                            self.run_monitor = kept;
                            return false;
                        }
                        self.run_monitor = Some(Arc::new(next));
                        self.monitor_shown = MonitorShown::Run;
                        return true;
                    }
                };
                let pushed =
                    Arc::make_mut(&mut Arc::make_mut(&mut monitor).monitor).push(batch.clone());
                self.run_monitor = Some(monitor);
                pushed
            }
        }
    }
    /// The engine session `generation` said its run `run` finished (MON-FIX): the run monitor of
    /// that run, when the station holds it, takes no more batches. `true` when it changed.
    fn run_finished(&mut self, generation: u64, run: &str) -> bool {
        let Some(held) = self
            .run_monitor
            .as_mut()
            .filter(|m| m.generation == generation && *m.run == *run && !m.monitor.finished)
        else {
            return false;
        };
        Arc::make_mut(&mut Arc::make_mut(held).monitor).finished = true;
        true
    }
}

impl BenchSnapshot {
    pub(super) fn observe_monitor(&mut self, event: &ClientEvent) -> bool {
        match event {
            ClientEvent::Monitor(value) if matches!(value.session, MonitorSession::Bench(n) if self.connection == Some(n)) => {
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
        let fail = |english: &'static str, korean: &'static str| {
            StationError::ManualUnavailable(hbs_schema::language::LocalizedText {
                english: english.into(),
                korean: korean.into(),
            })
        };
        let report = self.current_observation().ok_or_else(|| {
            fail(
                "no observation of the current bench connection",
                "현재 벤치 연결의 관찰 없음",
            )
        })?;
        if report.session != req.session || report.revision != Some(req.revision) {
            return Err(StationError::BenchDataStale);
        }
        if let ManualTarget::Endpoint { limits, .. } = &req.target
            && limits.is_empty()
        {
            return Err(fail("no manual session limit", "수동 세션 한계 없음"));
        }
        if report.state == Known::Known(BenchPhase::Running) {
            return Err(fail("running", "실행 중"));
        }
        match &req.kind {
            Known::Unrecognized(word) => {
                return Err(StationError::ManualUnavailable(
                    hbs_schema::language::LocalizedText::render(|lang| {
                        format!(
                            "{} {word}",
                            lang.label("value unknown to this version", "이 버전이 모르는 값")
                        )
                    }),
                ));
            }
            Known::Known(ManualKind::Invoke)
                if !matches!(
                    report.state,
                    Known::Known(BenchPhase::Armed | BenchPhase::Paused)
                ) =>
            {
                return Err(fail(
                    "armed or paused state must be confirmed",
                    "무장 또는 일시 정지 확인 필요",
                ));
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
            _ => Err(fail(
                "run position or bench state changed",
                "실행 위치 또는 벤치 상태가 바뀜",
            )),
        }
    }
}

#[cfg(test)]
#[path = "../tests/monitor/runs.rs"]
mod run_tests;

#[cfg(test)]
mod language_tests {
    use super::*;
    use hbs_engine_client::BenchObservation;
    use hbs_schema::language::Language;

    fn request() -> ManualRequest {
        ManualRequest {
            session: 1,
            revision: 1,
            at: ManualAt::Idle {
                output_parent: "runs".into(),
            },
            target: ManualTarget::Role("fan".into()),
            kind: Known::Known(ManualKind::Read),
            member: "speed".into(),
            args: vec![],
            values: None,
        }
    }

    /// Catches a manual refusal, a station error or a bench fault worded in one language
    /// (S7-LANG3): each is read in English and in Korean, and the fixed words are the declared
    /// pairs (`Unavailable (reason)`, `Running`, `Value unknown to this version`).
    #[test]
    fn the_station_refusals_and_faults_are_worded_in_both_languages() {
        let mut bench = BenchSnapshot::default();
        let none = bench.manual_available(&request()).unwrap_err();
        assert_eq!(
            [Language::English, Language::Korean].map(|l| none.message_in(l)),
            [
                "Unavailable (no observation of the current bench connection)",
                "쓸 수 없음(현재 벤치 연결의 관찰 없음)",
            ]
        );
        bench.connection = Some(1);
        bench.observation = Some(Arc::new(BenchObservation {
            session: 1,
            revision: Some(1),
            idle_time: None,
            closed: false,
            state: Known::Known(BenchPhase::Running),
            fingerprint: None,
            devices: vec![],
            channels: vec![],
            permit: None,
            evidence: vec![],
            detail: None,
        }));
        let running = bench.manual_available(&request()).unwrap_err();
        assert_eq!(
            [Language::English, Language::Korean].map(|l| running.reason_in(l)),
            ["running", "실행 중"]
        );
        let mut future = request();
        future.kind = Known::Unrecognized("future-kind".into());
        bench.observation = Some(Arc::new(BenchObservation {
            state: Known::Known(BenchPhase::Armed),
            ..(**bench.observation.as_ref().unwrap()).clone()
        }));
        let unknown = bench.manual_available(&future).unwrap_err();
        assert_eq!(
            [Language::English, Language::Korean].map(|l| unknown.reason_in(l)),
            [
                "value unknown to this version future-kind",
                "이 버전이 모르는 값 future-kind",
            ]
        );
        assert_eq!(
            [Language::English, Language::Korean].map(|l| StationError::NoSession.message_in(l)),
            [
                "Unavailable (no open engine session)",
                "쓸 수 없음(열린 엔진 세션 없음)",
            ]
        );
        let fault = crate::BenchFault::ReplySession {
            expected: None,
            reported: 4,
        };
        assert_eq!(
            [Language::English, Language::Korean].map(|l| fault.description_in(l)),
            [
                "Reply connection generation mismatch · None · 4",
                "응답의 연결 세대 불일치 · 없음 · 4",
            ]
        );
    }
}
