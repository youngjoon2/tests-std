pub(super) mod commands;
use super::interactive::{Activity, Live, Verified};
use super::service::{Command, Input as Mail, Request};
use hbs_wire::{Known, control as c};
// The CLI owns time, IO and persistence. All equipment calls come from the engine guard.
use super::{
    DriverHost, error,
    execute::{Bound, Route},
};
use crate::{CliError, session::Host};
use hbs_bench::Bench;
use hbs_catalog::Registry;
use hbs_engine::{
    ArmRequest, CallReply, ConnectionFailure, Effect, Engine, ExchangeOutcome, Input, Outstanding,
    SafetyEffect, SafetyInput, UnknownCause,
};
use hbs_link::{ControlRequest, LinkEvent, Ticket, intake::Taken, reply, session::Answer};
use hbs_machine_store::write::MachineStore;
use hbs_record::{ArmState, EventBody, StreamRef};
use hbs_schema::{ClockName, Detail, Name, Nanos, TimeSpan};
use hbs_wire::device;
use std::{
    collections::{BTreeSet, VecDeque},
    task::Poll,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

fn safety(input: SafetyInput) -> Input {
    Input::Safety(Box::new(input))
}
fn detail(kind: &str, text: impl Into<String>) -> Detail {
    Detail {
        kind: kind.into(),
        text: Some(text.into()),
    }
}
enum StreamRequest {
    Subscribe(StreamRef, Option<hbs_link::ReadingDeclaration>),
    Mark(StreamRef),
}
struct Pending {
    ticket: Ticket,
    device: Name,
    sent: Nanos,
    stream: Option<StreamRequest>,
}
enum Output<'a, 'e, 'w> {
    Cli(&'a mut Host<'e, 'w>),
    Live(&'a mut Live<'e>),
}
struct Drive<'a, 'e, 'w> {
    host: Output<'a, 'e, 'w>,
    equipment: &'a mut DriverHost,
    bench: &'a Bench,
    registry: &'a Registry,
    commands: crate::packs::command::host::Host,
    store: &'a MachineStore,
    bound: &'a mut Bound,
    engine: Engine,
    effects: VecDeque<Effect>,
    pending: Vec<Pending>,
    safety_pending: BTreeSet<Name>,
    not_written: BTreeSet<Name>,
    lost: BTreeSet<Name>,
    awaiting_loss: BTreeSet<Name>,
    timers: BTreeSet<Nanos>,
    streams: Vec<(StreamRef, Name)>,
    credit: Option<(Name, String)>,
    arm_after_store: Option<Vec<Name>>,
    refused: bool,
    emergency: bool,
    record_error: Option<CliError>,
    /// The end on the engine clock of the wait of the person line the client's person is asked
    /// (FX-ASK2), while it is asked.
    asked: Option<Nanos>,
}
pub(super) fn run(
    host: &mut Host<'_, '_>,
    equipment: &mut DriverHost,
    environment: super::execute::BenchContext<'_>,
    bound: &mut Bound,
    engine: Engine,
) -> Result<(), CliError> {
    let mut drive = begin(Output::Cli(host), equipment, environment, bound, engine)?;
    let result = drive.drive();
    drop(drive);
    result.and(host.power.changed(false))
}
pub(super) fn interactive(
    live: &mut Live<'_>,
    equipment: &mut DriverHost,
    store: &MachineStore,
    bound: &mut Bound,
    engine: Engine,
) -> Result<(), CliError> {
    let selection = live.selection;
    let environment = super::execute::BenchContext {
        commands: Vec::new(),
        bench: &selection.bench,
        registry: &selection.registry.snapshot.registry,
        store,
    };
    begin(Output::Live(live), equipment, environment, bound, engine)?.drive()
}
fn begin<'a, 'e, 'w>(
    host: Output<'a, 'e, 'w>,
    equipment: &'a mut DriverHost,
    environment: super::execute::BenchContext<'a>,
    bound: &'a mut Bound,
    mut engine: Engine,
) -> Result<Drive<'a, 'e, 'w>, CliError> {
    let super::execute::BenchContext {
        commands,
        bench,
        registry,
        store,
    } = environment;
    let now = equipment.link.now().map_err(CliError::Link)?;
    let effects = engine
        .handle(safety(SafetyInput::SessionOpened {
            now,
            session: bound.session.clone(),
        }))
        .map_err(CliError::Engine)?;
    let waiting = effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::Safety(SafetyEffect::StorePlan { device, .. }) => Some(device.clone()),
            _ => None,
        })
        .collect();
    Ok(Drive {
        host,
        equipment,
        bench,
        registry,
        store,
        commands: commands::host(commands),
        bound,
        engine,
        effects: effects.into(),
        pending: Vec::new(),
        safety_pending: BTreeSet::new(),
        not_written: BTreeSet::new(),
        lost: BTreeSet::new(),
        awaiting_loss: BTreeSet::new(),
        timers: BTreeSet::new(),
        streams: Vec::new(),
        credit: None,
        arm_after_store: Some(waiting),
        refused: false,
        emergency: false,
        record_error: None,
        asked: None,
    })
}

impl Drive<'_, '_, '_> {
    fn now(&self) -> Result<Nanos, CliError> {
        self.equipment.link.now().map_err(CliError::Link)
    }
    fn input(&mut self, input: Input) -> Result<(), CliError> {
        self.effects
            .extend(self.engine.handle(input).map_err(CliError::Engine)?);
        Ok(())
    }
    fn run_bridge(&self) -> Option<std::sync::Arc<crate::run_bridge::RunBridge>> {
        match &self.host {
            Output::Cli(host) => host.bridge.clone(),
            Output::Live(live) => live.running.as_ref().map(|r| r.bridge.clone()),
        }
    }
    fn send_debug_position(&self) -> Result<(), CliError> {
        if let Some(bridge) = self.run_bridge() {
            bridge.observed(&self.engine).map_err(CliError::Engine)?;
        }
        Ok(())
    }
    /// FX-ASK2: the engine no longer asks the person line it asked (its wait ends at `asked` on
    /// the engine clock, which is real here) once its wait is not the engine's outstanding one
    /// any more (the line took an answer or reached its limit, or a stop, a pause, a lost port or
    /// safing withdrew it), the debugger holds the run, or the run finished. The client is told
    /// (`run.person_ended`).
    fn person_watch(&mut self) {
        let Some(until) = self.asked else {
            return;
        };
        // The simulation session's judgment of a held run (FX-ASK3 F5): one function for both.
        let held = crate::run_bridge::debugger_holds(&self.engine);
        if self.engine.is_finished() || held || self.engine.waiting_until() != Some(until) {
            self.person_ended();
        }
    }
    fn person_ended(&mut self) {
        if self.asked.take().is_some()
            && let Some(bridge) = self.run_bridge()
        {
            bridge.person_closed();
        }
    }
    fn route(&self, role: &Name) -> Result<&Route, CliError> {
        self.bound
            .routes
            .iter()
            .find(|r| r.role == *role)
            .ok_or_else(|| {
                error(hbs_schema::human_text!(
                    "No open device for role {}",
                    "역할 {}의 열린 장비 없음",
                    role.as_str()
                ))
            })
    }
    fn drive(&mut self) -> Result<(), CliError> {
        loop {
            if let Some(effect) = self.effects.pop_front() {
                if matches!(effect, Effect::Finished(_)) {
                    self.send_debug_position()?;
                    self.person_watch();
                    if self.finish_round()? {
                        break;
                    }
                    continue;
                }
                self.effect(effect)?;
                continue;
            }
            self.send_debug_position()?;
            self.person_watch();
            if let Output::Live(live) = &mut self.host
                && self.record_error.is_none()
                && !self.emergency
                && let Err(e) = live.finish_manual(false)
            {
                self.storage_failed(e)?;
                continue;
            }
            if let Some((device, subscription)) = self.credit.take() {
                let sent = self.equipment.link.control(
                    &device,
                    ControlRequest::Credit(device::Credit {
                        subscription,
                        credit: 1,
                    }),
                );
                self.sent(sent, false)?;
            }
            if matches!(self.host, Output::Cli(_))
                && self.refused
                && !self.emergency
                && self.awaiting_loss.is_empty()
            {
                break;
            }
            let now = self.now()?;
            if self.commands.deadline().is_some_and(|at| at <= now) {
                self.command_expired(now)?;
                continue;
            }
            if self.timers.first().is_some_and(|at| *at <= now) {
                self.timers.retain(|at| *at > now);
                self.input(safety(SafetyInput::Wake { now }))?;
                continue;
            }
            // The engine's own outstanding wait, never a copy: the engine withdraws a wait
            // without an effect (a stop, a pause, a resume, safing), and a time for a withdrawn
            // wait is an input it refuses (`hbs_engine.md` 4.1, FX-BENCH F1).
            if self.engine.waiting_until().is_some_and(|at| at <= now) {
                self.input(Input::TimeReached { now })?;
                continue;
            }
            if self.arm_after_store.as_ref().is_some_and(Vec::is_empty)
                && self.awaiting_loss.is_empty()
            {
                self.arm_after_store = None;
                if let Output::Live(live) = &mut self.host {
                    let preview = self.engine.bench_arm_preview().map_err(CliError::Engine)?;
                    super::observation::arm_preview(&mut live.report, preview)?;
                    live.publish()?;
                    if let Some(id) = live.normal.take() {
                        live.reply(id);
                    }
                    continue;
                }
                let seconds = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_err(|_| super::clock_before_epoch())?
                    .as_secs();
                let request = ArmRequest {
                    human_requested: false,
                    permit: self.bound.permit.clone(),
                    fingerprint: self.bound.session.fingerprint.clone(),
                    utc_seconds: i64::try_from(seconds).map_err(|_| {
                        error(hbs_schema::human_text!(
                            "UTC is out of range",
                            "UTC 범위 초과"
                        ))
                    })?,
                    approve_unreadable_protection: Vec::new(),
                    approve_unverified_safety: Vec::new(),
                };
                self.input(safety(SafetyInput::Arm { now, request }))?;
                continue;
            }
            let due = self
                .timers
                .first()
                .copied()
                .into_iter()
                .chain(self.engine.waiting_until())
                .chain(self.commands.deadline())
                .min();
            let delay = due
                .map(|at| Duration::from_nanos(at.0.saturating_sub(now.0)))
                .unwrap_or(Duration::from_millis(crate::CALL_DEADLINE_MS));
            let host = &mut self.host;
            let packs = &mut self.commands;
            let event = self
                .equipment
                .link
                .next_with_pack(
                    delay,
                    |_, cx| {
                        let control = match host {
                            Output::Cli(host) => host
                                .bridge
                                .as_ref()
                                .map_or(Poll::Pending, |b| b.poll_signal(cx).map(Activity::Signal)),
                            Output::Live(live) => live.poll(cx),
                        };
                        control.map(Err)
                    },
                    Ok,
                    |cx| packs.poll(cx).map(|p| Err(Activity::Pack(Box::new(p)))),
                )
                .map_err(CliError::Link)?;
            if let Some(event) = event {
                match event {
                    Ok(link) => self.event(link)?,
                    Err(Activity::Pack(w)) => self.command_event(*w, self.now()?)?,
                    // A completed but unconfirmed round already exhausted host safing.
                    // Preserve its evidence for close_bound and let adapter EOF run the saved plan.
                    Err(Activity::Mail(Mail::Lost(reason)))
                        if matches!(&self.host, Output::Live(live)
                        if live.running.is_none() && !live.armed && matches!(live.report.state,
                            Known::Known(c::BenchPhase::SafeCommanded | c::BenchPhase::SafeUnconfirmed))) =>
                    {
                        if let Output::Live(live) = &mut self.host {
                            live.idle_loss = Some(reason);
                        }
                        break;
                    }
                    Err(Activity::Mail(mail)) => self.mail(mail)?,
                    Err(Activity::Verified(value)) => self.verified(*value)?,
                    Err(Activity::Signal(signal)) => {
                        if let Output::Live(live) = &mut self.host {
                            if matches!(signal, crate::run_bridge::Signal::Lost(_)) {
                                // The mailbox reports actual channel loss once, also while idle.
                                if live.shutdown {
                                    continue;
                                }
                                live.shutdown = true;
                            }
                            if matches!(
                                signal,
                                crate::run_bridge::Signal::Console(
                                    crate::ConsoleSignal::Close
                                        | crate::ConsoleSignal::Logoff
                                        | crate::ConsoleSignal::Shutdown
                                )
                            ) {
                                live.shutdown = true;
                            }
                            // A debug control and a person's answer (FX-ASK2) are no stop.
                            if !matches!(
                                signal,
                                crate::run_bridge::Signal::Debug
                                    | crate::run_bridge::Signal::Person
                            ) {
                                live.invalidate_work();
                            }
                        }
                        let now = self.now()?;
                        let bridge = self.run_bridge();
                        self.effects.extend(
                            signal
                                .apply(now, &mut self.engine, bridge.as_deref())
                                .map_err(CliError::Engine)?,
                        );
                    }
                }
                continue;
            }
        }
        match self.record_error.take() {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }
    fn storage_failed(&mut self, e: CliError) -> Result<(), CliError> {
        if self.record_error.is_none() {
            let cause = detail("record_failed", format!("{e:?}"));
            self.record_error = Some(e);
            self.emergency = true;
            self.arm_after_store = None;
            if !self.engine.is_finished() {
                self.input(safety(SafetyInput::RecordFailed {
                    now: self.now()?,
                    detail: cause,
                }))?;
            }
        }
        Ok(())
    }
    fn effect(&mut self, effect: Effect) -> Result<(), CliError> {
        let now = self.now()?;
        match effect {
            Effect::Command(c) => self.command_effect(*c, now)?,
            Effect::Record(body) => {
                if let EventBody::EndState(end) = &body
                    && !self.equipment.bus_opens.is_empty()
                    && let Err(e) = super::bus_open::end_state(
                        &mut self.equipment.bus_opens,
                        self.store,
                        &self.bound.routes,
                        end,
                    )
                {
                    return self.storage_failed(e);
                }
                if let EventBody::EndState(end) = &body
                    && matches!(
                        end.state,
                        hbs_record::EndState::Confirmed | hbs_record::EndState::Commanded
                    )
                {
                    self.bound
                        .possibly_live
                        .retain(|c| c.role != end.role || c.channel != end.channel);
                }
                if self.record_error.is_some() {
                    return Ok(());
                }
                let write = match &mut self.host {
                    Output::Cli(host) => host
                        .power
                        .recorded(&body)
                        .and_then(|()| host.append(&body).map_err(|e| host.store_failed(e))),
                    Output::Live(live) => {
                        if matches!(&body, EventBody::Arm(_)) {
                            let now = self.equipment.link.now().map_err(CliError::Link)?;
                            live.report.idle_time =
                                self.engine
                                    .bench_idle_deadline()
                                    .map(|at| c::BenchIdleTime {
                                        observed_ns: now.0,
                                        deadline_ns: at.0,
                                    });
                        }
                        live.record(&body, now)
                    }
                };
                if let Err(e) = write {
                    return self.storage_failed(e);
                }
                if let EventBody::Arm(arm) = body
                    && matches!(self.host, Output::Cli(_))
                {
                    match arm.state {
                        ArmState::Armed => {
                            let opened = self
                                .bound
                                .session
                                .devices
                                .iter()
                                .flat_map(|d| d.roles.iter().cloned())
                                .collect();
                            self.input(Input::Started { now, opened })?;
                        }
                        ArmState::Refused => self.refused = true,
                        _ => {}
                    }
                }
            }
            Effect::Capture { handle, body } if self.record_error.is_none() => {
                let written = match &mut self.host {
                    Output::Cli(host) => host
                        .store
                        .append_attachment(&handle, &body)
                        .map_err(|e| host.store_failed(e)),
                    Output::Live(live) => live
                        .running
                        .as_mut()
                        .ok_or_else(|| {
                            error(hbs_schema::human_text!(
                                "Attachment record without a run",
                                "실행 없는 첨부 기록"
                            ))
                        })?
                        .store
                        .append_attachment(&handle, &body)
                        .map_err(CliError::Store),
                };
                if let Err(e) = written {
                    self.storage_failed(e)?;
                }
            }
            Effect::Capture { .. } => {}
            Effect::Call { call, deadline_ms } => {
                let name = self.route(call.role())?.device.clone();
                if self.record_error.is_some() && call.cause() != hbs_engine::CallCause::SafeConfirm
                {
                    return self.input(Input::Reply {
                        serial: call.serial(),
                        reply: CallReply::NotSent {
                            detail: detail("record_failed", "기록 쓰기 실패"),
                        },
                        at: TimeSpan {
                            start: now,
                            end: now,
                        },
                    });
                }
                if let Output::Live(live) = &mut self.host {
                    super::observation::call(&mut live.report, call.parts(), None)?;
                }
                if self.engine.manual_deadline().is_some_and(|due| now >= due) {
                    return self.input(Input::Reply {
                        serial: call.serial(),
                        reply: CallReply::NotSent {
                            detail: detail(
                                "manual_expired",
                                "수동 조작을 보내기 전에 벤치 기한 만료",
                            ),
                        },
                        at: TimeSpan {
                            start: now,
                            end: now,
                        },
                    });
                }
                let sent = self.equipment.link.invoke(&name, call, deadline_ms);
                if let Some(ticket) = self.sent(sent, true)? {
                    self.pending.push(Pending {
                        ticket,
                        device: name,
                        sent: now,
                        stream: None,
                    });
                }
            }
            // The engine holds the wait it asks for; the loop reads it there (`waiting_until`).
            Effect::WaitUntil { .. } => {}
            Effect::Safety(SafetyEffect::WakeAt { at }) => {
                self.timers.insert(at);
            }
            Effect::Safety(SafetyEffect::Journal {
                serial,
                channel,
                change,
            }) => {
                let target = self
                    .bound
                    .targets
                    .iter()
                    .find(|(d, _)| *d == channel.device)
                    .ok_or_else(|| {
                        error(hbs_schema::human_text!(
                            "Energization ledger has no open target",
                            "통전 기록부의 열기 target 없음"
                        ))
                    })?;
                let energize = matches!(
                    change,
                    hbs_engine::JournalChange::Intend(hbs_engine::JournalIntent::Energize(_))
                );
                let result = crate::persist_journal(
                    self.store,
                    &self.equipment.owner,
                    self.bench,
                    &self.bound.session.profile,
                    &target.1,
                    channel.clone(),
                    change,
                )
                .map_err(|e| detail("journal_write_failed", format!("{e:?}")));
                if result.is_ok() && energize && !self.bound.possibly_live.contains(&channel) {
                    self.bound.possibly_live.push(channel);
                }
                self.input(safety(SafetyInput::JournalResult {
                    serial,
                    now: self.now()?,
                    result,
                }))?;
            }
            Effect::Safety(other) => {
                if let SafetyEffect::Safe { device, .. } = &other
                    && let Some(pending) = self
                        .equipment
                        .bus_opens
                        .iter_mut()
                        .find(|p| p.device() == device)
                {
                    pending.begin_round();
                }
                if matches!(
                    &other,
                    SafetyEffect::Safe { .. } | SafetyEffect::EndAdapter { .. }
                ) {
                    self.emergency = true;
                    if let Output::Live(live) = &mut self.host {
                        live.begin_safety()?;
                    }
                    self.arm_after_store = None;
                }
                // These requests have engine-owned replies. Cancel, credit and kick are notifications.
                let request = match &other {
                    SafetyEffect::Safe { device, .. }
                    | SafetyEffect::Health { device }
                    | SafetyEffect::StorePlan { device, .. } => Some(device.clone()),
                    _ => None,
                };
                if let SafetyEffect::StorePlan { device, .. } = &other
                    && let Some(waiting) = &mut self.arm_after_store
                    && !waiting.contains(device)
                {
                    waiting.push(device.clone());
                }
                let sent = self.equipment.link.safety_at(now, other);
                if self.sent(sent, request.is_some())?.is_some()
                    && let Some(device) = request
                {
                    self.safety_pending.insert(device);
                }
            }
            Effect::Subscribe {
                stream,
                role,
                reading,
            } => {
                let r = self.route(&role)?;
                let name = r.device.clone();
                let params = device::Subscribe {
                    device: r.opened.device.clone(),
                    endpoint: r.opened.endpoint.clone(),
                    channel: r.per_channel.then(|| r.opened.channel.clone()),
                    stream: reading.as_str().into(),
                    credit: hbs_link::STREAM_CREDIT,
                };
                let declaration = self
                    .registry
                    .type_by_id(&r.type_id)
                    .and_then(|k| k.reading(&reading))
                    .map(crate::link_schema::reading);
                if self
                    .equipment
                    .link
                    .subscriptions(&name)
                    .map_err(CliError::Link)?
                    .full()
                {
                    self.input(Input::Subscribed {
                        stream,
                        outcome: ExchangeOutcome::NotSent {
                            detail: detail("stream_budget", "장비 연결의 구독 상한"),
                        },
                        at: TimeSpan {
                            start: now,
                            end: now,
                        },
                    })?;
                } else {
                    self.control(
                        name,
                        ControlRequest::Subscribe(params),
                        StreamRequest::Subscribe(stream, declaration),
                        now,
                    )?;
                }
            }
            Effect::Mark { stream } => {
                let name = self
                    .streams
                    .iter()
                    .find(|(s, _)| *s == stream)
                    .ok_or_else(|| {
                        error(hbs_schema::human_text!(
                            "No subscription for the barrier",
                            "장벽의 구독 없음"
                        ))
                    })?
                    .1
                    .clone();
                let subscription = self
                    .equipment
                    .link
                    .subscriptions(&name)
                    .map_err(CliError::Link)?
                    .of(stream)
                    .ok_or_else(|| {
                        error(hbs_schema::human_text!(
                            "No subscription ID for the barrier",
                            "장벽의 구독 id 없음"
                        ))
                    })?
                    .into();
                self.control(
                    name,
                    ControlRequest::Mark(device::Mark { subscription }),
                    StreamRequest::Mark(stream),
                    now,
                )?;
            }
            // A person line of a bench run of the engine mode (FX-ASK2): the client's person is
            // asked (`run.person_asked`). The answer comes as a signal; the wait ends at its
            // `until` on the engine clock, which the loop reads (`waiting_until`). The devices
            // stay as they are meanwhile and the watchdogs are kept as before.
            Effect::Person(request)
                if let Some(bridge) = self.run_bridge().filter(|b| b.person_channel()) =>
            {
                bridge.ask(&request, now, hbs_schema::ClockName::Engine);
                self.asked = Some(request.until);
            }
            // A person line (FX-ASK1, `hbs_cli.md` 7.9): this host has no channel to a person
            // (a run of the command line, a run under a permit), so the answer is `none` at once.
            Effect::Person(_) => self.input(Input::Person {
                now,
                answer: hbs_record::OperatorAnswer::NoOperator,
            })?,
            other => {
                return Err(error(hbs_schema::human_text!(
                    "Unsupported engine request in this bench session: {other:?}",
                    "벤치 세션에 맞지 않는 엔진 요청: {other:?}"
                )));
            }
        }
        Ok(())
    }
    fn control(
        &mut self,
        name: Name,
        request: ControlRequest,
        stream: StreamRequest,
        now: Nanos,
    ) -> Result<(), CliError> {
        let sent = self.equipment.link.control(&name, request);
        let Some(ticket) = self.sent(sent, true)? else {
            return Ok(());
        };
        let ticket = ticket.ok_or_else(|| {
            error(hbs_schema::human_text!(
                "Response ID missing",
                "응답 식별자 없음"
            ))
        })?;
        self.pending.push(Pending {
            ticket,
            device: name,
            sent: now,
            stream: Some(stream),
        });
        Ok(())
    }
    /// Only the link can tell whether a failed send registered a loss report. Keep driving
    /// the other endpoints while Closed awaits the worker's observed termination reason.
    fn sent<T>(
        &mut self,
        result: Result<T, hbs_link::LinkError>,
        expects_reply: bool,
    ) -> Result<Option<T>, CliError> {
        match result {
            Ok(value) => Ok(Some(value)),
            Err(e) => {
                let Some(name) = e.loss_endpoint() else {
                    return Err(CliError::Link(e));
                };
                if !self.lost.contains(name) {
                    self.awaiting_loss.insert(name.clone());
                    if expects_reply {
                        self.not_written.insert(name.clone());
                    }
                }
                Ok(None)
            }
        }
    }
    fn failed(
        &mut self,
        name: Name,
        failure: ConnectionFailure,
        outstanding: Outstanding,
        detail: Detail,
    ) -> Result<(), CliError> {
        if let Output::Live(live) = &mut self.host {
            super::observation::first_failure(&mut live.report, name.as_str(), &detail, false);
        }
        self.awaiting_loss.remove(&name);
        if !self.lost.insert(name.clone()) {
            return Ok(());
        }
        self.not_written.remove(&name);
        self.safety_pending.remove(&name);
        self.pending.retain(|p| p.device != name);
        self.emergency = true;
        self.arm_after_store = None;
        self.input(safety(SafetyInput::ConnectionFailed {
            now: self.now()?,
            connection: name,
            failure,
            outstanding,
            detail,
        }))
    }
    fn event(&mut self, event: LinkEvent) -> Result<(), CliError> {
        let now = self.now()?;
        match event {
            LinkEvent::Diagnostic { bytes, endpoint } => {
                if let Output::Live(live) = &mut self.host
                    && live.observing
                {
                    let batch = live.monitor.diagnostic(Some(&endpoint), &bytes, now)?;
                    live.env.mail.monitor(batch);
                }
                let writer: &mut dyn std::io::Write = match &mut self.host {
                    Output::Cli(h) => h.err,
                    Output::Live(l) => &mut l.diagnostics,
                };
                writer
                    .write_all(&bytes)
                    .map_err(|e| super::not_written(&e))?;
            }
            LinkEvent::Engine(input) => {
                self.input(input)?;
            }
            LinkEvent::Device { endpoint, input } => {
                if let Output::Live(live) = &mut self.host
                    && let Input::Safety(fact) = &input
                    && let SafetyInput::HealthResult { outcome, .. }
                    | SafetyInput::Safed { outcome, .. } = &**fact
                {
                    let failure = match outcome {
                        ExchangeOutcome::Done => None,
                        ExchangeOutcome::AdapterRejected { detail } => Some((detail, true)),
                        ExchangeOutcome::NotSent { detail }
                        | ExchangeOutcome::Unknown { detail, .. } => Some((detail, false)),
                    };
                    if let Some((detail, original)) = failure {
                        super::observation::first_failure(
                            &mut live.report,
                            endpoint.as_str(),
                            detail,
                            original,
                        );
                    }
                }
                if let Input::Safety(fact) = &input {
                    match &**fact {
                        SafetyInput::Restarted {
                            outcome: ExchangeOutcome::Done,
                            ..
                        } => {
                            self.lost.remove(&endpoint);
                        }
                        SafetyInput::AdapterEnded {
                            outcome: ExchangeOutcome::Done,
                            ..
                        } => {
                            self.pending.retain(|p| p.device != endpoint);
                            self.safety_pending.remove(&endpoint);
                        }
                        SafetyInput::PlanStored { .. }
                        | SafetyInput::Safed { .. }
                        | SafetyInput::HealthResult { .. } => {
                            if self.lost.contains(&endpoint) {
                                return Ok(());
                            }
                            self.safety_pending.remove(&endpoint);
                        }
                        _ => {}
                    }
                }
                if let Input::Safety(fact) = &input
                    && let SafetyInput::PlanStored { device, .. } = &**fact
                    && let Some(waiting) = &mut self.arm_after_store
                {
                    waiting.retain(|d| d != device);
                }
                self.input(input)?;
            }
            LinkEvent::Lost {
                endpoint,
                failure,
                detail,
            } => {
                let outstanding = if self.not_written.contains(&endpoint) {
                    Outstanding::NotWritten
                } else if self.pending.iter().any(|p| p.device == endpoint)
                    || self.safety_pending.contains(&endpoint)
                {
                    Outstanding::Written(UnknownCause::ReplyLost)
                } else {
                    Outstanding::None
                };
                self.failed(endpoint, failure, outstanding, detail)?;
            }
            LinkEvent::Answer {
                endpoint,
                ticket,
                answer,
                call,
            } => {
                if self.lost.contains(&endpoint) {
                    return Ok(());
                }
                let Some(index) = self.pending.iter().position(|p| p.ticket == ticket) else {
                    return Err(error(hbs_schema::human_text!(
                        "Device response without a request",
                        "요청 없는 장비 응답"
                    )));
                };
                let item = self.pending.remove(index);
                let at = TimeSpan {
                    start: item.sent,
                    end: now,
                };
                let message = match answer {
                    Answer::Reply(message) => message,
                    Answer::NotWritten(why) => {
                        return self.failed(
                            endpoint,
                            ConnectionFailure::Unresponsive,
                            Outstanding::NotWritten,
                            why.detail(),
                        );
                    }
                    Answer::Lost(why) => {
                        return self.failed(
                            endpoint,
                            ConnectionFailure::Closed,
                            Outstanding::Written(UnknownCause::ReplyLost),
                            why.detail(),
                        );
                    }
                    Answer::Elapsed => {
                        return self.failed(
                            endpoint,
                            ConnectionFailure::Unresponsive,
                            Outstanding::Written(UnknownCause::Deadline),
                            hbs_link::why::Why::Deadline.detail(),
                        );
                    }
                };
                let input = match (item.stream, call) {
                    (None, Some(call)) => {
                        let decl = self
                            .registry
                            .type_by_id(&self.route(&call.role)?.type_id)
                            .and_then(|k| crate::link_schema::called(k, &call.member));
                        let value = reply::invoked(
                            &message,
                            call.kind,
                            decl.as_ref(),
                            self.registry.units(),
                        );
                        if let Output::Live(live) = &mut self.host {
                            let failure = match &value {
                                // The bench sends no session's call.
                                CallReply::Done { .. }
                                | CallReply::Aggregate { .. }
                                | CallReply::Session { .. } => None,
                                CallReply::AdapterRejected { detail }
                                | CallReply::DeviceRejected { detail }
                                | CallReply::Failed { detail } => Some((detail, true)),
                                CallReply::Unknown { detail, .. }
                                | CallReply::NotSent { detail } => Some((detail, false)),
                            };
                            if let Some((detail, original)) = failure {
                                super::observation::first_failure(
                                    &mut live.report,
                                    endpoint.as_str(),
                                    detail,
                                    original,
                                );
                            }
                            super::observation::call(&mut live.report, &call, Some(&value))?;
                        }
                        Input::Reply {
                            serial: call.serial,
                            reply: value,
                            at,
                        }
                    }
                    (Some(StreamRequest::Subscribe(stream, reading)), None) => {
                        let retired = matches!(&self.host, Output::Live(live) if live.retired_stream_messages.is_some());
                        let table = self
                            .equipment
                            .link
                            .subscriptions(&endpoint)
                            .map_err(CliError::Link)?;
                        let (outcome, id) = reply::subscribed(&message, |id| table.knows(id));
                        if let Some(id) = id {
                            table.add(id, stream, reading);
                            if !retired {
                                self.streams.push((stream, endpoint));
                            }
                        }
                        if retired {
                            return Ok(());
                        }
                        Input::Subscribed {
                            stream,
                            outcome,
                            at,
                        }
                    }
                    (Some(StreamRequest::Mark(stream)), None) => {
                        if matches!(&self.host, Output::Live(live) if live.retired_stream_messages.is_some())
                        {
                            return Ok(());
                        }
                        let (outcome, mark_seq) = reply::marked(&message);
                        Input::Marked {
                            stream,
                            outcome,
                            mark_seq,
                            at,
                        }
                    }
                    _ => {
                        return Err(error(hbs_schema::human_text!(
                            "Device response does not match its request",
                            "잘못 묶인 장비 응답"
                        )));
                    }
                };
                self.input(input)?;
            }
            LinkEvent::Stream { endpoint, message } => {
                if self.lost.contains(&endpoint) {
                    return Ok(());
                }
                let table = self
                    .equipment
                    .link
                    .subscriptions(&endpoint)
                    .map_err(CliError::Link)?;
                if let Output::Live(live) = &mut self.host
                    && let Some(count) = &mut live.retired_stream_messages
                {
                    // The remote stream is live. Consume and replenish its actual credit,
                    // but never attach its samples or watermark to another run.
                    match table.passed(&message) {
                        Ok(subscription) => {
                            *count = count.saturating_add(1);
                            self.credit = Some((endpoint, subscription));
                        }
                        Err(unpassed) => self.failed(
                            endpoint,
                            ConnectionFailure::Unresponsive,
                            Outstanding::None,
                            unpassed.why().detail(),
                        )?,
                    }
                    return Ok(());
                }
                match table.take(&message, self.registry.units(), ClockName::Engine) {
                    Taken::Message {
                        subscription,
                        stream,
                        batch,
                        ..
                    } => {
                        self.input(Input::Stream {
                            stream,
                            batch,
                            at: now,
                        })?;
                        self.credit = Some((endpoint, subscription));
                        // A message may decide the lines the engine waits for: answer its wait
                        // at once, so a window whose lines are all decided ends at the message
                        // and not at the wait's instant. The engine asks for a new wait when it
                        // still has one (`hbs_engine.md` 16.3, V5; FR judgment 96, D-2 (c)).
                        // Only a wait the engine still has: one it withdrew (a stop, a pause, a
                        // resume) has no answer (FX-BENCH F1).
                        if self.engine.waiting_until().is_some() {
                            self.input(Input::TimeReached { now })?;
                        }
                    }
                    Taken::Lost(why) => self.failed(
                        endpoint,
                        ConnectionFailure::Unresponsive,
                        Outstanding::None,
                        why.detail(),
                    )?,
                }
            }
            LinkEvent::Host(effect) => self.effect(Effect::Safety(effect))?,
        }
        Ok(())
    }
}

mod live;
