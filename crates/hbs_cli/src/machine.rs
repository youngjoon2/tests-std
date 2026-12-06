//! Host-only machine evidence and lock lifetime. No equipment is opened here.
use crate::CliError;
use hbs_engine::{SessionDescription, SessionPermit};
use hbs_machine_store::{read::StoreRoot, write as m};
use hbs_record::{Capability, CapabilityVerification, VerificationLevel};
use hbs_schema::{Name, Nanos};
use std::time::Duration;

fn error(detail: hbs_schema::language::LocalizedText) -> CliError {
    CliError::MachineHost {
        control: None,
        detail,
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
        return Err(error(hbs_schema::human_text!(
            "A device's conformance key is missing or given twice",
            "장비별 적합성 키가 빠졌거나 중복됨"
        )));
    }
    let store = m::MachineStore::open_writer(root.clone()).map_err(stored)?;
    let mut levels = Vec::new();
    for device in &session.devices {
        let source = sources
            .iter()
            .find(|source| source.device == device.name)
            .ok_or_else(|| {
                error(hbs_schema::human_text!(
                    "No conformance key of the device: {}",
                    "장비의 적합성 키 없음: {}",
                    device.name.as_str()
                ))
            })?;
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
            PROCESS_ANSWER,
        ) {
            Ok(Ok(hbs_rpc::RecordedLife::Alive)) => m::ProcessLife::Alive,
            Ok(Ok(hbs_rpc::RecordedLife::Gone | hbs_rpc::RecordedLife::NotThatProcess)) => {
                m::ProcessLife::Gone
            }
            // The system's words, as given.
            Ok(Err(error)) => m::ProcessLife::Unknown {
                detail: error.to_string(),
            },
            Err(_) => m::ProcessLife::Unknown {
                detail: no_answer(PROCESS_ANSWER),
            },
        }
    }
    fn end(&mut self, process: m::ProcessIdentity) -> Result<hbs_rpc::Recorded, String> {
        hbs_rpc::wait_until(
            &mut Box::pin(hbs_rpc::end_recorded(stamp(process))),
            PROCESS_ANSWER,
        )
        .map_err(|_| no_answer(PROCESS_ANSWER))?
        // The words of `hbs_rpc` (the named limit) after their marker (`ux.md` 13.1).
        .map_err(|error| {
            crate::presentation::raw_in(
                crate::presentation::language(),
                crate::presentation::Raw::Engine,
                &error.said(),
            )
        })
    }
}

/// How long a question about a recorded process waits for the system's answer.
const PROCESS_ANSWER: Duration = Duration::from_secs(5);

/// A question about a recorded process that got no answer within `limit`, in the console
/// language (FR-FNB-16: no `Debug` form of the wait's error).
fn no_answer(limit: Duration) -> String {
    let limit = crate::text::millis(limit);
    crate::console_format!(
        "the system did not answer within {limit}",
        "시스템이 {limit} 안에 답하지 않음"
    )
}

pub fn machine_owner(session: String) -> Result<m::Owner, CliError> {
    // The words of `hbs_rpc` (the named limit) after their marker; they hold the system's.
    let stamp = hbs_rpc::own_stamp().map_err(|e| {
        let text = e.to_string();
        error(hbs_schema::human_text!(
            |lang| "Could not read this process's identity · {}",
            "이 프로세스의 신원을 읽지 못함 · {}",
            crate::presentation::raw_in(lang, crate::presentation::Raw::Engine, &text)
        ))
    })?;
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
                        Err(cleanup) => Err(error(hbs_schema::human_text!(
                            |lang| "{}; lock cleanup: {}",
                            "{}; 잠금 정리: {}",
                            crate::text::bench_error_in(lang, &original),
                            crate::text::bench_error_in(lang, &cleanup)
                        ))),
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
            let failures: Vec<CliError> = failures.into_iter().map(lock_error).collect();
            Err(error(hbs_schema::language::LocalizedText::render(|lang| {
                let each: Vec<String> = failures
                    .iter()
                    .map(|failure| crate::text::bench_error_in(lang, failure))
                    .collect();
                hbs_schema::human_format!(lang, "unlock: {}", "잠금 해제: {}", each.join(" · "))
            })))
        }
    }
}
fn lock_error(failure: m::LockError) -> CliError {
    match failure {
        m::LockError::Busy { owner } => crate::bench::reported(
            hbs_wire::control::ErrorKind::Busy,
            owner.session.clone(),
            hbs_schema::language::LocalizedText::render(|lang| {
                hbs_schema::language::StatusWord::InUseBySession
                    .text(lang)
                    .replace("X", &owner.session)
            }),
        ),
        m::LockError::Store(e) => CliError::Machine(Box::new(e)),
        m::LockError::LifeUnknown { owner, .. } => error(hbs_schema::human_text!(
            "Cannot verify the lock owner · {}",
            "잠금 소유자를 확인할 수 없음 · {}",
            owner.session
        )),
        m::LockError::OwnerChanged { current } => {
            let session = current.map(|o| o.session).unwrap_or_default();
            error(hbs_schema::human_text!(
                "Device lock owner changed · {session}",
                "장비 잠금 소유자가 바뀜 · {session}"
            ))
        }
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
    pending_until: Option<Nanos>,
}
impl OrphanRecovery {
    pub fn inspect(
        &mut self,
        root: &StoreRoot,
        now: Nanos,
        processes: &mut impl MachineProcesses,
    ) -> Result<Vec<OrphanFinding>, CliError> {
        self.pending_until = None;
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
                crate::presentation::label(
                    "the end of the owner engine is not confirmed",
                    "소유 엔진의 종료가 확인되지 않음",
                )
                .into()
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
                    None => crate::presentation::label(
                        "the EOF finish bound is unknown; not ended",
                        "EOF 종료 기한을 알 수 없음; 종료하지 않음",
                    )
                    .into(),
                    Some(deadline) if now.0 < deadline => {
                        self.pending_until = Some(
                            self.pending_until
                                .map_or(Nanos(deadline), |last| last.max(Nanos(deadline))),
                        );
                        crate::presentation::label(
                            "the declared bound of the EOF safety plan has not passed",
                            "EOF 안전 계획의 선언 기한이 지나지 않음",
                        )
                        .into()
                    }
                    Some(_) => match processes.end(process) {
                        Ok(result) => {
                            self.first_seen.retain(|(seen, _)| *seen != process);
                            match result {
                                hbs_rpc::Recorded::Ended => crate::presentation::label(
                                    "orphan end confirmed",
                                    "고아 종료 확인",
                                )
                                .into(),
                                hbs_rpc::Recorded::NotThatProcess => crate::presentation::label(
                                    "a process of another creation stamp · not ended",
                                    "다른 생성 시각의 프로세스 · 종료하지 않음",
                                )
                                .into(),
                                hbs_rpc::Recorded::Gone => {
                                    crate::presentation::label("already ended", "이미 종료됨")
                                        .into()
                                }
                            }
                        }
                        Err(reason) => crate::console_format!(
                            "ending the orphan failed: {reason}",
                            "고아 종료 실패: {reason}"
                        ),
                    },
                }
            };
            findings.push(OrphanFinding { process, detail });
        }
        Ok(findings)
    }

    /// Wait once from the completed first observation. Inspect the current owners and
    /// creation stamps again before authorizing termination.
    pub(crate) fn at_start(
        root: &StoreRoot,
        mut show: impl FnMut(&OrphanFinding) -> Result<(), CliError>,
    ) -> Result<(), CliError> {
        let mut recovery = Self::default();
        let mut processes = SystemProcesses;
        for finding in recovery.inspect(root, Nanos(0), &mut processes)? {
            show(&finding)?;
        }
        if let Some(bound) = recovery.pending_until {
            let wait = Duration::from_nanos(bound.0);
            let start = std::time::Instant::now();
            if start.checked_add(wait).is_none() {
                return Err(error(hbs_schema::human_text!(
                    "The EOF finish bound is beyond the range of the monotonic clock",
                    "EOF 종료 기한이 단조 시계 범위를 넘음"
                )));
            }
            std::thread::sleep(wait);
            let now = u64::try_from(start.elapsed().as_nanos()).unwrap_or(u64::MAX);
            for finding in recovery.inspect(root, Nanos(now), &mut processes)? {
                show(&finding)?;
            }
        }
        Ok(())
    }
}

/// Join an engine-authored channel plan to the exact bench binding while its device is locked.
pub fn persist_journal(
    store: &m::MachineStore,
    owner: &m::Owner,
    bench: &hbs_bench::Bench,
    profile: &Name,
    open_target: &[(Name, String)],
    channel: hbs_engine::SessionChannel,
    change: hbs_engine::JournalChange,
) -> Result<(), CliError> {
    use hbs_engine::{JournalChange, JournalIntent, JournalSettlement};
    let device = bench
        .devices
        .iter()
        .find(|d| d.name == channel.device)
        .ok_or_else(|| {
            error(hbs_schema::human_text!(
                "No device of the journal entry in the bench: {}",
                "기록부 장비 없음: {}",
                channel.device.as_str()
            ))
        })?;
    let key = m::ChannelKey {
        bench: bench.name.clone(),
        device: channel.device,
        endpoint: channel.endpoint,
        role: channel.role,
        channel: channel.channel,
    };
    match change {
        JournalChange::Intend(JournalIntent::Energize(plan)) => {
            let mut actions = Vec::new();
            for (index, entry) in plan.entries {
                if entry.channel != key.channel {
                    return Err(error(hbs_schema::human_text!(
                        "A channel of the safety plan differs",
                        "안전 계획의 채널이 다름"
                    )));
                }
                actions.push(m::RecoveryAction {
                    order: u32::try_from(index).map_err(|_| {
                        error(hbs_schema::human_text!(
                            "Too many safety entries",
                            "안전 항목 수 초과"
                        ))
                    })?,
                    target: entry.target,
                    delay_ms: entry.delay_ms,
                    grace_ms: entry.grace_ms,
                });
            }
            let recovery = m::RecoveryPlan {
                address: crate::bench::device_key(device)?.map_err(|failure| {
                    error(hbs_schema::human_text!(
                        |lang| "Device address: {}",
                        "장비 주소: {}",
                        failure.description_in(lang)
                    ))
                })?,
                type_id: plan.type_id,
                position: plan.position,
                open_target: open_target.to_vec(),
                unit: device.unit,
                driver: device.driver.value.clone(),
                expected: device.expect.clone(),
                profile: profile.clone(),
                revision: plan.revision,
                actions,
            };
            store.record_intent(key, owner, m::IntentKind::Energize, Some(recovery))
        }
        JournalChange::Intend(JournalIntent::ImageChange) => {
            store.record_intent(key, owner, m::IntentKind::ImageChange, None)
        }
        JournalChange::Settle(level) => store.settle_channel(
            &key,
            owner,
            match level {
                JournalSettlement::Commanded => m::Settled::Commanded,
                JournalSettlement::Confirmed => m::Settled::Confirmed,
            },
        ),
        JournalChange::ImageCompleted => store.finish_image(&key, owner),
    }
    .map_err(stored)
}
