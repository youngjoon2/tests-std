//! FX-SAFE (FR judgment 96, FR-GAP-12; `hbs_station.md` "연결 없이 안전 상태로"): the
//! channels this PC's energization ledger holds, made safe through the engine without a bench
//! connection (`bench.recover`, `hbs safe --bench`'s path). The app reads the ledger and gives
//! the station what it read; only the engine's answer says what was done.
use super::*;
pub use hbs_engine_client::{
    BenchRecovery, ErrorReason, RecoveredBus, RecoveredChannel, RecoveryFault, RecoveryReport,
};
use hbs_schema::language::LocalizedText;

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
impl LedgerChannel {
    /// Whether the engine's answer element names this channel (all five recorded names).
    pub fn is(&self, answered: &RecoveredChannel) -> bool {
        self.bench == answered.bench
            && self.device == answered.device
            && self.endpoint == answered.endpoint
            && self.channel == answered.channel
            && self.role == answered.role
    }
}

/// This PC's energization ledger as the app last read it: of the reads given, the one that
/// began last (BB-X-4; the assembly's at start, for a project and after an answer; the bench
/// panel's on its own and on its button). The panel's `통전 가능성 남음` rows, whether "안전
/// 상태로" goes without a connection, and the channels it asks for all come from this one value
/// (FX-SAFE fix F2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LedgerReading {
    /// The channels with an energize intent, in the ledger's order.
    Read(Arc<[LedgerChannel]>),
    /// The ledger could not be read: the store's words.
    Failed(Arc<LocalizedText>),
}

/// One read of this PC's energization ledger, numbered when it began (BB-X-4,
/// [`Station::begin_ledger_read`]). The station takes what a read found only when no read that
/// began after it was given first, so a read that ends late never replaces a later one's
/// reading, whichever reader (the assembly, the bench panel) made either.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LedgerTicket(u64);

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
impl LedgerRecovery {
    /// The channels asked for that the engine's answer does not name: it reached none of
    /// them, and they have no end state. Empty unless the engine answered.
    pub fn unanswered(&self) -> impl Iterator<Item = &LedgerChannel> {
        let report = match &self.answer {
            RecoveryAnswer::Answered(report) => Some(report),
            _ => None,
        };
        self.asked.iter().filter(move |asked| {
            report.is_some_and(|report| !report.channels.iter().any(|c| asked.is(c)))
        })
    }
    /// Whether the recovery made safe what it asked for: the engine answered with all of its
    /// intents confirmed and named every channel asked for (FX-SAFE fix F1: an answer that
    /// matched nothing is no bench made safe).
    pub fn confirmed(&self) -> bool {
        matches!(&self.answer, RecoveryAnswer::Answered(report) if report.all_confirmed)
            && self.unanswered().next().is_none()
    }
}

/// Why a press of "안전 상태로" cannot go without a connection now.
enum Blocked<'a> {
    Connected,
    Awaiting,
    NotRead,
    Failed(&'a LocalizedText),
    NoChannel,
    NoChannelOf(&'a str),
}
impl Blocked<'_> {
    fn text(&self) -> LocalizedText {
        match self {
            Self::Connected => {
                hbs_schema::human_text!("a bench is connected", "벤치가 연결되어 있음")
            }
            Self::Awaiting => {
                hbs_schema::human_text!("awaiting engine response", "엔진 응답 대기")
            }
            Self::NotRead => hbs_schema::human_text!(
                "the energization ledger has not been read",
                "통전 기록부를 읽지 않음"
            ),
            Self::Failed(why) => hbs_schema::human_text!(
                |lang| "the energization ledger could not be read: {}",
                "통전 기록부를 읽지 못함: {}",
                why.text(lang)
            ),
            Self::NoChannel => hbs_schema::human_text!(
                "no channel in the energization ledger at last read",
                "마지막 조회의 통전 기록부에 채널 없음"
            ),
            Self::NoChannelOf(bench) => hbs_schema::human_text!(
                "no channel of bench {bench} in the energization ledger at last read",
                "마지막 조회의 통전 기록부에 벤치 {bench}의 채널 없음"
            ),
        }
    }
}

impl BenchSnapshot {
    /// Whether a press of "안전 상태로" makes the ledger's channels safe without a connection
    /// ([`Self::recovery_unavailable`] has no reason).
    pub fn recovery_available(&self) -> bool {
        self.recovery_blocked(None).is_none()
    }
    /// Why "안전 상태로" cannot make the ledger's channels (those of `bench`, or all) safe
    /// without a connection now, in both languages; `None` when it can. A bench connected in a
    /// live engine session takes `bench.safe` instead; a recovery that waits for its answer is
    /// not sent beside it; the channels are those of the last read ([`Self::ledger`]).
    pub fn recovery_unavailable(&self, bench: Option<&str>) -> Option<LocalizedText> {
        self.recovery_blocked(bench).map(|blocked| blocked.text())
    }
    fn recovery_blocked<'a>(&'a self, bench: Option<&'a str>) -> Option<Blocked<'a>> {
        if self.connection.is_some() && !self.control_lost {
            return Some(Blocked::Connected);
        }
        if self.pending == Some(BenchOperation::Recover) {
            return Some(Blocked::Awaiting);
        }
        let channels = match &self.ledger {
            None => return Some(Blocked::NotRead),
            Some(LedgerReading::Failed(why)) => return Some(Blocked::Failed(why)),
            Some(LedgerReading::Read(channels)) => channels,
        };
        if channels
            .iter()
            .any(|c| bench.is_none_or(|bench| c.bench == bench))
        {
            return None;
        }
        Some(bench.map_or(Blocked::NoChannel, Blocked::NoChannelOf))
    }
    /// The channels of the last ledger read; none before a read or after a failed one.
    pub fn ledger_channels(&self) -> &[LedgerChannel] {
        match &self.ledger {
            Some(LedgerReading::Read(channels)) => channels,
            _ => &[],
        }
    }
    /// Whether the status bar's and the settings window's [안전 상태로] is drawn without a
    /// connection (FX-SAFE2, FX-SAFE3): the last ledger read holds channels a press makes safe,
    /// or the ledger could not be read, so whether an earlier session left power on is not
    /// known (honesty rule 2: the button stays, off with [`Self::make_safe_unavailable`]'s
    /// reason). Not before a first read, and not for a read without channels.
    pub fn safety_offered(&self) -> bool {
        match &self.ledger {
            Some(LedgerReading::Read(channels)) => !channels.is_empty(),
            Some(LedgerReading::Failed(_)) => true,
            None => false,
        }
    }
    /// Why a press of "안전 상태로" (the status bar's, the settings window's, Ctrl+Shift+F12)
    /// would send nothing now, in both languages; `None` when it goes. It is
    /// [`Self::safety_request_unavailable_in`]'s reason, except that without a live connection
    /// a ledger that could not be read is the reason ([`Self::recovery_unavailable`]'s
    /// `통전 기록부를 읽지 못함: <글>`, FX-SAFE3): no press can go past it.
    pub fn make_safe_unavailable(&self) -> Option<LocalizedText> {
        self.safety_request_unavailable_in(|english, _| english)?;
        if let Some(failed @ Blocked::Failed(_)) = self.recovery_blocked(None) {
            return Some(failed.text());
        }
        let [english, korean] = hbs_schema::language::Language::ALL
            .map(|lang| self.safety_request_unavailable_in(lang.labels()));
        Some(LocalizedText {
            english: english?.to_owned(),
            korean: korean?.to_owned(),
        })
    }
    /// Whether a press of "안전 상태로" goes to the connected bench (`bench.safe`).
    pub fn session_safety_available(&self) -> bool {
        self.session_safety_unavailable_in(|english, _| english)
            .is_none()
    }
}

impl Station {
    /// Begins a read of this PC's energization ledger (BB-X-4): its number, which the reader
    /// takes before it reads and gives back with what it found ([`Self::note_ledger_read`]).
    /// When the numbers are used up no read begins: the station's ledger is then a failed read
    /// with that reason (`ledger read numbers exhausted` / `통전 기록부 읽기 번호를 모두 사용함`),
    /// and the reader reads nothing.
    pub fn begin_ledger_read(&mut self, cx: &mut Context<Self>) -> Option<LedgerTicket> {
        match self.ledger_begun.checked_add(1) {
            Some(number) => {
                self.ledger_begun = number;
                Some(LedgerTicket(number))
            }
            None => {
                let exhausted = hbs_schema::human_text!(
                    "ledger read numbers exhausted",
                    "통전 기록부 읽기 번호를 모두 사용함"
                );
                self.note_ledger(LedgerReading::Failed(Arc::new(exhausted)), cx);
                None
            }
        }
    }

    /// What the read `read` found of this PC's energization ledger (a failure too). The station
    /// takes it only when no read that began after `read` was given first: then it is the
    /// station's last read and `true` comes back. Otherwise nothing changes and `false` comes
    /// back: the later read stays, whichever order the reads end in (BB-X-4). It is no state of
    /// a channel and nothing here counts one off.
    pub fn note_ledger_read(
        &mut self,
        read: LedgerTicket,
        reading: LedgerReading,
        cx: &mut Context<Self>,
    ) -> bool {
        if read.0 <= self.ledger_held {
            return false;
        }
        self.ledger_held = read.0;
        self.hold_ledger(reading, cx);
        true
    }

    /// What the app read of this PC's energization ledger in a read that began and ended at
    /// once (a store location that is itself an error has nothing to wait for): it began after
    /// every read begun so far, so none of them is taken after it.
    pub fn note_ledger(&mut self, reading: LedgerReading, cx: &mut Context<Self>) {
        self.ledger_held = self.ledger_begun;
        self.hold_ledger(reading, cx);
    }

    /// `reading` is the station's last read now; the same reading again sends no event.
    fn hold_ledger(&mut self, reading: LedgerReading, cx: &mut Context<Self>) {
        if self.snapshot.bench.ledger.as_ref() == Some(&reading) {
            return;
        }
        Arc::make_mut(&mut self.snapshot).bench.ledger = Some(reading);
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
