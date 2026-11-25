use crate::{
    action::{self, Action, Reply},
    config, format,
    io::{self, Handle, Stream, Work},
    load::Loaded,
};
use hbs_adapter::{
    CallOutput, Device, DeviceControl, DeviceError, OutputSender, ReturnedValue, SafeItemOutcome,
};
use hbs_bench::descriptor::IdentifyDecl;
use hbs_catalog::ReadingClass;
use hbs_schema::{Name, Origin, TreeKind, Value, ValueType};
use hbs_wire::{
    Known,
    device::{self, ErrorKind, Outcome},
};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

struct Opened {
    handle: Arc<Handle>,
    target: Vec<(Name, Value)>,
    unit: Option<u8>,
}
struct Control {
    loaded: Arc<Loaded>,
    devices: Mutex<BTreeMap<String, Arc<Opened>>>,
}
impl Control {
    fn get(&self, device: &str) -> Result<Arc<Opened>, DeviceError> {
        self.devices
            .lock()
            .map_err(|_| io::error(ErrorKind::Io, "device index poisoned"))?
            .get(device)
            .cloned()
            .ok_or_else(|| io::rejected("unknown device"))
    }
}
impl DeviceControl for Control {
    fn cancel(&self, call: &str) -> Result<(), DeviceError> {
        let devices = self
            .devices
            .lock()
            .map_err(|_| io::error(ErrorKind::Io, "device index poisoned"))?
            .values()
            .cloned()
            .collect::<Vec<_>>();
        for device in devices {
            device.handle.cancel(call)?;
        }
        Ok(())
    }
    fn kick(&self, device: &str, deadline: Instant) -> Result<(), DeviceError> {
        let opened = self.get(device)?;
        let template = self
            .loaded
            .descriptor
            .kick
            .as_ref()
            .ok_or_else(|| io::error(ErrorKind::Unsupported, "kick is not declared"))?;
        let bytes = action::bytes(&self.loaded, template, &opened.target, opened.unit)
            .map_err(io::rejected)?;
        opened
            .handle
            .run(
                Work::Kick(Action {
                    bytes,
                    reply: None,
                    auxiliaries: false,
                }),
                deadline,
                false,
            )
            .map(|_| ())
    }
    fn health(&self, device: &str, deadline: Instant) -> Result<device::HealthDone, DeviceError> {
        let opened = self.get(device)?;
        let health = self
            .loaded
            .descriptor
            .health
            .as_ref()
            .ok_or_else(|| io::error(ErrorKind::Unsupported, "health is not declared"))?;
        let fields = vec![(
            action::name("status").map_err(io::rejected)?,
            ValueType::Enum(
                ["healthy", "unhealthy"]
                    .into_iter()
                    .map(action::name)
                    .collect::<Result<_, _>>()
                    .map_err(io::rejected)?,
            ),
        )];
        let action = action::exchange(
            &self.loaded,
            &health.exchange,
            &opened.target,
            fields,
            opened.unit,
            Origin::Acknowledged,
        )
        .map_err(io::rejected)?;
        let (status, detail) = match opened.handle.run(Work::Exchange(action), deadline, false) {
            Ok(answer) => {
                let word = answer
                    .values
                    .iter()
                    .find(|(name, _)| name.as_str() == "status")
                    .and_then(|(_, value)| {
                        if let Value::Word(word) = value {
                            Some(word.as_str())
                        } else {
                            None
                        }
                    });
                let status = match word {
                    Some("healthy") => device::HealthStatus::Healthy,
                    Some("unhealthy") => device::HealthStatus::Unhealthy,
                    _ => device::HealthStatus::Unknown,
                };
                (status, format!("received_hex={}", format::hex(&answer.raw)))
            }
            Err(error) => (
                device::HealthStatus::Unknown,
                format!(
                    "{:?}; received_hex={}",
                    error.detail,
                    format::hex(error.received.as_deref().unwrap_or(&[]))
                ),
            ),
        };
        Ok(device::HealthDone {
            status: Known::Known(status),
            detail: Some(detail),
        })
    }
    fn tunnel_read(
        &self,
        input: &device::TunnelRead,
        deadline: Instant,
    ) -> Result<(), DeviceError> {
        let devices = self
            .devices
            .lock()
            .map_err(|_| io::error(ErrorKind::Io, "device index poisoned"))?;
        let peer = devices
            .values()
            .filter_map(|opened| opened.handle.tunnel.as_ref())
            .find(|(address, _)| address == &input.tunnel)
            .map(|(_, peer)| Arc::clone(peer))
            .ok_or_else(|| io::rejected("unknown tunnel"))?;
        drop(devices);
        peer.lock()
            .map_err(|_| io::error(ErrorKind::Io, "tunnel lock poisoned"))?
            .input(&input.bytes, deadline)
            .map_err(|e| io::transport(e, false, Vec::new()))
    }
}

pub struct Driver {
    loaded: Arc<Loaded>,
    control: Arc<Control>,
    output: Option<OutputSender>,
    next_device: u64,
}
impl Driver {
    pub fn new(loaded: Arc<Loaded>) -> Self {
        Self {
            control: Arc::new(Control {
                loaded: Arc::clone(&loaded),
                devices: Mutex::new(BTreeMap::new()),
            }),
            loaded,
            output: None,
            next_device: 1,
        }
    }
}
impl Device for Driver {
    fn discover(
        &self,
        query: &device::DiscoveryQuery,
        deadline: Instant,
    ) -> Result<device::DiscoveryResult, DeviceError> {
        if query.driver != self.loaded.driver.id.as_str()
            || !self
                .loaded
                .driver
                .transports
                .iter()
                .any(|t| t.as_str() == query.transport)
        {
            return Err(io::rejected(
                "discovery does not name this driver and a declared transport",
            ));
        }
        let transport = match query.transport.as_str() {
            "hid" => hbs_bench::UsbTransport::Hid,
            "serial" => hbs_bench::UsbTransport::Serial,
            _ => {
                return Err(io::error(
                    ErrorKind::Unsupported,
                    "this transport does not offer local enumeration",
                ));
            }
        };
        let rows = hbs_transport::inventory::discover(transport, deadline)
            .map_err(|e| io::error(ErrorKind::Io, format!("{}: {:?}", e.operation, e.kind)))?;
        let candidates = rows
            .candidates
            .into_iter()
            .map(|row| device::DiscoveryCandidate {
                address: row.address.normal_form(),
                hint: device::DiscoveryHint {
                    vendor: row.vendor,
                    model: row.model,
                    serial: row.serial,
                    location: row.location,
                },
            })
            .collect();
        let mut issues = Vec::new();
        for interface in rows.issues {
            for err in interface.errors {
                use device::DiscoveryIssueKind as K;
                use hbs_transport::TransportErrorKind as T;
                let (kind, code, detail) = match err.kind {
                    T::Io {
                        code: Some(code),
                        detail,
                    } => (K::InterfaceOsError, Some(i64::from(code)), detail),
                    T::Io { code: None, detail } => (K::InterfaceProperty, None, detail),
                    T::AddressUnavailable { code, detail } => {
                        (K::InterfaceUnavailable, code.map(i64::from), detail)
                    }
                    _ => return Err(io::error(ErrorKind::Io, "unexpected_interface_error")),
                };
                issues.push(device::DiscoveryIssue {
                    index: Some(interface.index as u64),
                    operation: Some(err.operation.into()),
                    code,
                    detail: Some(detail),
                    ..device::DiscoveryIssue::new(kind)
                });
            }
        }
        Ok(device::DiscoveryResult { candidates, issues })
    }
    fn control(&self) -> Arc<dyn DeviceControl> {
        self.control.clone()
    }
    fn attach(&mut self, output: OutputSender) {
        self.output = Some(output);
    }
    fn open(
        &mut self,
        request: &device::DeviceOpen,
        deadline: Instant,
    ) -> Result<device::DeviceOpened, DeviceError> {
        let config = config::open(request, &self.loaded).map_err(io::rejected)?;
        let output = self
            .output
            .clone()
            .ok_or_else(|| io::error(ErrorKind::Io, "adapter output was not attached"))?;
        {
            let devices = self
                .control
                .devices
                .lock()
                .map_err(|_| io::error(ErrorKind::Io, "device index poisoned"))?;
            if devices.len() >= hbs_adapter::MAX_DEVICES {
                return Err(io::rejected("device bound reached"));
            }
            if let config::Address::Tunnel(tunnel, _) = &config.address
                && devices.values().any(|opened| {
                    opened
                        .handle
                        .tunnel
                        .as_ref()
                        .is_some_and(|(held, _)| held == tunnel)
                })
            {
                return Err(io::rejected("tunnel is already open"));
            }
        }
        // Prepare identification before opening any OS resource; invalid substitutions
        // cannot turn an open into an implicit write or consume a device number.
        let identification = match &self.loaded.descriptor.identify {
            IdentifyDecl::None { .. } => None,
            IdentifyDecl::Query(exchange) => Some(
                action::identify(&self.loaded, exchange, &config.target, config.unit)
                    .map_err(io::rejected)?,
            ),
        };
        let normal_open = self
            .loaded
            .descriptor
            .normal_open
            .as_ref()
            .filter(|_| request.mode == Known::Known(device::OpenMode::Normal))
            .map(|exchange| {
                action::exchange(
                    &self.loaded,
                    exchange,
                    &config.target,
                    Vec::new(),
                    config.unit,
                    Origin::Acknowledged,
                )
            })
            .transpose()
            .map_err(io::rejected)?;
        let output_report = config.address.output_report();
        let (handle, control_lines) = io::start(
            config.address,
            Arc::clone(&self.loaded),
            config.unit,
            config.target.clone(),
            output,
            deadline,
        )?;
        let device = format!("d{}", self.next_device);
        self.next_device = self
            .next_device
            .checked_add(1)
            .ok_or_else(|| io::rejected("device serial exhausted"))?;
        let opened = Arc::new(Opened {
            handle,
            target: config.target,
            unit: config.unit,
        });
        self.control
            .devices
            .lock()
            .map_err(|_| io::error(ErrorKind::Io, "device index poisoned"))?
            .insert(device.clone(), Arc::clone(&opened));
        let mut sent = Vec::new();
        let mut received = None;
        let result = (|| {
            let identity = if let Some(action) = identification {
                let report = match output_report {
                    Some(layout) => Some(
                        layout
                            .output(&action.bytes)
                            .map_err(|e| io::rejected(format!("HID identify request: {e:?}")))?,
                    ),
                    None => None,
                };
                let answer = opened.handle.run(Work::Exchange(action), deadline, false)?;
                // The bytes as written: a Modbus TCP request carries its transaction number.
                sent.push(format::hex(report.as_deref().unwrap_or(&answer.sent)));
                if answer.outcome != Outcome::Done {
                    return Err(DeviceError {
                        received: (!answer.raw.is_empty()).then_some(answer.raw),
                        ..io::rejected("identification was rejected by the device")
                    });
                }
                if !answer.raw.is_empty() {
                    received = Some(vec![format::hex(&answer.raw)]);
                }
                let fields = answer
                    .values
                    .into_iter()
                    .map(|(name, value)| match value {
                        Value::Text(text) => Ok((name.as_str().into(), TreeKind::Text(text))),
                        _ => Err(io::rejected("identity field is not text")),
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                Some(
                    device::settings_to_wire(&fields)
                        .map_err(|e| io::rejected(format!("identity: {e:?}")))?,
                )
            } else {
                None
            };
            if let Some(action) = normal_open {
                let answer = opened
                    .handle
                    .run(Work::Exchange(action), deadline, false)
                    .map_err(|mut failure| {
                        if failure.kind != ErrorKind::NotSent {
                            let cause = failure.detail.take().unwrap_or_default();
                            failure.detail =
                                Some(format!("normal open: bus state unconfirmed; {cause}"));
                        }
                        failure
                    })?;
                sent.push(format::hex(&answer.sent));
                if answer.outcome != Outcome::Done {
                    return Err(DeviceError {
                        received: Some(answer.raw),
                        ..io::rejected("normal open was rejected by the device")
                    });
                }
                received
                    .get_or_insert_with(Vec::new)
                    .push(format::hex(&answer.raw));
            }
            let endpoints = self
                .loaded
                .types
                .iter()
                .enumerate()
                .map(|(index, kind)| {
                    let id = format!("ep{}", index + 1);
                    let channels = match &self.loaded.descriptor.channels {
                        Some(channels) => channels
                            .numbers()
                            .ok_or_else(|| {
                                io::rejected("channel range exceeds the descriptor limit")
                            })?
                            .map(|channel| channel.to_string())
                            .collect(),
                        None => vec![id.clone()],
                    };
                    Ok(device::Endpoint {
                        id,
                        type_id: format!("{}@{}", kind.id.name.as_str(), kind.id.major),
                        groups: self
                            .loaded
                            .driver
                            .groups
                            .iter()
                            .filter(|group| kind.groups.contains(group))
                            .map(|group| group.as_str().into())
                            .collect(),
                        channels,
                        ratings: device::ratings_to_wire(&[])
                            .map_err(|e| io::rejected(format!("ratings: {e:?}")))?,
                    })
                })
                .collect::<Result<Vec<_>, DeviceError>>()?;
            Ok(device::DeviceOpened {
                device: device.clone(),
                identity,
                endpoints,
                sent,
                received,
                control_lines,
            })
        })();
        if result.is_err() {
            self.control
                .devices
                .lock()
                .map_err(|_| io::error(ErrorKind::Io, "device index poisoned"))?
                .remove(&device);
        }
        result
    }
    fn declares_safe_read(&self, call: &device::Invoke) -> bool {
        let Ok(kind) = action::endpoint(&self.loaded, &call.endpoint) else {
            return false;
        };
        self.loaded.descriptor.readings.iter().any(|reading| {
            reading.name.value.as_str() == call.verb
                && kind.verb(&reading.name.value).is_none()
                && kind
                    .reading(&reading.name.value)
                    .is_some_and(|r| r.params.is_empty() && r.class == ReadingClass::Level)
        })
    }
    fn invoke(
        &mut self,
        call: &device::Invoke,
        deadline: Instant,
    ) -> Result<CallOutput, DeviceError> {
        let opened = self.control.get(&call.device)?;
        let action = action::prepare(&self.loaded, call, &opened.target, opened.unit)
            .map_err(io::rejected)?;
        let origin = action
            .reply
            .as_ref()
            .map_or(Origin::Commanded, |reply| reply.origin);
        let answer = opened.handle.run_call(&call.call, action, deadline)?;
        let values = answer
            .values
            .iter()
            .map(|(name, value)| {
                device::value_to_wire(value)
                    .map(|value| ReturnedValue {
                        name: name.as_str().into(),
                        value,
                        origin,
                    })
                    .map_err(|e| io::rejected(format!("returned value: {e:?}")))
            })
            .collect::<Result<_, _>>()?;
        Ok(CallOutput {
            outcome: answer.outcome,
            values,
        })
    }
    fn validate_safe_plan(&self, plan: &device::SafePlan) -> Result<(), DeviceError> {
        let opened = self.control.get(&plan.device)?;
        for item in &plan.plan {
            action::safe(
                &self.loaded,
                item,
                &plan.device,
                &opened.target,
                opened.unit,
            )
            .map_err(io::rejected)?;
        }
        Ok(())
    }
    fn safe_item(
        &mut self,
        device: &str,
        item: &device::SafePlanEntry,
        deadline: Instant,
    ) -> SafeItemOutcome {
        let main_sent = Arc::new(io::SafeWrite::default());
        let result = (|| {
            let opened = self.control.get(device)?;
            let action = action::safe(&self.loaded, item, device, &opened.target, opened.unit)
                .map_err(io::rejected)?;
            opened
                .handle
                .run(Work::Safe(action, Arc::clone(&main_sent)), deadline, true)
        })();
        let reason = match result {
            Ok(answer) if answer.outcome == Outcome::Done => return SafeItemOutcome::Commanded,
            Ok(answer) => device::SafeReason {
                kind: Known::Known(device::SafeReasonKind::DeviceRejected),
                detail: Some(format!(
                    "safe rejected; received_hex={}",
                    format::hex(&answer.raw)
                )),
            },
            Err(error) => device::SafeReason {
                kind: Known::Known(if error.kind == ErrorKind::Rejected {
                    device::SafeReasonKind::Rejected
                } else {
                    device::SafeReasonKind::Io
                }),
                detail: Some(format!("{error:?}")),
            },
        };
        if main_sent.settle() {
            SafeItemOutcome::CommandedWithReason(reason)
        } else {
            SafeItemOutcome::NotCommanded(reason)
        }
    }
    fn subscribe(
        &mut self,
        request: &device::Subscribe,
        subscription: &str,
        deadline: Instant,
    ) -> Result<(), DeviceError> {
        let opened = self.control.get(&request.device)?;
        let kind = action::endpoint(&self.loaded, &request.endpoint).map_err(io::rejected)?;
        action::channel(&self.loaded, &request.endpoint, request.channel.as_deref())
            .map_err(io::rejected)?;
        let name = action::name(&request.stream).map_err(io::rejected)?;
        let reading = if let Some(stream) = kind.stream(&name) {
            action::provided(&self.loaded, stream.group.as_ref()).map_err(io::rejected)?;
            stream
                .records
                .as_ref()
                .and_then(|records| kind.reading(records))
        } else {
            kind.reading(&name)
                .filter(|reading| reading.class == ReadingClass::Event)
        }
        .ok_or_else(|| io::rejected("no declared event fields for this stream"))?;
        action::provided(&self.loaded, reading.group.as_ref()).map_err(io::rejected)?;
        let template = self
            .loaded
            .descriptor
            .streams
            .iter()
            .find(|stream| stream.name.value == name)
            .ok_or_else(|| io::error(ErrorKind::Unsupported, "stream template is absent"))?;
        let values = action::common(&self.loaded, &opened.target, request.channel.as_deref())
            .map_err(io::rejected)?;
        let (start, stop) = match &template.commands {
            Some((start, stop)) => (
                Some(Action {
                    bytes: action::bytes(&self.loaded, start, &values, opened.unit)
                        .map_err(io::rejected)?,
                    reply: None,
                    auxiliaries: false,
                }),
                Some(
                    action::bytes(&self.loaded, stop, &values, opened.unit)
                        .map_err(io::rejected)?,
                ),
            ),
            None => (None, None),
        };
        let stream = Stream {
            id: subscription.into(),
            reply: Reply {
                template: template.reply.clone(),
                fields: reading
                    .fields
                    .iter()
                    .map(|field| (field.name.clone(), field.value_type.clone()))
                    .collect(),
                map: template.map.clone(),
                origin: reading.origin,
            },
            stop,
        };
        opened
            .handle
            .run(Work::Start(start, stream), deadline, false)
            .map(|_| ())
    }
    fn close(&mut self, device: &str) -> Result<(), DeviceError> {
        let opened = self.control.get(device)?;
        opened
            .handle
            .run(Work::Close, Instant::now() + Duration::from_secs(5), true)?;
        self.control
            .devices
            .lock()
            .map_err(|_| io::error(ErrorKind::Io, "device index poisoned"))?
            .remove(device);
        Ok(())
    }
}
