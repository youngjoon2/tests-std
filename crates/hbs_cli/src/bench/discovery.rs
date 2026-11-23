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
    let id = TypeName::new(&query.driver)
        .ok_or_else(|| error(format!("드라이버 식별자: {}", query.driver)))?;
    let name = Name::new("inventory").ok_or_else(|| error("탐색 연결 이름"))?;
    let package = DriverPackage::select(
        &name,
        &id,
        &registry.drivers,
        &registry.packs,
        &registry.snapshot.registry,
        install,
    )?;
    if !package
        .descriptor
        .driver
        .transports
        .iter()
        .any(|t| t.as_str() == query.transport)
    {
        return Err(error(format!(
            "드라이버 {}에서 선언하지 않은 전송 {}",
            query.driver, query.transport
        )));
    }
    let mut host = EndpointHost::new();
    host.launch(package.launch).map_err(CliError::Link)?;
    let answer = (|| {
        let init = connection::exchange(
            &mut host,
            &name,
            ControlRequest::Initialize(package.initialize.clone()),
            err,
        )?;
        reply::initialization(&init, &package.initialize.manifest_sha256)
            .map_err(|e| error(e.reason(HostLimits::PRODUCT.sim_reply)))?;
        let message = connection::exchange(
            &mut host,
            &name,
            ControlRequest::Discover(query.clone()),
            err,
        )?;
        let raw = message
            .field("result")
            .ok_or_else(|| error(message.raw()))?;
        let body = device::DiscoveryResult::decode(raw)
            .map_err(|e| error(format!("탐색 응답: {e:?} · {}", message.raw())))?;
        if !body.unknown_fields.is_empty() {
            return Err(error(format!(
                "탐색 응답을 해석할 수 없음: {}",
                message.raw()
            )));
        }
        let mut found = body.value;
        found.candidates.retain(|candidate| {
            match candidate_address(&candidate.address, &query.transport) {
                Ok(()) => true,
                Err(reason) => {
                    found
                        .issues
                        .push(format!("{} · {reason}", candidate.address));
                    false
                }
            }
        });
        if found.issues.len() > device::CANDIDATES_MAX {
            return Err(error("탐색 진단 개수 상한 초과"));
        }
        Ok(found)
    })();
    let states = host.finish(HostLimits::PRODUCT.reap, err);
    if states.iter().any(|(_, state)| {
        !matches!(
            state,
            hbs_rpc::Reaped::Exited(hbs_rpc::Exit { code: Some(0) })
        )
    }) {
        return Err(error(format!(
            "탐색 드라이버 종료: {states:?} · {answer:?}"
        )));
    }
    answer
}

fn candidate_address(text: &str, expected: &str) -> Result<(), String> {
    let (kind, rest) = text
        .split_once(':')
        .ok_or_else(|| "주소에 전송 종류가 없음".to_owned())?;
    if kind != expected {
        return Err(format!("요청한 전송 {expected}와 다름"));
    }
    let transport = Name::new(kind).ok_or_else(|| format!("전송 이름 오류 · {kind}"))?;
    hbs_bench::TransportAddress::read(&hbs_bench::Address {
        transport,
        rest: rest.to_owned(),
    })
    .map(|_| ())
    .map_err(|why| format!("{why:?}"))
}
