use super::{
    Capability, ConformanceReport, ConformanceRequest, StepFailure, StepNote, TypeCase, Vector,
    VectorResult, VectorStep, connection::Child, judge, observations as observe, peer::Peer,
};
use hbs_engine::CallKind;
use hbs_rpc::{Environment, LaunchSpec, Message, Termination};
use hbs_schema::{Detail, Name, Value};
use hbs_wire::device::{self, Body};
use std::time::Duration;

mod calls;
mod opening;
mod safety;
mod streams;
#[cfg(all(test, feature = "fixtures"))]
#[path = "../../tests/conformance_process/mod.rs"]
mod tests;

#[derive(Clone)]
struct Channel {
    device: String,
    endpoint: String,
    channel: String,
}

struct Last {
    kind: Option<CallKind>,
    reply: Option<Message>,
    actual: Option<Vec<(Name, Value)>>,
    twin: Option<Vec<(Name, Value)>>,
    sent: Vec<u8>,
    received: Vec<u8>,
}

struct Subscription {
    id: String,
    declaration: crate::ReadingDeclaration,
    next_notification: usize,
    messages: u64,
    credit: u64,
    last_seq: u64,
    items: u64,
    sample: Vec<u8>,
    stop: Vec<u8>,
}

struct Run<'a> {
    reports: super::reports::Layouts,
    request: &'a ConformanceRequest,
    vector: &'a Vector,
    kind: &'a TypeCase,
    position: usize,
    driver: Child,
    twin: Option<Child>,
    channels: Vec<Channel>,
    twins: Vec<Channel>,
    opened: Option<device::DeviceOpened>,
    eof_limit: Option<Duration>,
    plan: Vec<device::SafePlanEntry>,
    revision: u64,
    serial: u64,
    last_call: Option<String>,
    last: Option<Last>,
    notes: Vec<StepNote>,
    step: usize,
    subscription: Option<Subscription>,
    eof: bool,
    safety_checked: bool,
}

pub(super) fn run(request: ConformanceRequest) -> Result<ConformanceReport, crate::LinkError> {
    let mut results = Vec::new();
    for vector in &request.vectors {
        let Some(kind) = request
            .declarations
            .types
            .iter()
            .find(|kind| kind.id == vector.kind)
        else {
            return Err(crate::LinkError {
                kind: crate::LinkErrorKind::InvalidVector,
                loss: None,
                detail: "vector type is not declared".into(),
            });
        };
        let count = if vector.capability == Capability::SafetyEof {
            kind.safe.len().max(1)
        } else {
            1
        };
        let mut result = VectorResult {
            vector: vector.clone(),
            completed_steps: 0,
            failure: None,
            notes: Vec::new(),
        };
        for position in 0..count {
            let mut execution = match Run::new(&request, vector, kind, position) {
                Ok(run) => run,
                Err(detail) => {
                    result.failure = Some(failure(vector, 0, detail, Vec::new(), Vec::new()));
                    result.completed_steps = 0;
                    break;
                }
            };
            for (step, action) in vector.steps.iter().enumerate() {
                execution.step = step;
                let write_at = execution.driver.writes.len();
                let read_at = execution.driver.reads.len();
                if let Err(detail) = execution.step(action) {
                    result.completed_steps = step;
                    let (sent, received) = execution.failure_bytes(action, write_at, read_at);
                    result.failure = Some(failure(vector, step, detail, sent, received));
                    break;
                }
                result.completed_steps = step + 1;
            }
            let driver_cleanup = execution.driver.cleanup();
            let twin_cleanup = execution.twin.as_mut().map_or(Ok(()), Child::cleanup);
            let cleanup = driver_cleanup.and(twin_cleanup);
            if let Err(detail) = cleanup {
                if let Some(failure) = &mut result.failure {
                    failure.detail.text = Some(format!(
                        "{}; cleanup: {detail}",
                        failure.detail.text.as_deref().unwrap_or("failure")
                    ));
                } else {
                    result.completed_steps = vector.steps.len() - 1;
                    result.failure = Some(failure(
                        vector,
                        result.completed_steps,
                        detail,
                        Vec::new(),
                        Vec::new(),
                    ));
                }
            }
            result.notes.extend(execution.notes);
            if result.failure.is_some() {
                break;
            }
        }
        results.push(result);
    }
    judge(request.key, &request.vectors, results)
}

fn failure(
    vector: &Vector,
    step: usize,
    text: String,
    sent: Vec<u8>,
    received: Vec<u8>,
) -> StepFailure {
    StepFailure {
        vector: vector.id.clone(),
        kind: vector.kind.clone(),
        capability: vector.capability.clone(),
        step,
        detail: Detail {
            kind: "conformance_failed".into(),
            text: Some(text),
        },
        sent,
        received,
    }
}

impl<'a> Run<'a> {
    fn new(
        request: &'a ConformanceRequest,
        vector: &'a Vector,
        kind: &'a TypeCase,
        position: usize,
    ) -> Result<Self, String> {
        let spec = LaunchSpec {
            executable: request.executable.clone(),
            cwd: request.pack_dir.clone(),
            args: match &request.program {
                super::DriverProgram::Descriptor(file) => vec![
                    "--descriptor".into(),
                    file.into(),
                    "--manifest".into(),
                    "pack.toml".into(),
                ],
                super::DriverProgram::Executable(args) => args.clone(),
            },
            environment: Environment::ExplicitOnly(Vec::new()),
            termination: Termination::SafeOnEof,
        };
        let settings =
            super::select_parameters(&request.declarations.settings, &request.declarations.units)?;
        let reports = super::reports::Layouts::read(&request.descriptor, &settings)?;
        let driver = Child::launch(spec, Some(Peer::new(&request.descriptor, reports)?))?;
        Ok(Self {
            reports,
            request,
            vector,
            kind,
            position,
            driver,
            twin: None,
            channels: Vec::new(),
            twins: Vec::new(),
            opened: None,
            eof_limit: None,
            plan: Vec::new(),
            revision: 0,
            serial: 0,
            last_call: None,
            last: None,
            notes: Vec::new(),
            step: 0,
            subscription: None,
            eof: false,
            safety_checked: false,
        })
    }

    /// A value of a vector as its wire text and unit, as the protocol sends it.
    fn shown(value: &Value) -> String {
        match device::value_to_wire(value) {
            Ok(arg) => match arg.unit {
                Some(unit) => format!("{} {unit}", arg.value.get()),
                None => arg.value.get().to_owned(),
            },
            Err(error) => error.to_string(),
        }
    }

    fn note(&mut self, text: impl Into<String>) {
        self.notes.push(StepNote {
            vector: self.vector.id.clone(),
            kind: self.vector.kind.clone(),
            step: self.step,
            text: text.into(),
        });
    }

    fn exchange<B: Body>(&mut self, method: device::Method, body: &B) -> Result<Message, String> {
        let mut pending = self.driver.request(method, body)?;
        self.driver.wait(&mut pending, true)
    }

    fn twin_exchange<B: Body>(
        &mut self,
        method: device::Method,
        body: &B,
    ) -> Result<Message, String> {
        let twin = self
            .twin
            .as_mut()
            .ok_or("independent twin has not been opened")?;
        let mut pending = twin.request(method, body)?;
        twin.wait(&mut pending, true)
    }

    fn failure_bytes(
        &self,
        action: &VectorStep,
        writes: usize,
        reads: usize,
    ) -> (Vec<u8>, Vec<u8>) {
        if matches!(
            action,
            VectorStep::CheckOpen
                | VectorStep::ExpectBytes { .. }
                | VectorStep::ExpectTwin
                | VectorStep::ExpectReply(_)
                | VectorStep::ExpectError(_)
                | VectorStep::ExpectFormat(_)
        ) && let Some(last) = &self.last
        {
            return (last.sent.clone(), last.received.clone());
        }
        (
            self.driver.writes[writes..]
                .iter()
                .flat_map(|frame| frame.bytes.clone())
                .collect(),
            self.driver.reads[reads..].concat(),
        )
    }

    fn remember(&mut self, reply: impl Into<Option<Message>>, writes: usize, reads: usize) {
        self.last = Some(Last {
            kind: None,
            reply: reply.into(),
            actual: None,
            twin: None,
            sent: self.driver.writes[writes..]
                .iter()
                .flat_map(|frame| frame.bytes.clone())
                .collect(),
            received: self.driver.reads[reads..].concat(),
        });
    }

    fn step(&mut self, action: &VectorStep) -> Result<(), String> {
        match action {
            VectorStep::Handshake(protocol) => self.handshake(*protocol),
            VectorStep::Open => self.open(),
            VectorStep::CheckOpen => self.check_open(),
            VectorStep::Declarations => self.declarations(),
            VectorStep::Invoke { kind, member, args } => self.invoke(*kind, member, args, 0),
            VectorStep::DeclaredSafePlan(revision) => {
                self.prime_safety()?;
                self.declared_plan(*revision, 0)
            }
            VectorStep::StoreSafePlan { revision, entries } => self.store_plan(
                *revision,
                entries
                    .iter()
                    .map(|entry| device::SafePlanEntry {
                        endpoint: self
                            .channels
                            .first()
                            .map_or(String::new(), |channel| channel.endpoint.clone()),
                        channel: entry.channel.clone(),
                        target: entry.target.as_str().into(),
                        delay_ms: entry.delay_ms,
                        grace_ms: entry.grace_ms,
                    })
                    .collect(),
            ),
            VectorStep::Safe => self.safe(),
            VectorStep::ExpectTwin => self.compare_twin(),
            VectorStep::ExpectFormat(reason) => {
                if reason.is_empty()
                    || self
                        .last
                        .as_ref()
                        .and_then(|last| last.actual.as_ref())
                        .is_none()
                {
                    return Err("format-only step has no typed value or reason".into());
                }
                self.note(hbs_schema::human_format!(
                    crate::text::language(),
                    "Form only: {reason}",
                    "형식만 본다: {reason}"
                ));
                Ok(())
            }
            VectorStep::ExpectBytes { bytes, source } => {
                let last = self.last.as_ref().ok_or("no preceding exchange")?;
                if &last.sent != bytes {
                    return Err(format!(
                        "whole sent bytes differ ({source}): expected {}, actual {}",
                        super::peer_frame::hex(bytes),
                        super::peer_frame::hex(&last.sent)
                    ));
                }
                Ok(())
            }
            VectorStep::ExpectReply(expected) => {
                let last = self.last.as_ref().ok_or("no preceding exchange")?;
                let reply = last
                    .reply
                    .as_ref()
                    .ok_or("preceding action has no response")?;
                if crate::reply::received(reply) != *expected {
                    return Err(format!("reply differs: {}", reply.raw()));
                }
                Ok(())
            }
            VectorStep::ExpectError(expected) => {
                let last = self.last.as_ref().ok_or("no preceding exchange")?;
                let reply = last
                    .reply
                    .as_ref()
                    .ok_or("preceding action has no response")?;
                if observe::error(reply)?.as_str() != expected {
                    return Err(format!("error differs: {}", reply.raw()));
                }
                Ok(())
            }
            VectorStep::Cancel => {
                let call = self.last_call.clone().ok_or("no call to cancel")?;
                self.driver
                    .notify(device::Method::DeviceCancel, &device::Cancel { call })
            }
            VectorStep::Kick => self.kick(),
            VectorStep::Health => self.health(),
            VectorStep::Subscribe { member } => self.subscribe(member, 0),
            VectorStep::Credit => self.credit(),
            VectorStep::Mark => self.mark(),
            VectorStep::EofIdle => self.eof_case(false, false),
            VectorStep::EofBlocked => self.eof_case(true, false),
            VectorStep::EofNonInterruptible => self.eof_case(true, true),
            VectorStep::Close => self.close(),
        }
    }
}
