//! Each opened debugger owns one RSP session. Control can cancel an active read
//! without acquiring the IO worker's session or writing a competing request.
use crate::target::{self, Route, Target};
use hbs_adapter::{CallOutput, Device, DeviceControl, DeviceError, OutputSender, SafeItemOutcome};
use hbs_bench::DriverDecl;
use hbs_driver_gdb::session::{Error, Session, State, Stopped};
use hbs_files::executable_pack::Files;
use hbs_schema::{Dimension, Name, Origin, Value, ValueType};
use hbs_wire::{
    Known,
    device::{self, ErrorKind},
};
use std::{
    collections::BTreeMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use hbs_adapter::debugger::{endpoint, returned, validate_item, word};
use hbs_transport::{
    Channel, ControlLines, TransportError, TransportErrorKind, memory::MemoryChannel,
};

/// How long a safety item of a session over the conformance tunnel waits for the virtual
/// target's answer. The tunnel's only input is the host's stdin: after EOF no answer can come
/// (L-CONF-EOF-REPLY), and an item cannot tell an EOF round from an explicit one. Without this
/// bound the item would wait out the whole EOF deadline. The bench's TCP route keeps the
/// item's own deadline (`hbs_driver_gdb.md`, contract change REV-DBG-C).
const TUNNEL_SAFE_REPLY: Duration = Duration::from_secs(2);

/// A call's RSP exchange ends this long before the call's deadline, on the bench's TCP route
/// and on the conformance tunnel alike, so that the driver's own typed answer, with the bytes
/// it received (a cut reply, `received_hex`), reaches the adapter before the adapter answers
/// the deadline for it without them (`hbs_driver_gdb.md`; review F1 of REV-DBG-N: the property
/// the error case `malformed` of `conformance.md` passes holds on the bench too).
const ANSWER_MARGIN: Duration = Duration::from_millis(100);

/// The RSP session's channel over the conformance tunnel: each write is one `tunnel.write`
/// notification, and the bytes of `tunnel.read` arrive through [`Control::tunnel_read`] into
/// the memory pair whose other end this reads.
struct TunnelChannel {
    tunnel: device::TunnelAddress,
    received: MemoryChannel,
    output: OutputSender,
}
fn tunnel_fault(operation: &'static str, error: &DeviceError) -> TransportError {
    TransportError {
        kind: TransportErrorKind::Io {
            code: None,
            detail: error.detail.clone().unwrap_or_default(),
        },
        operation,
        transferred: 0,
        header_sent: false,
    }
}
impl Channel for TunnelChannel {
    fn write_all(&mut self, bytes: &[u8], _: Instant) -> Result<(), TransportError> {
        self.output
            .try_send(hbs_adapter::DriverOutput::Tunnel(device::TunnelWrite {
                tunnel: self.tunnel.clone(),
                bytes: bytes.to_vec(),
            }))
            .map_err(|error| tunnel_fault("tunnel write", &error))
    }
    fn read(&mut self, buffer: &mut [u8], deadline: Instant) -> Result<usize, TransportError> {
        self.received.read(buffer, deadline)
    }
    fn read_available(
        &mut self,
        buffer: &mut [u8],
        deadline: Instant,
    ) -> Result<usize, TransportError> {
        self.received.read_available(buffer, deadline)
    }
    fn purge(&mut self, deadline: Instant) -> Result<(), TransportError> {
        self.received.purge(deadline)
    }
    fn close(&mut self) -> Result<(), TransportError> {
        self.received.close()
    }
    fn control_lines(&mut self, deadline: Instant) -> Result<ControlLines, TransportError> {
        self.received.control_lines(deadline)
    }
}
pub use hbs_adapter::debugger::{failure, unsupported};
fn remote(error: Error) -> DeviceError {
    let mut detail = failure(
        match &error {
            Error::Unsupported => ErrorKind::Unsupported,
            Error::Address | Error::Width => ErrorKind::OutOfRange,
            // Refused before the device was reached.
            Error::State | Error::Disconnected => ErrorKind::Rejected,
            Error::CancelledUnsent => ErrorKind::NotSent,
            // The request reached the stub; here no outcome can say what it did.
            _ => ErrorKind::OutcomeUnknown,
        },
        format!("RSP: {error:?}"),
    );
    if let Error::Received(bytes)
    | Error::Rejected(bytes)
    | Error::Answered(bytes)
    | Error::Partial { bytes, .. } = error
    {
        detail.received = Some(bytes);
    }
    detail
}

/// Why a call has no result: a failure, or the stub's refusal of the written request (its
/// `-` or its error reply `E NN`), which is the call's outcome `rejected` with the bytes kept
/// in a log (FR-FNB-17; the same as a declared device refusal of `hbs_driver_std`).
enum Failure {
    Device(DeviceError),
    Refused(Vec<u8>),
}
impl From<DeviceError> for Failure {
    fn from(error: DeviceError) -> Self {
        Self::Device(error)
    }
}
fn call_failure(error: Error) -> Failure {
    match error {
        Error::Answered(bytes) | Error::Rejected(bytes) => Failure::Refused(bytes),
        other => Failure::Device(remote(other)),
    }
}
/// The writing end of each open session's tunnel, by its address.
type Tunnels = Vec<(device::TunnelAddress, Arc<Mutex<MemoryChannel>>)>;
#[derive(Default)]
struct Control {
    active: Mutex<Option<(String, Arc<AtomicBool>)>>,
    /// The writing end of each open session's tunnel, for `tunnel.read`.
    tunnels: Mutex<Tunnels>,
}
impl Control {
    fn tunnels(&self) -> Result<std::sync::MutexGuard<'_, Tunnels>, DeviceError> {
        self.tunnels
            .lock()
            .map_err(|_| failure(ErrorKind::Io, "debugger tunnel lock poisoned"))
    }
}
impl Control {
    fn start(&self, serial: &str) -> Result<Arc<AtomicBool>, DeviceError> {
        let flag = Arc::new(AtomicBool::new(false));
        let mut active = self
            .active
            .lock()
            .map_err(|_| failure(ErrorKind::Io, "debugger cancellation lock poisoned"))?;
        if active.is_some() {
            return Err(failure(
                ErrorKind::Rejected,
                "debugger operation already active",
            ));
        }
        *active = Some((serial.into(), flag.clone()));
        Ok(flag)
    }
    fn end(&self) -> Result<(), DeviceError> {
        self.active
            .lock()
            .map_err(|_| failure(ErrorKind::Io, "debugger cancellation lock poisoned"))?
            .take();
        Ok(())
    }
}
impl DeviceControl for Control {
    fn cancel(&self, call: &str) -> Result<(), DeviceError> {
        if let Some((id, flag)) = &*self
            .active
            .lock()
            .map_err(|_| failure(ErrorKind::Io, "debugger cancellation lock poisoned"))?
            && id == call
        {
            flag.store(true, Ordering::Release);
        }
        Ok(())
    }
    fn kick(&self, _: &str, _: Instant) -> Result<(), DeviceError> {
        Err(unsupported("no debugger watchdog is declared"))
    }
    fn health(&self, _: &str, _: Instant) -> Result<device::HealthDone, DeviceError> {
        Err(unsupported(
            "no independent debugger health reply is declared",
        ))
    }
    fn tunnel_read(
        &self,
        input: &device::TunnelRead,
        deadline: Instant,
    ) -> Result<(), DeviceError> {
        let peer = self
            .tunnels()?
            .iter()
            .find(|(address, _)| address == &input.tunnel)
            .map(|(_, peer)| Arc::clone(peer))
            .ok_or_else(|| failure(ErrorKind::Rejected, "unknown tunnel"))?;
        peer.lock()
            .map_err(|_| failure(ErrorKind::Io, "debugger tunnel lock poisoned"))?
            .write_all(&input.bytes, deadline)
            .map_err(|e| failure(ErrorKind::Io, format!("tunnel input: {e:?}")))
    }
}
struct Opened {
    session: Session,
    config: Target,
    layout: crate::layout::Layout,
    subscriptions: Vec<String>,
    safe_only: bool,
    /// The conformance tunnel of the session, if it runs over one.
    tunnel: Option<device::TunnelAddress>,
}
pub struct Backend {
    files: Files,
    decl: DriverDecl,
    devices: BTreeMap<String, Opened>,
    next: u64,
    control: Arc<Control>,
    output: Option<OutputSender>,
}
impl Backend {
    pub fn new(files: Files, decl: DriverDecl) -> Result<Self, String> {
        if !matches!(&decl.implements[..],[ty] if ty.name.as_str()=="debugger" && ty.major==1)
            || !matches!(&decl.transports[..],[t] if t.as_str()=="tcp")
            || decl.groups.iter().any(|g| g.as_str() != "symbols")
            || decl.identify.as_deref().is_some_and(|id| id != "none")
        {
            return Err(
                "native debugger requires debugger@1, TCP and implemented capability declarations"
                    .into(),
            );
        }
        Ok(Self {
            files,
            decl,
            devices: BTreeMap::new(),
            next: 1,
            control: Arc::default(),
            output: None,
        })
    }
    fn opened(&self, id: &str) -> Result<&Opened, DeviceError> {
        self.devices
            .get(id)
            .ok_or_else(|| failure(ErrorKind::Rejected, "unknown debugger handle"))
    }
}
impl Device for Backend {
    fn control(&self) -> Arc<dyn DeviceControl> {
        self.control.clone()
    }
    fn attach(&mut self, sender: OutputSender) {
        self.output = Some(sender);
    }
    fn open(
        &mut self,
        request: &device::DeviceOpen,
        end: Instant,
    ) -> Result<device::DeviceOpened, DeviceError> {
        if self.devices.len() >= hbs_adapter::MAX_DEVICES {
            return Err(failure(ErrorKind::Rejected, "open debugger bound"));
        }
        let safe_only = match request.mode {
            Known::Known(device::OpenMode::Normal) => false,
            Known::Known(device::OpenMode::SafeOnly) => true,
            _ => return Err(unsupported("unknown open mode")),
        };
        let (route, config) = target::open(request, &self.decl)?;
        if let Some(path) = &config.symbols {
            if !self.decl.groups.iter().any(|g| g.as_str() == "symbols") {
                return Err(failure(
                    ErrorKind::Rejected,
                    "symbols group is not declared",
                ));
            }
            self.files
                .member(path)
                .map_err(|e| failure(ErrorKind::Rejected, e))?;
        } else if self.decl.groups.iter().any(|g| g.as_str() == "symbols") {
            return Err(failure(
                ErrorKind::Rejected,
                "declared symbols group requires a selected ELF file",
            ));
        }
        let layout = if let Some(path) = &config.layout_file {
            let input = self
                .files
                .member(path)
                .map_err(|e| failure(ErrorKind::Rejected, e))?;
            crate::layout::Layout::read(&input.bytes)
                .map_err(|e| failure(ErrorKind::Rejected, e))?
        } else {
            crate::layout::Layout::default()
        };
        let ratings = device::ratings_to_wire(&[])
            .map_err(|e| failure(ErrorKind::Io, format!("ratings: {e:?}")))?;
        let id = format!("d{}", self.next);
        let next = self
            .next
            .checked_add(1)
            .ok_or_else(|| failure(ErrorKind::Rejected, "device serial exhausted"))?;
        let (channel, tunnel): (Box<dyn Channel>, _) = match route {
            Route::Tcp(address) => (
                hbs_transport::open(address, hbs_transport::ChannelSettings::Tcp, end)
                    .map_err(|e| failure(ErrorKind::Io, format!("open RSP: {e:?}")))?,
                None,
            ),
            Route::Tunnel(address) => {
                let output = self
                    .output
                    .clone()
                    .ok_or_else(|| failure(ErrorKind::Io, "missing tunnel sender"))?;
                let mut tunnels = self.control.tunnels()?;
                if tunnels.iter().any(|(held, _)| held == &address) {
                    return Err(failure(ErrorKind::Rejected, "tunnel is already open"));
                }
                let (received, peer) = hbs_transport::memory::pair();
                tunnels.push((address.clone(), Arc::new(Mutex::new(peer))));
                (
                    Box::new(TunnelChannel {
                        tunnel: address.clone(),
                        received,
                        output,
                    }),
                    Some(address),
                )
            }
        };
        self.devices.insert(
            id.clone(),
            Opened {
                session: Session::new(channel),
                config,
                layout,
                safe_only,
                subscriptions: Vec::new(),
                tunnel,
            },
        );
        self.next = next;
        Ok(device::DeviceOpened {
            device: id,
            identity: None,
            endpoints: vec![device::Endpoint {
                id: "ep1".into(),
                type_id: "debugger@1".into(),
                groups: self.decl.groups.iter().map(|g| g.as_str().into()).collect(),
                channels: vec!["ep1".into()],
                ratings,
            }],
            sent: Vec::new(),
            received: None,
            control_lines: None,
        })
    }
    fn declares_safe_read(&self, call: &device::Invoke) -> bool {
        self.opened(&call.device).is_ok()
            && endpoint(&call.endpoint, call.channel.as_deref()).is_ok()
            && call.verb == "state"
            && call.args.is_empty()
    }
    fn invoke(&mut self, call: &device::Invoke, end: Instant) -> Result<CallOutput, DeviceError> {
        endpoint(&call.endpoint, call.channel.as_deref())?;
        let opened = self
            .devices
            .get_mut(&call.device)
            .ok_or_else(|| failure(ErrorKind::Rejected, "unknown debugger handle"))?;
        if opened.safe_only && call.verb != "state" {
            return Err(failure(
                ErrorKind::Rejected,
                "safe-only debugger permits only the declared confirmation reading",
            ));
        }
        opened
            .session
            .cancellation(Some(self.control.start(&call.call)?));
        let exchange_end = end.checked_sub(ANSWER_MARGIN).unwrap_or(end);
        let answer = perform(
            &self.files,
            opened,
            call,
            exchange_end,
            self.output.as_ref(),
        );
        opened.session.cancellation(None);
        self.control.end()?;
        match answer {
            Ok(output) => Ok(output),
            Err(Failure::Device(error)) => Err(error),
            Err(Failure::Refused(bytes)) => {
                let sender = self
                    .output
                    .as_ref()
                    .ok_or_else(|| failure(ErrorKind::Io, "missing event sender"))?;
                sender.try_send(hbs_adapter::DriverOutput::Log(device::Log {
                    level: Known::Known(device::LogLevel::Error),
                    text: format!(
                        "RSP refusal of {}: received_hex={}",
                        call.verb,
                        bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()
                    ),
                }))?;
                Ok(CallOutput {
                    outcome: device::Outcome::Rejected,
                    values: Vec::new(),
                })
            }
        }
    }
    fn validate_safe_plan(&self, plan: &device::SafePlan) -> Result<(), DeviceError> {
        self.opened(&plan.device)?;
        plan.plan.iter().try_for_each(validate_item)
    }
    fn safe_item(
        &mut self,
        device: &str,
        item: &device::SafePlanEntry,
        end: Instant,
    ) -> SafeItemOutcome {
        let mut sent = false;
        let mut already_halted = false;
        let result = (|| {
            validate_item(item)?;
            let o = self
                .devices
                .get_mut(device)
                .ok_or_else(|| failure(ErrorKind::Rejected, "unknown debugger handle"))?;
            let end = if o.tunnel.is_some() {
                end.min(Instant::now() + TUNNEL_SAFE_REPLY)
            } else {
                end
            };
            let r = if item.target == "halt" {
                let before = o.session.issued_halts();
                let result = o.session.halt(end).and_then(|stop| {
                    if matches!(stop, Stopped::Signal(_)) {
                        Ok(())
                    } else {
                        Err(Error::Disconnected)
                    }
                });
                sent = o.session.issued_halts() != before;
                already_halted = !sent && result.is_ok();
                result
            } else {
                let before = (o.session.issued_halts(), o.session.issued_detaches());
                let result = o.session.safe_detach(end);
                sent = (o.session.issued_halts(), o.session.issued_detaches()) != before;
                result
            };
            r.map_err(remote)
        })();
        match result {
            Ok(()) if already_halted => SafeItemOutcome::AlreadyAtTarget,
            Ok(()) => SafeItemOutcome::Commanded,
            Err(e) => {
                let why = device::SafeReason {
                    kind: Known::Known(if e.kind == ErrorKind::Rejected {
                        device::SafeReasonKind::Rejected
                    } else {
                        device::SafeReasonKind::Io
                    }),
                    detail: Some(format!("{e:?}")),
                };
                if sent {
                    SafeItemOutcome::CommandedWithReason(why)
                } else {
                    SafeItemOutcome::NotCommanded(why)
                }
            }
        }
    }
    fn subscribe(
        &mut self,
        request: &device::Subscribe,
        sub: &str,
        end: Instant,
    ) -> Result<(), DeviceError> {
        endpoint(&request.endpoint, request.channel.as_deref())?;
        if request.stream != "halted" {
            return Err(unsupported("undeclared debugger event"));
        }
        let o = self
            .devices
            .get_mut(&request.device)
            .ok_or_else(|| failure(ErrorKind::Rejected, "unknown debugger handle"))?;
        if o.safe_only || o.subscriptions.len() >= hbs_adapter::MAX_STREAMS {
            return Err(failure(
                ErrorKind::Rejected,
                "debugger event subscription refused",
            ));
        }
        o.session.negotiate_stop_reasons(end).map_err(remote)?;
        o.subscriptions.push(sub.into());
        Ok(())
    }
    fn close(&mut self, id: &str) -> Result<(), DeviceError> {
        let opened = self
            .devices
            .get_mut(id)
            .ok_or_else(|| failure(ErrorKind::Rejected, "unknown debugger handle"))?;
        opened.session.close().map_err(remote)?;
        if let Some(tunnel) = &opened.tunnel {
            self.control
                .tunnels()?
                .retain(|(address, _)| address != tunnel);
        }
        self.devices.remove(id);
        Ok(())
    }
}
fn announce(
    opened: &Opened,
    stop: &Stopped,
    sender: Option<&OutputSender>,
) -> Result<(), DeviceError> {
    if opened.subscriptions.is_empty() || !matches!(stop, Stopped::Signal(_)) {
        return Ok(());
    }
    let sender = sender.ok_or_else(|| failure(ErrorKind::Io, "missing event sender"))?;
    let arrived = hbs_adapter::stamp()
        .map_err(|e| failure(ErrorKind::Io, format!("adapter clock: {e:?}")))?;
    let reason = if opened.session.stopped_at_breakpoint() {
        "breakpoint"
    } else {
        "unknown"
    };
    let reading = |v: &Value| {
        device::data_to_wire(v).map_err(|e| failure(ErrorKind::Io, format!("stop response: {e:?}")))
    };
    let mut data = vec![("reason".into(), reading(&word(reason)?)?)];
    if let Some(pc) = opened.layout.registers().iter().find(|r| r.pc)
        && let Some(big) = opened.config.big
        && let Some(value) = opened.session.stop_register(pc.number, pc.bytes, big)
    {
        data.push(("pc".into(), reading(&Value::Address(value))?));
    }
    for sub in &opened.subscriptions {
        sender.try_send(hbs_adapter::DriverOutput::Sample(
            hbs_adapter::StreamSample {
                subscription: sub.clone(),
                earliest: None,
                arrived,
                origin: Origin::Measured,
                data: data.clone(),
            },
        ))?;
    }
    Ok(())
}
fn perform(
    files: &Files,
    o: &mut Opened,
    call: &device::Invoke,
    end: Instant,
    sender: Option<&OutputSender>,
) -> Result<CallOutput, Failure> {
    let mut values = Vec::new();
    match call.verb.as_str() {
        "state" => {
            target::names(call, &[])?;
            let last = o.session.state();
            let state = if last == State::Disconnected {
                "disconnected"
            } else {
                let observed = o.session.poll_stop(end).map_err(call_failure)?;
                if last == State::RunningUnconfirmed
                    && let Some(stop) = observed.as_ref()
                {
                    announce(o, stop, sender)?;
                }
                match o.session.state() {
                    State::RunningUnconfirmed => "running",
                    State::Halted => "halted",
                    State::Disconnected => "disconnected",
                    _ => "unknown",
                }
            };
            values.push(returned(
                "state",
                word(state)?,
                match state {
                    "running" => Origin::Commanded,
                    "unknown" => Origin::Unknown,
                    _ => Origin::Measured,
                },
            )?);
        }
        "connect" | "halt" | "go" | "step" | "disconnect" => {
            target::names(call, &[])?;
            match call.verb.as_str() {
                "connect" => {
                    o.session.query_stop(end).map_err(call_failure)?;
                }
                "halt" => {
                    let previously_halted = o.session.state() == State::Halted;
                    let observed = o.session.halt(end).map_err(call_failure)?;
                    if !previously_halted {
                        announce(o, &observed, sender)?;
                    }
                }
                "go" | "step" => o
                    .session
                    .resume(call.verb == "step", end)
                    .map_err(call_failure)?,
                _ => o.session.detach(end).map_err(call_failure)?,
            }
        }
        "break_set" | "break_clear" => {
            target::names(call, &["addr"])?;
            let Value::Address(address) = target::arg(call, "addr", ValueType::Address)? else {
                return Err(Failure::Device(failure(
                    ErrorKind::Rejected,
                    "invalid breakpoint address",
                )));
            };
            let (mechanism, kind) = o.layout.breakpoint.ok_or_else(|| {
                unsupported("target breakpoint mechanism and size are undeclared")
            })?;
            o.session
                .breakpoint(call.verb == "break_set", mechanism == 1, address, kind, end)
                .map_err(call_failure)?;
        }
        "write8" | "write16" | "write32" | "write64" | "write_reg" => {
            let big = || {
                o.config
                    .big
                    .ok_or_else(|| unsupported("target byte order is undeclared"))
            };
            let location = if call.verb == "write_reg" {
                target::names(call, &["name", "value"])?;
                let Value::Text(name) = target::arg(call, "name", ValueType::Text)? else {
                    return Err(Failure::Device(failure(
                        ErrorKind::Rejected,
                        "invalid register name",
                    )));
                };
                o.layout.register_word(&name, big()?).ok_or_else(|| {
                    failure(ErrorKind::Rejected, "not a declared writable data register")
                })?
            } else {
                target::names(call, &["addr", "value"])?;
                let Value::Address(address) = target::arg(call, "addr", ValueType::Address)? else {
                    return Err(Failure::Device(failure(
                        ErrorKind::Rejected,
                        "invalid scalar address",
                    )));
                };
                let width = match call.verb.as_str() {
                    "write8" => 1,
                    "write16" => 2,
                    "write32" => 4,
                    _ => 8,
                };
                o.layout
                    .data_word(address, width, if width == 1 { false } else { big()? })
                    .ok_or_else(|| {
                        failure(
                            ErrorKind::OutOfRange,
                            "scalar write is outside declared target data",
                        )
                    })?
            };
            let Value::Int(value) = target::arg(call, "value", ValueType::Int)? else {
                return Err(Failure::Device(failure(
                    ErrorKind::Rejected,
                    "invalid scalar value",
                )));
            };
            o.session
                .write_scalar(
                    location,
                    u64::try_from(value).map_err(|_| {
                        failure(ErrorKind::OutOfRange, "negative or overflowing scalar")
                    })?,
                    end,
                )
                .map_err(call_failure)?;
        }
        "reg" => {
            target::names(call, &["name", "mask"])?;
            let Value::Text(name) = target::arg(call, "name", ValueType::Text)? else {
                return Err(Failure::Device(failure(
                    ErrorKind::Rejected,
                    "invalid register name",
                )));
            };
            let r = o
                .layout
                .registers()
                .iter()
                .find(|r| r.name == name)
                .ok_or_else(|| unsupported("register has no declared number and width"))?;
            let mask = if call.args.iter().any(|(n, _)| n == "mask") {
                let Value::Int(n) = target::arg(call, "mask", ValueType::Int)? else {
                    return Err(Failure::Device(failure(
                        ErrorKind::Rejected,
                        "invalid register mask",
                    )));
                };
                u64::try_from(n).map_err(|_| failure(ErrorKind::OutOfRange, "register mask"))?
            } else {
                u64::MAX
            };
            let big = o
                .config
                .big
                .ok_or_else(|| unsupported("target byte order is undeclared"))?;
            let value = o
                .session
                .read_register(r.number, r.bytes, big, end)
                .map_err(call_failure)?
                & mask;
            values.push(returned(
                "reg",
                Value::Int(i128::from(value)),
                Origin::Measured,
            )?);
        }
        "reset" => {
            use crate::layout::Server;
            use hbs_driver_gdb::session::Reset;
            target::names(call, &["mode"])?;
            let ty = ValueType::Enum(
                ["halt", "run"]
                    .iter()
                    .filter_map(|s| Name::new(s))
                    .collect(),
            );
            let Value::Word(mode) = target::arg(call, "mode", ty)? else {
                return Err(Failure::Device(failure(
                    ErrorKind::Rejected,
                    "invalid reset mode",
                )));
            };
            let server = o
                .layout
                .reset
                .ok_or_else(|| unsupported("no dedicated target reset declaration"))?;
            let reset = match (server, mode.as_str()) {
                (Server::JLink, _) => Reset::TargetHalt,
                (Server::PyOcd, "run") => Reset::PyOcdRun,
                (Server::OpenOcd, "run") => Reset::OpenOcdRun,
                (_, "halt") => Reset::Halt,
                _ => {
                    return Err(Failure::Device(failure(
                        ErrorKind::Rejected,
                        "invalid reset mode",
                    )));
                }
            };
            let console = o.session.reset(reset, end).map_err(call_failure)?;
            for bytes in console {
                let log = device::Log {
                    level: Known::Known(device::LogLevel::Info),
                    text: format!("RSP console: {bytes:02x?}"),
                };
                sender
                    .ok_or_else(|| failure(ErrorKind::Io, "missing diagnostic sender"))?
                    .try_send(hbs_adapter::DriverOutput::Log(log))?;
            }
            if mode.as_str() == "halt" || server == Server::JLink {
                let stop = o.session.query_stop(end).map_err(call_failure)?;
                if !matches!(stop, Stopped::Signal(_)) {
                    return Err(Failure::Device(failure(
                        ErrorKind::OutcomeUnknown,
                        "reset has no confirmed stopped target",
                    )));
                }
                if mode.as_str() == "run" {
                    o.session.resume(false, end).map_err(call_failure)?;
                }
            }
        }
        "wait_halt" => {
            target::names(call, &["timeout"])?;
            let Value::Quantity(duration) =
                target::arg(call, "timeout", ValueType::Quantity(Dimension::Duration))?
            else {
                return Err(Failure::Device(failure(
                    ErrorKind::Rejected,
                    "invalid wait_halt duration",
                )));
            };
            let duration = duration
                .to_nanos()
                .map_err(|e| failure(ErrorKind::OutOfRange, format!("wait duration: {e:?}")))?;
            let end = Instant::now()
                .checked_add(Duration::from_nanos(duration.0))
                .map_or(end, |at| at.min(end));
            let observed = o.session.wait_for_stop(end).map_err(call_failure)?;
            if !matches!(observed, Stopped::Signal(_)) {
                return Err(Failure::Device(failure(
                    ErrorKind::OutcomeUnknown,
                    format!("target exited: {observed:?}"),
                )));
            }
            announce(o, &observed, sender)?;
        }
        "read8" | "read16" | "read32" | "read64" => {
            target::names(call, &["addr", "mask"])?;
            let Value::Address(addr) = target::arg(call, "addr", ValueType::Address)? else {
                return Err(Failure::Device(failure(
                    ErrorKind::Rejected,
                    "invalid address",
                )));
            };
            let width = match call.verb.as_str() {
                "read8" => 1,
                "read16" => 2,
                "read32" => 4,
                _ => 8,
            };
            let max = u64::MAX >> (64 - width * 8);
            let mask = if call.args.iter().any(|(n, _)| n == "mask") {
                let Value::Int(n) = target::arg(call, "mask", ValueType::Int)? else {
                    return Err(Failure::Device(failure(
                        ErrorKind::Rejected,
                        "invalid mask",
                    )));
                };
                u64::try_from(n)
                    .ok()
                    .filter(|n| *n <= max)
                    .ok_or_else(|| failure(ErrorKind::OutOfRange, "mask outside reading width"))?
            } else {
                max
            };
            let big = if width == 1 {
                false
            } else {
                o.config
                    .big
                    .ok_or_else(|| unsupported("target byte order is undeclared"))?
            };
            let value = o
                .session
                .read_integer(addr, width, big, end)
                .map_err(call_failure)?
                & mask;
            values.push(returned(
                &call.verb,
                Value::Int(i128::from(value)),
                Origin::Measured,
            )?);
        }
        "var" => {
            target::names(call, &["name"])?;
            let Value::Text(name) = target::arg(call, "name", ValueType::Text)? else {
                return Err(Failure::Device(failure(
                    ErrorKind::Rejected,
                    "invalid symbol name",
                )));
            };
            let path = o
                .config
                .symbols
                .as_ref()
                .ok_or_else(|| unsupported("no selected symbol file"))?;
            let input = files
                .member(path)
                .map_err(|e| failure(ErrorKind::Rejected, e))?;
            let object = hbs_files::elf_object(&input.bytes, &name)
                .map_err(|e| failure(ErrorKind::Rejected, format!("ELF object: {e:?}")))?
                .ok_or_else(|| failure(ErrorKind::Rejected, "no global object with this name"))?;
            if o.config.big != Some(object.big_endian) || o.config.machine != Some(object.machine) {
                return Err(Failure::Device(failure(
                    ErrorKind::Rejected,
                    "symbol file differs from the declared target",
                )));
            }
            let width = usize::try_from(object.size)
                .map_err(|_| failure(ErrorKind::OutOfRange, "object width"))?;
            let value = o
                .session
                .read_integer(object.address, width, object.big_endian, end)
                .map_err(call_failure)?;
            values.push(returned(
                "var",
                Value::Int(i128::from(value)),
                Origin::Measured,
            )?);
        }
        _ => {
            return Err(Failure::Device(unsupported(format!(
                "no declared target-specific implementation for {}",
                call.verb
            ))));
        }
    }
    Ok(CallOutput {
        outcome: device::Outcome::Done,
        values,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    /// What the fake RSP channel was given: the bytes the device has sent and not yet read,
    /// each write with its deadline, and the deadline of each read.
    #[derive(Default)]
    struct Seen {
        input: VecDeque<u8>,
        writes: Vec<(Vec<u8>, Instant)>,
        reads: Vec<Instant>,
    }
    /// A channel with no clock: it holds the device's bytes from the start, takes every write,
    /// and once its bytes are read answers each read at once with a timeout, whatever its
    /// deadline, as a silent stub does when that deadline comes. So the session's exchange ends
    /// at the first read after the deadline it was given, and the case does not race real time
    /// (package LOAD-10).
    struct Fake(Arc<Mutex<Seen>>);
    fn silent() -> TransportError {
        TransportError {
            kind: TransportErrorKind::Timeout,
            operation: "fake read",
            transferred: 0,
            header_sent: false,
        }
    }
    impl Channel for Fake {
        fn write_all(&mut self, bytes: &[u8], deadline: Instant) -> Result<(), TransportError> {
            self.0
                .lock()
                .unwrap()
                .writes
                .push((bytes.to_vec(), deadline));
            Ok(())
        }
        fn read(&mut self, buffer: &mut [u8], deadline: Instant) -> Result<usize, TransportError> {
            let count = self.read_available(buffer, deadline)?;
            if count == 0 {
                return Err(silent());
            }
            Ok(count)
        }
        fn read_exact(
            &mut self,
            buffer: &mut [u8],
            deadline: Instant,
        ) -> Result<(), TransportError> {
            let mut seen = self.0.lock().unwrap();
            seen.reads.push(deadline);
            if seen.input.len() < buffer.len() {
                return Err(silent());
            }
            for byte in buffer.iter_mut() {
                *byte = seen.input.pop_front().unwrap();
            }
            Ok(())
        }
        fn read_available(
            &mut self,
            buffer: &mut [u8],
            deadline: Instant,
        ) -> Result<usize, TransportError> {
            let mut seen = self.0.lock().unwrap();
            seen.reads.push(deadline);
            let count = buffer.len().min(seen.input.len());
            for byte in &mut buffer[..count] {
                *byte = seen.input.pop_front().unwrap();
            }
            Ok(count)
        }
        fn purge(&mut self, _: Instant) -> Result<(), TransportError> {
            Ok(())
        }
        fn close(&mut self) -> Result<(), TransportError> {
            Ok(())
        }
        fn control_lines(&mut self, _: Instant) -> Result<ControlLines, TransportError> {
            Err(TransportError {
                kind: TransportErrorKind::Unsupported,
                operation: "fake control lines",
                transferred: 0,
                header_sent: false,
            })
        }
    }

    /// The contract of review F1 of REV-DBG-N (`hbs_driver_gdb.md`): a reply cut short ends the
    /// call `outcome_unknown` with the bytes received, and the exchange ends 100 ms before the
    /// call's deadline, so that this answer reaches the adapter before the adapter answers the
    /// deadline without the bytes. Before package LOAD-10 only the process test
    /// `native::a_cut_reply_on_tcp_…` saw it, as a race of the two answers in real time, which
    /// a loaded machine lost now and then. Here the deadlines the session gets are compared
    /// exactly. Catches an exchange that runs to the call's deadline (or any other end than 100
    /// ms before it), a cut reply that loses its bytes or is reported as another outcome, and a
    /// request written again.
    #[test]
    fn a_cut_reply_ends_the_exchange_100_ms_before_the_call_deadline_with_its_bytes() {
        // The hand value of `ANSWER_MARGIN` in `hbs_driver_gdb.md`.
        let margin = Duration::from_millis(100);
        let scratch = hbs_testkit::scratch_dir("debugger-margin");
        std::fs::write(
            scratch.join("pack.toml"),
            include_str!("../../../fixtures/s5/debugger/native-rsp/pack.toml"),
        )
        .unwrap();
        std::fs::write(
            scratch.join("target.toml"),
            include_bytes!("../../../fixtures/s5/debugger/target-layout.toml"),
        )
        .unwrap();
        // Listed by the pack, never run: the backend under test runs in this process.
        std::fs::write(scratch.join("debugger.exe"), b"EXAMPLE").unwrap();
        let files = Files::read(&scratch).unwrap();
        let decl = files.manifest.drivers[0].clone();
        let mut backend = Backend::new(files, decl).unwrap();
        // The stop reply `$S05#b8` without its last checksum digit, after the ACK of `$?#3f`.
        let seen = Arc::new(Mutex::new(Seen {
            input: b"+$S05#b".iter().copied().collect(),
            ..Seen::default()
        }));
        backend.devices.insert(
            "d1".into(),
            Opened {
                session: Session::new(Box::new(Fake(Arc::clone(&seen)))),
                config: Target {
                    layout_file: None,
                    big: None,
                    symbols: None,
                    machine: None,
                },
                layout: crate::layout::Layout::default(),
                subscriptions: Vec::new(),
                safe_only: false,
                tunnel: None,
            },
        );
        let call = device::Invoke {
            device: "d1".into(),
            endpoint: "ep1".into(),
            call: "c4".into(),
            verb: "connect".into(),
            channel: Some("ep1".into()),
            args: Vec::new(),
            deadline_ms: 400,
        };
        let end = Instant::now() + margin;
        let error = backend.invoke(&call, end).unwrap_err();
        assert_eq!(error.kind, ErrorKind::OutcomeUnknown, "{error:?}");
        assert_eq!(error.received.as_deref(), Some(b"$S05#b".as_slice()));
        let seen = seen.lock().unwrap();
        assert_eq!(seen.writes, [(b"$?#3f".to_vec(), end - margin)]);
        assert!(!seen.reads.is_empty());
        assert!(
            seen.reads.iter().all(|read| *read <= end - margin),
            "a read after the exchange's end: {:?} against {:?}",
            seen.reads,
            end - margin
        );
        assert!(seen.input.is_empty());
        drop(seen);
        drop(backend);
        std::fs::remove_dir_all(scratch).unwrap();
    }
}
