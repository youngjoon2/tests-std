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
pub fn transport(error_value: TransportError, sent: bool, received: Vec<u8>) -> DeviceError {
    DeviceError {
        kind: if sent || error_value.transferred != 0 {
            ErrorKind::OutcomeUnknown
        } else {
            ErrorKind::NotSent
        },
        detail: Some(format!(
            "{}: {:?}; transferred={}",
            error_value.operation, error_value.kind, error_value.transferred
        )),
        received: (!received.is_empty()).then_some(received),
    }
}

pub struct Answer {
    pub outcome: Outcome,
    pub values: Vec<(Name, Value)>,
    pub raw: Vec<u8>,
}
pub struct Stream {
    pub id: String,
    pub reply: Reply,
    pub stop: Vec<u8>,
}
pub enum Work {
    Exchange(Action),
    Kick(Action),
    Start(Action, Stream),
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
pub struct Handle {
    pub sender: SyncSender<Job>,
    pub cancellation: Arc<Mutex<Cancellation>>,
    pub tunnel: Option<(device::TunnelAddress, Arc<Mutex<MemoryChannel>>)>,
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

pub struct Port {
    pub channel: Box<dyn Channel>,
    pub tunnel: Option<(device::TunnelAddress, Arc<Mutex<MemoryChannel>>)>,
    pub output: OutputSender,
}
impl Port {
    pub fn write(&mut self, bytes: &[u8], deadline: Instant) -> Result<(), DeviceError> {
        self.channel
            .write_all(bytes, deadline)
            .map_err(|e| transport(e, false, Vec::new()))?;
        if let Some((address, peer)) = &self.tunnel {
            // Drain exactly the successful write from the memory peer before publishing it.
            let mut actual = vec![0; bytes.len()];
            peer.lock()
                .map_err(|_| error(ErrorKind::Io, "tunnel lock poisoned"))?
                .read_exact(&mut actual, deadline)
                .map_err(|e| transport(e, true, Vec::new()))?;
            self.output
                .try_send(DriverOutput::Tunnel(device::TunnelWrite {
                    tunnel: address.clone(),
                    bytes: actual,
                }))?;
        }
        Ok(())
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
        config::Address::Tunnel(address) => {
            let (channel, peer) = hbs_transport::memory::pair();
            (
                Box::new(channel),
                Some((address, Arc::new(Mutex::new(peer)))),
            )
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
    let (sender, receiver) = mpsc::sync_channel(8);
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
