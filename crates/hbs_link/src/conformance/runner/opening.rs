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
                return Err(human!(
                    "initialize protocol/digest differs: {}",
                    "initialize의 protocol이나 다이제스트가 다르다: {}",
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
                .ok_or_else(|| {
                    human!(
                        "simulator has no parent directory",
                        "시뮬레이터에 부모 폴더가 없다"
                    )
                })?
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
            return Err(human!(
                "independent twin protocol/digest differs",
                "독립 쌍둥이의 protocol이나 다이제스트가 다르다"
            ));
        }
        Ok(())
    }

    pub(super) fn open(&mut self) -> Result<(), String> {
        if self.opened.is_some() {
            return Err(human!(
                "vector opens an already open device",
                "벡터가 이미 연 장비를 다시 연다"
            ));
        }
        let (settings, target) = self.open_inputs()?;
        for value in settings.iter().chain(&target) {
            self.note(human!(
                "open input {}: {} ({})",
                "열기 입력 {}: {} ({})",
                value.name.as_str(),
                super::super::declarations::source_words(value.source),
                Self::shown(&value.value)
            ));
        }
        // The bench device's unit of an RTU address or an MBAP unit identifier: the vector's
        // explicit representative, never a device default (32.5, 32.5.1).
        let body = device::DeviceOpen {
            instance: "conformance".into(),
            driver: self.request.key.driver.as_str().into(),
            address: TUNNEL.into(),
            unit: self
                .descriptor()
                .is_ok_and(|descriptor| {
                    matches!(
                        descriptor.framing.kind,
                        FramingKind::ModbusRtu | FramingKind::ModbusTcp
                    )
                })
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
            return Err(human!(
                "opened device/type count differs",
                "연 장비나 타입의 수가 다르다"
            ));
        }
        for (index, endpoint) in opened.endpoints.iter().enumerate() {
            if endpoint.id.is_empty()
                || opened.endpoints[..index]
                    .iter()
                    .any(|prior| prior.id == endpoint.id || prior.type_id == endpoint.type_id)
            {
                return Err(human!(
                    "duplicate or empty endpoint",
                    "끝점이 겹쳤거나 비었다"
                ));
            }
            let kind = self
                .request
                .declarations
                .types
                .iter()
                .find(|kind| kind.id.to_string() == endpoint.type_id)
                .ok_or_else(|| human!("opened undeclared type", "선언하지 않은 타입을 열었다"))?;
            let expected_channels = if let Ok(descriptor) = self.descriptor()
                && let Some(channels) = &descriptor.channels
            {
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
                return Err(human!(
                    "opened channels/groups differ for {}",
                    "{}의 연 채널이나 그룹이 다르다",
                    kind.id
                ));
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
            return Err(human!(
                "selected type has no opened channel",
                "고른 타입에 연 채널이 없다"
            ));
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
                return Err(human!(
                    "twin must report one endpoint",
                    "쌍둥이는 끝점 하나를 알려야 한다"
                ));
            };
            let [channel] = endpoint.channels.as_slice() else {
                return Err(human!(
                    "twin must report one channel",
                    "쌍둥이는 채널 하나를 알려야 한다"
                ));
            };
            if endpoint.type_id != self.kind.id.to_string() {
                return Err(human!(
                    "twin opened another type",
                    "쌍둥이가 다른 타입을 열었다"
                ));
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
        let opened = self
            .opened
            .as_ref()
            .ok_or_else(|| human!("check-open before open", "열기 전에 check-open이다"))?;
        let last = self
            .last
            .as_ref()
            .ok_or_else(|| human!("open observation absent", "열기의 관찰이 없다"))?;
        if self.rsp().is_some() {
            // The RSP virtual target declares identify none and no open exchange (36.2): the
            // open writes and reads nothing and reports no identity.
            if opened.identity.is_some()
                || !opened.sent.is_empty()
                || opened
                    .received
                    .as_ref()
                    .is_some_and(|read| !read.is_empty())
                || !last.sent.is_empty()
                || !last.received.is_empty()
            {
                return Err(human!(
                    "open evidence differs from observed transport bytes",
                    "열기의 증거가 관찰한 전송 바이트와 다르다"
                ));
            }
            return Ok(());
        }
        let descriptor = self.descriptor()?;
        let framing = &descriptor.framing;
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
        let identify = match &descriptor.identify {
            IdentifyDecl::None { .. } => None,
            IdentifyDecl::Query(exchange) => Some(exchange),
        };
        if identify.is_none() && opened.identity.is_some() {
            return Err(human!(
                "identify none produced an identity",
                "identify none인데 신원이 나왔다"
            ));
        }
        // The open's requests are the first of the new connection: Modbus TCP numbers 1, 2.
        for (number, (exchange, identity)) in (1_u16..).zip(
            identify
                .into_iter()
                .map(|e| (e, true))
                .chain(descriptor.normal_open.iter().map(|e| (e, false))),
        ) {
            let query = observe::template(&exchange.query, &target, frame::binary(framing))?;
            let query = super::super::reports::envelope(
                self.reports.output,
                frame::pack(&query, framing, frame::numbered(framing, number))?,
            )?;
            if writes.next() != Some(&frame::hex(&query)) {
                return Err(human!(
                    "open sent differs from declared exchange order",
                    "열기의 sent가 선언한 교환 차례와 다르다"
                ));
            }
            written.extend(query);
            let response = frame::unhex(reads.next().ok_or_else(|| {
                human!(
                    "open reply omitted received bytes",
                    "열기 답에 받은 바이트가 빠졌다"
                )
            })?)?;
            let payload = frame::unpack(
                super::super::reports::payload(self.reports.input, &response)?,
                framing,
            )?;
            let captures = peer_text::capture(&exchange.reply, &payload, frame::binary(framing))?
                .ok_or_else(|| {
                human!(
                    "open response does not match declaration",
                    "열기 응답이 선언에 맞지 않는다"
                )
            })?;
            read_bytes.extend(response);
            if identity {
                let reported =
                    device::identity_from_wire(opened.identity.as_ref().ok_or_else(|| {
                        human!(
                            "identify response has no reported identity",
                            "신원 질의의 응답에 알린 신원이 없다"
                        )
                    })?)
                    .map_err(|e| {
                        human!(
                            "identity: {}",
                            "신원: {}",
                            e.message_in(crate::text::language())
                        )
                    })?;
                if reported
                    != captures
                        .into_iter()
                        .map(|(n, v)| (n.as_str().to_owned(), v))
                        .collect::<Vec<_>>()
                {
                    return Err(human!(
                        "reported identity differs from actual response captures",
                        "알린 신원이 실제 응답의 캡처와 다르다"
                    ));
                }
            }
        }
        if writes.next().is_some()
            || reads.next().is_some()
            || written != last.sent
            || read_bytes != last.received
        {
            return Err(human!(
                "open evidence differs from observed transport bytes",
                "열기의 증거가 관찰한 전송 바이트와 다르다"
            ));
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
            return Err(human!("close after EOF", "EOF 뒤에 닫는다"));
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
                    return Err(human!(
                        "stream close omitted or changed declared stop bytes",
                        "스트림을 닫을 때 선언한 멈춤 바이트를 빼거나 바꿨다"
                    ));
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
