//! Standalone recovery replays only the plans recorded by the interrupted run.
//!
//! `hbs safe --bench <file>` writes what it did as lines; the engine's `bench.recover` (FX-SAFE,
//! `hbs_wire.md` 29.1) runs the same path and answers with the same facts as a [`Report`]. One
//! path: the report is filled where a line is written, and nothing in it is made elsewhere.
use super::{BenchDriver, DriverHost, connection, error, line, localized, target};
use crate::{CliError, Install, SafeCode, SafeRequest, loader::Registered};
use hbs_bench::{Device, IdentityState};
use hbs_engine::{ExchangeOutcome, Input, RecoveryConfirmation, SafetyEffect, SafetyInput};
use hbs_link::{ControlRequest, DeviceBinding, LinkEvent, reply};
use hbs_machine_store::{read::StoreRoot, write as m};
use hbs_record::EndState;
use hbs_schema::{Name, UnitTable, language::LocalizedText};
use hbs_wire::{Known, control as c, device};
use std::{
    io::Write,
    path::Path,
    time::{Duration, Instant},
};

/// What a recovery did for each energize intent of the bench file's addresses, and for each
/// one of its bench that no device of the file matched, in the order the lines say it. The
/// engine sends it as the answer of `bench.recover`; the console command leaves it.
#[derive(Debug, Default)]
pub(crate) struct Report {
    channels: Vec<c::RecoveredChannel>,
    buses: Vec<c::RecoveredBus>,
    faults: Vec<c::RecoveryFault>,
}
fn words(text: LocalizedText) -> Box<c::ErrorReason> {
    Box::new(c::ErrorReason {
        english: text.english,
        korean: text.korean,
    })
}
fn outcome(state: EndState) -> Known<c::ChannelOutcome> {
    Known::Known(match state {
        EndState::Confirmed => c::ChannelOutcome::Confirmed,
        EndState::Commanded => c::ChannelOutcome::Commanded,
        EndState::Failed => c::ChannelOutcome::Failed,
        EndState::Unknown => c::ChannelOutcome::Unknown,
    })
}
impl Report {
    fn channel(
        &mut self,
        key: &m::ChannelKey,
        state: Option<EndState>,
        settled: bool,
        detail: Option<String>,
        reason: Option<LocalizedText>,
    ) {
        self.channels.push(c::RecoveredChannel {
            bench: key.bench.as_str().into(),
            device: key.device.as_str().into(),
            endpoint: key.endpoint.as_str().into(),
            channel: key.channel.clone(),
            role: key.role.as_str().into(),
            outcome: state.map(outcome),
            settled,
            detail,
            reason: reason.map(words),
        });
    }
    /// The channels of `entries` this report does not hold yet, with no end state and `why`.
    fn unreached(&mut self, entries: &[&m::Survivor], why: &LocalizedText) {
        for entry in entries {
            let key = &entry.channel;
            let held = self.channels.iter().any(|c| {
                c.bench == key.bench.as_str()
                    && c.device == key.device.as_str()
                    && c.endpoint == key.endpoint.as_str()
                    && c.channel == key.channel
                    && c.role == key.role.as_str()
            });
            if !held {
                self.channel(key, None, false, None, Some(why.clone()));
            }
        }
    }
    fn bus(&mut self, device: &Name, state: Option<EndState>, reason: Option<LocalizedText>) {
        self.buses.push(c::RecoveredBus {
            device: device.as_str().into(),
            outcome: state.map(outcome),
            reason: reason.map(words),
        });
    }
    fn fault(&mut self, device: &Name, reason: LocalizedText) {
        self.faults.push(c::RecoveryFault {
            device: device.as_str().into(),
            reason: words(reason),
        });
    }
    /// The answer: `all_confirmed` is the console's exit 0.
    pub(crate) fn finish(self, code: SafeCode) -> c::RecoveryReport {
        c::RecoveryReport {
            all_confirmed: code == SafeCode::Confirmed,
            channels: self.channels,
            buses: self.buses,
            faults: self.faults,
        }
    }
}

/// A channel `prepare` could not plan, with the line that says so and its cause.
struct Skipped {
    key: m::ChannelKey,
    line: LocalizedText,
    cause: LocalizedText,
}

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
    /// Whether `prepare` left out a channel of this device.
    skipped: bool,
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
    fn entries(&self) -> Vec<&m::Survivor> {
        self.channels.iter().map(|channel| channel.entry).collect()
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
        report: &mut Report,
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
                    err.write_all(&bytes).map_err(|e| super::not_written(&e))?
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
                        return Err(error(crate::text::exchange_error_text(&outcome)));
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
            all_confirmed: !self.skipped,
            may_close: !self.skipped,
        };
        for channel in &self.channels {
            let key = &channel.entry.channel;
            let result = answers
                .iter()
                .find(|r| r.endpoint == key.endpoint.as_str() && r.channel == key.channel);
            let commanded = result.is_some_and(|r| r.commanded == Some(true));
            let mut cause = None;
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
                        crate::link_schema::called(confirm.kind(), &confirm.reading().name)
                            .as_ref(),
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
                        cause = Some(hbs_schema::human_text!(
                            |lang| "readback failed ({})",
                            "확인 읽기 실패({})",
                            crate::text::bench_error_in(lang, &e)
                        ));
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
            // The adapter's own words for the channel, as the line shows them.
            let detail = reason.map(|r| {
                format!(
                    "{}{}",
                    r.kind,
                    r.text
                        .as_ref()
                        .map(|text| format!(" · {text}"))
                        .unwrap_or_default()
                )
            });
            let level = match state {
                EndState::Confirmed if commanded => Some(m::Settled::Confirmed),
                EndState::Commanded if channel.confirm.is_none() => Some(m::Settled::Commanded),
                _ => None,
            };
            settlement.all_confirmed &= commanded && state == EndState::Confirmed;
            let Some(level) = level else {
                settlement.may_close = false;
                report.channel(key, Some(state), false, detail, cause);
                continue;
            };
            match store.settle_channel(key, &channel.entry.owner, level) {
                Ok(()) => report.channel(key, Some(state), true, detail, cause),
                Err(e) => {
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
                    let cause = hbs_schema::human_text!(
                        |lang| "ledger update failed ({})",
                        "기록부 갱신 실패({})",
                        crate::text::machine_error_in(lang, &e)
                    );
                    report.channel(key, Some(state), false, detail, Some(cause));
                }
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
    recover(
        &request.bench,
        install,
        root,
        out,
        err,
        &mut Report::default(),
    )
}

/// `hbs safe --bench <file>`, its lines written to `out` and `err` and its facts to `report`.
/// An error is the command's own (exit 2): the bench file, the store before any device.
pub(crate) fn recover(
    bench_file: &Path,
    install: &Install,
    root: &StoreRoot,
    out: &mut dyn Write,
    err: &mut dyn Write,
    report: &mut Report,
) -> Result<SafeCode, CliError> {
    // The engine's `bench.recover` reads both layers too, unchecked: it carries no digest
    // (`hbs_wire.md` "P2-C").
    let bench = super::layers::load(
        bench_file,
        None,
        &hbs_files::bench_layers::LocalExpect::Unchecked,
        super::layers::Said::Console(&mut *err),
    )?
    .bench;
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
        // A device neither layer gives an address matches no ledger entry: an entry of this
        // bench that only it could have matched stays unmatched below (ADR 0057).
        let Some(key) = m::DeviceKey::for_device(device) else {
            line(
                out,
                crate::console_format!(
                    "{}: {}",
                    "{}: {}",
                    device.name.as_str(),
                    super::layers::no_address_in(crate::presentation::language())
                ),
            )?;
            continue;
        };
        let key = key.map_err(|e| {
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
    // FX-SAFE fix F1 and F6: an energize entry the ledger recorded for this bench that no
    // device of the file matched (another address or unit, a device the file no longer has, no
    // recorded plan) is safety unconfirmed: a line with the entry and why, no end state in the
    // answer, and exit 4, as a bus-open intent no device matches.
    for entry in entries.iter().filter(|entry| {
        entry.intent == m::IntentKind::Energize
            && entry.channel.bench == bench.name
            && !groups.iter().any(|(_, matched)| matched.contains(entry))
    }) {
        let why = if entry.recovery.is_none() {
            hbs_schema::human_text!("No safety plan", "안전 계획 없음")
        } else {
            hbs_schema::human_text!(
                "no device matches the stored address and unit",
                "저장한 주소와 unit에 해당하는 장비 없음"
            )
        };
        confirmed = false;
        let said = why.text(crate::presentation::language());
        let key = &entry.channel;
        line(
            out,
            crate::console_format!(
                "{} {} {} · Safety unconfirmed · {said}",
                "{} {} {} · 안전 미확인 · {said}",
                key.device.as_str(),
                key.endpoint.as_str(),
                key.channel
            ),
        )?;
        report.channel(key, None, false, None, Some(why));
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
        report.bus(
            &entry.device,
            None,
            Some(hbs_schema::human_text!(
                "no device matches the stored address and unit",
                "저장한 주소와 unit에 해당하는 장비 없음"
            )),
        );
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
    if let Err(cause) = super::distinct_ports(selected) {
        let why = cause.text(crate::presentation::language());
        for (device, _) in &pending_opens {
            line(
                out,
                crate::console_format!(
                    "{} · bus_on · Safety unconfirmed · {why}",
                    "{} · bus_on · 안전 미확인 · {why}",
                    device.name.as_str()
                ),
            )?;
            report.bus(&device.name, None, Some(cause.clone()));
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
            report.unreached(entries, &cause);
        }
        return Ok(SafeCode::Unconfirmed);
    }
    let registry = match crate::loader::equipment_registry(bench_file, install, root, err) {
        Ok(registry) => registry,
        Err(error) => {
            let cause = crate::text::bench_error(&error);
            let both = localized(&error);
            for (device, _) in &pending_opens {
                line(
                    out,
                    crate::console_format!(
                        "{} · bus_on · Safety unconfirmed · {cause}",
                        "{} · bus_on · 안전 미확인 · {cause}",
                        device.name.as_str()
                    ),
                )?;
                report.bus(&device.name, None, Some(both.clone()));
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
                report.unreached(entries, &both);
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
        let mut skipped = Vec::new();
        let place = Place {
            registry: &registry,
            install,
            store: &store,
            root,
        };
        match prepare(device, &entries, place, err, &mut skipped) {
            Ok(device) => {
                for skip in &skipped {
                    confirmed = false;
                    line(out, skip.line.text(crate::presentation::language()))?;
                    report.channel(&skip.key, None, false, None, Some(skip.cause.clone()));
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
                // A channel left out has its own cause; the device's error is every other's.
                for skip in skipped {
                    report.channel(&skip.key, None, false, None, Some(skip.cause));
                }
                report.unreached(&entries, &localized(&e));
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
                report.unreached(&device.entries(), &localized(&e));
                let name = device.name.clone();
                if let Err(failure) = device.host.finish(Ok(()), err) {
                    line(
                        out,
                        crate::console_format!(
                            "{label}: could not confirm termination ({})",
                            "{label}: 종료 확인 실패({})",
                            crate::text::bench_error(&failure)
                        ),
                    )?;
                    report.fault(
                        &name,
                        hbs_schema::human_text!(
                            |lang| "{}: could not confirm termination ({})",
                            "{}: 종료 확인 실패({})",
                            label,
                            crate::text::bench_error_in(lang, &failure)
                        ),
                    );
                }
            }
        }
    }
    for mut device in started {
        let result = device.settle(&store, registry.snapshot.registry.units(), out, err, report);
        if let Err(e) = &result {
            report.unreached(&device.entries(), &localized(e));
        }
        let close = if result.as_ref().is_ok_and(|s| s.may_close) {
            connection::close(&mut device.host.link, &device.name, &device.handle, err)
        } else {
            // EOF must still find the stored plan for every unsettled device.
            Ok(())
        };
        let label = device.label();
        let name = device.name.clone();
        let answered = result.is_ok();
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
                    // A failed settlement is in its channels already; closing and ending the
                    // adapter come after their results.
                    if answered {
                        report.fault(
                            &name,
                            hbs_schema::human_text!(
                                |lang| "{}: Unavailable ({})",
                                "{}: 쓸 수 없음({})",
                                label,
                                crate::text::bench_error_in(lang, &e)
                            ),
                        );
                    }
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
                report.bus(&device.name, Some(state), None);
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
                report.bus(&device.name, None, Some(localized(&e)));
            }
        }
    }
    Ok(if confirmed {
        SafeCode::Confirmed
    } else {
        SafeCode::Unconfirmed
    })
}

/// What every device of one recovery is prepared with.
#[derive(Clone, Copy)]
struct Place<'a> {
    registry: &'a Registered,
    install: &'a Install,
    store: &'a m::MachineStore,
    root: &'a StoreRoot,
}

/// Opens `device` safe-only, checks it against its ledger entries and stores their plan. A
/// channel that cannot be planned goes to `skipped` and the others go on.
fn prepare<'a>(
    device: &Device,
    entries: &[&'a m::Survivor],
    place: Place<'a>,
    err: &mut dyn Write,
    skipped: &mut Vec<Skipped>,
) -> Result<Ready<'a>, CliError> {
    let Place {
        registry,
        install,
        store,
        root,
    } = place;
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
                    skipped.push(Skipped {
                        key: key.clone(),
                        line: hbs_schema::human_text!(
                            |lang| "{} {} {}: Unavailable ({})",
                            "{} {} {}: 쓸 수 없음({})",
                            device.name.as_str(),
                            key.endpoint.as_str(),
                            key.channel,
                            crate::text::bench_error_in(lang, &e)
                        ),
                        cause: localized(&e),
                    });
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
                        session_id: None,
                    },
                ));
            }
        }
        if actions.is_empty() {
            return Err(error(LocalizedText::render(|lang| {
                skipped
                    .iter()
                    .map(|skip| skip.line.text(lang))
                    .collect::<Vec<_>>()
                    .join("\n")
            })));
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
                |lang| "Store safety plan: {}",
                "안전 계획 저장: {}",
                crate::text::exchange_error_in(lang, &stored)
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
        Ok((facts.device, channels, deadline_ms))
    })();
    match checked {
        Ok((handle, channels, deadline_ms)) => Ok(Ready {
            host,
            name: device.name.clone(),
            handle,
            channels,
            deadline_ms,
            skipped: !skipped.is_empty(),
        }),
        Err(e) => host.finish(Err(e), err),
    }
}
