use crate::{
    action::{self, Action, Reply},
    config, format,
    io::{self, Fault, Handle, Stream, Work},
    load::Loaded,
};
use hbs_adapter::{
    CallOutput, Device, DeviceControl, DeviceError, OutputSender, ReturnedValue, SafeItemOutcome,
};
use hbs_bench::descriptor::IdentifyDecl;
use hbs_catalog::ReadingClass;
use hbs_schema::{Name, Origin, TreeKind, Value, ValueType, human_text, language::LocalizedText};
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
fn index_poisoned() -> Fault {
    io::error(
        ErrorKind::Io,
        human_text!("device index poisoned", "장비 목록의 잠금이 훼손됨"),
    )
}

/// The adapter's traits take `DeviceError`; each method below is the trait method's body with
/// the driver's paired failure, converted once at the trait boundary.
impl Control {
    fn get(&self, device: &str) -> Result<Arc<Opened>, Fault> {
        self.devices
            .lock()
            .map_err(|_| index_poisoned())?
            .get(device)
            .cloned()
            .ok_or_else(|| io::rejected(human_text!("unknown device", "모르는 장비")))
    }
    fn cancel_call(&self, call: &str) -> Result<(), Fault> {
        let devices = self
            .devices
            .lock()
            .map_err(|_| index_poisoned())?
            .values()
            .cloned()
            .collect::<Vec<_>>();
        for device in devices {
            device.handle.cancel(call)?;
        }
        Ok(())
    }
    fn kick_device(&self, device: &str, deadline: Instant) -> Result<(), Fault> {
        let opened = self.get(device)?;
        let template = self.loaded.descriptor.kick.as_ref().ok_or_else(|| {
            io::error(
                ErrorKind::Unsupported,
                human_text!("kick is not declared", "기술 파일에 `kick` 선언이 없음"),
            )
        })?;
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
    fn health_of(&self, device: &str, deadline: Instant) -> Result<device::HealthDone, Fault> {
        let opened = self.get(device)?;
        let health = self.loaded.descriptor.health.as_ref().ok_or_else(|| {
            io::error(
                ErrorKind::Unsupported,
                human_text!("health is not declared", "기술 파일에 `health` 선언이 없음"),
            )
        })?;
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
            Err(error) => {
                let received = format::hex(error.received.as_deref().unwrap_or(&[]));
                let words = LocalizedText {
                    english: format!("{:?}; received_hex={received}", error.wire().detail),
                    korean: format!("{}; received_hex={received}", error.words().korean),
                };
                (device::HealthStatus::Unknown, io::wire_text(words))
            }
        };
        Ok(device::HealthDone {
            status: Known::Known(status),
            detail: Some(detail),
        })
    }
    fn tunnel_input(&self, input: &device::TunnelRead, deadline: Instant) -> Result<(), Fault> {
        let devices = self.devices.lock().map_err(|_| index_poisoned())?;
        let peer = devices
            .values()
            .filter_map(|opened| opened.handle.tunnel.as_ref())
            .find(|(address, _)| address == &input.tunnel)
            .map(|(_, peer)| Arc::clone(peer))
            .ok_or_else(|| io::rejected(human_text!("unknown tunnel", "모르는 터널")))?;
        drop(devices);
        peer.lock()
            .map_err(|_| io::tunnel_poisoned())?
            .input(&input.bytes, deadline)
            .map_err(|e| io::transport(e, false, Vec::new()))
    }
}
impl DeviceControl for Control {
    fn cancel(&self, call: &str) -> Result<(), DeviceError> {
        self.cancel_call(call).map_err(DeviceError::from)
    }
    fn kick(&self, device: &str, deadline: Instant) -> Result<(), DeviceError> {
        self.kick_device(device, deadline)
            .map_err(DeviceError::from)
    }
    fn health(&self, device: &str, deadline: Instant) -> Result<device::HealthDone, DeviceError> {
        self.health_of(device, deadline).map_err(DeviceError::from)
    }
    fn tunnel_read(
        &self,
        input: &device::TunnelRead,
        deadline: Instant,
    ) -> Result<(), DeviceError> {
        self.tunnel_input(input, deadline)
            .map_err(DeviceError::from)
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
    fn discover_rows(
        &self,
        query: &device::DiscoveryQuery,
        deadline: Instant,
    ) -> Result<device::DiscoveryResult, Fault> {
        if query.driver != self.loaded.driver.id.as_str()
            || !self
                .loaded
                .driver
                .transports
                .iter()
                .any(|t| t.as_str() == query.transport)
        {
            return Err(io::rejected(human_text!(
                "discovery does not name this driver and a declared transport",
                "탐색 요청이 이 드라이버와 선언한 전송 종류를 부르지 않음"
            )));
        }
        let transport = match query.transport.as_str() {
            "hid" => hbs_bench::UsbTransport::Hid,
            "serial" => hbs_bench::UsbTransport::Serial,
            _ => {
                return Err(io::error(
                    ErrorKind::Unsupported,
                    human_text!(
                        "this transport does not offer local enumeration",
                        "이 전송 종류는 이 PC에서 장치를 나열하지 않음"
                    ),
                ));
            }
        };
        let rows = hbs_transport::inventory::discover(transport, deadline).map_err(|e| {
            io::error(
                ErrorKind::Io,
                LocalizedText {
                    english: format!("{}: {:?}", e.operation, e.kind),
                    korean: format!("탐색 실패 · {}", e.description_in(true)),
                },
            )
        })?;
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
                    _ => {
                        return Err(io::error(
                            ErrorKind::Io,
                            human_text!(
                                "unexpected_interface_error",
                                "예상하지 못한 인터페이스 오류"
                            ),
                        ));
                    }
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
    pub(crate) fn open_device(
        &mut self,
        request: &device::DeviceOpen,
        deadline: Instant,
    ) -> Result<device::DeviceOpened, Fault> {
        let config = config::open(request, &self.loaded).map_err(io::rejected)?;
        let output = self.output.clone().ok_or_else(|| {
            io::error(
                ErrorKind::Io,
                human_text!(
                    "adapter output was not attached",
                    "어댑터의 출력이 연결되지 않음"
                ),
            )
        })?;
        {
            let devices = self.control.devices.lock().map_err(|_| index_poisoned())?;
            if devices.len() >= hbs_adapter::MAX_DEVICES {
                return Err(io::rejected(human_text!(
                    "device bound reached",
                    "열 수 있는 장비의 한도에 닿음"
                )));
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
                return Err(io::rejected(human_text!(
                    "tunnel is already open",
                    "이미 열린 터널"
                )));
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
        self.next_device = self.next_device.checked_add(1).ok_or_else(|| {
            io::rejected(human_text!("device serial exhausted", "장비 번호를 다 씀"))
        })?;
        let opened = Arc::new(Opened {
            handle,
            target: config.target,
            unit: config.unit,
        });
        self.control
            .devices
            .lock()
            .map_err(|_| index_poisoned())?
            .insert(device.clone(), Arc::clone(&opened));
        let mut sent = Vec::new();
        let mut received = None;
        let result = (|| {
            let identity = if let Some(action) = identification {
                let report = match output_report {
                    Some(layout) => Some(layout.output(&action.bytes).map_err(|e| {
                        io::rejected(LocalizedText {
                            english: format!("HID identify request: {e:?}"),
                            korean: format!(
                                "신원 질의를 HID 보고서로 만들지 못함: {}",
                                e.description_in(true)
                            ),
                        })
                    })?),
                    None => None,
                };
                let answer = opened.handle.run(Work::Exchange(action), deadline, false)?;
                // The bytes as written: a Modbus TCP request carries its transaction number.
                sent.push(format::hex(report.as_deref().unwrap_or(&answer.sent)));
                if answer.outcome != Outcome::Done {
                    return Err(Fault {
                        received: (!answer.raw.is_empty()).then_some(answer.raw),
                        ..io::rejected(human_text!(
                            "identification was rejected by the device",
                            "장비가 신원 질의를 거부함"
                        ))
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
                        _ => Err(io::rejected(human_text!(
                            "identity field is not text",
                            "신원 필드가 글이 아님"
                        ))),
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                Some(
                    device::settings_to_wire(&fields)
                        .map_err(|e| io::rejected(io::wire_words("identity", "신원", &e)))?,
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
                            let cause = failure.detail.take();
                            let english = cause
                                .as_ref()
                                .map(|cause| cause.english.as_str())
                                .unwrap_or_default();
                            let korean = cause
                                .as_ref()
                                .map_or("세부 없음", |cause| cause.korean.as_str());
                            failure.detail = Some(LocalizedText {
                                english: format!("normal open: bus state unconfirmed; {english}"),
                                korean: format!("정상 열기: 버스 상태를 확인하지 못함; {korean}"),
                            });
                        }
                        failure
                    })?;
                sent.push(format::hex(&answer.sent));
                if answer.outcome != Outcome::Done {
                    return Err(Fault {
                        received: Some(answer.raw),
                        ..io::rejected(human_text!(
                            "normal open was rejected by the device",
                            "장비가 정상 열기를 거부함"
                        ))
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
                                io::rejected(human_text!(
                                    "channel range exceeds the descriptor limit",
                                    "채널 범위가 기술 파일의 한도를 넘음"
                                ))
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
                        ratings: device::ratings_to_wire(&[]).map_err(|e| {
                            // The English is the words of before (`ratings: <fault>`).
                            io::rejected(hbs_schema::language::LocalizedText {
                                english: format!("ratings: {e:?}"),
                                korean: format!(
                                    "정격: {}",
                                    e.message_in(hbs_schema::language::Language::Korean)
                                ),
                            })
                        })?,
                    })
                })
                .collect::<Result<Vec<_>, Fault>>()?;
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
                .map_err(|_| index_poisoned())?
                .remove(&device);
        }
        result
    }
    pub(crate) fn invoke_call(
        &mut self,
        call: &device::Invoke,
        deadline: Instant,
    ) -> Result<CallOutput, Fault> {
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
                    .map_err(|e| io::rejected(io::wire_words("returned value", "돌려준 값", &e)))
            })
            .collect::<Result<_, _>>()?;
        Ok(CallOutput {
            outcome: answer.outcome,
            values,
        })
    }
    pub(crate) fn validate_plan(&self, plan: &device::SafePlan) -> Result<(), Fault> {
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
    pub(crate) fn subscribe_stream(
        &mut self,
        request: &device::Subscribe,
        subscription: &str,
        deadline: Instant,
    ) -> Result<(), Fault> {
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
        .ok_or_else(|| {
            io::rejected(human_text!(
                "no declared event fields for this stream",
                "이 스트림에 선언한 사건 필드가 없음"
            ))
        })?;
        action::provided(&self.loaded, reading.group.as_ref()).map_err(io::rejected)?;
        let template = self
            .loaded
            .descriptor
            .streams
            .iter()
            .find(|stream| stream.name.value == name)
            .ok_or_else(|| {
                io::error(
                    ErrorKind::Unsupported,
                    human_text!("stream template is absent", "스트림 템플릿이 없음"),
                )
            })?;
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
    fn close_device(&mut self, device: &str) -> Result<(), Fault> {
        let opened = self.control.get(device)?;
        opened
            .handle
            .run(Work::Close, Instant::now() + Duration::from_secs(5), true)?;
        self.control
            .devices
            .lock()
            .map_err(|_| index_poisoned())?
            .remove(device);
        Ok(())
    }
}
impl Device for Driver {
    fn discover(
        &self,
        query: &device::DiscoveryQuery,
        deadline: Instant,
    ) -> Result<device::DiscoveryResult, DeviceError> {
        self.discover_rows(query, deadline)
            .map_err(DeviceError::from)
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
        self.open_device(request, deadline)
            .map_err(DeviceError::from)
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
        self.invoke_call(call, deadline).map_err(DeviceError::from)
    }
    fn validate_safe_plan(&self, plan: &device::SafePlan) -> Result<(), DeviceError> {
        self.validate_plan(plan).map_err(DeviceError::from)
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
            Ok(answer) => {
                let received = format::hex(&answer.raw);
                device::SafeReason {
                    kind: Known::Known(device::SafeReasonKind::DeviceRejected),
                    detail: Some(io::wire_text(human_text!(
                        "safe rejected; received_hex={received}",
                        "장비가 안전 동작을 거부함; received_hex={received}"
                    ))),
                }
            }
            Err(error) => device::SafeReason {
                kind: Known::Known(if error.kind == ErrorKind::Rejected {
                    device::SafeReasonKind::Rejected
                } else {
                    device::SafeReasonKind::Io
                }),
                detail: Some(io::wire_text(error.summary())),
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
        self.subscribe_stream(request, subscription, deadline)
            .map_err(DeviceError::from)
    }
    fn close(&mut self, device: &str) -> Result<(), DeviceError> {
        self.close_device(device).map_err(DeviceError::from)
    }
}
