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
        if let Some(unconfirmed) = end_unconfirmed(&processes, result.as_ref().err()) {
            return Err(unconfirmed);
        }
        match (result, self.locks.release()) {
            (Ok(value), Ok(())) => Ok(value),
            (Err(e), Ok(())) | (Ok(_), Err(e)) => Err(e),
            (Err(e), Err(cleanup)) => Err(not_unlocked(&e, &cleanup)),
        }
    }
}

/// Why the work fails when the end of a driver and of what its job holds was not confirmed, with
/// the work's own failure (`cause`) after it, each language in its own words; `None` when every
/// driver's end was confirmed.
fn end_unconfirmed(
    processes: &[(Name, hbs_rpc::Reaped)],
    cause: Option<&CliError>,
) -> Option<CliError> {
    use hbs_rpc::Reaped;
    let left: Vec<_> = processes
        .iter()
        .filter(|(_, state)| !matches!(state, Reaped::Exited(_)))
        .collect();
    if left.is_empty() {
        return None;
    }
    Some(error(hbs_schema::human_text!(
        |lang| "Could not confirm device process termination: {}",
        "장비 프로세스 종료 확인 못 함: {}",
        left.iter()
            .map(|(name, state)| {
                let said = match state {
                    // The driver exited; what is left of its job may hold the device, so the
                    // locks stay, and it is not said to run (SIM-REAP).
                    Reaped::Exited(_) | Reaped::Unsettled { .. } => state.said(lang.labels()),
                    Reaped::StillRunning => lang.label("still running", "아직 실행 중").into(),
                    Reaped::Failed(e) => e.detail.clone(),
                };
                format!("{}: {said}", name.as_str())
            })
            .chain(cause.map(|cause| crate::text::bench_error_in(lang, cause)))
            .collect::<Vec<_>>()
            .join(" · ")
    )))
}

/// The work's failure `cause` and the failure to release its locks, each language in its own
/// words.
fn not_unlocked(cause: &CliError, cleanup: &CliError) -> CliError {
    error(hbs_schema::human_text!(
        |lang| "{}, unlock: {}",
        "{}, 잠금 해제: {}",
        crate::text::bench_error_in(lang, cause),
        crate::text::bench_error_in(lang, cleanup)
    ))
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

#[cfg(test)]
mod tests {
    use super::*;
    use hbs_rpc::{Error, ErrorKind, Exit, Reaped};
    use hbs_schema::language::{Language, LocalizedText};

    fn name(text: &str) -> Name {
        Name::new(text).unwrap()
    }

    fn pair(english: &str, korean: &str) -> LocalizedText {
        LocalizedText {
            english: english.into(),
            korean: korean.into(),
        }
    }

    /// What the app's refusal gives as its reason; the console of each language says the same.
    fn reason(failure: &CliError) -> LocalizedText {
        let reason = super::super::service::control_reason(failure).unwrap();
        for lang in [Language::English, Language::Korean] {
            assert_eq!(
                crate::text::bench_error_in(lang, failure),
                reason.text(lang)
            );
        }
        reason
    }

    /// The reason of an end that was not confirmed, per state, alone and before the work's own
    /// failure: each language in its own words, whatever the console's language, and a failed
    /// wait's text as it came. The slips: a state or the work's failure in the console's
    /// language in both, a driver whose end was confirmed named, the work's failure dropped, and
    /// a failure made where every end was confirmed (the locks would stay).
    #[test]
    fn an_unconfirmed_end_is_said_in_each_language_s_own_words() {
        crate::presentation::korean_transcript();
        let exit = Exit { code: Some(0) };
        let failed = Error {
            kind: ErrorKind::Worker,
            operation: "join IO".into(),
            detail: "EXAMPLE".into(),
            path: None,
            excerpt: Vec::new(),
        };
        let cause = error(pair("example cause", "보기 까닭"));
        let ended = (name("load"), Reaped::Exited(exit));
        for (state, english, korean) in [
            (
                Reaped::Unsettled {
                    exit,
                    failure: None,
                },
                "Exit code 0 · End of remaining processes and output unconfirmed after the limit",
                "종료 코드 0 · 한도가 지나도 남은 프로세스와 출력의 끝 확인 못 함",
            ),
            (
                Reaped::Unsettled {
                    exit,
                    failure: Some(failed.clone()),
                },
                "Exit code 0 · join IO · EXAMPLE",
                "종료 코드 0 · join IO · EXAMPLE",
            ),
            (Reaped::StillRunning, "still running", "아직 실행 중"),
            (Reaped::Failed(failed), "EXAMPLE", "EXAMPLE"),
        ] {
            let processes = [ended.clone(), (name("psu"), state)];
            let english = format!("Could not confirm device process termination: psu: {english}");
            let korean = format!("장비 프로세스 종료 확인 못 함: psu: {korean}");
            assert_eq!(
                reason(&end_unconfirmed(&processes, None).unwrap()),
                pair(&english, &korean)
            );
            assert_eq!(
                reason(&end_unconfirmed(&processes, Some(&cause)).unwrap()),
                pair(
                    &format!("{english} · example cause"),
                    &format!("{korean} · 보기 까닭")
                )
            );
        }
        assert_eq!(end_unconfirmed(&[ended], Some(&cause)), None);
    }

    /// The work's failure and the failed release of its locks in each language's own words. The
    /// slips: either in the console's language in both, the two swapped.
    #[test]
    fn locks_not_released_are_said_in_each_language_s_own_words() {
        crate::presentation::korean_transcript();
        assert_eq!(
            reason(&not_unlocked(
                &error(pair("example cause", "보기 까닭")),
                &error(pair("example lock", "보기 잠금")),
            )),
            pair(
                "example cause, unlock: example lock",
                "보기 까닭, 잠금 해제: 보기 잠금"
            )
        );
    }
}
