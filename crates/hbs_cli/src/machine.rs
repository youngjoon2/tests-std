//! Host-only machine evidence and lock lifetime. No equipment is opened here.
use crate::CliError;
use hbs_engine::{SessionDescription, SessionPermit};
use hbs_machine_store::{read::StoreRoot, write as m};
use hbs_record::{Capability, CapabilityVerification, VerificationLevel};
use hbs_schema::{Name, Nanos};
use std::time::Duration;

fn error(detail: impl Into<String>) -> CliError {
    CliError::MachineHost {
        detail: detail.into(),
    }
}
fn stored(error: hbs_machine_store::read::StoreError) -> CliError {
    CliError::Machine(Box::new(error))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceEvidence {
    pub device: Name,
    pub key: m::ConformanceKey,
}

/// Replace every supplied verification level with evidence for the current exact key.
/// The engine still checks permit bindings, expiration and all arming conditions.
pub fn session_evidence(
    root: &StoreRoot,
    session: &mut SessionDescription,
    sources: &[DeviceEvidence],
    permit: Option<&Name>,
) -> Result<Option<SessionPermit>, CliError> {
    if sources.len() != session.devices.len()
        || sources.iter().enumerate().any(|(i, source)| {
            sources[..i]
                .iter()
                .any(|other| other.device == source.device)
        })
    {
        return Err(error("장비별 적합성 키가 빠졌거나 중복됨"));
    }
    let store = m::MachineStore::open_writer(root.clone()).map_err(stored)?;
    let mut levels = Vec::new();
    for device in &session.devices {
        let source = sources
            .iter()
            .find(|source| source.device == device.name)
            .ok_or_else(|| error(format!("장비의 적합성 키 없음: {}", device.name.as_str())))?;
        let saved = store.read_conformance(&source.key).map_err(stored)?;
        let mut capabilities = vec![Capability::Base, Capability::SafetyEof];
        capabilities.extend(
            device
                .declared_groups
                .iter()
                .cloned()
                .map(Capability::Group),
        );
        let mut effective = Vec::new();
        for capability in capabilities {
            let name = crate::packs::capability_name(&capability)?;
            let level = if saved.as_ref().is_some_and(|saved| {
                saved.effective.iter().any(|ability| {
                    ability.capability == name
                        && ability.level == m::ConformanceLevel::SelfSimulation
                })
            }) {
                VerificationLevel::SelfSimulated
            } else {
                VerificationLevel::Declared
            };
            effective.push(CapabilityVerification { capability, level });
        }
        levels.push(effective);
    }
    let permit = permit
        .map(|id| store.read_permit(id))
        .transpose()
        .map_err(stored)?
        .flatten()
        .map(|permit| SessionPermit {
            name: permit.id,
            binding: hbs_engine::PermitBinding {
                fingerprint: permit.binding.safety_digest,
                bench: permit.binding.bench,
                profile: permit.binding.profile,
                identities: permit
                    .binding
                    .identities
                    .into_iter()
                    .map(|identity| hbs_engine::SessionIdentity {
                        device: identity.device,
                        state: identity.state,
                        reported: identity.reported,
                    })
                    .collect(),
                test_bundle: permit.binding.test_bundle,
            },
            expires_utc: permit.expires_utc,
            without_watchdog: permit.without_watchdog,
        });
    for (device, effective) in session.devices.iter_mut().zip(levels) {
        device.verification = effective;
    }
    Ok(permit)
}

/// Only the host observes/ends processes. The store consumes observations as values.
pub trait MachineProcesses {
    fn observe(&mut self, process: m::ProcessIdentity) -> m::ProcessLife;
    fn end(&mut self, process: m::ProcessIdentity) -> Result<hbs_rpc::Recorded, String>;
}
pub struct SystemProcesses;
fn stamp(process: m::ProcessIdentity) -> hbs_rpc::ProcessStamp {
    hbs_rpc::ProcessStamp {
        pid: process.pid,
        created: process.created,
    }
}
impl MachineProcesses for SystemProcesses {
    fn observe(&mut self, process: m::ProcessIdentity) -> m::ProcessLife {
        match hbs_rpc::wait_until(
            &mut Box::pin(hbs_rpc::recorded_life(stamp(process))),
            Duration::from_secs(5),
        ) {
            Ok(Ok(hbs_rpc::RecordedLife::Alive)) => m::ProcessLife::Alive,
            Ok(Ok(hbs_rpc::RecordedLife::Gone | hbs_rpc::RecordedLife::NotThatProcess)) => {
                m::ProcessLife::Gone
            }
            other => m::ProcessLife::Unknown {
                detail: format!("{other:?}"),
            },
        }
    }
    fn end(&mut self, process: m::ProcessIdentity) -> Result<hbs_rpc::Recorded, String> {
        hbs_rpc::wait_until(
            &mut Box::pin(hbs_rpc::end_recorded(stamp(process))),
            Duration::from_secs(5),
        )
        .map_err(|error| format!("{error:?}"))?
        .map_err(|error| error.to_string())
    }
}

pub fn machine_owner(session: String) -> Result<m::Owner, CliError> {
    let stamp = hbs_rpc::own_stamp().map_err(|e| error(e.to_string()))?;
    Ok(m::Owner {
        session,
        engine: m::ProcessIdentity {
            pid: stamp.pid,
            created: stamp.created,
        },
        adapters: Vec::new(),
    })
}

fn observations(
    locks: &[m::DeviceLock],
    processes: &mut impl MachineProcesses,
) -> Vec<m::ProcessObservation> {
    let mut seen = Vec::new();
    for process in locks.iter().flat_map(|lock| {
        std::iter::once(lock.owner.engine)
            .chain(lock.owner.adapters.iter().map(|adapter| adapter.process))
    }) {
        if !seen
            .iter()
            .any(|seen: &m::ProcessObservation| seen.process == process)
        {
            seen.push(m::ProcessObservation {
                process,
                life: processes.observe(process),
            });
        }
    }
    seen
}

pub struct MachineLocks {
    store: m::MachineStore,
    locks: Vec<m::DeviceLock>,
}
impl MachineLocks {
    pub fn acquire(
        root: &StoreRoot,
        keys: &[m::DeviceKey],
        owner: m::Owner,
        processes: &mut impl MachineProcesses,
    ) -> Result<Self, CliError> {
        let store = m::MachineStore::open_writer(root.clone()).map_err(stored)?;
        let mut owned = Self {
            store,
            locks: Vec::new(),
        };
        for key in keys {
            if owned.locks.iter().any(|lock| lock.key == *key) {
                continue;
            }
            // Read immediately before each transaction; new owners without an observation
            // remain busy/unknown in the store instead of being presumed gone.
            let result = (|| {
                let known = owned.store.device_locks().map_err(stored)?;
                let seen = observations(&known, processes);
                owned
                    .store
                    .acquire_device(key.clone(), owner.clone(), &seen)
                    .map_err(lock_error)
            })();
            match result {
                Ok(lock) => owned.locks.push(lock),
                Err(original) => {
                    return match owned.release() {
                        Ok(()) => Err(original),
                        Err(cleanup) => Err(error(format!("{original:?}; 잠금 정리: {cleanup:?}"))),
                    };
                }
            }
        }
        Ok(owned)
    }
    pub fn release(mut self) -> Result<(), CliError> {
        let mut failures = Vec::new();
        for lock in self.locks.drain(..) {
            if let Err(failure) = self.store.release_device(&lock) {
                failures.push(failure);
            }
        }
        if failures.is_empty() {
            Ok(())
        } else {
            Err(error(format!("잠금 해제: {failures:?}")))
        }
    }
}
fn lock_error(failure: m::LockError) -> CliError {
    match failure {
        m::LockError::Busy { owner } => error(format!("세션 {}가 사용 중", owner.session)),
        other => error(format!("장비 잠금: {other:?}")),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrphanFinding {
    pub process: m::ProcessIdentity,
    pub detail: String,
}
/// First-seen times belong to the next host, not to a guessed engine-death time.
#[derive(Default)]
pub struct OrphanRecovery {
    first_seen: Vec<(m::ProcessIdentity, Nanos)>,
}
impl OrphanRecovery {
    pub fn inspect(
        &mut self,
        root: &StoreRoot,
        now: Nanos,
        processes: &mut impl MachineProcesses,
    ) -> Result<Vec<OrphanFinding>, CliError> {
        let locks = m::MachineStore::open_writer(root.clone())
            .map_err(stored)?
            .device_locks()
            .map_err(stored)?;
        let seen = observations(&locks, processes);
        let life = |process| {
            seen.iter()
                .find(|seen| seen.process == process)
                .map(|seen| &seen.life)
        };
        let mut adapters = Vec::new();
        for adapter in locks.iter().flat_map(|lock| &lock.owner.adapters) {
            if !adapters.contains(&adapter.process) {
                adapters.push(adapter.process);
            }
        }
        self.first_seen.retain(|(process, _)| {
            adapters.contains(process) && life(*process) == Some(&m::ProcessLife::Alive)
        });
        let mut findings = Vec::new();
        for process in adapters {
            if life(process) != Some(&m::ProcessLife::Alive) {
                continue;
            }
            let owners = locks
                .iter()
                .filter(|lock| {
                    lock.owner
                        .adapters
                        .iter()
                        .any(|adapter| adapter.process == process)
                })
                .collect::<Vec<_>>();
            let detail = if owners
                .iter()
                .any(|lock| life(lock.owner.engine) != Some(&m::ProcessLife::Gone))
            {
                self.first_seen.retain(|(seen, _)| *seen != process);
                "소유 엔진의 종료가 확인되지 않음".into()
            } else {
                let first = if let Some((_, at)) =
                    self.first_seen.iter().find(|(seen, _)| *seen == process)
                {
                    *at
                } else {
                    self.first_seen.push((process, now));
                    now
                };
                let bounds = owners
                    .iter()
                    .flat_map(|lock| &lock.owner.adapters)
                    .filter(|adapter| adapter.process == process)
                    .map(|adapter| adapter.eof_finish_millis.filter(|bound| *bound > 0))
                    .collect::<Option<Vec<_>>>();
                match bounds
                    .and_then(|bounds| bounds.into_iter().max())
                    .filter(|bound| *bound > 0)
                    .and_then(|bound| bound.checked_mul(1_000_000))
                    .and_then(|bound| first.0.checked_add(bound))
                {
                    None => "EOF 종료 기한을 알 수 없음; 종료하지 않음".into(),
                    Some(deadline) if now.0 < deadline => {
                        "EOF 안전 계획의 선언 기한이 지나지 않음".into()
                    }
                    Some(_) => match processes.end(process) {
                        Ok(result) => {
                            self.first_seen.retain(|(seen, _)| *seen != process);
                            format!("고아 종료 결과: {result:?}")
                        }
                        Err(reason) => format!("고아 종료 실패: {reason}"),
                    },
                }
            };
            findings.push(OrphanFinding { process, detail });
        }
        Ok(findings)
    }
}

pub(crate) fn probe(
    request: &crate::ProbeRequest,
    root: &StoreRoot,
    err: &mut dyn std::io::Write,
) -> Result<crate::ProbeCode, CliError> {
    let result = (|| {
        let file = hbs_files::read_input_limited(
            &request.bench,
            None,
            hbs_files::InputClass::Bench.limits(),
        )
        .map_err(CliError::Input)?;
        let tree = hbs_files::parse_toml(&file.bytes).map_err(|error| CliError::Toml {
            path: file.path.clone(),
            error,
        })?;
        let expected = file
            .path
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| name.strip_suffix(".bench.toml"))
            .ok_or_else(|| error("벤치 파일 이름은 <이름>.bench.toml이어야 함"))?;
        let decoded = hbs_bench::decode_bench(&tree, Some(expected));
        let bench = decoded
            .value
            .ok_or_else(|| error(format!("벤치 복호: {:?}", decoded.diagnostics)))?;
        let keys = bench
            .devices
            .iter()
            .map(m::DeviceKey::for_device)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|failure| error(format!("장비 주소: {failure:?}")))?;
        let owner = machine_owner(format!("probe:{}", bench.name.as_str()))?;
        let locks = MachineLocks::acquire(root, &keys, owner, &mut SystemProcesses)?;
        locks.release()?;
        Err(CliError::SafetyGate { operation: "probe" })
    })();
    if let Err(failure) = &result {
        let message = match failure {
            CliError::SafetyGate { operation } => crate::safety_gate_text(operation),
            CliError::MachineHost { detail } => format!("hbs: PC 저장소: 쓸 수 없음({detail})"),
            other => format!("hbs: 탐침: 쓸 수 없음({other:?})"),
        };
        crate::text::say(err, &message);
    }
    result
}
