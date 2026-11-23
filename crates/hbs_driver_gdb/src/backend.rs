//! Each opened debugger owns one RSP session. Control can cancel an active read
//! without acquiring the IO worker's session or writing a competing request.
use crate::target::{self, Target};
use hbs_adapter::{
    CallOutput, Device, DeviceControl, DeviceError, OutputSender, ReturnedValue, SafeItemOutcome,
};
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

pub fn failure(kind: ErrorKind, detail: impl Into<String>) -> DeviceError {
    DeviceError {
        kind,
        detail: Some(detail.into()),
        received: None,
    }
}
pub fn unsupported(detail: impl Into<String>) -> DeviceError {
    failure(ErrorKind::Unsupported, detail)
}
fn remote(error: Error) -> DeviceError {
    let mut detail = failure(
        match &error {
            Error::Unsupported => ErrorKind::Unsupported,
            Error::Address | Error::Width => ErrorKind::OutOfRange,
            Error::Rejected(_) | Error::State | Error::Disconnected => ErrorKind::Rejected,
            _ => ErrorKind::OutcomeUnknown,
        },
        format!("RSP: {error:?}"),
    );
    if let Error::Received(bytes) | Error::Rejected(bytes) | Error::Partial { bytes, .. } = error {
        detail.received = Some(bytes);
    }
    detail
}
#[derive(Default)]
struct Control {
    active: Mutex<Option<(String, Arc<AtomicBool>)>>,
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
    fn tunnel_read(&self, _: &device::TunnelRead, _: Instant) -> Result<(), DeviceError> {
        Err(unsupported("RSP adapter uses a declared TCP channel"))
    }
}
struct Opened {
    session: Session,
    config: Target,
    layout: crate::layout::Layout,
    subscriptions: Vec<String>,
    safe_only: bool,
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
fn endpoint(endpoint: &str, channel: Option<&str>) -> Result<(), DeviceError> {
    if endpoint != "ep1" || channel.is_some_and(|c| c != "ep1") {
        return Err(failure(
            ErrorKind::Rejected,
            "unknown debugger endpoint or channel",
        ));
    }
    Ok(())
}
fn validate_item(item: &device::SafePlanEntry) -> Result<(), DeviceError> {
    endpoint(&item.endpoint, Some(&item.channel))?;
    if !matches!(item.target.as_str(), "halt" | "disconnect") {
        return Err(failure(
            ErrorKind::Rejected,
            "verb outside debugger@1 safety positions",
        ));
    }
    Ok(())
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
        let (address, config) = target::open(request, &self.decl)?;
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
        let channel = hbs_transport::open(address, hbs_transport::ChannelSettings::Tcp, end)
            .map_err(|e| failure(ErrorKind::Io, format!("open RSP: {e:?}")))?;
        self.devices.insert(
            id.clone(),
            Opened {
                session: Session::new(channel),
                config,
                layout,
                safe_only,
                subscriptions: Vec::new(),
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
        let answer = perform(&self.files, opened, call, end, self.output.as_ref());
        opened.session.cancellation(None);
        self.control.end()?;
        answer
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
        let result = (|| {
            validate_item(item)?;
            let o = self
                .devices
                .get_mut(device)
                .ok_or_else(|| failure(ErrorKind::Rejected, "unknown debugger handle"))?;
            let r = if item.target == "halt" {
                let before = o.session.issued_halts();
                let result = o.session.halt(end).map(|_| ());
                sent = o.session.issued_halts() != before;
                result
            } else {
                let before = o.session.issued_detaches();
                let result = o.session.detach(end);
                sent = o.session.issued_detaches() != before;
                result
            };
            r.map_err(remote)
        })();
        match result {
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
        _end: Instant,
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
        o.subscriptions.push(sub.into());
        Ok(())
    }
    fn close(&mut self, id: &str) -> Result<(), DeviceError> {
        let opened = self
            .devices
            .get_mut(id)
            .ok_or_else(|| failure(ErrorKind::Rejected, "unknown debugger handle"))?;
        opened.session.close().map_err(remote)?;
        self.devices.remove(id);
        Ok(())
    }
}
fn word(word: &str) -> Result<Value, DeviceError> {
    Name::new(word)
        .map(Value::Word)
        .ok_or_else(|| failure(ErrorKind::Io, "invalid debugger enumeration"))
}
fn returned(name: &str, value: Value, origin: Origin) -> Result<ReturnedValue, DeviceError> {
    Ok(ReturnedValue {
        name: name.into(),
        value: device::value_to_wire(&value)
            .map_err(|e| failure(ErrorKind::Io, format!("debugger output: {e:?}")))?,
        origin,
    })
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
) -> Result<CallOutput, DeviceError> {
    let mut values = Vec::new();
    match call.verb.as_str() {
        "state" => {
            target::names(call, &[])?;
            let last = o.session.state();
            let state = if last == State::Disconnected {
                "disconnected"
            } else {
                let observed = o.session.poll_stop(end).map_err(remote)?;
                if last == State::RunningUnconfirmed
                    && let Some(stop) = observed.as_ref()
                {
                    announce(o, stop, sender)?;
                }
                match o.session.state() {
                    State::Halted => "halted",
                    State::Disconnected => "disconnected",
                    _ => "unknown",
                }
            };
            values.push(returned(
                "state",
                word(state)?,
                if state == "unknown" {
                    Origin::Unknown
                } else {
                    Origin::Measured
                },
            )?);
        }
        "connect" | "halt" | "go" | "step" | "disconnect" => {
            target::names(call, &[])?;
            match call.verb.as_str() {
                "connect" => {
                    o.session.query_stop(end).map_err(remote)?;
                }
                "halt" => {
                    let observed = o.session.halt(end).map_err(remote)?;
                    announce(o, &observed, sender)?;
                }
                "go" | "step" => o.session.resume(call.verb == "step", end).map_err(remote)?,
                _ => o.session.detach(end).map_err(remote)?,
            }
        }
        "break_set" | "break_clear" => {
            target::names(call, &["addr"])?;
            let Value::Address(address) = target::arg(call, "addr", ValueType::Address)? else {
                return Err(failure(ErrorKind::Rejected, "invalid breakpoint address"));
            };
            let (mechanism, kind) = o.layout.breakpoint.ok_or_else(|| {
                unsupported("target breakpoint mechanism and size are undeclared")
            })?;
            o.session
                .breakpoint(call.verb == "break_set", mechanism == 1, address, kind, end)
                .map_err(remote)?;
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
                    return Err(failure(ErrorKind::Rejected, "invalid register name"));
                };
                o.layout.register_word(&name, big()?).ok_or_else(|| {
                    failure(ErrorKind::Rejected, "not a declared writable data register")
                })?
            } else {
                target::names(call, &["addr", "value"])?;
                let Value::Address(address) = target::arg(call, "addr", ValueType::Address)? else {
                    return Err(failure(ErrorKind::Rejected, "invalid scalar address"));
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
                return Err(failure(ErrorKind::Rejected, "invalid scalar value"));
            };
            o.session
                .write_scalar(
                    location,
                    u64::try_from(value).map_err(|_| {
                        failure(ErrorKind::OutOfRange, "negative or overflowing scalar")
                    })?,
                    end,
                )
                .map_err(remote)?;
        }
        "reg" => {
            target::names(call, &["name", "mask"])?;
            let Value::Text(name) = target::arg(call, "name", ValueType::Text)? else {
                return Err(failure(ErrorKind::Rejected, "invalid register name"));
            };
            let r = o
                .layout
                .registers()
                .iter()
                .find(|r| r.name == name)
                .ok_or_else(|| unsupported("register has no declared number and width"))?;
            let mask = if call.args.iter().any(|(n, _)| n == "mask") {
                let Value::Int(n) = target::arg(call, "mask", ValueType::Int)? else {
                    return Err(failure(ErrorKind::Rejected, "invalid register mask"));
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
                .map_err(remote)?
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
                return Err(failure(ErrorKind::Rejected, "invalid reset mode"));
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
                _ => return Err(failure(ErrorKind::Rejected, "invalid reset mode")),
            };
            let console = o.session.reset(reset, end).map_err(remote)?;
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
                let stop = o.session.query_stop(end).map_err(remote)?;
                if !matches!(stop, Stopped::Signal(_)) {
                    return Err(failure(
                        ErrorKind::OutcomeUnknown,
                        "reset has no confirmed stopped target",
                    ));
                }
                if mode.as_str() == "run" {
                    o.session.resume(false, end).map_err(remote)?;
                }
            }
        }
        "wait_halt" => {
            target::names(call, &["timeout"])?;
            let Value::Quantity(duration) =
                target::arg(call, "timeout", ValueType::Quantity(Dimension::Duration))?
            else {
                return Err(failure(ErrorKind::Rejected, "invalid wait_halt duration"));
            };
            let duration = duration
                .to_nanos()
                .map_err(|e| failure(ErrorKind::OutOfRange, format!("wait duration: {e:?}")))?;
            let end = Instant::now()
                .checked_add(Duration::from_nanos(duration.0))
                .map_or(end, |at| at.min(end));
            let observed = o.session.wait_for_stop(end).map_err(remote)?;
            if !matches!(observed, Stopped::Signal(_)) {
                return Err(failure(
                    ErrorKind::OutcomeUnknown,
                    format!("target exited: {observed:?}"),
                ));
            }
            announce(o, &observed, sender)?;
        }
        "read8" | "read16" | "read32" | "read64" => {
            target::names(call, &["addr", "mask"])?;
            let Value::Address(addr) = target::arg(call, "addr", ValueType::Address)? else {
                return Err(failure(ErrorKind::Rejected, "invalid address"));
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
                    return Err(failure(ErrorKind::Rejected, "invalid mask"));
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
                .map_err(remote)?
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
                return Err(failure(ErrorKind::Rejected, "invalid symbol name"));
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
                return Err(failure(
                    ErrorKind::Rejected,
                    "symbol file differs from the declared target",
                ));
            }
            let width = usize::try_from(object.size)
                .map_err(|_| failure(ErrorKind::OutOfRange, "object width"))?;
            let value = o
                .session
                .read_integer(object.address, width, object.big_endian, end)
                .map_err(remote)?;
            values.push(returned(
                "var",
                Value::Int(i128::from(value)),
                Origin::Measured,
            )?);
        }
        _ => {
            return Err(unsupported(format!(
                "no declared target-specific implementation for {}",
                call.verb
            )));
        }
    }
    Ok(CallOutput {
        outcome: device::Outcome::Done,
        values,
    })
}
