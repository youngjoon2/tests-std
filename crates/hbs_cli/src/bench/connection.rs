use super::{error, target};
use crate::{
    CliError, DeviceEvidence, HostLimits, Install, MachineLocks, SystemProcesses, loader::PackFiles,
};
use hbs_bench::{Device, DriverBody, DriverDecl, Role, RunSpec};
use hbs_catalog::{PackState, Registry};
use hbs_files::LoadedDescriptor;
use hbs_files::executable_pack::{Files, Interpreter};
use hbs_link::{
    AdapterAdmission, ControlRequest, EndpointHost, EndpointLaunch, EndpointRole, LinkEvent,
    TypeDeclaration, reply, session::Answer,
};
use hbs_machine_store::{read::StoreRoot, write as machine};
use hbs_schema::{Name, UnitTable};
use hbs_wire::{Known, device};
use std::{io::Write, time::Instant};

enum DriverCode<'a> {
    Descriptor {
        checked: &'a LoadedDescriptor,
        executable: std::path::PathBuf,
    },
    Program(&'a RunSpec),
}
pub(super) struct PinnedDriver {
    _files: Files,
    _interpreter: Option<Interpreter>,
}
pub(super) struct DriverPackage<'a> {
    pub driver: &'a DriverDecl,
    code: DriverCode<'a>,
    place: &'a PackFiles,
    pub evidence: DeviceEvidence,
    pub state: PackState,
    pub initialize: device::Initialize,
    pub declaration: TypeDeclaration,
}
impl<'a> DriverPackage<'a> {
    pub fn select(
        name: &Name,
        id: &hbs_schema::TypeName,
        drivers: &'a [LoadedDescriptor],
        packs: &'a [PackFiles],
        registry: &Registry,
        install: &Install,
    ) -> Result<Self, CliError> {
        let mut candidate = None;
        for pack in registry.packs().iter().filter(|pack| pack.selected) {
            let mut places = packs.iter().filter(|p| {
                p.id.as_ref() == Some(&pack.id)
                    && p.digest.as_ref() == Some(&pack.digest)
                    && pack.places.contains(&p.place)
                    && p.state == pack.state
            });
            let Some(place) = places.next() else {
                continue;
            };
            let provides = pack.drivers.iter().any(|d| &d.id == id);
            if !provides {
                continue;
            }
            if places.next().is_some() {
                return Err(error(hbs_schema::human_text!(
                    "The driver pack declares multiple executable locations",
                    "같은 드라이버 팩의 실행 위치가 둘 이상"
                )));
            }
            let descriptor = drivers
                .iter()
                .filter(|d| d.pack == pack.id && &d.driver.id == id)
                .map(|d| {
                    (
                        &d.driver,
                        DriverCode::Descriptor {
                            checked: d,
                            executable: install.driver_std().to_owned(),
                        },
                    )
                });
            let programs = place
                .programs
                .iter()
                .filter(|d| &d.id == id)
                .filter_map(|driver| match &driver.body {
                    DriverBody::Run(spec) => Some((driver, DriverCode::Program(spec))),
                    _ => None,
                });
            for (driver, code) in descriptor.chain(programs) {
                if candidate.replace((pack, place, driver, code)).is_some() {
                    return Err(error(hbs_schema::human_text!(
                        "Multiple declarations for driver {}",
                        "드라이버 {}의 선언이 둘 이상",
                        id.as_str()
                    )));
                }
            }
        }
        let (pack, place, driver, code) = candidate.ok_or_else(|| {
            error(hbs_schema::human_text!(
                "{}: no checked driver {}",
                "{}: 검사된 드라이버 {} 없음",
                name.as_str(),
                id.as_str()
            ))
        })?;
        let first = driver
            .implements
            .first()
            .and_then(|ty| registry.type_by_id(ty))
            .ok_or_else(|| {
                error(hbs_schema::human_text!(
                    "{}: no driver type declaration",
                    "{}: 드라이버의 타입 선언 없음",
                    name.as_str()
                ))
            })?;
        let initialize = device::Initialize {
            protocol: hbs_wire::PROTOCOL,
            host: device::PeerInfo {
                name: "hbs".into(),
                version: env!("CARGO_PKG_VERSION").into(),
            },
            manifest_sha256: pack.digest.hex().into(),
        };
        let evidence = DeviceEvidence {
            device: name.clone(),
            key: machine::ConformanceKey {
                pack: pack.id.clone(),
                version: hbs_bench::Version::parse(&pack.version).ok_or_else(|| {
                    error(hbs_schema::human_text!(
                        "Invalid pack version",
                        "팩 판이 올바르지 않음"
                    ))
                })?,
                pack_digest: pack.digest.clone(),
                driver: driver.id.clone(),
            },
        };
        Ok(Self {
            driver,
            code,
            place,
            evidence,
            state: pack.state,
            initialize,
            declaration: crate::link_schema::device(first),
        })
    }
    pub(super) fn launch(
        &self,
        root: &StoreRoot,
        host: &mut EndpointHost,
    ) -> Result<Option<PinnedDriver>, CliError> {
        let admission = match self.state {
            PackState::Product => AdapterAdmission::ProductVerified,
            PackState::Enabled | PackState::Development => AdapterAdmission::PackEnabled,
            PackState::ProductUnverified => AdapterAdmission::ProductUnverified,
            state => AdapterAdmission::NotAllowed(hbs_schema::Detail {
                kind: "pack_not_allowed".into(),
                text: Some(state.as_str().into()),
            }),
        };
        let key = &self.evidence.key;
        let (executable, args, pins) = match &self.code {
            DriverCode::Descriptor {
                checked,
                executable,
            } => {
                let args = vec![
                    "--descriptor".into(),
                    checked.file.file.clone().into(),
                    "--manifest".into(),
                    "pack.toml".into(),
                ];
                (executable.clone(), args, None)
            }
            DriverCode::Program(run) => {
                let files = Files::read_paired(&self.place.folder).map_err(error)?;
                if files.manifest.id != key.pack
                    || files.digest != key.pack_digest
                    || files.manifest.version != key.version
                {
                    return Err(error(hbs_schema::human_text!(
                        "Driver pack identity or digest changed before launch",
                        "실행할 드라이버 팩의 신원 또는 다이제스트가 달라짐"
                    )));
                }
                let trust =
                    crate::packs::command::launch_trust(&files, self.place, root).map_err(error)?;
                let (launch, interpreter) =
                    crate::packs::command::launch(&files, trust.as_ref(), run).map_err(error)?;
                (
                    launch.executable,
                    launch.args,
                    Some(PinnedDriver {
                        _files: files,
                        _interpreter: interpreter,
                    }),
                )
            }
        };
        host.launch(EndpointLaunch {
            name: self.evidence.device.clone(),
            executable,
            args,
            pack_dir: self.place.folder.clone(),
            environment: vec![],
            role: EndpointRole::Driver {
                pack: key.pack.clone(),
                driver: self.driver.id.clone(),
                admission,
            },
        })
        .map_err(CliError::Link)?;
        Ok(pins)
    }
    pub(super) fn descriptor(&self) -> Option<&hbs_bench::descriptor::Descriptor> {
        match &self.code {
            DriverCode::Descriptor { checked, .. } => Some(&checked.descriptor),
            DriverCode::Program(_) => None,
        }
    }
    pub(super) fn schema(&self) -> hbs_plan::DriverSchema<'_> {
        match &self.code {
            DriverCode::Descriptor { checked, .. } => checked.schema(),
            DriverCode::Program(_) => hbs_plan::DriverSchema {
                transports: &self.driver.transports,
                settings: &self.driver.settings,
                target: &self.driver.target,
            },
        }
    }
    pub(super) fn has_identity_query(&self) -> bool {
        match self.descriptor() {
            Some(d) => !matches!(d.identify, hbs_bench::descriptor::IdentifyDecl::None { .. }),
            None => self
                .driver
                .identify
                .as_deref()
                .is_some_and(|id| id != "none"),
        }
    }
}
pub(super) struct BenchDriver<'a> {
    pub device: &'a Device,
    pub package: DriverPackage<'a>,
}
impl<'a> std::ops::Deref for BenchDriver<'a> {
    type Target = DriverPackage<'a>;
    fn deref(&self) -> &Self::Target {
        &self.package
    }
}
impl<'a> BenchDriver<'a> {
    pub fn select(
        device: &'a Device,
        drivers: &'a [LoadedDescriptor],
        packs: &'a [PackFiles],
        registry: &Registry,
        install: &Install,
    ) -> Result<Self, CliError> {
        let package = DriverPackage::select(
            &device.name,
            &device.driver.value,
            drivers,
            packs,
            registry,
            install,
        )?;
        Ok(Self { device, package })
    }
    pub(super) fn open_effect_names(&self) -> Vec<&str> {
        use hbs_bench::descriptor::OpenEffect;
        let Some(descriptor) = self.descriptor() else {
            return self.driver.open_effects.iter().map(Name::as_str).collect();
        };
        descriptor
            .open_effects
            .iter()
            .map(|e| match e.value {
                OpenEffect::Bytes => "bytes",
                OpenEffect::BusOn => "bus_on",
                OpenEffect::ControlLines => "control_lines",
                OpenEffect::Reset => "reset",
            })
            .collect()
    }
    pub(super) fn open_effects(&self) -> String {
        let effects = self.open_effect_names();
        if effects.is_empty() {
            crate::presentation::label("none", "없음").into()
        } else {
            effects.join(", ")
        }
    }
    pub fn target(&self, roles: &[&Role], units: &UnitTable) -> Result<target::Target, CliError> {
        target::opening_target(&self.device.name, roles, self.schema().target, units)
    }

    pub fn open_request(
        &self,
        target: &target::Target,
        units: &UnitTable,
    ) -> Result<device::DeviceOpen, CliError> {
        Ok(device::DeviceOpen {
            instance: self.device.name.as_str().into(),
            driver: self.device.driver.value.as_str().into(),
            address: device_key(self.device)?
                .map_err(|e| error(crate::text::address_error(e)))?
                .as_str()
                .into(),
            unit: self.device.unit.map(|u| u.to_string()),
            settings: target::device_settings(self.device, &self.schema(), units)?,
            target: Some(target::wire(target)?),
            mode: Known::Known(device::OpenMode::Normal),
            deadline_ms: crate::CALL_DEADLINE_MS,
        })
    }
}

pub(super) struct DriverHost {
    pub link: EndpointHost,
    pub owner: machine::Owner,
    pub bounds: Vec<(Name, device::Initialized)>,
    pub(super) bus_opens: Vec<super::bus_open::Pending>,
    locks: MachineLocks,
    _programs: Vec<PinnedDriver>,
}

impl DriverHost {
    #[cfg(test)]
    pub(super) fn rehearsal(
        link: EndpointHost,
        owner: machine::Owner,
        locks: MachineLocks,
    ) -> Self {
        Self {
            link,
            owner,
            locks,
            bounds: Vec::new(),
            bus_opens: Vec::new(),
            _programs: vec![],
        }
    }

    pub fn start(
        devices: &[BenchDriver<'_>],
        root: &StoreRoot,
        label: String,
        err: &mut dyn Write,
    ) -> Result<Self, CliError> {
        let mut link = EndpointHost::new();
        let mut owner = crate::machine_owner(label)?;
        let mut bounds = Vec::new();
        let mut keys = Vec::new();
        let mut programs = Vec::new();
        for d in devices {
            let name = &d.device.name;
            keys.push(device_key(d.device)?.map_err(|e| {
                error(hbs_schema::human_text!(
                    |lang| "Device {}: {}",
                    "장비 {}: {}",
                    name.as_str(),
                    e.description_in(lang)
                ))
            })?);
            if let Some(pins) = d.launch(root, &mut link)? {
                programs.push(pins);
            }
            let message = exchange(
                &mut link,
                name,
                ControlRequest::Initialize(d.initialize.clone()),
                err,
            )?;
            let info =
                reply::initialization(&message, &d.initialize.manifest_sha256).map_err(|e| {
                    error(hbs_schema::human_text!(
                        |lang| "{}: {}",
                        "{}: {}",
                        name.as_str(),
                        e.reason_in(HostLimits::PRODUCT.sim_reply, lang)
                    ))
                })?;
            let stamp = link.process_stamp(name).map_err(CliError::Link)?;
            owner.adapters.push(machine::AdapterOwner {
                process: machine::ProcessIdentity {
                    pid: stamp.pid,
                    created: stamp.created,
                },
                eof_finish_millis: info.eof_deadline_ms,
            });
            bounds.push((name.clone(), info));
        }
        let locks = MachineLocks::acquire(root, &keys, owner.clone(), &mut SystemProcesses)?;
        Ok(Self {
            link,
            owner,
            bounds,
            locks,
            bus_opens: Vec::new(),
            _programs: programs,
        })
    }

    pub fn open(
        &mut self,
        d: &BenchDriver<'_>,
        request: device::DeviceOpen,
        wired: &[&str],
        units: &UnitTable,
        err: &mut dyn Write,
    ) -> Result<reply::DeviceFacts, CliError> {
        super::line(
            err,
            crate::console_format!(
                "{} open effect: {}",
                "{} 열기 효과: {}",
                d.device.name.as_str(),
                d.open_effects()
            ),
        )?;
        err.flush().map_err(|e| super::not_written(&e))?;
        let message = exchange(
            &mut self.link,
            &d.device.name,
            ControlRequest::Open(request),
            err,
        )?;
        let mut facts =
            reply::opened_device(&message, &d.device.name, wired, &d.declaration, units)
                .map_err(|why| exchange_failure(&d.device.name, &why))?;
        if !d.has_identity_query() && facts.reported == hbs_bench::ReportedIdentity::Absent {
            facts.reported = hbs_bench::ReportedIdentity::NoQuery;
        }
        Ok(facts)
    }

    pub fn finish<T>(
        self,
        result: Result<T, CliError>,
        err: &mut dyn Write,
    ) -> Result<T, CliError> {
        let limit = self
            .bounds
            .iter()
            .filter_map(|(_, b)| b.eof_deadline_ms)
            .max()
            .map(std::time::Duration::from_millis)
            .unwrap_or(HostLimits::PRODUCT.reap);
        let processes = self.link.finish(limit, err);
        let mut failures = processes
            .iter()
            .filter_map(|(name, state)| match state {
                hbs_rpc::Reaped::Exited(_) => None,
                // The driver exited; what is left of its job may hold the device, so the locks
                // stay, and it is not said to run (SIM-REAP).
                hbs_rpc::Reaped::Unsettled { .. } => Some(format!(
                    "{}: {}",
                    name.as_str(),
                    state.said(crate::presentation::language().labels())
                )),
                hbs_rpc::Reaped::StillRunning => Some(crate::console_format!(
                    "{}: still running",
                    "{}: 아직 실행 중",
                    name.as_str()
                )),
                hbs_rpc::Reaped::Failed(e) => Some(format!("{}: {}", name.as_str(), e.detail)),
            })
            .collect::<Vec<_>>();
        if !failures.is_empty() {
            if let Err(cause) = result {
                failures.push(crate::text::bench_error(&cause));
            }
            return Err(error(hbs_schema::human_text!(
                "Could not confirm device process termination: {}",
                "장비 프로세스 종료 확인 못 함: {}",
                failures.join(" · ")
            )));
        }
        match (result, self.locks.release()) {
            (Ok(value), Ok(())) => Ok(value),
            (Err(e), Ok(())) | (Ok(_), Err(e)) => Err(e),
            (Err(e), Err(cleanup)) => Err(error(hbs_schema::human_text!(
                "{}, unlock: {}",
                "{}, 잠금 해제: {}",
                crate::text::bench_error(&e),
                crate::text::bench_error(&cleanup)
            ))),
        }
    }
}

pub(super) fn exchange(
    link: &mut EndpointHost,
    name: &Name,
    request: ControlRequest,
    err: &mut dyn Write,
) -> Result<hbs_rpc::Message, CliError> {
    let ticket = link
        .control(name, request)
        .map_err(CliError::Link)?
        .ok_or_else(|| {
            error(hbs_schema::human_text!(
                "Unanswered control request",
                "답이 없는 제어 요청"
            ))
        })?;
    answer(link, name, ticket, err)
}

pub(super) fn answer(
    link: &mut EndpointHost,
    name: &Name,
    ticket: hbs_link::Ticket,
    err: &mut dyn Write,
) -> Result<hbs_rpc::Message, CliError> {
    let until = Instant::now() + HostLimits::PRODUCT.sim_reply;
    loop {
        let remaining = until.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(exchange_failure(name, &hbs_link::why::Why::Deadline));
        }
        match link.next(remaining).map_err(CliError::Link)? {
            Some(LinkEvent::Diagnostic { bytes, .. }) => {
                err.write_all(&bytes).map_err(|e| super::not_written(&e))?
            }
            Some(LinkEvent::Answer {
                ticket: got,
                answer: Answer::Reply(message),
                ..
            }) if got == ticket => return Ok(message),
            Some(LinkEvent::Answer {
                answer: Answer::Lost(why) | Answer::NotWritten(why),
                ..
            }) => return Err(exchange_failure(name, &why)),
            None
            | Some(LinkEvent::Answer {
                answer: Answer::Elapsed,
                ..
            }) => return Err(exchange_failure(name, &hbs_link::why::Why::Deadline)),
            Some(LinkEvent::Lost { detail, .. }) => {
                return Err(super::reported(
                    hbs_wire::control::ErrorKind::Io,
                    detail.kind.clone(),
                    hbs_schema::language::LocalizedText::render(|lang| {
                        crate::text::detail_text_in(lang, &detail)
                    }),
                ));
            }
            other => {
                return Err(super::invalid(
                    "unexpected_device_event",
                    event_error(other),
                ));
            }
        }
    }
}

pub(super) fn close(
    link: &mut EndpointHost,
    connection: &Name,
    handle: &str,
    err: &mut dyn Write,
) -> Result<(), CliError> {
    let message = exchange(
        link,
        connection,
        ControlRequest::Close(device::Close {
            device: handle.into(),
        }),
        err,
    )?;
    match reply::closed(&message) {
        reply::Closing::Done => Ok(()),
        reply::Closing::Answered { kind, detail } => Err(error(hbs_schema::human_text!(
            |lang| "{}: {}",
            "{}: {}",
            connection.as_str(),
            crate::text::closing_error_in(lang, kind, detail.as_deref())
        ))),
        reply::Closing::NotUnderstood(raw) => Err(error(hbs_schema::human_text!(
            |lang| "{}: {}",
            "{}: {}",
            connection.as_str(),
            crate::text::closing_not_understood_in(lang, &raw)
        ))),
    }
}

pub(super) fn exchange_failure(name: &Name, why: &hbs_link::why::Why) -> CliError {
    use hbs_link::why::Why;
    use hbs_wire::control::ErrorKind as K;
    let detail = why.detail();
    let (kind, raw) = match why {
        Why::Answered { .. } => (K::InvalidRequest, detail.text.unwrap_or(detail.kind)),
        Why::NotUnderstood(_) => (K::InvalidRequest, detail.text.unwrap_or(detail.kind)),
        Why::PipeReadFailed(_) | Why::PipeWriteFailed(_) => {
            (K::Io, detail.text.unwrap_or(detail.kind))
        }
        _ => (K::Io, detail.kind),
    };
    super::reported(
        kind,
        raw,
        hbs_schema::human_text!(
            |lang| "{}: {}",
            "{}: {}",
            name.as_str(),
            why.reason_in(HostLimits::PRODUCT.sim_reply, lang)
        ),
    )
}
pub(super) fn event_error(event: Option<LinkEvent>) -> hbs_schema::language::LocalizedText {
    use crate::presentation::{Raw, raw_in};
    match event {
        None => hbs_schema::human_text!("reply deadline passed", "응답 기한이 지남"),
        Some(LinkEvent::Lost {
            endpoint, detail, ..
        }) => hbs_schema::human_text!(
            |lang| "{} connection lost · {}",
            "{} 연결 상실 · {}",
            endpoint.as_str(),
            crate::text::detail_text_in(lang, &detail)
        ),
        Some(LinkEvent::Answer { answer, .. }) => match answer {
            // The reply's line as received: the adapter's words.
            Answer::Reply(message) => hbs_schema::human_text!(
                |lang| "reply of another request · {}",
                "다른 요청의 답 · {}",
                raw_in(lang, Raw::Device, message.raw())
            ),
            Answer::Lost(reason) | Answer::NotWritten(reason) => {
                hbs_schema::language::LocalizedText::render(|lang| {
                    reason.reason_in(HostLimits::PRODUCT.sim_reply, lang)
                })
            }
            Answer::Elapsed => hbs_schema::human_text!("reply deadline passed", "응답 기한이 지남"),
        },
        Some(LinkEvent::Stream { endpoint, message }) => hbs_schema::human_text!(
            |lang| "stream message of {} · {}",
            "{}의 스트림 메시지 · {}",
            endpoint.as_str(),
            raw_in(lang, Raw::Device, message.raw())
        ),
        // What the adapter wrote to its diagnostic output, as written.
        Some(LinkEvent::Diagnostic { bytes, .. }) => {
            let text = String::from_utf8_lossy(&bytes).into_owned();
            hbs_schema::human_text!(
                |lang| "diagnostic output · {}",
                "진단 출력 · {}",
                raw_in(lang, Raw::Device, &text)
            )
        }
        Some(LinkEvent::Device { endpoint, .. }) => hbs_schema::human_text!(
            "device event of {} · the reply asked for did not come",
            "{}의 장비 사건 · 요청한 답을 받지 못함",
            endpoint.as_str()
        ),
        Some(LinkEvent::Host(_) | LinkEvent::Engine(_)) => hbs_schema::human_text!(
            "host event · the reply asked for did not come",
            "호스트 사건 · 요청한 답을 받지 못함"
        ),
    }
}

/// The lock key of a device to open (ADR 0057): the normal form of its layered address, or the
/// address's problem. A device neither bench layer gives an address has no key: its opening is
/// refused ([`no_address`]) and no other address stands in for it. Every place that keys a device
/// it opens or plans to open (the open request, the locks of the driver host, a bus-open intent,
/// a recovery plan) takes its key here.
pub(crate) fn device_key(
    device: &Device,
) -> Result<Result<machine::DeviceKey, hbs_bench::AddressProblem>, CliError> {
    machine::DeviceKey::for_device(device).ok_or_else(|| no_address(device))
}

/// The refusal of an opening of a device that neither bench layer gives an address (ADR 0057):
/// no other address stands in for it.
pub(super) fn no_address(device: &hbs_bench::Device) -> CliError {
    error(hbs_schema::human_text!(
        |lang| "{}: {}",
        "{}: {}",
        device.name.as_str(),
        super::layers::no_address_in(lang)
    ))
}
