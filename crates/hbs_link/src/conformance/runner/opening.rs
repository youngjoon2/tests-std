use super::super::{
    connection::{Child, LIMIT, TUNNEL},
    peer_frame as frame, peer_text, select_parameters,
};
use super::{Channel, Run, observe};
use hbs_bench::descriptor::{FramingKind, IdentifyDecl};
use hbs_rpc::{Environment, LaunchSpec, Termination};
use hbs_wire::{
    Known, PROTOCOL,
    device::{self, Method},
};
use std::{ffi::OsString, time::Duration};

impl Run<'_> {
    pub(super) fn handshake(&mut self, protocol: u32) -> Result<(), String> {
        let writes = self.driver.writes.len();
        let reads = self.driver.reads.len();
        let reply = self.exchange(
            Method::Initialize,
            &device::Initialize {
                protocol,
                host: device::PeerInfo {
                    name: "hbs-conformance".into(),
                    version: env!("CARGO_PKG_VERSION").into(),
                },
                manifest_sha256: self.request.key.pack_digest.hex().into(),
            },
        )?;
        if protocol == PROTOCOL {
            let initialized: device::Initialized = observe::result(&reply)?;
            if initialized.protocol != PROTOCOL
                || initialized.manifest_sha256 != self.request.key.pack_digest.hex()
            {
                return Err(format!(
                    "initialize protocol/digest differs: {}",
                    reply.raw()
                ));
            }
            self.eof_limit = initialized.eof_deadline_ms.map(Duration::from_millis);
        }
        self.remember(reply, writes, reads);
        Ok(())
    }

    fn start_twin(&mut self) -> Result<(), String> {
        if self.twin.is_some() {
            return Ok(());
        }
        let source = &self.request.declarations.twin;
        let mut args = Vec::new();
        for input in &source.inputs {
            args.extend([
                OsString::from("--input"),
                OsString::from(input.kind.text()),
                OsString::from(input.digest.as_str()),
                input.path.clone().into_os_string(),
            ]);
        }
        let spec = LaunchSpec {
            executable: source.executable.clone(),
            cwd: source
                .executable
                .parent()
                .ok_or("simulator has no parent directory")?
                .to_path_buf(),
            args,
            environment: Environment::ExplicitOnly(Vec::new()),
            termination: Termination::SafeOnEof,
        };
        self.twin = Some(Child::launch(spec, None)?);
        let reply = self.twin_exchange(
            Method::Initialize,
            &device::Initialize {
                protocol: PROTOCOL,
                host: device::PeerInfo {
                    name: "hbs-conformance".into(),
                    version: env!("CARGO_PKG_VERSION").into(),
                },
                manifest_sha256: source.registry_digest.hex().into(),
            },
        )?;
        let initialized: device::Initialized = observe::result(&reply)?;
        if initialized.protocol != PROTOCOL
            || initialized.manifest_sha256 != source.registry_digest.hex()
        {
            return Err("independent twin protocol/digest differs".into());
        }
        Ok(())
    }

    pub(super) fn open(&mut self) -> Result<(), String> {
        if self.opened.is_some() {
            return Err("vector opens an already open device".into());
        }
        let settings = select_parameters(
            &self.request.declarations.settings,
            &self.request.declarations.units,
        )?;
        let target = select_parameters(
            &self.request.declarations.target,
            &self.request.declarations.units,
        )?;
        for value in settings.iter().chain(&target) {
            self.note(hbs_schema::human_format!(
                crate::text::language(),
                "open input {}: {} ({})",
                "열기 입력 {}: {} ({})",
                value.name.as_str(),
                value.source,
                Self::shown(&value.value)
            ));
        }
        // The bench device's unit of an RTU address or an MBAP unit identifier: the vector's
        // explicit representative, never a device default (32.5, 32.5.1).
        let body = device::DeviceOpen {
            instance: "conformance".into(),
            driver: self.request.key.driver.as_str().into(),
            address: TUNNEL.into(),
            unit: matches!(
                self.request.descriptor.framing.kind,
                FramingKind::ModbusRtu | FramingKind::ModbusTcp
            )
            .then(|| frame::MODBUS_UNIT.to_string()),
            settings: observe::settings(&settings)?,
            target: (!target.is_empty())
                .then(|| observe::settings(&target))
                .transpose()?,
            mode: Known::Known(device::OpenMode::Normal),
            deadline_ms: LIMIT.as_millis() as u64,
        };
        let writes = self.driver.writes.len();
        let reads = self.driver.reads.len();
        self.driver.peer_opened()?;
        let reply = self.exchange(Method::DeviceOpen, &body)?;
        let opened: device::DeviceOpened = observe::result(&reply)?;
        if opened.device.is_empty()
            || opened.endpoints.len() != self.request.declarations.types.len()
        {
            return Err("opened device/type count differs".into());
        }
        for (index, endpoint) in opened.endpoints.iter().enumerate() {
            if endpoint.id.is_empty()
                || opened.endpoints[..index]
                    .iter()
                    .any(|prior| prior.id == endpoint.id || prior.type_id == endpoint.type_id)
            {
                return Err("duplicate or empty endpoint".into());
            }
            let kind = self
                .request
                .declarations
                .types
                .iter()
                .find(|kind| kind.id.to_string() == endpoint.type_id)
                .ok_or("opened undeclared type")?;
            let expected_channels = if let Some(channels) = &self.request.descriptor.channels {
                (0..channels.count.value)
                    .map(|offset| (channels.first.value + offset).to_string())
                    .collect::<Vec<_>>()
            } else {
                vec![endpoint.id.clone()]
            };
            if endpoint.channels != expected_channels
                || endpoint.groups
                    != kind
                        .groups
                        .iter()
                        .map(|group| group.as_str().to_owned())
                        .collect::<Vec<_>>()
            {
                return Err(format!("opened channels/groups differ for {}", kind.id));
            }
            if kind.id == self.kind.id {
                self.channels = endpoint
                    .channels
                    .iter()
                    .map(|channel| Channel {
                        device: opened.device.clone(),
                        endpoint: endpoint.id.clone(),
                        channel: channel.clone(),
                    })
                    .collect();
            }
        }
        if self.channels.is_empty() {
            return Err("selected type has no opened channel".into());
        }
        self.opened = Some(opened);
        self.remember(reply, writes, reads);
        self.check_open()?;
        let open_observation = self.last.take();
        self.start_twin()?;
        for role in self
            .kind
            .twin_roles
            .iter()
            .filter(|_| self.twins.is_empty())
            .cloned()
            .collect::<Vec<_>>()
        {
            let reply = self.twin_exchange(
                Method::DeviceOpen,
                &device::DeviceOpen {
                    instance: role.as_str().into(),
                    driver: "sim".into(),
                    address: format!("sim:{}", role.as_str()),
                    unit: None,
                    settings: observe::settings(&[])?,
                    target: None,
                    mode: Known::Known(device::OpenMode::Normal),
                    deadline_ms: LIMIT.as_millis() as u64,
                },
            )?;
            let opened: device::DeviceOpened = observe::result(&reply)?;
            let [endpoint] = opened.endpoints.as_slice() else {
                return Err("twin must report one endpoint".into());
            };
            let [channel] = endpoint.channels.as_slice() else {
                return Err("twin must report one channel".into());
            };
            if endpoint.type_id != self.kind.id.to_string() {
                return Err("twin opened another type".into());
            }
            self.twins.push(Channel {
                device: opened.device,
                endpoint: endpoint.id.clone(),
                channel: channel.clone(),
            });
        }
        self.revision = 0;
        self.declared_plan(0, 0)?;
        self.last = open_observation;
        Ok(())
    }

    pub(super) fn check_open(&mut self) -> Result<(), String> {
        let opened = self.opened.as_ref().ok_or("check-open before open")?;
        let last = self.last.as_ref().ok_or("open observation absent")?;
        let framing = &self.request.descriptor.framing;
        let target = select_parameters(
            &self.request.declarations.target,
            &self.request.declarations.units,
        )?
        .into_iter()
        .map(|selection| (selection.name, selection.value))
        .collect::<Vec<_>>();
        let mut written = Vec::new();
        let mut read_bytes = Vec::new();
        let mut writes = opened.sent.iter();
        let mut reads = opened.received.as_deref().unwrap_or_default().iter();
        let identify = match &self.request.descriptor.identify {
            IdentifyDecl::None { .. } => None,
            IdentifyDecl::Query(exchange) => Some(exchange),
        };
        if identify.is_none() && opened.identity.is_some() {
            return Err("identify none produced an identity".into());
        }
        // The open's requests are the first of the new connection: Modbus TCP numbers 1, 2.
        for (number, (exchange, identity)) in (1_u16..).zip(
            identify.into_iter().map(|e| (e, true)).chain(
                self.request
                    .descriptor
                    .normal_open
                    .iter()
                    .map(|e| (e, false)),
            ),
        ) {
            let query = observe::template(&exchange.query, &target, frame::binary(framing))?;
            let query = super::super::reports::envelope(
                self.reports.output,
                frame::pack(&query, framing, frame::numbered(framing, number))?,
            )?;
            if writes.next() != Some(&frame::hex(&query)) {
                return Err("open sent differs from declared exchange order".into());
            }
            written.extend(query);
            let response = frame::unhex(reads.next().ok_or("open reply omitted received bytes")?)?;
            let payload = frame::unpack(
                super::super::reports::payload(self.reports.input, &response)?,
                framing,
            )?;
            let captures = peer_text::capture(&exchange.reply, &payload, frame::binary(framing))?
                .ok_or("open response does not match declaration")?;
            read_bytes.extend(response);
            if identity {
                let reported = device::identity_from_wire(
                    opened
                        .identity
                        .as_ref()
                        .ok_or("identify response has no reported identity")?,
                )
                .map_err(|e| format!("identity: {e:?}"))?;
                if reported
                    != captures
                        .into_iter()
                        .map(|(n, v)| (n.as_str().to_owned(), v))
                        .collect::<Vec<_>>()
                {
                    return Err("reported identity differs from actual response captures".into());
                }
            }
        }
        if writes.next().is_some()
            || reads.next().is_some()
            || written != last.sent
            || read_bytes != last.received
        {
            return Err("open evidence differs from observed transport bytes".into());
        }
        Ok(())
    }

    pub(super) fn close(&mut self) -> Result<(), String> {
        self.close_driver()?;
        for channel in self.twins.clone() {
            let reply = self.twin_exchange(
                Method::DeviceClose,
                &device::Close {
                    device: channel.device,
                },
            )?;
            let _: device::Empty = observe::result(&reply)?;
        }
        self.twins.clear();
        if let Some(mut twin) = self.twin.take() {
            twin.cleanup()?;
        }
        Ok(())
    }

    pub(super) fn close_driver(&mut self) -> Result<(), String> {
        if self.eof {
            return Err("close after EOF".into());
        }
        if let Some(opened) = &self.opened {
            let body = device::Close {
                device: opened.device.clone(),
            };
            let before = self.driver.writes.len();
            let reads = self.driver.reads.len();
            let reply = self.exchange(Method::DeviceClose, &body)?;
            let _: device::Empty = observe::result(&reply)?;
            self.remember(reply, before, reads);
            if let Some(subscription) = &self.subscription {
                if self.driver.writes[before..]
                    .iter()
                    .flat_map(|frame| frame.bytes.clone())
                    .collect::<Vec<_>>()
                    != subscription.stop
                {
                    return Err("stream close omitted or changed declared stop bytes".into());
                }
                self.observe_stream()?;
            }
        }
        self.opened = None;
        self.channels.clear();
        self.subscription = None;
        Ok(())
    }
}
