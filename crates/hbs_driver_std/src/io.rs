//! One IO owner per opened channel. Cancellation never takes the IO lock; tunnel input
//! has its own memory peer. No transport operation is retried after partial progress.
use crate::{
    action::{Action, Reply},
    config,
    load::Loaded,
};
use hbs_adapter::{DeviceError, DriverOutput, OutputSender};
use hbs_schema::{Name, Value};
use hbs_transport::{Channel, TransportError, TransportErrorKind, memory::MemoryChannel};
use hbs_wire::device::{self, ErrorKind, Outcome};
use std::{
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver, SyncSender},
    },
    thread,
    time::{Duration, Instant},
};

pub const DEVICE_QUEUE_MAX: usize = 8;
pub const SLICE: Duration = Duration::from_millis(10);
pub fn error(kind: ErrorKind, detail: impl Into<String>) -> DeviceError {
    DeviceError {
        kind,
        detail: Some(detail.into()),
        received: None,
    }
}
pub fn rejected(detail: impl Into<String>) -> DeviceError {
    error(ErrorKind::Rejected, detail)
}
pub fn transport(error_value: TransportError, sent: bool, mut received: Vec<u8>) -> DeviceError {
    let report_received = if let TransportErrorKind::InvalidReport { bytes, .. }
    | TransportErrorKind::InterruptedReport { bytes, .. } =
        &error_value.kind
    {
        received.extend_from_slice(bytes);
        true
    } else {
        false
    };
    DeviceError {
        kind: if sent || error_value.transferred != 0 || error_value.header_sent {
            ErrorKind::OutcomeUnknown
        } else {
            ErrorKind::NotSent
        },
        detail: Some(format!(
            "{}: {:?}; transferred={}, header_sent={}",
            error_value.operation,
            error_value.kind,
            error_value.transferred,
            error_value.header_sent
        )),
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
    fn transfer(
        &self,
        operation: impl FnOnce() -> Result<(), DeviceError>,
    ) -> Result<(), DeviceError> {
        let mut state = self
            .0
            .lock()
            .map_err(|_| error(ErrorKind::Io, "safe transfer lock poisoned"))?;
        if !matches!(*state, WriteState::Pending) {
            return Err(error(
                ErrorKind::NotSent,
                "safe transfer is already settled",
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
    pub reply: SyncSender<Result<Answer, DeviceError>>,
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
    pub fn run(&self, work: Work, deadline: Instant, safety: bool) -> Result<Answer, DeviceError> {
        self.submit(work, deadline, safety, None)
    }
    pub fn run_call(
        &self,
        call: &str,
        action: Action,
        deadline: Instant,
    ) -> Result<Answer, DeviceError> {
        self.begin(call)?;
        self.submit(Work::Exchange(action), deadline, false, Some(call.into()))
    }
    fn submit(
        &self,
        work: Work,
        deadline: Instant,
        safety: bool,
        call: Option<String>,
    ) -> Result<Answer, DeviceError> {
        let (reply, result) = mpsc::sync_channel(1);
        self.sender
            .try_send(Job {
                call,
                work,
                deadline,
                safety,
                reply,
            })
            .map_err(|e| error(ErrorKind::Io, format!("device queue: {e}")))?;
        result
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .map_err(|e| {
                error(
                    ErrorKind::OutcomeUnknown,
                    format!("device worker completion: {e}"),
                )
            })?
    }
    fn begin(&self, call: &str) -> Result<(), DeviceError> {
        let mut state = self
            .cancellation
            .lock()
            .map_err(|_| error(ErrorKind::Io, "cancellation lock poisoned"))?;
        state.call = Some(call.into());
        state.cancelled = false;
        Ok(())
    }
    pub fn cancel(&self, call: &str) -> Result<(), DeviceError> {
        let mut state = self
            .cancellation
            .lock()
            .map_err(|_| error(ErrorKind::Io, "cancellation lock poisoned"))?;
        if state.call.as_deref() == Some(call) {
            state.cancelled = true;
        }
        Ok(())
    }
}

fn write_then_report(
    progress: Option<&SafeWrite>,
    write: impl FnOnce() -> Result<(), DeviceError>,
    report: impl FnOnce() -> Result<(), DeviceError>,
) -> Result<(), DeviceError> {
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
    pub fn write(&mut self, bytes: &[u8], deadline: Instant) -> Result<(), DeviceError> {
        self.write_marked(bytes, deadline, None)
    }
    pub fn write_marked(
        &mut self,
        bytes: &[u8],
        deadline: Instant,
        progress: Option<&SafeWrite>,
    ) -> Result<(), DeviceError> {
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
                    .map_err(|_| error(ErrorKind::Io, "tunnel lock poisoned"))?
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

pub fn start(
    config: config::Address,
    loaded: Arc<Loaded>,
    unit: Option<u8>,
    target: Vec<(Name, Value)>,
    output: OutputSender,
    deadline: Instant,
) -> Result<(Arc<Handle>, Option<device::ControlLines>), DeviceError> {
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
        .map_err(|e| error(ErrorKind::Io, format!("device worker: {e}")))?;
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
                                Err(error(ErrorKind::OutcomeUnknown, "partial write"))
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
                Err(error(ErrorKind::Io, "tunnel output disconnected"))
            },
        )
        .unwrap_err();
        assert_eq!(failed.detail.as_deref(), Some("tunnel output disconnected"));
        assert!(progress.settle());
    }
}
