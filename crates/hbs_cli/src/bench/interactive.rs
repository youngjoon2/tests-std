//! The worker owns the opened adapters, their locks and the single authority for a live bench.
use super::{
    error,
    execute::{Bound, ConnectedEquipment, OpenEvidence, OpeningOwner},
    observation,
    selection::Selection,
    service::{Command, Input as Mail, Mailbox, Request, Response},
};
use crate::{
    CliError, Install,
    console::{ConsoleGuard, Power, SystemPower},
    run_bridge::{Diagnostics, RunBridge},
};
use futures::{channel::oneshot, future::poll_fn};
use hbs_engine::{ArmRequest, Engine, RunConfig, RunTarget, SessionShape};
use hbs_machine_store::{read::StoreRoot, write::MachineStore};
use hbs_record::{ArmState, BenchRefusalKind, EventBody, ExitCode};
use hbs_rpc::Id;
use hbs_schema::{Digest, Name, Nanos};
use hbs_wire::{Known, control as c};
use std::{
    future::Future,
    io::Write,
    pin::Pin,
    sync::Arc,
    task::{Context, Poll},
    thread::JoinHandle,
    time::{SystemTime, UNIX_EPOCH},
};

/// A pack's conformance test (`pack.manage` `test`, package UXR-W3O) on a thread of its own: it
/// takes as long as its vectors do, and nothing of a person's safing may wait for it. Its request
/// stays the normal one in progress until its answer, so any other normal request is `busy`,
/// while the urgent ones go past it. The thread is not joined: a session whose control ended ends
/// at once and takes the test with it (fix round 1, L1), or the app could open no new session,
/// and so make nothing safe, until the test was through.
fn test_pack(
    id: Id,
    action: Box<c::PackAction>,
    mail: &Arc<Mailbox>,
    install: &Install,
    root: &StoreRoot,
) {
    let (asked, port) = (id.clone(), mail.clone());
    let (install, root) = (install.clone(), root.clone());
    let started = std::thread::Builder::new()
        .name("hbs-pack-test".into())
        .spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                crate::packs::management::apply(&action, &install, &root)
            }))
            .unwrap_or_else(|_| {
                Err(error(hbs_schema::human_text!(
                    "The conformance test worker ended",
                    "적합성 시험 작업자 종료"
                )))
            });
            match result {
                Ok(report) => port.reply(id, Response::Pack(Box::new(report))),
                Err(e) => port.reject(id, e),
            }
        });
    if let Err(e) = started {
        mail.reject(asked, super::no_worker(&e));
    }
}

pub(super) fn serve(
    mail: &Arc<Mailbox>,
    install: &Install,
    root: &StoreRoot,
    version: &str,
) -> Result<(), CliError> {
    let mut generation = 0u64;
    let mut selected = None;
    let mut diagnostics = mail.diagnostics();
    loop {
        let Mail::Request(req) = futures::executor::block_on(poll_fn(|cx| mail.poll(cx))) else {
            return Ok(());
        };
        let Request { id, command } = *req;
        let result = match command {
            Command::ManagePack(action)
                if action.operation == Known::Known(c::PackOperation::Test) =>
            {
                test_pack(id, action, mail, install, root);
                continue;
            }
            Command::ManagePack(action) => crate::packs::management::apply(&action, install, root)
                .map(|report| Response::Pack(Box::new(report))),
            Command::Discover(query) => {
                let current = selected
                    .as_ref()
                    .map(|files| Selection::read(files, install, root, &mut diagnostics))
                    .transpose();
                current
                    .and_then(|s| {
                        super::discovery::discover(
                            install,
                            root,
                            s.as_ref().map(|s| &s.registry),
                            &query,
                            &mut diagnostics,
                        )
                    })
                    .map(Response::Discovery)
            }
            // FX-SAFE (`hbs_wire.md` 29.1): `hbs safe --bench`'s own path, its lines on the
            // engine's console and its facts in the answer.
            Command::Recover(request) => {
                let mut report = super::recovery::Report::default();
                super::recovery::recover(
                    std::path::Path::new(&request.bench),
                    install,
                    root,
                    &mut Lines(mail.diagnostics()),
                    &mut Lines(mail.diagnostics()),
                    &mut report,
                )
                .map(|code| Response::Recovery(report.finish(code)))
            }
            Command::Inspect(files) => {
                selected = None;
                Selection::read(&files, install, root, &mut diagnostics)
                    .and_then(|s| observation::preflight(&s, install, 0))
                    .map(|report| {
                        selected = Some(files);
                        Response::Observation(report)
                    })
            }
            Command::Connect(files) => {
                generation = generation.checked_add(1).ok_or_else(|| {
                    error(hbs_schema::human_text!(
                        "Bench generations exhausted",
                        "벤치 세대 소진"
                    ))
                })?;
                let context = Environment {
                    mail,
                    install,
                    root,
                    version,
                };
                let result = connect(context, id.clone(), generation, files);
                if let Err(fail) = result {
                    mail.connected(false);
                    mail.reject(id, fail);
                }
                if !mail.available() {
                    return Ok(());
                }
                continue;
            }
            Command::Start { bridge, .. } => {
                mail.started_request(&id);
                crate::engine_control::finish_run(
                    &bridge,
                    Err(super::invalid("no_open_bench", no_open_bench())),
                    &mut diagnostics,
                );
                continue;
            }
            _ => Err(super::invalid("no_open_bench", no_open_bench())),
        };
        match result {
            Ok(response) => mail.reply(id, response),
            Err(e) => mail.reject(id, e),
        }
    }
}
/// The engine's console for the lines of a recovery. A line the bounded diagnostic queue cannot
/// take sets the queue's own failure (`run_bridge::Diagnostics`), which the control owner
/// reports and which ends the control channel; the recovery itself goes on, so that what it
/// did to a channel is never cut off by a line about it.
struct Lines(Diagnostics);
impl Write for Lines {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        // The queue keeps its overflow as its own failure (see above).
        let _reported_by_the_queue = self.0.write_all(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
#[derive(Clone, Copy)]
pub(super) struct Environment<'a> {
    pub mail: &'a Mailbox,
    pub install: &'a Install,
    pub root: &'a StoreRoot,
    pub version: &'a str,
}
fn connect(
    env: Environment<'_>,
    id: Id,
    generation: u64,
    files: c::BenchFiles,
) -> Result<(), CliError> {
    let mut diagnostics = env.mail.diagnostics();
    let selection = Selection::read(&files, env.install, env.root, &mut diagnostics)?;
    let mut report = observation::preflight(&selection, env.install, generation)?;
    let registry = selection.registry.snapshot.registry.clone();
    let roles = selection
        .dut
        .roles
        .iter()
        .map(|r| r.name.clone())
        .collect::<Vec<_>>();
    let engine = Engine::bench_session(
        registry,
        Arc::new(selection.dut.clone()),
        RunConfig {
            target: RunTarget::Bench,
            session: SessionShape::SIMULATOR,
            call_deadline_ms: crate::CALL_DEADLINE_MS,
        },
    )
    .map_err(CliError::Engine)?;
    let declarations = selection.declarations(env.install);
    let opening = declarations.prepare(&roles)?;
    super::before_lock(env.root, &mut diagnostics)?;
    let store =
        MachineStore::open_writer(env.root.clone()).map_err(|e| CliError::Machine(Box::new(e)))?;
    if !env.mail.available() {
        return Err(error(hbs_schema::human_text!(
            "The control channel ended before the opening",
            "열기 전 제어 통로 종료"
        )));
    }
    let console = Arc::new(RunBridge::default());
    let mut guard = ConsoleGuard::install(console.clone())?;
    let ConnectedEquipment {
        mut equipment,
        mut bound,
        facts,
        evidence,
    } = declarations.open(
        opening,
        &roles,
        OpeningOwner {
            root: env.root,
            label: format!("bench_{generation}"),
            permit: None,
            header: None,
            available: &|| env.mail.available(),
        },
        &mut diagnostics,
    )?;
    let setup = observation::opened(
        &mut report,
        &bound,
        &facts,
        &selection.dut,
        &equipment.bounds,
    );
    let mut live = Live {
        env,
        selection: &selection,
        monitor: crate::monitor::Monitor::bench(generation),
        observing: false,
        manual: None,
        evidence: Arc::new(evidence),
        report,
        diagnostics,
        console: console.clone(),
        power: Power::default(),
        normal: Some(id),
        urgent: None,
        closing: false,
        shutdown: false,
        armed: false,
        preparation: None,
        running: None,
        folding: None,
        history: Vec::new(),
        grant: 0,
        retired_stream_messages: None,
        idle_loss: None,
    };
    let result = setup.and_then(|()| {
        super::drive::interactive(&mut live, &mut equipment, &store, &mut bound, engine)
    });
    let closed =
        super::execute::close_bound(&mut equipment, &bound, &mut live.diagnostics, |name| {
            let mut channels = live
                .report
                .channels
                .iter()
                .filter(|ch| ch.device == name.as_str() && ch.role.is_some())
                .peekable();
            channels.peek().is_some()
                && channels.all(|ch| ch.outcome == Some(Known::Known(c::ChannelOutcome::Confirmed)))
        });
    let ended = equipment.finish(result.and(closed), &mut live.diagnostics);
    let power = live.power.changed(false);
    console.complete();
    let native = guard.close();
    let result = ended.and(power).and(native);
    live.teardown(result)
}

pub(super) struct Running {
    pub bridge: Arc<RunBridge>,
    pub store: hbs_run_store::RunStore,
}
pub(super) struct Live<'a> {
    pub env: Environment<'a>,
    pub selection: &'a Selection,
    pub monitor: crate::monitor::Monitor,
    pub observing: bool,
    pub manual: Option<super::manual::Active>,
    evidence: Arc<OpenEvidence>,
    pub report: c::BenchObservation,
    pub diagnostics: Diagnostics,
    pub console: Arc<RunBridge>,
    pub power: Power<SystemPower>,
    pub normal: Option<Id>,
    pub urgent: Option<Id>,
    pub closing: bool,
    pub shutdown: bool,
    pub armed: bool,
    pub preparation: Option<Preparation>,
    pub running: Option<Running>,
    folding: Option<JoinHandle<()>>,
    history: Vec<EventBody>,
    grant: u64,
    /// A remote subscription survives its selecting run until the device is closed.
    pub retired_stream_messages: Option<u64>,
    pub(super) idle_loss: Option<hbs_record::ControlLoss>,
}
pub(super) enum Verified {
    Manual(Box<super::manual::Prepared>),
    ManualDenied(CliError),
    ManualRecordFailed(CliError),
    Arm(c::BenchApproval),
    Permit(c::BenchPermitRequest),
    Run(crate::run::RunOutcome),
    SelectionChanged(CliError, Option<Digest>),
}
pub(super) struct Preparation {
    pub id: Id,
    pub bridge: Option<Arc<RunBridge>>,
    pub invalidated: bool,
    answer: oneshot::Receiver<Result<Verified, CliError>>,
    worker: JoinHandle<()>,
}
pub(super) enum Activity {
    Pack(Box<crate::packs::command::host::Wake>),
    Signal(crate::run_bridge::Signal),
    Mail(Mail),
    Verified(Box<Result<Verified, CliError>>),
}
impl Live<'_> {
    pub fn manual_history(&self) -> &[EventBody] {
        &self.history
    }
    pub fn publish(&mut self) -> Result<(), CliError> {
        if self.report.closed || self.report.state != Known::Known(c::BenchPhase::Armed) {
            self.report.idle_time = None;
        }
        self.report.revision = Some(
            self.report
                .revision
                .unwrap_or(0)
                .checked_add(1)
                .ok_or_else(|| {
                    error(hbs_schema::human_text!(
                        "Bench state revisions exhausted",
                        "벤치 상태 판 소진"
                    ))
                })?,
        );
        self.env.mail.changed(&self.report);
        Ok(())
    }
    pub fn reply(&self, id: Id) {
        self.env
            .mail
            .reply(id, Response::Observation(self.report.clone()));
    }
    pub fn invalidate_work(&mut self) {
        if let Some(prep) = &mut self.preparation {
            prep.invalidated = true;
        }
    }
    pub fn begin_safety(&mut self) -> Result<(), CliError> {
        self.invalidate_work();
        if self.report.state != Known::Known(c::BenchPhase::MakingSafe) {
            for channel in &mut self.report.channels {
                channel.outcome = None;
                channel.detail = None;
            }
            self.report.state = Known::Known(c::BenchPhase::MakingSafe);
            self.publish()?;
        }
        Ok(())
    }
    pub fn poll(&mut self, cx: &mut Context<'_>) -> Poll<Activity> {
        if let Poll::Ready(mail) = self.env.mail.poll(cx) {
            return Poll::Ready(Activity::Mail(mail));
        }
        if let Poll::Ready(signal) = self.console.poll_signal(cx) {
            return Poll::Ready(Activity::Signal(signal));
        }
        if let Some(bridge) = self
            .running
            .as_ref()
            .map(|r| &r.bridge)
            .or_else(|| self.preparation.as_ref().and_then(|p| p.bridge.as_ref()))
            && let Poll::Ready(signal) = bridge.poll_signal(cx)
        {
            return Poll::Ready(Activity::Signal(signal));
        }
        if let Some(prep) = &mut self.preparation
            && let Poll::Ready(value) = Pin::new(&mut prep.answer).poll(cx)
        {
            // The answer's sender was dropped without an answer (`Canceled`).
            return Poll::Ready(Activity::Verified(Box::new(value.unwrap_or_else(|_| {
                Err(error(hbs_schema::human_text!(
                    "The input check worker ended without an answer",
                    "입력 검사 작업자가 답 없이 끝남"
                )))
            }))));
        }
        Poll::Pending
    }
    pub fn busy(&self) -> bool {
        self.normal.is_some()
            || self.urgent.is_some()
            || self.manual.is_some()
            || self.preparation.is_some()
            || self.running.is_some()
    }
    pub fn prepare(&mut self, req: Request, bound: &Bound) -> Result<(), CliError> {
        let Request { id, command } = req;
        let bridge = match &command {
            Command::Start { bridge, .. } => Some(bridge.clone()),
            _ => None,
        };
        if bridge.is_some() {
            self.env.mail.started_request(&id);
        }
        let available = self.preparation.is_none()
            && self.normal.is_none()
            && self.urgent.is_none()
            && (self.running.is_none() || matches!(command, Command::Manual(_)))
            && self.manual.is_none()
            && !self.shutdown
            && self.report.fingerprint.is_some()
            && self.report.state != Known::Known(c::BenchPhase::MakingSafe);
        let permitted = match command {
            Command::Arm(_) => !self.armed,
            Command::Manual(ref requested) => self.manual_position(requested).is_ok(),
            Command::Permit(_) => self.selection.files.manual.is_none(), // The engine checks identity and current human authority.
            Command::Start { .. } => self.armed && self.selection.files.manual.is_none(),
            _ => false,
        };
        if !available || !permitted {
            let e = if self.report.fingerprint.is_none() {
                super::invalid(
                    "reconnect_required",
                    hbs_schema::human_text!(
                        "The safety conditions changed; connect the bench again",
                        "안전 조건이 달라져 벤치 재연결 필요"
                    ),
                )
            } else {
                super::invalid(
                    "bench_state_conflict",
                    hbs_schema::human_text!(
                        "Cannot be requested in the current bench state",
                        "현재 벤치 상태에서 요청할 수 없음"
                    ),
                )
            };
            if let Some(bridge) = bridge {
                crate::engine_control::finish_run(&bridge, Err(e), &mut self.diagnostics);
            } else {
                self.env.mail.reject(id, e);
            }
            return Ok(());
        }
        let files = self.selection.files.clone();
        let manual_binding = if matches!(command, Command::Manual(_)) {
            Some(super::manual::Binding::from_opened(self.selection, bound)?)
        } else {
            None
        };
        let evidence = self.evidence.clone();
        let binding = bound.session.fingerprint.clone();
        let names = (bound.session.bench.clone(), bound.session.profile.clone());
        let install = self.env.install.clone();
        let root = self.env.root.clone();
        let version = self.env.version.to_string();
        let digest = self.selection.registry.snapshot.content.clone();
        let mut diagnostics = self.env.mail.diagnostics();
        let (returning, answer) = oneshot::channel();
        let worker = std::thread::Builder::new()
            .name("hbs-bench-inputs".into())
            .spawn(move || {
                let result = (|| {
                    let current =
                        match Selection::current(&files, &install, &root, &mut diagnostics) {
                            Ok(s) => s,
                            Err(e) => return Ok(Verified::SelectionChanged(e, None)),
                        };
                    if current.registry.snapshot.content != digest
                        || current.bench.name != names.0
                        || current.dut.name != names.1
                    {
                        return Ok(Verified::SelectionChanged(
                            super::invalid(
                                "inputs_changed",
                                hbs_schema::human_text!(
                                    "The packs, bench or DUT of the connection changed",
                                    "연결한 팩·벤치·DUT가 달라짐"
                                ),
                            ),
                            None,
                        ));
                    }
                    match evidence.fingerprint(&current.declarations(&install)) {
                        Ok(actual) if actual != binding => {
                            return Ok(Verified::SelectionChanged(
                                super::invalid(
                                    "fingerprint_changed",
                                    hbs_schema::human_text!(
                                        "The safety fingerprint of the connection changed",
                                        "연결한 안전 지문이 달라짐"
                                    ),
                                ),
                                Some(actual),
                            ));
                        }
                        Err(e) => return Ok(Verified::SelectionChanged(e, None)),
                        Ok(_) => {}
                    }
                    match command {
                        Command::Manual(req) => {
                            if current.files != files {
                                return Ok(Verified::SelectionChanged(
                                    super::invalid(
                                        "inputs_changed",
                                        hbs_schema::human_text!(
                                            "The saved inputs of the manual request changed",
                                            "수동 요청의 저장 입력이 바뀜"
                                        ),
                                    ),
                                    None,
                                ));
                            }
                            let binding = manual_binding.ok_or_else(|| {
                                error(hbs_schema::human_text!(
                                    "No wiring of the manual request",
                                    "수동 요청의 배선 정보 없음"
                                ))
                            })?;
                            match super::manual::Prepared::new(*req, &current, binding, &version) {
                                Ok(prepared) => Ok(Verified::Manual(Box::new(prepared))),
                                Err(e @ CliError::Store(_)) => Ok(Verified::ManualRecordFailed(e)),
                                Err(e) => Ok(Verified::ManualDenied(e)),
                            }
                        }
                        Command::Arm(approval) => Ok(Verified::Arm(approval)),
                        Command::Permit(issue) => Ok(Verified::Permit(issue)),
                        Command::Start {
                            request, bridge, ..
                        } => {
                            let expected = request.expected.as_ref().ok_or_else(|| {
                                error(hbs_schema::human_text!(
                                    "No fingerprint of the run's input bundle",
                                    "실행 입력 묶음의 지문 없음"
                                ))
                            })?;
                            if expected.profile_chain.len() != current.chain.files.len()
                                || expected
                                    .profile_chain
                                    .iter()
                                    .zip(&current.chain.files)
                                    .any(|(a, b)| a.path != b.path || a.digest != b.digest)
                            {
                                return Err(super::invalid(
                                    "profile_chain_mismatch",
                                    hbs_schema::human_text!(
                                        "The DUT chain of the connection differs from the run's DUT chain",
                                        "연결한 DUT 사슬과 실행의 DUT 사슬이 다름"
                                    ),
                                ));
                            }
                            // The run reads the bench the connection pinned, both layers by
                            // their digests: the header's layers are the connection's, so its
                            // inputs must be the same bytes (judgment J131).
                            super::selection::same_bench(&files, &current.files)?;
                            crate::run::prepare_session_run(
                                &request,
                                &files,
                                &root,
                                &install,
                                &version,
                                bridge,
                                &mut diagnostics,
                            )
                            .map(Verified::Run)
                        }
                        _ => Err(error(hbs_schema::human_text!(
                            "The request needs no input check",
                            "입력 검사가 필요한 요청이 아님"
                        ))),
                    }
                })();
                let _closed = returning.send(result);
            });
        match worker {
            Ok(worker) => {
                self.preparation = Some(Preparation {
                    id,
                    bridge,
                    invalidated: false,
                    answer,
                    worker,
                })
            }
            Err(e) => {
                let error = super::no_worker(&e);
                if let Some(bridge) = bridge {
                    crate::engine_control::finish_run(&bridge, Err(error), &mut self.diagnostics);
                } else {
                    self.env.mail.reject(id, error);
                }
            }
        }
        Ok(())
    }
    pub fn prepared(&mut self) -> Result<Preparation, CliError> {
        self.preparation.take().ok_or_else(|| {
            error(hbs_schema::human_text!(
                "No input check request is pending",
                "걸린 입력 검사 요청 없음"
            ))
        })
    }
    pub fn record(&mut self, body: &EventBody, now: Nanos) -> Result<(), CliError> {
        self.power.recorded(body)?;
        let mut written = None;
        if let Some(run) = &mut self.running {
            written = Some(run.store.append(body).map_err(CliError::Store)?);
            run.bridge.recorded(body);
        } else {
            if let Some(store) = self.manual.as_mut().and_then(|m| m.store.as_mut()) {
                written = Some(store.append(body).map_err(CliError::Store)?);
            }
            match body {
                EventBody::ControlLost(loss) => {
                    self.idle_loss = Some(loss.reason);
                }
                EventBody::SafePlan(plan) => {
                    self.history
                        .retain(|b| !matches!(b,EventBody::SafePlan(old) if old.role==plan.role));
                    self.history.push(body.clone());
                }
                EventBody::Arm(a) if matches!(a.state, ArmState::Disarmed | ArmState::Armed) => {
                    self.history.retain(|b| !matches!(b, EventBody::Arm(_)));
                    self.history.push(body.clone());
                }
                _ => {}
            }
        }
        if let EventBody::Arm(a) = body {
            match a.state {
                ArmState::Armed => self.armed = true,
                ArmState::Disarmed | ArmState::Refused => {
                    self.armed = false;
                    self.invalidate_work();
                }
                _ => {}
            }
        }
        if let Some(batch) = self.monitor.record(body, now, self.observing)? {
            self.env.mail.monitor(batch);
        }
        if let Some(active) = &mut self.manual {
            active.recorded(body);
        }
        if let EventBody::Manual(m) = body
            && !matches!(m.outcome, hbs_record::ManualOutcome::Requested)
        {
            let active = self.manual.as_mut().ok_or_else(|| {
                error(hbs_schema::human_text!(
                    "A manual result without a request",
                    "요청 없는 수동 결과"
                ))
            })?;
            let number = written.ok_or_else(|| {
                error(hbs_schema::human_text!(
                    "No record of the manual result",
                    "수동 결과의 기록 없음"
                ))
            })?;
            active.complete(m, number)?;
        }
        if observation::record(&mut self.report, body) {
            self.publish()?;
            if matches!(body, EventBody::Arm(_))
                && let Some(id) = self.normal.take()
            {
                self.reply(id);
            }
        }
        Ok(())
    }
    pub fn attach(
        &mut self,
        engine: &mut Engine,
        mut prepared: crate::run::PreparedSessionRun,
        bridge: Arc<RunBridge>,
        bound: &Bound,
        cancelled: bool,
    ) -> Result<bool, CliError> {
        let data = &mut prepared.prepared;
        super::manual::Binding::from_opened(self.selection, bound)?.stamp(&mut data.header);
        let hash = data.header.input_digest.clone();
        let crate::bench::BenchPlan {
            commands: _,
            inputs,
            plan,
            header,
        } = prepared.prepared;
        let valid = if cancelled {
            Err((
                BenchRefusalKind::PreparationCancelled,
                error(hbs_schema::human_text!(
                    "A safety request or a disarm while the run was prepared",
                    "실행 준비 중 안전 요청 또는 무장 해제"
                )),
            ))
        } else if !self.armed {
            Err((
                BenchRefusalKind::ArmLost,
                error(hbs_schema::human_text!(
                    "Disarmed while the run was prepared",
                    "실행 준비 중 무장 해제"
                )),
            ))
        } else if self.retired_stream_messages.is_some() && hbs_plan::selection_uses_streams(&plan)
        {
            Err((
                BenchRefusalKind::StreamReconnectRequired,
                error(hbs_schema::human_text!(
                    "A device subscription of the previous run remains. To use streams, close the bench, connect it again and arm it",
                    "앞 실행의 장비 구독이 남아 있음. 스트림을 쓰려면 벤치를 닫고 다시 연결해 무장해야 함",
                )),
            ))
        } else if inputs.snapshot.content != self.selection.registry.snapshot.content {
            Err((
                BenchRefusalKind::InputsChanged,
                error(hbs_schema::human_text!(
                    "The bench of the connection and the run's inputs differ",
                    "연결한 벤치와 실행 입력이 달라짐"
                )),
            ))
        } else {
            bridge
                .check_debug(&plan)
                .and_then(|()| {
                    engine.select_verified_bench_profile(plan, hash, Arc::new(inputs.profile))
                })
                .and_then(|()| bridge.configure_debug(engine))
                .map_err(|e| (BenchRefusalKind::SelectionRejected, CliError::Engine(e)))
        };
        let mut store = prepared.store;
        store
            .append(&EventBody::Header(header))
            .map_err(CliError::Store)?;
        if let Err((kind, reason)) = valid {
            store
                .append(&refused(kind, recorded(&reason)))
                .map_err(CliError::Store)?;
            store.append(&EventBody::Tail).map_err(CliError::Store)?;
            drop(store);
            crate::engine_control::finish_run(&bridge, Err(reason), &mut self.diagnostics);
            return Ok(false);
        }
        for event in &self.history {
            store.append(event).map_err(CliError::Store)?;
            bridge.recorded(event);
        }
        self.monitor.start_run();
        self.running = Some(Running { store, bridge });
        self.report.state = Known::Known(c::BenchPhase::Running);
        self.publish()?;
        Ok(true)
    }
    pub fn finish_run(&mut self, failure: Option<CliError>) -> Result<(), CliError> {
        if let Some(mut run) = self.running.take() {
            if let Some(prior) = self.folding.take() {
                prior.join().map_err(|_| {
                    error(hbs_schema::human_text!(
                        "The result worker of the previous run did not end",
                        "이전 실행 결과 작업자 종료 실패"
                    ))
                })?;
            }
            let outcome = match failure {
                Some(e) => Err(e),
                None => run
                    .store
                    .append(&EventBody::Tail)
                    .map(|_| ExitCode::Clean)
                    .map_err(CliError::Store),
            };
            drop(run.store);
            let bridge = run.bridge.clone();
            let mut diagnostics = self.env.mail.diagnostics();
            match std::thread::Builder::new()
                .name("hbs-bench-result".into())
                .spawn(move || {
                    crate::engine_control::finish_run(&bridge, outcome, &mut diagnostics);
                }) {
                Ok(worker) => self.folding = Some(worker),
                Err(e) => {
                    crate::engine_control::finish_run(
                        &run.bridge,
                        Err(super::no_worker(&e)),
                        &mut self.diagnostics,
                    );
                    return Err(error(hbs_schema::human_text!(
                        |lang| "Could not start the run result worker: {}",
                        "실행 결과 작업자 생성 실패: {}",
                        crate::presentation::os_error_in(lang, &e)
                    )));
                }
            }
        }
        Ok(())
    }
    fn teardown(&mut self, result: Result<(), CliError>) -> Result<(), CliError> {
        if let Some(active) = self.manual.take() {
            self.env.mail.reject(
                active.id,
                error(hbs_schema::human_text!("The result of the manual operation cannot be confirmed before the bench session ends", "벤치 세션 종료 전에 수동 조작 결과를 확인할 수 없음")),
            );
        }
        self.finish_run(Some(error(hbs_schema::human_text!(
            "Bench session ended",
            "벤치 세션 종료"
        ))))?;
        if let Some(worker) = self.folding.take() {
            worker.join().map_err(|_| {
                error(hbs_schema::human_text!(
                    "The run result worker did not end",
                    "실행 결과 작업자 종료 실패"
                ))
            })?;
        }
        if let Some(prep) = self.preparation.take() {
            let (id, bridge, answer) = (prep.id, prep.bridge, prep.answer);
            let value = futures::executor::block_on(answer);
            let joined = prep.worker.join();
            if let Some(bridge) = bridge {
                let recording = match value {
                    Ok(Ok(Verified::Run(crate::run::RunOutcome::Prepared(mut data)))) => data
                        .store
                        .append(&EventBody::Header(data.prepared.header))
                        .and_then(|_| {
                            data.store.append(&refused(
                                BenchRefusalKind::SessionEnded,
                                hbs_schema::human_text!(
                                    "The bench session ended while the run was prepared",
                                    "실행 준비 중 벤치 세션 종료"
                                )
                                .korean,
                            ))
                        })
                        .and_then(|_| data.store.append(&EventBody::Tail))
                        .map(|_| ())
                        .map_err(CliError::Store),
                    Ok(Err(e) | Ok(Verified::SelectionChanged(e, _))) => Err(e),
                    // The answer's sender was dropped without an answer.
                    Err(_) => Err(error(hbs_schema::human_text!(
                        "The run preparation ended without an answer",
                        "실행 준비가 답 없이 끝남"
                    ))),
                    Ok(_) => Ok(()),
                };
                crate::engine_control::finish_run(
                    &bridge,
                    recording.and(Err(error(hbs_schema::human_text!(
                        "Bench closed",
                        "벤치 종료"
                    )))),
                    &mut self.diagnostics,
                );
            } else {
                if let Ok(Ok(Verified::Manual(prep))) = value {
                    prep.cancel(
                        BenchRefusalKind::SessionEnded,
                        &hbs_schema::human_text!(
                            "The session ended while the manual request was prepared",
                            "수동 준비 중 세션 종료"
                        ),
                    )?;
                }
                self.env.mail.reject(
                    id,
                    error(hbs_schema::human_text!("Bench closed", "벤치 종료")),
                );
            }
            if joined.is_err() {
                return Err(error(hbs_schema::human_text!(
                    "The input worker did not end",
                    "입력 작업자 종료 실패"
                )));
            }
        }
        if let Some(count) = self.retired_stream_messages {
            writeln!(self.diagnostics, "retired_stream_messages={count}")
                .map_err(|e| super::not_written(&e))?;
        }
        self.env.mail.connected(false);
        self.report.closed = true;
        if let Err(e) = &result {
            self.report.state = Known::Known(c::BenchPhase::SafeUnconfirmed);
            self.report.detail = Some(super::service::control_error(e).0.as_str().into());
        }
        self.publish()?;
        for id in [self.normal.take(), self.urgent.take()]
            .into_iter()
            .flatten()
        {
            self.reply(id);
        }
        if let Some(cause) = self.idle_loss {
            writeln!(self.diagnostics, "idle_control_loss={}", cause.as_str())
                .map_err(|e| super::not_written(&e))?;
        }
        if let Err(e) = result {
            writeln!(self.diagnostics, "{}", crate::text::bench_error(&e))
                .map_err(|e| super::not_written(&e))?;
        }
        Ok(())
    }
}
/// The refusal of a request that needs an open bench while none is open.
fn no_open_bench() -> hbs_schema::language::LocalizedText {
    hbs_schema::human_text!("No open bench", "열린 벤치가 없음")
}
/// The detail a record keeps of `reason`: a record carries no language (ADR 0037 A.5), so it is
/// the Korean form whatever the console language, as `execute.rs` records a refusal's
/// `LocalizedText::korean`. The console and the control reply show the chosen language.
pub(super) fn recorded(reason: &CliError) -> String {
    crate::text::bench_error_in(hbs_schema::language::Language::Korean, reason)
}
pub(super) fn refused(kind: BenchRefusalKind, detail: String) -> EventBody {
    EventBody::Refused(hbs_record::Refused {
        stage: hbs_record::RefusalStage::BenchSession,
        session: Some(hbs_record::BenchRefusal { kind, detail }),
        diagnostics: Vec::new(),
        preflight: Vec::new(),
    })
}
pub(super) fn approval(data: &c::BenchApproval) -> Result<ArmRequest, CliError> {
    let names = |items: &[String]| {
        items
            .iter()
            .map(|raw| {
                Name::new(raw).ok_or_else(|| {
                    error(hbs_schema::human_text!(
                        "Device name of the approval: {raw}",
                        "승인 장비 이름: {raw}"
                    ))
                })
            })
            .collect::<Result<Vec<_>, _>>()
    };
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| super::clock_before_epoch())?
        .as_secs();
    Ok(ArmRequest {
        human_requested: true,
        permit: None,
        fingerprint: Digest::new(&format!("sha256:{}", data.fingerprint)).ok_or_else(|| {
            error(hbs_schema::human_text!(
                "Form of the approval fingerprint",
                "승인 지문 형식"
            ))
        })?,
        utc_seconds: i64::try_from(seconds)
            .map_err(|_| error(hbs_schema::human_text!("UTC out of range", "UTC 범위 초과")))?,
        approve_unreadable_protection: names(&data.unreadable_protection)?,
        approve_unverified_safety: names(&data.unverified_safety)?,
    })
}
impl Live<'_> {
    pub fn permit(
        &mut self,
        engine: &Engine,
        store: &MachineStore,
        owner: &hbs_machine_store::write::Owner,
        now: Nanos,
        data: c::BenchPermitRequest,
    ) -> Result<(), CliError> {
        let request = approval(&data.approval)?;
        let bundle = data
            .test_bundle
            .as_ref()
            .map(|s| {
                Digest::new(&format!("sha256:{s}")).ok_or_else(|| {
                    error(hbs_schema::human_text!(
                        "Form of the permit bundle fingerprint",
                        "허가 묶음의 지문 형식"
                    ))
                })
            })
            .transpose()?;
        let exception = data.without_watchdog == Some(true);
        let binding = engine
            .permit_binding(now, &request, data.expires_utc, exception, bundle.as_ref())
            .map_err(|reason| {
                // The engine's kind is declared separately from its diagnostic prose.
                // For identity mismatch its text is exactly the device name in the bench file.
                match c::ErrorKind::parse(&reason.kind) {
                    Some(kind) => CliError::BenchRequest(
                        kind,
                        (kind == c::ErrorKind::IdentityMismatch)
                            .then_some(reason.text)
                            .flatten(),
                    ),
                    None => CliError::BenchRequest(c::ErrorKind::InvalidRequest, Some(reason.kind)),
                }
            })?;
        self.grant = self.grant.checked_add(1).ok_or_else(|| {
            error(hbs_schema::human_text!(
                "Permit issue numbers exhausted",
                "허가 발급 번호 소진"
            ))
        })?;
        let name = Name::new(&format!(
            "permit_{}_{}_{}_{}",
            owner.engine.pid, owner.engine.created, self.report.session, self.grant
        ))
        .ok_or_else(|| error(hbs_schema::human_text!("Permit name", "허가 이름")))?;
        use hbs_machine_store::write as m;
        store
            .issue_permit(
                m::Permit {
                    id: name.clone(),
                    expires_utc: data.expires_utc,
                    without_watchdog: exception,
                    binding: m::PermitBinding {
                        safety_digest: binding.fingerprint,
                        bench: binding.bench,
                        profile: binding.profile,
                        test_bundle: binding.test_bundle,
                        identities: binding
                            .identities
                            .into_iter()
                            .map(|i| m::PermitIdentity {
                                device: i.device,
                                state: i.state,
                                reported: i.reported,
                            })
                            .collect(),
                    },
                },
                request.utc_seconds,
            )
            .map_err(|e| CliError::Machine(Box::new(e)))?;
        self.report.permit = Some(name.as_str().into());
        self.publish()
    }
}

impl Preparation {
    pub fn finish(self) -> Result<(Id, Option<Arc<RunBridge>>, bool), CliError> {
        self.worker.join().map_err(|_| {
            error(hbs_schema::human_text!(
                "The input check worker did not end",
                "입력 검사 작업자 종료 실패"
            ))
        })?;
        Ok((self.id, self.bridge, self.invalidated))
    }
}
