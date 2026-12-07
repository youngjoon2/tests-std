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
        let Some((detail, failure)) = driver_end(state) else {
            continue;
        };
        super::line(
            err,
            crate::console_format!(
                "Discovery driver exited · {detail}",
                "탐색 드라이버 종료 · {detail}"
            ),
        )?;
        return answer.and(Err(failure));
    }
    answer
}

/// Why a discovery fails by how its driver ended, and the detail of its line; `None` when the
/// driver ended with 0. A driver that exited while what is left of its job was not confirmed to
/// end is not said to run and has no spelling of its own: the host's refusal with its reason in
/// both languages (SIM-REAP).
fn driver_end(state: hbs_rpc::Reaped) -> Option<(String, CliError)> {
    use hbs_rpc::{Exit, Reaped};
    let detail = match state {
        Reaped::Exited(Exit { code: Some(0) }) => return None,
        Reaped::Exited(Exit { code: Some(code) }) => code.to_string(),
        Reaped::Exited(_) => "driver_exit_unknown".into(),
        Reaped::Unsettled { .. } => {
            let reason = hbs_schema::human_text!(
                |lang| "Could not confirm discovery driver termination: {}",
                "탐색 드라이버 종료 확인 못 함: {}",
                state.said(lang.labels())
            );
            let said = state.said(crate::presentation::language().labels());
            return Some((said, error(reason)));
        }
        Reaped::StillRunning => "driver_still_running".into(),
        Reaped::Failed(e) => e.detail,
    };
    let failure = CliError::BenchRequest(control::ErrorKind::Io, Some(detail.clone()));
    Some((detail, failure))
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

#[cfg(test)]
mod tests {
    use super::*;
    use hbs_rpc::{Error, ErrorKind, Exit, Reaped};
    use hbs_schema::language::LocalizedText;

    /// How the driver of a discovery ended, as the request's refusal (its kind and detail, and
    /// the host's reason) and as the detail of its line. SIM-REAP: a driver that exited is never
    /// `driver_still_running`, and what is left of its job is no success. The slips: the exited
    /// driver said to run, its end taken for a confirmed one, the reason in one language, and the
    /// spelling of a driver that runs changed.
    #[test]
    fn a_discovery_driver_is_said_to_run_only_when_it_was_not_seen_to_exit() {
        crate::presentation::korean_transcript();
        let said = |state: Reaped| {
            driver_end(state).map(|(line, failure)| {
                (
                    line,
                    super::super::service::control_error(&failure),
                    super::super::service::control_reason(&failure),
                )
            })
        };
        let spelled = |detail: &str| {
            Some((
                detail.to_owned(),
                (control::ErrorKind::Io, Some(detail.to_owned())),
                None,
            ))
        };
        let exit = |code| Exit { code };
        assert_eq!(said(Reaped::Exited(exit(Some(0)))), None);
        assert_eq!(said(Reaped::Exited(exit(Some(3)))), spelled("3"));
        assert_eq!(
            said(Reaped::Exited(exit(None))),
            spelled("driver_exit_unknown")
        );
        assert_eq!(said(Reaped::StillRunning), spelled("driver_still_running"));
        let error = Error {
            kind: ErrorKind::Worker,
            operation: "join IO".into(),
            detail: "EXAMPLE".into(),
            path: None,
            excerpt: Vec::new(),
        };
        assert_eq!(said(Reaped::Failed(error.clone())), spelled("EXAMPLE"));
        for (failure, english, korean) in [
            (
                None,
                "Exit code 0 · End of remaining processes and output unconfirmed after the limit",
                "종료 코드 0 · 한도가 지나도 남은 프로세스와 출력의 끝 확인 못 함",
            ),
            (
                Some(error),
                "Exit code 0 · join IO · EXAMPLE",
                "종료 코드 0 · join IO · EXAMPLE",
            ),
        ] {
            assert_eq!(
                said(Reaped::Unsettled {
                    exit: exit(Some(0)),
                    failure,
                }),
                Some((
                    korean.to_owned(),
                    (
                        control::ErrorKind::InvalidRequest,
                        Some("bench_request_refused".into())
                    ),
                    Some(LocalizedText {
                        english: format!(
                            "Could not confirm discovery driver termination: {english}"
                        ),
                        korean: format!("탐색 드라이버 종료 확인 못 함: {korean}"),
                    }),
                ))
            );
        }
    }
}
