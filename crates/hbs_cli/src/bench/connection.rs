use super::{error, target};
use crate::{
    CliError, DeviceEvidence, HostLimits, Install, MachineLocks, SystemProcesses, loader::PackFiles,
};
use hbs_bench::{Device, DriverBody, Role};
use hbs_catalog::{PackState, Registry};
use hbs_files::LoadedDescriptor;
use hbs_link::{
    AdapterAdmission, ControlRequest, EndpointHost, EndpointLaunch, EndpointRole, LinkEvent,
    TypeDeclaration, reply, session::Answer,
};
use hbs_machine_store::{read::StoreRoot, write as machine};
use hbs_schema::{Name, UnitTable};
use hbs_wire::{Known, device};
use std::{io::Write, time::Instant};

pub(super) struct BenchDriver<'a> {
    pub device: &'a Device,
    pub descriptor: &'a LoadedDescriptor,
    pub evidence: DeviceEvidence,
    pub state: PackState,
    pub launch: EndpointLaunch,
    pub initialize: device::Initialize,
    pub declaration: TypeDeclaration,
}

impl<'a> BenchDriver<'a> {
    pub fn select(
        device: &'a Device,
        drivers: &'a [LoadedDescriptor],
        packs: &[PackFiles],
        registry: &Registry,
        install: &Install,
    ) -> Result<Self, CliError> {
        let mut candidates = drivers
            .iter()
            .filter(|d| d.driver.id == device.driver.value);
        let driver = candidates.next().ok_or_else(|| {
            error(format!(
                "{}: 검사된 드라이버 {} 없음",
                device.name.as_str(),
                device.driver.value.as_str()
            ))
        })?;
        if candidates.next().is_some() {
            return Err(error(format!(
                "드라이버 {}의 팩이 둘 이상",
                device.driver.value.as_str()
            )));
        }
        let pack = registry
            .packs()
            .iter()
            .find(|p| p.selected && p.id == driver.pack)
            .ok_or_else(|| error("드라이버의 선택된 팩 없음"))?;
        let place = packs
            .iter()
            .find(|p| {
                p.id.as_ref() == Some(&pack.id)
                    && p.digest.as_ref() == Some(&pack.digest)
                    && pack.places.contains(&p.place)
                    && p.state == pack.state
            })
            .ok_or_else(|| error("선택한 팩의 경로 없음"))?;
        let DriverBody::Descriptor(path) = &driver.driver.body else {
            return Err(error("기술 파일 드라이버가 아님"));
        };
        let admission = match pack.state {
            PackState::Product => AdapterAdmission::ProductVerified,
            PackState::Enabled => AdapterAdmission::PackEnabled,
            PackState::ProductUnverified => AdapterAdmission::ProductUnverified,
            state => AdapterAdmission::NotAllowed(hbs_schema::Detail {
                kind: "pack_not_allowed".into(),
                text: Some(state.as_str().into()),
            }),
        };
        let launch = EndpointLaunch {
            name: device.name.clone(),
            executable: install.driver_std().to_path_buf(),
            args: vec![
                "--descriptor".into(),
                path.value.clone().into(),
                "--manifest".into(),
                "pack.toml".into(),
            ],
            pack_dir: place.folder.clone(),
            environment: Vec::new(),
            role: EndpointRole::Driver {
                pack: pack.id.clone(),
                driver: driver.driver.id.clone(),
                admission,
            },
        };
        let first = driver
            .driver
            .implements
            .first()
            .and_then(|id| registry.type_by_id(id))
            .ok_or_else(|| {
                error(format!(
                    "{}: 드라이버의 타입 선언 없음",
                    device.name.as_str()
                ))
            })?;
        let initialize = device::Initialize {
            protocol: hbs_wire::PROTOCOL,
            host: device::PeerInfo {
                name: "hbs".into(),
                version: env!("CARGO_PKG_VERSION").into(),
            },
            manifest_sha256: pack.digest.hex().to_owned(),
        };
        let evidence = DeviceEvidence {
            device: device.name.clone(),
            key: machine::ConformanceKey {
                pack: pack.id.clone(),
                version: hbs_bench::Version::parse(&pack.version)
                    .ok_or_else(|| error("팩 판이 올바르지 않음"))?,
                pack_digest: pack.digest.clone(),
                driver: driver.driver.id.clone(),
            },
        };
        Ok(Self {
            device,
            descriptor: driver,
            evidence,
            state: pack.state,
            launch,
            initialize,
            declaration: crate::link_schema::device(first),
        })
    }

    pub fn target(&self, roles: &[&Role], units: &UnitTable) -> Result<target::Target, CliError> {
        target::opening_target(
            &self.device.name,
            roles,
            &self.descriptor.descriptor.target,
            units,
        )
    }

    pub fn open_request(
        &self,
        target: &target::Target,
        units: &UnitTable,
    ) -> Result<device::DeviceOpen, CliError> {
        Ok(device::DeviceOpen {
            instance: self.device.name.as_str().into(),
            driver: self.device.driver.value.as_str().into(),
            address: machine::DeviceKey::for_device(self.device)
                .map_err(|e| error(format!("장비 주소: {e:?}")))?
                .as_str()
                .into(),
            unit: self.device.unit.map(|u| u.to_string()),
            settings: target::device_settings(self.device, self.descriptor, units)?,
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
    locks: MachineLocks,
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
        for d in devices {
            let name = &d.device.name;
            keys.push(
                machine::DeviceKey::for_device(d.device)
                    .map_err(|e| error(format!("장비 {}: {e:?}", name.as_str())))?,
            );
            link.launch(d.launch.clone()).map_err(CliError::Link)?;
            let message = exchange(
                &mut link,
                name,
                ControlRequest::Initialize(d.initialize.clone()),
                err,
            )?;
            let info = reply::initialization(&message, &d.initialize.manifest_sha256)
                .map_err(|e| error(format!("{}: {:?}", name.as_str(), e.detail())))?;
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
        use hbs_bench::descriptor::OpenEffect;
        let effects = d
            .descriptor
            .descriptor
            .open_effects
            .iter()
            .map(|e| match e.value {
                OpenEffect::Bytes => "bytes",
                OpenEffect::ControlLines => "control_lines",
                OpenEffect::Reset => "reset",
            })
            .collect::<Vec<_>>();
        super::line(
            err,
            format!(
                "{} 열기 효과: {}",
                d.device.name.as_str(),
                if effects.is_empty() {
                    "없음".to_owned()
                } else {
                    effects.join(", ")
                }
            ),
        )?;
        err.flush().map_err(|e| error(e.to_string()))?;
        let message = exchange(
            &mut self.link,
            &d.device.name,
            ControlRequest::Open(request),
            err,
        )?;
        let mut facts =
            reply::opened_device(&message, &d.device.name, wired, &d.declaration, units)
                .map_err(|e| error(format!("{}: {:?}", d.device.name.as_str(), e.detail())))?;
        if matches!(
            d.descriptor.descriptor.identify,
            hbs_bench::descriptor::IdentifyDecl::None { .. }
        ) && facts.reported == hbs_bench::ReportedIdentity::Absent
        {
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
        let uncertain = processes
            .iter()
            .filter(|(_, r)| !matches!(r, hbs_rpc::Reaped::Exited(_)))
            .collect::<Vec<_>>();
        if !uncertain.is_empty() {
            return Err(error(format!(
                "장비 프로세스 종료 확인 못 함: {uncertain:?}, 앞선 오류: {:?}",
                result.err()
            )));
        }
        match (result, self.locks.release()) {
            (Ok(value), Ok(())) => Ok(value),
            (Err(e), Ok(())) | (Ok(_), Err(e)) => Err(e),
            (Err(e), Err(cleanup)) => Err(error(format!("{e:?}, 잠금 해제: {cleanup:?}"))),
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
        .ok_or_else(|| error("답이 없는 제어 요청"))?;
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
            return Err(error(format!("장비 {}의 응답 기한", name.as_str())));
        }
        match link.next(remaining).map_err(CliError::Link)? {
            Some(LinkEvent::Diagnostic { bytes, .. }) => {
                err.write_all(&bytes).map_err(|e| error(e.to_string()))?
            }
            Some(LinkEvent::Answer {
                ticket: got,
                answer: Answer::Reply(message),
                ..
            }) if got == ticket => return Ok(message),
            other => return Err(error(format!("장비 {}: {other:?}", name.as_str()))),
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
        other => Err(error(format!("{} 닫기: {other:?}", connection.as_str()))),
    }
}
