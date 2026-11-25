//! Standalone recovery replays only the plans recorded by the interrupted run.
use super::{BenchDriver, DriverHost, connection, error, line, load_bench, target};
use crate::{CliError, Install, SafeCode, SafeRequest, loader::Registered};
use hbs_bench::{Device, IdentityState};
use hbs_engine::{ExchangeOutcome, Input, RecoveryConfirmation, SafetyEffect, SafetyInput};
use hbs_link::{ControlRequest, DeviceBinding, LinkEvent, reply};
use hbs_machine_store::{read::StoreRoot, write as m};
use hbs_record::EndState;
use hbs_schema::{Name, UnitTable};
use hbs_wire::device;
use std::{
    io::Write,
    time::{Duration, Instant},
};

struct Channel<'a> {
    entry: &'a m::Survivor,
    confirm: Option<RecoveryConfirmation<'a>>,
}
struct Ready<'a> {
    host: DriverHost,
    name: Name,
    handle: String,
    channels: Vec<Channel<'a>>,
    deadline_ms: u64,
    skipped: Vec<String>,
}
struct Settlement {
    all_confirmed: bool,
    may_close: bool,
}
impl Ready<'_> {
    fn label(&self) -> String {
        let keys = self
            .channels
            .iter()
            .map(|channel| channel.entry.channel.channel.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        format!("{} [{}]", self.name.as_str(), keys)
    }
    fn start(&mut self) -> Result<(), CliError> {
        self.host
            .link
            .safety(SafetyEffect::Safe {
                device: self.name.clone(),
                deadline_ms: self.deadline_ms,
            })
            .map_err(CliError::Link)
    }
    fn settle(
        &mut self,
        store: &m::MachineStore,
        units: &UnitTable,
        out: &mut dyn Write,
        err: &mut dyn Write,
    ) -> Result<Settlement, CliError> {
        let until = Instant::now()
            .checked_add(Duration::from_millis(self.deadline_ms))
            .ok_or_else(|| {
                error(hbs_schema::human_text!(
                    "Safety response deadline exceeded",
                    "안전 응답 기한 초과"
                ))
            })?;
        let answers = loop {
            let remain = until.saturating_duration_since(Instant::now());
            if remain.is_zero() {
                return Err(error(hbs_schema::human_text!(
                    "Safety response deadline",
                    "안전 응답 기한"
                )));
            }
            match self.host.link.next(remain).map_err(CliError::Link)? {
                Some(LinkEvent::Diagnostic { bytes, .. }) => {
                    err.write_all(&bytes).map_err(|e| error(e.to_string()))?
                }
                Some(LinkEvent::Device {
                    input: Input::Safety(input),
                    ..
                }) => match *input {
                    SafetyInput::Safed {
                        outcome: ExchangeOutcome::Done,
                        channels,
                        ..
                    } => break channels,
                    SafetyInput::Safed { outcome, .. } => {
                        return Err(error(crate::text::exchange_error(&outcome)));
                    }
                    _ => {
                        return Err(error(hbs_schema::human_text!(
                            "Device event does not match the safety request",
                            "안전 요청과 다른 장비 사건"
                        )));
                    }
                },
                other => return Err(error(connection::event_error(other))),
            }
        };
        let mut settlement = Settlement {
            all_confirmed: self.skipped.is_empty(),
            may_close: self.skipped.is_empty(),
        };
        for channel in &self.channels {
            let key = &channel.entry.channel;
            let result = answers
                .iter()
                .find(|r| r.endpoint == key.endpoint.as_str() && r.channel == key.channel);
            let commanded = result.is_some_and(|r| r.commanded == Some(true));
            let state = if let Some(confirm) = &channel.confirm {
                let readback: Result<EndState, CliError> = (|| {
                    let ticket = self
                        .host
                        .link
                        .confirm_recovery(&self.name, confirm, crate::CALL_DEADLINE_MS)
                        .map_err(CliError::Link)?;
                    let answer = connection::answer(&mut self.host.link, &self.name, ticket, err)?;
                    let reply = reply::invoked(
                        &answer,
                        hbs_engine::CallKind::Reading,
                        Some(&crate::link_schema::reading(confirm.reading())),
                        units,
                    );
                    Ok(confirm.state(&reply, commanded))
                })();
                match readback {
                    Ok(state) => state,
                    Err(e) => {
                        line(
                            out,
                            crate::console_format!(
                                "{} {} {}: readback failed ({})",
                                "{} {} {}: 확인 읽기 실패({})",
                                self.name.as_str(),
                                key.endpoint.as_str(),
                                key.channel,
                                crate::text::bench_error(&e)
                            ),
                        )?;
                        EndState::Unknown
                    }
                }
            } else if commanded {
                EndState::Commanded
            } else {
                EndState::Unknown
            };
            let reason = result.and_then(|r| r.reason.as_ref());
            line(
                out,
                format!(
                    "{} {} {} {}{}",
                    self.name.as_str(),
                    key.endpoint.as_str(),
                    key.channel,
                    crate::output::end_state(state).unwrap_or(
                        hbs_schema::language::StatusWord::Confirmed
                            .text(crate::presentation::language())
                    ),
                    reason
                        .map(|r| format!(
                            " {}{}",
                            r.kind,
                            r.text
                                .as_ref()
                                .map(|text| format!(" · {text}"))
                                .unwrap_or_default()
                        ))
                        .unwrap_or_default()
                ),
            )?;
            let level = match state {
                EndState::Confirmed if commanded => Some(m::Settled::Confirmed),
                EndState::Commanded if channel.confirm.is_none() => Some(m::Settled::Commanded),
                _ => None,
            };
            settlement.all_confirmed &= commanded && state == EndState::Confirmed;
            let Some(level) = level else {
                settlement.may_close = false;
                continue;
            };
            if let Err(e) = store.settle_channel(key, &channel.entry.owner, level) {
                settlement.all_confirmed = false;
                settlement.may_close = false;
                line(
                    out,
                    crate::console_format!(
                        "{} {}: ledger update failed ({})",
                        "{} {}: 기록부 갱신 실패({})",
                        self.name.as_str(),
                        key.channel,
                        crate::text::machine_error(&e)
                    ),
                )?;
            }
        }
        Ok(settlement)
    }
}

pub(crate) fn safe(
    request: &SafeRequest,
    install: &Install,
    root: &StoreRoot,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<SafeCode, CliError> {
    let (_, bench) = load_bench(&request.bench)?;
    super::before_lock(root, err)?;
    let store =
        m::MachineStore::open_writer(root.clone()).map_err(|e| CliError::Machine(Box::new(e)))?;
    let entries = store
        .survivors()
        .map_err(|e| CliError::Machine(Box::new(e)))?;
    let opens = store
        .bus_opens()
        .map_err(|e| CliError::Machine(Box::new(e)))?;
    let mut pending_opens = Vec::new();
    let mut groups = Vec::new();
    let mut confirmed = true;
    for device in &bench.devices {
        let key = m::DeviceKey::for_device(device).map_err(|e| {
            error(hbs_schema::human_text!(
                |lang| "{}: {}",
                "{}: {}",
                device.name.as_str(),
                e.description_in(lang)
            ))
        })?;
        let pending = opens
            .iter()
            .find(|o| o.address == key && o.unit == device.unit);
        if let Some(entry) = pending {
            pending_opens.push((device, entry));
        }
        let matching: Vec<_> = entries
            .iter()
            .filter(|entry| {
                entry
                    .recovery
                    .as_ref()
                    .is_some_and(|p| p.address == key && p.unit == device.unit)
            })
            .collect();
        if !matching.is_empty() {
            groups.push((device, matching));
        } else if pending.is_none() {
            line(
                out,
                crate::console_format!(
                    "{}: no energization ledger entry",
                    "{}: 통전 기록부 항목 없음",
                    device.name.as_str()
                ),
            )?;
        }
    }
    for entry in opens.iter().filter(|entry| {
        entry.bench == bench.name && !pending_opens.iter().any(|(_, found)| *found == *entry)
    }) {
        confirmed = false;
        line(
            out,
            crate::console_format!(
                "{} · bus_on · Safety unconfirmed · no device matches the stored address and unit",
                "{} · bus_on · 안전 미확인 · 저장한 주소와 unit에 해당하는 장비 없음",
                entry.device.as_str()
            ),
        )?;
    }
    if groups.is_empty() && pending_opens.is_empty() {
        if !confirmed {
            return Ok(SafeCode::Unconfirmed);
        }
        line(
            out,
            crate::presentation::label(
                "No energization entry matches an address in this bench",
                "이 벤치에 주소가 일치하는 통전 기록부 항목 없음",
            ),
        )?;
        return Ok(SafeCode::Confirmed);
    }
    let selected = bench.devices.iter().filter(|d| {
        groups.iter().any(|(g, _)| g.name == d.name)
            || pending_opens.iter().any(|(g, _)| g.name == d.name)
    });
    if let Err(why) = super::distinct_ports(selected) {
        for (device, _) in &pending_opens {
            line(
                out,
                crate::console_format!(
                    "{} · bus_on · Safety unconfirmed · {why}",
                    "{} · bus_on · 안전 미확인 · {why}",
                    device.name.as_str()
                ),
            )?;
        }
        for (device, entries) in &groups {
            for entry in entries {
                line(
                    out,
                    crate::console_format!(
                        "{} {}: Unavailable ({why})",
                        "{} {}: 쓸 수 없음({why})",
                        device.name.as_str(),
                        entry.channel.channel
                    ),
                )?;
            }
        }
        return Ok(SafeCode::Unconfirmed);
    }
    let registry = match crate::loader::equipment_registry(&request.bench, install, root, err) {
        Ok(registry) => registry,
        Err(error) => {
            let cause = crate::text::bench_error(&error);
            for (device, _) in &pending_opens {
                line(
                    out,
                    crate::console_format!(
                        "{} · bus_on · Safety unconfirmed · {cause}",
                        "{} · bus_on · 안전 미확인 · {cause}",
                        device.name.as_str()
                    ),
                )?;
            }
            for (device, entries) in &groups {
                for entry in entries {
                    line(
                        out,
                        crate::console_format!(
                            "{} {} {}: Unavailable ({cause})",
                            "{} {} {}: 쓸 수 없음({cause})",
                            device.name.as_str(),
                            entry.channel.endpoint.as_str(),
                            entry.channel.channel
                        ),
                    )?;
                }
            }
            return Ok(SafeCode::Unconfirmed);
        }
    };
    let mut ready = Vec::new();
    for (device, entries) in groups {
        let names = entries
            .iter()
            .map(|e| e.channel.channel.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        match prepare(device, &entries, &registry, install, &store, root, err) {
            Ok(device) => {
                for reason in &device.skipped {
                    confirmed = false;
                    line(out, reason)?;
                }
                ready.push(device);
            }
            Err(e) => {
                confirmed = false;
                line(
                    out,
                    crate::console_format!(
                        "{} [{}]: Unavailable ({})",
                        "{} [{}]: 쓸 수 없음({})",
                        device.name.as_str(),
                        names,
                        crate::text::bench_error(&e)
                    ),
                )?;
            }
        }
    }
    // Dispatch all device rounds before waiting for a reply. Each adapter applies its recorded delays.
    let mut started = Vec::new();
    for mut device in ready {
        match device.start() {
            Ok(()) => started.push(device),
            Err(e) => {
                confirmed = false;
                let label = device.label();
                line(
                    out,
                    crate::console_format!(
                        "{label}: Unavailable ({})",
                        "{label}: 쓸 수 없음({})",
                        crate::text::bench_error(&e)
                    ),
                )?;
                if let Err(failure) = device.host.finish(Ok(()), err) {
                    line(
                        out,
                        crate::console_format!(
                            "{label}: could not confirm termination ({})",
                            "{label}: 종료 확인 실패({})",
                            crate::text::bench_error(&failure)
                        ),
                    )?;
                }
            }
        }
    }
    for mut device in started {
        let result = device.settle(&store, registry.snapshot.registry.units(), out, err);
        let close = if result.as_ref().is_ok_and(|s| s.may_close) {
            connection::close(&mut device.host.link, &device.name, &device.handle, err)
        } else {
            // EOF must still find the stored plan for every unsettled device.
            Ok(())
        };
        let label = device.label();
        let done = device.host.finish(close, err);
        for part in [result.map(|s| s.all_confirmed), done.map(|()| true)] {
            match part {
                Ok(ok) => confirmed &= ok,
                Err(e) => {
                    confirmed = false;
                    line(
                        out,
                        crate::console_format!(
                            "{label}: Unavailable ({})",
                            "{label}: 쓸 수 없음({})",
                            crate::text::bench_error(&e)
                        ),
                    )?;
                }
            }
        }
    }
    for (device, intent) in &pending_opens {
        match super::bus_open::verify(intent, device, &registry, install, &store, root, err) {
            Ok(state) => {
                line(
                    out,
                    format!(
                        "{} · bus_on · {}",
                        device.name.as_str(),
                        crate::output::end_state(state).unwrap_or(
                            hbs_schema::language::StatusWord::SafeConfirmed
                                .text(crate::presentation::language())
                        )
                    ),
                )?;
                confirmed &= state == EndState::Confirmed;
            }
            Err(e) => {
                confirmed = false;
                line(
                    out,
                    crate::console_format!(
                        "{} · bus_on · Safety unconfirmed · {}",
                        "{} · bus_on · 안전 미확인 · {}",
                        device.name.as_str(),
                        crate::text::bench_error(&e)
                    ),
                )?;
            }
        }
    }
    Ok(if confirmed {
        SafeCode::Confirmed
    } else {
        SafeCode::Unconfirmed
    })
}

fn prepare<'a>(
    device: &Device,
    entries: &[&'a m::Survivor],
    registry: &'a Registered,
    install: &Install,
    store: &m::MachineStore,
    root: &StoreRoot,
    err: &mut dyn Write,
) -> Result<Ready<'a>, CliError> {
    let plan = entries
        .first()
        .and_then(|e| e.recovery.as_ref())
        .ok_or_else(|| error(hbs_schema::human_text!("No safety plan", "안전 계획 없음")))?;
    let target = &plan.open_target;
    for entry in entries {
        let p = entry
            .recovery
            .as_ref()
            .ok_or_else(|| error(hbs_schema::human_text!("No safety plan", "안전 계획 없음")))?;
        if p.driver != device.driver.value {
            return Err(error(hbs_schema::human_text!(
                "Driver mismatch: {}, {}",
                "드라이버가 다름: {}, {}",
                p.driver.as_str(),
                device.driver.value.as_str()
            )));
        }
        if &p.open_target != target
            || p.type_id != plan.type_id
            || p.revision != plan.revision
            || p.expected != plan.expected
            || entry.owner != entries[0].owner
        {
            return Err(error(hbs_schema::human_text!(
                "Device ledger entries refer to different runs or plans",
                "장비의 기록부 항목들이 서로 다른 실행이나 계획을 가리킴"
            )));
        }
    }
    let d = BenchDriver::select(
        device,
        &registry.drivers,
        &registry.packs,
        &registry.snapshot.registry,
        install,
    )?;
    let units = registry.snapshot.registry.units();
    target::saved(target, d.schema().target, units)?;
    if d.declaration.id != plan.type_id {
        return Err(error(hbs_schema::human_text!(
            "Recorded device type differs",
            "기록된 장비 타입이 다름"
        )));
    }
    let mut open = d.open_request(target, units)?;
    open.mode = hbs_wire::Known::Known(device::OpenMode::SafeOnly);
    let mut host = DriverHost::start(
        std::slice::from_ref(&d),
        root,
        format!("safe:{}", device.name.as_str()),
        err,
    )?;
    let checked = (|| {
        let entries_now = store
            .survivors()
            .map_err(|e| CliError::Machine(Box::new(e)))?;
        let current: Vec<_> = entries_now
            .iter()
            .filter(|e| {
                e.intent == m::IntentKind::Energize
                    && e.recovery
                        .as_ref()
                        .is_some_and(|p| p.address == plan.address && p.unit == plan.unit)
            })
            .collect();
        if current != entries {
            return Err(error(hbs_schema::human_text!(
                "The energization ledger changed while acquiring the lock",
                "잠금을 받는 동안 통전 기록부가 바뀜"
            )));
        }
        let endpoints = entries
            .iter()
            .map(|e| e.channel.endpoint.as_str())
            .collect::<Vec<_>>();
        let facts = host.open(&d, open, &endpoints, units, err)?;
        for expected in [&plan.expected, &device.expect] {
            if let IdentityState::Mismatched { gaps } =
                hbs_bench::identity_state(expected, &facts.reported)
            {
                return Err(error(hbs_schema::human_text!(
                    "Identity mismatch: {}",
                    "신원 불일치: {}",
                    crate::text::identity_gaps(&gaps)
                )));
            }
        }
        let kind = registry
            .snapshot
            .registry
            .type_by_id(&plan.type_id)
            .ok_or_else(|| {
                error(hbs_schema::human_text!(
                    "Missing recorded type",
                    "기록된 타입 없음"
                ))
            })?;
        let mut channels = Vec::new();
        let mut actions = Vec::new();
        let mut skipped = Vec::new();
        for entry in entries {
            let key = &entry.channel;
            let p = entry.recovery.as_ref().ok_or_else(|| {
                error(hbs_schema::human_text!("No safety plan", "안전 계획 없음"))
            })?;
            let check = (|| {
                let ep = facts.endpoint(&key.endpoint).ok_or_else(|| {
                    error(hbs_schema::human_text!(
                        "Missing recorded endpoint",
                        "기록된 끝점 없음"
                    ))
                })?;
                if !ep.channels.contains(&key.channel) {
                    return Err(error(hbs_schema::human_text!(
                        "{}: channel was not reported",
                        "{}: 보고된 채널이 아님",
                        key.channel
                    )));
                }
                if p.actions.is_empty() {
                    return Err(error(hbs_schema::human_text!(
                        "{}: position has no target action",
                        "{}: 목표 동작 없는 위치",
                        key.channel
                    )));
                }
                let targets = p.actions.iter().map(|a| &a.target).collect::<Vec<_>>();
                RecoveryConfirmation::for_plan(
                    &key.role,
                    kind,
                    p.position.as_ref(),
                    &targets,
                    &ep.groups,
                    units,
                )
                .map_err(CliError::Engine)
            })();
            let confirm = match check {
                Ok(confirm) => confirm,
                Err(e) => {
                    skipped.push(crate::console_format!(
                        "{} {} {}: Unavailable ({})",
                        "{} {} {}: 쓸 수 없음({})",
                        device.name.as_str(),
                        key.endpoint.as_str(),
                        key.channel,
                        crate::text::bench_error(&e)
                    ));
                    continue;
                }
            };
            let ep = facts.endpoint(&key.endpoint).ok_or_else(|| {
                error(hbs_schema::human_text!(
                    "Missing recorded endpoint",
                    "기록된 끝점 없음"
                ))
            })?;
            channels.push(Channel { entry, confirm });
            host.link
                .bind_role(
                    &device.name,
                    key.role.clone(),
                    reply::Opened {
                        device: facts.device.clone(),
                        endpoint: key.endpoint.as_str().into(),
                        channel: key.channel.clone(),
                        ratings: ep.ratings.clone(),
                        groups: ep.groups.clone(),
                    },
                )
                .map_err(CliError::Link)?;
            for a in &p.actions {
                actions.push((
                    a.order,
                    device::SafePlanEntry {
                        endpoint: key.endpoint.as_str().into(),
                        channel: key.channel.clone(),
                        target: a.target.as_str().into(),
                        delay_ms: a.delay_ms,
                        grace_ms: a.grace_ms,
                    },
                ));
            }
        }
        if actions.is_empty() {
            return Err(error(skipped.join("\n")));
        }
        actions.sort_by_key(|(order, _)| *order);
        if actions.windows(2).any(|pair| pair[0].0 == pair[1].0) {
            return Err(error(hbs_schema::human_text!(
                "Duplicate safety order in the ledger",
                "기록부에 중복된 안전 순번"
            )));
        }
        let deadline_ms = actions
            .iter()
            .try_fold(crate::CALL_DEADLINE_MS, |limit, (_, a)| {
                a.delay_ms
                    .checked_add(a.grace_ms)?
                    .checked_add(crate::CALL_DEADLINE_MS)
                    .map(|ms| limit.max(ms))
            })
            .ok_or_else(|| {
                error(hbs_schema::human_text!(
                    "Safety plan deadline exceeded",
                    "안전 계획 기한 초과"
                ))
            })?;
        let message = connection::exchange(
            &mut host.link,
            &device.name,
            ControlRequest::SafePlan(device::SafePlan {
                device: facts.device.clone(),
                revision: plan.revision,
                plan: actions.into_iter().map(|(_, a)| a).collect(),
            }),
            err,
        )?;
        let stored = reply::stored(&message, plan.revision);
        if stored != ExchangeOutcome::Done {
            return Err(error(hbs_schema::human_text!(
                "Store safety plan: {}",
                "안전 계획 저장: {}",
                crate::text::exchange_error(&stored)
            )));
        }
        host.link
            .bind_device(
                &device.name,
                DeviceBinding {
                    name: device.name.clone(),
                    handle: facts.device.clone(),
                    channels: channels
                        .iter()
                        .map(|c| {
                            (
                                c.entry.channel.endpoint.as_str().into(),
                                c.entry.channel.channel.clone(),
                            )
                        })
                        .collect(),
                },
            )
            .map_err(CliError::Link)?;
        Ok((facts.device, channels, deadline_ms, skipped))
    })();
    match checked {
        Ok((handle, channels, deadline_ms, skipped)) => Ok(Ready {
            host,
            name: device.name.clone(),
            handle,
            channels,
            deadline_ms,
            skipped,
        }),
        Err(e) => host.finish(Err(e), err),
    }
}
