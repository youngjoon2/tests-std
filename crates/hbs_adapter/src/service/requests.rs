use super::*;

impl Session {
    pub(super) fn incoming(&mut self, incoming: Incoming) {
        let (id, text) = match &incoming.message.kind {
            MessageKind::Request { id, method } => (Some(id.clone()), method.as_str()),
            MessageKind::Notification { method } => (None, method.as_str()),
            MessageKind::Response { .. } => {
                self.lossy_diagnostic("hbs-adapter: unexpected host response".into());
                return;
            }
        };
        let result = match Method::parse(text) {
            None => Err(codec::error(
                ErrorKind::Unsupported,
                format!("unknown method: {text}"),
            )),
            Some(method)
                if method.direction() != device::Direction::HostToAdapter
                    || (method.kind() == device::MessageKind::Request) != id.is_some() =>
            {
                Err(codec::error(
                    ErrorKind::Rejected,
                    "wrong message direction or kind",
                ))
            }
            Some(method) if !self.initialized && method != Method::Initialize => Err(codec::error(
                ErrorKind::Rejected,
                "initialize must be first",
            )),
            Some(method) => match &id {
                Some(id) => self.request(id.clone(), method, &incoming),
                None => self.notification(method, &incoming),
            },
        };
        if let Err(error) = result {
            if let Some(id) = id {
                self.reply(&id, Err(error));
            } else {
                self.lossy_diagnostic(format!(
                    "hbs-adapter: notification rejected: {}",
                    codec::clean(&format!("{error:?}"))
                ));
            }
        }
    }

    fn request(&mut self, id: Id, method: Method, incoming: &Incoming) -> Result<(), DeviceError> {
        if self.ending.is_some() {
            return Err(codec::error(ErrorKind::Rejected, "adapter is ending"));
        }
        let message = &incoming.message;
        let default_deadline = self.deadline(incoming.received, self.limits.eof_deadline_ms)?;
        let (kind, operation, deadline) = match method {
            Method::Initialize => {
                let request: device::Initialize = codec::decode(message)?;
                if self.initialized {
                    return Err(codec::error(
                        ErrorKind::Rejected,
                        "initialize already completed",
                    ));
                }
                if request.protocol != hbs_wire::PROTOCOL
                    || request.manifest_sha256 != self.identity.manifest_digest
                {
                    return Err(codec::error(
                        ErrorKind::Rejected,
                        "protocol or manifest digest mismatch",
                    ));
                }
                self.initialized = true;
                self.reply(
                    &id,
                    codec::encode(&device::Initialized {
                        protocol: hbs_wire::PROTOCOL,
                        adapter: self.identity.peer.clone(),
                        manifest_sha256: self.identity.manifest_digest.clone(),
                        eof_deadline_ms: Some(self.limits.eof_deadline_ms),
                        latency_bound_ms: Some(self.limits.latency_bound_ms),
                    }),
                );
                return Ok(());
            }
            Method::DriverDiscover => (
                ActiveKind::Discover,
                Operation::Discover(codec::decode(message)?),
                default_deadline,
            ),
            Method::DeviceOpen => {
                let request: device::DeviceOpen = codec::decode(message)?;
                if self.plans.devices.len() >= crate::MAX_DEVICES {
                    return Err(codec::error(
                        ErrorKind::OutOfRange,
                        "opened device capacity reached",
                    ));
                }
                let Known::Known(mode) = request.mode else {
                    return Err(codec::error(ErrorKind::Unsupported, "unknown open mode"));
                };
                let deadline = self.deadline(incoming.received, request.deadline_ms)?;
                (ActiveKind::Open(mode), Operation::Open(request), deadline)
            }
            Method::DeviceInvoke => {
                let call: device::Invoke = codec::decode(message)?;
                let safe_only = self.mode(&call.device)? == OpenMode::SafeOnly;
                let deadline = self.deadline(incoming.received, call.deadline_ms)?;
                (
                    ActiveKind::Invoke(call.clone()),
                    Operation::Invoke { call, safe_only },
                    deadline,
                )
            }
            Method::DeviceSafePlan => {
                let plan: device::SafePlan = codec::decode(message)?;
                self.mode(&plan.device)?;
                (ActiveKind::Store, Operation::Store(plan), default_deadline)
            }
            Method::DeviceSafe => {
                let request: device::Safe = codec::decode(message)?;
                self.mode(&request.device)?;
                self.plans
                    .entries(&SafeScope::Device(request.device.clone()))
                    .map_err(codec::adapter)?;
                if self.safe.len() >= hbs_rpc::EVENT_CAPACITY {
                    return Err(codec::error(
                        ErrorKind::OutOfRange,
                        "pending safety request capacity reached",
                    ));
                }
                let deadline = self.deadline(incoming.received, request.deadline_ms)?;
                let origin = incoming.round.ok_or_else(|| {
                    codec::error(ErrorKind::Io, "safety request has no round origin")
                })?;
                self.safe.push_back(PendingSafe {
                    id,
                    device: request.device,
                    deadline,
                    origin,
                });
                return Ok(());
            }
            Method::DeviceSubscribe => {
                let request: device::Subscribe = codec::decode(message)?;
                self.normal(&request.device)?;
                let subscription = self.streams.subscribe(&request)?;
                (
                    ActiveKind::Subscribe(subscription.clone()),
                    Operation::Subscribe {
                        request,
                        subscription,
                    },
                    default_deadline,
                )
            }
            Method::DeviceMark => {
                let request: device::Mark = codec::decode(message)?;
                for output in self.dispatch.mark_outputs() {
                    self.output(output);
                }
                self.streams.mark(id, &request.subscription)?;
                return Ok(());
            }
            Method::DeviceHealth => {
                let request: device::Health = codec::decode(message)?;
                self.normal(&request.device)?;
                self.control(Control::Health(id, request.device, default_deadline));
                return Ok(());
            }
            Method::DeviceClose => {
                let request: device::Close = codec::decode(message)?;
                self.mode(&request.device)?;
                (
                    ActiveKind::Close(request.device.clone()),
                    Operation::Close(request.device),
                    default_deadline,
                )
            }
            Method::Shutdown => {
                let _: device::Empty = codec::decode(message)?;
                let now = Instant::now();
                self.begin_end(
                    now,
                    self.dispatch.begin_round(now),
                    AdapterExit::Done,
                    Some(id),
                );
                return Ok(());
            }
            _ => {
                return Err(codec::error(
                    ErrorKind::Unsupported,
                    "method is not served by the product adapter",
                ));
            }
        };
        if Instant::now() >= deadline {
            return Err(codec::error(
                ErrorKind::NotSent,
                "request deadline elapsed in the receive queue",
            ));
        }
        self.start(
            Active {
                id: Some(id),
                kind,
                deadline,
                replied: false,
                cancel_sent: false,
            },
            operation,
        );
        Ok(())
    }

    fn notification(&mut self, method: Method, incoming: &Incoming) -> Result<(), DeviceError> {
        let message = &incoming.message;
        let deadline = self.deadline(incoming.received, self.limits.eof_deadline_ms)?;
        match method {
            Method::DeviceCancel => {
                let request: device::Cancel = codec::decode(message)?;
                let mut cancel = None;
                if let Some(active) = &mut self.active
                    && let ActiveKind::Invoke(call) = &active.kind
                    && call.call == request.call
                    && !active.cancel_sent
                {
                    active.cancel_sent = true;
                    cancel = Some(call.call.clone());
                }
                if let Some(call) = cancel {
                    self.control(Control::Cancel(call));
                }
            }
            Method::DeviceKick => {
                let request: device::Kick = codec::decode(message)?;
                self.normal(&request.device)?;
                if self.ending.is_some() {
                    return Err(codec::error(
                        ErrorKind::Rejected,
                        "kick while adapter is ending",
                    ));
                }
                self.control(Control::Kick(request.device, deadline));
            }
            Method::DeviceCredit => self.streams.credit(codec::decode(message)?)?,
            Method::TunnelRead => self.control(Control::Tunnel(codec::decode(message)?, deadline)),
            _ => {
                return Err(codec::error(
                    ErrorKind::Unsupported,
                    "notification is not served",
                ));
            }
        }
        Ok(())
    }
}
