//! One IO owner per opened channel. Cancellation never takes the IO lock; tunnel input
//! has its own memory peer. No transport operation is retried after partial progress.
use crate::{
    action::{Action, Reply},
    config,
    load::Loaded,
};
use hbs_adapter::{AdapterError, DeviceError, DriverOutput, OutputSender};
use hbs_schema::language::{Language, LocalizedText, RawSource};
use hbs_schema::{Name, Value, human_text};
use hbs_transport::{Channel, TransportError, TransportErrorKind, memory::MemoryChannel};
use hbs_wire::device::{self, ErrorKind, Outcome};
use std::{
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver, RecvTimeoutError, SyncSender, TrySendError},
    },
    thread,
    time::{Duration, Instant},
};

pub const DEVICE_QUEUE_MAX: usize = 8;
pub const SLICE: Duration = Duration::from_millis(10);

/// A failure inside the driver: the closed kind, its words in both languages and the bytes
/// received. It becomes the adapter's `DeviceError` only at the trait boundary ([`wire_text`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fault {
    pub kind: ErrorKind,
    pub detail: Option<LocalizedText>,
    pub received: Option<Vec<u8>>,
}

/// The one place where the driver's words leave the process (UXR-L1). `hbs_adapter::DeviceError`,
/// the wire's error detail, a health or safe reason, a log line and stderr carry one free text,
/// so only the English half crosses, byte for byte as before the pairs. The Korean half stays
/// here until the wire carries both; then this is the line that changes.
pub fn wire_text(text: LocalizedText) -> String {
    text.english
}

impl From<Fault> for DeviceError {
    fn from(fault: Fault) -> Self {
        DeviceError {
            kind: fault.kind,
            detail: fault.detail.map(wire_text),
            received: fault.received,
        }
    }
}

/// A `DeviceError` the adapter runtime gave the driver (a refused output handoff). Its detail is
/// the adapter's prose, one text of the named limit (`ux.md` 13.1): the English half keeps it as
/// it is, the Korean half shows it behind the engine raw marker.
impl From<DeviceError> for Fault {
    fn from(error: DeviceError) -> Self {
        Fault {
            kind: error.kind,
            detail: error.detail.map(|detail| LocalizedText {
                korean: korean_raw(RawSource::Engine, &detail),
                english: detail,
            }),
            received: error.received,
        }
    }
}

impl Fault {
    /// The failure as the adapter takes it.
    pub fn wire(&self) -> DeviceError {
        self.clone().into()
    }

    /// The whole failure in words, where the English half has always been the `Debug` form of
    /// the adapter's `DeviceError` (records keep those bytes): the kind's spelling, the detail
    /// and the received bytes.
    pub fn summary(&self) -> LocalizedText {
        let detail = self
            .detail
            .as_ref()
            .map_or("세부 없음", |detail| detail.korean.as_str());
        let mut korean = format!("`{}` 오류: {detail}", self.kind.as_str());
        if let Some(received) = &self.received {
            korean.push_str(&format!(" · 받은 바이트 {}", crate::format::hex(received)));
        }
        LocalizedText {
            english: format!("{:?}", self.wire()),
            korean,
        }
    }

    /// The detail's words, or the words of no detail (`no detail` / `세부 없음`).
    pub fn words(&self) -> LocalizedText {
        self.detail
            .clone()
            .unwrap_or_else(|| human_text!("no detail", "세부 없음"))
    }
}

/// The adapter runtime's own failure (its clock, its startup reply): the English half is the
/// `Debug` form the driver has always written, the Korean half names the failure and shows the
/// adapter's prose behind the engine raw marker and the system's behind the OS raw marker.
pub fn adapter_words(error: &AdapterError) -> LocalizedText {
    let korean = match error {
        AdapterError::Clock { code, detail } => match code {
            Some(code) => format!(
                "어댑터 시계 실패: 코드 {code} · {}",
                korean_raw(RawSource::Os, detail)
            ),
            None => format!(
                "어댑터 시계 실패 · {}",
                korean_raw(RawSource::Engine, detail)
            ),
        },
        AdapterError::InvalidLimits => "어댑터 한도가 맞지 않음".to_owned(),
        AdapterError::Protocol { detail } => {
            format!(
                "어댑터 프로토콜 실패 · {}",
                korean_raw(RawSource::Engine, detail)
            )
        }
        AdapterError::Io { detail } => format!(
            "어댑터 입출력 실패 · {}",
            korean_raw(RawSource::Engine, detail)
        ),
        AdapterError::Device(device) => format!(
            "어댑터의 장비 오류 `{}` · {}",
            device.kind.as_str(),
            korean_raw(
                RawSource::Engine,
                device.detail.as_deref().unwrap_or_default()
            )
        ),
    };
    LocalizedText {
        english: format!("{error:?}"),
        korean,
    }
}

/// `text` after the raw marker of `source` in Korean (`ux.md` 13.1): the marker read from its
/// declaration, for a Korean half whose English half keeps the bytes records hold.
pub(crate) fn korean_raw(source: RawSource, text: &str) -> String {
    source.marked_in(Language::Korean, text)
}

/// A value the wire codec refused: the English half keeps the `Debug` form records hold.
pub fn wire_words(english: &str, korean: &str, fault: &hbs_wire::WireError) -> LocalizedText {
    LocalizedText {
        english: format!("{english}: {fault:?}"),
        korean: format!(
            "{korean}: {}",
            fault.message_in(hbs_schema::language::Language::Korean)
        ),
    }
}

pub fn error(kind: ErrorKind, detail: LocalizedText) -> Fault {
    Fault {
        kind,
        detail: Some(detail),
        received: None,
    }
}
pub fn rejected(detail: LocalizedText) -> Fault {
    error(ErrorKind::Rejected, detail)
}
pub fn transport(error_value: TransportError, sent: bool, mut received: Vec<u8>) -> Fault {
    let report_received = if let TransportErrorKind::InvalidReport { bytes, .. }
    | TransportErrorKind::InterruptedReport { bytes, .. } =
        &error_value.kind
    {
        received.extend_from_slice(bytes);
        true
    } else {
        false
    };
    // The English half is the transport error's `Debug` form, as records keep it.
    let english = format!(
        "{}: {:?}; transferred={}, header_sent={}",
        error_value.operation, error_value.kind, error_value.transferred, error_value.header_sent
    );
    let korean = format!("통신 실패 · {}", error_value.description_in(true));
    Fault {
        kind: if sent || error_value.transferred != 0 || error_value.header_sent {
            ErrorKind::OutcomeUnknown
        } else {
            ErrorKind::NotSent
        },
        detail: Some(LocalizedText { english, korean }),
        received: (report_received || !received.is_empty()).then_some(received),
    }
}

pub struct Answer {
    pub outcome: Outcome,
    pub values: Vec<(Name, Value)>,
    pub raw: Vec<u8>,
    /// The request bytes the IO owner wrote for this job (a Modbus TCP request with the
    /// transaction identifier it assigned); empty for a job that wrote no single request.
    pub sent: Vec<u8>,
}
pub struct Stream {
    pub id: String,
    pub reply: Reply,
    pub stop: Option<Vec<u8>>,
}
/// The caller may withdraw a job until the IO owner starts its main transfer.
#[derive(Default)]
pub struct SafeWrite(Mutex<WriteState>);
#[derive(Default)]
enum WriteState {
    #[default]
    Pending,
    NotWritten,
    Written,
}
impl SafeWrite {
    fn transfer(&self, operation: impl FnOnce() -> Result<(), Fault>) -> Result<(), Fault> {
        let mut state = self.0.lock().map_err(|_| {
            error(
                ErrorKind::Io,
                human_text!("safe transfer lock poisoned", "안전 전송의 잠금이 훼손됨"),
            )
        })?;
        if !matches!(*state, WriteState::Pending) {
            return Err(error(
                ErrorKind::NotSent,
                human_text!(
                    "safe transfer is already settled",
                    "안전 전송이 이미 정해짐"
                ),
            ));
        }
        let result = operation();
        *state = if result.is_ok() {
            WriteState::Written
        } else {
            WriteState::NotWritten
        };
        result
    }

    /// At timeout a queued main write is withdrawn. An admitted one holds the lock
    /// only for the deadline-bound transfer, never for OPC, a reply or the job queue.
    pub fn settle(&self) -> bool {
        let mut state = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if matches!(*state, WriteState::Pending) {
            *state = WriteState::NotWritten;
        }
        matches!(*state, WriteState::Written)
    }
}

pub enum Work {
    Exchange(Action),
    Safe(Action, Arc<SafeWrite>),
    Kick(Action),
    Start(Option<Action>, Stream),
    Close,
}
pub struct Job {
    pub call: Option<String>,
    pub work: Work,
    pub deadline: Instant,
    pub safety: bool,
    pub reply: SyncSender<Result<Answer, Fault>>,
}
pub struct Cancellation {
    pub call: Option<String>,
    pub cancelled: bool,
}
pub enum TunnelPeer {
    Bytes(MemoryChannel),
    Reports(hbs_transport::hid::ReportPeer),
}
impl TunnelPeer {
    pub fn input(&mut self, data: &[u8], deadline: Instant) -> Result<(), TransportError> {
        match self {
            Self::Bytes(peer) => peer.write_all(data, deadline),
            Self::Reports(peer) => peer.input(data, deadline),
        }
    }
    fn output(&mut self, length: usize, deadline: Instant) -> Result<Vec<u8>, TransportError> {
        match self {
            Self::Bytes(peer) => {
                let mut data = vec![0; length];
                peer.read_exact(&mut data, deadline)?;
                Ok(data)
            }
            Self::Reports(peer) => peer.output(deadline),
        }
    }
}
pub struct Handle {
    pub sender: SyncSender<Job>,
    pub cancellation: Arc<Mutex<Cancellation>>,
    pub tunnel: Option<(device::TunnelAddress, Arc<Mutex<TunnelPeer>>)>,
}
impl Handle {
    pub fn run(&self, work: Work, deadline: Instant, safety: bool) -> Result<Answer, Fault> {
        self.submit(work, deadline, safety, None)
    }
    pub fn run_call(&self, call: &str, action: Action, deadline: Instant) -> Result<Answer, Fault> {
        self.begin(call)?;
        self.submit(Work::Exchange(action), deadline, false, Some(call.into()))
    }
    fn submit(
        &self,
        work: Work,
        deadline: Instant,
        safety: bool,
        call: Option<String>,
    ) -> Result<Answer, Fault> {
        let (reply, result) = mpsc::sync_channel(1);
        self.sender
            .try_send(Job {
                call,
                work,
                deadline,
                safety,
                reply,
            })
            .map_err(|e| {
                let korean = match &e {
                    TrySendError::Full(_) => "장비 작업 큐가 가득 참",
                    TrySendError::Disconnected(_) => "장비 작업 큐가 닫힘",
                };
                error(
                    ErrorKind::Io,
                    LocalizedText {
                        english: format!("device queue: {e}"),
                        korean: korean.to_owned(),
                    },
                )
            })?;
        result
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .map_err(|e| {
                let korean = match e {
                    RecvTimeoutError::Timeout => "기한 안에 장비 작업의 완료를 받지 못함",
                    RecvTimeoutError::Disconnected => "장비 작업이 완료를 알리지 않고 끝남",
                };
                error(
                    ErrorKind::OutcomeUnknown,
                    LocalizedText {
                        english: format!("device worker completion: {e}"),
                        korean: korean.to_owned(),
                    },
                )
            })?
    }
    fn cancellation_poisoned() -> Fault {
        error(
            ErrorKind::Io,
            human_text!("cancellation lock poisoned", "취소 상태의 잠금이 훼손됨"),
        )
    }
    fn begin(&self, call: &str) -> Result<(), Fault> {
        let mut state = self
            .cancellation
            .lock()
            .map_err(|_| Self::cancellation_poisoned())?;
        state.call = Some(call.into());
        state.cancelled = false;
        Ok(())
    }
    pub fn cancel(&self, call: &str) -> Result<(), Fault> {
        let mut state = self
            .cancellation
            .lock()
            .map_err(|_| Self::cancellation_poisoned())?;
        if state.call.as_deref() == Some(call) {
            state.cancelled = true;
        }
        Ok(())
    }
}

fn write_then_report(
    progress: Option<&SafeWrite>,
    write: impl FnOnce() -> Result<(), Fault>,
    report: impl FnOnce() -> Result<(), Fault>,
) -> Result<(), Fault> {
    match progress {
        Some(progress) => progress.transfer(write),
        None => write(),
    }?;
    report()
}

pub struct Port {
    pub channel: Box<dyn Channel>,
    pub tunnel: Option<(device::TunnelAddress, Arc<Mutex<TunnelPeer>>)>,
    pub output: OutputSender,
}
impl Port {
    pub fn write(&mut self, bytes: &[u8], deadline: Instant) -> Result<(), Fault> {
        self.write_marked(bytes, deadline, None)
    }
    pub fn write_marked(
        &mut self,
        bytes: &[u8],
        deadline: Instant,
        progress: Option<&SafeWrite>,
    ) -> Result<(), Fault> {
        let write = || {
            self.channel
                .write_all(bytes, deadline)
                .map_err(|e| transport(e, false, Vec::new()))
        };
        write_then_report(progress, write, || {
            if let Some((address, peer)) = &self.tunnel {
                // Drain exactly the successful write from the memory peer before publishing it.
                let actual = peer
                    .lock()
                    .map_err(|_| tunnel_poisoned())?
                    .output(bytes.len(), deadline)
                    .map_err(|e| transport(e, true, Vec::new()))?;
                self.output
                    .try_send(DriverOutput::Tunnel(device::TunnelWrite {
                        tunnel: address.clone(),
                        bytes: actual,
                    }))?;
            }
            Ok(())
        })
    }
}

pub fn tunnel_poisoned() -> Fault {
    error(
        ErrorKind::Io,
        human_text!("tunnel lock poisoned", "터널의 잠금이 훼손됨"),
    )
}

pub fn start(
    config: config::Address,
    loaded: Arc<Loaded>,
    unit: Option<u8>,
    target: Vec<(Name, Value)>,
    output: OutputSender,
    deadline: Instant,
) -> Result<(Arc<Handle>, Option<device::ControlLines>), Fault> {
    let (mut channel, tunnel): (Box<dyn Channel>, _) = match config {
        config::Address::Physical(address, settings) => (
            hbs_transport::open(address, settings, deadline)
                .map_err(|e| transport(e, false, Vec::new()))?,
            None,
        ),
        config::Address::Tunnel(address, layout) => {
            let (channel, peer): (Box<dyn Channel>, _) = match layout {
                Some((input, output)) => {
                    let (channel, peer) = hbs_transport::hid::pair(input, output);
                    (channel, TunnelPeer::Reports(peer))
                }
                None => {
                    let (channel, peer) = hbs_transport::memory::pair();
                    (Box::new(channel), TunnelPeer::Bytes(peer))
                }
            };
            (channel, Some((address, Arc::new(Mutex::new(peer)))))
        }
    };
    let lines = if tunnel.is_none() && loaded.descriptor.transport.is_some() {
        // TCP reports Unsupported and never invents serial observations.
        match channel.control_lines(deadline) {
            Ok(lines) => Some(device::ControlLines {
                cts: lines.cts,
                dsr: lines.dsr,
                ring: lines.ring,
                carrier: lines.carrier,
            }),
            Err(TransportError {
                kind: TransportErrorKind::Unsupported,
                ..
            }) => None,
            Err(e) => return Err(transport(e, false, Vec::new())),
        }
    } else {
        None
    };
    let (sender, receiver) = mpsc::sync_channel(DEVICE_QUEUE_MAX);
    let cancellation = Arc::new(Mutex::new(Cancellation {
        call: None,
        cancelled: false,
    }));
    let handle = Arc::new(Handle {
        sender,
        cancellation: Arc::clone(&cancellation),
        tunnel: tunnel.clone(),
    });
    let port = Port {
        channel,
        tunnel,
        output,
    };
    thread::Builder::new()
        .name("hbs-driver-device".into())
        .spawn(move || {
            crate::worker::Worker::new(port, loaded, unit, target, cancellation, receiver).serve();
        })
        .map_err(|e| {
            error(
                ErrorKind::Io,
                LocalizedText {
                    english: format!("device worker: {e}"),
                    korean: format!(
                        "장비 작업 스레드를 띄우지 못함 · {}",
                        korean_raw(RawSource::Os, &e.to_string())
                    ),
                },
            )
        })?;
    Ok((handle, lines))
}

pub type Inbox = Receiver<Job>;

#[cfg(test)]
mod safe_write_tests {
    use super::*;
    use std::sync::TryLockError;

    #[test]
    fn a_worker_deadline_withdraws_a_queued_transfer_before_any_byte() {
        let progress = SafeWrite::default();
        assert!(!progress.settle());
        let refused = write_then_report(
            Some(&progress),
            || panic!("timed-out job wrote bytes"),
            || panic!("unwritten bytes were reported"),
        )
        .unwrap_err();
        assert_eq!(refused.kind, ErrorKind::NotSent);
        assert!(!progress.settle());
    }

    #[test]
    fn a_deadline_during_the_last_write_waits_for_the_actual_transfer_result() {
        for full in [true, false] {
            let progress = SafeWrite::default();
            thread::scope(|threads| {
                // Stop the IO owner after the OS has supplied the result of the
                // final write, before the owner has published it to the requester.
                let (entered, observed) = mpsc::sync_channel(0);
                let (resume, paused) = mpsc::sync_channel(0);
                let (reply, waiting) = mpsc::sync_channel(1);
                let progress_ref = &progress;
                let worker = threads.spawn(move || {
                    let result = write_then_report(
                        Some(progress_ref),
                        || {
                            entered.send(()).unwrap();
                            paused.recv().unwrap();
                            if full {
                                Ok(())
                            } else {
                                Err(error(
                                    ErrorKind::OutcomeUnknown,
                                    human_text!("partial write", "일부만 씀"),
                                ))
                            }
                        },
                        || Ok(()),
                    );
                    reply.send(result).unwrap();
                });
                observed.recv().unwrap();
                assert!(matches!(
                    waiting.recv_timeout(Duration::ZERO),
                    Err(mpsc::RecvTimeoutError::Timeout)
                ));
                assert!(matches!(
                    progress.0.try_lock(),
                    Err(TryLockError::WouldBlock)
                ));
                let outcome = threads.spawn(|| progress.settle());
                resume.send(()).unwrap();
                assert_eq!(outcome.join().unwrap(), full);
                assert_eq!(waiting.recv().unwrap().is_ok(), full);
                worker.join().unwrap();
            });
        }
    }

    #[test]
    fn a_tunnel_reporting_error_keeps_the_completed_channel_write() {
        use hbs_transport::memory;
        let progress = SafeWrite::default();
        let (mut channel, mut peer) = memory::pair();
        let deadline = Instant::now() + Duration::from_secs(2);
        let failed = write_then_report(
            Some(&progress),
            || {
                channel
                    .write_all(b"OFF", deadline)
                    .map_err(|e| transport(e, false, Vec::new()))
            },
            || {
                assert!(progress.settle());
                let mut actual = [0; 3];
                peer.read_exact(&mut actual, deadline).unwrap();
                assert_eq!(&actual, b"OFF");
                Err(error(
                    ErrorKind::Io,
                    human_text!("tunnel output disconnected", "터널 출력이 끊김"),
                ))
            },
        )
        .unwrap_err();
        assert_eq!(
            failed.wire().detail.as_deref(),
            Some("tunnel output disconnected")
        );
        assert!(progress.settle());
    }
}
