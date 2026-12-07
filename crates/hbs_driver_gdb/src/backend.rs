//! Each opened debugger owns one RSP session. Control can cancel an active read
//! without acquiring the IO worker's session or writing a competing request.
use crate::fault::{
    Fault, clock_korean, failure, hex, image_korean, kept_debug, session_korean, stopped_korean,
    transport_korean, unsupported, wire_text,
};
use crate::target::{self, Route, Target};
use hbs_adapter::{CallOutput, Device, DeviceControl, DeviceError, OutputSender, SafeItemOutcome};
use hbs_bench::DriverDecl;
use hbs_driver_gdb::session::{Error, Session, State, Stopped};
use hbs_files::executable_pack::Files;
use hbs_schema::{
    Dimension, Name, Origin, Value, ValueType, human_text,
    language::{Language, LocalizedText},
};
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
/// An RSP session failure. Its English keeps the `Debug` form `RSP: {error:?}` that records
/// and tests compare; its Korean names the failure in words.
fn remote(error: Error) -> Fault {
    let kind = match &error {
        Error::Unsupported => ErrorKind::Unsupported,
        Error::Address | Error::Width => ErrorKind::OutOfRange,
        // Refused before the device was reached.
        Error::State | Error::Disconnected => ErrorKind::Rejected,
        Error::CancelledUnsent => ErrorKind::NotSent,
        // The request reached the stub; here no outcome can say what it did.
        _ => ErrorKind::OutcomeUnknown,
    };
    let text = kept_debug(
        format!("RSP: {error:?}"),
        format!("RSP: {}", session_korean(&error)),
    );
    let received = if let Error::Received(bytes)
    | Error::Rejected(bytes)
    | Error::Answered(bytes)
    | Error::Partial { bytes, .. } = error
    {
        Some(bytes)
    } else {
        None
    };
    Fault::Driver {
        kind,
        text,
        received,
    }
}
fn unknown_handle() -> Fault {
    failure(
        ErrorKind::Rejected,
        human_text!("unknown debugger handle", "모르는 디버거 핸들"),
    )
}
fn cancellation_poisoned() -> Fault {
    failure(
        ErrorKind::Io,
        human_text!(
            "debugger cancellation lock poisoned",
            "디버거 취소 잠금이 깨짐"
        ),
    )
}
fn tunnel_poisoned() -> Fault {
    failure(
        ErrorKind::Io,
        human_text!("debugger tunnel lock poisoned", "디버거 터널 잠금이 깨짐"),
    )
}
fn byte_order_undeclared() -> Fault {
    unsupported(human_text!(
        "target byte order is undeclared",
        "타깃의 바이트 순서가 선언되지 않음"
    ))
}
fn invalid_register_name() -> Failure {
    Failure::Device(failure(
        ErrorKind::Rejected,
        human_text!("invalid register name", "레지스터 이름이 올바르지 않음"),
    ))
}
fn invalid_reset_mode() -> Failure {
    Failure::Device(failure(
        ErrorKind::Rejected,
        human_text!("invalid reset mode", "리셋 모드가 올바르지 않음"),
    ))
}
fn missing_event_sender() -> Fault {
    failure(
        ErrorKind::Io,
        human_text!("missing event sender", "사건 송신자 없음"),
    )
}
/// A log line of this driver: the English half goes on the wire.
fn log(level: device::LogLevel, text: LocalizedText) -> device::Log {
    device::Log {
        level: Known::Known(level),
        text: wire_text(text),
    }
}
/// The reason of a safety item that failed. Its detail keeps the `Debug` form of the wire
/// error in English.
fn safe_reason(error: &Fault) -> device::SafeReason {
    device::SafeReason {
        kind: Known::Known(if error.kind() == ErrorKind::Rejected {
            device::SafeReasonKind::Rejected
        } else {
            device::SafeReasonKind::Io
        }),
        detail: Some(wire_text(error.described())),
    }
}

/// Why a call has no result: a failure, or the stub's refusal of the written request (its
/// `-` or its error reply `E NN`), which is the call's outcome `rejected` with the bytes kept
/// in a log (FR-FNB-17; the same as a declared device refusal of `hbs_driver_std`).
enum Failure {
    Device(Fault),
    Refused(Vec<u8>),
}
impl From<Fault> for Failure {
    fn from(error: Fault) -> Self {
        Self::Device(error)
    }
}
impl From<DeviceError> for Failure {
    fn from(error: DeviceError) -> Self {
        Self::Device(Fault::Passed(error))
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
    fn tunnels(&self) -> Result<std::sync::MutexGuard<'_, Tunnels>, Fault> {
        self.tunnels.lock().map_err(|_| tunnel_poisoned())
    }
    fn start(&self, serial: &str) -> Result<Arc<AtomicBool>, Fault> {
        let flag = Arc::new(AtomicBool::new(false));
        let mut active = self.active.lock().map_err(|_| cancellation_poisoned())?;
        if active.is_some() {
            return Err(failure(
                ErrorKind::Rejected,
                human_text!(
                    "debugger operation already active",
                    "디버거 작업이 이미 진행 중"
                ),
            ));
        }
        *active = Some((serial.into(), flag.clone()));
        Ok(flag)
    }
    fn end(&self) -> Result<(), Fault> {
        self.active
            .lock()
            .map_err(|_| cancellation_poisoned())?
            .take();
        Ok(())
    }
    fn cancel_call(&self, call: &str) -> Result<(), Fault> {
        if let Some((id, flag)) = &*self.active.lock().map_err(|_| cancellation_poisoned())?
            && id == call
        {
            flag.store(true, Ordering::Release);
        }
        Ok(())
    }
    fn read_tunnel(&self, input: &device::TunnelRead, deadline: Instant) -> Result<(), Fault> {
        let peer = self
            .tunnels()?
            .iter()
            .find(|(address, _)| address == &input.tunnel)
            .map(|(_, peer)| Arc::clone(peer))
            .ok_or_else(|| {
                failure(
                    ErrorKind::Rejected,
                    human_text!("unknown tunnel", "모르는 터널"),
                )
            })?;
        peer.lock()
            .map_err(|_| tunnel_poisoned())?
            .write_all(&input.bytes, deadline)
            .map_err(|e| {
                failure(
                    ErrorKind::Io,
                    kept_debug(
                        format!("tunnel input: {e:?}"),
                        format!("터널 입력 실패: {}", transport_korean(&e)),
                    ),
                )
            })
    }
}
impl DeviceControl for Control {
    fn cancel(&self, call: &str) -> Result<(), DeviceError> {
        self.cancel_call(call).map_err(Fault::wire)
    }
    fn kick(&self, _: &str, _: Instant) -> Result<(), DeviceError> {
        Err(unsupported(human_text!(
            "no debugger watchdog is declared",
            "선언된 디버거 워치독 없음"
        ))
        .wire())
    }
    fn health(&self, _: &str, _: Instant) -> Result<device::HealthDone, DeviceError> {
        Err(unsupported(human_text!(
            "no independent debugger health reply is declared",
            "선언된 독립 디버거 건강 점검 응답 없음"
        ))
        .wire())
    }
    fn tunnel_read(
        &self,
        input: &device::TunnelRead,
        deadline: Instant,
    ) -> Result<(), DeviceError> {
        self.read_tunnel(input, deadline).map_err(Fault::wire)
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
    pub fn new(files: Files, decl: DriverDecl) -> Result<Self, LocalizedText> {
        if !matches!(&decl.implements[..],[ty] if ty.name.as_str()=="debugger" && ty.major==1)
            || !matches!(&decl.transports[..],[t] if t.as_str()=="tcp")
            || decl.groups.iter().any(|g| g.as_str() != "symbols")
            || decl.identify.as_deref().is_some_and(|id| id != "none")
        {
            return Err(human_text!(
                "native debugger requires debugger@1, TCP and implemented capability declarations",
                "네이티브 디버거에는 `debugger@1`, TCP, 구현된 능력 선언이 필요하다"
            ));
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
    fn opened(&self, id: &str) -> Result<&Opened, Fault> {
        self.devices.get(id).ok_or_else(unknown_handle)
    }
    fn open_device(
        &mut self,
        request: &device::DeviceOpen,
        end: Instant,
    ) -> Result<device::DeviceOpened, Fault> {
        if self.devices.len() >= hbs_adapter::MAX_DEVICES {
            return Err(failure(
                ErrorKind::Rejected,
                human_text!("open debugger bound", "열린 디버거 한도에 닿음"),
            ));
        }
        let safe_only = match request.mode {
            Known::Known(device::OpenMode::Normal) => false,
            Known::Known(device::OpenMode::SafeOnly) => true,
            _ => {
                return Err(unsupported(human_text!(
                    "unknown open mode",
                    "모르는 열기 모드"
                )));
            }
        };
        let (route, config) = target::open(request, &self.decl)?;
        if let Some(path) = &config.symbols {
            if !self.decl.groups.iter().any(|g| g.as_str() == "symbols") {
                return Err(failure(
                    ErrorKind::Rejected,
                    human_text!(
                        "symbols group is not declared",
                        "`symbols` 그룹이 선언되지 않음"
                    ),
                ));
            }
            self.files
                .member_paired(path)
                .map_err(|e| failure(ErrorKind::Rejected, e))?;
        } else if self.decl.groups.iter().any(|g| g.as_str() == "symbols") {
            return Err(failure(
                ErrorKind::Rejected,
                human_text!(
                    "declared symbols group requires a selected ELF file",
                    "선언된 `symbols` 그룹에는 고른 ELF 파일이 필요하다"
                ),
            ));
        }
        let layout = if let Some(path) = &config.layout_file {
            let input = self
                .files
                .member_paired(path)
                .map_err(|e| failure(ErrorKind::Rejected, e))?;
            crate::layout::Layout::read_paired(&input.bytes)
                .map_err(|e| failure(ErrorKind::Rejected, e))?
        } else {
            crate::layout::Layout::default()
        };
        let ratings = device::ratings_to_wire(&[]).map_err(|e| {
            failure(
                ErrorKind::Io,
                kept_debug(
                    format!("ratings: {e:?}"),
                    format!("정격을 쓰지 못함: {}", e.message_in(Language::Korean)),
                ),
            )
        })?;
        let id = format!("d{}", self.next);
        let next = self.next.checked_add(1).ok_or_else(|| {
            failure(
                ErrorKind::Rejected,
                human_text!("device serial exhausted", "장비 일련번호가 다 떨어짐"),
            )
        })?;
        let (channel, tunnel): (Box<dyn Channel>, _) = match route {
            Route::Tcp(address) => (
                hbs_transport::open(address, hbs_transport::ChannelSettings::Tcp, end).map_err(
                    |e| {
                        failure(
                            ErrorKind::Io,
                            kept_debug(
                                format!("open RSP: {e:?}"),
                                format!("RSP 연결을 열지 못함: {}", transport_korean(&e)),
                            ),
                        )
                    },
                )?,
                None,
            ),
            Route::Tunnel(address) => {
                let output = self.output.clone().ok_or_else(|| {
                    failure(
                        ErrorKind::Io,
                        human_text!("missing tunnel sender", "터널 송신자 없음"),
                    )
                })?;
                let mut tunnels = self.control.tunnels()?;
                if tunnels.iter().any(|(held, _)| held == &address) {
                    return Err(failure(
                        ErrorKind::Rejected,
                        human_text!("tunnel is already open", "터널이 이미 열려 있음"),
                    ));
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
    fn call(&mut self, call: &device::Invoke, end: Instant) -> Result<CallOutput, Fault> {
        endpoint(&call.endpoint, call.channel.as_deref())?;
        let opened = self
            .devices
            .get_mut(&call.device)
            .ok_or_else(unknown_handle)?;
        if opened.safe_only && call.verb != "state" {
            return Err(failure(
                ErrorKind::Rejected,
                human_text!(
                    "safe-only debugger permits only the declared confirmation reading",
                    "안전 전용 디버거는 선언된 확인 읽기만 허용한다"
                ),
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
                let sender = self.output.as_ref().ok_or_else(missing_event_sender)?;
                let verb = &call.verb;
                let received = hex(&bytes);
                sender.try_send(hbs_adapter::DriverOutput::Log(log(
                    device::LogLevel::Error,
                    human_text!(
                        "RSP refusal of {verb}: received_hex={received}",
                        "RSP 스텁의 거절 · `{verb}`: received_hex={received}"
                    ),
                )))?;
                Ok(CallOutput {
                    outcome: device::Outcome::Rejected,
                    values: Vec::new(),
                })
            }
        }
    }
    fn subscribe_stream(
        &mut self,
        request: &device::Subscribe,
        sub: &str,
        end: Instant,
    ) -> Result<(), Fault> {
        endpoint(&request.endpoint, request.channel.as_deref())?;
        if request.stream != "halted" {
            return Err(unsupported(human_text!(
                "undeclared debugger event",
                "선언되지 않은 디버거 사건"
            )));
        }
        let o = self
            .devices
            .get_mut(&request.device)
            .ok_or_else(unknown_handle)?;
        if o.safe_only || o.subscriptions.len() >= hbs_adapter::MAX_STREAMS {
            return Err(failure(
                ErrorKind::Rejected,
                human_text!(
                    "debugger event subscription refused",
                    "디버거 사건 구독 거부"
                ),
            ));
        }
        o.session.negotiate_stop_reasons(end).map_err(remote)?;
        o.subscriptions.push(sub.into());
        Ok(())
    }
    fn close_device(&mut self, id: &str) -> Result<(), Fault> {
        let opened = self.devices.get_mut(id).ok_or_else(unknown_handle)?;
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
        self.open_device(request, end).map_err(Fault::wire)
    }
    fn declares_safe_read(&self, call: &device::Invoke) -> bool {
        self.opened(&call.device).is_ok()
            && endpoint(&call.endpoint, call.channel.as_deref()).is_ok()
            && call.verb == "state"
            && call.args.is_empty()
    }
    fn invoke(&mut self, call: &device::Invoke, end: Instant) -> Result<CallOutput, DeviceError> {
        self.call(call, end).map_err(Fault::wire)
    }
    fn validate_safe_plan(&self, plan: &device::SafePlan) -> Result<(), DeviceError> {
        self.opened(&plan.device).map_err(Fault::wire)?;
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
        let result = (|| -> Result<(), Fault> {
            validate_item(item)?;
            let o = self.devices.get_mut(device).ok_or_else(unknown_handle)?;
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
                let why = safe_reason(&e);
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
        self.subscribe_stream(request, sub, end)
            .map_err(Fault::wire)
    }
    fn close(&mut self, id: &str) -> Result<(), DeviceError> {
        self.close_device(id).map_err(Fault::wire)
    }
}
fn announce(opened: &Opened, stop: &Stopped, sender: Option<&OutputSender>) -> Result<(), Fault> {
    if opened.subscriptions.is_empty() || !matches!(stop, Stopped::Signal(_)) {
        return Ok(());
    }
    let sender = sender.ok_or_else(missing_event_sender)?;
    let arrived = hbs_adapter::stamp().map_err(|e| {
        failure(
            ErrorKind::Io,
            kept_debug(format!("adapter clock: {e:?}"), clock_korean(&e)),
        )
    })?;
    let reason = if opened.session.stopped_at_breakpoint() {
        "breakpoint"
    } else {
        "unknown"
    };
    let reading = |v: &Value| {
        device::data_to_wire(v).map_err(|e| {
            failure(
                ErrorKind::Io,
                kept_debug(
                    format!("stop response: {e:?}"),
                    format!(
                        "정지 응답 값을 쓰지 못함: {}",
                        e.message_in(Language::Korean)
                    ),
                ),
            )
        })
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
                    human_text!("invalid breakpoint address", "중단점 주소가 올바르지 않음"),
                )));
            };
            let (mechanism, kind) = o.layout.breakpoint.ok_or_else(|| {
                unsupported(human_text!(
                    "target breakpoint mechanism and size are undeclared",
                    "타깃의 중단점 방식과 크기가 선언되지 않음"
                ))
            })?;
            o.session
                .breakpoint(call.verb == "break_set", mechanism == 1, address, kind, end)
                .map_err(call_failure)?;
        }
        "write8" | "write16" | "write32" | "write64" | "write_reg" => {
            let big = || o.config.big.ok_or_else(byte_order_undeclared);
            let location = if call.verb == "write_reg" {
                target::names(call, &["name", "value"])?;
                let Value::Text(name) = target::arg(call, "name", ValueType::Text)? else {
                    return Err(invalid_register_name());
                };
                o.layout.register_word(&name, big()?).ok_or_else(|| {
                    failure(
                        ErrorKind::Rejected,
                        human_text!(
                            "not a declared writable data register",
                            "쓰기 허용으로 선언된 자료 레지스터가 아님"
                        ),
                    )
                })?
            } else {
                target::names(call, &["addr", "value"])?;
                let Value::Address(address) = target::arg(call, "addr", ValueType::Address)? else {
                    return Err(Failure::Device(failure(
                        ErrorKind::Rejected,
                        human_text!("invalid scalar address", "스칼라 주소가 올바르지 않음"),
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
                            human_text!(
                                "scalar write is outside declared target data",
                                "스칼라 쓰기가 선언된 타깃 자료 구간 밖"
                            ),
                        )
                    })?
            };
            let Value::Int(value) = target::arg(call, "value", ValueType::Int)? else {
                return Err(Failure::Device(failure(
                    ErrorKind::Rejected,
                    human_text!("invalid scalar value", "스칼라 값이 올바르지 않음"),
                )));
            };
            o.session
                .write_scalar(
                    location,
                    u64::try_from(value).map_err(|_| {
                        failure(
                            ErrorKind::OutOfRange,
                            human_text!(
                                "negative or overflowing scalar",
                                "음수이거나 범위를 넘는 스칼라"
                            ),
                        )
                    })?,
                    end,
                )
                .map_err(call_failure)?;
        }
        "reg" => {
            target::names(call, &["name", "mask"])?;
            let Value::Text(name) = target::arg(call, "name", ValueType::Text)? else {
                return Err(invalid_register_name());
            };
            let r = o
                .layout
                .registers()
                .iter()
                .find(|r| r.name == name)
                .ok_or_else(|| {
                    unsupported(human_text!(
                        "register has no declared number and width",
                        "레지스터의 번호와 폭이 선언되지 않음"
                    ))
                })?;
            let mask = if call.args.iter().any(|(n, _)| n == "mask") {
                let Value::Int(n) = target::arg(call, "mask", ValueType::Int)? else {
                    return Err(Failure::Device(failure(
                        ErrorKind::Rejected,
                        human_text!("invalid register mask", "레지스터 마스크가 올바르지 않음"),
                    )));
                };
                u64::try_from(n).map_err(|_| {
                    failure(
                        ErrorKind::OutOfRange,
                        human_text!("register mask", "레지스터 마스크"),
                    )
                })?
            } else {
                u64::MAX
            };
            let big = o.config.big.ok_or_else(byte_order_undeclared)?;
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
                return Err(invalid_reset_mode());
            };
            let server = o.layout.reset.ok_or_else(|| {
                unsupported(human_text!(
                    "no dedicated target reset declaration",
                    "전용 타깃 리셋 선언 없음"
                ))
            })?;
            let reset = match (server, mode.as_str()) {
                (Server::JLink, _) => Reset::TargetHalt,
                (Server::PyOcd, "run") => Reset::PyOcdRun,
                (Server::OpenOcd, "run") => Reset::OpenOcdRun,
                (_, "halt") => Reset::Halt,
                _ => return Err(invalid_reset_mode()),
            };
            let console = o.session.reset(reset, end).map_err(call_failure)?;
            for bytes in console {
                let line = log(
                    device::LogLevel::Info,
                    kept_debug(
                        format!("RSP console: {bytes:02x?}"),
                        format!("RSP 콘솔 출력 바이트: {}", hex(&bytes)),
                    ),
                );
                sender
                    .ok_or_else(|| {
                        failure(
                            ErrorKind::Io,
                            human_text!("missing diagnostic sender", "진단 송신자 없음"),
                        )
                    })?
                    .try_send(hbs_adapter::DriverOutput::Log(line))?;
            }
            if mode.as_str() == "halt" || server == Server::JLink {
                let stop = o.session.query_stop(end).map_err(call_failure)?;
                if !matches!(stop, Stopped::Signal(_)) {
                    return Err(Failure::Device(failure(
                        ErrorKind::OutcomeUnknown,
                        human_text!(
                            "reset has no confirmed stopped target",
                            "리셋 뒤 타깃의 정지를 확인하지 못함"
                        ),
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
                    human_text!(
                        "invalid wait_halt duration",
                        "`wait_halt` 기다림 시간이 올바르지 않음"
                    ),
                )));
            };
            let duration = duration.to_nanos().map_err(|e| {
                failure(
                    ErrorKind::OutOfRange,
                    kept_debug(
                        format!("wait duration: {e:?}"),
                        "기다림 시간을 나노초로 바꾸지 못함".to_owned(),
                    ),
                )
            })?;
            let end = Instant::now()
                .checked_add(Duration::from_nanos(duration.0))
                .map_or(end, |at| at.min(end));
            let observed = o.session.wait_for_stop(end).map_err(call_failure)?;
            if !matches!(observed, Stopped::Signal(_)) {
                return Err(Failure::Device(failure(
                    ErrorKind::OutcomeUnknown,
                    kept_debug(
                        format!("target exited: {observed:?}"),
                        format!("타깃이 끝남: {}", stopped_korean(&observed)),
                    ),
                )));
            }
            announce(o, &observed, sender)?;
        }
        "read8" | "read16" | "read32" | "read64" => {
            target::names(call, &["addr", "mask"])?;
            let Value::Address(addr) = target::arg(call, "addr", ValueType::Address)? else {
                return Err(Failure::Device(failure(
                    ErrorKind::Rejected,
                    human_text!("invalid address", "주소가 올바르지 않음"),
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
                        human_text!("invalid mask", "마스크가 올바르지 않음"),
                    )));
                };
                u64::try_from(n).ok().filter(|n| *n <= max).ok_or_else(|| {
                    failure(
                        ErrorKind::OutOfRange,
                        human_text!("mask outside reading width", "마스크가 읽기 폭 밖"),
                    )
                })?
            } else {
                max
            };
            let big = if width == 1 {
                false
            } else {
                o.config.big.ok_or_else(byte_order_undeclared)?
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
                    human_text!("invalid symbol name", "심벌 이름이 올바르지 않음"),
                )));
            };
            let path = o.config.symbols.as_ref().ok_or_else(|| {
                unsupported(human_text!(
                    "no selected symbol file",
                    "고른 심벌 파일 없음"
                ))
            })?;
            let input = files
                .member_paired(path)
                .map_err(|e| failure(ErrorKind::Rejected, e))?;
            let object = hbs_files::elf_object(&input.bytes, &name)
                .map_err(|e| {
                    failure(
                        ErrorKind::Rejected,
                        kept_debug(
                            format!("ELF object: {e:?}"),
                            format!("ELF 객체를 읽지 못함: {}", image_korean(&e)),
                        ),
                    )
                })?
                .ok_or_else(|| {
                    failure(
                        ErrorKind::Rejected,
                        human_text!(
                            "no global object with this name",
                            "이 이름의 전역 객체 없음"
                        ),
                    )
                })?;
            if o.config.big != Some(object.big_endian) || o.config.machine != Some(object.machine) {
                return Err(Failure::Device(failure(
                    ErrorKind::Rejected,
                    human_text!(
                        "symbol file differs from the declared target",
                        "심벌 파일이 선언된 타깃과 다름"
                    ),
                )));
            }
            let width = usize::try_from(object.size).map_err(|_| {
                failure(
                    ErrorKind::OutOfRange,
                    human_text!("object width", "객체 폭"),
                )
            })?;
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
            let verb = &call.verb;
            return Err(Failure::Device(unsupported(human_text!(
                "no declared target-specific implementation for {verb}",
                "`{verb}`에 대한 선언된 타깃별 구현 없음"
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
            artifact_dir: None,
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

    /// A backend of the hand RSP pack (`fixtures/s5/debugger/native-rsp`) in a scratch folder,
    /// with one device `d1` over a silent fake channel: its target state is unknown, its layout
    /// declares nothing, and every read ends at once with the fake's timeout.
    fn silent_backend(prefix: &str) -> (Backend, std::path::PathBuf) {
        let scratch = hbs_testkit::scratch_dir(prefix);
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
        backend.devices.insert(
            "d1".into(),
            Opened {
                session: Session::new(Box::new(Fake(Arc::default()))),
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
        (backend, scratch)
    }
    fn invoke_of(verb: &str, args: &[(&str, Value)]) -> device::Invoke {
        device::Invoke {
            device: "d1".into(),
            endpoint: "ep1".into(),
            call: "c1".into(),
            verb: verb.into(),
            channel: Some("ep1".into()),
            args: args
                .iter()
                .map(|(name, value)| {
                    let value = device::value_to_wire(value).unwrap();
                    ((*name).to_owned(), value.into())
                })
                .collect(),
            deadline_ms: 400,
            artifact_dir: None,
        }
    }
    fn open_of(driver: &str, address: &str, mode: Known<device::OpenMode>) -> device::DeviceOpen {
        device::DeviceOpen {
            instance: "EXAMPLE0001".into(),
            driver: driver.into(),
            address: address.into(),
            unit: None,
            settings: device::settings_to_wire(&[]).unwrap(),
            target: None,
            mode,
            deadline_ms: 400,
        }
    }
    /// The words of a failure this driver made, checked: its Korean half has no English prose.
    fn paired(fault: &Fault) -> &LocalizedText {
        let Fault::Driver { text, .. } = fault else {
            panic!("a failure of another crate where this driver words it: {fault:?}");
        };
        assert_eq!(
            crate::fault::english_prose(&text.korean),
            None,
            "English prose in the Korean of {:?}",
            text.english
        );
        text
    }

    /// UXR-L1 (`ux.md` 13.1): the failures of the backend's real paths (refused opens, refused
    /// and failed calls, a refused subscription and close, the control's refusals) carry a
    /// Korean text without English prose, and the English half that goes on the wire as
    /// `detail` keeps the bytes it had. Catches a Korean template reverted to the English
    /// sentence (or English prose written into it), a changed English text, and a boundary
    /// that sends the Korean half or drops the detail.
    #[test]
    fn the_backend_failures_are_paired_and_send_their_english_unchanged() {
        let end = Instant::now() + Duration::from_secs(3);
        let (mut backend, scratch) = silent_backend("debugger-words");
        let mut wrong = backend.decl.clone();
        wrong.transports.clear();
        let refusal = Backend::new(Files::read(&scratch).unwrap(), wrong)
            .err()
            .unwrap();
        assert_eq!(crate::fault::english_prose(&refusal.korean), None);
        assert_eq!(
            wire_text(refusal),
            "native debugger requires debugger@1, TCP and implemented capability declarations"
        );
        let normal = || Known::Known(device::OpenMode::Normal);
        let cases: Vec<(Fault, &str)> = vec![
            (
                backend
                    .open_device(
                        &open_of("example.other", "tcp:192.0.2.1:3333", normal()),
                        end,
                    )
                    .unwrap_err(),
                "invalid debugger instance or unit",
            ),
            (
                backend
                    .open_device(&open_of("example.rsp", "EXAMPLE", normal()), end)
                    .unwrap_err(),
                "address has no transport",
            ),
            (
                backend
                    .open_device(&open_of("example.rsp", "serial:COM1", normal()), end)
                    .unwrap_err(),
                "RSP requires the declared TCP transport",
            ),
            (
                backend
                    .open_device(&open_of("example.rsp", "tcp:localhost:3333", normal()), end)
                    .unwrap_err(),
                "address: HostName",
            ),
            (
                backend
                    .open_device(
                        &open_of(
                            "example.rsp",
                            "tcp:192.0.2.1:3333",
                            Known::Unrecognized("EXAMPLE".into()),
                        ),
                        end,
                    )
                    .unwrap_err(),
                "unknown open mode",
            ),
            (
                backend
                    .call(
                        &device::Invoke {
                            device: "d9".into(),
                            ..invoke_of("state", &[])
                        },
                        end,
                    )
                    .unwrap_err(),
                "unknown debugger handle",
            ),
            (
                backend
                    .call(
                        &invoke_of("read8", &[("addr", Value::Address(0x1000))]),
                        end,
                    )
                    .unwrap_err(),
                "RSP: State",
            ),
            (
                backend
                    .call(
                        &invoke_of("read16", &[("addr", Value::Address(0x1000))]),
                        end,
                    )
                    .unwrap_err(),
                "target byte order is undeclared",
            ),
            (
                backend
                    .call(
                        &invoke_of(
                            "write8",
                            &[("addr", Value::Address(0x1000)), ("value", Value::Int(1))],
                        ),
                        end,
                    )
                    .unwrap_err(),
                "scalar write is outside declared target data",
            ),
            (
                backend
                    .call(
                        &invoke_of("reg", &[("name", Value::Text("pc".into()))]),
                        end,
                    )
                    .unwrap_err(),
                "register has no declared number and width",
            ),
            (
                backend
                    .call(
                        &invoke_of("break_set", &[("addr", Value::Address(0x1000))]),
                        end,
                    )
                    .unwrap_err(),
                "target breakpoint mechanism and size are undeclared",
            ),
            (
                backend
                    .call(
                        &invoke_of(
                            "reset",
                            &[("mode", Value::Word(Name::new("halt").unwrap()))],
                        ),
                        end,
                    )
                    .unwrap_err(),
                "no dedicated target reset declaration",
            ),
            (
                backend
                    .call(
                        &invoke_of("var", &[("name", Value::Text("state".into()))]),
                        end,
                    )
                    .unwrap_err(),
                "no selected symbol file",
            ),
            (
                backend
                    .call(&invoke_of("frobnicate", &[]), end)
                    .unwrap_err(),
                "no declared target-specific implementation for frobnicate",
            ),
            (
                backend
                    .subscribe_stream(
                        &device::Subscribe {
                            device: "d1".into(),
                            endpoint: "ep1".into(),
                            stream: "EXAMPLE".into(),
                            channel: None,
                            credit: 1,
                        },
                        "s1",
                        end,
                    )
                    .unwrap_err(),
                "undeclared debugger event",
            ),
            (
                backend.close_device("d9").unwrap_err(),
                "unknown debugger handle",
            ),
            (
                backend
                    .control
                    .read_tunnel(
                        &device::TunnelRead {
                            tunnel: device::TunnelAddress::parse("tunnel:conformance").unwrap(),
                            bytes: vec![b'+'],
                        },
                        end,
                    )
                    .unwrap_err(),
                "unknown tunnel",
            ),
        ];
        for (fault, english) in cases {
            assert_eq!(paired(&fault).english, english);
            assert_eq!(fault.clone().wire().detail.as_deref(), Some(english));
        }
        // A request the silent stub never answers: the session's transport failure. The call's
        // exchange ends at once (its deadline is the answer margin away), so the session reads
        // once and does not wait.
        let lost = backend
            .call(
                &invoke_of("connect", &[]),
                Instant::now() + Duration::from_millis(100),
            )
            .unwrap_err();
        assert_eq!(lost.kind(), ErrorKind::OutcomeUnknown);
        assert!(paired(&lost).english.starts_with("RSP: Transport("));
        // The safe-only refusal.
        backend.devices.get_mut("d1").unwrap().safe_only = true;
        let safe_only = backend.call(&invoke_of("halt", &[]), end).unwrap_err();
        assert_eq!(
            paired(&safe_only).english,
            "safe-only debugger permits only the declared confirmation reading"
        );
        for (refused, english) in [
            (
                backend.control.kick("d1", end).unwrap_err(),
                "no debugger watchdog is declared",
            ),
            (
                backend.control.health("d1", end).map(|_| ()).unwrap_err(),
                "no independent debugger health reply is declared",
            ),
        ] {
            assert_eq!(refused.detail.as_deref(), Some(english));
        }
        drop(backend);
        std::fs::remove_dir_all(scratch).unwrap();
    }

    /// UXR-L1: the reason of a failed safety item keeps the `Debug` form of the wire error in
    /// English and says the same in Korean words, also for a refusal `hbs_adapter` worded
    /// (whose words stand after the raw marker). Catches a reason whose English bytes changed
    /// and a Korean reason that is the `Debug` form or English prose.
    #[test]
    fn a_safety_reason_keeps_its_english_and_is_worded_in_korean() {
        let end = Instant::now() + Duration::from_secs(3);
        let (mut backend, scratch) = silent_backend("debugger-reason");
        let item = |target: &str| device::SafePlanEntry {
            endpoint: "ep1".into(),
            channel: "ep1".into(),
            target: target.into(),
            delay_ms: 0,
            grace_ms: 0,
            session_id: None,
        };
        let SafeItemOutcome::NotCommanded(reason) = backend.safe_item("d9", &item("halt"), end)
        else {
            panic!("an unknown handle commands nothing");
        };
        assert_eq!(
            reason.detail.as_deref(),
            Some(
                "DeviceError { kind: Rejected, detail: Some(\"unknown debugger handle\"), received: None }"
            )
        );
        let failures = [
            unknown_handle(),
            backend
                .call(
                    &invoke_of("read8", &[("addr", Value::Address(0x1000))]),
                    end,
                )
                .unwrap_err(),
            remote(Error::Partial {
                bytes: b"$T05".to_vec(),
                cause: Box::new(Error::Transport(TransportError {
                    kind: TransportErrorKind::Closed,
                    operation: "fake read",
                    transferred: 0,
                    header_sent: false,
                })),
            }),
            Fault::from(validate_item(&item("EXAMPLE")).unwrap_err()),
        ];
        for fault in &failures {
            let described = fault.described();
            assert_eq!(described.english, format!("{:?}", fault.clone().wire()));
            assert_eq!(
                crate::fault::english_prose(&described.korean),
                None,
                "{}",
                described.english
            );
            assert!(
                !described.korean.contains("DeviceError"),
                "{}",
                described.korean
            );
        }
        drop(backend);
        std::fs::remove_dir_all(scratch).unwrap();
    }

    /// UXR-L1: every RSP session failure keeps its English `RSP: {error:?}` and is worded in
    /// Korean; received bytes are named in hexadecimal and a transport's own text stands after
    /// the raw marker. Catches a variant whose Korean is its `Debug` name or English prose, and
    /// a failure that loses its received bytes.
    #[test]
    fn each_rsp_session_failure_is_worded_in_korean() {
        let transport = |kind| TransportError {
            kind,
            operation: "tcp read",
            transferred: 3,
            header_sent: true,
        };
        let failures = [
            Error::Transport(transport(TransportErrorKind::Timeout)),
            Error::Transport(transport(TransportErrorKind::Io {
                code: Some(10054),
                detail: "EXAMPLE system text".into(),
            })),
            Error::Frame(hbs_driver_gdb::FrameError::UnexpectedByte(b'$')),
            Error::Frame(hbs_driver_gdb::FrameError::UnsupportedRunLength),
            Error::Received(b"$S05#00".to_vec()),
            Error::Partial {
                bytes: b"$T05".to_vec(),
                cause: Box::new(Error::Cancelled),
            },
            Error::Rejected(vec![b'-']),
            Error::Answered(b"E01".to_vec()),
            Error::CancelledUnsent,
            Error::Unsupported,
            Error::Unknown,
            Error::Disconnected,
            Error::Width,
            Error::Address,
            Error::State,
            Error::Cancelled,
        ];
        for error in failures {
            let english = format!("RSP: {error:?}");
            let bytes = match &error {
                Error::Received(b) | Error::Rejected(b) | Error::Answered(b) => Some(b.clone()),
                Error::Partial { bytes, .. } => Some(bytes.clone()),
                _ => None,
            };
            let fault = remote(error);
            let text = paired(&fault);
            assert_eq!(text.english, english);
            if let Some(bytes) = &bytes {
                assert!(text.korean.contains(&hex(bytes)), "{}", text.korean);
            }
            assert_eq!(fault.wire().received, bytes);
        }
    }
}
