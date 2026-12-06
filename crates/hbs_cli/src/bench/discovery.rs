//! Inventory launches only the selected pack driver and never opens a device or takes a lock.
use super::{
    connection::{self, DriverPackage},
    error,
};
use crate::{CliError, HostLimits, Install};
use hbs_link::{ControlRequest, EndpointHost, reply};
use hbs_machine_store::read::StoreRoot;
use hbs_schema::{Name, TypeName};
use hbs_wire::{
    control,
    device::{self, Body},
};
use std::io::Write;
pub(crate) fn discover(
    install: &Install,
    root: &StoreRoot,
    selected: Option<&crate::loader::Registered>,
    query: &control::DiscoveryQuery,
    err: &mut dyn Write,
) -> Result<control::DiscoveryResult, CliError> {
    let installed;
    let registry = match selected {
        Some(selected) => selected,
        None => {
            installed = crate::loader::installed_equipment(install, root, err)?;
            &installed
        }
    };
    let id = TypeName::new(&query.driver).ok_or_else(|| {
        error(hbs_schema::human_text!(
            "Driver identifier: {}",
            "드라이버 식별자: {}",
            query.driver
        ))
    })?;
    let name = Name::new("inventory").ok_or_else(|| {
        error(hbs_schema::human_text!(
            "Invalid discovery connection name",
            "탐색 연결 이름"
        ))
    })?;
    let package = DriverPackage::select(
        &name,
        &id,
        &registry.drivers,
        &registry.packs,
        &registry.snapshot.registry,
        install,
    )?;
    if !package
        .driver
        .transports
        .iter()
        .any(|t| t.as_str() == query.transport)
    {
        return Err(error(hbs_schema::human_text!(
            "Driver {} does not declare transport {}",
            "드라이버 {}에서 선언하지 않은 전송 {}",
            query.driver,
            query.transport
        )));
    }
    let mut host = EndpointHost::new();
    let _pinned = package.launch(root, &mut host)?;
    let answer = (|| {
        let init = connection::exchange(
            &mut host,
            &name,
            ControlRequest::Initialize(package.initialize.clone()),
            err,
        )?;
        reply::initialization(&init, &package.initialize.manifest_sha256)
            .map_err(|e| connection::exchange_failure(&name, &e))?;
        let message = connection::exchange(
            &mut host,
            &name,
            ControlRequest::Discover(query.clone()),
            err,
        )?;
        let raw = message.field("result").ok_or_else(|| {
            super::reported(
                control::ErrorKind::InvalidRequest,
                message.raw(),
                hbs_schema::human_text!(
                    |lang| "Could not interpret discovery response · {}",
                    "탐색 응답을 해석할 수 없음 · {}",
                    crate::presentation::raw_in(
                        lang,
                        crate::presentation::Raw::Device,
                        message.raw()
                    )
                ),
            )
        })?;
        let body = device::DiscoveryResult::decode(raw).map_err(|_| {
            super::reported(
                control::ErrorKind::InvalidRequest,
                message.raw(),
                hbs_schema::human_text!(
                    |lang| "Could not interpret discovery response · {}",
                    "탐색 응답을 해석할 수 없음 · {}",
                    crate::presentation::raw_in(
                        lang,
                        crate::presentation::Raw::Device,
                        message.raw()
                    )
                ),
            )
        })?;
        if !body.unknown_fields.is_empty() {
            return Err(error(hbs_schema::human_text!(
                |lang| "Could not interpret discovery response · {}",
                "탐색 응답을 해석할 수 없음 · {}",
                crate::presentation::raw_in(lang, crate::presentation::Raw::Device, message.raw())
            )));
        }
        let mut found = body.value;
        found.candidates.retain(|candidate| {
            match candidate_address(&candidate.address, &query.transport) {
                Ok(()) => true,
                Err(reason) => {
                    let mut issue = control::DiscoveryIssue::new(reason);
                    issue.address = Some(candidate.address.clone());
                    issue.transport = Some(query.transport.clone());
                    found.issues.push(issue);
                    false
                }
            }
        });
        if found.issues.len() > device::CANDIDATES_MAX {
            return Err(error(hbs_schema::human_text!(
                "Discovery diagnostic count exceeds the limit",
                "탐색 진단 개수 상한 초과"
            )));
        }
        Ok(found)
    })();
    let states = host.finish(HostLimits::PRODUCT.reap, err);
    for (_, state) in states {
        let detail = match state {
            hbs_rpc::Reaped::Exited(hbs_rpc::Exit { code: Some(0) }) => continue,
            hbs_rpc::Reaped::Exited(hbs_rpc::Exit { code: Some(code) }) => code.to_string(),
            hbs_rpc::Reaped::Exited(_) => "driver_exit_unknown".into(),
            hbs_rpc::Reaped::StillRunning => "driver_still_running".into(),
            hbs_rpc::Reaped::Failed(e) => e.detail,
        };
        super::line(
            err,
            crate::console_format!(
                "Discovery driver exited · {detail}",
                "탐색 드라이버 종료 · {detail}"
            ),
        )?;
        return answer.and(Err(CliError::BenchRequest(
            control::ErrorKind::Io,
            Some(detail),
        )));
    }
    answer
}

fn candidate_address(text: &str, expected: &str) -> Result<(), control::DiscoveryIssueKind> {
    use control::DiscoveryIssueKind as K;
    use hbs_bench::AddressProblem as P;
    let (kind, rest) = text.split_once(':').ok_or(K::TransportMissing)?;
    if kind != expected {
        return Err(K::TransportMismatch);
    }
    let transport = Name::new(kind).ok_or(K::TransportUnknown)?;
    hbs_bench::TransportAddress::read(&hbs_bench::Address {
        transport,
        rest: rest.into(),
    })
    .map(|_| ())
    .map_err(|why| match why {
        P::TransportUnknown => K::TransportUnknown,
        P::UsbIdentity => K::UsbIdentity,
        P::SerialForm => K::SerialForm,
        P::ComNumberRange => K::ComNumberRange,
        P::TcpForm => K::TcpForm,
        P::HostName => K::HostName,
        P::Ipv6Host => K::Ipv6Host,
        P::HostForm => K::HostForm,
        P::Ipv4Form => K::Ipv4Form,
        P::PortForm => K::PortForm,
        P::PortRange => K::PortRange,
    })
}
