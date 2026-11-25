//! FX-SAFE (FR judgment 96, FR-GAP-12; `hbs_station.md` "연결 없이 안전 상태로"): the
//! channels this PC's energization ledger holds, made safe through the engine without a bench
//! connection (`bench.recover`, `hbs safe --bench`'s path). The app reads the ledger and tells
//! the station how many channels it held; only the engine's answer says what was done.
use super::*;
pub use hbs_engine_client::{
    BenchRecovery, ErrorReason, RecoveredBus, RecoveredChannel, RecoveryFault, RecoveryReport,
};

/// One channel of the energization ledger, by the names it recorded (contract 51's channel
/// key): what the app asked the engine to make safe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LedgerChannel {
    pub bench: String,
    pub device: String,
    pub endpoint: String,
    pub channel: String,
    pub role: String,
}

/// A recovery to ask for: the saved bench file the engine reads, and the ledger channels the
/// app asks it for (the engine takes every entry at that file's addresses).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoveryRequest {
    pub bench: Arc<str>,
    pub asked: Arc<[LedgerChannel]>,
}

/// What came of a recovery.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecoveryAnswer {
    /// Sent; the engine has not answered.
    Pending,
    /// The engine's answer: per channel what it reached and whether it cleared the entry.
    Answered(Arc<RecoveryReport>),
    /// The engine refused the request with its error reply, before it acted on a channel.
    Refused(ClientError),
    /// Not sent: this engine session cannot carry it (no bench control).
    NotSent(ClientError),
    /// The answer was lost: what the engine did to each channel is unknown. Not sent again.
    Lost(ClientError),
}

/// The last recovery of this app run. A new engine session keeps it: it is about this PC's
/// ledger, not about a connection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LedgerRecovery {
    /// Increases with every recovery this station asked for.
    pub number: u64,
    pub bench: Arc<str>,
    pub asked: Arc<[LedgerChannel]>,
    pub answer: RecoveryAnswer,
}

impl BenchSnapshot {
    /// Whether a press of "안전 상태로" makes the ledger's channels safe without a connection:
    /// there is no bench connection to ask (none, or its engine session is gone), the ledger
    /// held channels at the app's last read, and no recovery waits for its answer.
    pub fn recovery_available(&self) -> bool {
        (self.connection.is_none() || self.control_lost)
            && self.pending != Some(BenchOperation::Recover)
            && self.left_energized.is_some_and(|n| n > 0)
    }
    /// Whether a press of "안전 상태로" goes to the connected bench (`bench.safe`).
    pub fn session_safety_available(&self) -> bool {
        self.session_safety_unavailable_in(|english, _| english)
            .is_none()
    }
}

impl Station {
    /// How many channels this PC's energization ledger held when the app last read it; `None`
    /// when it could not be read. It decides whether "안전 상태로" can go without a
    /// connection; it is no state of a channel.
    pub fn note_left_energized(&mut self, left: Option<usize>, cx: &mut Context<Self>) {
        if self.snapshot.bench.left_energized == left {
            return;
        }
        Arc::make_mut(&mut self.snapshot).bench.left_energized = left;
        cx.emit(StationEvent::Changed(self.snapshot()));
    }

    /// Sends `bench.recover` for `request` once (`BenchRequest::Recover`; the common checks of
    /// `request_bench` passed). Not sent again when its answer is lost.
    pub(super) fn request_recovery(
        &mut self,
        request: RecoveryRequest,
        cx: &mut Context<Self>,
    ) -> Result<(), StationError> {
        let port = self.bench_port.as_ref().ok_or(StationError::NoSession)?;
        let serial = self
            .bench_serial
            .checked_add(1)
            .ok_or(StationError::GenerationExhausted)?;
        let number = self
            .recovery_number
            .checked_add(1)
            .ok_or(StationError::GenerationExhausted)?;
        let reply = port.borrow_mut().recover(&BenchRecovery {
            bench: request.bench.to_string(),
        });
        self.bench_serial = serial;
        self.recovery_number = number;
        let data = &mut Arc::make_mut(&mut self.snapshot).bench;
        data.recovery = Some(Arc::new(LedgerRecovery {
            number,
            bench: request.bench,
            asked: request.asked,
            answer: RecoveryAnswer::Pending,
        }));
        data.pending = Some(BenchOperation::Recover);
        cx.emit(StationEvent::Changed(self.snapshot()));
        cx.spawn(async move |this, cx| {
            let result = reply.await;
            let _ = this.update(cx, |station, cx| {
                station.recovery_answered(number, serial, result, cx)
            });
        })
        .detach();
        Ok(())
    }

    /// The reply of recovery `number`. An engine end may have called it lost first; the reply
    /// then says better what came of it (the engine's answer, or the end's own cause).
    fn recovery_answered(
        &mut self,
        number: u64,
        serial: u64,
        result: Result<RecoveryReport, ClientError>,
        cx: &mut Context<Self>,
    ) {
        let data = &mut Arc::make_mut(&mut self.snapshot).bench;
        let Some(recovery) = data.recovery.as_mut().filter(|r| r.number == number) else {
            return;
        };
        if !matches!(
            recovery.answer,
            RecoveryAnswer::Pending | RecoveryAnswer::Lost(_)
        ) {
            return;
        }
        Arc::make_mut(recovery).answer = match result {
            Ok(report) => RecoveryAnswer::Answered(Arc::new(report)),
            Err(error @ ClientError::Remote(_)) => RecoveryAnswer::Refused(error),
            Err(error @ ClientError::NotReady) => RecoveryAnswer::NotSent(error),
            Err(error) => RecoveryAnswer::Lost(error),
        };
        if data.pending == Some(BenchOperation::Recover) && self.bench_serial == serial {
            data.pending = None;
        }
        cx.emit(StationEvent::Changed(self.snapshot()));
    }
}

impl BenchSnapshot {
    /// The engine session ended with a recovery waiting: its answer is lost.
    pub(super) fn recovery_lost(&mut self, end: &SessionState) {
        let Some(recovery) = self
            .recovery
            .as_mut()
            .filter(|r| r.answer == RecoveryAnswer::Pending)
        else {
            return;
        };
        let end = match end {
            SessionState::ControlEnded(end) => end.clone(),
            _ => hbs_engine_client::EngineEnd::Unknown,
        };
        Arc::make_mut(recovery).answer = RecoveryAnswer::Lost(ClientError::Ended(end));
    }
}
